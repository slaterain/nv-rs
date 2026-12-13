use engine_core::prelude::*;
const EPSILON: u32 = 0x010c_9300;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn shuffle(first: Lanes, second: Lanes, imm: u8) -> Lanes {
    let pick = |shift: u8| usize::from((imm >> shift) & 3);
    [
        first[pick(0)],
        first[pick(2)],
        second[pick(4)],
        second[pick(6)],
    ]
}
fn store(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn through_rows(e: &Engine, body: u32, vector: Lanes) -> Lanes {
    let by_y = mul(splat(vector, 1), load(e, body + 0x60));
    let by_x = mul(splat(vector, 0), load(e, body + 0x50));
    let by_z = mul(splat(vector, 2), load(e, body + 0x70));
    add_lanes(add_lanes(by_y, by_x), by_z)
}
type Lanes = [f32; 4];
fn splat(lanes: Lanes, lane: usize) -> Lanes {
    [lanes[lane]; 4]
}
// Typed from 00dd0260
pub fn hk1d_linear_velocity_motor_begin_jacobian(
    e: &mut Engine,
    direction: Ptr,
    point: Ptr,
    info: Ptr,
    jacobian: Ptr,
    result: Ptr,
) {
    let jacobian = jacobian.addr();
    let body_a = e.mem.u32(info.addr() + 0x30);
    let body_b = e.mem.u32(info.addr() + 0x34);
    for word in 0..4u32 {
        let value = e.mem.u32(direction.addr() + 4 * word);
        e.mem.set_u32(jacobian + 4 * word, value);
    }
    let axis = load(e, direction.addr());
    let world = load(e, point.addr());
    let from_a = sub(world, load(e, body_a + 0x40));
    let from_b = sub(world, load(e, body_b + 0x40));
    let axis_zxy = shuffle(axis, axis, 0xd2);
    let axis_yzx = shuffle(axis, axis, 0xc9);
    let cross_a = sub(
        mul(shuffle(from_a, from_a, 0xc9), axis_zxy),
        mul(shuffle(from_a, from_a, 0xd2), axis_yzx),
    );
    let cross_b = sub(
        mul(shuffle(from_b, from_b, 0xd2), axis_yzx),
        mul(shuffle(from_b, from_b, 0xc9), axis_zxy),
    );
    let rotated_a = through_rows(e, body_a, cross_a);
    store(e, jacobian + 0x10, rotated_a);
    let rotated_b = through_rows(e, body_b, cross_b);
    store(e, jacobian + 0x20, rotated_b);
    let weight_a = load(e, body_a + 0x30);
    let weight_b = load(e, body_b + 0x30);
    let weighted = add_lanes(
        mul(mul(rotated_a, rotated_a), weight_a),
        mul(mul(rotated_b, rotated_b), weight_b),
    );
    let combined = [
        weighted[0],
        weighted[1],
        weighted[2],
        weight_a[3] + weight_b[3],
    ];
    let pairs = add_lanes(shuffle(combined, combined, 0x4e), combined);
    let total = add_lanes(shuffle(pairs, pairs, 0xb1), pairs)[0];
    let epsilon: f64 = e.global(EPSILON);
    let value = crate::native::to_float(f64::from(total) + epsilon);
    e.mem.set_f32(jacobian + 0x2c, value);
    let inverse = crate::native::to_float(1.0 / f64::from(value));
    e.mem.set_f32(jacobian + 0x1c, inverse);
    e.mem.set_f32(result.addr(), inverse);
}
