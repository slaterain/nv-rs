use super::layouts::HkStringBuf;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn temp_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}
// Typed from 00d61df0
pub fn appends_through_the_splice(
    e: &mut Engine,
    this: Ptr<HkStringBuf>,
    text: Ptr,
) -> Ptr<HkStringBuf> {
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
    );
    let size = e.get(this, HkStringBuf::m_size);
    let allocator = temp_allocator(e);
    typed_call!(
        FAMILY,
        0x00d6_2630,
        crate::havok::dispatch_ops::hkstringbuf::inserts_with_nothing_removed(
            e,
            this.cast(),
            allocator,
            size.wrapping_sub(1),
            text,
            length
        )
    );
    this
}
