use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00ce5f90
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_skeleton_mapper_utils_compute_chain_mapping(
    e: &mut Engine,
    mode: u32,
    bones_a: Ptr,
    index_a: i16,
    bones_b: Ptr,
    index_b: i16,
    out: Ptr,
    tolerance: f32,
    fallback_scale: f32,
) {
    let slot_a = i32::from(index_a).wrapping_mul(0x30) as u32;
    let slot_b = i32::from(index_b).wrapping_mul(0x30) as u32;
    typed_call!(FAMILY,0x00ce_5a70, crate::havok::dispatch_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_compute_mapping_transform(e, mode, Ptr::<()>::new(bones_a.addr().wrapping_add(slot_a)), Ptr::<()>::new(bones_b.addr().wrapping_add(slot_b)), out, x87_quiet(tolerance), x87_quiet(fallback_scale)));
}
