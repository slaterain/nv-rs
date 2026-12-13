use super::{load_bits, load_vec, mul, shufps, splat, store_bits, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const HALF_F64: u32 = 0x0101_1588;
const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const LOWER_BOUND: u32 = 0x010c_b650;
const OPPOSITE_DIRECTIONS: u32 = 0x00cb_2700;
const UPPER_BOUND: u32 = 0x0109_deb0;
const X87_SQRT: u32 = 0x00ec_6040;
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}

// Typed from 00cdb910
pub fn opposite_directions_are_left_to_the_other_function(
    e: &mut Engine,
    this: Ptr,
    t: f32,
    vector_a: u32,
    vector_b: u32,
) {
    let this = this.addr();
    let a = load_vec(e, vector_a);
    let b = load_vec(e, vector_b);
    let d = sum3(mul(b, a));
    let t64 = f64::from(t);
    let x = crate::native::to_float((1.0 - t64) + t64 * f64::from(d));
    let half = e.mem.f64(HALF_F64);
    let h = crate::native::to_float((1.0 + f64::from(x)) * half);
    if h <= 0.0 {
        e.call(OPPOSITE_DIRECTIONS, &args![this, vector_a]);
        return;
    }
    if f64::from(d) < e.mem.f64(LOWER_BOUND) {
        e.call(OPPOSITE_DIRECTIONS, &args![this, vector_a]);
        return;
    }
    if f64::from(d) > e.mem.f64(UPPER_BOUND) {
        let identity = load_bits(e, IDENTITY_ROTATION);
        store_bits(e, this, identity);
        return;
    }
    let root = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(h)]).f64());
    let factor = crate::native::to_float((t64 * half) / f64::from(root));
    let scaled = mul(cross(a, b), splat(factor));
    let rotation = [scaled[0], scaled[1], scaled[2], root];
    let squares = mul(rotation, rotation);
    let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
    let zero = e.mem.f32(ZERO_F32);
    let three = e.mem.f32(THREE_F32);
    let half32 = e.mem.f32(HALF_F32);
    let scale = normalising_scale(sum, zero, half32, three);
    store_vec(e, this, mul(splat(scale), rotation));
}
