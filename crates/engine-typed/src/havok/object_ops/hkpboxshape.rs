use super::layouts::HkpBoxShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_EXTENTS: u32 = 0x20;
// Typed from 00c9dc10
pub fn hkp_box_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let radius = e.get(this, HkpBoxShape::m_radius);
    // `FLD radius; FADD tolerance; FSTP; FLD; FSTP` into the argument slot.
    let grown = x87_quiet(crate::native::to_float(radius as f64 + tolerance as f64));
    typed_call!(FAMILY,0x00c9_e120, crate::havok::sdk::support_90_min_returns_a_only_when_b_is_greater::aabb_of_a_transformed_box_spreads_around_the_translation(e, transform, Ptr::new(this.addr() + HALF_EXTENTS), grown, out));
}
