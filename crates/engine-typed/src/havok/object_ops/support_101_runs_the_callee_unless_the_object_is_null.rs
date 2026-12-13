use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df6440
pub fn runs_the_callee_unless_the_object_is_null(e: &mut Engine, object: Ptr, finishing: u32) {
    if object.addr() != 0 {
        typed_call!(
            FAMILY,
            0x00c9_3d10,
            crate::havok::hkpworld_f::finish_loading(e, Ptr::new(object.addr()), finishing)
        );
    }
}
