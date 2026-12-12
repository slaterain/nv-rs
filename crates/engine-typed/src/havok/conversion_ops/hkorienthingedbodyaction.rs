use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const APPLY_SLOT: u32 = 0x54;
const HALF: u32 = 0x0101_6248;
const SQUARE_BIAS: u32 = 0x010c_71e0;
const THREE: u32 = 0x0101_7718;
type Vec4 = [f32; 4];
const ZERO: u32 = 0x0101_1d78;
fn absolute(e: &Engine, lanes: Vec4) -> Vec4 {
    let mask = e.mem.u32(SIGN_MASK);
    lanes.map(|lane| f32::from_bits(lane.to_bits() & mask))
}
#[allow(clippy::eq_op)] // The fourth SIMD lane subtracts the same product, preserving NaN for nonfinite values.
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[2] * b[1] - a[1] * b[2],
        a[0] * b[2] - a[2] * b[0],
        a[1] * b[0] - a[0] * b[1],
        a[3] * b[3] - a[3] * b[3],
    ]
}
fn largest_lane(lanes: Vec4) -> usize {
    let strictly_larger = |a: f32, b: f32| f64::from(a) > f64::from(b);
    if strictly_larger(lanes[1], lanes[0]) {
        if strictly_larger(lanes[2], lanes[1]) {
            2
        } else {
            1
        }
    } else if strictly_larger(lanes[2], lanes[0]) {
        2
    } else {
        0
    }
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
#[allow(clippy::eq_op)] // Preserve the fourth lane for nonfinite inputs.
fn turned(turn: Vec4, vector: Vec4, bias: Vec4) -> Vec4 {
    let w = turn[3];
    let dot = sum3(std::array::from_fn(|lane| vector[lane] * turn[lane]));
    let cross = [
        vector[2] * turn[1] - vector[1] * turn[2],
        vector[0] * turn[2] - vector[2] * turn[0],
        vector[1] * turn[0] - vector[0] * turn[1],
        vector[3] * turn[3] - vector[3] * turn[3],
    ];
    std::array::from_fn(|lane| {
        let half = (w * w + bias[lane]) * vector[lane];
        let sum = half + dot * turn[lane];
        let both = cross[lane] * w + sum;
        both + both
    })
}
const SIGN_MASK: u32 = 0x0101_7d10;
// Typed from 00d2ad50
pub fn hk_orient_hinged_body_action_apply_action(e: &mut Engine, this: u32, info: u32) {
    if e.mem.u8(this + 0x5c) == 0 {
        return;
    }
    let body = e.mem.u32(this + 0x18);
    let bias = load_vec(e, SQUARE_BIAS);
    let turn = load_vec(e, body + 0x160);
    let first = load_vec(e, this + 0x30);
    let turned_first = turned(turn, first, bias);
    let second = load_vec(e, this + 0x20);
    let turn_again = load_vec(e, body + 0x160);
    let turned_second = turned(turn_again, second, bias);
    let reference = load_vec(e, this + 0x40);
    let products: Vec4 = std::array::from_fn(|lane| turned_second[lane] * reference[lane]);
    let reach = -x87_quiet(sum3(products));
    let moved: Vec4 = std::array::from_fn(|lane| reach * turned_second[lane] + reference[lane]);
    let squares: Vec4 = moved.map(|lane| lane * lane);
    let sum = sum3(squares);
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let refined = (half * estimate) * step;
    let inverse = if sum == zero { 0.0 } else { refined };
    let direction: Vec4 = moved.map(|lane| inverse * lane);
    let aligned: Vec4 = std::array::from_fn(|lane| direction[lane] * turned_first[lane]);
    let cosine = x87_quiet(sum3(aligned));
    let angle = typed_call!(FAMILY, 0x00c7_4a70, crate::havok::maths::acos(e, cosine));
    let angle = x87_quiet(angle);
    e.mem.set_f32(this + 0x58, angle);
    let axis = cross(direction, turned_first);
    let axis_magnitudes = absolute(e, axis);
    let axis_pick = x87_quiet(axis[largest_lane(axis_magnitudes)]);
    let hinge_magnitudes = absolute(e, turned_second);
    let hinge_pick = x87_quiet(turned_second[largest_lane(hinge_magnitudes)]);
    if (axis_pick < 0.0) != (hinge_pick < 0.0) {
        e.mem.set_f32(this + 0x58, -angle);
    }
    let dt = e.mem.f32(info + 0xc);
    let damping_step = x87_quiet(e.mem.f32(this + 0x54));
    let spin_gain = f64::from(x87_quiet(e.mem.f32(this + 0x50)));
    let velocity = load_vec(e, body + 0x1c0);
    let damping_scale = crate::native::to_float(f64::from(damping_step) * f64::from(dt));
    let damping: Vec4 = velocity.map(|lane| damping_scale * lane);
    let stored_angle = f64::from(e.mem.f32(this + 0x58));
    let impulse_scale = crate::native::to_float((spin_gain * stored_angle) * f64::from(dt));
    let impulse: Vec4 =
        std::array::from_fn(|lane| impulse_scale * turned_second[lane] - damping[lane]);
    typed_call!(
        FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, Ptr::new(body))
    );
    e.with_stack(0x10, |e, vector| {
        store_vec(e, vector.addr(), impulse);
        e.vcall(body + 0xe0, APPLY_SLOT, &args![vector]);
    });
}
