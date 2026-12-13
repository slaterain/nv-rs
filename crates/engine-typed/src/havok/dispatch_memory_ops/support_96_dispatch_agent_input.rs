use engine_core::prelude::*;

// Typed from 00d92380
pub fn dispatch_agent_input(
    e: &mut Engine,
    input: Ptr,
    _unused_1: u32,
    agent_data: Ptr,
    _unused_3: u32,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(agent_data.addr());
    let first = e.mem.u32(input.addr().wrapping_add(0xc));
    let second = e.mem.u32(input.addr().wrapping_add(4));
    let third = e.mem.u32(input.addr());
    e.vcall(object, 0x18, &args![third, second, first, argument]);
    agent_data.addr().wrapping_add(0x10)
}
