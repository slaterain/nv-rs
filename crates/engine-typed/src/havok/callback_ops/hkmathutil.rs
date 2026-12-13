use super::layouts::HkMathUtilDecomposition;
use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ABS_MASK: u32 = 0x0101_7d10;
const EPSILON: u32 = 0x0104_da4c;
const IDENTITY_COLUMNS: u32 = 0x0126_a3e0;
const MAXIMUM_STEPS: i32 = 0x1e;
const MINUS_ONE: u32 = 0x0101_2054;
const ONE: u32 = 0x0101_2068;
const TOLERANCE: u32 = 0x0101_7d00;
fn copy_columns(e: &mut Engine, from: u32, to: u32) {
    for column in 0..3 {
        copy_vec(e, from + 0x10 * column, to + 0x10 * column);
    }
}
fn normalised_column(e: &Engine, column: Vec4) -> Vec4 {
    let inverse = inverse_length(e, sum3(mul_lanes(column, column)));
    column.map(|v| inverse * v)
}
fn cross_rows(first: Vec4, second: Vec4) -> Vec4 {
    sub_lanes(
        mul_lanes(shufps(first, first, 0xd2), shufps(second, second, 0xc9)),
        mul_lanes(shufps(first, first, 0xc9), shufps(second, second, 0xd2)),
    )
}
fn mul_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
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

type Vec4 = [f32; 4];
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

// Typed from 00d72e90
pub fn hk_math_util_decompose_4x4_col_transform(
    e: &mut Engine,
    matrix: u32,
    out: Ptr<HkMathUtilDecomposition>,
) {
    let out_at = out.addr();
    e.with_stack(0x1d0, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (transform_at, copy_at) = (frame + 0x120, frame + 0x160);
        let current = frame + 0x70;
        let previous = frame + 0xa0;
        let inverse_at = frame + 0xe0;
        let sum_at = frame + 0x30;
        let scalar_at = frame + 0x20;
        let epsilon = x87_quiet(e.global::<f32>(EPSILON)).to_bits();
        typed_call!(FAMILY,0x00cb_20b0, crate::havok::object_ops::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word::matrix_copy_in_the_other_direction_is_the_same_copy(e, Ptr::new(transform_at), Ptr::new(matrix)));
        typed_call!(FAMILY,0x00de_9080, crate::havok::matrix_four::copy_quiet(e, Ptr::new(copy_at), Ptr::new(matrix)));
        typed_call!(FAMILY,0x00de_8f10, crate::havok::matrix_four::set_homogeneous_column(e, Ptr::new(copy_at)));
        copy_vec(e, transform_at + 0x30, out_at);
        copy_columns(e, transform_at, current);
        let half: f32 = e.global(HALF_F32);
        let mut steps = 0;
        loop {
            copy_columns(e, current, previous);
            copy_columns(e, current, inverse_at);
            typed_call!(FAMILY,0x00cd_4f10, crate::havok::service_ops::hkmatrix3::hk_matrix3_invert(e, Ptr::new(inverse_at), f32::from_bits(epsilon)));
            typed_call!(FAMILY,0x00cd_4b60, crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_transpose(e, Ptr::new(inverse_at)));
            copy_columns(e, previous, sum_at);
            typed_call!(FAMILY,0x00cd_5140, crate::havok::sdk::hkmatrix3::hk_matrix3_add(e, Ptr::new(sum_at), Ptr::new(inverse_at)));
            store_vec(e, scalar_at, [half, 0.0, 0.0, 0.0]);
            typed_call!(FAMILY,0x00cd_4d40, crate::havok::sdk::hkmatrix3::hk_matrix3_set_mul(e, Ptr::new(current), Ptr::new(scalar_at), Ptr::new(sum_at)));
            steps += 1;
            if steps >= MAXIMUM_STEPS {
                break;
            }
            let result_at = frame + 0x1b;
            let result = typed_call!(FAMILY,0x00cd_4e00, crate::havok::maths::matrix_approximately_equal(e, Ptr::new(current), Ptr::new(result_at), Ptr::new(previous), f32::from_bits(epsilon))).addr();
            if e.mem.u8(result) != 0 {
                break;
            }
        }
        copy_columns(e, current, out_at + 0xc0);
        let mut columns: [Vec4; 3] = std::array::from_fn(|index| {
            let raw = load_vec(e, out_at + 0xc0 + 0x10 * u32::try_from(index).expect("index fits in a game word"));
            normalised_column(e, raw)
        });
        let determinant = sum3(mul_lanes(cross_rows(columns[2], columns[1]), columns[0]));
        let negative = 0.0 > determinant;
        if negative {
            let minus_one: f32 = e.global(MINUS_ONE);
            columns[0] = columns[0].map(|v| minus_one * v);
        }
        e.set(out, HkMathUtilDecomposition::flips, negative);
        for (index, column) in columns.iter().enumerate() {
            store_vec(e, sum_at + 0x10 * u32::try_from(index).expect("index fits in a game word"), *column);
        }
        typed_call!(FAMILY,0x00cb_26e0, crate::havok::link_ops::hkquaternion::hk_quaternion_set(e, Ptr::new(scalar_at), Ptr::new(sum_at)));
        copy_vec(e, scalar_at, out_at + 0x10);
        typed_call!(FAMILY,0x0056_11c0, crate::havok::maths::normalize(e, Ptr::new(out_at + 0x10)));
        typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(sum_at), Ptr::new(out_at + 0x10)));
        copy_vec(e, out_at, frame + 0x60);
        typed_call!(FAMILY,0x00cb_21e0, crate::havok::maths::set_inverse(e, Ptr::new(previous), Ptr::new(sum_at)));
        typed_call!(FAMILY,0x00de_9080, crate::havok::matrix_four::copy_quiet(e, Ptr::new(inverse_at), Ptr::new(previous)));
        typed_call!(FAMILY,0x00de_8f10, crate::havok::matrix_four::set_homogeneous_column(e, Ptr::new(inverse_at)));
        typed_call!(FAMILY,0x00de_8da0, crate::havok::matrix_four::product_four(e, Ptr::new(out_at + 0x40), Ptr::new(inverse_at), Ptr::new(copy_at)));
        let zero: f32 = e.global(ZERO_F32);
        let scale = [
            e.mem.f32(out_at + 0x40),
            e.mem.f32(out_at + 0x54),
            e.mem.f32(out_at + 0x68),
            zero,
        ];
        store_vec(e, out_at + 0x20, scale);
        let tolerance: f32 = e.global(TOLERANCE);
        let one: f32 = e.global(ONE);
        let mask = load_bits(e, ABS_MASK);
        let absolute = |v: Vec4| -> Vec4 {
            std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
        };
        let near_one = absolute(zip_with(scale, [one; 4], |a, b| a - b)).map(|v| v <= tolerance);
        let all_near = near_one[..3].iter().all(|near| *near);
        e.set(out, HkMathUtilDecomposition::hasScale, !all_near);
        // The inverse scale as a diagonal matrix (x87 divisions, rounded to float at the store).
        for row in 0..4 {
            store_vec(e, sum_at + 0x10 * row, [0.0; 4]);
        }
        for (index, component) in scale[..3].iter().enumerate() {
            let inverse = crate::native::to_float(1.0f64 / f64::from(x87_quiet(*component)));
            e.mem
                .set_f32(sum_at + 0x10 * u32::try_from(index).expect("index fits in a game word") + 4 * u32::try_from(index).expect("index fits in a game word"), inverse);
        }
        e.mem.set_f32(sum_at + 0x30 + 12, 1.0);
        typed_call!(FAMILY,0x00de_8da0, crate::havok::matrix_four::product_four(e, Ptr::new(out_at + 0x80), Ptr::new(sum_at), Ptr::new(out_at + 0x40)));
        let difference = |column: u32| -> Vec4 {
            let actual = load_vec(e, out_at + 0x80 + 0x10 * column);
            let wanted = load_vec(e, IDENTITY_COLUMNS + 0x10 * column);
            absolute(zip_with(actual, wanted, |a, b| a - b))
        };
        let widest_low = zip_with(difference(0), difference(1), maxps);
        let widest_high = zip_with(difference(2), difference(3), maxps);
        let widest = zip_with(widest_low, widest_high, maxps);
        let within = widest.map(|v| v <= tolerance);
        e.set(
            out,
            HkMathUtilDecomposition::hasSkew,
            !within.iter().all(|ok| *ok),
        );
    });
}
