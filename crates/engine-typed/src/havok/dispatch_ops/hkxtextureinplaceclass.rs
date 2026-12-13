use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e01750
pub fn hkx_texture_inplace_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x1c]);
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x18]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x14);
    e.mem.set_u32(base + 0x10, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(base + 0xc);
        e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
    }
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x14, 0x8000_0000);
    e.mem.set_u32(base, BASE_VTABLE);
}
