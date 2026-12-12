use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d60b40
pub fn makes_the_block_and_stores_the_answer(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    flag: u8,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, 0x010d_14f8);
    e.mem.set_u8(me + 0xc, flag);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x14u32]).u32();
    e.mem.set_u16(block + 4, 0x14);
    let built = e.call(0x00cc_06f0, &args![block, source, 1u32]).u32();
    e.mem.set_u32(me + 8, built);
    this
}
