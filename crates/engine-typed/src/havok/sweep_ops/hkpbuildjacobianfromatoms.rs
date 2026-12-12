use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const AXIS_TABLE: u32 = 0x0126_8370;
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
const MAX_FLOAT: u32 = 0x0104_e138;
fn add_epsilon(e: &mut Engine, record: u32) {
    let epsilon: f64 = e.global(EPSILON);
    let old = x87_quiet(e.mem.f32(record));
    e.mem
        .set_f32(record, crate::native::to_float(f64::from(old) + epsilon));
}
fn axis_record(e: &mut Engine, info: u32, a: u32, b: u32, record: u32, axis: u32) {
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let slope = x87_quiet(e.mem.f32(info + 0x24));
    let weight = x87_quiet(e.mem.f32(info + 0x20));
    let axis_vector = load_vec(e, axis);
    store_vec(e, record, axis_vector);
    let from_a = sub(load_vec(e, a), load_vec(e, body_a + 0x40));
    let from_b = sub(load_vec(e, b), load_vec(e, body_b + 0x40));
    let axis_vector = load_vec(e, axis);
    let torque_a = cross(from_a, axis_vector);
    let torque_b = cross(axis_vector, from_b);
    let rows_a = body_rows(e, body_a);
    let rows_b = body_rows(e, body_b);
    let angular_a = rotate_rows(torque_a, rows_a);
    store_vec(e, record + 0x10, angular_a);
    let angular_b = rotate_rows(torque_b, rows_b);
    store_vec(e, record + 0x20, angular_b);
    let inverse_a = load_vec(e, body_a + 0x30);
    let inverse_b = load_vec(e, body_b + 0x30);
    let terms = add_lanes(
        mul(mul(angular_b, angular_b), inverse_b),
        mul(mul(angular_a, angular_a), inverse_a),
    );
    let sum = pair_sum(terms, add_lanes(inverse_a, inverse_b));
    let epsilon: f64 = e.global(EPSILON);
    let total = crate::native::to_float(f64::from(sum) + epsilon);
    e.mem.set_f32(record + 0x2c, total);
    e.mem.set_f32(
        record + 0x1c,
        crate::native::to_float(f64::from(slope) / f64::from(total)),
    );
    let distance = sum3(mul(sub(load_vec(e, b), load_vec(e, a)), axis_vector));
    e.mem.set_f32(
        record + 0xc,
        crate::native::to_float(f64::from(distance) * f64::from(weight)),
    );
}
fn rotated_angular(e: &mut Engine, body: u32) -> Vec4 {
    e.with_stack(0x10, |e, out| {
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                out,
                Ptr::new(body + 0x50),
                Ptr::new(body + 0x20)
            )
        );
        load_vec(e, out.addr())
    })
}
const EPSILON: u32 = 0x010c_9300;
fn body_rows(e: &Engine, body: u32) -> [Vec4; 3] {
    [
        load_vec(e, body + 0x50),
        load_vec(e, body + 0x60),
        load_vec(e, body + 0x70),
    ]
}
fn pair_sum(acc: Vec4, mass: Vec4) -> f32 {
    let unpacked = unpckhps(acc, mass);
    let merged = shufps(acc, unpacked, 0xc4);
    let swapped = shufps(merged, merged, 0x4e);
    let pairs = add_lanes(swapped, merged);
    let shifted = shufps(pairs, pairs, 0xb1);
    add_lanes(shifted, pairs)[0]
}
fn rotate_rows(c: Vec4, rows: [Vec4; 3]) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(c, 0), rows[0]), mul(splat(c, 1), rows[1])),
        mul(splat(c, 2), rows[2]),
    )
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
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
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn angular_pair(e: &mut Engine, info: u32, vector: u32, record: u32) -> f32 {
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let v = load_vec(e, vector);
    let negated = negate(e, v);
    let rows_a = body_rows(e, body_a);
    let rows_b = body_rows(e, body_b);
    let angular_a = rotate_rows(v, rows_a);
    store_vec(e, record, angular_a);
    let angular_b = rotate_rows(negated, rows_b);
    store_vec(e, record + 0x10, angular_b);
    let terms = add_lanes(
        mul(mul(angular_a, angular_a), load_vec(e, body_a + 0x30)),
        mul(mul(angular_b, angular_b), load_vec(e, body_b + 0x30)),
    );
    sum3(terms)
}
fn negate(e: &Engine, v: Vec4) -> Vec4 {
    let mask = load_bits(e, SIGN_MASK);
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const SIGN_MASK: u32 = 0x010c_44d0;
const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
const MINUS_ONE: u32 = 0x0101_a6b0;
const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;
const THIRD_AXIS_TABLE: u32 = 0x010d_33c2;
fn wrap_angle(e: &Engine, angle: f32, limit: f32) -> f32 {
    let pi: f64 = e.global(PI);
    let two_pi: f64 = e.global(TWO_PI);
    let limit = f64::from(limit);
    let mut angle = angle;
    if pi < limit - f64::from(angle) {
        loop {
            angle = crate::native::to_float(f64::from(angle) + two_pi);
            let again = limit - f64::from(angle) > pi;
            if !again {
                break;
            }
        }
    }
    if f64::from(angle) - limit > pi {
        loop {
            angle = crate::native::to_float(f64::from(angle) - two_pi);
            let again = f64::from(angle) - limit > pi;
            if !again {
                break;
            }
        }
    }
    angle
}
const PI: u32 = 0x0101_ff40;
const TWO_PI: u32 = 0x0101_ff48;
const HALF: u32 = 0x0101_1588;
const TINY: u32 = 0x010d_33d0;
fn axis_angle_record(
    e: &mut Engine,
    atom: u32,
    record: u32,
    info: u32,
    rows_a: u32,
    rows_b: u32,
) -> Option<f32> {
    let a_row = (u32::from(e.mem.u8(atom + 3)) << 4).wrapping_add(rows_a);
    let b_row = (u32::from(e.mem.u8(atom + 4)) << 4).wrapping_add(rows_b);
    let a = load_vec(e, a_row);
    let b = load_vec(e, b_row);
    let turned = cross(a, b);
    let squared = sum3(mul(turned, turned));
    let small: f32 = e.global(SMALL_FLOAT);
    if x87_quiet(squared) < x87_quiet(small) {
        return None;
    }
    let index = u32::from(e.mem.u8(atom + 5));
    let dot = sum3(mul(b, a));
    let length = e
        .call(X87_SQRT, &args![f64::from(x87_quiet(squared))])
        .f32();
    let angle = e
        .call(
            ATAN2_APPROXIMATION,
            &args![x87_quiet(length).to_bits(), x87_quiet(dot).to_bits()],
        )
        .f64();
    let scale = f64::from(e.global::<f32>(ANGLE_SCALE_TABLE + 4 * index));
    let offset = f64::from(e.global::<f32>(ANGLE_OFFSET_TABLE + 4 * index));
    let value = crate::native::to_float(angle * scale + offset);
    let sign = x87_quiet(e.global::<f32>(AXIS_SIGN_TABLE.wrapping_sub(4 * index)));
    let weight =
        f64::from(x87_quiet(e.mem.f32(info + 0x40))) * f64::from(x87_quiet(e.mem.f32(atom + 0x10)));
    e.mem
        .set_f32(record + 0x1c, crate::native::to_float(weight));
    let inverse = crate::native::to_float(1.0f64 / f64::from(x87_quiet(length)));
    e.mem.set_f32(record + 0x18, x87_quiet(value));
    let scaled = mul(mul([inverse; 4], turned), [sign; 4]);
    store_vec(e, record, scaled);
    let tau = x87_quiet(e.mem.f32(atom + 8));
    e.mem.set_f32(record + 0x10, tau);
    let limit_value = x87_quiet(e.mem.f32(atom + 0xc));
    e.mem.set_f32(record + 0x14, limit_value);
    Some(value)
}
const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;
const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;
const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;
const SMALL_FLOAT: u32 = 0x0104_da4c;
const X87_SQRT: u32 = 0x00ec_6040;
const LIMIT_SCALE: u32 = 0x0103_c7c8;
fn angular_inverse(e: &mut Engine, info: u32, vector: u32, record: u32) -> f32 {
    let sum = angular_pair(e, info, vector, record);
    let epsilon: f64 = e.global(EPSILON);
    let total = crate::native::to_float(f64::from(sum) + epsilon);
    let inverse = crate::native::to_float(1.0f64 / f64::from(x87_quiet(total)));
    e.mem.set_f32(record + 0xc, inverse);
    inverse
}
fn calc_motor_data(e: &mut Engine, motor: u32, block: [u32; 6]) -> [f32; 6] {
    e.with_stack(0x18, |e, input| {
        for (index, word) in block.into_iter().enumerate() {
            e.mem.set_u32(
                input.addr() + 4 * u32::try_from(index).expect("index fits in a game word"),
                word,
            );
        }
        e.with_stack(0x18, |e, output| {
            typed_call!(
                FAMILY,
                0x00dc_fff0,
                crate::havok::sdk::hkpmotorbuildjacobian::hk_calc_motor_data(
                    e,
                    Ptr::new(motor),
                    input,
                    output
                )
            );
            std::array::from_fn(|word| {
                e.mem.f32(
                    output.addr() + 4 * u32::try_from(word).expect("index fits in a game word"),
                )
            })
        })
    })
}
fn commit_motor_record(e: &mut Engine, info: u32, cursor: Ptr, begin: u32, out: [f32; 6]) {
    let weight = f64::from(x87_quiet(e.mem.f32(info + 8))) * f64::from(out[0]);
    e.mem.set_f32(begin + 0x1c, crate::native::to_float(weight));
    let record = e.mem.u32(cursor.addr());
    add_epsilon(e, record);
    e.mem.set_u8(record, 0xf);
    let tau = f64::from(x87_quiet(e.mem.f32(info + 4)));
    e.mem.set_f32(
        record + 0x20,
        crate::native::to_float(f64::from(out[2]) * tau),
    );
    e.mem.set_f32(
        record + 0x24,
        crate::native::to_float(f64::from(out[3]) * tau),
    );
    e.mem.set_u32(cursor.addr(), record + 0x40);
    e.mem.set_f32(record + 0x28, x87_quiet(out[1]));
    e.mem.set_f32(record + 0x2c, x87_quiet(out[4]));
    e.mem.set_f32(record + 0x30, x87_quiet(out[5]));
}
fn placeholder_record(e: &mut Engine, cursor: Ptr, marker: u8) {
    let record = e.mem.u32(cursor.addr());
    e.mem.set_u8(record + 4, marker);
    add_epsilon(e, record);
    e.mem.set_u8(record, 3);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}
fn angle_about(e: &mut Engine, axis: Vec4, w: Vec4, v: Vec4) -> f32 {
    let tangent = cross(axis, w);
    let binormal = cross(tangent, axis);
    let along = sum3(mul(tangent, v));
    let across = sum3(mul(binormal, v));
    e.call(
        ATAN2_APPROXIMATION,
        &args![x87_quiet(along).to_bits(), x87_quiet(across).to_bits()],
    )
    .f32()
}
fn limit_axis(e: &Engine, sum: Vec4, fallback: Vec4) -> Vec4 {
    let length = x87_quiet(sum3(mul(sum, sum)).sqrt());
    let tiny: f64 = e.global(TINY);
    if f64::from(length) > tiny {
        let inverse = crate::native::to_float(1.0f64 / f64::from(length));
        mul([inverse; 4], sum)
    } else {
        fallback
    }
}
fn spring_record(
    e: &mut Engine,
    info: u32,
    cursor: Ptr,
    points: [Vec4; 4],
    offset: f32,
    scale: f32,
) {
    let [p0, p1, p2, p3] = points;
    let first_difference = sub(p2, p0);
    let second_difference = sub(p1, p3);
    let record = e.mem.u32(cursor.addr());
    let small = x87_quiet(e.global::<f32>(SMALL_FLOAT));
    let axis_x = load_vec(e, AXIS_TABLE);
    let first_squared = sum3(mul(first_difference, first_difference));
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let first = if small < first_squared {
        mul([inverse_length(e, first_squared); 4], first_difference)
    } else {
        axis_x
    };
    let second_squared = sum3(mul(second_difference, second_difference));
    let second = if small < second_squared {
        mul([inverse_length(e, second_squared); 4], second_difference)
    } else {
        negate(e, axis_x)
    };
    let info_weight = x87_quiet(e.mem.f32(info + 8));
    let info_numerator = x87_quiet(e.mem.f32(info + 0x24));
    let scaled = mul([scale; 4], second);
    store_vec(e, record + 0x10, scaled);
    store_vec(e, record, first);
    let arm_a = sub(p0, load_vec(e, body_a + 0x40));
    let arm_b = sub(p1, load_vec(e, body_b + 0x40));
    let turn_a = cross(arm_a, first);
    let turn_b = cross(scaled, arm_b);
    let rows_a = body_rows(e, body_a);
    let angular_a = rotate_rows(turn_a, rows_a);
    store_vec(e, record + 0x20, angular_a);
    let rows_b = body_rows(e, body_b);
    let angular_b = rotate_rows(turn_b, rows_b);
    store_vec(e, record + 0x30, angular_b);
    let inverse_a = load_vec(e, body_a + 0x30);
    let inverse_b = load_vec(e, body_b + 0x30);
    let terms = add_lanes(
        mul(mul(angular_a, angular_a), inverse_a),
        mul(mul(angular_b, angular_b), inverse_b),
    );
    let inertia = sum3(terms);
    let scale_squared = crate::native::to_float(f64::from(scale) * f64::from(scale));
    let mass_a = e.mem.f32(body_a + 0x3c);
    let mass_b = e.mem.f32(body_b + 0x3c);
    let epsilon: f64 = e.global(EPSILON);
    let mass_term = crate::native::to_float(
        (f64::from(scale_squared) * f64::from(mass_b) + f64::from(mass_a)) + epsilon,
    );
    let denominator = crate::native::to_float(f64::from(mass_term) + f64::from(inertia));
    let first_length = sum3(mul(first_difference, first_difference)).sqrt();
    let second_length = sum3(mul(second_difference, second_difference)).sqrt();
    e.mem.set_f32(
        record + 0x2c,
        crate::native::to_float(f64::from(info_numerator) / f64::from(denominator)),
    );
    let reach = crate::native::to_float(
        f64::from(scale) * f64::from(second_length) + f64::from(first_length),
    );
    let excess = crate::native::to_float(f64::from(reach) - f64::from(offset));
    e.mem.set_f32(
        record + 0xc,
        crate::native::to_float(f64::from(excess) * f64::from(info_weight)),
    );
    let next = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), next.wrapping_add(0x40));
    add_epsilon(e, next);
    e.mem.set_u8(next, 0xb);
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
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
fn header_record(e: &mut Engine, info: u32, cursor: Ptr, value: f32, flag: u8) {
    let record = e.mem.u32(cursor.addr());
    add_epsilon(e, record);
    let high = u16::from_le_bytes(
        (e.mem.u32(info + 0x70)).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(record + 6, high);
    let id = e.mem.u32(info + 0x60);
    e.mem.set_u32(record + 0xc, id);
    let low = u16::from_le_bytes(
        (e.mem.u32(info + 0x6c)).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(record + 4, low);
    e.mem.set_u32(record + 8, value.to_bits());
    e.mem.set_u8(record, 1);
    e.mem.set_u8(record + 1, flag);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}
// Typed from 00d6c5a0
pub fn build_jacobian_from_viscous_surface_modifier(
    e: &mut Engine,
    source: Ptr,
    atom: Ptr,
    cursor: Ptr,
) {
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
    e.with_stack(0x80, |e, copy| {
        for word in 0..0x20 {
            let value = e.mem.u32(source.addr() + 4 * word);
            e.mem.set_u32(copy.addr() + 4 * word, value);
        }
        let id = u32::from(e.mem.u16(atom.addr() + 0x12));
        let mut node = atom.addr();
        loop {
            node = e.mem.u32(node + 0x14);
            if e.mem.u16(node) < 0x17 {
                break;
            }
        }
        typed_call!(FAMILY,0x00d7_2090, crate::havok::scalar::hk_simple_contact_constraint_data_add_a_little_surface_viscosity(e, Ptr::new(node + 0x10)));
        let next = e.mem.u32(atom.addr() + 0x14);
        if e.mem.u16(next) == 0x16 {
            typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(next), copy, 1u8, cursor));
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(next), id, copy, cursor));
        }
    });
}

// Typed from 00d6c630
pub fn limit_records_add_the_rotation_error_and_tag_the_limit(
    e: &mut Engine,
    info: Ptr,
    a: Ptr,
    b: Ptr,
    cursor: Ptr,
    limit: f32,
    scale: f32,
) {
    let info = info.addr();
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let mut record = e.mem.u32(cursor.addr());
    let weight_reciprocal = 1.0f64 / f64::from(e.mem.f32(info + 0x20));
    let step = crate::native::to_float(weight_reciprocal * f64::from(scale));
    let a_point = load_vec(e, a.addr());
    let b_point = load_vec(e, b.addr());
    let from_a = sub(a_point, load_vec(e, body_a + 0x40));
    let from_b = sub(b_point, load_vec(e, body_b + 0x40));
    let angular_a = rotated_angular(e, body_a);
    let angular_b = rotated_angular(e, body_b);
    let steps = [step; 4];
    let moved = add_lanes(mul(cross(from_b, angular_b), steps), sub(b_point, a_point));
    let error = sub(moved, mul(cross(from_a, angular_a), steps));
    let list = e.mem.u32(info + 0x68);
    if list != 0 {
        let squared = sum3(mul(error, error));
        let margin = e.mem.f32(info + 0x50) - squared;
        if margin.to_bits() >> 31 != 0 {
            let old = e.call(INTERLOCKED_EXCHANGE_ADD, &args![list, 1u32]).u32();
            if old < 0x80 {
                let id = e.mem.u32(info + 0x60);
                e.mem.set_u32(list + 4 + old * 4, id);
            }
        }
    }
    let max_float: f64 = e.global(MAX_FLOAT);
    for axis in 0..3u32 {
        axis_record(
            e,
            info,
            a.addr(),
            b.addr(),
            record,
            AXIS_TABLE + 0x10 * axis,
        );
        let scaled = crate::native::to_float(
            f64::from(error[axis as usize]) * f64::from(e.mem.f32(info + 0x20)),
        );
        e.mem.set_f32(record + 0xc, scaled);
        add_epsilon(e, record);
        if f64::from(limit) == max_float {
            e.mem.set_u8(record, 5);
        } else {
            e.mem.set_u8(record, 6);
            e.mem.set_f32(record + 0x2c, x87_quiet(limit));
        }
        record += 0x30;
    }
    e.mem.set_u32(cursor.addr(), record);
}

// Typed from 00d6c970
pub fn plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    info: Ptr,
    record: Ptr,
) {
    for axis in 0..3u32 {
        axis_record(
            e,
            info.addr(),
            a.addr(),
            b.addr(),
            record.addr() + 0x30 * axis,
            AXIS_TABLE + 0x10 * axis,
        );
    }
}

// Typed from 00d6cb30
pub fn the_angular_record_scales_the_motor_terms(
    e: &mut Engine,
    input: Ptr,
    info: Ptr,
    cursor: Ptr,
) {
    let (input, info) = (input.addr(), info.addr());
    let k = x87_quiet(e.mem.f32(input + 0x1c));
    let record = e.mem.u32(cursor.addr());
    let sum = angular_pair(e, info, input, record);
    let epsilon: f64 = e.global(EPSILON);
    let total = crate::native::to_float(f64::from(sum) + epsilon);
    e.mem.set_f32(
        record + 0xc,
        crate::native::to_float(f64::from(k) / f64::from(total)),
    );
    let m = -x87_quiet(e.mem.f32(info + 8));
    let fourth = x87_quiet(e.mem.f32(input + 0x10));
    let fifth = x87_quiet(e.mem.f32(input + 0x14));
    let sixth = e.mem.f32(input + 0x18);
    e.mem.set_f32(
        record + 0x1c,
        crate::native::to_float(f64::from(sixth) * f64::from(m)),
    );
    e.mem.set_u32(cursor.addr(), record + 0x30);
    let first = (f64::from(fourth) * f64::from(m)) * f64::from(k);
    e.mem.set_f32(record + 0x20, crate::native::to_float(first));
    let second = (f64::from(m) * f64::from(fifth)) * f64::from(k);
    e.mem
        .set_f32(record + 0x24, crate::native::to_float(second));
    e.mem.set_f32(record + 0x28, k);
    add_epsilon(e, record);
    e.mem.set_u8(record, 0xd);
}

// Typed from 00d6ce70
pub fn hk1d_angular_velocity_motor_commit_jacobian(
    e: &mut Engine,
    block: Ptr,
    state: Ptr,
    begin: Ptr,
    cursor: Ptr,
) {
    let (block, state) = (block.addr(), state.addr());
    let product = f64::from(e.mem.f32(state + 8)) * f64::from(e.mem.f32(block));
    e.mem
        .set_f32(begin.addr() + 0x1c, crate::native::to_float(product));
    let record = e.mem.u32(cursor.addr());
    add_epsilon(e, record);
    e.mem.set_u8(record, 0xf);
    e.mem.set_u32(cursor.addr(), record + 0x40);
    let scale = f64::from(e.mem.f32(state + 4));
    e.mem.set_f32(
        record + 0x20,
        crate::native::to_float(f64::from(e.mem.f32(block + 8)) * scale),
    );
    e.mem.set_f32(
        record + 0x24,
        crate::native::to_float(f64::from(e.mem.f32(block + 0xc)) * scale),
    );
    for (to, from) in [(0x28, 4), (0x2c, 0x10), (0x30, 0x14)] {
        let value = x87_quiet(e.mem.f32(block + from));
        e.mem.set_f32(record + to, value);
    }
}

// Typed from 00d6d2e0
pub fn the_angular_limit_record_wraps_the_angle_into_the_limit(
    e: &mut Engine,
    atom: Ptr,
    record: Ptr,
    info: Ptr,
    rows_a: Ptr,
    rows_b: Ptr,
) -> u32 {
    let (atom, record, info) = (atom.addr(), record.addr(), info.addr());
    if e.mem.u8(atom + 2) == 0 {
        return 1;
    }
    let axis = u32::from(e.mem.u8(atom + 3));
    let first = u32::from(e.mem.u8(NEXT_AXIS_TABLE + axis));
    let second = u32::from(e.mem.u8(THIRD_AXIS_TABLE + axis));
    let product =
        f64::from(x87_quiet(e.mem.f32(info + 0x40))) * f64::from(x87_quiet(e.mem.f32(atom + 0xc)));
    e.mem
        .set_f32(record + 0x1c, crate::native::to_float(product));
    let axis_row = axis << 4;
    let row = load_vec(e, rows_a.addr() + axis_row);
    store_vec(e, record, row);
    let other_a = load_vec(e, rows_a.addr() + first);
    let tau = x87_quiet(e.mem.f32(atom + 4));
    e.mem.set_f32(record + 0x10, tau);
    let other_b = load_vec(e, rows_b.addr() + second);
    let axis_b = load_vec(e, rows_b.addr() + axis_row);
    let limit_value = x87_quiet(e.mem.f32(atom + 8));
    e.mem.set_f32(record + 0x14, limit_value);
    let dot = sum3(mul(other_b, other_a));
    let turned = sum3(mul(cross(other_b, axis_b), other_a));
    let angle = e
        .call(
            ATAN2_APPROXIMATION,
            &args![x87_quiet(dot).to_bits(), x87_quiet(turned).to_bits()],
        )
        .f32();
    let limits = e.mem.u32(info + 0x64);
    let scale: f64 = e.global(MINUS_ONE);
    let limit = crate::native::to_float(f64::from(x87_quiet(e.mem.f32(limits + 4))) * scale);
    let wrapped = wrap_angle(e, angle, limit);
    e.mem.set_f32(record + 0x18, wrapped);
    0
}

// Typed from 00d6d450
pub fn the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis(
    e: &mut Engine,
    base_a: Ptr,
    atom: Ptr,
    record: Ptr,
    info: Ptr,
    base_b: Ptr,
) -> u32 {
    let (base_a, atom, record, info, base_b) = (
        base_a.addr(),
        atom.addr(),
        record.addr(),
        info.addr(),
        base_b.addr(),
    );
    let axis_row = u32::from(e.mem.u8(atom + 3)) << 4;
    let first = load_vec(e, base_a + axis_row);
    store_vec(e, record, first);
    let tau = x87_quiet(e.mem.f32(atom + 8));
    e.mem.set_f32(record + 0x10, tau);
    let limit_value = x87_quiet(e.mem.f32(atom + 0xc));
    e.mem.set_f32(record + 0x14, limit_value);
    let axis_row = u32::from(e.mem.u8(atom + 3)) << 4;
    let other_row = u32::from(e.mem.u8(atom + 4)) << 4;
    let axis_b = load_vec(e, base_b + axis_row);
    let axis_a = load_vec(e, base_a + axis_row);
    let sum = add_lanes(axis_a, axis_b);
    let length = sum3(mul(sum, sum)).sqrt();
    let tiny: f64 = e.global(TINY);
    let (half, normal) = if f64::from(x87_quiet(length)) > tiny {
        let half_constant: f64 = e.global(HALF);
        let half = crate::native::to_float(half_constant * f64::from(length));
        let inverse = crate::native::to_float(1.0f64 / f64::from(length));
        (half, mul([inverse; 4], sum))
    } else {
        (0.0f32, axis_b)
    };
    let other_b = load_vec(e, base_b + other_row);
    let tangent = cross(normal, other_b);
    let binormal = cross(tangent, normal);
    let other_a = load_vec(e, base_a + other_row);
    let along = sum3(mul(other_a, tangent));
    let across = sum3(mul(other_a, binormal));
    let angle = e
        .call(
            ATAN2_APPROXIMATION,
            &args![x87_quiet(along).to_bits(), x87_quiet(across).to_bits()],
        )
        .f32();
    e.mem.set_f32(record + 0x18, angle);
    store_vec(e, record, normal);
    let weight =
        f64::from(x87_quiet(e.mem.f32(info + 0x40))) * f64::from(x87_quiet(e.mem.f32(atom + 0x10)));
    let half = f64::from(x87_quiet(half));
    e.mem.set_f32(
        record + 0x1c,
        crate::native::to_float((weight * half) * half),
    );
    0
}

// Typed from 00d6d5d0
pub fn the_two_axis_record_scales_the_angle_and_signs_the_axis(
    e: &mut Engine,
    atom: Ptr,
    record: Ptr,
    info: Ptr,
    rows_a: Ptr,
    rows_b: Ptr,
) -> u32 {
    let written = axis_angle_record(
        e,
        atom.addr(),
        record.addr(),
        info.addr(),
        rows_a.addr(),
        rows_b.addr(),
    );
    u32::from(written.is_none())
}

// Typed from 00d6d720
pub fn the_limit_variant_lowers_the_bound_by_the_angle_overshoot(
    e: &mut Engine,
    atom: Ptr,
    record: Ptr,
    info: Ptr,
    rows_a: Ptr,
    rows_b: Ptr,
) -> u32 {
    let (atom, record, info) = (atom.addr(), record.addr(), info.addr());
    let Some(angle) = axis_angle_record(e, atom, record, info, rows_a.addr(), rows_b.addr()) else {
        return 1;
    };
    let slot = u32::from(e.mem.u8(atom + 6));
    if slot <= 1 {
        return 0;
    }
    let limits = e.mem.u32(info + 0x64);
    let a = x87_quiet(e.mem.f32(limits + slot));
    let c = -x87_quiet(e.mem.f32(limits + 4));
    let x = crate::native::to_float(f64::from(angle) - f64::from(a));
    let y = crate::native::to_float(f64::from(c) - f64::from(x));
    let half_constant: f64 = e.global(HALF);
    let m = x87_quiet(e.mem.f32(info + 0xc));
    let half_m = crate::native::to_float(half_constant * f64::from(m));
    let scale: f64 = e.global(LIMIT_SCALE);
    let a_scaled = crate::native::to_float(f64::from(a) * scale);
    let bound = if half_m < a_scaled { a_scaled } else { half_m };
    let mut low = crate::native::to_float(f64::from(a) - f64::from(bound));
    let mut high = crate::native::to_float(f64::from(x) + f64::from(bound));
    let sum = f64::from(half_m) + (f64::from(bound) + f64::from(bound));
    let blend = crate::native::to_float(half_constant * sum);
    if blend < -y && f64::from(c) != 0.0 {
        low = crate::native::to_float(f64::from(low) - f64::from(y));
        high = crate::native::to_float(f64::from(y) + f64::from(high));
    }
    let small: f32 = e.global(SMALL_FLOAT);
    low = if x87_quiet(small) < low {
        low
    } else {
        x87_quiet(small)
    };
    e.mem.set_f32(limits + slot, low);
    e.mem.set_f32(record + 0x18, high);
    0
}

// Typed from 00d6d990
pub fn friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record(
    e: &mut Engine,
    atom: Ptr,
    cursor: Ptr,
    info: Ptr,
    rows: u32,
) {
    let atom = atom.addr();
    if e.mem.u8(atom + 2) != 0 && 0.0 != f64::from(e.mem.f32(atom + 8)) {
        e.with_stack(0x10, |e, block| {
            let base = rows.wrapping_add(u32::from(e.mem.u8(atom + 3)) << 4);
            e.mem.set_u32(block.addr(), base);
            let friction = x87_quiet(e.mem.f32(atom + 8));
            e.mem.set_f32(block.addr() + 8, friction);
            let group = u32::from(e.mem.u8(atom + 4));
            e.mem.set_u32(block.addr() + 0xc, group);
            let word = e.mem.u32(info.addr() + 0x64);
            e.mem.set_u32(block.addr() + 4, word);
            typed_call!(FAMILY,0x00dc_efb0, crate::havok::object_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_angular_friction_build_jacobian(e, block.addr(), info.addr(), cursor.addr()));
        });
        return;
    }
    let record = e.mem.u32(cursor.addr());
    let group = e.mem.u8(atom + 4);
    e.mem.set_u8(record + 4, group);
    add_epsilon(e, record);
    e.mem.set_u8(record, 3);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}

// Typed from 00d6da00
pub fn build_jacobian_from_ang_motor_atom(
    e: &mut Engine,
    info: Ptr,
    atom: Ptr,
    rows_a: Ptr,
    rows_b: Ptr,
    cursor: Ptr,
) {
    let (info, atom) = (info.addr(), atom.addr());
    let limits = e.mem.u32(info + 0x64);
    let flag = limits.wrapping_add(e.mem.u16(atom + 4) as i16 as i32 as u32);
    let value = limits.wrapping_add(e.mem.u16(atom + 6) as i16 as i32 as u32);
    let motor = e.mem.u32(atom + 0x10);
    if motor == 0 || e.mem.u8(atom + 2) == 0 {
        placeholder_record(e, cursor, 1);
        return;
    }
    let axis = u32::from(e.mem.u8(atom + 3));
    let first = u32::from(e.mem.u8(NEXT_AXIS_TABLE + axis)) + rows_a.addr();
    let second = u32::from(e.mem.u8(THIRD_AXIS_TABLE + axis)) + rows_b.addr();
    let a = load_vec(e, first);
    let b = load_vec(e, second);
    let dot = sum3(mul(a, b));
    let c = load_vec(e, (axis << 4) + rows_b.addr());
    let turned = sum3(mul(cross(b, c), a));
    let mut angle = e
        .call(
            ATAN2_APPROXIMATION,
            &args![x87_quiet(dot).to_bits(), x87_quiet(turned).to_bits()],
        )
        .f32();
    let offset = e.mem.u16(atom + 8);
    if offset != 0 {
        let at = limits.wrapping_add(offset as i16 as i32 as u32);
        let scale: f64 = e.global(MINUS_ONE);
        let bound = crate::native::to_float(f64::from(x87_quiet(e.mem.f32(at + 4))) * scale);
        angle = wrap_angle(e, angle, bound);
    }
    if e.mem.u8(flag) == 0 {
        e.mem.set_f32(value, x87_quiet(angle));
    }
    let record = e.mem.u32(cursor.addr());
    let axis_vector = (axis << 4) + rows_a.addr();
    let inverse = angular_inverse(e, info, axis_vector, record);
    let bounds = [e.mem.u32(limits), e.mem.u32(limits + 4)];
    let target = x87_quiet(e.mem.f32(atom + 0xc));
    let current = x87_quiet(e.mem.f32(value));
    let remaining = crate::native::to_float(f64::from(target) - f64::from(current));
    let current = x87_quiet(e.mem.f32(value));
    let passed = crate::native::to_float(f64::from(current) - f64::from(angle));
    let block = [
        inverse.to_bits(),
        info,
        bounds[0],
        bounds[1],
        remaining.to_bits(),
        passed.to_bits(),
    ];
    let out = calc_motor_data(e, motor, block);
    commit_motor_record(e, info, cursor, record, out);
    let now = e.mem.f32(value);
    let wanted = e.mem.f32(atom + 0xc);
    // `FUCOMPP`: only equal, ordered values keep the update away.
    if now != wanted || e.mem.u8(flag) == 0 {
        e.mem.set_f32(value, x87_quiet(wanted));
        e.mem.set_u8(flag, 1);
    }
}

// Typed from 00d6dd60
pub fn build_jacobian_from_ragdoll_motor_atom(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    rows_a: Ptr,
    rows_b: Ptr,
    cursor: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    let limits = e.mem.u32(info + 0x64);
    let flags = limits.wrapping_add(e.mem.u16(atom + 4) as i16 as i32 as u32);
    let values = limits.wrapping_add(e.mem.u16(atom + 6) as i16 as i32 as u32);
    if e.mem.u8(atom + 2) == 0 {
        placeholder_record(e, cursor, 3);
        return;
    }
    let matrix_word = e.mem.u32(info + 0x3c);
    e.with_stack(0x30, |e, product| {
        typed_call!(
            FAMILY,
            0x00cd_5530,
            crate::havok::service_ops::hkmatrix3::hk_matrix3_set_mul_mat3_mat3(
                e,
                product,
                Ptr::new(matrix_word),
                Ptr::new(atom + 0x10)
            )
        );
        for motor_index in 0..3u32 {
            let axis = motor_index;
            let other = [1u32, 0, 0][motor_index as usize];
            let motor = e.mem.u32(atom + 0x40 + 4 * motor_index);
            if motor == 0 {
                placeholder_record(e, cursor, 1);
                continue;
            }
            let flag = flags + motor_index;
            let value = values + 4 * motor_index;
            let axis_row = axis << 4;
            let other_row = other << 4;
            let (rows_a, rows_b) = (rows_a.addr(), rows_b.addr());
            let b_axis = load_vec(e, rows_b + axis_row);
            let a_axis = load_vec(e, rows_a + axis_row);
            let first_axis = limit_axis(e, add_lanes(a_axis, b_axis), b_axis);
            let b_other = load_vec(e, rows_b + other_row);
            let a_other = load_vec(e, rows_a + other_row);
            let first_angle = angle_about(e, first_axis, b_other, a_other);
            let product_axis = load_vec(e, product.addr() + axis_row);
            let second_axis = limit_axis(e, add_lanes(product_axis, b_axis), b_axis);
            let product_other = load_vec(e, product.addr() + other_row);
            let second_angle = angle_about(e, second_axis, b_other, product_other);
            if e.mem.u8(flag) == 0 {
                e.mem.set_f32(value, x87_quiet(first_angle));
                e.mem.set_u8(flag, 1);
            }
            let record = e.mem.u32(cursor.addr());
            let inverse = e.with_stack(0x10, |e, vector| {
                store_vec(e, vector.addr(), second_axis);
                angular_inverse(e, info, vector.addr(), record)
            });
            let bounds = [
                e.mem.u32(limits + 8 * motor_index),
                e.mem.u32(limits + 8 * motor_index + 4),
            ];
            let current = x87_quiet(e.mem.f32(value));
            let remaining = crate::native::to_float(f64::from(second_angle) - f64::from(current));
            let current = x87_quiet(e.mem.f32(value));
            let passed = crate::native::to_float(f64::from(current) - f64::from(first_angle));
            let block = [
                inverse.to_bits(),
                info,
                bounds[0],
                bounds[1],
                remaining.to_bits(),
                passed.to_bits(),
            ];
            let out = calc_motor_data(e, motor, block);
            commit_motor_record(e, info, cursor, record, out);
            if second_angle != e.mem.f32(value) {
                e.mem.set_f32(value, x87_quiet(second_angle));
            }
        }
    });
}

// Typed from 00d6e280
pub fn the_friction_atom_passes_a_block_or_appends_the_placeholder(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    cursor: Ptr,
    rows: Ptr,
    bodies: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    if e.mem.u8(atom + 2) != 0 && 0.0 < f64::from(e.mem.f32(atom + 4)) {
        let friction = x87_quiet(e.mem.f32(atom + 4));
        let body_vector = load_vec(e, bodies.addr() + 0x30);
        let row = (u32::from(e.mem.u8(atom + 3)) << 4).wrapping_add(rows.addr());
        let limits = e.mem.u32(info + 0x64);
        e.with_stack(0x30, |e, block| {
            let block_address = block.addr();
            store_vec(e, block_address, body_vector);
            let row_vector = load_vec(e, row);
            store_vec(e, block_address + 0x10, row_vector);
            e.mem.set_f32(block_address + 0x20, friction);
            e.mem.set_u32(block_address + 0x24, limits);
            typed_call!(FAMILY,0x00dc_f100, crate::havok::group_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_friction_build_jacobian(e, block.addr(), info, cursor.addr()));
        });
        return;
    }
    placeholder_record(e, cursor, 1);
}

// Typed from 00d6e300
pub fn the_length_record_holds_the_directions_arms_and_the_stretch(
    e: &mut Engine,
    block: Ptr,
    info: Ptr,
    cursor: Ptr,
) {
    let block = block.addr();
    let points = [
        load_vec(e, block),
        load_vec(e, block + 0x10),
        load_vec(e, block + 0x20),
        load_vec(e, block + 0x30),
    ];
    let offset = x87_quiet(e.mem.f32(block + 0x40));
    let scale = x87_quiet(e.mem.f32(block + 0x44));
    spring_record(e, info.addr(), cursor, points, offset, scale);
}

// Typed from 00d6ea70
pub fn the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries(
    e: &mut Engine,
    info: Ptr,
    atom: Ptr,
    cursor: Ptr,
) {
    let (info, atom) = (info.addr(), atom.addr());
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
    let scale = x87_quiet(e.mem.f32(atom + 0x20));
    let id = u32::from(e.mem.u16(atom + 0x12));
    let numerator = x87_quiet(e.mem.f32(info + 0x24));
    e.with_stack(0x80, |e, copy| {
        let copy = copy.addr();
        for word in 0..0x20 {
            let value = e.mem.u32(info + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        e.mem.set_f32(
            copy + 0x24,
            crate::native::to_float(f64::from(numerator) * f64::from(scale)),
        );
        let first = f64::from(x87_quiet(e.mem.f32(info + 0x40))) * f64::from(scale);
        e.mem.set_f32(copy + 0x40, crate::native::to_float(first));
        let second = f64::from(scale) * f64::from(x87_quiet(e.mem.f32(info + 0x44)));
        e.mem.set_f32(copy + 0x44, crate::native::to_float(second));
        let mut node = atom;
        loop {
            node = e.mem.u32(node + 0x14);
            if e.mem.u16(node) < 0x17 {
                break;
            }
        }
        let count = u32::from(e.mem.u16(node + 4));
        let skip = u32::from(e.mem.u16(node + 6));
        let stride = u32::from(e.mem.u8(node + 0xa));
        let targets = node.wrapping_add(0x30).wrapping_add(skip << 5);
        for entry in 0..count {
            let value = x87_quiet(e.mem.f32(node + 0x4c + 0x20 * entry));
            let atom_numerator = f64::from(x87_quiet(e.mem.f32(atom + 0x24)));
            let first_factor = f64::from(x87_quiet(e.mem.f32(info + 4)));
            let second_factor = f64::from(x87_quiet(e.mem.f32(info)));
            let divisor = f64::from(x87_quiet(e.mem.f32(atom + 0x20)));
            let quotient = crate::native::to_float(((atom_numerator * first_factor) * second_factor) / divisor);
            let sum = f64::from(quotient) + f64::from(value);
            let target = targets
                .wrapping_add(stride.wrapping_mul(entry))
                .wrapping_add(0x10);
            if f64::from(x87_quiet(e.mem.f32(target))) > sum {
                e.mem.set_f32(target, crate::native::to_float(sum));
            }
        }
        let next = e.mem.u32(atom + 0x14);
        if e.mem.u16(next) == 0x16 {
            let flag = (count & 0xff00) | 1;
            typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(next), Ptr::new(copy), flag.to_le_bytes()[0], cursor); words next, copy, flag, cursor);
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(next), id, Ptr::new(copy), cursor));
        }
    });
}

// Typed from 00d6ecb0
pub fn the_scaling_modifier_wraps_the_jacobian_between_two_vector_records(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    cursor: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    // The exe's locals in one block at its own offsets: the second body copy at `+0x30`, the
    // first at `+0xb0` and the info copy at `+0x130`.
    e.with_stack(0x1b0, |e, frame| {
        let frame = frame.addr();
        let (copy_b, copy_a, info_copy) = (frame + 0x30, frame + 0xb0, frame + 0x130);
        for word in 0..0x20 {
            let value = e.mem.u32(info + 4 * word);
            e.mem.set_u32(info_copy + 4 * word, value);
        }
        let first_scale = load_vec(e, atom + 0x20);
        let next = e.mem.u32(atom + 0x14);
        let second_scale = load_vec(e, atom + 0x30);
        let id = u32::from(e.mem.u16(atom + 0x12));
        let body_a = e.mem.u32(info + 0x30);
        typed_call!(FAMILY,0x00d7_1f90, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(e, Ptr::new(copy_a), Ptr::new(body_a))).cast::<()>();
        let body_b = e.mem.u32(info + 0x34);
        typed_call!(FAMILY,0x00d7_1f90, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(e, Ptr::new(copy_b), Ptr::new(body_b))).cast::<()>();
        let scaled_a = mul(load_vec(e, copy_a + 0x30), first_scale);
        store_vec(e, copy_a + 0x30, scaled_a);
        e.mem.set_u32(info_copy + 0x30, copy_a);
        let scaled_b = mul(load_vec(e, copy_b + 0x30), second_scale);
        store_vec(e, copy_b + 0x30, scaled_b);
        e.mem.set_u32(info_copy + 0x34, copy_b);
        typed_call!(FAMILY,0x00dc_ed90, crate::havok::sdk::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(e, copy_a + 0x30, copy_b + 0x30, cursor.addr()));
        if e.mem.u16(next) == 0x16 {
            let flag = (id & 0xffff_ff00) | 1;
            typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(next), Ptr::new(info_copy), flag.to_le_bytes()[0], cursor); words next, info_copy, flag, cursor);
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(next), id, Ptr::new(info_copy), cursor));
        }
        let body_a = e.mem.u32(info + 0x30);
        let body_b = e.mem.u32(info + 0x34);
        typed_call!(FAMILY,0x00dc_ed90, crate::havok::sdk::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(e, body_a + 0x30, body_b + 0x30, cursor.addr()));
    });
}

// Typed from 00d6edf0
pub fn build_jacobian_from_center_of_mass_changer_modifier(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    cursor: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    // One block for all of the exe's locals, at the exe's own offsets (the block start is the
    // stack pointer of the body): the id at `+0xc`, the scale vector at `+0x10`, `m2` at `+0x20`,
    // the turned vectors at `+0x50` and `+0x60`, `m1` at `+0x70`, a scratch matrix at `+0xa0`,
    // the scaled copies at `+0xd0` and `+0x110`, the products at `+0x100` and `+0x140`, the two
    // body copies at `+0x150` and `+0x1d0` and the info copy at `+0x250`.
    e.with_stack(0x2d0, |e, frame| {
        let frame = frame.addr();
        let (turned_a, turned_b) = (frame + 0x60, frame + 0x50);
        let (m1, m2, scratch) = (frame + 0x70, frame + 0x20, frame + 0xa0);
        let (scaled_1, scaled_2, scale) = (frame + 0xd0, frame + 0x110, frame + 0x10);
        let (product_1, product_2) = (frame + 0x140, frame + 0x100);
        let (copy_a, copy_b, info_copy) = (frame + 0x150, frame + 0x1d0, frame + 0x250);
        for word in 0..0x20 {
            let value = e.mem.u32(info + 4 * word);
            e.mem.set_u32(info_copy + 4 * word, value);
        }
        let id = u32::from(e.mem.u16(atom + 0x12));
        let next = e.mem.u32(atom + 0x14);
        let rotation_a = e.mem.u32(info + 0x38);
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(turned_a), Ptr::new(rotation_a), Ptr::new(atom + 0x20)));
        let rotation_b = e.mem.u32(info + 0x3c);
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(turned_b), Ptr::new(rotation_b), Ptr::new(atom + 0x30)));
        let body_a = e.mem.u32(info + 0x30);
        typed_call!(FAMILY,0x00d7_1f90, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(e, Ptr::new(copy_a), Ptr::new(body_a))).cast::<()>();
        let body_b = e.mem.u32(info + 0x34);
        typed_call!(FAMILY,0x00d7_1f90, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(e, Ptr::new(copy_b), Ptr::new(body_b))).cast::<()>();
        let position_a = add_lanes(load_vec(e, copy_a + 0x40), load_vec(e, turned_a));
        store_vec(e, copy_a + 0x40, position_a);
        let position_b = add_lanes(load_vec(e, copy_b + 0x40), load_vec(e, turned_b));
        e.mem.set_u32(info_copy + 0x34, copy_b);
        store_vec(e, copy_b + 0x40, position_b);
        e.mem.set_u32(info_copy + 0x30, copy_a);
        typed_call!(FAMILY,0x00cd_4cc0, crate::havok::sdk::hkmatrix3::hk_matrix3_set_cross_skew_symmetric(e, Ptr::new(m1), Ptr::new(turned_a)));
        typed_call!(FAMILY,0x00cd_4cc0, crate::havok::sdk::hkmatrix3::hk_matrix3_set_cross_skew_symmetric(e, Ptr::new(m2), Ptr::new(turned_b)));
        for (matrix, body_copy) in [(m1, copy_a), (m2, copy_b)] {
            for row in 0..3 {
                copy_vec(e, matrix + 0x10 * row, scratch + 0x10 * row);
            }
            typed_call!(FAMILY,0x00cd_5610, crate::havok::service_ops::hkmatrix3::hk_matrix3_set_mul_inverse(e, Ptr::new(matrix), Ptr::new(scratch), Ptr::new(body_copy + 0x50)));
        }
        let minus_one = e.global::<u32>(MINUS_ONE_FLOAT);
        for (matrix, scaled) in [(m1, scaled_1), (m2, scaled_2)] {
            for row in 0..3 {
                copy_vec(e, matrix + 0x10 * row, scaled + 0x10 * row);
            }
            store_bits(e, scale, [minus_one, 0, 0, 0]);
            typed_call!(FAMILY,0x00cd_4c70, crate::havok::sdk::hkmatrix3::columns_scaled_by_lane_zero_of_a_vector(e, Ptr::new(scaled), Ptr::new(scale)));
        }
        typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(product_1), Ptr::new(scaled_1), Ptr::new(copy_a + 0x20)));
        typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(product_2), Ptr::new(scaled_2), Ptr::new(copy_b + 0x20)));
        let linear_a = add_lanes(load_vec(e, copy_a + 0x10), load_vec(e, product_1));
        store_vec(e, copy_a + 0x10, linear_a);
        let linear_b = add_lanes(load_vec(e, copy_b + 0x10), load_vec(e, product_2));
        store_vec(e, copy_b + 0x10, linear_b);
        typed_call!(FAMILY,0x00dc_ee10, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk_set_center_of_mass_build_jacobian(e, scaled_1, scaled_2, cursor.addr()));
        if e.mem.u16(next) == 0x16 {
            let flag = (id & 0xffff_ff00) | 1;
            typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(next), Ptr::new(info_copy), flag.to_le_bytes()[0], cursor); words next, info_copy, flag, cursor);
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(next), id, Ptr::new(info_copy), cursor));
        }
        typed_call!(FAMILY,0x00dc_ee10, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk_set_center_of_mass_build_jacobian(e, m1, m2, cursor.addr()));
    });
}

// Typed from 00d6f0c0
pub fn build_jacobian_from_moving_surface_modifier(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    cursor: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    let velocity = load_vec(e, atom + 0x20);
    e.with_stack(0x80, |e, copy| {
        let copy = copy.addr();
        for word in 0..0x20 {
            let value = e.mem.u32(info + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        let node = e.mem.u32(atom + 0x14);
        let position = e.mem.u32(cursor.addr());
        e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
        let skip = u32::from(e.mem.u16(node + 6));
        let flag_byte = e.mem.u8(node + 0xa);
        let targets = skip.wrapping_shl(5).wrapping_add(0x30).wrapping_add(node);
        let identifier = e.mem.u32(info + 0x60);
        header_record(e, info, cursor, f32::from_bits(targets), flag_byte);
        let second_body = e.mem.u32(info + 0x6c) == 0;
        e.with_stack(0x80, |e, buffer| {
            let buffer_address = buffer.addr();
            let mut direction = velocity;
            if second_body {
                let body = e.mem.u32(info + 0x34);
                typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, buffer, Ptr::new(body)));
                e.mem.set_u32(info + 0x34, buffer_address);
                let mask = load_bits(e, SIGN_MASK_XYZ);
                direction = std::array::from_fn(|lane| {
                    f32::from_bits(velocity[lane].to_bits() ^ mask[lane])
                });
            } else {
                let body = e.mem.u32(info + 0x30);
                typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, buffer, Ptr::new(body)));
                e.mem.set_u32(info + 0x30, buffer_address);
            }
            let normal = load_vec(e, node + 0x40);
            let along = sum3(mul(normal, direction));
            let rest = sub(direction, mul([along; 4], normal));
            let negated = negate(e, rest);
            e.with_stack(0x10, |e, vector| {
                store_vec(e, vector.addr(), negated);
                typed_call!(FAMILY,0x00dc_edd0, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk_add_velocity_build_jacobian(e, vector.addr(), u32::from(second_body), cursor.addr()));
                let body_vector = load_vec(e, buffer_address + 0x10);
                let pushed = load_vec(e, vector.addr());
                store_vec(e, buffer_address + 0x10, add_lanes(body_vector, pushed));
                let flag = identifier & 0xffff_ff00;
                typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(node), Ptr::new(copy), flag.to_le_bytes()[0], cursor); words node, copy, flag, cursor);
                let pushed = load_vec(e, vector.addr());
                let opposite = negate(e, pushed);
                store_vec(e, vector.addr(), opposite);
                typed_call!(FAMILY,0x00dc_edd0, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk_add_velocity_build_jacobian(e, vector.addr(), u32::from(second_body), cursor.addr()));
            });
        });
    });
}

// Typed from 00d6f2b0
pub fn both_header_records_hold_the_ids_the_value_and_the_flag(
    e: &mut Engine,
    info: Ptr,
    cursor: Ptr,
    value: f32,
    flag: u8,
) {
    header_record(e, info.addr(), cursor, value, flag);
}

// Typed from 00d6f300
pub fn build_jacobian_from_lin_motor_atom(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    first: Ptr,
    second: Ptr,
    cursor: Ptr,
) {
    let (atom, info) = (atom.addr(), info.addr());
    let (first, second) = (first.addr(), second.addr());
    let limits = e.mem.u32(info + 0x64);
    let flag = limits.wrapping_add(e.mem.u16(atom + 4) as i16 as i32 as u32);
    let value = limits.wrapping_add(e.mem.u16(atom + 6) as i16 as i32 as u32);
    let motor = e.mem.u32(atom + 0xc);
    if e.mem.u8(atom + 2) == 0 || motor == 0 {
        placeholder_record(e, cursor, 1);
        return;
    }
    if e.mem.u8(flag) == 0 {
        let target = x87_quiet(e.mem.f32(atom + 8));
        e.mem.set_f32(value, target);
    }
    let record = e.mem.u32(cursor.addr());
    let axis_row = u32::from(e.mem.u8(atom + 3)) << 4;
    e.with_stack(0x18, |e, block| {
        let block_address = block.addr();
        // The block's words 2 and 3 are zero before the call; the exe leaves the others unset.
        e.mem.set_u32(block_address + 8, 0);
        e.mem.set_u32(block_address + 0xc, 0);
        typed_call!(FAMILY,0x00dd_0260, crate::havok::vector_ops::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_begin_jacobian(e, Ptr::new(second + axis_row), Ptr::new(first + 0x30), Ptr::new(info), Ptr::new(record), block));
        e.mem.set_u32(block_address + 4, info);
        let target = x87_quiet(e.mem.f32(atom + 8));
        let current = x87_quiet(e.mem.f32(value));
        let remaining = crate::native::to_float(f64::from(target) - f64::from(current));
        let bounds = [e.mem.u32(limits), e.mem.u32(limits + 4)];
        e.mem.set_u32(block_address + 8, bounds[0]);
        e.mem.set_f32(block_address + 0x10, remaining);
        let current = x87_quiet(e.mem.f32(value));
        e.mem.set_u32(block_address + 0xc, bounds[1]);
        let relative = sub(load_vec(e, first + 0x30), load_vec(e, second + 0x30));
        let axis = load_vec(e, second + axis_row);
        let along = sum3(mul(relative, axis));
        let passed = crate::native::to_float(f64::from(current) - f64::from(along));
        e.mem.set_f32(block_address + 0x14, passed);
        e.with_stack(0x18, |e, out| {
            typed_call!(FAMILY,0x00dc_fff0, crate::havok::sdk::hkpmotorbuildjacobian::hk_calc_motor_data(e, Ptr::new(motor), block, out));
            typed_call!(FAMILY,0x00dd_03c0, crate::havok::sdk::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_commit_jacobian(e, out, Ptr::new(info), Ptr::new(record), cursor));
        });
    });
    let now = e.mem.f32(value);
    let wanted = e.mem.f32(atom + 8);
    if wanted != now || e.mem.u8(flag) == 0 {
        e.mem.set_f32(value, x87_quiet(wanted));
        e.mem.set_u8(flag, 1);
    }
}

// Typed from 00d71f90
pub fn the_body_copy_leaves_the_flag_bytes_and_quiets_the_float(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    let byte = e.mem.u8(from);
    e.mem.set_u8(to, byte);
    let word = e.mem.u32(from + 4);
    e.mem.set_u32(to + 4, word);
    let value = x87_quiet(e.mem.f32(from + 8));
    e.mem.set_f32(to + 8, value);
    for offset in (0x10..0x50).step_by(4) {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0x50, 0x60, 0x70] {
        copy_vec(e, from + offset, to + offset);
    }
    this
}
