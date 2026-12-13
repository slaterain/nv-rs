use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_agent(e: &mut Engine, size: u32) -> u32 {
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const SYMMETRIC_VTABLE: u32 = 0x010c_e874;
// Typed from 00d2df50
pub fn allocates_the_agent_and_runs_the_constructor(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent(e, 0x40);
    e.call(
        0x00d2_def0,
        &args![agent, body_a.addr(), body_b.addr(), input, contact_mgr,],
    )
    .ptr::<()>()
    .addr()
}

// Typed from 00d2e680
pub fn makes_the_symmetric_agent(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent(e, 0x40);
    e.call(
        0x00d2_def0,
        &args![agent, body_b.addr(), body_a.addr(), input, contact_mgr,],
    )
    .ptr::<()>();
    e.mem.set_u32(agent, SYMMETRIC_VTABLE);
    agent
}

// Typed from 00d2e7f0
pub fn without_a_contact_manager_makes_the_symmetric_agent(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    if contact_mgr == 0 {
        let agent = allocate_agent(e, 0x40);
        e.call(
            0x00d2_def0,
            &args![agent, body_b.addr(), body_a.addr(), input, 0],
        )
        .ptr::<()>();
        e.mem.set_u32(agent, SYMMETRIC_VTABLE);
        return agent;
    }
    let mediator = e.mem.u32(input.addr() + 0x10);
    let kind = e.vcall(mediator, 0xc, &args![body_b, body_a, input]).u32();
    match kind {
        1 => {
            let agent = allocate_agent(e, 0x38);
            typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(agent), body_b.addr(), body_a.addr(), input.addr(), contact_mgr));
            e.mem.set_u32(agent, 0x010c_e8b0);
            agent
        }
        0 | 2 => {
            let agent = allocate_agent(e, 0x40);
            e.call(
                0x00d2_def0,
                &args![agent, body_b.addr(), body_a.addr(), input, contact_mgr,],
            )
            .ptr::<()>();
            e.mem.set_u32(agent, SYMMETRIC_VTABLE);
            agent
        }
        _ => 0,
    }
}
