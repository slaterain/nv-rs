use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INACTIVE_VTABLE_FILTER: u32 = 0x010d_1f80;
const INACTIVE_VTABLE_LISTENER: u32 = 0x010d_1f70;
const INACTIVE_VTABLE_PROCESS: u32 = 0x010d_1f90;
const INACTIVE_VTABLE_VIEWER: u32 = 0x010d_1fb0;
// Typed from 00d68770
pub fn runs_the_base_constructor_and_stores_the_vtables(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
) -> Ptr {
    let at = this.addr();
    typed_call!(FAMILY,0x00de_29b0, crate::havok::sdk::support_101_world_added_adds_the_post_simulation_listener::the_constructor_runs_the_base_and_stores_the_vtables(e, this, contexts.addr(), 0xff00_8000u32));
    e.mem.set_u32(at, INACTIVE_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), INACTIVE_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), INACTIVE_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), INACTIVE_VTABLE_LISTENER);
    this
}
