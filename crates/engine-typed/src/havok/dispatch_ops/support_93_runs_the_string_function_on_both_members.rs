use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d48300
pub fn runs_the_string_function_on_both_members(e: &mut Engine, this: Ptr, finishing: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr()),
            finishing
        )
    );
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr() + 4),
            finishing
        )
    );
    this
}
