//! The trees' per-frame update of [`BSTreeManager`]: SpeedTree's clock and camera, the billboards'
//! colour, the canopy shadow's statics and the wind.
//!
//! The wind's arithmetic is the exe's x87 code step by step, each step rounded to the running control
//! word's precision.

use super::tree_manager::{
    apply_canopy_shadow_scale, manager, set_material_colour, setting, setting_bits, BSTreeManager,
};
use super::tree_model::{ONE, TES, TWO, ZERO};
use super::trees::pointer;
use super::{frame, FAMILY};
use crate::{ai, draw, pathing, scripts, speedtree};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The frame timer.
const TIMER: u32 = 0x011f_6394;
/// `fCanopyShadowGrassMult:SpeedTree`, and the shader's copies of it and of `iCanopyShadowScale`.
const CANOPY_SHADOW_GRASS: u32 = 0x011d_5d4c;
const SHADER_CANOPY_SHADOW_GRASS: u32 = 0x011a_dce0;
const SHADER_CANOPY_SHADOW_SCALE: u32 = 0x011f_d890;
/// `Sky`'s wind speed and its fog property.
const SKY_WIND_SPEED: u32 = 0x0045_36e0;
const SKY_FOG: u32 = 0x0045_0570;

/// The time SpeedTree's clock is given, each wind matrix's phase, and the wind speed of the last
/// update with the word whose bit 0 says it is set.
const CLOCK: u32 = 0x011d_5dd4;
const PHASES: u32 = 0x011d_5dd8;
const LAST_WIND_SPEED: u32 = 0x011d_5de8;
const LAST_WIND_SPEED_SET: u32 = 0x011d_5dec;
/// The frequencies of each wind matrix's two angles, as pairs of floats.
const FREQUENCIES: u32 = 0x0119_b8cc;
const WIND_MATRICES: u32 = 4;
/// The wind matrix whose angles the leaves follow.
const LEAF_MATRIX: u32 = 2;
/// The two table lookups the wind matrix's angles go through (`cdecl(angle)`, `ST0`).
const SWAY_FIRST: u32 = 0x0063_c600;
const SWAY_SECOND: u32 = 0x0057_e960;
/// Gives the tree shaders a wind matrix (`cdecl(index, angle, angle)`) and the leaves' movement
/// (`cdecl(rock amount, rustle amount, rock time, rustle time)`).
const SET_WIND_MATRIX: u32 = 0x00bb_2fc0;
const SET_LEAF_MOVEMENT: u32 = 0x00bb_1390;

/// `fLeafRockAmountSwayInfluence`, `fLeafRustleAmountSwayInfluence`, `fLeafRockSpeedSwayInfluence` and
/// `fLeafRustleSpeedSwayInfluence`.
const SWAY_INFLUENCES: [u32; 4] = [0x011d_5dc4, 0x011d_5d3c, 0x011d_5c68, 0x011d_5c74];
/// `fLeafRustleTimeScale` and `fLeafRockTimeScale`.
const RUSTLE_TIME_SCALE: u32 = 0x011d_5c5c;
const ROCK_TIME_SCALE: u32 = 0x011d_5cdc;

/// The doubles 20.0 and 0.61 and the float -1.0.
const TWENTY: u32 = 0x0102_fc70;
const STRENGTH_SCALE: u32 = 0x0106_6428;
pub(super) const MINUS_ONE: u32 = 0x0101_2054;

/// `FLD m32` of the value at `at`, and the same value as an `m32` operand.
fn load(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

fn operand(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

fn frame_time(e: &mut Engine) -> f64 {
    typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(TIMER))
    )
}

// Typed from 00664720
/// Gives the shader `iCanopyShadowScale` (`cdecl(scale)`).
pub fn set_canopy_shadow_scale(e: &mut Engine, scale: u32) {
    e.set_global(SHADER_CANOPY_SHADOW_SCALE, scale as f32);
}

// Typed from 00665520
/// Gives the shader `fCanopyShadowGrassMult` (`cdecl(multiplier)`), clamped to 0..1 with 0 for a NaN.
pub fn set_canopy_shadow_grass(e: &mut Engine, multiplier: f32) {
    let value = f64::from(multiplier);
    let clamped = if value > e.global::<f64>(ONE) {
        1.0
    } else if value >= e.global::<f64>(ZERO) {
        multiplier
    } else {
        0.0
    };
    e.set_global(SHADER_CANOPY_SHADOW_GRASS, clamped);
}

// Typed from 006652e0
/// The trees' update (`cdecl(camera, paused)`): while `paused` only the camera and the canopy
/// shadow's statics are updated.
pub fn update(e: &mut Engine, camera: u32, paused: u8) {
    if paused == 0 {
        let time = frame_time(e);
        let clock = x87_store32(x87_add(time, operand(e, CLOCK)));
        e.set_global(CLOCK, clock);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7060,
            speedtree::speedtreert::set_time(e, f32::from_bits(x87_quiet_bits(clock)))
        );
    }
    if camera != 0 {
        set_camera(e, camera);
    }
    if paused == 0 {
        update_from_sky(e);
        let manager = manager(e);
        typed_call!(FAMILY, 0x0066_58b0, update_wind(e, manager));
    }
    apply_canopy_shadow_scale(e);
    let multiplier = setting(e, CANOPY_SHADOW_GRASS);
    typed_call!(FAMILY, 0x0066_5520, set_canopy_shadow_grass(e, multiplier));
}

/// Gives SpeedTree the camera's position and the direction to it, the camera's first axis reversed.
fn set_camera(e: &mut Engine, camera: u32) {
    e.with_stack(0x30, |e, locals| {
        let [axis, reversed, direction, position] =
            [0, 0xc, 0x18, 0x24].map(|offset| locals.addr() + offset);
        for word in [0, 4, 8] {
            let translate = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, camera)
            );
            copy_quieted(e, position + word, translate + word);
        }
        let axis = typed_call!(
            draw::FAMILY,
            0x0045_bba0,
            draw::packet::rotation_column_0(e, camera, axis)
        );
        let minus_one = f32::from_bits(x87_quiet_bits(e.global(MINUS_ONE)));
        let reversed = typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(e, Ptr::new(reversed), minus_one, Ptr::new(axis))
        );
        for word in [0, 4, 8] {
            copy_quieted(e, direction + word, reversed.addr() + word);
        }
        typed_call!(
            speedtree::FAMILY,
            0x00b0_6c10,
            speedtree::speedtreert::set_camera(e, position, direction)
        );
    });
}

/// Copies a float through `FLD` and `FSTP`.
fn copy_quieted(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

fn sky(e: &mut Engine) -> u32 {
    let tes = e.global::<u32>(TES);
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes))
}

/// Takes the wind speed, 0 in an interior, and the billboards' colour from the sky.
fn update_from_sky(e: &mut Engine) {
    if e.global::<u32>(TES) == 0 || sky(e) == 0 {
        return;
    }
    let tes = Ptr::new(e.global(TES));
    let interior = typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, tes));
    let speed = if interior != 0 {
        0.0
    } else {
        let sky = sky(e);
        f32::from_bits(x87_store32(e.call(SKY_WIND_SPEED, &args![sky]).f64()))
    };
    let this = manager(e);
    e.set(this, BSTreeManager::fWindSpeed, speed);

    if billboard_material(e) == 0 {
        return;
    }
    let sky_now = sky(e);
    if e.call(SKY_FOG, &args![sky_now]).u32() == 0 {
        return;
    }
    let sky_now = sky(e);
    let fog = e.call(SKY_FOG, &args![sky_now]).ptr();
    let fog_colour = typed_call!(FAMILY, 0x0089_1170, frame::member_at_20(e, fog));
    e.with_stack(0xc, |e, colour| {
        for word in [0, 4, 8] {
            let bits = e.mem.u32(fog_colour + word);
            e.mem.set_u32(colour.addr() + word, bits);
        }
        for index in 0..3 {
            let material = billboard_material(e);
            set_material_colour(e, index, material, colour.addr());
        }
    });
}

fn billboard_material(e: &mut Engine) -> u32 {
    let held = manager(e).addr() + BSTreeManager::spBillboardMatProp.off;
    pointer(e, held)
}

// Typed from 006658b0
/// The wind (`thiscall(this)`): the angles of SpeedTree's wind matrices and the leaves' movement. A
/// change of the wind speed rescales the phases, so that the trees do not jump.
pub fn update_wind(e: &mut Engine, this: Ptr<BSTreeManager>) {
    let wind = this.addr() + BSTreeManager::fWindSpeed.off;
    let set = e.global::<u32>(LAST_WIND_SPEED_SET);
    if set & 1 == 0 {
        e.set_global(LAST_WIND_SPEED_SET, set | 1);
        let speed = x87_quiet_bits(e.mem.u32(wind));
        e.set_global(LAST_WIND_SPEED, speed);
    }
    let strength = x87_store32(x87_mul(load(e, wind), e.global(STRENGTH_SCALE)));
    let mut sway = 0.0f32.to_bits();
    for matrix in 0..WIND_MATRICES {
        let [first, second] = matrix_angles(e, wind, matrix);
        if matrix == LEAF_MATRIX {
            for angle in [first, second] {
                let size = typed_call!(
                    pathing::FAMILY,
                    0x0040_8840,
                    pathing::point::abs(e, f32::from_bits(x87_quiet_bits(angle)))
                );
                sway = x87_store32(x87_add(f64::from(size), x87_m32(sway)));
            }
        }
        let [first, second] =
            [first, second].map(|angle| x87_store32(x87_mul(x87_load32(strength), x87_m32(angle))));
        e.call(SET_WIND_MATRIX, &args![matrix, first, second]);
    }

    let [rock, rustle, rock_speed, rustle_speed] =
        SWAY_INFLUENCES.map(|setting| influenced(e, setting, sway));
    let rustle_time = scaled_time(e, RUSTLE_TIME_SCALE, rustle_speed);
    let rock_time = scaled_time(e, ROCK_TIME_SCALE, rock_speed);
    let rustle = x87_store32(x87_mul(load(e, wind), x87_m32(rustle)));
    let rock = x87_store32(x87_mul(load(e, wind), x87_m32(rock)));
    e.call(
        SET_LEAF_MOVEMENT,
        &args![rock, rustle, rock_time, rustle_time],
    );
    let speed = x87_quiet_bits(e.mem.u32(wind));
    e.set_global(LAST_WIND_SPEED, speed);
}

/// Advances the phase of a wind matrix and gives its two angles.
fn matrix_angles(e: &mut Engine, wind: u32, matrix: u32) -> [u32; 2] {
    let phase = PHASES + 4 * matrix;
    let time = frame_time(e);
    let advanced = x87_store32(x87_add(time, operand(e, phase)));
    e.set_global(phase, advanced);
    // A NaN rescales the phase too: the exe skips this only for an ordered equal.
    if load(e, wind) != e.global::<f64>(ZERO) {
        let product = x87_mul(load(e, phase), operand(e, LAST_WIND_SPEED));
        let rescaled = x87_store32(x87_div(product, operand(e, wind)));
        e.set_global(phase, rescaled);
    }
    let amplitude = x87_store32(x87_mul(load(e, wind), e.global(TWENTY)));
    [(SWAY_FIRST, 0), (SWAY_SECOND, 4)].map(|(sway, frequency)| {
        let product = x87_mul(
            x87_load32(amplitude),
            operand(e, FREQUENCIES + 8 * matrix + frequency),
        );
        let angle = x87_store32(x87_mul(product, operand(e, phase)));
        x87_store32(e.call(sway, &args![angle]).f64())
    })
}

/// 1 mixed with half of `sway` by an influence setting.
fn influenced(e: &mut Engine, influence: u32, sway: u32) -> u32 {
    let rest = x87_sub(1.0, x87_load32(setting_bits(e, influence)));
    let product = x87_mul(x87_load32(setting_bits(e, influence)), x87_m32(sway));
    let half = x87_div(product, e.global(TWO));
    x87_store32(x87_add(half, rest))
}

/// The frame's time scaled by a setting and by `speed`.
fn scaled_time(e: &mut Engine, scale: u32, speed: u32) -> u32 {
    let time = frame_time(e);
    let scaled = x87_mul(x87_load32(setting_bits(e, scale)), time);
    x87_store32(x87_mul(scaled, x87_m32(speed)))
}
