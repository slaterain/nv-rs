use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dc5bb0
pub fn read_float(e: &mut Engine, this: u32) -> f32 {
    e.with_stack(4, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00dd_8fe0,
            crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                e,
                Ptr::new(this),
                buffer.addr(),
                4u32,
                1u32 as i32
            )
        );
        x87_quiet(e.mem.f32(buffer.addr()))
    })
}
