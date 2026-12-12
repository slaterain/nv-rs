use super::{load_vec, mul, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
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

type Vec4 = [f32; 4];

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

fn normalised_sse(e: &Engine, v: Vec4) -> Vec4 {
    use engine_core::sse::{add, mulps};
    let squares = mulps(v, v);
    let factor = inverse_length(e, add(squares[2], add(squares[1], squares[0])));
    mulps([factor; 4], v)
}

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
const MINUS_PI: u32 = 0x0106_b648;
const PLUS_PI: u32 = 0x0102_b3c8;
const VTABLE: u32 = 0x010c_89e4;
const LARGE_FLOAT: u32 = 0x0104_da48;
const U_FLOAT8_ASSIGN: u32 = 0x00ca_9360;
// Typed from 00cb8a70
pub fn hkp_limited_hinge_constraint_data_set_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
    impulse: f32,
) {
    e.mem.set_f32(this.addr() + 0xd8, x87_quiet(impulse));
}

// Typed from 00cb8ac0
pub fn hkp_limited_hinge_constraint_data_set_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    if motor.addr() != 0 {
        e.call(ADD_REFERENCE, &args![motor]);
    }
    let held = e.mem.u32(this.addr() + 0xb0);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(this.addr() + 0xb0, motor.addr());
}

// Typed from 00cb8af0
pub fn hkp_limited_hinge_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    typed_call!(
        FAMILY,
        0x00d2_1a60,
        crate::havok::scene_ops::hkpconstraintdata::hkp_constraint_data_get_constraint_info_util(
            e,
            Ptr::new(this.addr() + 0x10),
            0xccu32,
            info
        )
    );
}

// Typed from 00cb8b60
pub fn hkp_limited_hinge_constraint_data_set_in_world_space(
    e: &mut Engine,
    this: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    pivot: Ptr,
    axis: Ptr,
) {
    let first = normalised(e, load_vec(e, axis.addr()));
    let second = normalised(e, beside(first));
    let third = cross(first, second);
    e.with_stack(0x30, |e, frame| {
        let rows = [0, 0x10, 0x20].map(|row| frame.addr() + row);
        for (at, row) in rows.into_iter().zip([first, second, third]) {
            store_vec(e, at, row);
        }
        rotate_rows(e, this.addr(), [transform_a, transform_b], pivot, rows);
    });
}

// Typed from 00cb8da0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_limited_hinge_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    axis_a: Ptr,
    axis_b: Ptr,
    perpendicular_a: Ptr,
    perpendicular_b: Ptr,
) {
    let me = this.addr();
    for (row, axis, perpendicular, pivot_at, pivot) in [
        (0x20, axis_a, perpendicular_a, 0x50, pivot_a),
        (0x60, axis_b, perpendicular_b, 0x90, pivot_b),
    ] {
        // The SSE NaN rules: `MULPS` with the first vector's shuffles as the destinations.
        let first = normalised_sse(e, load_vec(e, axis.addr()));
        store_vec(e, me + row, first);
        let second = normalised_sse(e, load_vec(e, perpendicular.addr()));
        store_vec(e, me + row + 0x10, second);
        store_vec(e, me + row + 0x20, cross_yzx_sse(first, second, true));
        let point = load_vec(e, pivot.addr());
        store_vec(e, me + pivot_at, point);
    }
}

// Typed from 00cb8fe0
pub fn hkp_limited_hinge_constraint_data_set_motor_active(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    active: u8,
) {
    e.mem.set_u8(this.addr() + 0xa2, active);
    e.mem.set_u8(this.addr() + 0xb6, u8::from(active == 0));
    if instance.addr() == 0 {
        return;
    }
    let internal = e.mem.u32(instance.addr() + 0x30);
    if internal == 0 {
        return;
    }
    let results = e.mem.u32(internal + 0x1c);
    if results == 0 {
        return;
    }
    for lane in 0..4 {
        e.mem.set_f32(results + 4 * lane, 0.0);
    }
}

// Typed from 00cb9090
pub fn hkp_limited_hinge_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me, VTABLE);
    typed_call!(FAMILY,0x00cb_9170, crate::havok::scene_ops::hkplimitedhingeconstraintdata::hkp_limited_hinge_constraint_data_atoms_construct(e, Ptr::<()>::new(me + 0x10))).cast::<()>();
    for row in [0x20, 0x60] {
        for offset in [0, 0x10, 0x20, 0x30] {
            store_vec(e, me + row + offset, [0.0; 4]);
        }
        for diagonal in [0, 0x14, 0x28] {
            e.mem.set_f32(me + row + diagonal, 1.0);
        }
    }
    let minus_pi = x87_quiet_bits(e.global::<u32>(MINUS_PI));
    let plus_pi = x87_quiet_bits(e.global::<u32>(PLUS_PI));
    e.mem.set_u8(me + 0xd2, 0);
    e.mem.set_u32(me + 0xc4, minus_pi);
    e.mem.set_u8(me + 0xc3, 0);
    e.mem.set_u8(me + 0xb7, 0);
    e.mem.set_u32(me + 0xc8, plus_pi);
    e.mem.set_u16(me + 0xa8, 0x10);
    e.mem.set_f32(me + 0xcc, 1.0);
    e.mem.set_u8(me + 0xb8, 1);
    e.mem.set_u16(me + 0xa4, 0x40);
    e.mem.set_f32(me + 0xbc, 0.0);
    e.mem.set_u16(me + 0xa6, 0x44);
    e.mem.set_u8(me + 0xa2, 0);
    e.mem.set_f32(me + 0xac, 0.0);
    e.mem.set_u32(me + 0xb0, 0);
    e.mem.set_u8(me + 0xa3, 0);
    this
}

// Typed from 00cb9170
pub fn hkp_limited_hinge_constraint_data_atoms_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me, 2);
    e.mem.set_u16(me + 0x90, 0x12);
    e.mem.set_u8(me + 0x92, 1);
    e.mem.set_u16(me + 0x94, 0);
    e.mem.set_u16(me + 0x96, 0);
    e.mem.set_u8(me + 0xa6, 1);
    e.mem.set_u8(me + 0xa8, 1);
    e.mem.set_u16(me + 0xa4, 0x11);
    e.mem.set_u16(me + 0xb0, 0xe);
    e.mem.set_u8(me + 0xb2, 1);
    e.mem.set_u16(me + 0xc0, 0xc);
    e.mem.set_u16(me + 0xc4, 5);
    e.mem.set_u8(me + 0xc6, 0);
    e.with_stack(4, |e, one| {
        e.mem.set_f32(one.addr(), 1.0);
        e.call(U_FLOAT8_ASSIGN, &args![me + 0xc7, one]);
    });
    let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
    e.mem.set_u32(me + 0xc8, large);
    this
}
