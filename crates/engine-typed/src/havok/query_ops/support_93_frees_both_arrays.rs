use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4bd60
pub fn frees_both_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x48);
    e.mem.set_u32(me + 0x44, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x40);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x40, 0);
    e.mem.set_u32(me + 0x48, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x3c);
    e.mem.set_u32(me + 0x38, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x34);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(0x38);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x34, 0);
    e.mem.set_u32(me + 0x3c, 0x8000_0000);
    e.mem.set_u32(me + 0x10, 0x010c_6fb0);
    e.mem.set_u32(me, 0x0102_e388);
}
