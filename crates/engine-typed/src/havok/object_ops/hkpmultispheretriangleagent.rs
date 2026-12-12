use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d37e60
pub fn fills_the_block_and_copies_the_shape_data(
    e: &mut Engine,
    body_a: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x2cu32]).u32();
    e.mem.set_u16(block + 4, 0x2c);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    for offset in [0x1c, 0x20, 0x24, 0x28] {
        e.mem.set_u32(block + offset, 0xffff_ffff);
    }
    e.mem.set_u32(block, 0x010c_ee4c);
    let shape = e.mem.u32(body_a);
    e.call(0x00cd_7160, &args![shape + 0x20, block + 0xc]);
    e.mem.set_u32(block, 0x010c_ee88);
    block
}
