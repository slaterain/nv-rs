//! Optimal weapon ranges, cover positions, weapon/space checks, melee sectors and LOS debug geometry (`009a9180`..`009a9f20`).

use super::super::FAMILY;
use super::copy_point;
use crate::culling::layout::NiPoint3;
use crate::multibound::TES;
use crate::pathing::cover_request::PathingCoverLocation;
use crate::pathing::layout::PathingLocation;
use crate::{
    animation, cell_refs, crt, dispatch, draw_f, extra_data, game_update, interface, multibound,
    pathing, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// External non-native callees reached by address (and overridable `00525a90`).
const CONTROLLER_SUB_OBJECT: u32 = 0x0098_0070;
const CONTROLLER_FACTOR_508050: u32 = 0x0050_8050;
const WEAPON_MIN_RANGE: u32 = 0x004a_0db0;
const WEAPON_OPTIMAL_RANGE: u32 = 0x0064_6f50;
const WEAPON_IGNORE_RANGE_MULT: u32 = 0x0064_7790;
const CONTROLLER_ACTOR: u32 = 0x0097_ae90;
/// Overridable by JIP (`crates/engine-core/data/overridable.tsv`): stays `e.call`.
const WEAPON_PROJECTILE: u32 = 0x0052_5a90;
const PROJECTILE_EXPLOSION: u32 = 0x004f_d3c0;
const EXPLOSION_GET_RADIUS: u32 = 0x0047_7900;
const ACTOR_GET_RADIUS: u32 = 0x008b_e1b0;
const POINT_CROSS: u32 = 0x004b_3800;
const EDGE_WIDE_FLAG: u32 = 0x0098_2be0;
const COMBAT_PLAN_CONTAINS_ACTION: u32 = 0x0098_1940;
const WEAPON_IS_RANGED: u32 = 0x004c_0c30;
const WORLD_LOCATION_IS_LOADED: u32 = 0x0052_7a00;
const EXPLOSION_DAMAGE: u32 = 0x006a_78f0;
const EXPLOSION_DANGER_REACH: u32 = 0x0064_79a0;
const ENTRY_CONSTRUCT: u32 = 0x006d_5320;
const GET_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;
const MAKE_LINE: u32 = 0x004b_3890;
const TES_ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const MAKE_TRI_POINT: u32 = 0x004b_29b0;

/// Exe float/double constants, globals, and `Setting` addresses.
const FLOAT_512: u32 = 0x0102_31a0;
const FLOAT_1024: u32 = 0x0102_36e0;
const FLOAT_64: u32 = 0x0101_e6ec;
const FLOAT_128: u32 = 0x0101_e704;
const FLOAT_5: u32 = 0x0101_712c;
const DOUBLE_2: u32 = 0x0101_1590;
const DOUBLE_16: u32 = 0x0102_40b8;
const DOUBLE_256: u32 = 0x0102_31d8;
const DOUBLE_360: u32 = 0x0103_c348;
const DOUBLE_RADIANS_TO_DEGREES: u32 = 0x0102_f248;

const UP_VECTOR: u32 = 0x011a_9484;
const SECTOR_COUNT: u32 = 0x011a_558c;
const SECTOR_SPREAD: u32 = 0x011a_5590;
const TARGET_MAP_OWNER: u32 = 0x011f_1958;
const TES_OBJECT: u32 = 0x011d_ea10;

const SETTING_COMBAT_ABSOLUTE_MAX_RANGE_MULT: u32 = 0x011c_e87c;
const SETTING_COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT: u32 = 0x011c_eab0;
const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE: u32 = 0x011c_f3f0;
const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS: u32 = 0x011c_ea74;
const SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME: u32 = 0x011f_1c24;

/// Narrows an `i32` to its low signed byte without truncating cast lints.
#[inline]
fn low_i8(value: i32) -> i8 {
    i8::from_le_bytes([value.to_le_bytes()[0]])
}

/// Narrows an `i32` to its low unsigned byte without truncating cast lints.
#[inline]
fn low_u8(value: i32) -> u8 {
    value.to_le_bytes()[0]
}

/// Reads the raw `u32` bits of a float `Setting`.
#[inline]
fn setting_f32_bits(e: &mut Engine, setting: u32) -> u32 {
    let slot = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(slot)
}

#[inline]
fn call_float_min(e: &mut Engine, a_bits: u32, b_bits: u32) -> u32 {
    let a = f32::from_bits(x87_quiet_bits(a_bits));
    let b = f32::from_bits(x87_quiet_bits(b_bits));
    let min = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, a, b)
    );
    x87_store32(f64::from(min))
}

#[inline]
fn call_float_max(e: &mut Engine, a_bits: u32, b_bits: u32) -> u32 {
    let a = f32::from_bits(x87_quiet_bits(a_bits));
    let b = f32::from_bits(x87_quiet_bits(b_bits));
    let max = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, a, b)
    );
    x87_store32(f64::from(max))
}

/// Scales `minimum` and `optimal` by `object`'s multipliers (`009a9350` and `00508050`).
fn scale_ranges_by_object(e: &mut Engine, object: u32, minimum: u32, optimal: u32) {
    let min_factor = typed_call!(FAMILY, 0x009a_9350, float_at_38(e, Ptr::new(object)));
    let min_scaled = x87_mul(f64::from(min_factor), x87_m32(e.mem.u32(minimum)));
    e.mem.set_u32(minimum, x87_store32(min_scaled));
    let opt_factor = e.call(CONTROLLER_FACTOR_508050, &args![object]).f64();
    let opt_scaled = x87_mul(opt_factor, x87_m32(e.mem.u32(optimal)));
    e.mem.set_u32(optimal, x87_store32(opt_scaled));
}

#[inline]
fn point_add(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(
            e,
            Ptr::<NiPoint3>::new(this),
            Ptr::<NiPoint3>::new(out),
            Ptr::<NiPoint3>::new(other),
        )
    )
    .addr()
}

#[inline]
fn point_subtract(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(
            e,
            Ptr::<NiPoint3>::new(this),
            Ptr::<NiPoint3>::new(out),
            Ptr::<NiPoint3>::new(other),
        )
    )
    .addr()
}

#[inline]
fn point_times(e: &mut Engine, this: u32, out: u32, scale: f32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(
            e,
            Ptr::<NiPoint3>::new(this),
            Ptr::<NiPoint3>::new(out),
            scale
        )
    )
    .addr()
}

#[inline]
fn sector_bit(sector: i8) -> u32 {
    1u32.wrapping_shl(u32::from(sector.to_le_bytes()[0]))
}

// Typed from 009a9180
/// `CombatUtilities::ComputeOptimalWeaponRanges` (Xbox PDB): writes the minimum, optimal and
/// maximum ranges for `controller` and `weapon`.
pub fn combat_utilities_compute_optimal_weapon_ranges(
    e: &mut Engine,
    controller: Ptr,
    weapon: Ptr,
    minimum: Ptr,
    optimal: Ptr,
    maximum: Ptr,
) {
    let (minimum, optimal, maximum) = (minimum.addr(), optimal.addr(), maximum.addr());
    e.mem.set_u32(minimum, x87_quiet_bits(e.mem.u32(FLOAT_512)));
    e.mem
        .set_u32(optimal, x87_quiet_bits(e.mem.u32(FLOAT_1024)));
    let object = e.call(CONTROLLER_SUB_OBJECT, &args![controller]).u32();
    if weapon.is_null() {
        scale_ranges_by_object(e, object, minimum, optimal);
        let mult_bits = setting_f32_bits(e, SETTING_COMBAT_ABSOLUTE_MAX_RANGE_MULT);
        let max_val = x87_mul(x87_load32(e.mem.u32(optimal)), x87_m32(mult_bits));
        e.mem.set_u32(maximum, x87_store32(max_val));
        return;
    }

    let min_val = e.call(WEAPON_MIN_RANGE, &args![weapon]).f64();
    e.mem.set_u32(minimum, x87_store32(min_val));
    let opt_val = e.call(WEAPON_OPTIMAL_RANGE, &args![weapon]).f64();
    e.mem.set_u32(optimal, x87_store32(opt_val));
    if !e.call(WEAPON_IGNORE_RANGE_MULT, &args![weapon]).bool() {
        scale_ranges_by_object(e, object, minimum, optimal);
    }

    let mult_bits = setting_f32_bits(e, SETTING_COMBAT_ABSOLUTE_MAX_RANGE_MULT);
    let max_val = x87_mul(x87_load32(e.mem.u32(optimal)), x87_m32(mult_bits));
    e.mem.set_u32(maximum, x87_store32(max_val));

    let actor = e.call(CONTROLLER_ACTOR, &args![controller]).u32();
    let projectile = e.call(WEAPON_PROJECTILE, &args![weapon, actor]).ptr();
    if projectile.is_null() {
        return;
    }

    let range = typed_call!(
        FAMILY,
        0x009a_7f00,
        super::los::compute_projectile_max_range(e, projectile, 0.0f32)
    );
    let range_bits = x87_store32(f64::from(range));
    let opt_mult_bits = setting_f32_bits(e, SETTING_COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT);
    let opt_limit_bits = x87_store32(x87_mul(x87_load32(range_bits), x87_m32(opt_mult_bits)));
    let new_optimal = call_float_min(e, e.mem.u32(optimal), opt_limit_bits);
    e.mem.set_u32(optimal, new_optimal);

    let new_maximum = call_float_min(e, e.mem.u32(maximum), range_bits);
    e.mem.set_u32(maximum, new_maximum);

    let explosion = e.call(PROJECTILE_EXPLOSION, &args![projectile]).u32();
    if explosion != 0 {
        let radius_bits = x87_store32(e.call(EXPLOSION_GET_RADIUS, &args![explosion]).f64());
        let new_minimum = call_float_max(e, e.mem.u32(minimum), radius_bits);
        e.mem.set_u32(minimum, new_minimum);
    }

    let gap = f64::from_bits(e.mem.u64(DOUBLE_256));
    let min_limit_bits = x87_store32(x87_sub(x87_load32(e.mem.u32(optimal)), gap));
    let new_minimum = call_float_min(e, e.mem.u32(minimum), min_limit_bits);
    e.mem.set_u32(minimum, new_minimum);

    let clamped_minimum = call_float_max(e, e.mem.u32(minimum), 0.0f32.to_bits());
    e.mem.set_u32(minimum, clamped_minimum);
}

// Typed from 009a9350
/// The float at `+0x38` (`thiscall`).
pub fn float_at_38(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x38))))
}

// Typed from 009a9370
/// `CombatUtilities::CalculateCoverPositions` (Xbox PDB): calculates the left and right cover
/// positions from the edge (`cover + 0x14`) and info (`cover + 0x70`).
pub fn combat_utilities_calculate_cover_positions(
    e: &mut Engine,
    controller: Ptr,
    cover: Ptr,
    left: Ptr,
    right: Ptr,
) {
    let edge = Ptr::new(cover.addr().wrapping_add(0x14));
    let info = Ptr::new(cover.addr().wrapping_add(0x70));
    typed_call!(
        FAMILY,
        0x009a_93a0,
        calculate_cover_edge_positions(e, controller, edge, info, left, right)
    );
}

// Typed from 009a93a0
/// Calculates cover edge positions using the radius (`Actor::GetRadius`) of `controller`'s actor.
pub fn calculate_cover_edge_positions(
    e: &mut Engine,
    controller: Ptr,
    edge: Ptr,
    info: Ptr,
    left: Ptr,
    right: Ptr,
) {
    let actor = e.call(CONTROLLER_ACTOR, &args![controller]).u32();
    let radius_bits = x87_store32(e.call(ACTOR_GET_RADIUS, &args![actor]).f64());
    let radius = f32::from_bits(radius_bits);
    typed_call!(
        FAMILY,
        0x009a_93e0,
        calculate_cover_edge_positions_for_radius(e, radius, edge, info, left, right)
    );
}

// Typed from 009a93e0
/// Computes left and right cover positions around `edge` using `info` and `radius`.
pub fn calculate_cover_edge_positions_for_radius(
    e: &mut Engine,
    radius: f32,
    edge: Ptr,
    info: Ptr,
    left: Ptr,
    right: Ptr,
) {
    if left.is_null() && right.is_null() {
        return;
    }
    e.with_stack(0xac, |e, frame| {
        let local = |offset: u32| frame.addr() + 0xac - offset;
        let edge_addr = edge.addr();
        let sixteen = f64::from_bits(e.mem.u64(DOUBLE_16));
        let back_dist_bits = x87_store32(x87_add(x87_load32(radius.to_bits()), sixteen));
        e.mem.set_u32(local(0x14), back_dist_bits);
        let step_64_bits = x87_quiet_bits(e.mem.u32(FLOAT_64));
        e.mem.set_u32(local(0x10), step_64_bits);
        let step_64 = f32::from_bits(step_64_bits);
        let step_128_bits = x87_quiet_bits(e.mem.u32(FLOAT_128));
        e.mem.set_u32(local(0x34), step_128_bits);

        let edge_dir = edge_addr.wrapping_add(0x40);
        let back = local(0x20);
        point_times(
            e,
            edge_dir,
            back,
            f32::from_bits(back_dist_bits ^ 0x8000_0000),
        );
        let side = local(0xc);
        e.call(POINT_CROSS, &args![edge_dir, side, UP_VECTOR]);
        let width = typed_call!(FAMILY, 0x009a_95f0, cover_info_width(e, info));
        let width_bits = x87_store32(f64::from(width));
        e.mem.set_u32(local(0x30), width_bits);
        let width = f32::from_bits(width_bits);

        let moved_side = point_times(e, side, local(0x40), width);
        let moved = point_add(e, edge_addr.wrapping_add(0x28), local(0x4c), moved_side);
        let base = local(0x2c);
        point_add(e, moved, base, back);

        let cover_height_is_2 = typed_call!(
            pathing::FAMILY,
            0x006e_4820,
            pathing::cover_request::cover_height_is_2(
                e,
                Ptr::<PathingCoverLocation>::new(edge_addr)
            )
        );
        if !cover_height_is_2 {
            if !left.is_null() {
                copy_point(e, base, left.addr());
            }
            if !right.is_null() {
                let wide = e.call(EDGE_WIDE_FLAG, &args![edge]).bool()
                    || e.mem.u8(info.addr().wrapping_add(4)) != 0;
                if !wide {
                    copy_point(e, base, right.addr());
                } else if e.mem.u8(info.addr().wrapping_add(5)) != 0 {
                    let scaled = point_times(e, side, local(0x58), step_64);
                    let inner =
                        point_subtract(e, edge_addr.wrapping_add(0x28), local(0x64), scaled);
                    let point = point_add(e, inner, local(0x70), back);
                    copy_point(e, point, right.addr());
                } else {
                    let scaled = point_times(e, side, local(0x7c), step_64);
                    let outer = point_add(e, edge_addr.wrapping_add(0x34), local(0x88), scaled);
                    let point = point_add(e, outer, local(0x94), back);
                    copy_point(e, point, right.addr());
                }
            }
        } else {
            if !right.is_null() {
                copy_point(e, base, right.addr());
            }
            if !left.is_null() {
                let scaled = point_times(
                    e,
                    edge_dir,
                    local(0xa0),
                    f32::from_bits(step_128_bits ^ 0x8000_0000),
                );
                let point = point_add(e, base, local(0xac), scaled);
                copy_point(e, point, left.addr());
            }
        }
    });
}

// Typed from 009a95f0
/// `(byte[2] / 2.0 + byte[3]) * byte[0]` of the cover info struct (`thiscall`).
pub fn cover_info_width(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let b2 = f64::from(e.mem.u8(base.wrapping_add(2)));
    let two = f64::from_bits(e.mem.u64(DOUBLE_2));
    let half_b2 = x87_div(b2, two);
    let b3 = f64::from(e.mem.u8(base.wrapping_add(3)));
    let sum = x87_add(half_b2, b3);
    let b0 = f64::from(e.mem.u8(base));
    f32::from_bits(x87_store32(x87_mul(sum, b0)))
}

// Typed from 009a9630
/// `CombatUtilities::IsActorUsingMelee` (Xbox PDB): true without a weapon, when the weapon is
/// melee (`006450c0`), or when the actor's combat controller plan contains action 7 or 8.
pub fn combat_utilities_is_actor_using_melee(e: &mut Engine, actor: Ptr) -> bool {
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
    if weapon == 0
        || typed_call!(
            game_update::FAMILY,
            0x0064_50c0,
            game_update::readers::is_melee(e, weapon)
        )
    {
        return true;
    }
    if controller == 0 {
        return false;
    }
    e.call(COMBAT_PLAN_CONTAINS_ACTION, &args![controller, 7u32])
        .bool()
        || e.call(COMBAT_PLAN_CONTAINS_ACTION, &args![controller, 8u32])
            .bool()
}

// Typed from 009a96c0
/// `CombatUtilities::IsActorUsingRanged` (Xbox PDB): whether `actor`'s current weapon is ranged.
pub fn combat_utilities_is_actor_using_ranged(e: &mut Engine, actor: Ptr) -> bool {
    let weapon = typed_call!(
        FAMILY,
        0x008a_1710,
        super::super::actor_update::current_weapon(e, actor)
    );
    weapon != 0 && e.call(WEAPON_IS_RANGED, &args![weapon]).bool()
}

// Typed from 009a96f0
/// `CombatUtilities::CanActorExistInSpace` (Xbox PDB): `GetRefPersists(reference)` or
/// `IsLocationLoaded(location)`.
pub fn combat_utilities_can_actor_exist_in_space(
    e: &mut Engine,
    reference: Ptr,
    location: Ptr,
) -> bool {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_53d0,
        cell_refs::refr_animation::get_ref_persists(e, reference.addr())
    ) || e.call(WORLD_LOCATION_IS_LOADED, &args![location]).bool()
}

// Typed from 009a9720
/// `CombatUtilities::IsDangerousExplosion` (Xbox PDB): true when damage and reach meet the
/// `fDangerousProjectileExplosionDamage` / `fDangerousProjectileExplosionRadius` thresholds
/// (unordered comparisons pass both).
pub fn combat_utilities_is_dangerous_explosion(e: &mut Engine, explosion: Ptr) -> bool {
    if explosion.is_null() {
        return false;
    }
    let damage_bits = x87_store32(e.call(EXPLOSION_DAMAGE, &args![explosion]).f64());
    let min_damage_bits = setting_f32_bits(e, SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE);
    if super::fcom(x87_load32(min_damage_bits), x87_load32(damage_bits)) & 0x41 == 0 {
        return false;
    }

    let radius_bits = x87_store32(e.call(EXPLOSION_GET_RADIUS, &args![explosion]).f64());
    let setting_bits = x87_quiet_bits(setting_f32_bits(
        e,
        SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE,
    ));
    let reach_bits = x87_store32(
        e.call(
            EXPLOSION_DANGER_REACH,
            &args![
                f32::from_bits(radius_bits),
                f32::from_bits(damage_bits),
                f32::from_bits(setting_bits)
            ],
        )
        .f64(),
    );
    let min_radius_bits = setting_f32_bits(e, SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS);
    super::fcom(x87_load32(min_radius_bits), x87_load32(reach_bits)) & 0x41 != 0
}

// Typed from 009a97b0
/// Wraps `sector + offset` into `0..SECTOR_COUNT` using signed byte arithmetic.
pub fn wrap_sector(e: &mut Engine, sector: i8, offset: i8) -> i8 {
    let count = e.mem.i32(SECTOR_COUNT);
    let mut value = sector.wrapping_add(offset);
    if value < 0 {
        value = low_i8(i32::from(value).wrapping_add(count));
    }
    if i32::from(value) >= count {
        value = low_i8(i32::from(value).wrapping_sub(count));
    }
    value
}

// Typed from 009a9800
/// Returns whether `sector` or any neighbour within `SECTOR_SPREAD` steps is set in `mask`.
pub fn is_sector_taken(e: &mut Engine, mask: u32, sector: i8) -> bool {
    if sector_bit(sector) & mask != 0 {
        return true;
    }
    let mut step: i32 = 1;
    while step <= e.mem.i32(SECTOR_SPREAD) {
        let before = typed_call!(
            FAMILY,
            0x009a_97b0,
            wrap_sector(e, sector, low_i8(step.wrapping_neg()))
        );
        if sector_bit(before) & mask != 0 {
            return true;
        }
        let after = typed_call!(FAMILY, 0x009a_97b0, wrap_sector(e, sector, low_i8(step)));
        if sector_bit(after) & mask != 0 {
            return true;
        }
        step += 1;
    }
    false
}

// Typed from 009a98a0
/// Finds the nearest free sector to `sector` within `SECTOR_COUNT / 2`, or `-1` if none exists.
pub fn find_nearest_free_sector(e: &mut Engine, mask: u32, sector: i8) -> i8 {
    let mut step: i32 = 0;
    while step < e.mem.i32(SECTOR_COUNT) / 2 {
        let after = typed_call!(FAMILY, 0x009a_97b0, wrap_sector(e, sector, low_i8(step)));
        if !typed_call!(FAMILY, 0x009a_9800, is_sector_taken(e, mask, after)) {
            return after;
        }
        let before = typed_call!(
            FAMILY,
            0x009a_97b0,
            wrap_sector(e, sector, low_i8(step.wrapping_neg()))
        );
        if !typed_call!(FAMILY, 0x009a_9800, is_sector_taken(e, mask, before)) {
            return before;
        }
        step += 1;
    }
    -1
}

// Typed from 009a9940
/// Marks `sector` and its `SECTOR_SPREAD` neighbours on each side as taken in `mask`.
pub fn mark_sector_taken(e: &mut Engine, mut mask: u32, sector: i8) -> u32 {
    mask |= sector_bit(sector);
    let mut step: i32 = 1;
    while step <= e.mem.i32(SECTOR_SPREAD) {
        let before = typed_call!(
            FAMILY,
            0x009a_97b0,
            wrap_sector(e, sector, low_i8(step.wrapping_neg()))
        );
        mask |= sector_bit(before);
        let after = typed_call!(FAMILY, 0x009a_97b0, wrap_sector(e, sector, low_i8(step)));
        mask |= sector_bit(after);
        step += 1;
    }
    mask
}

// Typed from 009a99d0
/// Converts an angle in degrees into a sector index (`degrees / 360 * SECTOR_COUNT`, truncated).
pub fn angle_to_sector(e: &mut Engine, degrees: f32) -> i32 {
    let full_turn = f64::from_bits(e.mem.u64(DOUBLE_360));
    let count = f64::from(e.mem.i32(SECTOR_COUNT));
    let normalized = x87_div(x87_load32(degrees.to_bits()), full_turn);
    let scaled = x87_mul(normalized, count);
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, scaled));
    i32::from_ne_bytes(crt::low_word(whole).to_ne_bytes())
}

// Typed from 009a99f0
/// Converts `sector` back into an angle in degrees (`sector * 360 / SECTOR_COUNT`).
pub fn sector_to_angle(e: &mut Engine, sector: i8) -> f32 {
    let full_turn = f64::from_bits(e.mem.u64(DOUBLE_360));
    let count = f64::from(e.mem.i32(SECTOR_COUNT));
    let scaled = x87_mul(f64::from(sector), full_turn);
    let angle = x87_div(scaled, count);
    f32::from_bits(x87_store32(angle))
}

/// Assigns free melee sectors to recorded entries whose flagged byte matches `flagged`.
fn assign_sectors_pass(e: &mut Engine, entries: u32, count: u32, mask: &mut u32, flagged: bool) {
    let mut index: u32 = 0;
    while index < count {
        let entry = entries.wrapping_add(index.wrapping_mul(0x18));
        if (e.mem.u8(entry.wrapping_add(0x15)) != 0) == flagged {
            let own = e.mem.i8(entry.wrapping_add(0x14));
            let sector = typed_call!(FAMILY, 0x009a_98a0, find_nearest_free_sector(e, *mask, own));
            if sector != -1 {
                *mask = typed_call!(FAMILY, 0x009a_9940, mark_sector_taken(e, *mask, sector));
                let mut angle_bits = x87_quiet_bits(e.mem.u32(entry.wrapping_add(0x10)));
                if sector != own {
                    let sector_angle = typed_call!(FAMILY, 0x009a_99f0, sector_to_angle(e, sector));
                    angle_bits = x87_store32(f64::from(sector_angle));
                }
                let controller = e.mem.u32(entry);
                typed_call!(
                    FAMILY,
                    0x009a_9f00,
                    set_combat_sector_angle(e, Ptr::new(controller), f32::from_bits(angle_bits))
                );
            }
        }
        index += 1;
    }
}

// Typed from 009a9a20
/// Assigns melee attack sectors around `target` to its melee attackers and reports whether
/// `actor` was recorded among them.
pub fn assign_melee_attack_sectors(e: &mut Engine, target: Ptr, actor: Ptr) -> bool {
    if target.is_null() {
        return false;
    }
    const FRAME: u32 = 0x65c;
    e.with_stack(FRAME, |e, frame| {
        let local = |offset: u32| frame.addr() + FRAME - offset;
        let mut found = false;
        let owner = e.mem.u32(TARGET_MAP_OWNER);
        let map = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::<PathingLocation>::new(owner))
        );
        let array = typed_call!(
            FAMILY,
            0x009a_4250,
            super::super::movement::target_attacker_array(e, Ptr::new(map), target.addr())
        );
        if array == 0 {
            return false;
        }

        let target_position = local(0x618);
        let pos = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, target)
        );
        copy_point(e, pos.addr(), target_position);

        let entries = local(0x608);
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, entries, 0x18u32, 0x40i32, ENTRY_CONSTRUCT)
        );
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, Ptr::new(entries), 0i32, 0x600u32)
        );

        let mut recorded: u32 = 0;
        let mut flagged: u32 = 0;
        let mut mask: u32 = 0;
        let count = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, Ptr::<()>::new(array))
        );
        let size = typed_call!(
            extra_data::FAMILY,
            0x0042_f5a0,
            extra_data::arrays::min_word(e, count, 0x40u32)
        );

        let mut index: u32 = 0;
        while index < size {
            let slot = typed_call!(
                pathing::FAMILY,
                0x006a_7ad0,
                pathing::search::element(e, Ptr::new(array), index)
            );
            let attacker = e.mem.u32(slot);
            let controller = if attacker != 0 {
                e.vcall(attacker, 0x428, &[]).u32()
            } else {
                0
            };
            if controller != 0
                && (e
                    .call(COMBAT_PLAN_CONTAINS_ACTION, &args![controller, 7u32])
                    .bool()
                    || e.call(COMBAT_PLAN_CONTAINS_ACTION, &args![controller, 8u32])
                        .bool())
            {
                let entry = entries.wrapping_add(recorded.wrapping_mul(0x18));
                e.mem.set_u32(entry, controller);
                let attacker_pos = typed_call!(
                    dispatch::FAMILY,
                    0x0043_6aa0,
                    dispatch::refs::position(e, Ptr::new(attacker))
                );
                copy_point(e, attacker_pos.addr(), entry.wrapping_add(4));

                let offset =
                    point_subtract(e, entry.wrapping_add(4), local(0x654), target_position);
                let angle_rad = e.call(GET_Z_ANGLE_FROM_VECTOR, &args![offset]).f64();
                let to_degrees = f64::from_bits(e.mem.u64(DOUBLE_RADIANS_TO_DEGREES));
                let angle_deg_bits = x87_store32(x87_mul(angle_rad, to_degrees));
                e.mem.set_u32(entry.wrapping_add(0x10), angle_deg_bits);

                let sector = typed_call!(
                    FAMILY,
                    0x009a_99d0,
                    angle_to_sector(e, f32::from_bits(angle_deg_bits))
                );
                e.mem.set_u8(entry.wrapping_add(0x14), low_u8(sector));

                let controller_tes = Ptr::<TES>::new(controller);
                if typed_call!(
                    multibound::FAMILY,
                    0x004f_d3e0,
                    multibound::getters::world_space(e, controller_tes)
                ) != 0
                {
                    let obj = typed_call!(
                        multibound::FAMILY,
                        0x004f_d3e0,
                        multibound::getters::world_space(e, controller_tes)
                    );
                    if e.vcall(obj, 0x34, &[]).u32() == 1 {
                        e.mem.set_u8(entry.wrapping_add(0x15), 1);
                        flagged += 1;
                    }
                }

                recorded += 1;
                if attacker == actor.addr() {
                    found = true;
                }
            }
            index += 1;
        }

        if recorded != 0 {
            if flagged != 0 {
                assign_sectors_pass(e, entries, recorded, &mut mask, true);
            }
            assign_sectors_pass(e, entries, recorded, &mut mask, false);
        }
        found
    })
}

// Typed from 009a9f00
/// Stores `value` into `+0xe0` (`thiscall`), quieting any signalling NaN.
pub fn set_combat_sector_angle(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xe0),
        x87_quiet_bits(value.to_bits()),
    );
}

/// Copies a 4-word `NiColorA` from `source` or constructs the default RGBA values into `dest`.
fn init_debug_color(e: &mut Engine, source: Ptr, scratch: u32, dest: u32, rgba: [f32; 4]) {
    let from = if source.is_null() {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, scratch, rgba[0], rgba[1], rgba[2], rgba[3])
        )
    } else {
        source.addr()
    };
    for i in 0..4u32 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(dest.wrapping_add(4 * i), word);
    }
}

/// Adds `object` to `TES::AddTempDebugObject` for `fDebugCombatProjectileLOSTime` seconds.
fn add_temp_debug_object(e: &mut Engine, object: u32) {
    let seconds_bits = x87_quiet_bits(setting_f32_bits(
        e,
        SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME,
    ));
    let tes = e.mem.u32(TES_OBJECT);
    e.call(
        TES_ADD_TEMP_DEBUG_OBJECT,
        &args![tes, object, f32::from_bits(seconds_bits)],
    );
}

// Typed from 009a9f20
/// `CombatUtilities::AddLOSDebugGeomtry` (Xbox PDB): adds debug lines and, when `hit != 0`,
/// a hit marker and continuation line via `TES::AddTempDebugObject`.
pub fn combat_utilities_add_los_debug_geomtry(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    hit: u32,
    fraction: f32,
    color: Ptr,
    hit_color: Ptr,
) {
    e.with_stack(0x94, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x94 - offset;
        let hit_color_buf = local(0x10);
        init_debug_color(
            e,
            hit_color,
            local(0x4c),
            hit_color_buf,
            [1.0, 0.0, 0.0, 1.0],
        );
        let color_buf = local(0x2c);
        init_debug_color(e, color, local(0x60), color_buf, [1.0, 1.0, 0.0, 1.0]);

        let end_src = if hit != 0 {
            let along = point_subtract(e, to.addr(), local(0x70), from.addr());
            let scaled = point_times(e, along, local(0x7c), x87_quiet(fraction));
            point_add(e, scaled, local(0x88), from.addr())
        } else {
            to.addr()
        };
        let end = local(0x1c);
        copy_point(e, end_src, end);

        let line = e
            .call(MAKE_LINE, &args![from, color_buf, end, color_buf, 1u32])
            .u32();
        add_temp_debug_object(e, line);

        if hit != 0 {
            let size = f32::from_bits(x87_quiet_bits(e.mem.u32(FLOAT_5)));
            let marker = e
                .call(MAKE_TRI_POINT, &args![size, hit_color_buf, 1u32])
                .u32();
            typed_call!(
                scene::FAMILY,
                0x00a5_a040,
                scene::properties::update_properties(e, Ptr::new(marker))
            );
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, Ptr::new(marker), Ptr::new(end))
            );
            add_temp_debug_object(e, marker);

            let line2 = e
                .call(
                    MAKE_LINE,
                    &args![end, hit_color_buf, to, hit_color_buf, 1u32],
                )
                .u32();
            add_temp_debug_object(e, line2);
        }
    });
}

/// All native functions in the sectors slice (`009a9180`..`009a9f20`).
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009a_9180,
            combat_utilities_compute_optimal_weapon_ranges(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x009a_9350, float_at_38(Ptr) -> f32),
        entry!(
            0x009a_9370,
            combat_utilities_calculate_cover_positions(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x009a_93a0,
            calculate_cover_edge_positions(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x009a_93e0,
            calculate_cover_edge_positions_for_radius(f32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x009a_95f0, cover_info_width(Ptr) -> f32),
        entry!(0x009a_9630, combat_utilities_is_actor_using_melee(Ptr) -> bool),
        entry!(0x009a_96c0, combat_utilities_is_actor_using_ranged(Ptr) -> bool),
        entry!(
            0x009a_96f0,
            combat_utilities_can_actor_exist_in_space(Ptr, Ptr) -> bool
        ),
        entry!(
            0x009a_9720,
            combat_utilities_is_dangerous_explosion(Ptr) -> bool
        ),
        entry!(0x009a_97b0, wrap_sector(i8, i8) -> i8),
        entry!(0x009a_9800, is_sector_taken(u32, i8) -> bool),
        entry!(0x009a_98a0, find_nearest_free_sector(u32, i8) -> i8),
        entry!(0x009a_9940, mark_sector_taken(u32, i8) -> u32),
        entry!(0x009a_99d0, angle_to_sector(f32) -> i32),
        entry!(0x009a_99f0, sector_to_angle(i8) -> f32),
        entry!(0x009a_9a20, assign_melee_attack_sectors(Ptr, Ptr) -> bool),
        entry!(0x009a_9f00, set_combat_sector_angle(Ptr, f32)),
        entry!(
            0x009a_9f20,
            combat_utilities_add_los_debug_geomtry(Ptr, Ptr, u32, f32, Ptr, Ptr)
        ),
    ]
}
