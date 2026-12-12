use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const RESOURCE_VTABLE: u32 = 0x010d_6a94;
// Typed from 00dc0f20
pub fn hk_native_resource_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, RESOURCE_VTABLE);
    if e.mem.u32(base + 0x14) != 0 {
        let buffer = e.mem.u32(base + 8);
        let size = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x00dc_0de0,
            crate::havok::dispatch_ops::hknativepackfileutils::hk_native_packfile_utils_unload(
                e,
                Ptr::new(buffer),
                size
            )
        );
        e.mem.set_u32(base + 0x14, 0);
        e.mem.set_u32(base + 0x18, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0xc, 0);
    if (capacity as i32) >= 0 {
        let buffer = e.mem.u32(base + 8);
        e.vcall(allocator, 0x10, &args![buffer, capacity & CAPACITY_MASK]);
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, DONT_DEALLOCATE);
    e.mem.set_u32(base, BASE_VTABLE);
}
