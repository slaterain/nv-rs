use super::{add_lanes, load_bits, load_vec, mul, shufps, splat, store_bits, store_vec, zip_with};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;

fn rows_times(v: Vec4, first: Vec4, second: Vec4, third: Vec4) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(v[1]), second), mul(splat(v[0]), first)),
        mul(splat(v[2]), third),
    )
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
// Typed from 00df5d20
pub fn apply_impulse_moves_both_records_and_clears_the_fourth_lanes(
    e: &mut Engine,
    info: u32,
    vector: u32,
    first: u32,
    second: u32,
) {
    let rotation = [
        load_vec(e, info + 0x100),
        load_vec(e, info + 0x110),
        load_vec(e, info + 0x120),
    ];
    let v = load_vec(e, vector);
    let world = rows_times(v, rotation[0], rotation[1], rotation[2]);
    let first_scale = load_vec(e, info + 0x60)[3];
    let moved = add_lanes(mul(splat(first_scale), world), load_vec(e, first));
    store_vec(e, first, moved);
    let second_scale = load_vec(e, info + 0xe0)[3];
    let moved = sub(load_vec(e, second), mul(splat(second_scale), world));
    store_vec(e, second, moved);
    let v = load_vec(e, vector);
    let rows = [
        load_vec(e, info + 0x30),
        load_vec(e, info + 0x40),
        load_vec(e, info + 0x50),
    ];
    let angular = rows_times(v, rows[0], rows[1], rows[2]);
    let moved = add_lanes(angular, load_vec(e, first + 0x10));
    store_vec(e, first + 0x10, moved);
    let v = load_vec(e, vector);
    let rows = [
        load_vec(e, info + 0xb0),
        load_vec(e, info + 0xc0),
        load_vec(e, info + 0xd0),
    ];
    let angular = rows_times(v, rows[0], rows[1], rows[2]);
    let moved = sub(load_vec(e, second + 0x10), angular);
    store_vec(e, second + 0x10, moved);
    let mask = load_bits(e, KEEP_XYZ_MASK);
    for address in [first + 0x10, second + 0x10, first, second] {
        let bits = load_bits(e, address);
        let kept: [u32; 4] = std::array::from_fn(|lane| bits[lane] & mask[lane]);
        store_bits(e, address, kept);
    }
}

// Typed from 00df5e80
pub fn hk_simple_constraint_util_get_point_velocity(
    e: &mut Engine,
    info: u32,
    first: u32,
    second: u32,
    out: u32,
) {
    let difference = sub(load_vec(e, first), load_vec(e, second));
    let m0 = load_vec(e, info + 0x100);
    let m1 = load_vec(e, info + 0x110);
    let m2 = load_vec(e, info + 0x120);
    let low = unpcklps(m0, m1);
    let high = unpckhps(m0, m1);
    let transposed0 = movlhps(low, m2);
    let transposed1 = shufps(movhlps(transposed0, low), m2, 0xd4);
    let transposed2 = shufps(high, m2, 0xe4);
    let angular_first = load_vec(e, first + 0x10);
    let angular_second = load_vec(e, second + 0x10);
    let rows_first = [
        load_vec(e, info),
        load_vec(e, info + 0x10),
        load_vec(e, info + 0x20),
    ];
    let rows_second = [
        load_vec(e, info + 0x80),
        load_vec(e, info + 0x90),
        load_vec(e, info + 0xa0),
    ];
    let turned_first = rows_times(angular_first, rows_first[0], rows_first[1], rows_first[2]);
    let turned_second = rows_times(
        angular_second,
        rows_second[0],
        rows_second[1],
        rows_second[2],
    );
    let angular = sub(turned_first, turned_second);
    let linear = rows_times(difference, transposed0, transposed1, transposed2);
    store_vec(e, out, add_lanes(angular, linear));
}
