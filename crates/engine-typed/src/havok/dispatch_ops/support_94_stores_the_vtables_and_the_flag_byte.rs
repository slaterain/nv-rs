use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_FILTER: u32 = 0x010d_16f0;
const VTABLE_PROCESS: u32 = 0x010d_1700;
const VTABLE_VIEWER: u32 = 0x010d_1720;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
// Typed from 00d62ef0
pub fn stores_the_vtables_and_the_flag_byte(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
    flag: u8,
) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.mem.set_u8(at.wrapping_add(0x28), flag);
    this
}

// Typed from 00d62fe0
pub fn puts_the_vtables_back_and_answers_the_base_destructor(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}
