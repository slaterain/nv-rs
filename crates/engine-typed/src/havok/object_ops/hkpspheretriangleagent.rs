use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d3d240
pub fn fills_the_block_and_copies_the_shape_data(
    e: &mut Engine,
    body_a: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x20u32]).u32();
    e.mem.set_u16(block + 4, 0x20);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    e.mem.set_u16(block + 0xc, 0xffff);
    e.mem.set_u32(block, 0x010c_f060);
    let shape = e.mem.u32(body_a);
    e.call(0x00cd_7160, &args![shape + 0x20, block + 0x10]);
    e.mem.set_u32(block, 0x010c_f09c);
    block
}
