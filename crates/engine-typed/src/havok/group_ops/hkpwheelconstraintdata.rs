use super::{load_vec, splat, store_vec};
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
const NEGATIVE_HALF: u32 = 0x0102_295c;
const VTABLE: u32 = 0x010d_0a64;
const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
const TRANSLATION_CONSTANT: u32 = 0x0126_7e30;
const MEMSET: u32 = 0x00ec_61c0;
// Typed from 00d4e560
pub fn hkp_wheel_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    typed_call!(
        FAMILY,
        0x00d2_1a60,
        crate::havok::scene_ops::hkpconstraintdata::hkp_constraint_data_get_constraint_info_util(
            e,
            Ptr::new(this.addr().wrapping_add(0x10)),
            0x124u32,
            Ptr::new(info)
        )
    );
}

// Typed from 00d4e960
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_wheel_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    first: u32,
    second: u32,
    axle: u32,
    third: u32,
) {
    let t = this.addr();
    copy_vec(e, pivot_a, t + 0x50);
    copy_vec(e, pivot_b, t + 0x90);
    set_identity_basis(e, t + 0x20);
    copy_vec(e, axle, t + 0x60);
    write_perpendicular(e, t + 0x60, t + 0x70);
    let constants = normalise_constants(e);
    normalise_into(e, constants, t + 0x70, t + 0x70);
    let perpendicular_cross = cross(load_vec(e, t + 0x60), load_vec(e, t + 0x70));
    store_vec(e, t + 0x80, perpendicular_cross);
    normalise_into(e, constants, first, t + 0xd0);
    normalise_into(e, constants, second, t + 0x100);
    copy_vec(e, t + 0x100, t + 0x140);
    write_perpendicular(e, t + 0xd0, t + 0xe0);
    normalise_into(e, constants, t + 0xe0, t + 0xe0);
    copy_vec(e, third, t + 0x110);
    normalise_into(e, constants, t + 0x110, t + 0x110);
    copy_vec(e, t + 0x110, t + 0x150);
    let upper = cross(load_vec(e, t + 0xd0), load_vec(e, t + 0xe0));
    store_vec(e, t + 0xf0, upper);
    let lower = cross(load_vec(e, t + 0x100), load_vec(e, t + 0x110));
    store_vec(e, t + 0x120, lower);
}

// Typed from 00d4edc0
pub fn hkp_wheel_constraint_data_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t, VTABLE);
    typed_call!(
        FAMILY,
        0x00d4_f000,
        crate::havok::group_ops::hkpwheelconstraintdata::stores_the_atom_types(
            e,
            Ptr::<()>::new(t + 0x10)
        )
    )
    .cast::<()>();
    let negative_half = x87_quiet_bits(e.mem.u32(NEGATIVE_HALF));
    e.mem.set_u32(t + 0xa4, negative_half);
    e.mem.set_u8(t + 0xa2, 0);
    let half = x87_quiet_bits(e.mem.u32(HALF_F32));
    e.mem.set_u8(t + 0xae, 0);
    e.mem.set_u32(t + 0xa8, half);
    e.mem.set_u8(t + 0xba, 1);
    e.mem.set_u8(t + 0xbe, 2);
    e.mem.set_u32(t + 0xb0, 0);
    e.mem.set_u32(t + 0xb4, 0);
    set_identity_basis(e, t + 0xd0);
    set_identity_basis(e, t + 0x100);
    set_identity_basis(e, t + 0x20);
    store_bits(e, t + 0x50, [0; 4]);
    store_bits(e, t + 0x60, [0; 4]);
    store_bits(e, t + 0x70, [0; 4]);
    store_bits(e, t + 0x80, [0; 4]);
    e.mem.set_u32(t + 0x60, 0x3f80_0000);
    e.mem.set_u32(t + 0x74, 0x3f80_0000);
    e.mem.set_u32(t + 0x88, 0x3f80_0000);
    store_bits(e, t + 0x90, [0; 4]);
    e.mem.set_u8(t + 0x132, 0);
    this
}

// Typed from 00d4eec0
pub fn hkp_wheel_constraint_data_is_valid(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let t = this.addr();
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        for row in 0..3u32 {
            copy_vec(e, t + 0xd0 + 0x10 * row, f + 0x08 + 0x10 * row);
            copy_vec(e, t + 0x100 + 0x10 * row, f + 0x48 + 0x10 * row);
        }
        for lane in 0..4u32 {
            let word = e.mem.u32(TRANSLATION_CONSTANT + 4 * lane);
            e.mem.set_u32(f + 0x38 + 4 * lane, word);
            e.mem.set_u32(f + 0x78 + 4 * lane, word);
        }
        let epsilon = x87_quiet_bits(e.mem.u32(ORTHONORMAL_EPSILON));
        let checks = [
            (t + 0x20, f + 7),
            (t + 0x60, f + 6),
            (f + 0x08, f + 4),
            (f + 0x48, f + 5),
        ];
        let mut valid = true;
        for (rotation, result_slot) in checks {
            let result = typed_call!(
                FAMILY,
                0x00cb_2e70,
                crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                    e,
                    Ptr::new(rotation),
                    result_slot,
                    f32::from_bits(epsilon)
                )
            );
            if e.mem.u8(result) == 0 {
                valid = false;
                break;
            }
        }
        if valid {
            valid = e.mem.f32(t + 0xa4) <= e.mem.f32(t + 0xa8);
        }
        e.mem.set_u8(out, u8::from(valid));
    });
    out
}

// Typed from 00d4f000
pub fn stores_the_atom_types(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t, 2);
    e.mem.set_u16(t + 0x90, 9);
    e.mem.set_u16(t + 0x9c, 8);
    e.mem.set_u16(t + 0xa8, 7);
    e.mem.set_u16(t + 0xac, 7);
    let start = t.wrapping_add(0xb0);
    let end = t.wrapping_add(0xb0);
    e.mem.set_u16(start, 4);
    e.mem.set_u16(t + 0x120, 0xc);
    if start < end {
        e.call(MEMSET, &args![start, 0u32, end.wrapping_sub(start)]);
    }
    this
}
