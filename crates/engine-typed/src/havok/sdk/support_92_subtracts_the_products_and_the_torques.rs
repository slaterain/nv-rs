use engine_core::prelude::*;
fn cross(a: Lanes, b: Lanes) -> Lanes {
    sub(mul(yzx(a), zxy(b)), mul(zxy(a), yzx(b)))
}
fn lanes(e: &Engine, at: u32) -> Lanes {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn matrix_rows(e: &Engine, body: u32) -> [Lanes; 3] {
    let matrix = e.mem.u32(body.wrapping_add(0x50));
    [0u32, 0x10, 0x20].map(|offset| lanes(e, matrix.wrapping_add(offset)))
}
fn store_lanes(e: &mut Engine, at: u32, value: Lanes) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(u32::try_from(lane).expect("index fits in a game word") * 4),
            word.to_bits(),
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] - b[lane])
}
fn times_matrix(vector: Lanes, rows: [Lanes; 3]) -> Lanes {
    let by_y = mul(splat(vector, 1), rows[1]);
    let by_x = mul(splat(vector, 0), rows[0]);
    let by_z = mul(splat(vector, 2), rows[2]);
    add(add(by_y, by_x), by_z)
}
type Lanes = [f32; 4];
fn add(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] * b[lane])
}
fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}
fn yzx(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
// Typed from 00d22160
pub fn subtracts_the_products_and_the_torques(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    body_a: Ptr,
    pair_a: Ptr,
    body_b: Ptr,
    pair_b: Ptr,
) {
    let base = this.addr();
    let p = lanes(e, base + 0x20);
    let rows_a = matrix_rows(e, body_a.addr());
    let r1 = times_matrix(p, rows_a);
    let q = lanes(e, base + 0x30);
    let rows_b = matrix_rows(e, body_b.addr());
    let moved_a = sub(lanes(e, body_a.addr()), r1);
    store_lanes(e, body_a.addr(), moved_a);
    let r2 = times_matrix(q, rows_b);
    let moved_b = sub(lanes(e, body_b.addr()), r2);
    store_lanes(e, body_b.addr(), moved_b);
    let first_arm = lanes(e, pair_a.addr() + 0x10);
    let second_arm = lanes(e, pair_b.addr() + 0x10);
    let torque_a = cross(r1, first_arm);
    let torque_b = cross(r2, second_arm);
    let value_a = sub(lanes(e, pair_a.addr()), torque_a);
    store_lanes(e, pair_a.addr(), value_a);
    let value_b = sub(lanes(e, pair_b.addr()), torque_b);
    store_lanes(e, pair_b.addr(), value_b);
}

// Typed from 00d22260
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn adds_the_torques_and_leaves_the_bodies(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    body_a: Ptr,
    pair_a: Ptr,
    body_b: Ptr,
    pair_b: Ptr,
) {
    let base = this.addr();
    let p = lanes(e, base + 0x20);
    let rows_a = matrix_rows(e, body_a.addr());
    let rows_b = matrix_rows(e, body_b.addr());
    let r1 = times_matrix(p, rows_a);
    let q = lanes(e, base + 0x30);
    let r2 = times_matrix(q, rows_b);
    let first_arm = lanes(e, pair_a.addr() + 0x10);
    let second_arm = lanes(e, pair_b.addr() + 0x10);
    let torque_a = cross(r1, first_arm);
    let torque_b = cross(r2, second_arm);
    let value_a = add(torque_a, lanes(e, pair_a.addr()));
    store_lanes(e, pair_a.addr(), value_a);
    let value_b = add(torque_b, lanes(e, pair_b.addr()));
    store_lanes(e, pair_b.addr(), value_b);
}
