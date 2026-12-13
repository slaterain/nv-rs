use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;
const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
const VTABLE_ENTITY_LISTENER: u32 = 0x010d_1ab8;
const VTABLE_FILTER: u32 = 0x010d_1ad4;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1aa8;
const VTABLE_PROCESS: u32 = 0x010d_1ae4;
const VTABLE_VIEWER: u32 = 0x010d_1b04;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
const FIND_WORLD_RECORD: u32 = 0x00d6_55e0;
// Typed from 00d66080
pub fn takes_every_record_down_clears_the_maps_and_the_array(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    let mut index = e.mem.u32(at.wrapping_add(0x34)).wrapping_sub(1);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.mem.set_u32(at.wrapping_add(0x28), VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER);
    while (index as i32) >= 0 {
        e.call(0x00d6_5fc0, &args![this, index as i32]);
        index = index.wrapping_sub(1);
    }
    for map in [0x54u32, 0x48, 0x3c] {
        let map = at.wrapping_add(map);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
        e.call(EMPTY_DESTRUCTOR, &args![map]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(at.wrapping_add(0x38));
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at.wrapping_add(0x30));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x28), ENTITY_LISTENER_BASE_VTABLE);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}

// Typed from 00d66160
pub fn takes_down_the_record_of_a_known_world(e: &mut Engine, this: Ptr, world: Ptr) {
    let whole: Ptr = Ptr::new(this.addr().wrapping_sub(0x20));
    let index = e.call(FIND_WORLD_RECORD, &args![whole, world]).i32();
    if index >= 0 {
        e.call(0x00d6_5fc0, &args![whole, index]);
    }
}
