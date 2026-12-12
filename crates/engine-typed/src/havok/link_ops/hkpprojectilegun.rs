use super::{load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use std::cmp::Ordering;

const FLY_AXIS: u32 = esp(0x10);
const FLY_PRODUCT: u32 = esp(0x60);
const FLY_ROTATION: u32 = esp(0x90);
const FLY_SCRATCH: u32 = esp(0xc);
const RIGID_BODY_SET_TRANSFORM: u32 = 0x00ca_8890;
const TURN_EPSILON: u32 = 0x0107_18c0;
const TURN_SCALE: u32 = 0x0107_2f80;

const FLY_TRANSFORM: u32 = esp(0x20);
const fn esp(offset: u32) -> u32 {
    offset - 4
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn projectile_at(e: &Engine, gun: u32, index: u32) -> u32 {
    let array = e.mem.u32(gun + 0x2c);
    e.mem.u32(array + 4 * index)
}
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const GUN_PARTS_VTABLE: u32 = 0x010e_bf94;
const GUN_SECOND_BASE_VTABLE: u32 = 0x010e_bf74;
const SECOND_BASE_FINAL_VTABLE: u32 = 0x0104_dd7c;
const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;
const FIRST_PERSON_GUN_CONSTRUCTOR: u32 = 0x00e4_6660;
const GUN_VTABLE: u32 = 0x010e_bfb0;
// Typed from 00e44990
pub fn hkp_gun_projectile_fly_true(e: &mut Engine, body: Ptr, threshold: f32, turn_rate: f32) {
    let body = body.addr();
    e.with_stack(0xbc, |e, frame| {
        let f = frame.addr();
        let rows = [
            load_vec(e, body + 0x100),
            load_vec(e, body + 0x110),
            load_vec(e, body + 0x120),
        ];
        let velocity = load_vec(e, body + 0x1b0);
        let first_row = load_vec(e, body + 0xf0);
        for (index, row) in rows.into_iter().enumerate() {
            store_vec(
                e,
                f + FLY_TRANSFORM
                    + 0x10 * (u32::try_from(index).expect("index fits in a game word") + 1),
                row,
            );
        }
        let speed = sum3(zip_with(velocity, velocity, |a, b| a * b)).sqrt();
        e.mem.set_f32(f + FLY_SCRATCH, speed);
        store_vec(e, f + FLY_TRANSFORM, first_row);
        let faster = f64::from(x87_quiet(threshold)).partial_cmp(&f64::from(x87_quiet(speed)))
            == Some(Ordering::Less);
        if !faster {
            return;
        }
        let epsilon = x87_quiet(e.global::<f32>(TURN_EPSILON));
        let unit_factor = inverse_length(e, sum3(zip_with(velocity, velocity, |a, b| a * b)));
        let unit = velocity.map(|lane| unit_factor * lane);
        let plus = zip_with(
            shufps(first_row, first_row, 0xd2),
            shufps(unit, unit, 0xc9),
            |a, b| a * b,
        );
        let minus = zip_with(
            shufps(first_row, first_row, 0xc9),
            shufps(unit, unit, 0xd2),
            |a, b| a * b,
        );
        let cross = zip_with(plus, minus, |a, b| a - b);
        let squared = sum3(zip_with(cross, cross, |a, b| a * b));
        let length = squared.sqrt();
        e.mem.set_f32(f + FLY_SCRATCH, length);
        let length = x87_quiet(length);
        let longer = f64::from(length).partial_cmp(&f64::from(epsilon)) == Some(Ordering::Greater);
        if !longer {
            return;
        }
        let scale: f64 = e.global(TURN_SCALE);
        let angle =
            crate::native::to_float((f64::from(length) * f64::from(x87_quiet(turn_rate))) * scale);
        e.mem.set_f32(f + FLY_SCRATCH, angle);
        let angle = x87_quiet(e.mem.f32(f + FLY_SCRATCH));
        let axis_factor = inverse_length(e, squared);
        store_vec(e, f + FLY_AXIS, cross.map(|lane| axis_factor * lane));
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::object_ops::hkrotation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(f + FLY_ROTATION),
                f + FLY_AXIS,
                angle
            )
        );
        typed_call!(
            FAMILY,
            0x00cd_55b0,
            crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                e,
                Ptr::new(f + FLY_PRODUCT),
                Ptr::new(f + FLY_ROTATION),
                Ptr::new(f + FLY_TRANSFORM)
            )
        );
        for row in 0..3 {
            copy_vec(
                e,
                f + FLY_PRODUCT + 0x10 * row,
                f + FLY_TRANSFORM + 0x10 * row,
            );
        }
        e.call(RIGID_BODY_SET_TRANSFORM, &args![body, f + FLY_TRANSFORM]);
    });
}

// Typed from 00e44c70
pub fn first_step_runs_once_and_sets_the_flag(e: &mut Engine, this: Ptr) {
    let projectile = this.addr();
    if e.mem.u8(projectile + 0xc) & 1 == 0 {
        e.vcall(projectile, 0xc, &args![]);
        let flags = e.mem.u8(projectile + 0xc);
        e.mem.set_u8(projectile + 0xc, flags | 1);
    }
}

// Typed from 00e44cc0
pub fn removing_the_entity_needs_an_entity_and_runs_the_extra_function_for_flag_four(
    e: &mut Engine,
    this: Ptr,
) {
    let projectile = this.addr();
    let entity = e.mem.u32(projectile + 0x10);
    if entity == 0 {
        return;
    }
    e.with_stack(4, |e, scratch| {
        let world = e.mem.u32(entity + 8);
        typed_call!(
            FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                Ptr::new(world),
                Ptr::new(scratch.addr() + 3),
                Ptr::new(entity)
            )
        );
    });
    if e.mem.u8(projectile + 0xc) & 4 != 0 {
        let entity = e.mem.u32(projectile + 0x10);
        typed_call!(FAMILY,0x00c9_c140, crate::havok::dispatch_ops::hkpentity::listener_removal_nulls_the_first_match_or_the_element_before_the_data(e, Ptr::new(entity), projectile + 8));
    }
}

// Typed from 00e44cf0
pub fn releasing_the_entity_removes_it_from_a_world_it_is_in(e: &mut Engine, this: Ptr) {
    let projectile = this.addr();
    let entity = e.mem.u32(projectile + 0x10);
    if entity == 0 {
        return;
    }
    if e.mem.u32(entity + 8) != 0 {
        typed_call!(FAMILY,0x00e4_4cc0, crate::havok::link_ops::hkpprojectilegun::removing_the_entity_needs_an_entity_and_runs_the_extra_function_for_flag_four(e, this));
    }
    let entity = e.mem.u32(projectile + 0x10);
    e.call(REMOVE_REFERENCE, &args![entity]);
    e.mem.set_u32(projectile + 0x10, 0);
}

// Typed from 00e44d20
pub fn ageing_adds_the_step_unless_the_flag_is_set(e: &mut Engine, this: Ptr, step: f32) {
    let projectile = this.addr();
    if e.mem.u8(projectile + 0xc) & 1 != 0 {
        return;
    }
    let age = f64::from(x87_quiet(e.mem.f32(projectile + 0x14)));
    let step = x87_quiet(step);
    e.mem.set_f32(
        projectile + 0x14,
        crate::native::to_float(age + f64::from(step)),
    );
    e.vcall(projectile, 0x14, &args![step]);
}

// Typed from 00e44da0
pub fn projectiles_older_than_the_limit_take_their_first_step(
    e: &mut Engine,
    this: Ptr,
    limit: f32,
) {
    let gun = this.addr();
    let count = e.mem.i32(gun + 0x30);
    for index in 0..count {
        let projectile = projectile_at(e, gun, index as u32);
        let age = f64::from(x87_quiet(e.mem.f32(projectile + 0x14)));
        if f64::from(x87_quiet(limit)) < age {
            typed_call!(
                FAMILY,
                0x00e4_4c70,
                crate::havok::link_ops::hkpprojectilegun::first_step_runs_once_and_sets_the_flag(
                    e,
                    Ptr::new(projectile)
                )
            );
        }
    }
}

// Typed from 00e44de0
pub fn every_projectile_ages_and_its_second_flag_is_cleared(e: &mut Engine, this: Ptr, step: f32) {
    let gun = this.addr();
    let count = e.mem.i32(gun + 0x30);
    for index in 0..count {
        let projectile = projectile_at(e, gun, index as u32);
        typed_call!(
            FAMILY,
            0x00e4_4d20,
            crate::havok::link_ops::hkpprojectilegun::ageing_adds_the_step_unless_the_flag_is_set(
                e,
                Ptr::new(projectile),
                x87_quiet(step)
            )
        );
    }
}

// Typed from 00e44e10
pub fn every_projectile_ages_and_its_second_flag_is_cleared_ov2(e: &mut Engine, this: Ptr) {
    let gun = this.addr();
    let count = e.mem.i32(gun + 0x30);
    for index in 0..count {
        let projectile = projectile_at(e, gun, index as u32);
        let flags = e.mem.u8(projectile + 0xc);
        e.mem.set_u8(projectile + 0xc, flags & 0xfd);
    }
}

// Typed from 00e44e70
pub fn the_part_destructor_walks_the_vtables_down_to_the_base_object(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, GUN_PARTS_VTABLE);
    e.mem.set_u32(object + 8, GUN_SECOND_BASE_VTABLE);
    typed_call!(FAMILY,0x00e4_4cf0, crate::havok::link_ops::hkpprojectilegun::releasing_the_entity_removes_it_from_a_world_it_is_in(e, this));
    e.mem.set_u32(object + 8, SECOND_BASE_FINAL_VTABLE);
    e.mem.set_u32(object, BASE_OBJECT_VTABLE);
}

// Typed from 00e44ef0
pub fn finished_projectiles_are_released_by_moving_the_last_into_their_place(
    e: &mut Engine,
    this: Ptr,
) {
    let gun = this.addr();
    let mut count = e.mem.i32(gun + 0x30);
    let mut index: i32 = 0;
    while index < count {
        let projectile = projectile_at(e, gun, index as u32);
        if e.mem.u8(projectile + 0xc) & 1 != 0 {
            e.call(REMOVE_REFERENCE, &args![projectile]);
            let last = e.mem.i32(gun + 0x30).wrapping_sub(1);
            e.mem.set_i32(gun + 0x30, last);
            if last != index {
                let array = e.mem.u32(gun + 0x2c);
                let moved = e.mem.u32(array + 4 * last as u32);
                e.mem.set_u32(array + 4 * index as u32, moved);
            }
            count -= 1;
            index -= 1;
        }
        index += 1;
    }
}

// Typed from 00e44f30
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_projectile_gun_on_update(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    typed_call!(FAMILY,0x00e4_4de0, crate::havok::link_ops::hkpprojectilegun::every_projectile_ages_and_its_second_flag_is_cleared(e, this, x87_quiet(step)));
    typed_call!(FAMILY,0x00e4_4e10, crate::havok::link_ops::hkpprojectilegun::every_projectile_ages_and_its_second_flag_is_cleared_ov2(e, this));
    typed_call!(FAMILY,0x00e4_4ef0, crate::havok::link_ops::hkpprojectilegun::finished_projectiles_are_released_by_moving_the_last_into_their_place(e, this));
}

// Typed from 00e44fc0
pub fn constructors_set_the_vtable_and_an_empty_array(
    e: &mut Engine,
    this: Ptr,
    word_0: u32,
    word_1: u32,
) -> Ptr {
    let gun = this.addr();
    e.call(FIRST_PERSON_GUN_CONSTRUCTOR, &args![this]);
    let reload = x87_quiet_bits(e.mem.u32(DEFAULT_RELOAD_TIME));
    e.mem.set_u32(gun + 0x24, reload);
    e.mem.set_f32(gun + 0x28, 0.0);
    e.mem.set_u32(gun, GUN_VTABLE);
    e.mem.set_u32(gun + 0x20, 5);
    e.mem.set_u32(gun + 0x2c, 0);
    e.mem.set_u32(gun + 0x30, 0);
    e.mem.set_u32(gun + 0x34, 0x8000_0000);
    e.mem.set_u32(gun + 0x38, word_0);
    e.mem.set_u32(gun + 0x3c, word_1);
    this
}

// Typed from 00e45090
pub fn the_second_base_thunk_and_the_flag_setter(e: &mut Engine, this: Ptr, word: u32) {
    e.vcall(this.addr().wrapping_sub(8), 0x10, &args![word]);
}
