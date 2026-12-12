use engine_core::prelude::*;

// Typed from 00d652a0
pub fn forwards_the_handler_and_the_world_through_slot_0x10(e: &mut Engine, this: Ptr, world: u32) {
    let handler = e.mem.u32(this.addr().wrapping_add(0x18));
    e.vcall(this.addr(), 0x10, &args![handler, world]);
}
