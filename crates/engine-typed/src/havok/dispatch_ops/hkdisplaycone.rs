use super::{load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const FRAME_SIZE: u32 = 0x30;
const FULL_TURN: u32 = 0x0101_ff48;
const PERPENDICULAR: u32 = 0x00;
const STEP_ROTATION: u32 = 0x20;
const TILT_ROTATION: u32 = 0x10;
fn magnitude(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits) & 0x7fff_ffff)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let factor = inverse_length(e, sum3(zip_with(v, v, |a, b| a * b)));
    v.map(|lane| factor * lane)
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

fn rotate_by_quaternion(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let bias = load_vec(e, ROTATION_BIAS);
    let dot = sum3(zip_with(q, v, |a, b| a * b));
    let forward = zip_with(shufps(q, q, 0xc9), shufps(v, v, 0xd2), |a, b| a * b);
    let backward = zip_with(shufps(q, q, 0xd2), shufps(v, v, 0xc9), |a, b| a * b);
    let w = q[3];
    let cross = zip_with(forward, backward, |a, b| a - b).map(|lane| lane * w);
    let ww = w * w;
    let rest: Vec4 = std::array::from_fn(|lane| (ww + bias[lane]) * v[lane] + dot * q[lane]);
    let sum = zip_with(cross, rest, |a, b| a + b);
    sum.map(|lane| lane + lane)
}
const ROTATION_BIAS: u32 = 0x010c_71e0;

// Typed from 00de54b0
pub fn hk_display_cone_generate_cone_vertices(e: &mut Engine, this: Ptr, out: Ptr) {
    let me = this.addr();
    let array = out.addr();
    let count = e.mem.i32(me + 0x80);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < count {
        let doubled = capacity.wrapping_add(capacity) as i32;
        let new_capacity = count.max(doubled) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_i32(array + 4, count);
    let direction_bits: [u32; 3] = std::array::from_fn(|i| {
        e.mem
            .u32(me + 0x70 + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    let first_magnitude = magnitude(direction_bits[0]);
    let second_magnitude = magnitude(direction_bits[1]);
    let third_magnitude = magnitude(direction_bits[2]);
    let mut smallest = first_magnitude;
    let mut first_lane = 1usize;
    let mut other_lane = 0usize;
    if smallest > second_magnitude {
        smallest = second_magnitude;
        first_lane = 0;
        other_lane = 1;
    }
    let mut second_lane = 2usize;
    if smallest > third_magnitude {
        second_lane = other_lane;
    }
    let mut perpendicular: Vec4 = [0.0; 4];
    perpendicular[first_lane] = x87_quiet(
        e.mem
            .f32(me + 0x70 + 4 * u32::try_from(second_lane).expect("index fits in a game word")),
    );
    perpendicular[second_lane] = -x87_quiet(
        e.mem
            .f32(me + 0x70 + 4 * u32::try_from(first_lane).expect("index fits in a game word")),
    );
    let tilt_angle = f32::from_bits(x87_quiet_bits(e.mem.u32(me + 0x84)));
    let perpendicular = normalised(e, perpendicular);
    let step_angle = crate::native::to_float(e.global::<f64>(FULL_TURN) / f64::from(count));
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame + PERPENDICULAR, perpendicular);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + TILT_ROTATION),
                Ptr::new(frame + PERPENDICULAR),
                tilt_angle
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + STEP_ROTATION),
                Ptr::new(me + 0x70),
                step_angle
            )
        );
        let tilt = load_vec(e, frame + TILT_ROTATION);
        let axis = load_vec(e, me + 0x70);
        let mut direction = rotate_by_quaternion(e, tilt, axis);
        if count > 0 {
            let mut side = 0i32;
            loop {
                let data = e.mem.u32(array);
                let slot = data.wrapping_add((side as u32).wrapping_mul(16));
                copy_vec(e, me + 0x60, slot);
                let scale = e.mem.f32(me + 0x88);
                let apex = load_vec(e, slot);
                let vertex = zip_with(direction.map(|lane| scale * lane), apex, |a, b| a + b);
                store_vec(e, slot, vertex);
                let step = load_vec(e, frame + STEP_ROTATION);
                direction = rotate_by_quaternion(e, step, direction);
                side = side.wrapping_add(1);
                if side >= e.mem.i32(me + 0x80) {
                    break;
                }
            }
        }
    });
}
