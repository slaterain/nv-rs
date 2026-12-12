use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
const REJECTED_WEIGHT: u32 = 0x0101_2054;
fn sum_of_three(v: Vec4) -> Vec4 {
    let partial = addss(shufps(v, v, 0x55), v);
    addss(shufps(v, v, 0xaa), partial)
}
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn mulss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a * b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn subss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a - b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn rsqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        engine_core::estimate::rsqrt(source[0]),
        dest[1],
        dest[2],
        dest[3],
    ]
}

// Typed from 00e4b570
pub fn two_corners_are_rejected_and_the_first_positive_weight_is_returned(
    e: &mut Engine,
    point: u32,
    vertices: u32,
    weights: u32,
) -> u32 {
    let rejected = x87_quiet_bits(e.mem.u32(REJECTED_WEIGHT));
    // (weight offset j, weight offset k, vertex offsets a, b, c) of the three rounds.
    let rounds: [(u32, u32, u32, u32, u32); 3] = [
        (0, 4, 0x00, 0x20, 0x10),
        (4, 8, 0x10, 0x00, 0x20),
        (8, 0, 0x20, 0x10, 0x00),
    ];
    for (first, second, a_offset, b_offset, c_offset) in rounds {
        // FCOM of 0.0 with the weight, `TEST AH, 0x41` and `JP`: only equal or below pass.
        let usable = |e: &Engine, offset: u32| {
            let status = fcom_status(0.0, x87_m32(e.mem.u32(weights.wrapping_add(offset))));
            matches!(status & 0x41, 0x01 | 0x40)
        };
        if !usable(e, first) || !usable(e, second) {
            continue;
        }
        let p = load_vec(e, point);
        let a = load_vec(e, vertices.wrapping_add(a_offset));
        let b = load_vec(e, vertices.wrapping_add(b_offset));
        let c = load_vec(e, vertices.wrapping_add(c_offset));
        let fourth = load_vec(e, vertices.wrapping_add(0x30));
        let from_b = subps(p, b);
        let a_from_b = subps(a, b);
        let fourth_from_b = subps(fourth, b);
        let c_from_b = subps(c, b);
        let point_c = mulps(from_b, c_from_b);
        let point_a = mulps(from_b, a_from_b);
        let fourth_a = mulps(fourth_from_b, a_from_b);
        let fourth_c = mulps(fourth_from_b, c_from_b);
        let sum_fourth_a = sum_of_three(fourth_a);
        let sum_point_c = sum_of_three(point_c);
        let sum_fourth_c = sum_of_three(fourth_c);
        let sum_point_a = sum_of_three(point_a);
        let left = mulss(sum_point_c, sum_fourth_a);
        let right = mulss(sum_point_a, sum_fourth_c);
        let result = subss(right, left);
        let target = if movmskps(result) & 1 == 0 {
            first
        } else {
            second
        };
        e.mem.set_u32(weights.wrapping_add(target), rejected);
    }
    // FCOM with 0.0 against each weight, `TEST AH, 5` and `JP`: only a strictly larger weight
    // (C0 set, C2 clear) answers.
    for (index, offset) in [0u32, 4, 8].into_iter().enumerate() {
        let status = fcom_status(0.0, x87_m32(e.mem.u32(weights.wrapping_add(offset))));
        if status & 0x05 == 0x01 {
            return u32::try_from(index).expect("index fits in a game word");
        }
    }
    u32::MAX
}

// Typed from 00e4b6e0
pub fn point_beside_the_segment_gives_a_unit_vector_result(
    e: &mut Engine,
    edx: u32,
    esi: u32,
    edi: u32,
    point: u32,
) {
    let p = load_vec(e, point);
    let b = load_vec(e, edx.wrapping_add(0x10));
    let a = load_vec(e, edx);
    let along = subps(b, a);
    let b_from_p = subps(b, p);
    let sum_b = sum_of_three(mulps(b_from_p, along));
    let a_from_p = subps(a, p);
    let sum_a = sum_of_three(mulps(a_from_p, along));
    let sign_b = movmskps(sum_b) & 1;
    let sign_a = movmskps(sum_a) & 1;
    if sign_b != sign_a {
        let squared = mulps(along, along);
        let length_squared = sum_of_three(squared);
        let inverse_length = rsqrtss(length_squared, length_squared);
        let b_d2 = shufps(b_from_p, b_from_p, 0xd2);
        let direction = mulps(shufps(inverse_length, inverse_length, 0x00), along);
        let first = mulps(shufps(a_from_p, a_from_p, 0xc9), b_d2);
        let b_c9 = shufps(b_from_p, b_from_p, 0xc9);
        let second = mulps(shufps(a_from_p, a_from_p, 0xd2), b_c9);
        let cross = subps(second, first);
        let direction_d2 = shufps(direction, direction, 0xd2);
        let left = mulps(shufps(cross, cross, 0xc9), direction_d2);
        let direction_c9 = shufps(direction, direction, 0xc9);
        let right = mulps(shufps(cross, cross, 0xd2), direction_c9);
        let result = if edi == 1 {
            subps(right, left)
        } else {
            subps(left, right)
        };
        store_vec(e, esi, result);
        return;
    }
    if sign_b != 0 {
        let moved = load_vec(e, edx.wrapping_add(0x10));
        store_vec(e, edx, moved);
        let moved = load_vec(e, edx.wrapping_add(0x50));
        store_vec(e, edx.wrapping_add(0x40), moved);
    }
    let vertex = load_vec(e, edx);
    let result = if edi == 1 {
        subps(p, vertex)
    } else {
        subps(vertex, p)
    };
    store_vec(e, esi, result);
}
