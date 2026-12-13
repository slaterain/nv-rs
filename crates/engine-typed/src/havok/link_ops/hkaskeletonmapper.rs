use super::{load_vec, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const HALF_LANES: u32 = 0x010c_71d0;
const THREE_LANES: u32 = 0x010c_71c0;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}

// Typed from 00ce2a50
pub fn two_vectors_are_scaled_to_unit_length_by_their_first_three_lanes(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
) -> Ptr {
    let (first_at, second_at) = (first.addr(), second.addr());
    let a = load_vec(e, first_at);
    let b = load_vec(e, second_at);
    let squared_a = dot3(a, a);
    let squared_b = dot3(b, b);
    let lanes = [squared_a, squared_a, squared_a, squared_b];
    let three = load_vec(e, THREE_LANES);
    let half = load_vec(e, HALF_LANES);
    let scale: Vec4 = std::array::from_fn(|lane| {
        let estimate = rsqrt_estimate(lanes[lane]);
        (three[lane] - (estimate * lanes[lane]) * estimate) * (estimate * half[lane])
    });
    store_vec(e, first_at, mul4(splat(scale[0]), a));
    let b = load_vec(e, second_at);
    store_vec(e, second_at, mul4(splat(scale[3]), b));
    second
}
