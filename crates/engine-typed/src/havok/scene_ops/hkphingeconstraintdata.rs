use super::{load_vec, mul, shufps, store_vec, sum3, zip_with};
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
fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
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

const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
const VTABLE: u32 = 0x010c_91ec;
const U_FLOAT8_ASSIGN: u32 = 0x00ca_9360;
const LARGE_FLOAT: u32 = 0x0104_da48;
// Typed from 00cbe190
pub fn hkp_hinge_constraint_data_set_max_linear_impulse(e: &mut Engine, this: Ptr, impulse: f32) {
    e.mem.set_f32(this.addr() + 0xa8, x87_quiet(impulse));
}

// Typed from 00cbe210
pub fn hkp_hinge_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    typed_call!(
        FAMILY,
        0x00d2_1a60,
        crate::havok::scene_ops::hkpconstraintdata::hkp_constraint_data_get_constraint_info_util(
            e,
            Ptr::new(this.addr() + 0x10),
            0x9cu32,
            info
        )
    );
}

// Typed from 00cbe400
pub fn hkp_hinge_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    axis_a: Ptr,
    axis_b: Ptr,
) {
    let me = this.addr();
    let pivot = load_vec(e, pivot_a.addr());
    store_vec(e, me + 0x50, pivot);
    let pivot = load_vec(e, pivot_b.addr());
    store_vec(e, me + 0x90, pivot);
    for (row, axis) in [(0x20, axis_a), (0x60, axis_b)] {
        let first = normalised(e, load_vec(e, axis.addr()));
        store_vec(e, me + row, first);
        let second = normalised(e, beside(first));
        store_vec(e, me + row + 0x10, second);
        store_vec(e, me + row + 0x20, cross(first, second));
    }
}

// Typed from 00cbe750
pub fn hkp_hinge_constraint_data_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let me = this.addr();
    let tolerance = x87_quiet_bits(e.global::<u32>(ORTHONORMAL_TOLERANCE));
    e.with_stack(4, |e, flags| {
        let first = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(me + 0x20),
                flags.addr() + 2,
                f32::from_bits(tolerance)
            )
        );
        if e.mem.u8(first) != 0 {
            let second = typed_call!(
                FAMILY,
                0x00cb_2e70,
                crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                    e,
                    Ptr::new(me + 0x60),
                    flags.addr() + 3,
                    f32::from_bits(tolerance)
                )
            );
            if e.mem.u8(second) != 0 {
                e.mem.set_u8(result.addr(), 1);
                return result;
            }
        }
        e.mem.set_u8(result.addr(), 0);
        result
    })
}

// Typed from 00cbe7b0
pub fn hkp_hinge_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me, VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_e820,
        crate::havok::scene_ops::hkphingeconstraintdata::hkp_hinge_constraint_data_atoms_construct(
            e,
            Ptr::<()>::new(me + 0x10)
        )
    )
    .cast::<()>();
    for row in [0x20, 0x60] {
        for offset in [0, 0x10, 0x20, 0x30] {
            store_vec(e, me + row + offset, [0.0; 4]);
        }
        for diagonal in [0, 0x14, 0x28] {
            e.mem.set_f32(me + row + diagonal, 1.0);
        }
    }
    e.mem.set_u8(me + 0xa2, 0);
    this
}

// Typed from 00cbe820
pub fn hkp_hinge_constraint_data_atoms_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me, 2);
    e.mem.set_u16(me + 0x90, 0xc);
    e.mem.set_u16(me + 0x94, 5);
    e.mem.set_u8(me + 0x96, 0);
    e.with_stack(4, |e, one| {
        e.mem.set_f32(one.addr(), 1.0);
        e.call(U_FLOAT8_ASSIGN, &args![me + 0x97, one]);
    });
    let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
    e.mem.set_u32(me + 0x98, large);
    this
}
