use engine_core::prelude::*;
const FAR_LIMIT: u32 = 0x0101_8a90;
const NEAR_LIMIT: u32 = 0x0101_3ea4;
fn extent(e: &Engine, origin: Vec4, axis: Vec4, triangle: u32) -> (f64, f64) {
    let mut maximum = x87_load32(e.mem.u32(SMALLEST_FLOAT));
    let mut minimum = x87_load32(e.mem.u32(LARGEST_FLOAT));
    for vertex in 0..3u32 {
        let at = load_vec4(e, triangle + 0x20 + 0x10 * vertex);
        let distance = sum3(mul4(sub4(at, origin), axis));
        let loaded = x87_load32(distance.to_bits());
        if compare_flags(loaded, maximum) & 0x41 == 0 {
            maximum = x87_load32(store_float(loaded));
        }
        if !test_parity_even(compare_flags(loaded, minimum), 5) {
            minimum = x87_load32(store_float(loaded));
        }
    }
    (minimum, maximum)
}
const LARGEST_FLOAT: u32 = 0x0104_da48;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
// Typed from 00ddd2c0
pub fn run(
    e: &mut Engine,
    origin: u32,
    first: u32,
    second: u32,
    triangle: u32,
    direction: u32,
) -> u32 {
    let from = load_vec4(e, origin);
    let first_axis = load_vec4(e, first);
    let near = x87_load32(e.mem.u32(NEAR_LIMIT));
    let far = e.mem.f64(FAR_LIMIT);
    let (minimum, maximum) = extent(e, from, first_axis, triangle);
    if near < maximum || minimum < near {
        if far < maximum && minimum < far {
            return 0;
        }
        let flag = if minimum.abs() < maximum.abs() {
            1.0f32
        } else {
            0.0
        };
        let other = load_vec4(e, second);
        let towards = load_vec4(e, direction);
        let value = sum3(mul4(other, towards)) * flag;
        if compare_flags(0.0, x87_m32(value.to_bits())) & 0x41 == 0 {
            return 1;
        }
    }
    let second_axis = load_vec4(e, second);
    let (minimum, maximum) = extent(e, from, second_axis, triangle);
    if near < maximum || minimum < near {
        if far < maximum && minimum < far {
            return 0;
        }
        let flag = if minimum.abs() < maximum.abs() {
            1.0f32
        } else {
            0.0
        };
        let towards = load_vec4(e, direction);
        let value = sum3(mul4(first_axis, towards)) * flag;
        if !test_parity_even(compare_flags(0.0, x87_m32(value.to_bits())), 5) {
            return 1;
        }
    }
    0
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
