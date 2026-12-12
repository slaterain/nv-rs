use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e01870
pub fn hkx_texture_file_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x10]);
    e.call(STRING_PTR_DESTRUCT, &args![base + 0xc]);
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x8]);
    e.mem.set_u32(base, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(base + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
