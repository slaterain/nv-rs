use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const HEADER_RECORD: u32 = 0x00d6_f2b0;
const LINEAR_FRICTION_JACOBIAN: u32 = 0x00dc_f100;
const MAX_FRICTION: u32 = 0x1c;
const ORIENTATION_TYPE: u32 = 0x20;
const PATH: u32 = 0x18;
const PATH_TRANSFORM: u32 = 0x70;
const PIVOT_TRANSFORM: u32 = 0x30;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let v = load_bits(e, from);
    for (lane, word) in v.into_iter().enumerate() {
        e.mem.set_u32(
            to + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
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

type Vec4 = [f32; 4];

const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00deea90
pub fn point_to_path_build_jacobian(e: &mut Engine, this: Ptr, input: u32, output: u32) {
    let data = this.addr();
    let record = e.mem.u32(input + 0x64);
    e.call(HEADER_RECORD, &args![input, output, record, 8u32]);
    e.with_stack(0x180, |e, frame| {
        let m = frame.addr();
        let (nearest, tangent_world) = (m + 0x20, m + 0x40);
        let (first, second) = (m + 0xa0, m + 0x130);
        // `second` is the transform of body A's pivot, `first` of body B's.
        typed_call!(FAMILY,0x00cb_2240, crate::havok::maths::set_mul(e, Ptr::new(second), Ptr::new(e.mem.u32(input + 0x3c)), Ptr::new(data + PATH_TRANSFORM)));
        typed_call!(FAMILY,0x00cb_2240, crate::havok::maths::set_mul(e, Ptr::new(first), Ptr::new(e.mem.u32(input + 0x38)), Ptr::new(data + PIVOT_TRANSFORM)));
        let record = e.mem.u32(input + 0x64);
        let pivot = m + 0xd0;
        typed_call!(FAMILY,0x00c7_f690, crate::havok::sdk::hkvector4::set_transformed_inverse_pos(e, Ptr::new(nearest), Ptr::new(second), Ptr::new(pivot)));
        let curve = e.mem.u32(data + PATH);
        let hint = x87_quiet(e.mem.f32(record + 0x38));
        let parameter = e.vcall(curve, 0x10, &args![hint, nearest, nearest]).f32();
        e.mem.set_f32(record + 0x38, parameter);
        let point = m + 0xf0;
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(point), Ptr::new(second), Ptr::new(nearest)));
        let curve = e.mem.u32(data + PATH);
        let parameter = x87_quiet(e.mem.f32(record + 0x38));
        e.vcall(curve, 0x14, &args![parameter, nearest]);
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(tangent_world), Ptr::new(second), Ptr::new(nearest)));
        // The two other components than the smallest of |tangent|, as indices `k` and `j`.
        let tangent = load_vec(e, tangent_world);
        let abs_x = x87_quiet(tangent[0]).abs();
        let abs_y = x87_quiet(tangent[1]).abs();
        let abs_z = x87_quiet(tangent[2]).abs();
        let mut smallest = abs_x;
        let (mut k, mut j, mut index) = (1usize, 2usize, 0usize);
        if abs_x > abs_y {
            smallest = abs_y;
            k = 0;
            index = 1;
        }
        if smallest > abs_z {
            j = index;
        }
        let mut perpendicular = [0.0f32; 4];
        perpendicular[k] = x87_quiet(tangent[j]);
        perpendicular[j] = -x87_quiet(tangent[k]);
        store_vec(e, nearest, perpendicular);
        let parameter = x87_quiet(e.mem.f32(record + 0x38));
        let inverse = inverse_length(
            e,
            sum3(zip_with(perpendicular, perpendicular, |a, b| a * b)),
        );
        let unit = zip_with([inverse; 4], perpendicular, |a, b| a * b);
        let bilateral = cross_yzx(tangent, unit);
        let curve = e.mem.u32(data + PATH);
        store_vec(e, nearest, unit);
        store_vec(e, m + 0x90, bilateral);
        let factor = -e.vcall(curve, 0x20, &args![parameter]).f32();
        let tangent = load_vec(e, tangent_world);
        let pivot_vector = load_vec(e, pivot);
        let scaled = zip_with([factor; 4], tangent, |a, b| a * b);
        let target = zip_with(scaled, pivot_vector, |a, b| a + b);
        store_vec(e, m + 0xe0, target);
        if 0.0 < f64::from(e.mem.f32(data + MAX_FRICTION)) {
            // The friction block: position, direction, the friction force and the record.
            let friction = x87_quiet(e.mem.f32(data + MAX_FRICTION));
            e.mem.set_f32(m + 0x70, friction);
            store_vec(e, m + 0x60, tangent);
            store_vec(e, m + 0x50, target);
            e.mem.set_u32(m + 0x74, record);
            e.call(LINEAR_FRICTION_JACOBIAN, &args![m + 0x50, input, output]);
        }
        let block = m + 0x100;
        copy_vector(e, pivot, block);
        copy_vector(e, point, block + 0x10);
        copy_vector(e, nearest, block + 0x20);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, input, output));
        copy_vector(e, m + 0x90, block + 0x20);
        typed_call!(FAMILY,0x00dc_f280, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_build_jacobian(e, block, input, output));
        let orientation = e.mem.i8(data + ORIENTATION_TYPE);
        if orientation > 1 {
            let angular = m + 0x50;
            store_vec(e, angular, tangent);
            copy_vector(e, m + 0xc0, angular + 0x20);
            copy_vector(e, m + 0xb0, angular + 0x10);
            typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, angular, input, output));
            copy_vector(e, m + 0xb0, angular + 0x20);
            let row_two = load_bits(e, m + 0xc0);
            let mask = load_bits(e, SIGN_MASK);
            for lane in 0..4 {
                e.mem.set_u32(
                    angular + 0x10 + 4 * lane,
                    row_two[lane as usize] ^ mask[lane as usize],
                );
            }
            typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, angular, input, output));
            if e.mem.u8(data + ORIENTATION_TYPE) == 3 {
                let curve = e.mem.u32(data + PATH);
                let parameter = x87_quiet(e.mem.f32(record + 0x38));
                e.vcall(curve, 0x24, &args![parameter, m + 0x90]);
                typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(nearest), Ptr::new(second), Ptr::new(m + 0x90)));
                copy_vector(e, m + 0xc0, angular);
                let negated = load_bits(e, nearest);
                let mask = load_bits(e, SIGN_MASK);
                for lane in 0..4 {
                    e.mem.set_u32(
                        angular + 0x20 + 4 * lane,
                        negated[lane as usize] ^ mask[lane as usize],
                    );
                }
                copy_vector(e, m + 0xa0, angular + 0x10);
                typed_call!(FAMILY,0x00dc_ee80, crate::havok::dispatch_ops::hkp1dbilateralconstraintbuildjacobian::the_one_row_angular_record_negates_the_axis_for_the_second_body(e, angular, input, output));
            }
        }
        let curve = e.mem.u32(data + PATH);
        let flag = e.with_stack(4, |e, out| {
            let flag_pointer = e.vcall(curve, 0x28, &args![out]).u32();
            e.mem.u8(flag_pointer)
        });
        if flag == 0 {
            let curve = e.mem.u32(data + PATH);
            copy_vector(e, pivot, m + 0x50);
            copy_vector(e, m + 0xe0, m + 0x60);
            let start = e.vcall(curve, 0x18, &args![]).f32();
            let end_0 = e.vcall(curve, 0x20, &args![start]).f32();
            e.mem.set_f32(m + 0x80, end_0);
            let curve = e.mem.u32(data + PATH);
            let stop = e.vcall(curve, 0x1c, &args![]).f32();
            let end_1 = e.vcall(curve, 0x20, &args![stop]).f32();
            e.mem.set_f32(m + 0x84, end_1);
            copy_vector(e, m + 0x40, m + 0x70);
            typed_call!(FAMILY,0x00dc_fa30, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_limit_build_jacobian(e, m + 0x50, input, output));
        }
    });
}
