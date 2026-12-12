use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00da06d0
pub fn frees_the_buffer_unless_the_capacity_word_is_negative(e: &mut Engine, object: Ptr) {
    let me = object.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(me.wrapping_add(0x58));
    e.mem.set_u32(me.wrapping_add(0x54), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me.wrapping_add(0x50));
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me.wrapping_add(0x58), 0x8000_0000);
    e.mem.set_u32(me.wrapping_add(0x50), 0);
}
