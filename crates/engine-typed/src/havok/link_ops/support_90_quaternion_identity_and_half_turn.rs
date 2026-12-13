use super::{load_vec, splat, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const HALF_SCALAR: u32 = 0x0101_6248;
const HALF_VECTOR: u32 = 0x010c_71d0;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const NEAR_MINUS_ONE: u32 = 0x010c_b630;
const NEAR_ONE: u32 = 0x010c_b620;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE_SCALAR: u32 = 0x0101_7718;
const THREE_VECTOR: u32 = 0x010c_71c0;
const ZERO_SCALAR: u32 = 0x0101_1d78;
fn ld(e: &Engine, at: u32) -> V {
    load_vec(e, at)
}
fn rsqrtps(src: V) -> V {
    src.map(rsqrt_estimate)
}
fn st(e: &mut Engine, at: u32, v: V) {
    store_vec(e, at, v);
}
fn xorps(a: V, b: V) -> V {
    std::array::from_fn(|lane| f32::from_bits(a[lane].to_bits() ^ b[lane].to_bits()))
}
type V = Vec4;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
// Typed from 00cd9d10
pub fn quaternion_identity_and_half_turn(e: &mut Engine, this: Ptr, a0: Ptr, a1: Ptr) {
    let p = ld(e, a0.addr());
    let q = ld(e, a1.addr());
    let dot = sum_of_three(mulps(q, p));
    let dot_splat = splat(dot);
    let limit = ld(e, NEAR_ONE);
    let mirrored = xorps(ld(e, SIGN_MASK), limit);
    let above = (0..4).any(|lane| limit[lane] < dot_splat[lane]);
    let below = (0..4).any(|lane| dot_splat[lane] < mirrored[lane]);
    if above {
        let identity = ld(e, IDENTITY_QUATERNION);
        st(e, this.addr(), identity);
        return;
    }
    if below {
        typed_call!(
            FAMILY,
            0x00cb_2700,
            crate::havok::link_ops::hkquaternion::makes_a_unit_perpendicular(e, this, a0)
        );
        return;
    }
    let half = ld(e, HALF_VECTOR);
    let three = ld(e, THREE_VECTOR);
    let s = addps(mulps(half, dot_splat), half);
    let r = rsqrtps(s);
    let r_s_r = mulps(mulps(r, s), r);
    let r_half = mulps(r, ld(e, HALF_VECTOR));
    let n = mulps(subps(three, r_s_r), r_half);
    let cross = subps(
        mulps(shufps(q, q, 0xd2), shufps(p, p, 0xc9)),
        mulps(shufps(q, q, 0xc9), shufps(p, p, 0xd2)),
    );
    let near_minus_one = ld(e, NEAR_MINUS_ONE);
    let refine = (0..4).any(|lane| dot_splat[lane] < near_minus_one[lane]);
    let mut scale = mulps(n, ld(e, HALF_VECTOR));
    if refine {
        let zero = e.mem.f32(ZERO_SCALAR);
        let squares = mulps(cross, cross);
        let length_squared = sum_of_three(squares);
        let r2 = rsqrt_estimate(length_squared);
        let difference = subps(s, dot_splat);
        let refined_r2 = (length_squared * r2) * r2;
        let three_scalar = e.mem.f32(THREE_SCALAR);
        let half_scalar = e.mem.f32(HALF_SCALAR);
        let inverse_length = (half_scalar * r2) * (three_scalar - refined_r2);
        let factor = if length_squared == zero {
            0.0
        } else {
            inverse_length
        };
        let r3 = rsqrtps(difference);
        let r3_diff_r3 = mulps(mulps(r3, difference), r3);
        let r3_half = mulps(r3, ld(e, HALF_VECTOR));
        let root = mulps(mulps(subps(three, r3_diff_r3), r3_half), difference);
        scale = mulps(root, splat(factor));
    }
    let axis = mulps(scale, cross);
    let w = mulps(s, n);
    st(e, this.addr(), [axis[0], axis[1], axis[2], w[3]]);
}
