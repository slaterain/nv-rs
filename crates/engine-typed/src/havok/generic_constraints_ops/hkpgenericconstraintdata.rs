use crate::havok::forward_ops::hkpgenericconstraintdata as steps;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn scheme_step(code: u32) -> Option<SchemeStep> {
    let step: SchemeStep = match code {
        6 => steps::builds_the_pivots_and_register_block_1,
        7 => steps::builds_the_three_axis_rows_1,
        0xc => steps::builds_two_blocks_the_second_from_the_first_call_1,
        0xd => steps::chains_three_blocks_of_rotation_vectors_1,
        0xe => set_angular_motor_w,
        0xf => steps::set_linear_motor_w,
        0x10 => steps::set_linear_limit_w,
        0x11 => angular_limit,
        0x12 => steps::scales_the_cross_product_and_adds_the_dot_1,
        0x13 => steps::hands_the_four_vectors_to_the_helper_1,
        0x14 => steps::set_angular_friction_w,
        0x15 => steps::set_linear_friction_w,
        _ => return None,
    };
    Some(step)
}
type SchemeStep = fn(&mut Engine, Ptr, Ptr, Ptr, Ptr, Ptr, u32);
const HALF: u32 = 0x0101_6248;
const MINUS_PI: u32 = 0x0101_ff58;
const ONE: u32 = 0x0101_2070;
const PI: u32 = 0x0101_ff40;
const TABLE_A: u32 = 0x011b_5a90;
const TABLE_B: u32 = 0x011b_5a94;
const TWO_PI: u32 = 0x0101_ff48;
const ZERO: u32 = 0x0101_1d78;
fn add_rows(e: &mut Engine, data: u32, by: u32) {
    let rows = e.mem.u32(data + 0xb8).wrapping_add(by);
    e.mem.set_u32(data + 0xb8, rows);
}
fn axis_sums(e: &Engine, data: u32, index: u32) -> (f32, f32) {
    let a = table_entry(e, TABLE_A, index);
    let b = table_entry(e, TABLE_B, index);
    let axis = load_vec(e, slot(data, a, 5));
    let sum_b = sum3(mul(load_vec(e, slot(data, b, 8)), axis));
    let sum_a = sum3(mul(load_vec(e, slot(data, a, 8)), axis));
    (sum_b, sum_a)
}
fn float_to_int(e: &mut Engine, value: f32) -> u32 {
    e.call(FLOAT_TO_INT, &args![f64::from(value)]).u32()
}
fn next_operand(e: &mut Engine, cursor: u32) -> u32 {
    let at = e.mem.u32(cursor).wrapping_add(4);
    e.mem.set_u32(cursor, at);
    e.mem.u32(at)
}
fn slot(base: u32, index: u32, bias: u32) -> u32 {
    base.wrapping_add(index.wrapping_add(bias) << 4)
}
fn table_entry(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
type Vec4 = [f32; 4];
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
// Typed from 00d50640
pub fn hatch_scheme(e: &mut Engine, _this: Ptr, schema: Ptr, info: Ptr, extra: u32) {
    let schema = schema.addr();
    e.with_stack(0x170, |e, frame| {
        let f = frame.addr();
        // The frame: float cursor f+0x10, instruction cursor f+0x14, object cursor f+0x18,
        // data buffer f+0x20 (registers from f+0x40), matrices f+0xd0 / f+0xd4, the copy of
        // info f+0xe0.
        copy_words(e, info.addr(), f + 0xe0, 0x20);
        let matrix_a = e.mem.u32(f + 0x118);
        let matrix_b = e.mem.u32(f + 0x11c);
        e.mem.set_u32(f + 0xd0, matrix_a);
        e.mem.set_u32(f + 0xd4, matrix_b);
        e.mem.set_u32(f + 0xd8, 0);
        let mut next = e.mem.u32(schema + 0x1c);
        let objects = e.mem.u32(schema + 0x28);
        let floats = e.mem.u32(schema + 0x10);
        e.mem.set_u32(f + 0x10, floats);
        e.mem.set_u32(f + 0x18, objects);
        loop {
            e.mem.set_u32(f + 0x14, next);
            let code = e.mem.u32(next);
            let cursor = e.mem.u32(f + 0x10);
            let matrix_a = e.mem.u32(f + 0xd0);
            let matrix_b = e.mem.u32(f + 0xd4);
            match code {
                0 => return,
                1 | 2 => {
                    let (matrix, output) = if code == 1 {
                        (matrix_a, f + 0x20)
                    } else {
                        (matrix_b, f + 0x30)
                    };
                    typed_call!(
                        FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            Ptr::new(output),
                            Ptr::new(matrix),
                            Ptr::new(cursor)
                        )
                    );
                    let moved = e.mem.u32(f + 0x10).wrapping_add(0x10);
                    e.mem.set_u32(f + 0x10, moved);
                }
                3 | 4 => {
                    let matrix = if code == 3 { matrix_a } else { matrix_b };
                    let v = load_vec(e, cursor);
                    let rows = [
                        load_vec(e, matrix),
                        load_vec(e, matrix.wrapping_add(0x10)),
                        load_vec(e, matrix.wrapping_add(0x20)),
                    ];
                    let moved = add_lanes(
                        add_lanes(mul([v[1]; 4], rows[1]), mul([v[0]; 4], rows[0])),
                        mul([v[2]; 4], rows[2]),
                    );
                    e.mem.set_u32(f + 0x14, next.wrapping_add(4));
                    let target = e.mem.u32(next.wrapping_add(4));
                    store_vec(e, f.wrapping_add(0x40).wrapping_add(target << 4), moved);
                    e.mem.set_u32(f + 0x10, cursor.wrapping_add(0x10));
                }
                5 => {
                    e.mem.set_u32(f + 0x14, next.wrapping_add(4));
                    let target = e.mem.u32(next.wrapping_add(4));
                    let to = f.wrapping_add(0x40).wrapping_add(target << 4);
                    copy_words(e, cursor, to, 4);
                    e.mem.set_u32(f + 0x10, cursor.wrapping_add(0x10));
                }
                8 | 9 => {
                    let (matrix, output) = if code == 8 {
                        (matrix_a, f + 0x70)
                    } else {
                        (matrix_b, f + 0xa0)
                    };
                    e.mem.set_u32(f + 0x10, cursor.wrapping_add(0x30));
                    typed_call!(
                        FAMILY,
                        0x00cd_55b0,
                        crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                            e,
                            Ptr::new(output),
                            Ptr::new(matrix),
                            Ptr::new(cursor)
                        )
                    );
                }
                10 | 11 => {
                    let (matrix, output) = if code == 10 {
                        (matrix_a, f + 0x70)
                    } else {
                        (matrix_b, f + 0xa0)
                    };
                    copy_words(e, matrix, output, 12);
                }
                0x16 => {
                    copy_float(e, cursor, f + 0x1c);
                    e.mem.set_u32(f + 0x10, cursor.wrapping_add(0x10));
                    let scale = f64::from(e.mem.f32(f + 0x104));
                    let by = f64::from(e.mem.f32(f + 0x1c));
                    e.mem
                        .set_f32(f + 0x104, crate::native::to_float(scale * by));
                }
                0x17 => {
                    let value = e.mem.u32(info.addr() + 0x24);
                    e.mem.set_u32(f + 0x104, value);
                }
                0x18 => {
                    let list = e.mem.u32(f + 0x18);
                    let object = e.mem.u32(list);
                    e.mem.set_u32(f + 0x14, next.wrapping_add(4));
                    let operand = e.mem.u32(next.wrapping_add(4));
                    e.vcall(object, 4, &args![f + 0x20, operand]);
                    let moved = e.mem.u32(f + 0x18).wrapping_add(4);
                    e.mem.set_u32(f + 0x18, moved);
                }
                _ => {
                    if let Some(step) = scheme_step(code) {
                        step(
                            e,
                            Ptr::new(f + 0x14),
                            Ptr::new(f + 0x10),
                            Ptr::new(schema),
                            Ptr::new(f + 0x20),
                            Ptr::new(f + 0xe0),
                            extra,
                        );
                    }
                }
            }
            next = e.mem.u32(f + 0x14).wrapping_add(4);
        }
    })
}

// Typed from 00d51170
pub fn angular_limit(
    e: &mut Engine,
    cursor: Ptr,
    floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    let data_address = data.addr();
    let index = next_operand(e, cursor.addr());
    e.with_stack(0x20, |e, frame| {
        let block = frame.addr();
        copy_float(e, HALF, block + 0x1c);
        copy_words(e, slot(data_address, index, 5), block, 4);
        let angle = typed_call!(FAMILY,0x00d5_0450, crate::havok::dispatch_ops::hkpgenericconstraintdata::passes_the_two_axis_sums_to_the_arc_tangent(e, data, index));
        e.mem.set_f32(block + 0x18, crate::native::to_float(angle));
        let first = e.mem.u32(floats.addr());
        copy_float(e, first, block + 0x10);
        e.mem.set_u32(floats.addr(), first.wrapping_add(0x10));
        copy_float(e, first.wrapping_add(4), block + 0x14);
        let limit = f64::from(e.mem.f32(first.wrapping_add(8)));
        let pi = e.mem.f64(PI);
        let two_pi = e.mem.f64(TWO_PI);
        let mut turn = f64::from(e.mem.f32(block + 0x18));
        if turn < 0.0 && 0.0 < limit && pi < limit - turn {
            let moved = crate::native::to_float(turn + two_pi);
            e.mem.set_f32(block + 0x18, moved);
            turn = f64::from(moved);
        }
        if 0.0 < turn && limit < 0.0 && pi < turn - limit {
            let moved = crate::native::to_float(turn - two_pi);
            e.mem.set_f32(block + 0x18, moved);
            turn = f64::from(moved);
        }
        e.mem.set_f32(first.wrapping_add(8), crate::native::to_float(turn));
        typed_call!(FAMILY,0x00d6_cb30, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_angular_record_scales_the_motor_terms(e, Ptr::new(block), info, Ptr::new(extra)));
    });
    add_rows(e, data_address, 1);
}

// Typed from 00d51410
pub fn set_angular_motor_w(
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
        let table = e.mem.u32(info.addr() + 0x64);
        let index = next_operand(e, cursor.addr());
        let record = e.mem.u32(floats.addr());
        e.mem.set_u32(floats.addr(), record.wrapping_add(0x10));
        copy_float(e, record.wrapping_add(4), f + 0x1c);
        e.mem.set_u32(f + 0x20, index);
        e.mem.set_u32(f + 0x2c, table);
        copy_float(e, record.wrapping_add(8), f + 0x18);
        let value = e.mem.f32(record);
        let selector = float_to_int(e, value);
        let motors = e.mem.u32(schema.addr() + 0x34);
        let motor = e.mem.u32(motors.wrapping_add(selector.wrapping_mul(4)));
        e.mem.set_u32(f + 0x24, motor);
        let (sum_b, sum_a) = axis_sums(e, data, index);
        e.mem.set_f32(f + 0x20, sum_a);
        let angle = f64::from(typed_call!(FAMILY,0x00cb_ff80, crate::havok::computation_ops::hkmathtypes::hk_math_atan2f_approximation(e, -sum_b, -sum_a)));
        let pi = e.mem.f64(PI);
        let new_angle = crate::native::to_float(angle + pi);
        e.mem.set_f32(f + 0x20, new_angle);
        let difference = f64::from(new_angle) - f64::from(e.mem.f32(f + 0x1c));
        let one = e.mem.f64(ONE);
        let turns = f64::from(e.mem.f32(f + 0x18));
        if e.mem.f64(MINUS_PI) > difference {
            e.mem.set_f32(f + 0x18, crate::native::to_float(turns + one));
        } else if difference > pi {
            e.mem.set_f32(f + 0x18, crate::native::to_float(turns - one));
        }
        e.mem.set_f32(f + 0x1c, new_angle);
        let selector_bits = e.mem.u32(record);
        let turns_bits = e.mem.u32(f + 0x18);
        let zero_bits = e.mem.u32(ZERO);
        e.mem.set_u32(record, selector_bits);
        e.mem.set_u32(record.wrapping_add(4), new_angle.to_bits());
        e.mem.set_u32(record.wrapping_add(8), turns_bits);
        e.mem.set_u32(record.wrapping_add(0xc), zero_bits);
        if motor != 0 {
            let word = e.mem.u32(extra);
            e.mem.set_u32(f + 0x38, 0);
            e.mem.set_u32(f + 0x3c, 0);
            typed_call!(FAMILY,0x00d6_cd70, crate::havok::manifold_ops::hkpbuildjacobianfromatoms::hk1d_angular_velocity_motor_begin_jacobian(e, Ptr::new(slot(data, index, 5)), info, Ptr::new(word), Ptr::new(f + 0x30)));
            let rows = e.mem.u32(data + 0xb8);
            let entry = e.mem.u32(f + 0x2c).wrapping_add(rows.wrapping_mul(8));
            e.mem.set_u32(f + 0x34, info.addr());
            let low = e.mem.u32(entry);
            e.mem.set_u32(f + 0x38, low);
            let high = e.mem.u32(entry.wrapping_add(4));
            e.mem.set_u32(f + 0x40, 0);
            let two_pi = e.mem.f64(TWO_PI);
            let total =
                crate::native::to_float(f64::from(e.mem.f32(f + 0x18)) * two_pi + f64::from(e.mem.f32(f + 0x20)));
            e.mem.set_u32(f + 0x3c, high);
            e.mem.set_f32(f + 0x2c, total);
            let negated = -e.mem.f32(f + 0x2c);
            e.mem.set_f32(f + 0x44, negated);
            typed_call!(FAMILY,0x00dc_fff0, crate::havok::sdk::hkpmotorbuildjacobian::hk_calc_motor_data(e, Ptr::new(motor), Ptr::new(f + 0x30), Ptr::new(f + 0x48)));
            typed_call!(FAMILY,0x00d6_ce70, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::hk1d_angular_velocity_motor_commit_jacobian(e, Ptr::new(f + 0x48), info, Ptr::new(word), Ptr::new(extra)));
        }
    });
    add_rows(e, data, 1);
}
