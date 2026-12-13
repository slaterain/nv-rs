use super::{load_bits, load_vec, mul, store_bits, store_vec, sum3};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;

const CHAIN_TOLERANCE: u32 = 0x0107_18c0;
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}

// Typed from 00ce5fe0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn fills_a_chain_mapping(
    e: &mut Engine,
    mode: u32,
    skeleton_a: Ptr,
    bones_a: Ptr,
    start_a: u32,
    end_a: u32,
    skeleton_b: Ptr,
    bones_b: Ptr,
    start_b: u32,
    end_b: u32,
    out: Ptr,
) {
    let at = out.addr();
    e.mem.set_u16(
        at + 4,
        u16::from_le_bytes([start_b.to_le_bytes()[0], start_b.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at + 6,
        u16::from_le_bytes([end_b.to_le_bytes()[0], end_b.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at,
        u16::from_le_bytes([start_a.to_le_bytes()[0], start_a.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at + 2,
        u16::from_le_bytes([end_a.to_le_bytes()[0], end_a.to_le_bytes()[1]]),
    );
    let tolerance = f32::from_bits(x87_quiet_bits(e.mem.u32(CHAIN_TOLERANCE)));
    typed_call!(FAMILY,0x00ce_5f90, crate::havok::service_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_compute_chain_mapping(e, mode, bones_a, i16::from_le_bytes((start_a).to_le_bytes()[..2].try_into().unwrap()), bones_b, i16::from_le_bytes((start_b).to_le_bytes()[..2].try_into().unwrap()), Ptr::<()>::new(at + 0x10), tolerance, 1.0f32));
    e.with_stack(0x50, |e, block| {
        let base = block.addr();
        let (length_a, length_b) = (base, base + 4);
        let (vector_a, vector_b, rotation) = (base + 0x10, base + 0x20, base + 0x30);
        typed_call!(FAMILY,0x00ce_5e60, crate::havok::dispatch_ops::hkaskeletonmapperutils::sums_the_chain_up_to_the_stop_bone(e, skeleton_a, bones_a, i16::from_le_bytes((start_a).to_le_bytes()[..2].try_into().unwrap()), i16::from_le_bytes((end_a).to_le_bytes()[..2].try_into().unwrap()), Ptr::new(length_a), Ptr::new(vector_a)));
        typed_call!(FAMILY,0x00ce_5e60, crate::havok::dispatch_ops::hkaskeletonmapperutils::sums_the_chain_up_to_the_stop_bone(e, skeleton_b, bones_b, i16::from_le_bytes((start_b).to_le_bytes()[..2].try_into().unwrap()), i16::from_le_bytes((end_b).to_le_bytes()[..2].try_into().unwrap()), Ptr::new(length_b), Ptr::new(vector_b)));
        let zero = e.mem.f32(ZERO_F32);
        let half = e.mem.f32(HALF_F32);
        let three = e.mem.f32(THREE_F32);
        let chain_a = load_vec(e, vector_a);
        let scale = normalising_scale(sum3(mul(chain_a, chain_a)), zero, half, three);
        store_vec(e, vector_a, mul([scale; 4], chain_a));
        let chain_b = load_vec(e, vector_b);
        let scale = normalising_scale(sum3(mul(chain_b, chain_b)), zero, half, three);
        store_vec(e, vector_b, mul([scale; 4], chain_b));
        typed_call!(FAMILY,0x00cd_9d10, crate::havok::link_ops::support_90_quaternion_identity_and_half_turn::quaternion_identity_and_half_turn(e, Ptr::new(rotation), Ptr::new(vector_b), Ptr::new(vector_a)));
        let reciprocal = crate::native::to_float(1.0 / f64::from(x87_quiet(e.mem.f32(length_a))));
        let rotation_value = load_bits(e, rotation);
        store_bits(e, at + 0x40, rotation_value);
        store_bits(e, at + 0x60, [reciprocal.to_bits(); 4]);
        let slot_end_a = i32::from(i16::from_le_bytes((end_a).to_le_bytes()[..2].try_into().unwrap())).wrapping_mul(0x30) as u32;
        let slot_end_b = i32::from(i16::from_le_bytes((end_b).to_le_bytes()[..2].try_into().unwrap())).wrapping_mul(0x30) as u32;
        let rotation_a = bones_a.addr().wrapping_add(slot_end_a) + 0x10;
        let rotation_b = bones_b.addr().wrapping_add(slot_end_b) + 0x10;
        typed_call!(FAMILY,0x00c7_4b70, crate::havok::dispatch_ops::bhkragdollcontroller::multiplies_two_quaternions_lane_by_lane(e, Ptr::new(at + 0x50), Ptr::new(rotation_a), Ptr::new(rotation_b)));
    });
}
