use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
// Typed from 00d970c0
pub fn hkp_broad_phase_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let section = e.mem.u32(base + 0x10);
    e.mem.set_u32(base, 0x010d_3f7c);
    if section != 0 {
        e.call(DELETE_CRITICAL_SECTION, &args![section]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![section, 0x18u32]);
        e.mem.set_u32(base + 0x10, 0);
    }
    e.mem.set_u32(base, 0x0102_e388);
}
