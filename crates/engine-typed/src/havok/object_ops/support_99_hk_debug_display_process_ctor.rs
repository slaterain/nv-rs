use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_HANDLER: u32 = 0x00c9_9ce0;
const DEBUG_DISPLAY: u32 = 0x0126_81e0;
const HANDLER_VTABLE: u32 = 0x010d_7cfc;
const PROCESS_BASE_VTABLE: u32 = 0x010d_1508;
const PROCESS_VTABLE_HANDLER: u32 = 0x010d_7e5c;
const PROCESS_VTABLE_OBJECT: u32 = 0x010d_7eb0;
const PROCESS_VTABLE_ROOT: u32 = 0x010d_7ed0;
fn process_id(e: &Engine) -> u32 {
    e.global::<u32>(PROCESS_ID)
}
const PROCESS_ID: u32 = 0x0126_9cdc;
// Typed from 00ddcaf0
pub fn hk_debug_display_process_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let handler = base.wrapping_add(0x20);
    e.mem.set_u16(base.wrapping_add(6), 1);
    e.mem.set_u32(base.wrapping_add(8), PROCESS_BASE_VTABLE);
    e.mem.set_u8(base.wrapping_add(0xc), 1);
    e.mem.set_u32(handler, HANDLER_VTABLE);
    e.mem.set_u32(base, PROCESS_VTABLE_ROOT);
    e.mem.set_u32(base.wrapping_add(8), PROCESS_VTABLE_OBJECT);
    e.mem.set_u32(handler, PROCESS_VTABLE_HANDLER);
    if process_id(e) == 0 {
        typed_call!(FAMILY,0x00dd_cbc0, crate::havok::object_ops::hkdebugdisplayprocess::hk_debug_display_process_register_process(e));
    }
    let display = e.global::<u32>(DEBUG_DISPLAY);
    e.call(ADD_HANDLER, &args![display, handler]);
    this
}

// Typed from 00ddcb90
pub fn builds_the_object_and_answers_its_second_base(e: &mut Engine, _unused_0: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x24]).u32();
    e.mem.set_u16(block + 4, 0x24);
    let object = typed_call!(FAMILY,0x00dd_caf0, crate::havok::object_ops::support_99_hk_debug_display_process_ctor::hk_debug_display_process_ctor(e, Ptr::new(block))).addr();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}
