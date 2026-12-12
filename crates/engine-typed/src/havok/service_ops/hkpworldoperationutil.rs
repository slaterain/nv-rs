use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_INDEX: u32 = 0x20;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
// Typed from 00cb4000
pub fn fills_the_hole_with_the_last_island(e: &mut Engine, world: Ptr, island: Ptr) {
    let world_addr = world.addr();
    let island_addr = island.addr();
    let list = if e.mem.u8(island_addr + ISLAND_FLAGS_26) & 3 != 0 {
        world_addr + WORLD_ACTIVE_ISLANDS
    } else {
        world_addr + WORLD_INACTIVE_ISLANDS
    };
    let slot = e.mem.u16(island_addr + ISLAND_INDEX) as u32;
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + 4);
    let last = e
        .mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
    e.mem.set_u32(data.wrapping_add(slot * 4), last);
    let index = e.mem.u16(island_addr + ISLAND_INDEX);
    let data = e.mem.u32(list);
    let moved = e.mem.u32(data.wrapping_add(index as u32 * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, index);
    add_word(e, list + 4, u32::MAX);
    typed_call!(FAMILY,0x00cb_3fd0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_remove_island_from_dirty_list(e, world, island));
}
