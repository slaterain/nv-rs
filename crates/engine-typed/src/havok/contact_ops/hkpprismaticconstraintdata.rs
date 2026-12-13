use super::{load_vec, store_vec};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const PIVOT_A: u32 = 0x50;
const PIVOT_B: u32 = 0x90;
const ROTATION_A: u32 = 0x20;
const ROTATION_B: u32 = 0x60;
fn cross_yzx_sse(a: Vec4, b: Vec4, a_first: bool) -> Vec4 {
    use engine_core::sse::{mulps, subps};
    let (a_yzx, a_zxy) = (shufps(a, a, 0xc9), shufps(a, a, 0xd2));
    let (b_yzx, b_zxy) = (shufps(b, b, 0xc9), shufps(b, b, 0xd2));
    if a_first {
        subps(mulps(a_yzx, b_zxy), mulps(a_zxy, b_yzx))
    } else {
        subps(mulps(b_zxy, a_yzx), mulps(b_yzx, a_zxy))
    }
}
fn normalised_sse(e: &Engine, v: Vec4) -> Vec4 {
    use engine_core::sse::{add as add_lanes, mulps};
    let squares = mulps(v, v);
    let factor = inverse_length(e, add_lanes(squares[2], add_lanes(squares[1], squares[0])));
    mulps([factor; 4], v)
}

type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
// Typed from 00d4fba0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn prismatic_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    axis_a: u32,
    axis_b: u32,
    second_a: u32,
    second_b: u32,
) {
    let data = this.addr();
    let pivot = load_vec(e, pivot_a);
    store_vec(e, data + PIVOT_A, pivot);
    let pivot = load_vec(e, pivot_b);
    store_vec(e, data + PIVOT_B, pivot);
    // The SSE NaN rules throughout; body A's cross product has the second vector's shuffles
    // as the `MULPS` destinations, body B's the first vector's.
    for (rows, axis, second, a_first) in [
        (data + ROTATION_A, axis_a, second_a, false),
        (data + ROTATION_B, axis_b, second_b, true),
    ] {
        let vector = load_vec(e, axis);
        store_vec(e, rows, normalised_sse(e, vector));
        let vector = load_vec(e, second);
        store_vec(e, rows + 0x10, vector);
        let vector = load_vec(e, rows + 0x10);
        store_vec(e, rows + 0x10, normalised_sse(e, vector));
        let first = load_vec(e, rows);
        let second = load_vec(e, rows + 0x10);
        store_vec(e, rows + 0x20, cross_yzx_sse(first, second, a_first));
    }
}
