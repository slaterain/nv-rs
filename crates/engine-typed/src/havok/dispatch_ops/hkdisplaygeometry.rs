use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const GEOMETRY_BLOCK_SIZE: u32 = 0x18;
const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
const OWN_VTABLE: u32 = 0x010c_e2b4;
// Typed from 00da2560
pub fn hk_display_geometry_destructor(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(this.addr(), OWN_VTABLE);
    if block != 0 {
        e.call(GEOMETRY_DESTRUCTOR, &args![block]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![block, GEOMETRY_BLOCK_SIZE]);
        e.mem.set_u32(this.addr() + 8, 0);
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
