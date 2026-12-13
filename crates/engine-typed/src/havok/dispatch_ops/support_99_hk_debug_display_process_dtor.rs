use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const DEBUG_DISPLAY: u32 = 0x0126_81e0;
const HANDLER_VTABLE: u32 = 0x010d_7cfc;
const PROCESS_BASE_VTABLE: u32 = 0x010d_1508;
const PROCESS_VTABLE_HANDLER: u32 = 0x010d_7e5c;
const PROCESS_VTABLE_OBJECT: u32 = 0x010d_7eb0;
const PROCESS_VTABLE_ROOT: u32 = 0x010d_7ed0;
// Typed from 00ddcb50
pub fn hk_debug_display_process_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let handler = base.wrapping_add(0x20);
    e.mem.set_u32(base, PROCESS_VTABLE_ROOT);
    e.mem.set_u32(base.wrapping_add(8), PROCESS_VTABLE_OBJECT);
    e.mem.set_u32(handler, PROCESS_VTABLE_HANDLER);
    let display = e.global::<u32>(DEBUG_DISPLAY);
    typed_call!(
        FAMILY,
        0x00c9_9590,
        crate::havok::record_ops::hkdebugdisplay::removing_the_last_handler_just_lowers_the_count(
            e,
            Ptr::new(display),
            handler
        )
    );
    e.mem.set_u32(handler, HANDLER_VTABLE);
    e.mem.set_u32(base.wrapping_add(8), PROCESS_BASE_VTABLE);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}
