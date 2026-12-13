use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d87b90
pub fn allocates_and_initialises_the_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block + 4, 0x1c);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block, 0x010d_3cc0);
    e.mem.set_u32(block + 0x10, 0);
    e.mem.set_u32(block + 0x14, 0);
    e.mem.set_u32(block + 0x18, 0x8000_0000);
    e.mem.set_u32(block + 8, 0);
    e.mem.set_u32(block + 0xc, 0);
    block
}
