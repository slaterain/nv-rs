use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e4af80
pub fn text_constructor_passes_the_text_on(e: &mut Engine, this: Ptr, text: u32) -> u32 {
    let this = this.addr();
    e.mem.set_u32(this, 0x010e_c1fc);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.wrapping_add(0x14)),
            text
        )
    );
    this
}
