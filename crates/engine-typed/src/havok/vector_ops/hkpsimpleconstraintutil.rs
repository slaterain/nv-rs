use super::{add_lanes, load_vec, mul, shufps, splat, store_vec, sum3, zip_with};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const DETERMINANT_FLOOR: u32 = 0x010d_a2b8;
const DIAGONAL_LIMIT: u32 = 0x010d_a2b0;
const MASS_FLOOR: u32 = 0x010d_a2bc;
const MINOR_FLOOR: u32 = 0x010d_a2a0;
const MINOR_LIMIT: u32 = 0x010d_a2a8;

fn cross(a: Vec4, b: Vec4) -> Vec4 {
    let plus = mul(shufps(a, a, 0xc9), shufps(b, b, 0xd2));
    let minus = mul(shufps(a, a, 0xd2), shufps(b, b, 0xc9));
    sub(plus, minus)
}

fn rows_times(v: Vec4, first: Vec4, second: Vec4, third: Vec4) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(v[1]), second), mul(splat(v[0]), first)),
        mul(splat(v[2]), third),
    )
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const ONES: u32 = 0x010c_7170;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

// Typed from 00df5950
pub fn hk_simple_constraint_util_init_info(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    rotation: u32,
    info: u32,
) {
    let sum = crate::native::to_float(
        f64::from(x87_quiet(e.mem.f32(body_a + 0x4c))) + f64::from(e.mem.f32(body_b + 0x4c)),
    );
    for row in 0..3 {
        store_vec(e, info + 0x130 + 0x10 * row, [0.0; 4]);
    }
    for diagonal in [0x130, 0x144, 0x158] {
        e.mem.set_f32(info + diagonal, sum);
    }
    for row in 0..3 {
        copy_vec(e, rotation + 0x10 * row, info + 0x100 + 0x10 * row);
    }
    let mass_floor = x87_quiet(e.mem.f32(MASS_FLOOR));
    let mut body = body_a;
    for base in [info, info + 0x80] {
        let position = load_vec(e, body);
        for row in 0..3 {
            let direction = load_vec(e, rotation + 0x10 * row);
            store_vec(e, base + 0x10 * row, cross(position, direction));
        }
        let tensor = [
            load_vec(e, body + 0x10),
            load_vec(e, body + 0x20),
            load_vec(e, body + 0x30),
        ];
        for row in (0..3).rev() {
            let cross_row = load_vec(e, base + 0x10 * row);
            let product = rows_times(cross_row, tensor[0], tensor[1], tensor[2]);
            store_vec(e, base + 0x30 + 0x10 * row, product);
        }
        // The cross rows are transposed through the x87 (three swaps of lanes).
        for (first, second) in [(0x10, 0x04), (0x20, 0x08), (0x24, 0x18)] {
            let kept = x87_quiet_bits(e.mem.u32(base + first));
            let moved = x87_quiet_bits(e.mem.u32(base + second));
            e.mem.set_u32(base + first, moved);
            e.mem.set_u32(base + second, kept);
        }
        let transposed = [
            load_vec(e, base),
            load_vec(e, base + 0x10),
            load_vec(e, base + 0x20),
        ];
        let mut products = [[0.0f32; 4]; 3];
        for row in (0..3).rev() {
            let tensor_row = load_vec(e, base + 0x30 + 0x10 * row);
            products[row as usize] = add_lanes(
                add_lanes(
                    mul(splat(tensor_row[0]), transposed[0]),
                    mul(splat(tensor_row[1]), transposed[1]),
                ),
                mul(splat(tensor_row[2]), transposed[2]),
            );
        }
        for (row, product) in products.into_iter().enumerate() {
            let at = info + 0x130 + 0x10 * u32::try_from(row).expect("index fits in a game word");
            let accumulated = add_lanes(load_vec(e, at), product);
            store_vec(e, at, accumulated);
        }
        copy_vec(e, body + 0x40, base + 0x60);
        let mass = x87_quiet(e.mem.f32(body + 0x4c));
        let limited = if f64::from(mass) > f64::from(mass_floor) {
            mass
        } else {
            mass_floor
        };
        e.mem.set_f32(
            base + 0x70,
            crate::native::to_float(1.0 / f64::from(limited)),
        );
        let word = e.mem.u32(body + 0x50);
        e.mem.set_u32(base + 0x74, word);
        body = body_b;
    }
    let first = load_vec(e, info + 0x130);
    let second = load_vec(e, info + 0x140);
    let third = load_vec(e, info + 0x150);
    let determinant_floor = x87_quiet(e.mem.f32(DETERMINANT_FLOOR));
    let second_third = cross(second, third);
    let determinant = sum3(mul(second_third, first));
    let limited = maxps(determinant, determinant_floor);
    let one = e.mem.f32(ONES);
    let inverse = splat(one / limited);
    let third_first = cross(third, first);
    let first_second = cross(first, second);
    store_vec(e, info + 0x160, mul(second_third, inverse));
    store_vec(e, info + 0x170, mul(third_first, inverse));
    store_vec(e, info + 0x180, mul(first_second, inverse));
    let diagonal = x87_quiet(e.mem.f32(info + 0x130));
    let divisor = if f64::from(diagonal) < e.mem.f64(DIAGONAL_LIMIT) {
        x87_quiet(e.mem.f32(MASS_FLOOR))
    } else {
        diagonal
    };
    e.mem.set_f32(
        info + 0x13c,
        crate::native::to_float(1.0 / f64::from(divisor)),
    );
    let last_diagonal = f64::from(x87_quiet(e.mem.f32(info + 0x158)));
    let middle_diagonal = f64::from(e.mem.f32(info + 0x144));
    let upper = f64::from(x87_quiet(e.mem.f32(info + 0x154)));
    let right = f64::from(e.mem.f32(info + 0x148));
    let minor = crate::native::to_float(last_diagonal * middle_diagonal - upper * right);
    let divisor = if f64::from(minor) < e.mem.f64(MINOR_LIMIT) {
        x87_quiet(e.mem.f32(MINOR_FLOOR))
    } else {
        minor
    };
    e.mem.set_f32(
        info + 0x14c,
        crate::native::to_float(1.0 / f64::from(divisor)),
    );
}
