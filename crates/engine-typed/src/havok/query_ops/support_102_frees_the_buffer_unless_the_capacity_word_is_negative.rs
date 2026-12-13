use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfbac0
pub fn frees_the_buffer_unless_the_capacity_word_is_negative(e: &mut Engine, array: Ptr) {
    let me = array.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(me.wrapping_add(8));
    e.mem.set_u32(me.wrapping_add(4), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me);
        let masked = capacity & 0x3fff_ffff;
        e.vcall(allocator, 0x10, &args![data, masked.wrapping_add(masked)]);
    }
    e.mem.set_u32(me.wrapping_add(8), 0x8000_0000);
    e.mem.set_u32(me, 0);
}
