use engine_core::prelude::*;
fn finish_header(e: &mut Engine, record: u32, tag: u8) {
    let addend = e.mem.f64(HEADER_ADDEND);
    let first = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first));
    e.mem.set_u8(record, tag);
}
fn load(e: &Engine, address: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
}
fn store(e: &mut Engine, address: u32, lanes: Lanes) {
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
const HEADER_ADDEND: u32 = 0x010c_9300;
type Lanes = [f32; 4];
fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}
fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
fn write_scaled_record(e: &mut Engine, atoms: u32, data: u32, record: u32, scale: f32) {
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let axis = load(e, atoms + 0x20);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, numerator, total);
    let product = f64::from(x87_float(e, data + 0x20)) * f64::from(scale);
    e.mem.set_f32(record + 0xc, rounded(product));
}
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}
fn store_quotient(e: &mut Engine, record: u32, numerator: f32, divisor: f32) {
    e.mem.set_f32(
        record + 0x1c,
        rounded(f64::from(numerator) / f64::from(divisor)),
    );
}
fn write_arms(
    e: &mut Engine,
    record: u32,
    axis: Lanes,
    anchors: [Lanes; 2],
    bodies: [u32; 2],
) -> f32 {
    store(e, record, axis);
    let first_offset = sub(anchors[0], load(e, bodies[0] + 0x40));
    let second_offset = sub(anchors[1], load(e, bodies[1] + 0x40));
    let first_arm = rotate(e, bodies[0], cross(first_offset, axis));
    let second_arm = rotate(e, bodies[1], cross(axis, second_offset));
    store(e, record + 0x10, first_arm);
    store(e, record + 0x20, second_arm);
    let sum = mass_term(e, bodies[0], bodies[1], first_arm, second_arm);
    let addend = e.mem.f64(HEADER_ADDEND);
    let total = rounded(f64::from(sum) + addend);
    e.mem.set_f32(record + 0x2c, total);
    total
}
fn cross(a: Lanes, b: Lanes) -> Lanes {
    sub(
        mul(shuffle(a, a, 0xc9), shuffle(b, b, 0xd2)),
        mul(shuffle(a, a, 0xd2), shuffle(b, b, 0xc9)),
    )
}
fn mass_term(e: &Engine, body_a: u32, body_b: u32, first: Lanes, second: Lanes) -> f32 {
    let mass_a = load(e, body_a + 0x30);
    let mass_b = load(e, body_b + 0x30);
    let weighted = add_lanes(
        mul(mul(first, first), mass_a),
        mul(mul(second, second), mass_b),
    );
    let masses = add_lanes(mass_a, mass_b);
    let high = [weighted[2], masses[2], weighted[3], masses[3]];
    let gathered = shuffle(weighted, high, 0xc4);
    let folded = add_lanes(shuffle(gathered, gathered, 0x4e), gathered);
    add_lanes(shuffle(folded, folded, 0xb1), folded)[0]
}
fn rotate(e: &Engine, body: u32, vector: Lanes) -> Lanes {
    let rows = [0x50, 0x60, 0x70].map(|offset| load(e, body + offset));
    add_lanes(
        add_lanes(
            mul(splat(vector, 1), rows[1]),
            mul(splat(vector, 0), rows[0]),
        ),
        mul(splat(vector, 2), rows[2]),
    )
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] - b[lane])
}
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] * b[lane])
}
fn shuffle(a: Lanes, b: Lanes, control: u8) -> Lanes {
    let pick = |source: Lanes, shift: u8| source[usize::from((control >> shift) & 3)];
    [pick(a, 0), pick(a, 2), pick(b, 4), pick(b, 6)]
}
fn splat(a: Lanes, lane: usize) -> Lanes {
    [a[lane]; 4]
}
fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
// Typed from 00dcedd0
pub fn hk_add_velocity_build_jacobian(e: &mut Engine, vector: u32, value: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let lanes = load(e, vector);
    store(e, record, lanes);
    e.mem.set_u32(record + 0x10, value);
    finish_header(e, record, 0x1a);
    e.mem.set_u32(cursor, record + 0x20);
}

// Typed from 00dcee10
pub fn hk_set_center_of_mass_build_jacobian(e: &mut Engine, first: u32, second: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    for row in 0..3 {
        let lanes = load(e, first + 0x10 * row);
        store(e, record + 0x10 * row, lanes);
    }
    for row in 0..3 {
        let lanes = load(e, second + 0x10 * row);
        store(e, record + 0x30 + 0x10 * row, lanes);
    }
    finish_header(e, record, 0x1b);
    e.mem.set_u32(cursor, record + 0x60);
}

// Typed from 00dcf460
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    record: u32,
    scale: f32,
) {
    write_scaled_record(e, atoms, data, record, scale);
}

// Typed from 00dcf5b0
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
    scale: f32,
) {
    let record = e.mem.u32(cursor);
    write_scaled_record(e, atoms, data, record, scale);
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x30);
    finish_header(e, record, 5);
}

// Typed from 00dcf720
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    record: u32,
    scale: f32,
) {
    write_scaled_record(e, atoms, data, record, scale);
}

// Typed from 00dcf880
pub fn hk1d_linear_bilateral_constraint_user_tau_build_jacobian(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let first_anchor = load(e, atoms);
    let second_anchor = load(e, atoms + 0x10);
    let total = write_arms(e, record, axis, [first_anchor, second_anchor], bodies);
    store_quotient(e, record, 1.0, total);
    let dot = lane_sum(mul(sub(second_anchor, first_anchor), axis));
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let record = e.mem.u32(cursor);
    e.mem
        .set_u32(record + 0x30, x87_quiet_bits(e.mem.u32(atoms + 0x30)));
    e.mem
        .set_u32(record + 0x34, x87_quiet_bits(e.mem.u32(atoms + 0x34)));
    e.mem.set_u32(cursor, record + 0x40);
    finish_header(e, record, 7);
}

// Typed from 00dcfa30
pub fn hk1d_linear_limit_build_jacobian(e: &mut Engine, atoms: u32, data: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let first_anchor = load(e, atoms);
    let second_anchor = load(e, atoms + 0x10);
    let total = write_arms(e, record, axis, [first_anchor, second_anchor], bodies);
    store_quotient(e, record, numerator, total);
    let dot = lane_sum(mul(sub(second_anchor, first_anchor), axis));
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let negated = -x87_float(e, data + 0x20);
    let first = x87_float(e, atoms + 0x30);
    let second = x87_float(e, atoms + 0x34);
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x40);
    e.mem.set_f32(
        record + 0x30,
        rounded(f64::from(first) * f64::from(negated)),
    );
    e.mem.set_f32(
        record + 0x34,
        rounded(f64::from(negated) * f64::from(second)),
    );
    finish_header(e, record, 8);
}
