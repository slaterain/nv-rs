use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dd8fa0
pub fn allocates_and_initialises_the_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![8u32]).u32();
    e.mem.set_u16(block + 4, 8);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block, 0x010d_7c58);
    block
}
