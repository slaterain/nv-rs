use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfb390
pub fn hk_memory_resource_handle_external_link_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00cb_0a70,
            crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
                e, object, flag
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_0a70,
            crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
                e,
                Ptr::new(object.addr() + 4),
                flag
            )
        );
    }
}
