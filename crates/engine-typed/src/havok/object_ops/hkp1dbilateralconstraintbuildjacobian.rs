use engine_core::prelude::*;
const HEADER_ADDEND: u32 = 0x010c_9300;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}
fn finish_header(e: &mut Engine, record: u32, tag: u8) {
    let addend = e.mem.f64(HEADER_ADDEND);
    let first = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first));
    e.mem.set_u8(record, tag);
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
// Typed from 00dcefb0
pub fn hk1d_angular_friction_build_jacobian(e: &mut Engine, block: u32, info: u32, cursor: u32) {
    let axes = e.mem.u32(block);
    let pairs = e.mem.u32(block + 4);
    let mut record = e.mem.u32(cursor);
    let mut remaining = (e.mem.u32(block + 0xc) as i32).wrapping_sub(1);
    if remaining < 0 {
        e.mem.set_u32(cursor, record);
        return;
    }
    let addend = e.mem.f64(HEADER_ADDEND);
    let (mut axis_at, mut pair_at) = (axes, pairs + 4);
    loop {
        let axis = load(e, axis_at);
        let opposite = negated(e, axis);
        let bodies = bodies_of(e, info);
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
        let denominator = rounded(f64::from(sum) + addend);
        let this_record = record;
        record += 0x30;
        axis_at += 0x10;
        remaining -= 1;
        e.mem.set_f32(
            this_record + 0xc,
            rounded(1.0 / f64::from(x87_quiet(denominator))),
        );
        let pair_second = f64::from(x87_float(e, pair_at));
        pair_at += 8;
        e.mem.set_f32(
            this_record + 0x1c,
            rounded(pair_second * f64::from(x87_float(e, info + 8))),
        );
        e.mem.set_f32(
            this_record + 0x20,
            rounded(f64::from(x87_float(e, info + 4)) * f64::from(x87_float(e, block + 8))),
        );
        finish_header(e, this_record, 0xe);
        if remaining < 0 {
            break;
        }
    }
    e.mem.set_u32(cursor, record);
}
