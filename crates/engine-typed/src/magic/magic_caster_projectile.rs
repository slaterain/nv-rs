//! `MagicCaster`'s projectile and light (the Xbox PDB unit `fallout/magic/magiccaster`,
//! translated in `magiccaster.rs`), native: `FireProjectile` (the launch position, angles and
//! speed of a projectile from an actor or a non-actor caster), the light's update and its fade
//! test.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the node and
//! projectile functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::magic_caster::actor_of;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// `00430830` (`thiscall`): the address of the reference's angles (three `float`s).
const ANGLES: u32 = 0x0043_0830;
/// The magic node's position (`0045bb80`, `ECX` = node): `NiPoint3*`.
const MAGIC_NODE_POSITION: u32 = 0x0045_bb80;
/// The `MagicLight` deleting destructor (`0080fcc0`, `this`; 1).
const MAGIC_LIGHT_DELETE: u32 = 0x0080_fcc0;
/// `MagicLight`'s update (`0081c320`, `RET 4`).
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;

/// `0x0063c8a0` (`RET 4`): adds a point; `CombatUtilities::GetAngleToProjectedTarget`
/// (`009a86e0`, `cdecl`, six words) and its `_ov2` (`009a87f0`, `cdecl`, eight words);
/// `MobileObject::GetLooking` (`00931d70`, `ST0`); `00981920` (a combat controller's
/// word); `MagicProjectile::Launch` (`0081e040`, `cdecl`, twelve words).
const POINT_ADD: u32 = 0x0063_c8a0;
const ANGLE_TO_TARGET: u32 = 0x009a_86e0;
const ANGLE_TO_TARGET_OV2: u32 = 0x009a_87f0;
const GET_LOOKING: u32 = 0x0093_1d70;
const COMBAT_SEGMENT: u32 = 0x0098_1920;
const PROJECTILE_LAUNCH: u32 = 0x0081_e040;
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
const SPEED_SETTING: u32 = 0x011d_16f8;
/// `00403e20` (`thiscall`): the address of a `float` setting's value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The costliest effect of an effect list (`004064d0`, three words).
const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
/// `MagicItem::GetAVEffect` (`0040a300`, `this`; 0).
const GET_AV_EFFECT: u32 = 0x0040_a300;
/// `0.5`, `0.7` and `0.0` (`double`).
const HALF: u32 = 0x0101_1588;
const SEVEN_TENTHS: u32 = 0x0104_ee98;
const ZERO: u32 = 0x0101_2060;

fn point_words(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

fn put_point(e: &mut Engine, point: u32, words: [u32; 3]) {
    for (i, word) in words.iter().enumerate() {
        let at = u32::try_from(i).expect("three words");
        e.mem.set_u32(point.wrapping_add(4 * at), *word);
    }
}

/// The `float` value of a setting (its address from `00403e20`), loaded (`FLD`).
fn setting_load(e: &mut Engine, setting: u32) -> f64 {
    let value = e.call(SETTING_VALUE, &args![setting]).u32();
    x87_load32(e.mem.u32(value))
}

// Typed from 00818610
/// `MagicCaster::FireProjectile` (Xbox PDB): with a current spell, a caster reference and a
/// target-range costliest effect, launches the projectile (`MagicProjectile::Launch`) from
/// the caster's position (an actor's raised by 0.7 of its height through `0063c8a0`, aimed by
/// its slot +0x2BC and its looking angle; others by `009a86e0` toward the desired target at
/// the effect's projectile speed, raised by half their height), or from the magic node
/// (slot +0x30); an actor caster other than the player's with a desired target aims with
/// `009a87f0` (its combat controller's segment, or 1). The light (+4) goes with the
/// projectile; any light left is deleted.
pub fn magic_caster_fire_projectile(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.vcall(base, 0x34, &[]).u32() == 0 {
        return;
    }
    let reference = e.vcall(base, 0x2c, &[]).u32();
    let actor = actor_of(e, this);
    let target = if e.vcall(base, 0x44, &[]).u32() != 0 {
        let desired = e.vcall(base, 0x44, &[]).u32();
        e.vcall(desired, 4, &[]).u32()
    } else {
        0
    };
    let spell = e.vcall(base, 0x34, &[]).u32();
    let effect = e
        .call(
            GET_COSTLIEST_EFFECT,
            &args![spell.wrapping_add(0xc), 2u32, 0u32],
        )
        .u32();
    let spell = e.vcall(base, 0x34, &[]).u32();
    let setting = e.call(GET_AV_EFFECT, &args![spell, 0u32]).u32();
    if effect == 0 || reference == 0 {
        return;
    }
    let launch = true;
    let effect_present = effect != 0;
    e.with_stack(0xd0, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0xd0 - offset);
        let position = at(0x40);
        let offset = at(0x34);
        let angles = at(0x28);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let words = point_words(e, DEFAULT_POINT);
        put_point(e, offset, words);
        put_point(e, angles, words);
        if actor != 0 {
            let z = x87_store32(e.vcall(actor, 0x2bc, &args![0u32]).f64());
            e.mem.set_u32(angles.wrapping_add(8), z);
            let x = x87_store32(e.call(GET_LOOKING, &args![actor]).f64());
            e.mem.set_u32(angles, x);
            let source = e.vcall(reference, 0x1f4, &[]).u32();
            let words = point_words(e, source);
            put_point(e, position, words);
            let top = e.vcall(reference, 0x1dc, &args![at(0x64)]).u32();
            let bottom = e.vcall(reference, 0x1d8, &args![at(0x70)]).u32();
            let height = x87_store32(x87_sub(
                x87_load32(e.mem.u32(top.wrapping_add(8))),
                x87_m32(e.mem.u32(bottom.wrapping_add(8))),
            ));
            let lift = x87_store32(x87_mul(x87_load32(height), e.mem.f64(SEVEN_TENTHS)));
            e.mem.set_u32(offset.wrapping_add(8), lift);
            e.call(POINT_ADD, &args![position, offset]);
        } else {
            let speed = e.call(PROJECTILE_SPEED, &args![setting]).f64();
            let speed = x87_store32(x87_mul(setting_load(e, SPEED_SETTING), speed));
            let aim = e
                .call(
                    ANGLE_TO_TARGET,
                    &args![at(0x7c), reference, target, speed, 0.0f32, 2u32],
                )
                .u32();
            let own = e.call(ANGLES, &args![reference]).u32();
            let summed = e.call(0x0043_9e90, &args![own, at(0x88), aim]).u32();
            let words = point_words(e, summed);
            put_point(e, angles, words);
            let source = e.vcall(reference, 0x1f4, &[]).u32();
            let words = point_words(e, source);
            put_point(e, position, words);
            let top = e.vcall(reference, 0x1dc, &args![at(0x94)]).u32();
            let bottom = e.vcall(reference, 0x1d8, &args![at(0xa0)]).u32();
            let raised = x87_store32(x87_add(
                x87_mul(
                    x87_sub(
                        x87_load32(e.mem.u32(top.wrapping_add(8))),
                        x87_m32(e.mem.u32(bottom.wrapping_add(8))),
                    ),
                    e.mem.f64(HALF),
                ),
                x87_m32(e.mem.u32(position.wrapping_add(8))),
            ));
            e.mem.set_u32(position.wrapping_add(8), raised);
        }
        let node = e.vcall(base, 0x30, &[]).u32();
        if node != 0 {
            let source = e.call(MAGIC_NODE_POSITION, &args![node]).u32();
            let words = point_words(e, source);
            put_point(e, position, words);
        }
        let player = e.mem.u32(PLAYER);
        let player_caster = if player != 0 {
            player.wrapping_add(0x88)
        } else {
            0
        };
        if base != player_caster && actor != 0 && target != 0 {
            let speed = if setting != 0 {
                x87_store32(e.call(PROJECTILE_SPEED, &args![setting]).f64())
            } else {
                1.0f32.to_bits()
            };
            let speed = x87_store32(x87_mul(setting_load(e, SPEED_SETTING), x87_m32(speed)));
            let combat = e.vcall(actor, 0x428, &[]).u32();
            let segment = if combat != 0 {
                e.call(COMBAT_SEGMENT, &args![combat]).u32()
            } else {
                1
            };
            let [px, py, pz] = point_words(e, position);
            let aim = e
                .call(
                    ANGLE_TO_TARGET_OV2,
                    &args![at(0xac), px, py, pz, target, speed, 0.0f32, segment],
                )
                .u32();
            let words = point_words(e, aim);
            put_point(e, angles, words);
        }
        if effect_present && launch {
            let [ax, ay, az] = point_words(e, angles);
            let [px, py, pz] = point_words(e, position);
            let spell = e.vcall(base, 0x34, &[]).u32();
            let light = e.mem.u32(base.wrapping_add(4));
            e.call(
                PROJECTILE_LAUNCH,
                &args![base, 0u32, light, spell, effect, setting, px, py, pz, ax, ay, az],
            );
            e.mem.set_u32(base.wrapping_add(4), 0);
        }
    });
    let light = e.mem.u32(base.wrapping_add(4));
    if light != 0 {
        let object = e.mem.u32(base.wrapping_add(4));
        if object != 0 {
            e.call(MAGIC_LIGHT_DELETE, &args![object, 1u32]);
        }
        e.mem.set_u32(base.wrapping_add(4), 0);
    }
}

// Typed from 00818b10
/// Unnamed in the engine map (`thiscall`, `RET 4`: the elapsed time): updates the light
/// (+4, `0081c320`); without a current spell and once the light has faded
/// ([`fn_00818ba0`] false), deletes it and clears +4.
pub fn fn_00818b10(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let light = e.mem.u32(base.wrapping_add(4));
    if light == 0 {
        return;
    }
    e.call(
        MAGIC_LIGHT_UPDATE,
        &args![light, x87_quiet_bits(time.to_bits())],
    );
    if e.vcall(base, 0x34, &[]).u32() != 0 {
        return;
    }
    let light = e.mem.u32(base.wrapping_add(4));
    if typed_call!(FAMILY, 0x0081_8ba0, fn_00818ba0(e, Ptr::new(light))) {
        return;
    }
    let light = e.mem.u32(base.wrapping_add(4));
    let object = light;
    if object != 0 {
        e.call(MAGIC_LIGHT_DELETE, &args![object, 1u32]);
    }
    e.mem.set_u32(base.wrapping_add(4), 0);
}

// Typed from 00818ba0
/// Unnamed in the engine map (`thiscall`, a `MagicLight`): true when its `float` at +0x14 is
/// above `0.0` (the `double` at `01012060`; not when unordered).
pub fn fn_00818ba0(e: &mut Engine, this: Ptr) -> bool {
    x87_load32(e.mem.u32(this.addr().wrapping_add(0x14))) > e.mem.f64(ZERO)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_8610, magic_caster_fire_projectile(Ptr)),
        entry!(0x0081_8b10, fn_00818b10(Ptr, f32)),
        entry!(0x0081_8ba0, fn_00818ba0(Ptr) -> bool),
    ]
}
