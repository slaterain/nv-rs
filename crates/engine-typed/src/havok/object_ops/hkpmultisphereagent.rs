use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d44cc0
pub fn allocates_the_block_and_runs_the_constructor(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let block = allocate_agent_block(e, 0x38);
    e.call(0x00d4_4b00, &args![block, first, second, third, fourth])
        .u32()
}

// Typed from 00d44d00
pub fn swaps_the_first_two_words_and_sets_the_vtable(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let block = allocate_agent_block(e, 0x38);
    e.call(0x00d4_4b00, &args![block, second, first, third, fourth]);
    e.mem.set_u32(block, 0x010c_f390);
    block
}
