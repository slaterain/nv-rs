use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn add_rows(e: &mut Engine, data: u32, by: u32) {
    let rows = e.mem.u32(data + 0xb8).wrapping_add(by);
    e.mem.set_u32(data + 0xb8, rows);
}
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn next_operand(e: &mut Engine, cursor: u32) -> u32 {
    let at = e.mem.u32(cursor).wrapping_add(4);
    e.mem.set_u32(cursor, at);
    e.mem.u32(at)
}
fn register(data: u32, index: u32) -> u32 {
    slot(data, index, 2)
}
fn slot(base: u32, index: u32, bias: u32) -> u32 {
    base.wrapping_add(index.wrapping_add(bias) << 4)
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const SIGN_MASK: u32 = 0x010c_44d0;
const TABLE_A: u32 = 0x011b_5a90;
const TABLE_B: u32 = 0x011b_5a94;
fn table_entry(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}
const EPSILON: u32 = 0x0104_da4c;
const HALF: u32 = 0x0101_6248;
fn cross(x: Vec4, y: Vec4) -> Vec4 {
    let (x_c9, x_d2) = (shufps(x, x, 0xc9), shufps(x, x, 0xd2));
    let (y_c9, y_d2) = (shufps(y, y, 0xc9), shufps(y, y, 0xd2));
    sub(mul(x_c9, y_d2), mul(x_d2, y_c9))
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let imm = usize::from(imm);
    [
        dst[imm & 3],
        dst[(imm >> 2) & 3],
        src[(imm >> 4) & 3],
        src[(imm >> 6) & 3],
    ]
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
fn float_to_int(e: &mut Engine, value: f32) -> u32 {
    e.call(FLOAT_TO_INT, &args![f64::from(value)]).u32()
}
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
// Typed from 00d503c0
pub fn builds_the_three_axis_rows_1(
    e: &mut Engine,
    _cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    e.with_stack(0x30, |e, frame| {
        let block = frame.addr();
        copy_words(e, data, block, 8);
        // The axis vector starts cleared; one lane at a time is set to 1.0.
        e.mem.set_f32(block + 0x20, 1.0);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, info.addr(), extra));
        e.mem.set_f32(block + 0x20, 0.0);
        e.mem.set_f32(block + 0x24, 1.0);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, info.addr(), extra));
        e.mem.set_f32(block + 0x24, 0.0);
        e.mem.set_f32(block + 0x28, 1.0);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, info.addr(), extra));
    });
    add_rows(e, data, 3);
}

// Typed from 00d505c0
pub fn set_linear_friction_w(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let (data, floats) = (data.addr(), floats.addr());
    let table = e.mem.u32(info.addr() + 0x64);
    let index = next_operand(e, cursor.addr());
    e.with_stack(0x30, |e, frame| {
        let block = frame.addr();
        copy_words(e, register(data, index), block + 0x10, 4);
        let first = e.mem.u32(floats);
        let difference = sub(load_vec(e, data), load_vec(e, data + 0x10));
        store_vec(e, block, difference);
        e.mem.set_u32(floats, first.wrapping_add(0x10));
        copy_float(e, first, block + 0x20);
        let rows = e.mem.u32(data + 0xb8);
        e.mem
            .set_u32(block + 0x24, table.wrapping_add(rows.wrapping_mul(8)));
        typed_call!(FAMILY,0x00dc_f100, crate::havok::group_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_friction_build_jacobian(e, block, info.addr(), extra));
    });
    add_rows(e, data, 1);
}

// Typed from 00d50d00
pub fn builds_the_pivots_and_register_block_1(
    e: &mut Engine,
    cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let index = next_operand(e, cursor.addr());
    e.with_stack(0x30, |e, frame| {
        let block = frame.addr();
        copy_words(e, register(data, index), block + 0x20, 4);
        copy_words(e, data, block, 8);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, info.addr(), extra));
    });
    add_rows(e, data, 1);
}

// Typed from 00d50d60
pub fn builds_two_blocks_the_second_from_the_first_call_1(
    e: &mut Engine,
    cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let index = next_operand(e, cursor.addr());
    let a = table_entry(e, TABLE_A, index);
    let b = table_entry(e, TABLE_B, index);
    e.with_stack(0x30, |e, frame| {
        let block = frame.addr();
        copy_words(e, slot(data, a, 5), block + 0x10, 4);
        copy_words(e, slot(data, b, 5), block, 4);
        copy_words(e, slot(data, index, 8), block + 0x20, 4);
        typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, block, info.addr(), extra));
        for lane in 0..4 {
            let second = e.mem.u32(block + 0x10 + 4 * lane);
            let first = e.mem.u32(block + 4 * lane);
            let sign = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(block + 4 * lane, sign ^ second);
            e.mem.set_u32(block + 0x10 + 4 * lane, first);
        }
        typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, block, info.addr(), extra));
    });
    add_rows(e, data, 2);
}

// Typed from 00d50e10
pub fn chains_three_blocks_of_rotation_vectors_1(
    e: &mut Engine,
    _cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    e.with_stack(0x60, |e, frame| {
        let low = frame.addr();
        let high = low + 0x30;
        copy_words(e, data + 0x50, high, 4);
        copy_words(e, data + 0x90, high + 0x20, 4);
        copy_words(e, data + 0x70, high + 0x10, 4);
        typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, high, info.addr(), extra));
        copy_words(e, data + 0x60, low, 4);
        copy_words(e, data + 0xa0, low + 0x20, 4);
        copy_words(e, high, low + 0x10, 4);
        typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, low, info.addr(), extra));
        copy_words(e, data + 0x80, low + 0x20, 4);
        copy_words(e, low, low + 0x10, 4);
        copy_words(e, high + 0x10, low, 4);
        typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, low, info.addr(), extra));
    });
    add_rows(e, data, 3);
}

// Typed from 00d50ec0
pub fn scales_the_cross_product_and_adds_the_dot_1(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let index = next_operand(e, cursor.addr());
    let a = load_vec(e, slot(data, index, 5));
    let b = load_vec(e, slot(data, index, 8));
    let normal = cross(a, b);
    let squared = sum3(mul(normal, normal));
    if e.mem.f32(EPSILON) > squared {
        return;
    }
    let dot = (f64::from(a[1]) * f64::from(b[1]) + f64::from(a[0]) * f64::from(b[0]))
        + f64::from(a[2]) * f64::from(b[2]);
    let scale = inverse_length(e, squared);
    e.with_stack(0x20, |e, frame| {
        let block = frame.addr();
        store_vec(e, block, mul([scale; 4], normal));
        let first = e.mem.u32(floats.addr());
        copy_float(e, first, block + 0x10);
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        copy_float(e, first.wrapping_add(4), block + 0x14);
        e.mem.set_f32(block + 0x18, crate::native::to_float(dot));
        copy_float(e, HALF, block + 0x1c);
        typed_call!(FAMILY,0x00d6_cb30, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_angular_record_scales_the_motor_terms(e, Ptr::new(block), info, Ptr::new(extra)));
    });
    add_rows(e, data, 1);
}

// Typed from 00d51060
pub fn hands_the_four_vectors_to_the_helper_1(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let m = next_operand(e, cursor.addr());
    let n = next_operand(e, cursor.addr());
    e.with_stack(0x20, |e, frame| {
        let block = frame.addr();
        copy_float(e, HALF, block + 0x1c);
        typed_call!(FAMILY,0x00dc_fec0, crate::havok::callback_ops::support_98_run_group_36::run(e, slot(data, m, 5), slot(data, m, 8), slot(data, n, 5), slot(data, n, 8), block, block + 0x18));
        let first = e.mem.u32(floats.addr());
        copy_float(e, first, block + 0x10);
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        copy_float(e, first.wrapping_add(4), block + 0x14);
        typed_call!(FAMILY,0x00d6_cb30, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_angular_record_scales_the_motor_terms(e, Ptr::new(block), info, Ptr::new(extra)));
    });
    add_rows(e, data, 1);
}

// Typed from 00d51100
pub fn set_linear_limit_w(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let index = next_operand(e, cursor.addr());
    e.with_stack(0x40, |e, frame| {
        let block = frame.addr();
        copy_words(e, register(data, index), block + 0x20, 4);
        copy_words(e, data, block, 8);
        let first = e.mem.u32(floats.addr());
        copy_float(e, first, block + 0x30);
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        copy_float(e, first.wrapping_add(4), block + 0x34);
        typed_call!(FAMILY,0x00dc_fa30, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_limit_build_jacobian(e, block, info.addr(), extra));
    });
    add_rows(e, data, 1);
}

// Typed from 00d51270
pub fn set_linear_motor_w(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let index = next_operand(e, cursor.addr());
        let table = e.mem.u32(info.addr() + 0x64);
        let first = e.mem.u32(floats.addr());
        e.mem.set_u32(f + 0x14, table);
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        let value = e.mem.f32(first);
        let selector = float_to_int(e, value);
        let motors = e.mem.u32(schema.addr() + 0x34);
        let motor = e.mem.u32(motors.wrapping_add(selector.wrapping_mul(4)));
        copy_words(e, register(data, index), f + 0x20, 4);
        let difference = sub(load_vec(e, data), load_vec(e, data + 0x10));
        let sum = sum3(mul(difference, load_vec(e, f + 0x20)));
        e.mem.set_f32(f + 0x18, sum);
        if motor != 0 {
            let word = e.mem.u32(extra);
            e.mem.set_u32(f + 0x38, 0);
            e.mem.set_u32(f + 0x3c, 0);
            e.mem.set_u32(f + 0x1c, word);
            typed_call!(FAMILY,0x00dd_0260, crate::havok::vector_ops::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_begin_jacobian(e, Ptr::new(f + 0x20), Ptr::new(data + 0x10), info, Ptr::new(word), Ptr::new(f + 0x30)));
            let rows = e.mem.u32(data + 0xb8);
            let entry = e.mem.u32(f + 0x14).wrapping_add(rows.wrapping_mul(8));
            let low = e.mem.u32(entry);
            let high = e.mem.u32(entry.wrapping_add(4));
            e.mem.set_u32(f + 0x38, low);
            e.mem.set_u32(f + 0x40, 0);
            let negated = -e.mem.f32(f + 0x18);
            e.mem.set_f32(f + 0x44, negated);
            e.mem.set_u32(f + 0x3c, high);
            e.mem.set_u32(f + 0x34, info.addr());
            typed_call!(FAMILY,0x00dc_fff0, crate::havok::sdk::hkpmotorbuildjacobian::hk_calc_motor_data(e, Ptr::new(motor), Ptr::new(f + 0x30), Ptr::new(f + 0x48)));
            let word = e.mem.u32(f + 0x1c);
            typed_call!(FAMILY,0x00dd_03c0, crate::havok::sdk::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_commit_jacobian(e, Ptr::new(f + 0x48), info, Ptr::new(word), Ptr::new(extra)));
        }
    });
    add_rows(e, data, 1);
}

// Typed from 00d51390
pub fn set_angular_friction_w(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data = data.addr();
    let table = e.mem.u32(info.addr() + 0x64);
    let index = next_operand(e, cursor.addr());
    e.with_stack(0x10, |e, frame| {
        let block = frame.addr();
        e.mem.set_u32(block, slot(data, index, 5));
        let first = e.mem.u32(floats.addr());
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        copy_float(e, first, block + 8);
        let rows = e.mem.u32(data + 0xb8);
        e.mem
            .set_u32(block + 4, table.wrapping_add(rows.wrapping_mul(8)));
        e.mem.set_u32(block + 0xc, 1);
        typed_call!(FAMILY,0x00dc_efb0, crate::havok::object_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_angular_friction_build_jacobian(e, block, info.addr(), extra));
    });
    add_rows(e, data, 1);
}
