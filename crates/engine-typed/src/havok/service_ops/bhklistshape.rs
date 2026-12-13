use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00c8b410
pub fn bhk_list_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    if flag.to_le_bytes()[0] != 0 {
        typed_call!(
            FAMILY,
            0x00c8_b2b0,
            crate::havok::dispatch_ops::bhklistshape::adds_a_reference_to_each_wrapper_last_first(
                e, this
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00c8_b310,
            crate::havok::dispatch_ops::bhklistshape::drops_references_and_deletes_at_zero(e, this)
        );
    }
    typed_call!(
        FAMILY,
        0x00c8_4e50,
        crate::havok::object_ops::bhkshape::bhk_shape_link(e, this, flag)
    );
}
