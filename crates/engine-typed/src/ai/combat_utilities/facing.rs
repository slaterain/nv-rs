//! Facing, distance, weapon reach, hit-cone and firing-arc functions (`009a64d0`..`009a6d70`).

use super::super::FAMILY;
use super::{copy_point, fcom, parity_even, PointArg};
use crate::{animation, cell_refs, dispatch, draw_f, extra_data, game_update, magic, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `0048f7f0` (thiscall on `AnimData`): returns current animation sequence data (`+0x74`).
const ANIMATION_SEQUENCE_DATA: u32 = 0x0048_f7f0;
/// `004aae30` (cdecl: node, name): finds a named child node.
const FIND_NODE: u32 = 0x004a_ae30;
/// `ClampAngle` (`004b1480`, cdecl, one float).
const CLAMP_ANGLE: u32 = 0x004b_1480;
/// `GetUnclampedZAngleFromVector` (`004b1550`, cdecl, one `NiPoint3*`).
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
/// `004b15e0` (cdecl: angle, angle, `float*`): angle difference.
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
/// `TESObjectREFR::GetDistanceFromReference` (`005723b0`, thiscall: other, flag1, flag2).
const REFR_GET_DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
/// `006447f0` (thiscall on a weapon): reach factor float.
const WEAPON_VALUE_6447F0: u32 = 0x0064_47f0;
/// `CombatFormulas::CalcWeaponReach` (`006463e0`, cdecl, one float).
const CALC_WEAPON_REACH: u32 = 0x0064_63e0;
/// `Actor::GetForwardLength` (`008be420`, thiscall).
const ACTOR_GET_FORWARD_LENGTH: u32 = 0x008b_e420;
/// `008e26a0` (thiscall on what vtable slot `0x428` returns): angle in degrees.
const PROCESS_ANGLE_8E26A0: u32 = 0x008e_26a0;
/// `MobileObject::GetActualHeading` (`00936da0`, thiscall).
const MOBILE_GET_ACTUAL_HEADING: u32 = 0x0093_6da0;
/// `00963730` (thiscall on the player).
const PLAYER_963730: u32 = 0x0096_3730;
/// `00965620` (thiscall on the player, seven words).
const PLAYER_965620: u32 = 0x0096_5620;

/// Player character pointer (`PlayerCharacter*`).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// Zero `NiPoint3` in `.bss`.
const ZERO_POINT: u32 = 0x011f_426c;
/// `"ProjectileNode"`.
const PROJECTILE_NODE_NAME: u32 = 0x0102_cb10;

/// `double` `3.4028234663852886e38` (`FLT_MAX`).
const DOUBLE_FLT_MAX: u32 = 0x0102_31b0;
/// `double` `-1.0`.
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
/// `double` `0.5`.
const DOUBLE_HALF: u32 = 0x0101_1588;
/// `double` `0.01745329238474369` (pi / 180 as a float).
const DOUBLE_DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// `double` `57.2957763671875` (180 / pi as a float).
const DOUBLE_RADIANS_TO_DEGREES: u32 = 0x0102_f248;
/// `double` `128.0`.
const DOUBLE_128: u32 = 0x0102_e430;
/// `double` `180.0`.
const DOUBLE_180: u32 = 0x0104_ed58;
/// `double` `360.0`.
const DOUBLE_360: u32 = 0x0103_c348;
/// `double` `3.0`.
const DOUBLE_3: u32 = 0x0102_1928;
/// `double` `6.2831854820251465` (`2pi` as a float).
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
/// `float` `1.1754944e-38` (`FLT_MIN`).
const FLOAT_FLT_MIN: u32 = 0x0102_efc4;

/// `fAICombatSlopeDifference`.
const SETTING_AI_COMBAT_SLOPE_DIFFERENCE: u32 = 0x011c_e4a0;
/// `fCombatOverheadHitConeAngle`.
const SETTING_COMBAT_OVERHEAD_HIT_CONE_ANGLE: u32 = 0x011c_eb80;
/// `fCombatSweepHitConeAngle`.
const SETTING_COMBAT_SWEEP_HIT_CONE_ANGLE: u32 = 0x011c_fa04;
/// `fCombatUppercutHitConeAngle`.
const SETTING_COMBAT_UPPERCUT_HIT_CONE_ANGLE: u32 = 0x011c_fe44;
/// `fCombatHitConeAngle`.
const SETTING_COMBAT_HIT_CONE_ANGLE: u32 = 0x011c_fa58;
/// `fCombatDeadActorHitConeMult`.
const SETTING_COMBAT_DEAD_ACTOR_HIT_CONE_MULT: u32 = 0x011c_fda4;

/// `TESObjectREFR::IsActor` (vtable slot `+0x100`).
#[inline]
fn is_actor(e: &mut Engine, reference: Ptr) -> bool {
    e.vcall(reference.addr(), 0x100, &[]).bool()
}

/// Computes `vcall(reference, slot, scratch).z + z_bits` as `u32` bits.
fn bound_z_plus(e: &mut Engine, reference: Ptr, slot: u32, scratch: u32, z_bits: u32) -> u32 {
    let bound = e.vcall(reference.addr(), slot, &args![scratch]).u32();
    x87_store32(x87_add(
        x87_load32(e.mem.u32(bound.wrapping_add(8))),
        x87_m32(z_bits),
    ))
}

/// Computes one reference's extent (`Actor::GetForwardLength`, or `scale * bound.y`).
fn reference_extent(e: &mut Engine, reference: Ptr, bound_scratch: u32) -> f64 {
    if is_actor(e, reference) {
        e.call(ACTOR_GET_FORWARD_LENGTH, &args![reference]).st0
    } else {
        let bound = e
            .vcall(reference.addr(), 0x1dc, &args![bound_scratch])
            .u32();
        let scale = typed_call!(
            cell_refs::FAMILY,
            0x0056_7400,
            cell_refs::refr_ownership::scale(e, reference.addr())
        );
        x87_mul(
            x87_load32(scale.to_bits()),
            x87_m32(e.mem.u32(bound.wrapping_add(4))),
        )
    }
}

/// Checks whether one axis (`z` or `x`) of `angles` lies within `arc * 0.5` of `actor_angle`.
fn axis_within_arc(
    e: &mut Engine,
    arc: f32,
    actor_angle: f64,
    actor_angle_slot: u32,
    projected_angle_slot: u32,
    zero_out_slot: u32,
    diff_abs_slot: u32,
) -> bool {
    e.mem.set_u32(actor_angle_slot, x87_store32(actor_angle));
    let projected = f32::from_bits(x87_quiet_bits(e.mem.u32(projected_angle_slot)));
    let clamped = e.call(CLAMP_ANGLE, &args![projected]).st0;
    e.mem.set_u32(projected_angle_slot, x87_store32(clamped));
    e.mem.set_u32(zero_out_slot, 0);
    let actor_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(actor_angle_slot)));
    let clamped_f32 = f32::from_bits(x87_quiet_bits(e.mem.u32(projected_angle_slot)));
    let diff = e
        .call(
            ANGLE_DIFFERENCE,
            &args![actor_f32, clamped_f32, zero_out_slot],
        )
        .st0;
    let abs_diff = typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, f32::from_bits(x87_store32(diff)))
    );
    e.mem.set_u32(diff_abs_slot, abs_diff.to_bits());
    let half = e.mem.f64(DOUBLE_HALF);
    let half_arc = x87_mul(x87_load32(arc.to_bits()), half);
    fcom(x87_load32(e.mem.u32(diff_abs_slot)), half_arc) & 0x41 != 0
}

// Typed from 009a64d0
/// `CombatUtilities::GetDistanceBetweenFacingActors` (Xbox PDB): the distance between the two
/// references (`GetDistanceFromReference`), less their extents (`get_attacker_target_extent_sum`).
/// Unless the distance is `FLT_MAX`: when both are actors that either both have byte `+0x14d` set
/// or (`level_check` set) differ in height by at most `fAICombatSlopeDifference`, and their
/// vertical spans overlap, the horizontal distance between their positions is used instead.
pub fn get_distance_between_facing_actors(
    e: &mut Engine,
    attacker: Ptr,
    target: Ptr,
    level_check: bool,
) -> f32 {
    if target.is_null() {
        return 0.0;
    }
    e.with_stack(0xa8, |e, frame| {
        let local = |offset: u32| frame.addr() + 0xa8 - offset;
        let distance = e
            .call(
                REFR_GET_DISTANCE_FROM_REFERENCE,
                &args![attacker, target, 0u32, 0u32],
            )
            .st0;
        e.mem.set_u32(local(0x8), x87_store32(distance));
        let flt_max = e.mem.f64(DOUBLE_FLT_MAX);
        if !parity_even(fcom(x87_load32(e.mem.u32(local(0x8))), flt_max), 0x44) {
            return f32::from_bits(x87_quiet_bits(e.mem.u32(local(0x8))));
        }
        'facing: {
            if !is_actor(e, attacker) || !is_actor(e, target) {
                break 'facing;
            }
            if attacker.is_null() || target.is_null() {
                break 'facing;
            }
            let both_flagged = typed_call!(
                dispatch::FAMILY,
                0x005a_2030,
                dispatch::refs::byte_14d(e, attacker)
            ) != 0
                && typed_call!(
                    dispatch::FAMILY,
                    0x005a_2030,
                    dispatch::refs::byte_14d(e, target)
                ) != 0;
            let attacker_position = e.vcall(attacker.addr(), 0x1f4, &[]).u32();
            copy_point(e, attacker_position, local(0x2c));
            let target_position = e.vcall(target.addr(), 0x1f4, &[]).u32();
            copy_point(e, target_position, local(0x44));
            copy_point(e, local(0x2c), local(0x38));
            copy_point(e, local(0x44), local(0x20));
            if !both_flagged {
                if !level_check {
                    break 'facing;
                }
                let height_diff = x87_store32(x87_sub(
                    x87_load32(e.mem.u32(local(0x30))),
                    x87_m32(e.mem.u32(local(0x18))),
                ));
                e.mem.set_u32(local(0x9c), height_diff);
                let abs_diff = typed_call!(
                    magic::FAMILY,
                    0x0040_8860,
                    magic::effect_setting::float_abs(
                        e,
                        f32::from_bits(x87_quiet_bits(height_diff))
                    )
                );
                let slope_addr = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_AI_COMBAT_SLOPE_DIFFERENCE)
                );
                let slope = x87_load32(e.mem.u32(slope_addr));
                if parity_even(fcom(slope, f64::from(abs_diff)), 0x41) {
                    break 'facing;
                }
            }
            e.mem.set_u32(local(0x30), 0);
            e.mem.set_u32(local(0x18), 0);
            let attacker_z_bits = e.mem.u32(local(0x24));
            let target_z_bits = e.mem.u32(local(0x3c));
            let attacker_top = bound_z_plus(e, attacker, 0x1dc, local(0x70), attacker_z_bits);
            e.mem.set_u32(local(0x54), attacker_top);
            let attacker_bottom = bound_z_plus(e, attacker, 0x1d8, local(0x7c), attacker_z_bits);
            e.mem.set_u32(local(0x4c), attacker_bottom);
            let target_top = bound_z_plus(e, target, 0x1dc, local(0x88), target_z_bits);
            e.mem.set_u32(local(0x50), target_top);
            let target_bottom = bound_z_plus(e, target, 0x1d8, local(0x94), target_z_bits);
            e.mem.set_u32(local(0x48), target_bottom);
            let a_top = x87_load32(attacker_top);
            let a_bot = x87_load32(attacker_bottom);
            let t_top = x87_load32(target_top);
            let t_bot = x87_load32(target_bottom);
            let overlaps = (fcom(t_top, a_top) & 0x01 == 0
                && !parity_even(fcom(t_bot, a_top), 0x41))
                || (fcom(t_top, a_bot) & 0x01 == 0 && !parity_even(fcom(t_bot, a_bot), 0x41));
            if !overlaps {
                break 'facing;
            }
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(local(0x38)),
                    Ptr::new(local(0x60)),
                    Ptr::new(local(0x20))
                )
            );
            let flat = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(local(0x60)))
            );
            e.mem.set_u32(local(0x64), flat.to_bits());
            e.mem.set_u32(local(0x8), x87_quiet_bits(flat.to_bits()));
        }
        let extents = typed_call!(
            FAMILY,
            0x009a_6770,
            get_attacker_target_extent_sum(e, attacker, target)
        );
        e.mem.set_u32(local(0x4), extents.to_bits());
        let diff = x87_store32(x87_sub(
            x87_load32(e.mem.u32(local(0x8))),
            x87_m32(e.mem.u32(local(0x4))),
        ));
        e.mem.set_u32(local(0xa8), diff);
        f32::from_bits(diff)
    })
}

// Typed from 009a6770
/// `CombatUtilities::GetAttackerTargetExtentSum` (Xbox PDB): the extent of the attacker plus
/// that of the target (when present). An actor's extent is `Actor::GetForwardLength`; another
/// reference's is its scale times the y component of vtable `+0x1dc`.
pub fn get_attacker_target_extent_sum(e: &mut Engine, attacker: Ptr, target: Ptr) -> f32 {
    e.with_stack(0x18, |e, buffers| {
        let mut sum_bits = x87_store32(reference_extent(e, attacker, buffers.addr()));
        if !target.is_null() {
            let extent = reference_extent(e, target, buffers.addr() + 0xc);
            sum_bits = x87_store32(x87_add(extent, x87_m32(sum_bits)));
        }
        f32::from_bits(x87_quiet_bits(sum_bits))
    })
}

// Typed from 009a6830
/// `CombatUtilities::ComputeFaceTargetDistance` (Xbox PDB): half the reach plus the two extents,
/// clamped to at least 0. A reach of `-1` selects the attacker's current weapon reach.
pub fn compute_face_target_distance(e: &mut Engine, attacker: Ptr, target: Ptr, reach: f32) -> f32 {
    let extents = typed_call!(
        FAMILY,
        0x009a_6770,
        get_attacker_target_extent_sum(e, attacker, target)
    );
    let mut reach_bits = reach.to_bits();
    let minus_one = e.mem.f64(DOUBLE_MINUS_ONE);
    if !parity_even(fcom(x87_load32(reach_bits), minus_one), 0x44) {
        let weapon = typed_call!(
            FAMILY,
            0x008a_1710,
            super::super::actor_update::current_weapon(e, attacker)
        );
        reach_bits = typed_call!(
            FAMILY,
            0x009a_69c0,
            get_weapon_reach(e, attacker, Ptr::new(weapon))
        )
        .to_bits();
    }
    let half = e.mem.f64(DOUBLE_HALF);
    let dist_bits = x87_store32(x87_mul(x87_load32(reach_bits), half));
    let dist_bits = x87_store32(x87_add(x87_load32(dist_bits), x87_m32(extents.to_bits())));
    typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, f32::from_bits(x87_quiet_bits(dist_bits)), 0.0)
    )
}

// Typed from 009a68b0
/// `CombatUtilities::ComputeFaceTargetLocation` (Xbox PDB): writes `from + direction * distance`
/// into `result` and returns `result`.
pub fn compute_face_target_location(
    e: &mut Engine,
    result: Ptr,
    actor: Ptr,
    target: Ptr,
    from: Ptr,
    reach: f32,
) -> Ptr {
    e.with_stack(0x18, |e, locals| {
        let direction = locals.addr();
        let unused = locals.addr() + 0xc;
        copy_point(e, ZERO_POINT, direction);
        let target_actor = if is_actor(e, target) {
            target
        } else {
            Ptr::NULL
        };
        let process = e.vcall(actor.addr(), 0x428, &[]).ptr::<()>();
        let mut turned = false;
        if !process.is_null()
            && !target_actor.is_null()
            && typed_call!(
                FAMILY,
                0x009a_9a20,
                super::sectors::assign_melee_attack_sectors(e, target_actor, actor)
            )
        {
            let angle = e.call(PROCESS_ANGLE_8E26A0, &args![process]).st0;
            let angle_bits = x87_store32(angle);
            let to_radians = e.mem.f64(DOUBLE_DEGREES_TO_RADIANS);
            let radians_bits = x87_store32(x87_mul(x87_load32(angle_bits), to_radians));
            typed_call!(
                extra_data::FAMILY,
                0x0041_69a0,
                extra_data::records::sincos(
                    e,
                    f32::from_bits(x87_quiet_bits(radians_bits)),
                    direction,
                    direction + 4,
                )
            );
            turned = true;
        }
        if !turned {
            let position = e.vcall(actor.addr(), 0x1f4, &[]).u32();
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(position),
                    Ptr::new(unused),
                    Ptr::new(from.addr())
                )
            );
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(unused))
            );
        }
        let distance = typed_call!(
            FAMILY,
            0x009a_6830,
            compute_face_target_distance(e, actor, target, reach)
        );
        typed_call!(
            pathing::FAMILY,
            0x0043_9180,
            pathing::point::scale_by(e, Ptr::new(direction), distance)
        );
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                Ptr::new(from.addr()),
                Ptr::new(result.addr()),
                Ptr::new(direction)
            )
        );
        result
    })
}

// Typed from 009a69c0
/// `CombatUtilities::GetWeaponReach` (Xbox PDB): the reference's scale times a reach (without a
/// weapon: vtable `+0x380`; non-melee weapon: `128.0`; melee weapon: `CalcWeaponReach` of the
/// weapon's `006447f0` value).
pub fn get_weapon_reach(e: &mut Engine, actor: Ptr, weapon: Ptr) -> f32 {
    let scale = typed_call!(
        cell_refs::FAMILY,
        0x0056_7400,
        cell_refs::refr_ownership::scale(e, actor.addr())
    );
    let scale_bits = x87_quiet_bits(scale.to_bits());
    if weapon.is_null() {
        let reach = e.vcall(actor.addr(), 0x380, &[]).st0;
        return f32::from_bits(x87_store32(x87_mul(reach, x87_m32(scale_bits))));
    }
    if !typed_call!(
        game_update::FAMILY,
        0x0064_50c0,
        game_update::readers::is_melee(e, weapon.addr())
    ) {
        let default_reach = e.mem.f64(DOUBLE_128);
        return f32::from_bits(x87_store32(x87_mul(x87_load32(scale_bits), default_reach)));
    }
    let value = e.call(WEAPON_VALUE_6447F0, &args![weapon]).st0;
    let reach = e
        .call(
            CALC_WEAPON_REACH,
            &args![f32::from_bits(x87_store32(value))],
        )
        .st0;
    f32::from_bits(x87_store32(x87_mul(reach, x87_m32(scale_bits))))
}

// Typed from 009a6a40
/// Hit cone angle setting for an attack animation group: `0x5c`/`0x5d` use
/// `fCombatOverheadHitConeAngle`, `0x5e..=0x60` use `fCombatSweepHitConeAngle`, `0x61` uses
/// `fCombatUppercutHitConeAngle`, and anything else uses `fCombatHitConeAngle`.
pub fn hit_cone_angle_for_attack_group(e: &mut Engine, group: i32) -> f32 {
    // Switch jump table at `009a6ac0` for 0x5c..=0x61 (after range check 0x5c..=0x66).
    let setting = match group {
        0x5c | 0x5d => SETTING_COMBAT_OVERHEAD_HIT_CONE_ANGLE,
        0x5e..=0x60 => SETTING_COMBAT_SWEEP_HIT_CONE_ANGLE,
        0x61 => SETTING_COMBAT_UPPERCUT_HIT_CONE_ANGLE,
        _ => SETTING_COMBAT_HIT_CONE_ANGLE,
    };
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    f32::from_bits(x87_quiet_bits(e.mem.u32(value)))
}

// Typed from 009a6ae0
/// Whether `target` is inside `actor`'s hit cone, optionally writing the absolute angle
/// difference (in degrees) to `angle_out`.
pub fn is_target_in_hit_cone(e: &mut Engine, actor: Ptr, target: Ptr, angle_out: Ptr) -> bool {
    e.with_stack(0x48, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x48 - offset;
        let mut inside = false;
        let mut group: u32 = 0x1a;
        let player: u32 = e.global(PLAYER_CHARACTER);
        if actor.addr() == player
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(object, 0x3e8, &[]).u32() != 0 {
                let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let animation = e.vcall(object, 0x3e8, &[]).u32();
                if e.call(ANIMATION_SEQUENCE_DATA, &args![animation]).u32() != 0 {
                    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let animation = e.vcall(object, 0x3e8, &[]).u32();
                    let entry = e.call(ANIMATION_SEQUENCE_DATA, &args![animation]).u32();
                    group = typed_call!(
                        animation::FAMILY,
                        0x005f_2420,
                        animation::anim_group::kind(e, Ptr::new(entry))
                    );
                }
            }
        }
        let actor_position = e.vcall(actor.addr(), 0x1f4, &[]).u32();
        let target_position = e.vcall(target.addr(), 0x1f4, &[]).u32();
        let offset = local(0x1c);
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                Ptr::new(target_position),
                Ptr::new(offset),
                Ptr::new(actor_position)
            )
        );
        let direction = e
            .call(GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR, &args![offset])
            .st0;
        e.mem.set_u32(local(0x24), x87_store32(direction));
        e.mem.set_u32(local(0x8), 0);
        let player: u32 = e.global(PLAYER_CHARACTER);
        if actor.addr() == player {
            e.mem.set_u32(local(0x30), 0);
            e.mem.set_u32(local(0x28), 0);
            let player: u32 = e.global(PLAYER_CHARACTER);
            let root = typed_call!(
                FAMILY,
                0x0095_0bb0,
                super::super::actor_update::player_3d(e, Ptr::new(player), 0u8)
            );
            let node = e.call(FIND_NODE, &args![root, PROJECTILE_NODE_NAME]).u32();
            e.mem.set_u32(local(0x2c), node);
            let flt_min = f32::from_bits(x87_quiet_bits(e.mem.u32(FLOAT_FLT_MIN)));
            let player: u32 = e.global(PLAYER_CHARACTER);
            e.call(
                PLAYER_965620,
                &args![
                    player,
                    0u32,
                    node,
                    local(0x30),
                    local(0x28),
                    0u32,
                    flt_min,
                    flt_min
                ],
            );
            let player: u32 = e.global(PLAYER_CHARACTER);
            if e.call(PLAYER_963730, &args![player]).u32() != 0 {
                e.mem
                    .set_u32(local(0x8), x87_quiet_bits(e.mem.u32(local(0x30))));
            }
        }
        let heading = e.vcall(actor.addr(), 0x2bc, &args![0u32]).st0;
        let sum = x87_add(heading, x87_m32(e.mem.u32(local(0x8))));
        let diff_bits = x87_store32(x87_sub(sum, x87_m32(e.mem.u32(local(0x24)))));
        e.mem.set_u32(local(0x44), diff_bits);
        let abs_diff = typed_call!(
            magic::FAMILY,
            0x0040_8860,
            magic::effect_setting::float_abs(e, f32::from_bits(x87_quiet_bits(diff_bits)))
        );
        let to_degrees = e.mem.f64(DOUBLE_RADIANS_TO_DEGREES);
        let angle_bits = x87_store32(x87_mul(x87_load32(abs_diff.to_bits()), to_degrees));
        e.mem.set_u32(local(0x20), angle_bits);
        let half_turn = e.mem.f64(DOUBLE_180);
        if fcom(x87_load32(e.mem.u32(local(0x20))), half_turn) & 0x41 == 0 {
            let full_turn = e.mem.f64(DOUBLE_360);
            let wrapped_bits = x87_store32(x87_sub(x87_load32(e.mem.u32(local(0x20))), full_turn));
            e.mem.set_u32(local(0x48), wrapped_bits);
            let folded = typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, f32::from_bits(x87_quiet_bits(wrapped_bits)))
            );
            e.mem.set_u32(local(0x20), folded.to_bits());
        }
        e.mem.set_u32(local(0x4), 0);
        let player: u32 = e.global(PLAYER_CHARACTER);
        if actor.addr() == player {
            #[allow(clippy::cast_possible_wrap)]
            let cone = typed_call!(
                FAMILY,
                0x009a_6a40,
                hit_cone_angle_for_attack_group(e, group as i32)
            );
            e.mem.set_u32(local(0x4), cone.to_bits());
        } else {
            let value = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_COMBAT_HIT_CONE_ANGLE)
            );
            e.mem.set_u32(local(0x4), x87_quiet_bits(e.mem.u32(value)));
        }
        let distance = typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, Ptr::new(offset))
        );
        let near = e.mem.f64(DOUBLE_128);
        if !parity_even(fcom(x87_load32(distance.to_bits()), near), 0x05) {
            let three = e.mem.f64(DOUBLE_3);
            let scaled = x87_store32(x87_mul(x87_load32(e.mem.u32(local(0x4))), three));
            e.mem.set_u32(local(0x4), scaled);
        }
        let angle = x87_load32(e.mem.u32(local(0x20)));
        if fcom(x87_load32(e.mem.u32(local(0x4))), angle) & 0x01 == 0 {
            inside = true;
        } else if is_actor(e, target) && e.vcall(target.addr(), 0x22c, &args![0u32]).bool() {
            let value = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_COMBAT_DEAD_ACTOR_HIT_CONE_MULT)
            );
            let scaled = x87_store32(x87_mul(
                x87_load32(e.mem.u32(local(0x4))),
                x87_m32(e.mem.u32(value)),
            ));
            e.mem.set_u32(local(0x4), scaled);
            if fcom(x87_load32(scaled), angle) & 0x01 == 0 {
                inside = true;
            }
        }
        if !angle_out.is_null() {
            e.mem
                .set_u32(angle_out.addr(), x87_quiet_bits(e.mem.u32(local(0x20))));
        }
        inside
    })
}

// Typed from 009a6d70
/// `CombatUtilities::IsTargetWithinFiringArc` (Xbox PDB): whether the angles to `point`
/// (`GetAngleToProjectedPoint`) are within half of each arc around the actor's heading and
/// looking angle. An arc that is not below `2pi` is not checked.
pub fn is_target_within_firing_arc(
    e: &mut Engine,
    actor: Ptr,
    point: Ptr,
    horizontal_arc: f32,
    vertical_arc: f32,
) -> bool {
    e.with_stack(0x24, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x24 - offset;
        let angles = local(0xc);
        let target = PointArg::load(e, point.addr());
        typed_call!(
            FAMILY,
            0x009a_88e0,
            super::projection::get_angle_to_projected_point(e, Ptr::new(angles), actor, target)
        );
        let two_pi = e.mem.f64(DOUBLE_TWO_PI);
        if !parity_even(fcom(x87_load32(horizontal_arc.to_bits()), two_pi), 0x05) {
            let heading = e.call(MOBILE_GET_ACTUAL_HEADING, &args![actor]).st0;
            if !axis_within_arc(
                e,
                horizontal_arc,
                heading,
                local(0x18),
                local(0x4),
                local(0x10),
                local(0x14),
            ) {
                return false;
            }
        }
        if !parity_even(fcom(x87_load32(vertical_arc.to_bits()), two_pi), 0x05) {
            let looking = typed_call!(
                FAMILY,
                0x0093_1d70,
                super::super::movement::looking(e, actor)
            );
            if !axis_within_arc(
                e,
                vertical_arc,
                looking,
                local(0x24),
                local(0xc),
                local(0x1c),
                local(0x20),
            ) {
                return false;
            }
        }
        true
    })
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009a_64d0,
            get_distance_between_facing_actors(Ptr, Ptr, bool) -> f32
        ),
        entry!(
            0x009a_6770,
            get_attacker_target_extent_sum(Ptr, Ptr) -> f32
        ),
        entry!(
            0x009a_6830,
            compute_face_target_distance(Ptr, Ptr, f32) -> f32
        ),
        entry!(
            0x009a_68b0,
            compute_face_target_location(Ptr, Ptr, Ptr, Ptr, f32) -> Ptr
        ),
        entry!(0x009a_69c0, get_weapon_reach(Ptr, Ptr) -> f32),
        entry!(0x009a_6a40, hit_cone_angle_for_attack_group(i32) -> f32),
        entry!(0x009a_6ae0, is_target_in_hit_cone(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x009a_6d70,
            is_target_within_firing_arc(Ptr, Ptr, f32, f32) -> bool
        ),
    ]
}
