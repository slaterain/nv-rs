use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTIVE_VTABLE_FILTER: u32 = 0x010d_200c;
const ACTIVE_VTABLE_LISTENER: u32 = 0x010d_1ffc;
const ACTIVE_VTABLE_PROCESS: u32 = 0x010d_201c;
const ACTIVE_VTABLE_VIEWER: u32 = 0x010d_203c;
// Typed from 00d68840
pub fn runs_the_base_constructor_and_stores_the_vtables(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
) -> Ptr {
    let at = this.addr();
    typed_call!(FAMILY,0x00de_29b0, crate::havok::sdk::support_101_world_added_adds_the_post_simulation_listener::the_constructor_runs_the_base_and_stores_the_vtables(e, this, contexts.addr(), 0xff00_00ffu32));
    e.mem.set_u32(at, ACTIVE_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), ACTIVE_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), ACTIVE_VTABLE_FILTER);
    e.mem.set_u32(at.wrapping_add(0x28), ACTIVE_VTABLE_LISTENER);
    this
}
