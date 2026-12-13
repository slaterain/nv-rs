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
// Typed from 00d32110
pub fn allocates_the_agent_and_runs_the_constructor_with_the_bodies_in_order(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    contact_manager: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x18);
    e.call(
        0x00d3_2060,
        &args![agent, body_a, body_b.addr(), input, contact_manager,],
    )
    .ptr::<()>()
    .addr()
}

// Typed from 00d32190
pub fn exchanges_the_bodies_and_stores_the_flipped_vtable(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    contact_manager: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x18);
    e.call(
        0x00d3_2060,
        &args![agent, body_b, body_a.addr(), input, contact_manager,],
    )
    .ptr::<()>();
    e.mem.set_u32(agent, 0x010c_eaf4);
    agent
}
