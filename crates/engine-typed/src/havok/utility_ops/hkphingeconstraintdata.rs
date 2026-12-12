use super::{load_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn beside(axis: Vec4) -> Vec4 {
    let [x, y, z] = [0, 1, 2].map(|lane| x87_quiet(axis[lane]).abs());
    let (index_a, index_b, smaller) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let index_c = if smaller > z { index_b } else { 2 };
    let mut v = [0.0f32; 4];
    v[index_a] = x87_quiet(axis[index_c]);
    v[index_c] = -x87_quiet(axis[index_a]);
    v
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let squares = zip_with(v, v, |a, b| a * b);
    scaled(v, inverse_length(e, sum3(squares)))
}
fn rotate_rows(e: &mut Engine, this: u32, transforms: [Ptr; 2], pivot: Ptr, rows: [u32; 3]) {
    for (offset, transform) in [(0x20, transforms[0]), (0x60, transforms[1])] {
        for (n, row) in rows.into_iter().enumerate() {
            let target =
                this + offset + 0x10 * u32::try_from(n).expect("index fits in a game word");
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(target),
                    transform,
                    Ptr::new(row)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                e,
                Ptr::new(this + offset + 0x30),
                transform,
                pivot
            )
        );
    }
}
fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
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

type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
// Typed from 00cbe240
pub fn the_unnamed_setter_rotates_the_axis_and_the_two_built(
    e: &mut Engine,
    this: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    pivot: Ptr,
    axis: Ptr,
) {
    let me = this.addr();
    let axis_vec = load_vec(e, axis.addr());
    let second = normalised(e, beside(axis_vec));
    let third = cross(axis_vec, second);
    // The two vectors live in the frame (`esp + 0x20` and `esp + 0x30`).
    e.with_stack(0x20, |e, frame| {
        let second_at = frame.addr();
        let third_at = frame.addr() + 0x10;
        store_vec(e, second_at, second);
        store_vec(e, third_at, third);
        rotate_rows(
            e,
            me,
            [transform_a, transform_b],
            pivot,
            [axis.addr(), second_at, third_at],
        );
    });
}
