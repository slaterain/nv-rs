use super::{load_vec, mul, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const FIXED_TYPE: u8 = 5;
fn store_contact_basis(e: &mut Engine, normal: u32, rotation: u32) {
    let first = axis_magnitude(e, normal, 0);
    let second = axis_magnitude(e, normal, 1);
    let third = axis_magnitude(e, normal, 2);

    let (mut least, mut low, mut smallest) = (first, 1u32, 0u32);
    if first > second {
        least = second;
        low = 0;
        smallest = 1;
    }
    let high = if least > third { smallest } else { 2 };
    let mut tangent = [0.0f32; 4];
    tangent[low as usize] = x87_quiet(e.mem.f32(normal + 4 * high));
    tangent[high as usize] = -x87_quiet(e.mem.f32(normal + 4 * low));
    let scale = inverse_length(e, sum3(mul(tangent, tangent)));
    let unit = mul(splat(scale), tangent);
    let normal_vector = load_vec(e, normal);
    store_vec(e, rotation, normal_vector);
    store_vec(e, rotation + 0x10, unit);
    store_vec(e, rotation + 0x20, cross(normal_vector, unit));
}
fn axis_magnitude(e: &Engine, normal: u32, axis: u32) -> f32 {
    x87_quiet(e.mem.f32(normal + 4 * axis)).abs()
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    let plus = mul(shufps(a, a, 0xc9), shufps(b, b, 0xd2));
    let minus = mul(shufps(a, a, 0xd2), shufps(b, b, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn rows_times(v: Vec4, first: Vec4, second: Vec4, third: Vec4) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(v[1]), second), mul(splat(v[0]), first)),
        mul(splat(v[2]), third),
    )
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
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
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

fn prepare_block(e: &mut Engine, contact: u32, time: f32, body: u32, block: u32) {
    let elapsed = f64::from(x87_quiet(time)) - f64::from(x87_quiet(e.mem.f32(body + 0x5c)));
    let blend = crate::native::to_float(elapsed * f64::from(x87_quiet(e.mem.f32(body + 0x6c))));
    copy_vec(e, body + 0xc0, block + 0x40);
    let ones = load_vec(e, UNIT_VECTOR);
    let before = mul(sub(ones, splat(blend)), load_vec(e, body + 0x50));
    let after = mul(load_vec(e, body + 0x60), splat(blend));
    let relative = sub(load_vec(e, contact), add_lanes(before, after));
    store_vec(e, block, relative);
    e.vcall(body, 0x28, &args![block + 0x10]);
}
const UNIT_VECTOR: u32 = 0x010e_c7f0;
// Typed from 00d9ee50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_simple_collision_response_solve_single_contact2(
    e: &mut Engine,
    handler: u32,
    contact: u32,
    params: u32,
    body_a: u32,
    body_b: u32,
    record_a: u32,
    record_b: u32,
    result_out: u32,
) {
    e.with_stack(0x380, |e, frame| {
        let base = frame.addr();
        for (index, (body, record)) in [(body_a, record_a), (body_b, record_b)]
            .into_iter()
            .enumerate()
        {
            let index = u32::try_from(index).expect("index fits in a game word");
            let block = base + 0x100 + 0x60 * index;
            let pair = base + 0x30 + 0x20 * index;
            copy_vec(e, record + 0x30, block + 0x40);
            let relative = sub(load_vec(e, contact), load_vec(e, record + 0x40));
            store_vec(e, block, relative);
            copy_vec(e, record + 0x10, pair);
            // The record's matrix (three vectors) goes to the stack and is transposed there.
            let row_a = load_vec(e, record + 0x50);
            let row_b = load_vec(e, record + 0x60);
            let row_c = load_vec(e, record + 0x70);
            let scales = load_vec(e, record + 0x20);
            store_vec(e, base + 0xa0, row_a);
            store_vec(e, base + 0xb0, row_b);
            store_vec(e, base + 0xc0, row_c);
            let low = unpcklps(row_a, row_b);
            let columns = movlhps(low, row_c);
            let high = unpckhps(row_a, row_b);
            let second_column = shufps(movhlps(columns, low), row_c, 0xd4);
            let third_column = shufps(high, row_c, 0xe4);
            let combined = add_lanes(
                add_lanes(
                    mul(second_column, splat(scales[1])),
                    mul(splat(scales[0]), columns),
                ),
                mul(third_column, splat(scales[2])),
            );
            store_vec(e, pair + 0x10, combined);
            typed_call!(
                FAMILY,
                0x00cd_4b60,
                crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_transpose(
                    e,
                    Ptr::new(base + 0xa0)
                )
            );
            let factors = load_vec(e, record + 0x30);
            let transposed_a = load_vec(e, base + 0xa0);
            let transposed_b = load_vec(e, base + 0xb0);
            let transposed_c = load_vec(e, base + 0xc0);
            store_vec(e, base + 0xd0, mul(splat(factors[0]), transposed_a));
            store_vec(e, base + 0xe0, mul(splat(factors[1]), transposed_b));
            store_vec(e, base + 0xf0, mul(splat(factors[2]), transposed_c));
            typed_call!(
                FAMILY,
                0x00cd_55b0,
                crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                    e,
                    Ptr::new(block + 0x10),
                    Ptr::new(base + 0xd0),
                    Ptr::new(record + 0x50)
                )
            );
            e.mem.set_u32(block + 0x50, body + 0xf0);
        }
        store_contact_basis(e, contact + 0x10, base + 0x70);
        e.vcall(
            handler,
            0x40,
            &args![
                contact,
                base + 0x100,
                base + 0x30,
                base + 0x160,
                base + 0x50
            ],
        );
        typed_call!(
            FAMILY,
            0x00df_5950,
            crate::havok::vector_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_init_info(
                e,
                base + 0x100,
                base + 0x160,
                base + 0x70,
                base + 0x1c0
            )
        );
        let result = typed_call!(
            FAMILY,
            0x00df_5f80,
            crate::havok::service_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_collide(
                e,
                base + 0x1c0,
                params,
                base + 0x30,
                base + 0x50
            )
        );
        e.mem.set_f32(result_out, x87_quiet(result));
        e.vcall(
            handler,
            0x44,
            &args![
                contact,
                x87_quiet(result),
                base + 0x100,
                base + 0x30,
                base + 0x160,
                base + 0x50
            ],
        );
        copy_vec(e, base + 0x30, record_a + 0x10);
        if e.mem.u8(body_a + 0xe8) != FIXED_TYPE {
            copy_vec(e, base + 0x30, body_a + 0x1b0);
            copy_vec(e, base + 0x40, body_a + 0x1c0);
        }
        copy_vec(e, base + 0x50, record_b + 0x10);
        if e.mem.u8(body_b + 0xe8) != FIXED_TYPE {
            copy_vec(e, base + 0x50, body_b + 0x1b0);
            copy_vec(e, base + 0x60, body_b + 0x1c0);
        }
        for (record, pair_vector) in [(record_a, base + 0x40), (record_b, base + 0x60)] {
            let vector = load_vec(e, pair_vector);
            let rows = [
                load_vec(e, record + 0x50),
                load_vec(e, record + 0x60),
                load_vec(e, record + 0x70),
            ];
            let transformed = rows_times(vector, rows[0], rows[1], rows[2]);
            store_vec(e, record + 0x20, transformed);
        }
    });
}

// Typed from 00d9f250
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_simple_collision_response_solve_single_contact(
    e: &mut Engine,
    contact: u32,
    time: f32,
    params: u32,
    body_a: u32,
    body_b: u32,
    handler: u32,
    result_out: u32,
) {
    e.with_stack(0x380, |e, frame| {
        let base = frame.addr();
        let block_a = base + 0x150;
        let block_b = base + 0xf0;
        prepare_block(e, contact, time, body_a, block_a);
        e.mem.set_u32(block_a + 0x50, body_a + 0x10);
        prepare_block(e, contact, time, body_b, block_b);
        e.mem.set_u32(block_b + 0x50, body_b + 0x10);
        // The two-vector records (`base + 0x40`, `base + 0x20`) come from the bodies.
        copy_vec(e, body_a + 0xd0, base + 0x40);
        copy_vec(e, body_a + 0xe0, base + 0x50);
        copy_vec(e, body_b + 0xd0, base + 0x20);
        copy_vec(e, body_b + 0xe0, base + 0x30);
        let factor_a = x87_quiet(e.mem.f32(body_a + 0x6c));
        let spin_a = sub(load_vec(e, body_a + 0x60), load_vec(e, body_a + 0x50));
        store_vec(e, base + 0xd0, mul(splat(factor_a), spin_a));
        let rate_a = load_vec(e, body_a + 0xa0);
        store_vec(e, base + 0xe0, mul(splat(factor_a), rate_a));
        let factor_b = x87_quiet(e.mem.f32(body_b + 0x6c));
        let spin_b = sub(load_vec(e, body_b + 0x60), load_vec(e, body_b + 0x50));
        store_vec(e, base + 0x90, mul(splat(factor_b), spin_b));
        let rate_b = load_vec(e, body_b + 0xa0);
        store_vec(e, base + 0xa0, mul(splat(factor_b), rate_b));
        store_contact_basis(e, contact + 0x10, base + 0x60);
        e.vcall(
            handler,
            0x38,
            &args![contact, block_a, base + 0x40, block_b, base + 0x20],
        );
        let info = base + 0x1b0;
        typed_call!(FAMILY,0x00df_5950, crate::havok::vector_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_init_info(e, block_a, block_b, base + 0x60, info));
        let result = typed_call!(FAMILY,0x00df_5f80, crate::havok::service_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_collide(e, info, params, base + 0x40, base + 0x20));
        e.mem.set_f32(result_out, x87_quiet(result));
        e.vcall(
            handler,
            0x3c,
            &args![
                contact,
                x87_quiet(result),
                block_a,
                base + 0x40,
                block_b,
                base + 0x20
            ],
        );
        typed_call!(FAMILY,0x00df_5e80, crate::havok::dispatch_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_get_point_velocity(e, info, base + 0xd0, base + 0x20, base + 0xb0));
        typed_call!(FAMILY,0x00df_5e80, crate::havok::dispatch_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_get_point_velocity(e, info, base + 0x40, base + 0x90, base + 0xc0));
        let first_velocity = x87_quiet(e.mem.f32(base + 0xb0));
        e.mem.set_f32(result_out + 4, first_velocity);
        let second_velocity = x87_quiet(e.mem.f32(base + 0xc0));
        e.mem.set_f32(result_out + 8, second_velocity);
        if e.mem.u8(body_a + 8) != FIXED_TYPE {
            e.vcall(body_a, 0x40, &args![base + 0x40]);
            e.vcall(body_a, 0x44, &args![base + 0x50]);
        }
        if e.mem.u8(body_b + 8) != FIXED_TYPE {
            e.vcall(body_b, 0x40, &args![base + 0x20]);
            e.vcall(body_b, 0x44, &args![base + 0x30]);
        }
    });
}
