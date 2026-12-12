use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e0bf30
pub fn runs_on_the_member_and_answers_this(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr().wrapping_add(8)),
            extra
        )
    );
    this
}
