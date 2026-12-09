//! Line-of-sight, projectile arc and ballistic timing functions (`009a6e90`..`009a7f80`).

use super::super::FAMILY;
use super::{copy_point, fcom, parity_even, PointArg};
use crate::{ai_queries, dispatch, draw_f, extra_data, game_update, multibound, pathing, scene};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_fdiv, x87_fmul, x87_load32, x87_m32, x87_mul, x87_quiet_bits,
    x87_store32, x87_sub, X87Ext,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Non-native external callees reached by address.
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_HIGH_HALF: u32 = 0x004a_3a20;
const RAY_COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const RAY_COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
const PICK_DATA_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_DATA_SET_START: u32 = 0x004a_3da0;
const PICK_DATA_SET_END: u32 = 0x004a_3eb0;
const PICK_DATA_SET_FILTER: u32 = 0x004a_3f70;
const PICK_DATA_SET_COLLECTOR: u32 = 0x004a_3fb0;
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
const ASIN: u32 = 0x004b_54c0;
const COS_4E4470: u32 = 0x004e_4470;
const SIN_4E44B0: u32 = 0x004e_44b0;
const FLAG_TEST_4FD420: u32 = 0x004f_d420;
const CELL_PICK: u32 = 0x0055_3ee0;
const TAN_57DD70: u32 = 0x0057_dd70;
const FILTER_SET_HIGH_HALF: u32 = 0x0059_ce80;
const PICK_DATA_SET_RAY_COLLECTOR: u32 = 0x0059_ceb0;
const LOS_COLLECTOR_DESTRUCT: u32 = 0x0059_cee0;
const COS_5B9E80: u32 = 0x005b_9e80;
const COLLECTOR_BASE_CONSTRUCT: u32 = 0x0062_a220;
const COLLECTOR_INIT: u32 = 0x0062_a3b0;
const ATAN_755660: u32 = 0x0075_5660;
const PROJECTILE_GRAVITY: u32 = 0x0096_6980;
const PROJECTILE_VALUE_9669C0: u32 = 0x0096_69c0;
const PROJECTILE_PICK: u32 = 0x009c_0d80;

/// Global constants and settings in static memory.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const DEBUG_REFERENCE: u32 = 0x011d_ea24;
const NO_OP_OBJECT: u32 = 0x011f_1c7c;
const GRAVITY_FACTOR: u32 = 0x011f_1c00;
const LOS_COLLECTOR_VTABLE: u32 = 0x0104_e1dc;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_QUARTER: u32 = 0x0102_90b0;
const FLOAT_FLT_MAX: u32 = 0x0101_6970;
const FLOAT_PI: u32 = 0x0108_e374;

const SETTING_GRENADE_THROW_HIT_FRACTION_THRESHOLD: u32 = 0x011c_f95c;
const SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE: u32 = 0x011c_fb78;
const SETTING_BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS: u32 = 0x011c_fd7c;
const SETTING_DEBUG_COMBAT_PROJECTILE_LOS: u32 = 0x011f_1c4c;

/// Single ray-cast segment shared by straight and ballistic branches of `calculate_projectile_los`.
#[allow(clippy::too_many_arguments)]
fn projectile_los_segment(
    e: &mut Engine,
    attacker: Ptr,
    projectile: Ptr,
    pick: u32,
    start: u32,
    end: u32,
    fraction: u32,
    picked: u32,
    hit_slot: u32,
) {
    e.call(PICK_DATA_SET_START, &args![pick, start]);
    e.call(PICK_DATA_SET_END, &args![pick, end]);
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, attacker.addr())
    );
    let cell_hit = e.call(CELL_PICK, &args![cell, pick]).u32();
    e.mem.set_u32(picked, cell_hit);
    let far = f32::from_bits(x87_quiet_bits(e.mem.u32(FLOAT_FLT_MAX)));
    let hit = e
        .call(
            PROJECTILE_PICK,
            &args![pick, 0u32, projectile, fraction, 0u32, far],
        )
        .u32();
    e.mem.set_u32(hit_slot, hit);
    let debug = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, SETTING_DEBUG_COMBAT_PROJECTILE_LOS)
    );
    if e.mem.u8(debug) != 0
        && (e.global::<u32>(DEBUG_REFERENCE) == 0
            || e.global::<u32>(DEBUG_REFERENCE) == e.global::<u32>(PLAYER_CHARACTER)
            || e.global::<u32>(DEBUG_REFERENCE) == attacker.addr())
    {
        let fraction_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(fraction)));
        let current_hit = e.mem.u32(hit_slot);
        typed_call!(
            FAMILY,
            0x009a_9f20,
            super::sectors::combat_utilities_add_los_debug_geomtry(
                e,
                Ptr::new(start),
                Ptr::new(end),
                current_hit,
                fraction_f32,
                Ptr::NULL,
                Ptr::NULL
            )
        );
    }
}

/// Computes `projectile_gravity * GRAVITY_FACTOR` using x87 multiplication and rounds to `f32` bits.
fn scaled_projectile_gravity_bits(e: &mut Engine, projectile: Ptr) -> u32 {
    let raw = e.call(PROJECTILE_GRAVITY, &args![projectile]).f64();
    x87_store32(x87_mul(raw, x87_m32(e.mem.u32(GRAVITY_FACTOR))))
}

// Typed from 009a6e90
/// `CombatUtilities::CalculateProjectileLOS` (Xbox PDB): casts a straight ray or a segmented
/// ballistic arc from `from` to `to` and returns whether anything was hit, optionally writing the
/// hit point, reference (`FindReferenceFor3D`), and path fraction.
#[allow(clippy::too_many_arguments)]
pub fn calculate_projectile_los(
    e: &mut Engine,
    attacker: Ptr,
    projectile: Ptr,
    speed: f32,
    from: PointArg,
    to: PointArg,
    hit_point_out: Ptr,
    hit_reference_out: Ptr,
    fraction_out: Ptr,
) -> bool {
    const FRAME: u32 = 0x4e0;
    e.with_stack(FRAME + 0x18, |e, frame| {
        let local = |offset: u32| frame.addr() + FRAME - offset;
        let from_arg = frame.addr() + FRAME;
        let to_arg = from_arg + 0xc;
        from.store(e, from_arg);
        to.store(e, to_arg);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, NO_OP_OBJECT)
        );
        let filter = local(0x18);
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, Ptr::new(filter), 0)
        );
        e.call(FILTER_SET_LAYER, &args![filter, 6u32]);
        let attacker_filter = typed_call!(
            FAMILY,
            0x0093_1ed0,
            super::super::movement::controller_word(e, attacker, local(0x1c))
        );
        let group = e.call(FILTER_HIGH_HALF, &args![attacker_filter]).u32();
        e.call(FILTER_SET_HIGH_HALF, &args![filter, group]);
        let gravity_bits = if projectile.is_null() {
            0u32
        } else {
            scaled_projectile_gravity_bits(e, projectile)
        };
        e.mem.set_u32(local(0x2c), gravity_bits);
        e.mem.set_u32(local(0x30), 0);
        e.mem.set_u32(local(0x34), 0);
        let collector = local(0x360);
        let pick = local(0x410);
        e.call(RAY_COLLECTOR_CONSTRUCT, &args![collector]);
        e.call(PICK_DATA_CONSTRUCT, &args![pick]);
        e.call(PICK_DATA_SET_FILTER, &args![pick, e.mem.u32(filter)]);
        e.call(PICK_DATA_SET_COLLECTOR, &args![pick, collector]);
        let start = local(0x41c);
        let end = local(0x428);
        let fraction = local(0x42c);
        let reached = local(0x430);
        let segments = local(0x434);
        from.store(e, start);
        to.store(e, end);
        e.mem.set_f32(fraction, 0.0);
        e.mem.set_u32(reached, 1);
        e.mem.set_u32(segments, 1);
        let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
        if !parity_even(fcom(x87_load32(e.mem.u32(local(0x2c))), zero), 0x44) {
            projectile_los_segment(
                e,
                attacker,
                projectile,
                pick,
                start,
                end,
                fraction,
                local(0x30),
                local(0x34),
            );
        } else {
            let offset = local(0x440);
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(e, Ptr::new(to_arg), Ptr::new(offset), Ptr::new(from_arg))
            );
            let length = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            );
            let sin_pitch = x87_div(
                x87_m32(e.mem.u32(local(0x438))),
                x87_load32(length.to_bits()),
            );
            e.mem.set_u32(local(0x444), x87_store32(sin_pitch));
            let sine = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x444))));
            let pitch = e.call(ASIN, &args![sine]).f32();
            e.mem.set_u32(local(0x448), x87_quiet_bits(pitch.to_bits()));
            e.mem.set_f32(local(0x438), 0.0);
            let flat = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            );
            e.mem.set_u32(local(0x44c), x87_quiet_bits(flat.to_bits()));
            let yaw = e
                .call(GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR, &args![offset])
                .f32();
            e.mem.set_u32(local(0x450), x87_quiet_bits(yaw.to_bits()));
            e.mem.set_u32(local(0x454), x87_quiet_bits(speed.to_bits()));
            if !parity_even(fcom(x87_load32(e.mem.u32(local(0x454))), zero), 0x44) {
                let default_speed = typed_call!(
                    pathing::FAMILY,
                    0x0069_ef80,
                    pathing::search::request_radius(e, projectile)
                );
                e.mem.set_u32(local(0x454), x87_store32(default_speed));
            }
            let count_ptr = typed_call!(
                multibound::FAMILY,
                0x0043_d4d0,
                multibound::getters::setting_value(
                    e,
                    Ptr::new(SETTING_BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS)
                )
            );
            let count = e.mem.u32(count_ptr);
            e.mem.set_u32(segments, count);
            let step = x87_div(x87_m32(e.mem.u32(local(0x44c))), f64::from(count));
            e.mem.set_u32(local(0x464), x87_store32(step));
            let yaw_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x450))));
            let sin_yaw = e.call(SIN_4E44B0, &args![yaw_arg]).f64();
            e.mem.set_u32(
                local(0x468),
                x87_store32(x87_mul(sin_yaw, x87_m32(e.mem.u32(local(0x464))))),
            );
            let cos_yaw = e.call(COS_4E4470, &args![yaw_arg]).f64();
            e.mem.set_u32(
                local(0x46c),
                x87_store32(x87_mul(cos_yaw, x87_m32(e.mem.u32(local(0x464))))),
            );
            let pitch_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x448))));
            let tan_pitch = e.call(TAN_57DD70, &args![pitch_arg]).f32();
            e.mem
                .set_u32(local(0x470), x87_quiet_bits(tan_pitch.to_bits()));
            let cos_pitch = e.call(COS_4E4470, &args![pitch_arg]).f32();
            e.mem
                .set_u32(local(0x474), x87_quiet_bits(cos_pitch.to_bits()));
            let two = f64::from_bits(e.mem.u64(DOUBLE_TWO));
            let mut index: u32 = 0;
            while index < e.mem.u32(segments) {
                let n = index.wrapping_add(1);
                e.mem.set_u32(reached, n);
                from.store(e, end);
                let distance = x87_mul(f64::from(n), x87_m32(e.mem.u32(local(0x464))));
                e.mem.set_u32(local(0x484), x87_store32(distance));
                let t_bits = e.mem.u32(local(0x484));
                let g_bits = e.mem.u32(local(0x2c));
                let v_bits = e.mem.u32(local(0x454));
                let c_bits = e.mem.u32(local(0x474));
                let tan_bits = e.mem.u32(local(0x470));
                let up = x87_mul(x87_load32(t_bits), x87_m32(tan_bits));
                let grav_t2 = x87_mul(
                    x87_mul(x87_load32(g_bits), x87_m32(t_bits)),
                    x87_m32(t_bits),
                );
                let denom = x87_mul(
                    x87_mul(
                        x87_mul(
                            x87_mul(x87_load32(v_bits), x87_m32(v_bits)),
                            x87_m32(c_bits),
                        ),
                        x87_m32(c_bits),
                    ),
                    two,
                );
                let rise = x87_sub(up, x87_div(grav_t2, denom));
                e.mem.set_u32(local(0x488), x87_store32(rise));
                let x = x87_add(
                    x87_mul(f64::from(n), x87_m32(e.mem.u32(local(0x468)))),
                    x87_m32(e.mem.u32(end)),
                );
                e.mem.set_u32(end, x87_store32(x));
                let y = x87_add(
                    x87_mul(f64::from(n), x87_m32(e.mem.u32(local(0x46c)))),
                    x87_m32(e.mem.u32(end + 4)),
                );
                e.mem.set_u32(end + 4, x87_store32(y));
                let z = x87_add(
                    x87_load32(e.mem.u32(end + 8)),
                    x87_m32(e.mem.u32(local(0x488))),
                );
                e.mem.set_u32(end + 8, x87_store32(z));
                projectile_los_segment(
                    e,
                    attacker,
                    projectile,
                    pick,
                    start,
                    end,
                    fraction,
                    local(0x30),
                    local(0x34),
                );
                if e.mem.u32(local(0x34)) != 0 {
                    break;
                }
                copy_point(e, end, start);
                index = index.wrapping_add(1);
            }
        }
        let result = if e.mem.u32(local(0x34)) == 0 {
            false
        } else {
            if !hit_reference_out.is_null() {
                let current_hit = e.mem.u32(local(0x34));
                let reference = typed_call!(
                    scene::FAMILY,
                    0x0056_f930,
                    scene::helpers::reference_for_3d(e, current_hit)
                );
                e.mem.set_u32(hit_reference_out.addr(), reference);
            }
            if !hit_point_out.is_null() {
                let fraction_value = f32::from_bits(x87_quiet_bits(e.mem.u32(fraction)));
                let along = typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        Ptr::new(end),
                        Ptr::new(local(0x4bc)),
                        Ptr::new(start)
                    )
                );
                let scaled = typed_call!(
                    dispatch::FAMILY,
                    0x0045_bb20,
                    dispatch::math::times(e, along, Ptr::new(local(0x4b0)), fraction_value)
                );
                let point = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, scaled, Ptr::new(local(0x4a4)), Ptr::new(start))
                );
                copy_point(e, point.addr(), hit_point_out.addr());
            }
            if !fraction_out.is_null() {
                let count = e.mem.u32(segments);
                if count == 1 {
                    e.mem
                        .set_u32(fraction_out.addr(), x87_quiet_bits(e.mem.u32(fraction)));
                } else {
                    let before = e.mem.u32(reached).wrapping_sub(1);
                    let seg_frac = x87_div(x87_m32(e.mem.u32(fraction)), f64::from(count));
                    let prev_frac = x87_div(f64::from(before), f64::from(count));
                    let total = x87_add(seg_frac, prev_frac);
                    e.mem.set_u32(fraction_out.addr(), x87_store32(total));
                }
            }
            true
        };
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, NO_OP_OBJECT)
        );
        e.call(RAY_COLLECTOR_DESTRUCT, &args![collector]);
        result
    })
}

// Typed from 009a7580
/// `CombatUtilities::CheckProjectileArc` (Xbox PDB): calls `check_projectile_arc_ov2` from
/// `from` (or the attacker's firing location when null) to the target's mode-2 firing location
/// with the target's velocity.
#[allow(clippy::too_many_arguments)]
pub fn check_projectile_arc(
    e: &mut Engine,
    attacker: Ptr,
    target: Ptr,
    projectile: Ptr,
    from: Ptr,
    high_arc: Ptr,
    out: Ptr,
    threshold: f32,
) -> bool {
    if attacker.is_null() || target.is_null() {
        return false;
    }
    e.with_stack(0x30, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x30 - offset;
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, Ptr::<()>::new(local(0x18)))
        );
        if from.is_null() {
            let location = typed_call!(
                FAMILY,
                0x009a_8050,
                super::projection::get_attacker_firing_location(e, Ptr::new(local(0x30)), attacker)
            );
            copy_point(e, location.addr(), local(0x18));
        } else {
            copy_point(e, from.addr(), local(0x18));
        }
        typed_call!(
            FAMILY,
            0x009a_8600,
            super::projection::get_target_firing_location(e, Ptr::new(local(0x24)), target, 2)
        );
        typed_call!(
            FAMILY,
            0x009a_8660,
            super::projection::get_target_velocity(e, Ptr::new(local(0xc)), target)
        );
        let start = PointArg::load(e, local(0x18));
        let target_location = PointArg::load(e, local(0x24));
        let velocity = PointArg::load(e, local(0xc));
        typed_call!(
            FAMILY,
            0x009a_7670,
            check_projectile_arc_ov2(
                e,
                attacker,
                target,
                projectile,
                start,
                target_location,
                velocity,
                high_arc,
                out,
                f32::from_bits(x87_quiet_bits(threshold.to_bits()))
            )
        )
    })
}

// Typed from 009a7670
/// `CombatUtilities::CheckProjectileArc_ov2` (Xbox PDB): checks whether a projectile fired from
/// `from` reaches the projected target point within `threshold`, trying the current arc and then
/// the alternate arc when gravity is nonzero.
#[allow(clippy::too_many_arguments)]
pub fn check_projectile_arc_ov2(
    e: &mut Engine,
    attacker: Ptr,
    target: Ptr,
    projectile: Ptr,
    from: PointArg,
    target_location: PointArg,
    velocity: PointArg,
    high_arc: Ptr,
    out: Ptr,
    threshold: f32,
) -> bool {
    if attacker.is_null() || target.is_null() {
        return false;
    }
    e.with_stack(0x38, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x38 - offset;
        let mut threshold_bits = threshold.to_bits();
        let minus_one = f64::from_bits(e.mem.u64(DOUBLE_MINUS_ONE));
        if !parity_even(fcom(x87_load32(threshold_bits), minus_one), 0x44) {
            let value = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(
                    e,
                    SETTING_GRENADE_THROW_HIT_FRACTION_THRESHOLD
                )
            );
            threshold_bits = x87_quiet_bits(e.mem.u32(value));
        }
        let fraction = local(0x8);
        let hit_reference = local(0x4);
        e.mem.set_f32(fraction, 0.0);
        e.mem.set_u32(hit_reference, 0);
        let gravity_bits = scaled_projectile_gravity_bits(e, projectile);
        e.mem.set_u32(local(0xc), gravity_bits);
        let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
        if !parity_even(fcom(x87_load32(e.mem.u32(local(0xc))), zero), 0x44) {
            let high = e.mem.u8(high_arc.addr()) != 0;
            let raw_speed = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, projectile)
            );
            let speed_f32 = f32::from_bits(x87_store32(raw_speed));
            let gravity_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0xc))));
            let projected = local(0x1c);
            typed_call!(
                FAMILY,
                0x009a_8f00,
                super::projection::get_projected_point_for_target_ov4(
                    e,
                    Ptr::new(projected),
                    from,
                    target_location,
                    velocity,
                    speed_f32,
                    gravity_f32,
                    high
                )
            );
            let aim = PointArg::load(e, projected);
            let blocked = typed_call!(
                FAMILY,
                0x009a_6e90,
                calculate_projectile_los(
                    e,
                    attacker,
                    projectile,
                    0.0,
                    from,
                    aim,
                    Ptr::NULL,
                    Ptr::new(hit_reference),
                    Ptr::new(fraction)
                )
            );
            if blocked
                && e.mem.u32(hit_reference) != target.addr()
                && fcom(x87_load32(threshold_bits), x87_load32(e.mem.u32(fraction))) & 0x41 == 0
            {
                return false;
            }
            aim.store(e, out.addr());
            return true;
        }
        let saved = e.mem.u8(high_arc.addr());
        let mut attempt: u32 = 0;
        while attempt < 2 {
            if attempt == 1 {
                let current = e.mem.u8(high_arc.addr());
                e.mem.set_u8(high_arc.addr(), u8::from(current == 0));
            }
            let high = e.mem.u8(high_arc.addr()) != 0;
            if high {
                let value = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(
                        e,
                        SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE
                    )
                );
                e.mem.set_u32(local(0x38), x87_quiet_bits(e.mem.u32(value)));
            } else {
                e.mem.set_f32(local(0x38), 1.0);
            }
            let raw_speed = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, projectile)
            );
            let speed_bits = x87_store32(x87_mul(raw_speed, x87_m32(e.mem.u32(local(0x38)))));
            e.mem.set_u32(local(0x34), speed_bits);
            let speed_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x34))));
            let gravity_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0xc))));
            let projected = local(0x2c);
            typed_call!(
                FAMILY,
                0x009a_8f00,
                super::projection::get_projected_point_for_target_ov4(
                    e,
                    Ptr::new(projected),
                    from,
                    target_location,
                    velocity,
                    speed_f32,
                    gravity_f32,
                    high
                )
            );
            let aim = PointArg::load(e, projected);
            let blocked = typed_call!(
                FAMILY,
                0x009a_6e90,
                calculate_projectile_los(
                    e,
                    attacker,
                    projectile,
                    speed_f32,
                    from,
                    aim,
                    Ptr::NULL,
                    Ptr::new(hit_reference),
                    Ptr::new(fraction)
                )
            );
            if !blocked
                || e.mem.u32(hit_reference) == target.addr()
                || !parity_even(
                    fcom(x87_load32(threshold_bits), x87_load32(e.mem.u32(fraction))),
                    0x05,
                )
            {
                aim.store(e, out.addr());
                return true;
            }
            attempt += 1;
        }
        e.mem.set_u8(high_arc.addr(), saved);
        false
    })
}

// Typed from 009a7940
/// `CombatUtilities::CalculateLOS` (Xbox PDB): tests whether the raised ray from `from` to `to`
/// in `attacker`'s cell hits nothing or hits `target`.
pub fn calculate_los(
    e: &mut Engine,
    attacker: Ptr,
    target: Ptr,
    from: Ptr,
    to: Ptr,
    _unused_5: u32,
    layer: u32,
) -> bool {
    const FRAME: u32 = 0x190;
    e.with_stack(FRAME, |e, frame| {
        let local = |offset: u32| frame.addr() + FRAME - offset;
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, NO_OP_OBJECT)
        );
        let layer = if layer == u32::MAX { 0x25 } else { layer };
        e.mem.set_u32(local(0x18), layer);
        let start = local(0x24);
        let end = local(0x30);
        copy_point(e, from.addr(), start);
        let raise = typed_call!(
            FAMILY,
            0x009a_7fa0,
            super::projection::get_attacker_firing_z_offset(e, attacker, true)
        );
        let raised_start = x87_add(x87_load32(raise.to_bits()), x87_m32(e.mem.u32(start + 8)));
        e.mem.set_u32(start + 8, x87_store32(raised_start));
        copy_point(e, to.addr(), end);
        if !target.is_null() {
            let raise = typed_call!(
                FAMILY,
                0x009a_8460,
                super::projection::get_target_firing_z_offset(e, target, 2, true)
            );
            let raised_end = x87_add(x87_load32(raise.to_bits()), x87_m32(e.mem.u32(end + 8)));
            e.mem.set_u32(end + 8, x87_store32(raised_end));
        }
        let pick = local(0xe0);
        let filter = local(0xe4);
        e.call(PICK_DATA_CONSTRUCT, &args![pick]);
        typed_call!(
            FAMILY,
            0x0093_1ed0,
            super::super::movement::controller_word(e, attacker, filter)
        );
        if !target.is_null() && e.vcall(target.addr(), 0xfc, &[]).bool() {
            let word = typed_call!(
                FAMILY,
                0x0093_1ed0,
                super::super::movement::controller_word(e, target, local(0xec))
            );
            e.mem.set_u32(filter, e.mem.u32(word));
        }
        let collector = local(0x170);
        typed_call!(
            FAMILY,
            0x009a_7bc0,
            construct_los_collector(e, Ptr::new(collector), layer, Ptr::new(filter))
        );
        e.call(PICK_DATA_SET_RAY_COLLECTOR, &args![pick, collector]);
        let word = typed_call!(
            FAMILY,
            0x0093_1ed0,
            super::super::movement::controller_word(e, attacker, local(0x174))
        );
        e.mem.set_u32(filter, e.mem.u32(word));
        e.call(FILTER_SET_LAYER, &args![filter, layer]);
        e.call(PICK_DATA_SET_FILTER, &args![pick, e.mem.u32(filter)]);
        e.call(PICK_DATA_SET_START, &args![pick, start]);
        e.call(PICK_DATA_SET_END, &args![pick, end]);
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, attacker.addr())
        );
        let hit = e.call(CELL_PICK, &args![cell, pick]).u32();
        let clear = if hit == 0 {
            true
        } else {
            let reference = typed_call!(
                scene::FAMILY,
                0x0056_f930,
                scene::helpers::reference_for_3d(e, hit)
            );
            !target.is_null() && reference == target.addr()
        };
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, NO_OP_OBJECT)
        );
        e.call(LOS_COLLECTOR_DESTRUCT, &args![collector]);
        clear
    })
}

// Typed from 009a7bc0
/// Constructs `CalculateLOS`'s ray collector at `this` with vtable `0104e1dc` and `layer`/`filter`.
pub fn construct_los_collector(e: &mut Engine, this: Ptr, layer: u32, filter: Ptr) -> Ptr {
    e.call(COLLECTOR_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), LOS_COLLECTOR_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, this.byte_add(0x70), 0)
    );
    e.call(COLLECTOR_INIT, &args![this, layer, filter]);
    this
}

// Typed from 009a7c40
/// Returns the float at `this + 0x6c` (quieted as by `FLD`).
pub fn float_at_6c(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x6c))))
}

// Typed from 009a7c60
/// Computes the ballistic launch angle for horizontal `distance`, vertical `height`, `speed`,
/// `gravity`, and arc choice (`high_arc`).
pub fn compute_ballistic_angle(
    e: &mut Engine,
    distance: f32,
    height: f32,
    speed: f32,
    gravity: f32,
    high_arc: bool,
) -> f32 {
    let speed_sq_bits = x87_store32(x87_mul(
        x87_load32(speed.to_bits()),
        x87_m32(speed.to_bits()),
    ));
    let speed_fourth = x87_mul(x87_load32(speed_sq_bits), x87_m32(speed_sq_bits));
    let two = f64::from_bits(e.mem.u64(DOUBLE_TWO));
    let grav_dist2 = x87_mul(
        x87_mul(x87_load32(gravity.to_bits()), x87_m32(distance.to_bits())),
        x87_m32(distance.to_bits()),
    );
    let height_term = x87_mul(
        x87_mul(x87_load32(height.to_bits()), two),
        x87_m32(speed_sq_bits),
    );
    let disc_bits = x87_store32(x87_sub(
        speed_fourth,
        x87_mul(x87_add(grav_dist2, height_term), x87_m32(gravity.to_bits())),
    ));
    let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
    if fcom(x87_load32(disc_bits), zero) & 0x41 != 0 {
        let quarter = f64::from_bits(e.mem.u64(DOUBLE_QUARTER));
        let angle_bits = x87_store32(x87_mul(x87_load32(e.mem.u32(FLOAT_PI)), quarter));
        return f32::from_bits(angle_bits);
    }
    let root = typed_call!(
        pathing::FAMILY,
        0x0045_79e0,
        pathing::point::root_of(e, f32::from_bits(x87_quiet_bits(disc_bits)))
    );
    let denom_low = x87_mul(x87_load32(distance.to_bits()), x87_m32(gravity.to_bits()));
    let low = f32::from_bits(x87_store32(x87_div(
        x87_sub(x87_load32(speed_sq_bits), x87_m32(root.to_bits())),
        denom_low,
    )));
    let denom_high = x87_mul(x87_load32(distance.to_bits()), x87_m32(gravity.to_bits()));
    let high_root = f32::from_bits(x87_store32(x87_div(
        x87_add(x87_load32(speed_sq_bits), x87_m32(root.to_bits())),
        denom_high,
    )));
    let slope = if high_arc {
        typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, low, high_root)
        )
    } else {
        typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, low, high_root)
        )
    };
    let slope_quiet = f32::from_bits(x87_quiet_bits(slope.to_bits()));
    e.call(ATAN_755660, &args![slope_quiet]).f32()
}

// Typed from 009a7d50
/// Computes the ballistic launch angle for a projectile over a 3D `offset` vector.
pub fn compute_projectile_angle_for_offset(
    e: &mut Engine,
    projectile: Ptr,
    offset: PointArg,
    speed: f32,
    high_arc: bool,
) -> f32 {
    e.with_stack(0xc, |e, point| {
        offset.store(e, point.addr());
        let height = f32::from_bits(x87_quiet_bits(offset.0[2]));
        e.mem.set_f32(point.addr() + 8, 0.0);
        let distance = typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, point.cast())
        );
        let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
        let mut speed_bits = speed.to_bits();
        if !parity_even(fcom(x87_load32(speed_bits), zero), 0x44) {
            speed_bits = e
                .call(PROJECTILE_VALUE_9669C0, &args![projectile])
                .f32()
                .to_bits();
        }
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, projectile.addr())
        );
        let gravity = f32::from_bits(scaled_projectile_gravity_bits(e, Ptr::new(base)));
        typed_call!(
            FAMILY,
            0x009a_7c60,
            compute_ballistic_angle(
                e,
                distance,
                height,
                f32::from_bits(x87_quiet_bits(speed_bits)),
                gravity,
                high_arc
            )
        )
    })
}

// Typed from 009a7dd0
/// Computes horizontal flight time `distance / (cos(angle) * speed)`.
pub fn compute_flight_time(e: &mut Engine, distance: f32, angle: f32, speed: f32) -> f32 {
    let angle_quiet = f32::from_bits(x87_quiet_bits(angle.to_bits()));
    let cos_val = e.call(COS_5B9E80, &args![angle_quiet]).f64();
    let denom = x87_fmul(X87Ext::load64(cos_val), super::m32_ext(speed.to_bits()));
    let time = x87_fdiv(super::m32_ext(distance.to_bits()), denom);
    f32::from_bits(time.store32())
}

// Typed from 009a7e00
/// `CombatUtilities::ComputeProjectileTime` (Xbox PDB): computes projectile flight time between
/// `from` and `to`.
pub fn compute_projectile_time(
    e: &mut Engine,
    projectile: Ptr,
    from: PointArg,
    to: PointArg,
    high_arc: bool,
    speed: f32,
) -> f32 {
    e.with_stack(0x24 + 0x18, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x24 - offset;
        let from_arg = frame.addr() + 0x24;
        let to_arg = from_arg + 0xc;
        from.store(e, from_arg);
        to.store(e, to_arg);
        let offset = local(0xc);
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(from_arg), Ptr::new(offset), Ptr::new(to_arg))
        );
        let mut speed_bits = speed.to_bits();
        let mut time_speed_bits = x87_quiet_bits(speed_bits);
        let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
        if !parity_even(fcom(x87_load32(speed_bits), zero), 0x44) {
            let raw = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, projectile)
            );
            time_speed_bits = x87_store32(raw);
        }
        let gravity_raw = e.call(PROJECTILE_GRAVITY, &args![projectile]).f64();
        if !parity_even(fcom(gravity_raw, zero), 0x44) {
            let distance = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            );
            let time_bits =
                x87_store32(x87_div(x87_load32(distance.to_bits()), x87_m32(speed_bits)));
            return f32::from_bits(time_bits);
        }
        if high_arc && !parity_even(fcom(x87_load32(speed_bits), zero), 0x44) {
            let value = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE)
            );
            speed_bits = x87_store32(x87_mul(x87_load32(speed_bits), x87_m32(e.mem.u32(value))));
        }
        let height = f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x4))));
        let distance = typed_call!(
            pathing::FAMILY,
            0x0058_9850,
            pathing::point::length_2d(e, Ptr::new(offset))
        );
        let gravity = f32::from_bits(scaled_projectile_gravity_bits(e, projectile));
        let angle = typed_call!(
            FAMILY,
            0x009a_7c60,
            compute_ballistic_angle(
                e,
                distance,
                height,
                f32::from_bits(x87_quiet_bits(speed_bits)),
                gravity,
                false
            )
        );
        typed_call!(
            FAMILY,
            0x009a_7dd0,
            compute_flight_time(
                e,
                distance,
                angle,
                f32::from_bits(x87_quiet_bits(time_speed_bits))
            )
        )
    })
}

// Typed from 009a7f00
/// Computes the maximum range of `projectile` at `speed` (or its default speed when `speed == 0`),
/// falling back to `float_at_6c` when lobbed or non-positive gravity.
pub fn compute_projectile_max_range(e: &mut Engine, projectile: Ptr, speed: f32) -> f32 {
    let range = typed_call!(FAMILY, 0x009a_7c40, float_at_6c(e, projectile));
    if typed_call!(FAMILY, 0x009a_7f80, is_projectile_lobbed(e, projectile)) {
        return range;
    }
    let gravity_raw = e.call(PROJECTILE_GRAVITY, &args![projectile]).f64();
    let gravity_bits = x87_store32(gravity_raw);
    let zero = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
    if !parity_even(fcom(x87_load32(gravity_bits), zero), 0x41) {
        return range;
    }
    let gravity_scaled = x87_store32(x87_mul(
        x87_load32(gravity_bits),
        x87_m32(e.mem.u32(GRAVITY_FACTOR)),
    ));
    let mut speed_bits = speed.to_bits();
    if !parity_even(fcom(x87_load32(speed_bits), zero), 0x44) {
        let default_speed = typed_call!(
            pathing::FAMILY,
            0x0069_ef80,
            pathing::search::request_radius(e, projectile)
        );
        speed_bits = x87_store32(default_speed);
    }
    let speed_sq = x87_mul(x87_load32(speed_bits), x87_m32(speed_bits));
    f32::from_bits(x87_store32(x87_div(speed_sq, x87_m32(gravity_scaled))))
}

// Typed from 009a7f80
/// Tests flag 1 on `this` (`004fd420(this, 1)`).
pub fn is_projectile_lobbed(e: &mut Engine, this: Ptr) -> bool {
    e.call(FLAG_TEST_4FD420, &args![this, 1u32]).bool()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009a_6e90,
            calculate_projectile_los(Ptr, Ptr, f32, PointArg, PointArg, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x009a_7580,
            check_projectile_arc(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32) -> bool
        ),
        entry!(
            0x009a_7670,
            check_projectile_arc_ov2(Ptr, Ptr, Ptr, PointArg, PointArg, PointArg, Ptr, Ptr, f32)
                -> bool
        ),
        entry!(
            0x009a_7940,
            calculate_los(Ptr, Ptr, Ptr, Ptr, u32, u32) -> bool
        ),
        entry!(0x009a_7bc0, construct_los_collector(Ptr, u32, Ptr) -> Ptr),
        entry!(0x009a_7c40, float_at_6c(Ptr) -> f32),
        entry!(
            0x009a_7c60,
            compute_ballistic_angle(f32, f32, f32, f32, bool) -> f32
        ),
        entry!(
            0x009a_7d50,
            compute_projectile_angle_for_offset(Ptr, PointArg, f32, bool) -> f32
        ),
        entry!(0x009a_7dd0, compute_flight_time(f32, f32, f32) -> f32),
        entry!(
            0x009a_7e00,
            compute_projectile_time(Ptr, PointArg, PointArg, bool, f32) -> f32
        ),
        entry!(
            0x009a_7f00,
            compute_projectile_max_range(Ptr, f32) -> f32
        ),
        entry!(0x009a_7f80, is_projectile_lobbed(Ptr) -> bool),
    ]
}
