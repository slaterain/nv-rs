use engine_core::prelude::*;
const HEADER_ADDEND: u32 = 0x010c_9300;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}
fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
fn load(e: &Engine, address: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] * b[lane])
}
fn negated(e: &Engine, vector: Lanes) -> Lanes {
    let mask = [0, 1, 2, 3].map(|lane| e.mem.u32(NEGATION_MASK + 4 * lane));
    [0, 1, 2, 3].map(|lane| f32::from_bits(vector[lane].to_bits() ^ mask[lane]))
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
fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}
fn store(e: &mut Engine, address: u32, lanes: Lanes) {
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
type Lanes = [f32; 4];
const NEGATION_MASK: u32 = 0x010c_44d0;
fn splat(a: Lanes, lane: usize) -> Lanes {
    [a[lane]; 4]
}
fn finish_header(e: &mut Engine, record: u32, tag: u8) {
    let addend = e.mem.f64(HEADER_ADDEND);
    let first = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first));
    e.mem.set_u8(record, tag);
}
fn store_quotient(e: &mut Engine, record: u32, numerator: f32, divisor: f32) {
    e.mem.set_f32(
        record + 0x1c,
        rounded(f64::from(numerator) / f64::from(divisor)),
    );
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] - b[lane])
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
fn shuffle(a: Lanes, b: Lanes, control: u8) -> Lanes {
    let pick = |source: Lanes, shift: u8| source[usize::from((control >> shift) & 3)];
    [pick(a, 0), pick(a, 2), pick(b, 4), pick(b, 6)]
}
// Typed from 00dcee80
pub fn the_one_row_angular_record_negates_the_axis_for_the_second_body(
    e: &mut Engine,
    block: u32,
    info: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let axis = load(e, block + 0x10);
    let opposite = negated(e, axis);
    let bodies = bodies_of(e, info);
    let tau = x87_float(e, info + 0x24);
    let first = rotate(e, bodies[0], axis);
    store(e, record, first);
    let second = rotate(e, bodies[1], opposite);
    store(e, record + 0x10, second);
    let first = load(e, record);
    let terms = add_lanes(
        mul(mul(first, first), load(e, bodies[0] + 0x30)),
        mul(mul(second, second), load(e, bodies[1] + 0x30)),
    );
    let sum = lane_sum(terms);
    let addend = e.mem.f64(HEADER_ADDEND);
    let denominator = rounded(f64::from(sum) + addend);
    e.mem.set_f32(
        record + 0xc,
        rounded(round_result(
            f64::from(tau) / f64::from(x87_quiet(denominator)),
        )),
    );
    let stored = store_float(round_result(
        round_result(
            round_result(x87_load32(e.mem.u32(block + 0x24)) * x87_m32(e.mem.u32(block + 4)))
                + round_result(x87_load32(e.mem.u32(block)) * x87_m32(e.mem.u32(block + 0x20))),
        ) + round_result(x87_load32(e.mem.u32(block + 0x28)) * x87_m32(e.mem.u32(block + 8))),
    ));
    let negative = -x87_load32(stored);
    e.mem.set_f32(
        record + 0x1c,
        f32::from_bits(store_float(round_result(
            negative * x87_m32(e.mem.u32(info + 0x20)),
        ))),
    );
    e.mem.set_u32(cursor, record + 0x20);
    let first_word = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first_word));
    e.mem.set_u8(record, 0xc);
}

// Typed from 00dcf280
pub fn hk1d_linear_bilateral_constraint_build_jacobian(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, numerator, total);
    let self_difference = mul(sub(anchor, anchor), axis);
    let dot = lane_sum(self_difference);
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let difference = mul(sub(load(e, atoms + 0x10), anchor), axis);
    let dot = lane_sum(difference);
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(factor) * f64::from(dot)));
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x30);
    finish_header(e, record, 5);
}
fn round_result(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
