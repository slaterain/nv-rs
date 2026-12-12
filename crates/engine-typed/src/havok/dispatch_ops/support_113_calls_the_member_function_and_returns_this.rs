use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e3f900
pub fn calls_the_member_function_and_returns_this(e: &mut Engine, this: u32, word: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this),
            word
        )
    );
    this
}
