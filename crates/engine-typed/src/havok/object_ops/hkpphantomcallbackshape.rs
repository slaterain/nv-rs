use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PHANTOM_CALLBACK_SHAPE_CLASS: u32 = 0x0126_8910;
// Typed from 00c9e3a0
pub fn hkp_phantom_callback_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this,
            Ptr::new(collector),
            Ptr::new(PHANTOM_CALLBACK_SHAPE_CLASS)
        )
    );
}
