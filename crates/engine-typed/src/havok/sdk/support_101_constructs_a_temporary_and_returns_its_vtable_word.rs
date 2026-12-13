use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df6470
pub fn constructs_a_temporary_and_returns_its_vtable_word(e: &mut Engine) -> u32 {
    e.with_stack(0x350, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00c9_3d10,
            crate::havok::hkpworld_f::finish_loading(e, buffer, 0u32)
        );
        e.mem.u32(buffer.addr())
    })
}
