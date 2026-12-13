use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cbb9c0
pub fn the_dummy_singleton_is_an_eight_byte_object_with_its_table(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![8u32]).u32();
    e.mem.set_u16(block + 4, 8);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block, 0x010c_8ed4);
    block
}
