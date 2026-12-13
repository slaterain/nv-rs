use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CYLINDER_SHAPE_CLASS: u32 = 0x0126_8940;
// Typed from 00d571c0
pub fn hkp_cylinder_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this,
            Ptr::new(collector),
            Ptr::new(CYLINDER_SHAPE_CLASS)
        )
    );
}
