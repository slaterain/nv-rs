use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_BASE: u32 = 0x0102_e388;
const VTABLE_GENERATOR: u32 = 0x010e_a5b4;
// Typed from 00e06650
pub fn hkp_mopp_code_generator_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let buffer = e.mem.u32(me + 0x10);
    e.mem.set_u32(me, VTABLE_GENERATOR);
    if buffer != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c8_56c0,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                e, allocator, buffer
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x1c, 0x8000_0000);
    e.mem.set_u32(me, VTABLE_BASE);
}
