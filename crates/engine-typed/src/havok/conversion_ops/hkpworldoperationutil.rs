use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ISLAND_BYTE_INDEX: u32 = 0x24;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
// Typed from 00cb6e70
pub fn hkp_world_operation_util_split_simulation_island_ov2(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
) {
    let (world, island) = (world.addr(), island.addr());
    let original_flags = e.mem.u8(island + ISLAND_FLAGS_26);
    let state = original_flags & 3;
    let list = if state != 0 {
        world + WORLD_ACTIVE_ISLANDS
    } else {
        world + WORLD_INACTIVE_ISLANDS
    };
    let flags = e.mem.u8(island + ISLAND_FLAGS_25);
    e.mem.set_u8(island + ISLAND_FLAGS_25, flags & 0xfc);
    let old_size = e.mem.u32(list + 4);
    e.call(0x00cb_6060, &args![island, world, list, 0u32,]);
    let wanted_state = (e.mem.u8(island + ISLAND_FLAGS_26) >> 2) & 3;
    let mut index = old_size;
    while (index as i32) < (e.mem.u32(list + 4) as i32) {
        let data = e.mem.u32(list);
        let created = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        let created_flags = e.mem.u8(created + ISLAND_FLAGS_26);
        e.mem.set_u8(
            created + ISLAND_FLAGS_26,
            (((created_flags & 0xf3) | (state << 2)) & 0xfc) | state,
        );
        if state != 0 && wanted_state == 0 {
            typed_call!(FAMILY,0x00cb_5420, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_mark_island_inactive(e, Ptr::new(world), Ptr::new(created)));
        }
        let byte = e
            .mem
            .u8(island + ISLAND_BYTE_INDEX)
            .wrapping_sub(old_size.to_le_bytes()[0])
            .wrapping_add(index.to_le_bytes()[0]);
        e.mem.set_u8(created + ISLAND_BYTE_INDEX, byte);
        index += 1;
    }
}
