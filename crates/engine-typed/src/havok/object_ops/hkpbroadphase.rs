use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
// Typed from 00d97050
pub fn hkp_broad_phase_lock_implementation(e: &mut Engine, this: Ptr) {
    let section = e.mem.u32(this.addr() + 0x10);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d97070
pub fn hkp_broad_phase_enable_multi_threading(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    if e.mem.u32(base + 0x10) != 0 {
        return;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    let section = if block != 0 {
        e.call(CRITICAL_SECTION_CONSTRUCT, &args![block, argument])
            .u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0x10, section);
    typed_call!(FAMILY,0x00cf_6d30, crate::havok::object_ops::support_91_first_marker_sets_the_owner_by_mode::checks_are_toggled_by_bit_fifteen(e, Ptr::new(base + 8)));
}
