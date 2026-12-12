use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_CONSTRUCT: u32 = 0x00cb_fba0;
const MAP: u32 = 0x30;
const MAP_RESERVE: u32 = 0x00cb_2030;
const REFERENCED: u32 = 0x3c;
const VTABLES: [(u32, u32); 5] = [
    (0x00, 0x010d_a0c8),
    (0x08, 0x010d_a0bc),
    (0x0c, 0x010d_a0a8),
    (0x10, 0x010d_a09c),
    (0x14, 0x010d_a090),
];
// Typed from 00def350
pub fn the_constructor_and_destructor_manage_the_map_and_the_reference(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) -> Ptr {
    let me = this.addr();
    e.call(BASE_CONSTRUCT, &args![me]);
    for (offset, vtable) in VTABLES {
        e.mem.set_u32(me + offset, vtable);
    }
    let map = me + MAP;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    e.mem.set_u32(me + REFERENCED, object);
    e.mem.set_u32(me + 0x20, 5);
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    this
}
