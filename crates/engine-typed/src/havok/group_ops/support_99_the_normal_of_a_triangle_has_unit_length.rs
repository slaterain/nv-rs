use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn inverse_length(e: &Engine, squared: f32) -> f32 {
    let zero = f32::from_bits(e.mem.u32(ZERO));
    let half = f32::from_bits(e.mem.u32(HALF));
    let three = f32::from_bits(e.mem.u32(THREE));
    refined_inverse_length(squared, zero, half, three)
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
// Typed from 00ddd620
pub fn the_normal_of_a_triangle_has_unit_length(e: &mut Engine, a: u32, b: u32, c: u32, out: u32) {
    let vb = load_vec4(e, b);
    let va = load_vec4(e, a);
    let ab = sub4(vb, va);
    let vc = load_vec4(e, c);
    let bc = sub4(vc, vb);
    let n = sub4(
        mul4(rotate_c9(ab), rotate_d2(bc)),
        mul4(rotate_d2(ab), rotate_c9(bc)),
    );
    let squared = sum3(mul4(n, n));
    let factor = inverse_length(e, squared);
    store_vec4(e, out, mul4([factor; 4], n));
}

// Typed from 00ddd6f0
pub fn matching_corners_are_noted_and_new_ones_appended(
    e: &mut Engine,
    base: u32,
    other: u32,
    index: i32,
    out_vectors: u32,
    out_indices: u32,
) -> u32 {
    for (slot, step) in [0i32, 1, 2].into_iter().enumerate() {
        let number = index.wrapping_add(step).wrapping_rem(3);
        let from = base.wrapping_add((number as u32).wrapping_shl(4));
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(
                out_vectors
                    + 0x10 * u32::try_from(slot).expect("index fits in a game word")
                    + 4 * lane,
                word,
            );
        }
    }
    let mut count = 3u32;
    let mut cursor = out_vectors + 0x30;
    let mut at = other;
    for number in 0..3u32 {
        let vector = load_vec4(e, at);
        let mut matched = false;
        for slot in 0..2u32 {
            let output = load_vec4(e, out_vectors + 0x10 * slot);
            let difference = sub4(output, vector);
            let squared = sum3(mul4(difference, difference));
            let flags = compare_flags(0.0, x87_m32(squared.to_bits()));
            if !test_parity_even(flags, 0x44) {
                e.mem.set_u32(out_indices + 4 * slot, number);
                matched = true;
                break;
            }
        }
        if !matched {
            count += 1;
            store_vec4(e, cursor, vector);
            cursor += 0x10;
        }
        at += 0x10;
    }
    count
}

// Typed from 00ddd7e0
pub fn the_angle_comes_from_the_atan_approximation_of_the_two_dot_products(
    e: &mut Engine,
    points: u32,
    out_a: u32,
    out_b: u32,
) -> f64 {
    // The exe aligns ESP, then `SUB ESP,0x28` and two pushes: a 0x30-byte frame, the two normals
    // at +0x10 and +0x20 (00ddd7ee, 00ddd801).
    with_aligned_frame(e, 0x30, |e, frame| {
        let p0 = points;
        let p1 = points + 0x10;
        let first = frame + 0x10;
        let second = frame + 0x20;
        typed_call!(FAMILY,0x00dd_d620, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(e, p0, p1, points + 0x20, first));
        typed_call!(FAMILY,0x00dd_d620, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(e, p1, p0, points + 0x30, second));
        let from = load_vec4(e, p0);
        let to = load_vec4(e, p1);
        let edge = sub4(to, from);
        let squared = sum3(mul4(edge, edge));
        let factor = inverse_length(e, squared);
        let along = mul4([factor; 4], edge);
        let n1 = load_vec4(e, first);
        let cross = sub4(
            mul4(rotate_d2(n1), rotate_c9(along)),
            mul4(rotate_c9(n1), rotate_d2(along)),
        );
        let n2 = load_vec4(e, second);
        let projected = sum3(mul4(cross, n2));
        e.mem.set_u32(out_a, x87_quiet(projected).to_bits());
        let dot = sum3(mul4(n2, n1));
        e.mem.set_u32(out_b, x87_quiet(dot).to_bits());
        let stored = x87_quiet_bits(e.mem.u32(out_a));
        e.call(
            ATAN2_APPROXIMATION,
            &args![stored, x87_quiet_bits(dot.to_bits())],
        )
        .f64()
    })
}
