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
// Typed from 00d44280
pub fn allocates_the_agent_and_runs_the_constructor_in_order(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x38);
    typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(agent), first, second, third, fourth))
        .cast::<()>()
        .addr()
}

// Typed from 00d442c0
pub fn exchanges_the_first_two_words_and_stores_the_flipped_vtable(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x38);
    typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(agent), second, first, third, fourth))
        .cast::<()>();
    e.mem.set_u32(agent, 0x010c_e8b0);
    agent
}
