use super::layouts::HkDebugDisplay;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const DEBUG_DISPLAY_VTABLE: u32 = 0x010c_69cc;
// Typed from 00c99ce0
pub fn adding_a_handler_appends_it_when_there_is_room(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    handler: u32,
) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let array = this.addr() + 8;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.get(this, HkDebugDisplay::handlerCapacity) & 0x3fff_ffff;
    if e.get(this, HkDebugDisplay::handlerCount) as u32 == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let count = e.get(this, HkDebugDisplay::handlerCount);
    let data = e.get(this, HkDebugDisplay::handlers).addr();
    e.mem
        .set_u32(data.wrapping_add((count as u32).wrapping_mul(4)), handler);
    e.set(this, HkDebugDisplay::handlerCount, count.wrapping_add(1));
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

// Typed from 00c99eb0
pub fn hk_debug_display_constructor(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
) -> Ptr<HkDebugDisplay> {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), DEBUG_DISPLAY_VTABLE);
    e.set(this, HkDebugDisplay::handlers, Ptr::new(0));
    e.set(this, HkDebugDisplay::handlerCount, 0);
    e.set(this, HkDebugDisplay::handlerCapacity, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    let lock = if block != 0 {
        typed_call!(FAMILY,0x00cf_6da0, crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(e, Ptr::new(block), 0x3e8u32)).addr()
    } else {
        0
    };
    e.set(this, HkDebugDisplay::lock, Ptr::new(lock));
    this
}
