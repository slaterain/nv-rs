use engine_core::prelude::*;
const ISLAND_FLAGS_25: u32 = 0x25;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_WANT_ISLANDS: u32 = 0xc8;
// Typed from 00cb6f30
pub fn hkp_world_operation_util_split_simulation_islands(e: &mut Engine, world: Ptr) {
    let world = world.addr();
    if e.mem.u8(world + WORLD_WANT_ISLANDS) == 0 {
        return;
    }
    let mut index = (e.mem.u32(world + WORLD_ACTIVE_ISLANDS + 4) as i32).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if e.mem.u8(island + ISLAND_FLAGS_25) & 3 != 0 {
            e.call(0x00cb_6e70, &args![world, island,]);
        }
        index = index.wrapping_sub(1);
    }
}
