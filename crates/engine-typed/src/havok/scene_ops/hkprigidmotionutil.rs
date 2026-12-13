use super::{add_lanes, load_bits, load_vec, mul, store_bits, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn step_motion(e: &mut Engine, info: u32, state: u32, frame: u32) {
    let angular = load_bits(e, state + 0xe0);
    let linear = load_bits(e, state + 0xd0);
    let abs_mask = load_bits(e, ABS_MASK);
    let limit = load_vec(e, VELOCITY_LIMIT);
    let valid = mask_below(angular, abs_mask, limit)
        & mask_below(linear, abs_mask, limit)
        & mask_ordered(angular)
        & mask_ordered(linear)
        & 7;
    if valid != 7 {
        let reset = load_bits(e, VELOCITY_RESET);
        store_bits(e, state + 0xd0, reset);
        let reset = load_bits(e, VELOCITY_RESET);
        store_bits(e, state + 0xe0, reset);
    }

    let position = load_bits(e, state + 0x60);
    store_bits(e, state + 0x50, position);
    let first = x87_quiet_bits(e.mem.u32(info));
    e.mem.set_u32(state + 0x5c, first);

    let velocity = load_vec(e, state + 0xd0);
    let quality = u32::from(e.mem.u8(state + 0xbc));
    store_vec(e, frame + 0x50, velocity);
    let speed_squared = sum3(mul(velocity, velocity));
    let top_speed = e.mem.f32(QUALITY_TABLE + quality * 4);
    let limit_squared = f64::from(top_speed) * f64::from(top_speed);
    if f64::from(speed_squared) > limit_squared {
        let speed = x87_root(e, speed_squared);
        let inverse = crate::native::to_float(1.0 / f64::from(speed));
        let factor = crate::native::to_float(f64::from(inverse) * f64::from(top_speed));
        let scaled = mul(splat(factor), load_vec(e, frame + 0x50));
        store_vec(e, state + 0xd0, scaled);
    }

    let step = x87_quiet(e.mem.f32(info + 8));
    let velocity = load_vec(e, state + 0xd0);
    let moved = add_lanes(mul(splat(step), velocity), load_vec(e, state + 0x60));
    store_vec(e, state + 0x60, moved);
    let second = x87_quiet_bits(e.mem.u32(info + 0xc));
    e.mem.set_u32(state + 0x6c, second);

    let rotation = load_bits(e, state + 0x80);
    store_bits(e, frame + 0x30, rotation);
    let angular_quality = u32::from(e.mem.u8(state + 0xbd));
    let kept = load_bits(e, frame + 0x30);
    store_bits(e, state + 0x70, kept);

    let raw_step = e.mem.f32(info + 8);
    let half = e.mem.f64(HALF);
    let angular_velocity = load_vec(e, state + 0xe0);
    let half_step = crate::native::to_float(f64::from(raw_step) * half);
    store_vec(e, frame + 0x50, angular_velocity);
    let half_angle = mul(splat(half_step), angular_velocity);
    store_vec(e, frame + 0x40, half_angle);
    let angle_squared = sum3(mul(half_angle, half_angle));
    let angle_estimate =
        crate::native::to_float(f64::from(angle_squared) * e.mem.f64(ANGLE_FACTOR));

    let allowed = e.mem.f32(QUALITY_TABLE + angular_quality * 4);
    let mut allowed = crate::native::to_float(f64::from(allowed) * f64::from(raw_step));
    if f64::from(allowed) > e.mem.f64(ANGLE_LIMIT) {
        allowed = x87_quiet(e.global::<f32>(ANGLE_LIMIT_FLOAT));
    }
    let allowed_squared = crate::native::to_float(f64::from(allowed) * f64::from(allowed));
    let first_coefficient = e.mem.f64(SERIES_FIRST);
    let second_coefficient = e.mem.f64(SERIES_SECOND);
    let third_coefficient = e.mem.f64(SERIES_THIRD);

    let (cosine, kept_angle) = if allowed_squared >= angle_estimate {
        let estimate = f64::from(angle_estimate);
        let squared = crate::native::to_float(estimate * estimate);
        let first = 1.0 - first_coefficient * estimate;
        let second = first - second_coefficient * f64::from(squared);
        let third = f64::from(squared) * (estimate * third_coefficient);
        (crate::native::to_float(second - third), angle_estimate)
    } else {
        let root = x87_root(e, angle_estimate);
        let inverse = crate::native::to_float(1.0 / f64::from(root));
        let factor = crate::native::to_float(f64::from(inverse) * f64::from(allowed));
        let scaled_velocity = mul(splat(factor), load_vec(e, frame + 0x50));
        store_vec(e, state + 0xe0, scaled_velocity);
        let fourth =
            crate::native::to_float(f64::from(allowed_squared) * f64::from(allowed_squared));
        let scaled_angle = mul(splat(factor), load_vec(e, frame + 0x40));
        store_vec(e, frame + 0x40, scaled_angle);
        let squared = f64::from(allowed_squared);
        let first = 1.0 - first_coefficient * squared;
        let second = first - second_coefficient * f64::from(fourth);
        let third = f64::from(fourth) * (squared * third_coefficient);
        (crate::native::to_float(second - third), allowed_squared)
    };
    e.mem.set_f32(frame + 0x4c, cosine);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(frame + 0x30),
            Ptr::new(frame + 0x40),
            Ptr::new(frame + 0x30)
        )
    );
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(frame + 0x30))
    );

    let delta = load_vec(e, frame + 0x40);
    store_vec(e, state + 0xa0, add_lanes(delta, delta));
    let angle = x87_root(e, kept_angle);
    let rotated = load_bits(e, frame + 0x30);
    let angle_pi = crate::native::to_float(f64::from(angle) * e.mem.f64(PI));
    e.mem.set_f32(state + 0xac, angle_pi);
    store_bits(e, state + 0x80, rotated);
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            Ptr::new(state + 0x10),
            Ptr::new(state + 0x80)
        )
    );

    let centre = load_vec(e, state + 0x90);
    let column_1 = load_vec(e, state + 0x20);
    let column_0 = load_vec(e, state + 0x10);
    let first = mul(splat(centre[1]), column_1);
    let second = mul(splat(centre[0]), column_0);
    let sum = add_lanes(first, second);
    let column_2 = load_vec(e, state + 0x30);
    let third = mul(splat(centre[2]), column_2);
    let position = load_vec(e, state + 0x60);
    let rotated_centre = add_lanes(sum, third);
    let translation = zip_with(position, rotated_centre, |a, b| a - b);
    store_vec(e, state + 0x40, translation);
}
const ABS_MASK: u32 = 0x0101_7d10;
const ANGLE_FACTOR: u32 = 0x010c_e4b0;
const ANGLE_LIMIT: u32 = 0x0106_b9e8;
const ANGLE_LIMIT_FLOAT: u32 = 0x0101_77e8;
const HALF: u32 = 0x0101_1588;
const PI: u32 = 0x0101_ff40;
const QUALITY_TABLE: u32 = 0x010c_7948;
const SERIES_FIRST: u32 = 0x010c_e4a8;
const SERIES_SECOND: u32 = 0x010c_e4a0;
const SERIES_THIRD: u32 = 0x010c_e498;
const VELOCITY_LIMIT: u32 = 0x010c_bf80;
const VELOCITY_RESET: u32 = 0x0126_8370;

fn mask_below(bits: [u32; 4], mask: [u32; 4], limit: Vec4) -> u32 {
    (0..4).fold(0, |all, lane| {
        if f32::from_bits(bits[lane] & mask[lane]) < limit[lane] {
            all | 1 << lane
        } else {
            all
        }
    })
}
fn mask_ordered(bits: [u32; 4]) -> u32 {
    (0..4).fold(0, |all, lane| {
        let value = f32::from_bits(bits[lane]);
        if !value.is_nan() {
            all | 1 << lane
        } else {
            all
        }
    })
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn x87_root(e: &mut Engine, value: f32) -> f32 {
    x87_quiet(crate::native::to_float(
        e.call(X87_SQRT, &args![f64::from(value)]).f64(),
    ))
}
const X87_SQRT: u32 = 0x00ec_6040;

type Vec4 = [f32; 4];

// Typed from 00d28680
pub fn hk_rigid_motion_util_step(e: &mut Engine, info: Ptr, motions: Ptr, count: i32, offset: u32) {
    let mut remaining = count.wrapping_sub(1);
    if remaining < 0 {
        return;
    }
    let mut list = motions.addr();
    e.with_stack(0x60, |e, frame| loop {
        let state = e.mem.u32(list).wrapping_add(offset);
        if e.mem.u8(state + 8) != 5 {
            step_motion(e, info.addr(), state, frame.addr());
        }
        list = list.wrapping_add(4);
        remaining = remaining.wrapping_sub(1);
        if remaining < 0 {
            break;
        }
    });
}
