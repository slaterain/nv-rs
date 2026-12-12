use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d398c0
pub fn fills_the_block_and_copies_the_shape_data(
    e: &mut Engine,
    _unused_0: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(block + 4, 0x28);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    e.mem.set_u16(block + 0xc, 0xffff);
    e.mem.set_u16(block + 0xe, 0xffff);
    e.mem.set_u16(block + 0x10, 0xffff);
    e.mem.set_u32(block, 0x010c_eefc);
    let shape = e.mem.u32(body_b);
    e.call(0x00cd_72a0, &args![shape + 0x20, block + 0x14]);
    block
}
