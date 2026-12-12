use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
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
const AXIS_TABLE: u32 = 0x0126_8370;
const EPSILON: u32 = 0x010c_9300;
const SMALL_FLOAT: u32 = 0x0104_da4c;
fn add_epsilon(e: &mut Engine, record: u32) {
    let epsilon: f64 = e.global(EPSILON);
    let old = x87_quiet(e.mem.f32(record));
    e.mem
        .set_f32(record, crate::native::to_float(f64::from(old) + epsilon));
}
fn body_rows(e: &Engine, body: u32) -> [Vec4; 3] {
    [
        load_vec(e, body + 0x50),
        load_vec(e, body + 0x60),
        load_vec(e, body + 0x70),
    ]
}
fn negate(e: &Engine, v: Vec4) -> Vec4 {
    let mask = load_bits(e, SIGN_MASK);
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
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
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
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
const SIGN_MASK: u32 = 0x010c_44d0;
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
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
// Typed from 00d6e6b0
pub fn the_length_record_of_three_blocks_matches_the_one_block_form(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    info: Ptr,
    third: Ptr,
    cursor: Ptr,
) {
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    let offset = x87_quiet(e.mem.f32(first + 0x30));
    let points = [
        load_vec(e, second + 0x30),
        load_vec(e, third + 0x30),
        load_vec(e, first + 0x10),
        load_vec(e, first + 0x20),
    ];
    let scale = x87_quiet(e.mem.f32(first + 0x34));
    spring_record(e, info.addr(), cursor, points, offset, scale);
}

// Typed from 00d6ea30
pub fn both_header_records_hold_the_ids_the_value_and_the_flag(
    e: &mut Engine,
    info: Ptr,
    cursor: Ptr,
    value: f32,
    flag: u8,
) {
    header_record(e, info.addr(), cursor, value, flag);
}
