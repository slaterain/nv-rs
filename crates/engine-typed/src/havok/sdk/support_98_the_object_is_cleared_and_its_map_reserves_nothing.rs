use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
// Typed from 00dc9e70
pub fn the_object_is_cleared_and_its_map_reserves_nothing(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0x8000_0000);
    let map = this + 0xc;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    e.mem.set_u32(this + 0x18, 0xffff_ffff);
    this
}
