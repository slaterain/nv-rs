use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOUSE_PICKING_SPRING: u32 = 0x0101_3974;
const VTABLE_FILTER: u32 = 0x010d_1cb4;
const VTABLE_PROCESS: u32 = 0x010d_1cc4;
const VTABLE_VIEWER: u32 = 0x010d_1ce4;
// Typed from 00d66b90
pub fn sets_up_the_mouse_picking_viewer(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    let spring = x87_quiet_bits(e.mem.u32(MOUSE_PICKING_SPRING));
    e.mem.set_u32(at.wrapping_add(0x30), spring);
    e.mem.set_u32(at.wrapping_add(0x28), 0);
    e.mem.set_u32(at.wrapping_add(0x2c), 0);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    this
}
