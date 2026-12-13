use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dfe620
pub fn hka_bone_attachment_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(me + 0x54))
    );
    let attached = e.mem.u32(me + 0x50);
    if attached != 0 {
        e.call(REMOVE_REFERENCE, &args![attached]);
    }
    e.mem.set_u32(me + 0x50, 0);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(me + 8))
    );
    e.mem.set_u32(me, BASE_VTABLE);
    if flags & 1 != 0 {
        let alloc = allocator(e);
        let size = u32::from(e.mem.u16(me + 4));
        e.vcall(alloc, 8, &args![me, size]);
    }
    this
}
