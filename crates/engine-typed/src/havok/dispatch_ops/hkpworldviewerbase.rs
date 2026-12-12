use engine_core::prelude::*;
const BASE_VTABLE_PRIMARY: u32 = 0x0102_e388;
const BASE_VTABLE_SECONDARY: u32 = 0x010d_1508;
const CONTEXT_REMOVE_LISTENER: u32 = 0x00cd_2210;
const LISTENER_VTABLE: u32 = 0x010d_7f04;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VIEWER_VTABLE_LISTENER: u32 = 0x010d_7f14;
const VIEWER_VTABLE_PRIMARY: u32 = 0x010d_7f44;
const VIEWER_VTABLE_SECONDARY: u32 = 0x010d_7f24;
// Typed from 00ddcc60
pub fn destructor_detaches_from_the_context(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let context = e.mem.u32(me + 0x24);
    e.mem.set_u32(me, VIEWER_VTABLE_PRIMARY);
    e.mem.set_u32(me + 8, VIEWER_VTABLE_SECONDARY);
    e.mem.set_u32(me + 0x20, VIEWER_VTABLE_LISTENER);
    if context != 0 {
        e.call(CONTEXT_REMOVE_LISTENER, &args![context, me + 0x20]);
        let context = e.mem.u32(me + 0x24);
        e.call(REMOVE_REFERENCE, &args![context]);
        e.mem.set_u32(me + 0x24, 0);
    }
    e.mem.set_u32(me + 0x20, LISTENER_VTABLE);
    e.mem.set_u32(me + 8, BASE_VTABLE_SECONDARY);
    e.mem.set_u32(me, BASE_VTABLE_PRIMARY);
}
