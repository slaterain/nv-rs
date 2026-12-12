use super::{load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use std::cmp::Ordering;
type Vec4 = [f32; 4];
const BASIS: u32 = 0x60;
const NORMAL_ROW: u32 = 0xa2;
const PIVOT_A: u32 = 0x50;
const PIVOT_B: u32 = 0x90;
fn complete_basis(e: &mut Engine, data: u32, index: u32) -> u32 {
    let normal = data + BASIS + 0x10 * index;
    let quiet: [f32; 3] = [0, 1, 2].map(|lane| x87_quiet(e.mem.f32(normal + 4 * lane)));
    let magnitude = quiet.map(f32::abs);
    let greater = |a: f32, b: f32| a.partial_cmp(&b) == Some(Ordering::Greater);
    let (smallest, mut chosen, other) = if greater(magnitude[0], magnitude[1]) {
        (magnitude[1], 1usize, 0usize)
    } else {
        (magnitude[0], 0usize, 1usize)
    };

    if !greater(smallest, magnitude[2]) {
        chosen = 2;
    }
    let row = data + BASIS + 0x10 * ((index + 1) % 3);
    let mut perpendicular = [0.0f32; 4];
    perpendicular[other] = quiet[chosen];
    perpendicular[chosen] = -quiet[other];
    store_vec(e, row, perpendicular);
    let inverse = inverse_length(
        e,
        sum3(zip_with(perpendicular, perpendicular, |a, b| a * b)),
    );
    let unit = zip_with([inverse; 4], perpendicular, |a, b| a * b);
    store_vec(e, row, unit);
    let normal_vector = load_vec(e, normal);
    let unit = load_vec(e, row);
    store_vec(
        e,
        data + BASIS + 0x10 * ((index + 2) % 3),
        cross_yzx(normal_vector, unit),
    );
    index.div_ceil(3)
}
fn reset_rotation(e: &mut Engine, data: u32) {
    for row in 0..3 {
        store_vec(e, data + ROTATION + 0x10 * row, [0.0; 4]);
        e.mem.set_f32(data + ROTATION + 0x10 * row + 4 * row, 1.0);
    }
}
const ROTATION: u32 = 0x20;
fn cross_yzx(a: Vec4, b: Vec4) -> Vec4 {
    let plus = zip_with(shufps(a, a, 0xc9), shufps(b, b, 0xd2), |x, y| x * y);
    let minus = zip_with(shufps(a, a, 0xd2), shufps(b, b, 0xc9), |x, y| x * y);
    zip_with(plus, minus, |x, y| x - y)
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00d847c0
pub fn world_space_variant_transforms_the_pivot_twice_and_rotates_the_normal(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    normal: u32,
) -> u32 {
    let data = this.addr();
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
            e,
            Ptr::new(data + PIVOT_A),
            Ptr::new(transform_a),
            Ptr::new(pivot)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
            e,
            Ptr::new(data + PIVOT_B),
            Ptr::new(transform_b),
            Ptr::new(pivot)
        )
    );
    reset_rotation(e, data);
    let index = u32::from(e.mem.u8(data + NORMAL_ROW));
    typed_call!(
        FAMILY,
        0x004b_4ab0,
        crate::havok::maths::rows_times_vector(
            e,
            Ptr::new(data + BASIS + 0x10 * index),
            Ptr::new(transform_b),
            Ptr::new(normal)
        )
    );
    complete_basis(e, data, index)
}

// Typed from 00d849a0
pub fn point_to_plane_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    normal: u32,
) -> u32 {
    let data = this.addr();
    let a = load_vec(e, pivot_a);
    store_vec(e, data + PIVOT_A, a);
    let b = load_vec(e, pivot_b);
    store_vec(e, data + PIVOT_B, b);
    reset_rotation(e, data);
    let index = u32::from(e.mem.u8(data + NORMAL_ROW));
    let n = load_vec(e, normal);
    store_vec(e, data + BASIS + 0x10 * index, n);
    complete_basis(e, data, index)
}
