use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e34800
pub fn writes_the_vtable_and_runs_the_string_function(
    e: &mut Engine,
    this: Ptr,
    extra: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010e_b770);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr() + 0xc),
            extra
        )
    );
    this
}
