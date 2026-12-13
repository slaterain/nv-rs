use super::{load_vec, shufps, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
fn cross(x: Vec4, y: Vec4) -> Vec4 {
    let left = zip_with(shufps(x, x, 0xc9), shufps(y, y, 0xd2), |p, q| p * q);
    let right = zip_with(shufps(x, x, 0xd2), shufps(y, y, 0xc9), |p, q| p * q);
    zip_with(left, right, |p, q| p - q)
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let inverse = inverse_length(e, dot3(v, v));
    v.map(|lane| inverse * lane)
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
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

// Typed from 00d1ff80
pub fn the_unit_normal_of_three_points(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) {
    let av = load_vec(e, a.addr());
    let bv = load_vec(e, b.addr());
    let cv = load_vec(e, c.addr());
    let ab = zip_with(bv, av, |p, q| p - q);
    let bc = zip_with(cv, bv, |p, q| p - q);
    let normal = normalised(e, cross(ab, bc));
    store_vec(e, out.addr(), normal);
}
