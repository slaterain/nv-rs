use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AXES: u32 = 0x0126_8370;
const HEADER_ADDEND: u32 = 0x010c_9300;
const ONES: u32 = 0x010e_c7f0;
const X87_SQRT: u32 = 0x00ec_6040;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}
fn cross(a: Lanes, b: Lanes) -> Lanes {
    sub(
        mul(shuffle(a, a, 0xc9), shuffle(b, b, 0xd2)),
        mul(shuffle(a, a, 0xd2), shuffle(b, b, 0xc9)),
    )
}
fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
fn load(e: &Engine, address: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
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
fn mul(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] * b[lane])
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
fn store_quotient(e: &mut Engine, record: u32, numerator: f32, divisor: f32) {
    e.mem.set_f32(
        record + 0x1c,
        rounded(f64::from(numerator) / f64::from(divisor)),
    );
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] - b[lane])
}
fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
type Lanes = [f32; 4];
fn shuffle(a: Lanes, b: Lanes, control: u8) -> Lanes {
    let pick = |source: Lanes, shift: u8| source[usize::from((control >> shift) & 3)];
    [pick(a, 0), pick(a, 2), pick(b, 4), pick(b, 6)]
}
fn splat(a: Lanes, lane: usize) -> Lanes {
    [a[lane]; 4]
}
// Typed from 00dcfc00
pub fn hk_stabilized_ball_socket_constraint_build_jacobian_no_schema(
    e: &mut Engine,
    first: u32,
    second: u32,
    scale: f32,
    data: u32,
    record: u32,
) {
    let bodies = bodies_of(e, data);
    typed_call!(FAMILY,0x00d6_c970, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass(e, Ptr::new(first), Ptr::new(second), Ptr::new(data), Ptr::new(record)));
    let w = [0x0c, 0x3c, 0x6c].map(|offset| x87_float(e, record + offset));
    let limit = rounded(f64::from(x87_float(e, data + 0x20)) * f64::from(scale));
    let squares = [w[0] * w[0], w[1] * w[1], w[2] * w[2]];
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    if !(limit)
        .partial_cmp(&(length))
        .is_some_and(|order| order.is_lt())
    {
        return;
    }
    let mut root = rounded(f64::from(limit) / f64::from(length));
    for _ in 0..2 {
        root = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(root)]).f64());
    }
    let ones = load(e, ONES);
    let weight = [root; 4];
    let remaining = sub(ones, weight);
    let first_position = add_lanes(
        mul(remaining, load(e, bodies[0] + 0x40)),
        mul(load(e, first), weight),
    );
    let second_position = add_lanes(
        mul(remaining, load(e, bodies[1] + 0x40)),
        mul(load(e, second), weight),
    );
    let difference = sub(second_position, first_position);
    let addend = e.mem.f64(HEADER_ADDEND);
    for index in 0..3u32 {
        let axis = load(e, AXES + 0x10 * index);
        let numerator = x87_float(e, data + 0x24);
        let factor = x87_float(e, data + 0x20);
        let part = record + 0x30 * index;
        store(e, part, axis);
        let first_offset = sub(first_position, load(e, bodies[0] + 0x40));
        let second_offset = sub(second_position, load(e, bodies[1] + 0x40));
        let first_arm = rotate(e, bodies[0], cross(first_offset, axis));
        let second_arm = rotate(e, bodies[1], cross(axis, second_offset));
        store(e, part + 0x10, first_arm);
        store(e, part + 0x20, second_arm);
        let sum = mass_term(e, bodies[0], bodies[1], first_arm, second_arm);
        let total = rounded(f64::from(sum) + addend);
        e.mem.set_f32(part + 0x2c, total);
        store_quotient(e, part, numerator, total);
        let dot = lane_sum(mul(difference, axis));
        e.mem
            .set_f32(part + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    }
    for (index, offset) in [0x0cu32, 0x3c, 0x6c].into_iter().enumerate() {
        e.mem.set_f32(
            record + offset,
            rounded(f64::from(w[index]) * f64::from(root)),
        );
    }
}
