use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00d06f70
pub fn constructor_and_destructor_body_store_their_fields(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}

// Typed from 00d06f80
pub fn hk_statistics_collector_get_allocated_size(e: &mut Engine, ptr: u32, size: u32) -> u32 {
    if ptr == 0 {
        return size;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 0x2c, &args![ptr, size]).u32()
}
