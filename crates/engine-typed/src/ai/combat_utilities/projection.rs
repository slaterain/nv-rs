//! Firing locations, target velocity, angles and target projection (`009a7fa0`..`009a8f00`).

use super::super::FAMILY;
use super::{copy_point, fcom, parity_even, PointArg};
use crate::{
    cell_refs, dispatch, draw, extra_data, game_update, interface, multibound, pathing, scene,
};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Pointer to `PlayerCharacter`.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// Shared zero `NiPoint3` in `.bss`.
const ZERO_POINT: u32 = 0x011f_426c;
/// Minimum distance a projected point is pushed out from the origin (`1024.0f32`).
const MIN_PROJECTION_DISTANCE: u32 = 0x011a_5594;
/// Projectile gravity scale factor.
const GRAVITY_FACTOR: u32 = 0x011f_1c00;

/// Double constants in `.rdata`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_QUARTER: u32 = 0x0102_90b0;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_THREE_QUARTERS: u32 = 0x0101_de30;
const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
const DOUBLE_TENTH: u32 = 0x0101_ffa0;
const DOUBLE_HALF_PI: u32 = 0x0103_0f38;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_MINUS_PI: u32 = 0x0101_ff58;
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
const DOUBLE_8192: u32 = 0x0108_4d28;

/// Game settings read by projection helpers.
const SETTING_COMBAT_SPLASH_DAMAGE_MAX_SPEED: u32 = 0x011c_ebd4;
const SETTING_COMBAT_SPLASH_DAMAGE_MIN_RADIUS: u32 = 0x011c_f270;
const SETTING_COMBAT_SPLASH_DAMAGE_MIN_DAMAGE: u32 = 0x011c_eb5c;
const SETTING_AIMING_NUM_ITERATIONS: u32 = 0x011c_fc08;

/// Non-native external callees.
const WEAPON_TYPE_446390: u32 = 0x0044_6390;
const POINT_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const EXPLOSION_GET_RADIUS: u32 = 0x0047_7900;
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
const ASIN: u32 = 0x004b_54c0;
const WEAPON_FLAG_4C0C30: u32 = 0x004c_0c30;
const PROJECTILE_EXPLOSION: u32 = 0x004f_d3c0;
const ACTOR_FLAG_579670: u32 = 0x0057_9670;
const TRIG_TAN: u32 = 0x0057_dd70;
const EXPLOSION_DAMAGE: u32 = 0x006a_78f0;
const ACTOR_GET_SNEAK_HEIGHT: u32 = 0x0088_54d0;
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
const PROJECTILE_GRAVITY: u32 = 0x0096_6980;
const CONTROLLER_GET_TARGET_SEGMENT_IN_VIEW: u32 = 0x0098_1920;

/// Returns `true` when `reference` is an actor (vtable `+0x100`).
#[inline]
fn is_actor(e: &mut Engine, reference: Ptr) -> bool {
    e.vcall(reference.addr(), 0x100, &[]).bool()
}

/// Computes `sneaking` and the actor's quieted height bits (`GetSneakHeight(0)` or `GetHeight`).
fn actor_height(e: &mut Engine, actor: Ptr, standing: bool) -> (bool, u32) {
    let sneaking = typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, actor.addr())
    ) && !standing;
    let height = if sneaking {
        e.call(ACTOR_GET_SNEAK_HEIGHT, &args![actor, 0u32]).f32()
    } else {
        typed_call!(
            FAMILY,
            0x0088_53a0,
            super::super::actor_update::height(e, actor)
        )
    };
    (sneaking, x87_quiet_bits(height.to_bits()))
}

/// Computes `top.z - bottom.z` from vtable `+0x1dc` and `+0x1d8` for a non-actor reference.
fn reference_z_span(e: &mut Engine, reference: Ptr) -> f64 {
    e.with_stack(0x18, |e, buffers| {
        let top = e
            .vcall(reference.addr(), 0x1dc, &args![buffers.addr()])
            .u32();
        let bottom = e
            .vcall(reference.addr(), 0x1d8, &args![buffers.addr() + 0xc])
            .u32();
        x87_sub(
            x87_load32(e.mem.u32(top + 8)),
            x87_m32(e.mem.u32(bottom + 8)),
        )
    })
}

/// Writes `reference`'s position (vtable `+0x1f4`) raised by `GetAttackerFiringZOffset(false)` to
/// `result`.
fn raised_position(e: &mut Engine, result: Ptr, reference: Ptr) -> Ptr {
    let position = e.vcall(reference.addr(), 0x1f4, &[]).u32();
    let point = PointArg::load(e, position);
    let raise = typed_call!(
        FAMILY,
        0x009a_7fa0,
        get_attacker_firing_z_offset(e, reference, false)
    );
    let z = x87_store32(x87_add(x87_load32(raise.to_bits()), x87_m32(point.0[2])));
    PointArg([point.0[0], point.0[1], z]).store(e, result.addr());
    result
}

/// Folds the `f32` bit pattern `bits` into `(-pi, pi]` matching the executable's `FCOMP` branches.
fn wrap_angle(e: &Engine, bits: u32) -> u32 {
    let angle = x87_load32(bits);
    let minus_pi = e.mem.f64(DOUBLE_MINUS_PI);
    let pi = e.mem.f64(DOUBLE_PI);
    let two_pi = e.mem.f64(DOUBLE_TWO_PI);
    if !parity_even(fcom(angle, minus_pi), 0x41) {
        x87_store32(x87_add(angle, two_pi))
    } else if fcom(angle, pi) & 0x41 == 0 {
        x87_store32(x87_sub(angle, two_pi))
    } else {
        bits
    }
}

/// Computes `base + direction * factor` using `NiPoint3::operator*` (`0045bb20`) and
/// `NiPoint3::operator+` (`00439e90`).
fn add_scaled(
    e: &mut Engine,
    base: u32,
    direction: u32,
    factor: f32,
    scaled_buf: u32,
    sum_buf: u32,
) -> u32 {
    let scaled = typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, Ptr::new(direction), Ptr::new(scaled_buf), factor)
    );
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, Ptr::new(base), Ptr::new(sum_buf), scaled)
    )
    .addr()
}

// Typed from 009a7fa0
/// `CombatUtilities::GetAttackerFiringZOffset` (Xbox PDB): three quarters of an actor's height
/// (sneak height when sneaking and `!standing`), or half the bounding z-span for other references.
pub fn get_attacker_firing_z_offset(e: &mut Engine, actor: Ptr, standing: bool) -> f32 {
    if is_actor(e, actor) {
        let (_, height_bits) = actor_height(e, actor, standing);
        let three_quarters = e.mem.f64(DOUBLE_THREE_QUARTERS);
        return f32::from_bits(x87_store32(x87_mul(
            x87_load32(height_bits),
            three_quarters,
        )));
    }
    let span = reference_z_span(e, actor);
    let half = e.mem.f64(DOUBLE_HALF);
    f32::from_bits(x87_store32(x87_mul(span, half)))
}

// Typed from 009a8050
/// `CombatUtilities::GetAttackerFiringLocation` (Xbox PDB): the projectile/biped node's world
/// translation when the actor has no weapon or a ranged weapon with such a node, else the raised
/// position.
pub fn get_attacker_firing_location(e: &mut Engine, result: Ptr, actor: Ptr) -> Ptr {
    if is_actor(e, actor) {
        let player = e.mem.u32(PLAYER_CHARACTER);
        let is_player = actor.addr() == player;
        let controller = e.vcall(actor.addr(), 0x428, &[]).u32();
        let weapon = if controller != 0 {
            typed_call!(
                interface::FAMILY,
                0x0070_31c0,
                interface::interface_cpp::fn_007031c0(e, controller)
            )
        } else {
            typed_call!(
                FAMILY,
                0x008a_1710,
                super::super::actor_update::current_weapon(e, actor)
            )
        };
        if weapon == 0 || e.call(WEAPON_FLAG_4C0C30, &args![weapon]).bool() {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let mut use_biped = !actor.is_null() && object != 0;
            if use_biped && weapon != 0 {
                use_biped = [10u32, 11, 13, 12]
                    .into_iter()
                    .any(|kind| e.call(WEAPON_TYPE_446390, &args![weapon]).u32() == kind);
            }
            let node = if use_biped {
                let biped = if is_player {
                    let player = e.mem.u32(PLAYER_CHARACTER);
                    let flag = typed_call!(
                        game_update::FAMILY,
                        0x004e_af60,
                        game_update::readers::third_person(e, player)
                    );
                    let player = e.mem.u32(PLAYER_CHARACTER);
                    e.call(PLAYER_GET_BIPED, &args![player, u32::from(flag)])
                        .u32()
                } else {
                    e.vcall(actor.addr(), 0x1ec, &[]).u32()
                };
                e.vcall(object, 0x190, &args![biped]).u32()
            } else {
                e.vcall(actor.addr(), 0x20c, &[]).u32()
            };
            if node != 0 {
                let translation = typed_call!(
                    draw::FAMILY,
                    0x0045_bb80,
                    draw::packet::world_translate(e, node)
                );
                copy_point(e, translation, result.addr());
                return result;
            }
        }
    }
    raised_position(e, result, actor)
}

// Typed from 009a8250
/// Returns `reference`'s position (vtable `+0x1f4`) raised by `GetAttackerFiringZOffset(false)`.
pub fn get_attacker_raised_position(e: &mut Engine, result: Ptr, reference: Ptr) -> Ptr {
    raised_position(e, result, reference)
}

// Typed from 009a82b0
/// `CombatUtilities::GetBackProjectedAttackerFiringLocation` (Xbox PDB): projects the firing
/// location onto the actor's lateral axis and adjusts z by horizontal distance times `tan(looking)`.
pub fn get_back_projected_attacker_firing_location(
    e: &mut Engine,
    result: Ptr,
    attacker: Ptr,
) -> Ptr {
    e.with_stack(0x74, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x74 - offset;
        let location = local(0xc);
        typed_call!(
            FAMILY,
            0x009a_8050,
            get_attacker_firing_location(e, Ptr::new(location), attacker)
        );
        if is_actor(e, attacker) {
            let position = e.vcall(attacker.addr(), 0x1f4, &[]).u32();
            let origin = local(0x4c);
            copy_point(e, position, origin);
            let heading = e.vcall(attacker.addr(), 0x2bc, &args![0u32]).f32();
            let sin_side = local(0x2c);
            let cos_side = local(0x58);
            e.mem.set_u32(sin_side, 0);
            e.mem.set_u32(cos_side, 0);
            let side = f32::from_bits(x87_store32(x87_add(
                x87_load32(heading.to_bits()),
                e.mem.f64(DOUBLE_HALF_PI),
            )));
            typed_call!(
                extra_data::FAMILY,
                0x0041_69a0,
                extra_data::records::sincos(e, side, sin_side, cos_side)
            );
            let axis = local(0x54);
            let axis_x = f32::from_bits(x87_quiet_bits(e.mem.u32(sin_side)));
            let axis_y = f32::from_bits(x87_quiet_bits(e.mem.u32(cos_side)));
            typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, Ptr::new(axis), axis_x, axis_y)
            );
            let offset = local(0x38);
            let offset_x = f32::from_bits(x87_store32(x87_sub(
                x87_load32(e.mem.u32(location)),
                x87_m32(e.mem.u32(origin)),
            )));
            let offset_y = f32::from_bits(x87_store32(x87_sub(
                x87_load32(e.mem.u32(location + 4)),
                x87_m32(e.mem.u32(origin + 4)),
            )));
            typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, Ptr::new(offset), offset_x, offset_y)
            );
            let along = typed_call!(
                pathing::FAMILY,
                0x006b_99e0,
                pathing::geometry::dot_2d(e, Ptr::new(offset), Ptr::new(axis))
            );
            let along_addr = local(0x14);
            e.mem.set_f32(along_addr, along);
            let along_bits = e.mem.u32(along_addr);
            let back = local(0x28);
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, Ptr::<()>::new(back))
            );
            let back_x = x87_store32(x87_add(
                x87_mul(x87_load32(e.mem.u32(axis)), x87_m32(along_bits)),
                x87_m32(e.mem.u32(origin)),
            ));
            let back_y = x87_store32(x87_add(
                x87_mul(x87_load32(e.mem.u32(axis + 4)), x87_m32(along_bits)),
                x87_m32(e.mem.u32(origin + 4)),
            ));
            e.mem.set_u32(back, back_x);
            e.mem.set_u32(back + 4, back_y);
            let looking = typed_call!(
                FAMILY,
                0x0093_1d70,
                super::super::movement::looking(e, attacker)
            );
            let looking_bits = x87_store32(looking);
            let sin_look = local(0x40);
            let cos_look = local(0x18);
            e.mem.set_u32(sin_look, 0);
            e.mem.set_u32(cos_look, 0);
            typed_call!(
                extra_data::FAMILY,
                0x0041_69a0,
                extra_data::records::sincos(
                    e,
                    f32::from_bits(x87_quiet_bits(looking_bits)),
                    sin_look,
                    cos_look
                )
            );
            let moved = local(0x20);
            let moved_x = f32::from_bits(x87_store32(x87_sub(
                x87_load32(e.mem.u32(location)),
                x87_m32(e.mem.u32(back)),
            )));
            let moved_y = f32::from_bits(x87_store32(x87_sub(
                x87_load32(e.mem.u32(location + 4)),
                x87_m32(e.mem.u32(back + 4)),
            )));
            typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, Ptr::new(moved), moved_x, moved_y)
            );
            let distance = typed_call!(
                pathing::FAMILY,
                0x0058_9850,
                pathing::point::length_2d(e, Ptr::new(moved))
            );
            let dist_bits = distance.to_bits();
            let rise_bits = x87_store32(x87_div(
                x87_mul(x87_load32(dist_bits), x87_m32(e.mem.u32(sin_look))),
                x87_m32(e.mem.u32(cos_look)),
            ));
            e.mem.set_u32(location, x87_quiet_bits(back_x));
            e.mem.set_u32(location + 4, x87_quiet_bits(back_y));
            let loc_z = x87_store32(x87_add(
                x87_load32(e.mem.u32(location + 8)),
                x87_m32(rise_bits),
            ));
            e.mem.set_u32(location + 8, loc_z);
        }
        copy_point(e, location, result.addr());
        result
    })
}

// Typed from 009a8460
/// `CombatUtilities::GetTargetFiringZOffset` (Xbox PDB): z-offset on `target` to aim at, by
/// target state and body `segment` (`0..=3`), or `scale * span * 0.5` for non-actors.
pub fn get_target_firing_z_offset(
    e: &mut Engine,
    target: Ptr,
    segment: u32,
    standing: bool,
) -> f32 {
    let half = e.mem.f64(DOUBLE_HALF);
    if !is_actor(e, target) {
        let span = reference_z_span(e, target);
        let scale = typed_call!(
            cell_refs::FAMILY,
            0x0056_7400,
            cell_refs::refr_ownership::scale(e, target.addr())
        );
        return f32::from_bits(x87_store32(x87_mul(
            x87_mul(x87_load32(scale.to_bits()), span),
            half,
        )));
    }
    let (sneaking, height_bits) = actor_height(e, target, standing);
    let height = x87_load32(height_bits);
    if e.vcall(target.addr(), 0x230, &[]).bool()
        || e.call(ACTOR_FLAG_579670, &args![target]).bool()
        || e.vcall(target.addr(), 0x22c, &args![0u32]).bool()
    {
        return f32::from_bits(x87_store32(x87_mul(height, e.mem.f64(DOUBLE_TENTH))));
    }
    match segment {
        0 => f32::from_bits(x87_store32(x87_mul(height, e.mem.f64(DOUBLE_QUARTER)))),
        1 | 3 => f32::from_bits(x87_store32(x87_mul(height, half))),
        2 => {
            let factor = if sneaking {
                e.mem.f64(DOUBLE_NINE_TENTHS)
            } else {
                e.mem.f64(DOUBLE_THREE_QUARTERS)
            };
            f32::from_bits(x87_store32(x87_mul(height, factor)))
        }
        _ => 0.0,
    }
}

// Typed from 009a8600
/// `CombatUtilities::GetTargetFiringLocation` (Xbox PDB): `target`'s position (`00436aa0`) raised
/// by `GetTargetFiringZOffset(segment, false)`.
pub fn get_target_firing_location(e: &mut Engine, result: Ptr, target: Ptr, segment: u32) -> Ptr {
    let pos = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, target)
    );
    let point = PointArg::load(e, pos.addr());
    let raise = typed_call!(
        FAMILY,
        0x009a_8460,
        get_target_firing_z_offset(e, target, segment, false)
    );
    let z = x87_store32(x87_add(x87_load32(raise.to_bits()), x87_m32(point.0[2])));
    PointArg([point.0[0], point.0[1], z]).store(e, result.addr());
    result
}

// Typed from 009a8660
/// `CombatUtilities::GetTargetVelocity` (Xbox PDB): linear velocity of an actor's character
/// controller, or zero otherwise.
pub fn get_target_velocity(e: &mut Engine, result: Ptr, target: Ptr) -> Ptr {
    e.with_stack(0xc, |e, velocity| {
        copy_point(e, ZERO_POINT, velocity.addr());
        if is_actor(e, target) {
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::super::mobile_object::char_controller(e, target)
            );
            if controller != 0 {
                typed_call!(
                    scene::FAMILY,
                    0x0066_ca00,
                    scene::tree_contacts::character_velocity(
                        e,
                        Ptr::new(controller),
                        velocity.addr()
                    )
                );
            }
        }
        copy_point(e, velocity.addr(), result.addr());
        result
    })
}

// Typed from 009a86e0
/// `CombatUtilities::GetAngleToProjectedTarget` (Xbox PDB): relative firing angles from
/// `attacker` to projected `target`, with y zeroed and x/z wrapped into `(-pi, pi]`.
pub fn get_angle_to_projected_target(
    e: &mut Engine,
    result: Ptr,
    attacker: Ptr,
    target: Ptr,
    speed: f32,
    gravity: f32,
    mode: u32,
) -> Ptr {
    e.with_stack(0x24, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x24 - offset;
        let location = local(0xc);
        typed_call!(
            FAMILY,
            0x009a_8050,
            get_attacker_firing_location(e, Ptr::new(location), attacker)
        );
        let from = PointArg::load(e, location);
        let angles = local(0x18);
        typed_call!(
            FAMILY,
            0x009a_87f0,
            get_angle_to_projected_target_ov2(
                e,
                Ptr::new(angles),
                from,
                target,
                x87_quiet(speed),
                x87_quiet(gravity),
                mode,
            )
        );
        let own = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, attacker.addr())
        );
        let relative = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(angles), Ptr::new(local(0x24)), Ptr::new(own))
        );
        copy_point(e, relative.addr(), angles);
        e.mem.set_u32(angles + 4, 0);
        let wrapped_x = wrap_angle(e, e.mem.u32(angles));
        e.mem.set_u32(angles, wrapped_x);
        let wrapped_z = wrap_angle(e, e.mem.u32(angles + 8));
        e.mem.set_u32(angles + 8, wrapped_z);
        copy_point(e, angles, result.addr());
        result
    })
}

// Typed from 009a87f0
/// `CombatUtilities::GetAngleToProjectedTarget_ov2` (Xbox PDB): firing angles from `from` to the
/// projected point for `target`, or the zero point when `target` is null.
pub fn get_angle_to_projected_target_ov2(
    e: &mut Engine,
    result: Ptr,
    from: PointArg,
    target: Ptr,
    speed: f32,
    gravity: f32,
    mode: u32,
) -> Ptr {
    if target.is_null() {
        copy_point(e, ZERO_POINT, result.addr());
        return result;
    }
    e.with_stack(0x24, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x24 - offset;
        let velocity_addr = local(0x24);
        let location_addr = local(0xc);
        let projected_addr = local(0x18);
        typed_call!(
            FAMILY,
            0x009a_8660,
            get_target_velocity(e, Ptr::new(velocity_addr), target)
        );
        typed_call!(
            FAMILY,
            0x009a_8600,
            get_target_firing_location(e, Ptr::new(location_addr), target, mode)
        );
        let velocity = PointArg::load(e, velocity_addr);
        let location = PointArg::load(e, location_addr);
        typed_call!(
            FAMILY,
            0x009a_8f00,
            get_projected_point_for_target_ov4(
                e,
                Ptr::new(projected_addr),
                from,
                location,
                velocity,
                x87_quiet(speed),
                x87_quiet(gravity),
                false,
            )
        );
        let projected = PointArg::load(e, projected_addr);
        typed_call!(
            FAMILY,
            0x009a_8af0,
            get_angle_to_projected_point_ov2(e, result, from, projected)
        )
    })
}

// Typed from 009a88e0
/// `CombatUtilities::GetAngleToProjectedPoint` (Xbox PDB): firing angles from `actor`'s firing
/// location to `point`, pushing close points out from the actor's raised position.
pub fn get_angle_to_projected_point(
    e: &mut Engine,
    result: Ptr,
    actor: Ptr,
    point: PointArg,
) -> Ptr {
    e.with_stack(0x1c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x1c - offset;
        let from_addr = local(0xc);
        typed_call!(
            FAMILY,
            0x009a_8050,
            get_attacker_firing_location(e, Ptr::new(from_addr), actor)
        );
        e.mem.set_u32(local(0x10), 0);
        let raised = typed_call!(
            FAMILY,
            0x009a_8250,
            get_attacker_raised_position(e, Ptr::new(local(0x1c)), actor)
        );
        let origin = PointArg::load(e, raised.addr());
        let from = PointArg::load(e, from_addr);
        typed_call!(
            FAMILY,
            0x009a_8970,
            get_angle_to_projected_point_from_origin(e, result, from, origin, 0, point)
        )
    })
}

// Typed from 009a8970
/// Firing angles from `from` to `point`, extending `point` from `origin` to at least 1024 units
/// when `from` and `origin` differ in x or y and `0 < |point - origin|^2 < 1024^2`.
pub fn get_angle_to_projected_point_from_origin(
    e: &mut Engine,
    result: Ptr,
    from: PointArg,
    origin: PointArg,
    _unused_8: u32,
    point: PointArg,
) -> Ptr {
    let same_x = !parity_even(fcom(x87_load32(origin.0[0]), x87_load32(from.0[0])), 0x44);
    let same_y = !parity_even(fcom(x87_load32(origin.0[1]), x87_load32(from.0[1])), 0x44);
    if same_x && same_y {
        return typed_call!(
            FAMILY,
            0x009a_8af0,
            get_angle_to_projected_point_ov2(e, result, from, point)
        );
    }
    e.with_stack(0x30 + 0x18, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x30 - offset;
        let origin_arg = frame.addr() + 0x30;
        let point_arg = origin_arg + 0xc;
        origin.store(e, origin_arg);
        point.store(e, point_arg);
        let offset = local(0xc);
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                Ptr::new(point_arg),
                Ptr::new(offset),
                Ptr::new(origin_arg)
            )
        );
        let squared = typed_call!(
            pathing::FAMILY,
            0x004a_7290,
            pathing::point::length_squared(e, Ptr::new(offset))
        );
        let squared_bits = x87_quiet_bits(squared.to_bits());
        let zero = e.mem.f64(DOUBLE_ZERO);
        if parity_even(fcom(x87_load32(squared_bits), zero), 0x44) {
            let min_dist_bits = e.mem.u32(MIN_PROJECTION_DISTANCE);
            let min_sq = x87_mul(x87_load32(min_dist_bits), x87_m32(min_dist_bits));
            if !parity_even(fcom(x87_load32(squared_bits), min_sq), 0x05) {
                let length = typed_call!(
                    pathing::FAMILY,
                    0x0045_79e0,
                    pathing::point::root_of(e, f32::from_bits(squared_bits))
                );
                let length_bits = x87_quiet_bits(length.to_bits());
                let factor = f32::from_bits(x87_store32(x87_div(
                    x87_load32(min_dist_bits),
                    x87_m32(length_bits),
                )));
                let pushed = add_scaled(e, origin_arg, offset, factor, local(0x20), local(0x2c));
                copy_point(e, pushed, point_arg);
            }
        }
        let point = PointArg::load(e, point_arg);
        typed_call!(
            FAMILY,
            0x009a_8af0,
            get_angle_to_projected_point_ov2(e, result, from, point)
        )
    })
}

// Typed from 009a8af0
/// `CombatUtilities::GetAngleToProjectedPoint_ov2` (Xbox PDB): pitch and yaw from `from` to `to`,
/// wrapped into `(-pi, pi]` with roll zeroed.
pub fn get_angle_to_projected_point_ov2(
    e: &mut Engine,
    result: Ptr,
    from: PointArg,
    to: PointArg,
) -> Ptr {
    e.with_stack(0x28 + 0x18, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x28 - offset;
        let from_arg = frame.addr() + 0x28;
        let to_arg = from_arg + 0xc;
        from.store(e, from_arg);
        to.store(e, to_arg);
        let direction = local(0x14);
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(to_arg), Ptr::new(direction), Ptr::new(from_arg))
        );
        let dir_z_bits = x87_quiet_bits(e.mem.u32(direction + 8));
        let length = e.call(POINT_UNITIZE_GET_LENGTH, &args![direction]).f32();
        let length_bits = x87_quiet_bits(length.to_bits());
        let sine = f32::from_bits(x87_store32(x87_div(
            x87_load32(dir_z_bits),
            x87_m32(length_bits),
        )));
        let pitch = e.call(ASIN, &args![sine]).f32();
        let neg_pitch_bits = x87_store32(-x87_load32(pitch.to_bits()));
        let pitch_addr = local(0x8);
        e.mem.set_u32(pitch_addr, wrap_angle(e, neg_pitch_bits));
        let yaw = e
            .call(GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR, &args![direction])
            .f32();
        let wrapped_yaw = wrap_angle(e, x87_quiet_bits(yaw.to_bits()));
        let pitch_out = f32::from_bits(x87_quiet_bits(e.mem.u32(pitch_addr)));
        let yaw_out = f32::from_bits(x87_quiet_bits(wrapped_yaw));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, result, pitch_out, 0.0f32, yaw_out)
        );
        result
    })
}

// Typed from 009a8bf0
/// `CombatUtilities::GetProjectedPointForTarget` (Xbox PDB): selects target body segment from
/// high-arc/splash-damage rules and projects the target's firing location along its velocity.
#[allow(clippy::too_many_arguments)]
pub fn get_projected_point_for_target(
    e: &mut Engine,
    result: Ptr,
    attacker: Ptr,
    target: Ptr,
    from: Ptr,
    projectile: Ptr,
    speed: f32,
    high: bool,
) -> Ptr {
    let mut mode: u32 = 1;
    if is_actor(e, attacker) {
        let controller = e.vcall(attacker.addr(), 0x428, &[]).u32();
        if controller != 0 {
            mode = e
                .call(CONTROLLER_GET_TARGET_SEGMENT_IN_VIEW, &args![controller])
                .u32();
        }
    }
    let zero = e.mem.f64(DOUBLE_ZERO);
    let arcing = high && {
        let gravity = e.call(PROJECTILE_GRAVITY, &args![projectile]).f64();
        parity_even(fcom(gravity, zero), 0x44)
    };
    if arcing {
        mode = 2;
    } else {
        let explosion = e.call(PROJECTILE_EXPLOSION, &args![projectile]).u32();
        let mut fast = false;
        if typed_call!(
            FAMILY,
            0x009a_7f80,
            super::los::is_projectile_lobbed(e, projectile)
        ) {
            fast = true;
        } else {
            let proj_speed = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, projectile)
            );
            let limit_addr = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_COMBAT_SPLASH_DAMAGE_MAX_SPEED)
            );
            if !parity_even(fcom(x87_load32(e.mem.u32(limit_addr)), proj_speed), 0x05) {
                fast = true;
            }
        }
        if explosion != 0 {
            let radius = e.call(EXPLOSION_GET_RADIUS, &args![explosion]).f64();
            let min_radius_addr = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_COMBAT_SPLASH_DAMAGE_MIN_RADIUS)
            );
            if !parity_even(fcom(x87_load32(e.mem.u32(min_radius_addr)), radius), 0x41) && !fast {
                let damage = e.call(EXPLOSION_DAMAGE, &args![explosion]).f64();
                let min_damage_addr = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_COMBAT_SPLASH_DAMAGE_MIN_DAMAGE)
                );
                if !parity_even(fcom(x87_load32(e.mem.u32(min_damage_addr)), damage), 0x05) {
                    mode = 4;
                }
            }
        }
    }
    e.with_stack(0x18, |e, frame| {
        let location_addr = frame.addr();
        let velocity_addr = frame.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x009a_8600,
            get_target_firing_location(e, Ptr::new(location_addr), target, mode)
        );
        typed_call!(
            FAMILY,
            0x009a_8660,
            get_target_velocity(e, Ptr::new(velocity_addr), target)
        );
        let location = PointArg::load(e, location_addr);
        let velocity = PointArg::load(e, velocity_addr);
        typed_call!(
            FAMILY,
            0x009a_8df0,
            get_projected_point_for_target_ov3(
                e,
                result,
                attacker,
                location,
                velocity,
                from,
                projectile,
                x87_quiet(speed),
                high,
            )
        )
    })
}

// Typed from 009a8d80
/// `CombatUtilities::GetProjectedPointForTarget_ov2` (Xbox PDB): projects the static `point`
/// with zero velocity.
#[allow(clippy::too_many_arguments)]
pub fn get_projected_point_for_target_ov2(
    e: &mut Engine,
    result: Ptr,
    attacker: Ptr,
    point: Ptr,
    from: Ptr,
    projectile: Ptr,
    speed: f32,
    high: bool,
) -> Ptr {
    let still = PointArg::load(e, ZERO_POINT);
    let location = PointArg::load(e, point.addr());
    typed_call!(
        FAMILY,
        0x009a_8df0,
        get_projected_point_for_target_ov3(
            e,
            result,
            attacker,
            location,
            still,
            from,
            projectile,
            x87_quiet(speed),
            high,
        )
    )
}

// Typed from 009a8df0
/// `CombatUtilities::GetProjectedPointForTarget_ov3` (Xbox PDB): returns `target_location`
/// directly for lobbed/flag-1 projectiles; else computes scaled gravity and default speed and calls
/// `GetProjectedPointForTarget_ov4`.
#[allow(clippy::too_many_arguments)]
pub fn get_projected_point_for_target_ov3(
    e: &mut Engine,
    result: Ptr,
    attacker: Ptr,
    target_location: PointArg,
    velocity: PointArg,
    from: Ptr,
    projectile: Ptr,
    speed: f32,
    high: bool,
) -> Ptr {
    if typed_call!(
        FAMILY,
        0x009a_7f80,
        super::los::is_projectile_lobbed(e, projectile)
    ) {
        target_location.store(e, result.addr());
        return result;
    }
    e.with_stack(0x1c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x1c - offset;
        let start = local(0x10);
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, Ptr::<()>::new(start))
        );
        if from.is_null() {
            let location = typed_call!(
                FAMILY,
                0x009a_8050,
                get_attacker_firing_location(e, Ptr::new(local(0x1c)), attacker)
            );
            copy_point(e, location.addr(), start);
        } else {
            copy_point(e, from.addr(), start);
        }
        let base_gravity = e.call(PROJECTILE_GRAVITY, &args![projectile]).f64();
        let gravity = f32::from_bits(x87_store32(x87_mul(
            base_gravity,
            x87_m32(e.mem.u32(GRAVITY_FACTOR)),
        )));
        let mut speed_bits = x87_quiet_bits(speed.to_bits());
        if !parity_even(fcom(x87_load32(speed_bits), e.mem.f64(DOUBLE_ZERO)), 0x44) {
            let proj_speed = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, projectile)
            );
            speed_bits = x87_store32(proj_speed);
        }
        let from_pt = PointArg::load(e, start);
        typed_call!(
            FAMILY,
            0x009a_8f00,
            get_projected_point_for_target_ov4(
                e,
                result,
                from_pt,
                target_location,
                velocity,
                f32::from_bits(x87_quiet_bits(speed_bits)),
                gravity,
                high,
            )
        )
    })
}

// Typed from 009a8f00
/// `CombatUtilities::GetProjectedPointForTarget_ov4` (Xbox PDB): iteratively projects
/// `target_location` by `velocity * flight_time`, using straight-line time when `gravity == 0` and
/// ballistic angle/time + tangent height otherwise.
#[allow(clippy::too_many_arguments)]
pub fn get_projected_point_for_target_ov4(
    e: &mut Engine,
    result: Ptr,
    from: PointArg,
    target_location: PointArg,
    velocity: PointArg,
    speed: f32,
    gravity: f32,
    lobbed: bool,
) -> Ptr {
    e.with_stack(0x80 + 0x24, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x80 - offset;
        let from_arg = frame.addr() + 0x80;
        let target_arg = from_arg + 0xc;
        let velocity_arg = target_arg + 0xc;
        from.store(e, from_arg);
        target_location.store(e, target_arg);
        velocity.store(e, velocity_arg);
        let iter_addr = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, Ptr::new(SETTING_AIMING_NUM_ITERATIONS))
        );
        let mut iterations = e.mem.i32(iter_addr);
        let zero = e.mem.f64(DOUBLE_ZERO);
        let still = velocity
            .0
            .iter()
            .all(|&word| !parity_even(fcom(x87_load32(word), zero), 0x44));
        if still {
            iterations = 1;
        }
        let time_addr = local(0x8);
        e.mem.set_f32(time_addr, 0.0);
        let guess = local(0x14);
        target_location.store(e, guess);
        let one = e.mem.f64(DOUBLE_ONE);
        let far = e.mem.f64(DOUBLE_8192);
        if !parity_even(fcom(x87_load32(gravity.to_bits()), zero), 0x44) {
            let straight_dist_addr = local(0x18);
            e.mem.set_f32(straight_dist_addr, 0.0);
            let mut index: i32 = 0;
            while index < iterations {
                let offset = local(0x28);
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        Ptr::new(guess),
                        Ptr::new(offset),
                        Ptr::new(from_arg)
                    )
                );
                let distance = typed_call!(
                    pathing::FAMILY,
                    0x0045_7990,
                    pathing::point::length(e, Ptr::new(offset))
                );
                e.mem.set_f32(straight_dist_addr, distance);
                let dist_bits = x87_quiet_bits(e.mem.u32(straight_dist_addr));
                let dist = x87_load32(dist_bits);
                if !parity_even(fcom(dist, one), 0x05) || fcom(dist, far) & 0x41 == 0 {
                    break;
                }
                e.mem.set_u32(
                    time_addr,
                    x87_store32(x87_div(dist, x87_m32(speed.to_bits()))),
                );
                let time = f32::from_bits(x87_quiet_bits(e.mem.u32(time_addr)));
                let moved = add_scaled(e, target_arg, velocity_arg, time, local(0x5c), local(0x68));
                copy_point(e, moved, guess);
                index += 1;
            }
        } else {
            let arc_dist_addr = local(0x38);
            let height_addr = local(0x40);
            let angle_addr = local(0x3c);
            e.mem.set_f32(arc_dist_addr, 0.0);
            e.mem.set_f32(height_addr, 0.0);
            e.mem.set_f32(angle_addr, 0.0);
            let mut index: i32 = 0;
            while index < iterations {
                let offset = local(0x50);
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        Ptr::new(guess),
                        Ptr::new(offset),
                        Ptr::new(from_arg)
                    )
                );
                e.mem
                    .set_u32(height_addr, x87_quiet_bits(e.mem.u32(offset + 8)));
                e.mem.set_u32(offset + 8, 0);
                let distance = typed_call!(
                    pathing::FAMILY,
                    0x0045_7990,
                    pathing::point::length(e, Ptr::new(offset))
                );
                e.mem.set_f32(arc_dist_addr, distance);
                let height_bits = x87_quiet_bits(e.mem.u32(height_addr));
                let dist_bits = x87_quiet_bits(e.mem.u32(arc_dist_addr));
                let dist = x87_load32(dist_bits);
                if fcom(x87_load32(height_bits), far) & 0x41 == 0
                    || !parity_even(fcom(dist, one), 0x05)
                    || fcom(dist, far) & 0x41 == 0
                {
                    break;
                }
                let angle = typed_call!(
                    FAMILY,
                    0x009a_7c60,
                    super::los::compute_ballistic_angle(
                        e,
                        f32::from_bits(dist_bits),
                        f32::from_bits(height_bits),
                        x87_quiet(speed),
                        x87_quiet(gravity),
                        lobbed,
                    )
                );
                e.mem.set_f32(angle_addr, angle);
                let angle_bits = x87_quiet_bits(e.mem.u32(angle_addr));
                let time = typed_call!(
                    FAMILY,
                    0x009a_7dd0,
                    super::los::compute_flight_time(
                        e,
                        f32::from_bits(dist_bits),
                        f32::from_bits(angle_bits),
                        x87_quiet(speed),
                    )
                );
                e.mem.set_f32(time_addr, time);
                let time_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(time_addr)));
                let moved = add_scaled(
                    e,
                    target_arg,
                    velocity_arg,
                    time_arg,
                    local(0x74),
                    local(0x80),
                );
                copy_point(e, moved, guess);
                index += 1;
            }
            let offset = local(0x34);
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(e, Ptr::new(guess), Ptr::new(offset), Ptr::new(from_arg))
            );
            e.mem.set_u32(offset + 8, 0);
            let distance = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(offset))
            );
            e.mem.set_f32(arc_dist_addr, distance);
            let dist_bits = x87_quiet_bits(e.mem.u32(arc_dist_addr));
            let angle_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(angle_addr)));
            let tangent = e.call(TRIG_TAN, &args![angle_arg]).f64();
            let z = x87_store32(x87_add(
                x87_mul(tangent, x87_m32(dist_bits)),
                x87_m32(from.0[2]),
            ));
            e.mem.set_u32(guess + 8, z);
        }
        copy_point(e, guess, result.addr());
        result
    })
}

/// Registers the 16 projection functions in `combat_utilities`.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009a_7fa0, get_attacker_firing_z_offset(Ptr, bool) -> f32),
        entry!(0x009a_8050, get_attacker_firing_location(Ptr, Ptr) -> Ptr),
        entry!(0x009a_8250, get_attacker_raised_position(Ptr, Ptr) -> Ptr),
        entry!(
            0x009a_82b0,
            get_back_projected_attacker_firing_location(Ptr, Ptr) -> Ptr
        ),
        entry!(0x009a_8460, get_target_firing_z_offset(Ptr, u32, bool) -> f32),
        entry!(0x009a_8600, get_target_firing_location(Ptr, Ptr, u32) -> Ptr),
        entry!(0x009a_8660, get_target_velocity(Ptr, Ptr) -> Ptr),
        entry!(
            0x009a_86e0,
            get_angle_to_projected_target(Ptr, Ptr, Ptr, f32, f32, u32) -> Ptr
        ),
        entry!(
            0x009a_87f0,
            get_angle_to_projected_target_ov2(Ptr, PointArg, Ptr, f32, f32, u32) -> Ptr
        ),
        entry!(
            0x009a_88e0,
            get_angle_to_projected_point(Ptr, Ptr, PointArg) -> Ptr
        ),
        entry!(
            0x009a_8970,
            get_angle_to_projected_point_from_origin(
                Ptr,
                PointArg,
                PointArg,
                u32,
                PointArg
            ) -> Ptr
        ),
        entry!(
            0x009a_8af0,
            get_angle_to_projected_point_ov2(Ptr, PointArg, PointArg) -> Ptr
        ),
        entry!(
            0x009a_8bf0,
            get_projected_point_for_target(Ptr, Ptr, Ptr, Ptr, Ptr, f32, bool) -> Ptr
        ),
        entry!(
            0x009a_8d80,
            get_projected_point_for_target_ov2(Ptr, Ptr, Ptr, Ptr, Ptr, f32, bool) -> Ptr
        ),
        entry!(
            0x009a_8df0,
            get_projected_point_for_target_ov3(
                Ptr,
                Ptr,
                PointArg,
                PointArg,
                Ptr,
                Ptr,
                f32,
                bool
            ) -> Ptr
        ),
        entry!(
            0x009a_8f00,
            get_projected_point_for_target_ov4(
                Ptr,
                PointArg,
                PointArg,
                PointArg,
                f32,
                f32,
                bool
            ) -> Ptr
        ),
    ]
}
