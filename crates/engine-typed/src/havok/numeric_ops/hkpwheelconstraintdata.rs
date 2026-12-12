use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    subps(
        mulps(shufps(a, a, 0xc9), shufps(b, b, 0xd2)),
        mulps(shufps(a, a, 0xd2), shufps(b, b, 0xc9)),
    )
}
fn normalise_constants(e: &Engine) -> [f32; 3] {
    [
        e.mem.f32(ZERO_F32),
        e.mem.f32(THREE_F32),
        e.mem.f32(HALF_F32),
    ]
}
fn normalise_into(e: &mut Engine, constants: [f32; 3], source: u32, target: u32) {
    let [zero, three, half] = constants;
    let v = load_vec(e, source);
    let scale = normalising_scale(sum_of_three(mulps(v, v)), zero, half, three);
    store_vec(e, target, mulps(splat(scale), v));
}
fn set_identity_basis(e: &mut Engine, base: u32) {
    store_bits(e, base, [0; 4]);
    store_bits(e, base + 0x10, [0; 4]);
    store_bits(e, base + 0x20, [0; 4]);
    e.mem.set_u32(base, 0x3f80_0000);
    e.mem.set_u32(base + 0x14, 0x3f80_0000);
    e.mem.set_u32(base + 0x28, 0x3f80_0000);
}
fn write_perpendicular(e: &mut Engine, source: u32, target: u32) {
    let x = magnitude(e, source, 0);
    let y = magnitude(e, source, 1);
    let z = magnitude(e, source, 2);
    let (smallest, low, other) = if x > y { (y, 0, 1) } else { (x, 1, 0) };
    let high = if smallest > z { other } else { 2 };
    store_bits(e, target, [0; 4]);
    let moved = x87_quiet_bits(e.mem.u32(source + 4 * high));
    e.mem.set_u32(target + 4 * low, moved);
    let negated = x87_quiet_bits(e.mem.u32(source + 4 * low)) ^ 0x8000_0000;
    e.mem.set_u32(target + 4 * high, negated);
}
fn magnitude(e: &Engine, source: u32, lane: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(source + 4 * lane)) & 0x7fff_ffff)
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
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
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00d4e5c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sets_up_the_world_space_data(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    first: u32,
    axle: u32,
    second: u32,
) {
    let t = this.addr();
    let constants = normalise_constants(e);
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let (first_local, second_local, scratch) = (f, f + 0x10, f + 0x20);
        normalise_into(e, constants, first, first_local);
        normalise_into(e, constants, second, second_local);
        for (output, transform) in [(t + 0x50, transform_a), (t + 0x90, transform_b)] {
            let moved = subps(load_vec(e, pivot), load_vec(e, transform + 0x30));
            store_vec(e, scratch, moved);
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(output),
                    Ptr::new(transform),
                    Ptr::new(scratch)
                )
            );
        }
        set_identity_basis(e, t + 0x20);
        store_bits(e, scratch, [0; 4]);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x60),
                Ptr::new(transform_b),
                Ptr::new(axle)
            )
        );
        write_perpendicular(e, t + 0x60, t + 0x70);
        normalise_into(e, constants, t + 0x70, t + 0x70);
        let perpendicular_cross = cross(load_vec(e, t + 0x60), load_vec(e, t + 0x70));
        store_vec(e, t + 0x80, perpendicular_cross);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0xd0),
                Ptr::new(transform_a),
                Ptr::new(first_local)
            )
        );
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x100),
                Ptr::new(transform_b),
                Ptr::new(first_local)
            )
        );
        copy_vec(e, t + 0x100, t + 0x140);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0xe0),
                Ptr::new(transform_a),
                Ptr::new(second_local)
            )
        );
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x110),
                Ptr::new(transform_b),
                Ptr::new(second_local)
            )
        );
        copy_vec(e, t + 0x110, t + 0x150);
        let upper = cross(load_vec(e, t + 0xd0), load_vec(e, t + 0xe0));
        store_vec(e, t + 0xf0, upper);
        let lower = cross(load_vec(e, t + 0x100), load_vec(e, t + 0x110));
        store_vec(e, t + 0x120, lower);
    });
}
