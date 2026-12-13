use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00e025a0
pub fn hkx_vertex_vector_data_channel_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0xc, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(base + 8);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, 0x8000_0000);
    e.mem.set_u32(base, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(base + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
