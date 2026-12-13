use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const ISLAND_ENTITIES: u32 = 0x48;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_INDEX: u32 = 0x20;
const ISLAND_TIME: u32 = 0x44;
const MOTION_DEACTIVATION_ARGUMENT: u32 = 0x0126_7e30;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_STEP_TIME: u32 = 0x1d0;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const DIRTY_ISLAND_LESS: u32 = 0x00cb_3f90;
const ISLAND_ARRAY_38: u32 = 0x38;
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const ISLAND_FLAGS_25: u32 = 0x25;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
fn squeeze_null_entries(e: &mut Engine, list: u32) {
    let size = e.mem.u32(list + 4) as i32;
    let mut write: i32 = -1;
    let mut read: i32 = 0;
    if size > 0 {
        let mut at = e.mem.u32(list);
        while read < size {
            if e.mem.u32(at) == 0 {
                write = read;
                read += 1;
                break;
            }
            read += 1;
            at = at.wrapping_add(4);
        }
    }
    if read < size {
        loop {
            let data = e.mem.u32(list);
            let value = e.mem.u32(data.wrapping_add((read as u32).wrapping_mul(4)));
            if value != 0 {
                e.mem
                    .set_u32(data.wrapping_add((write as u32).wrapping_mul(4)), value);
                write = write.wrapping_add(1);
            }
            read += 1;
            if read >= e.mem.u32(list + 4) as i32 {
                break;
            }
        }
    }
    if write != -1 {
        reserve_for_count(e, list, write);
        e.mem.set_u32(list + 4, write as u32);
    }
}
fn reserve_for_count(e: &mut Engine, array: u32, count: i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                4u32 as i32
            )
        );
    }
}
// Typed from 00cb5310
pub fn hkp_world_operation_util_internal_deactivate_island(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
) {
    let (world, island) = (world.addr(), island.addr());
    let entities = e.mem.u32(island + ISLAND_ENTITIES);
    let count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let passes = typed_call!(FAMILY,0x00d2_8560, crate::havok::geometry_ops::support_92_is_true_for_an_empty_array_and_quiet_motions::is_true_for_an_empty_array_and_quiet_motions(e, world + WORLD_STEP_TIME, Ptr::new(entities), count as i32, 0xe0u32));
    if !passes {
        let flags = e.mem.u8(island + ISLAND_FLAGS_26);
        e.mem.set_u8(island + ISLAND_FLAGS_26, (flags & 0xf7) | 4);
        return;
    }
    push_word(e, world + WORLD_INACTIVE_ISLANDS, island);
    let active_size = e.mem.u32(world + WORLD_ACTIVE_ISLANDS + 4);
    let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
    let last = e.mem.u32(
        active_data
            .wrapping_add(active_size.wrapping_mul(4))
            .wrapping_sub(4),
    );
    let slot = u32::from(e.mem.u16(island + ISLAND_INDEX));
    e.mem.set_u32(active_data.wrapping_add(slot * 4), last);
    let slot = e.mem.u16(island + ISLAND_INDEX);
    let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
    let moved = e.mem.u32(active_data.wrapping_add(u32::from(slot) * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, slot);
    add_word(e, world + WORLD_ACTIVE_ISLANDS + 4, u32::MAX);
    let inactive_size = e.mem.u16(world + WORLD_INACTIVE_ISLANDS + 4);
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xfc);
    e.mem
        .set_u16(island + ISLAND_INDEX, inactive_size.wrapping_sub(1));
    let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
    e.mem.set_u32(island + ISLAND_TIME, step_time);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32) {
        let entities = e.mem.u32(island + ISLAND_ENTITIES);
        let entity = e.mem.u32(entities.wrapping_add(index * 4));
        let island_time = x87_quiet_bits(e.mem.u32(island + ISLAND_TIME));
        e.call(
            FREEZE_MOTION_STATE,
            &args![island_time, entity + ENTITY_MOTION_STATE],
        );
        e.vcall(
            entity + ENTITY_MOTION,
            0x40,
            &args![MOTION_DEACTIVATION_ARGUMENT],
        );
        e.vcall(
            entity + ENTITY_MOTION,
            0x44,
            &args![MOTION_DEACTIVATION_ARGUMENT],
        );
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00d0_11b0,
        crate::havok::callbacks::fire_island_deactivated(e, Ptr::new(world), Ptr::new(island))
    );
}

// Typed from 00cb55d0
pub fn hkp_world_operation_util_cleanup_dirty_islands(e: &mut Engine, world: Ptr) {
    let world = world.addr();
    let count = e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4);
    if count == 0 {
        return;
    }
    if (count as i32) > 1 {
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, array, 0i32, (count as i32).wrapping_sub(1), DIRTY_ISLAND_LESS));
    }
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4) as i32) {
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        let island = e.mem.u32(array.wrapping_add(index * 4));
        if island != 0 {
            e.mem.set_u16(
                island + ISLAND_DIRTY_INDEX,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        }
        index += 1;
    }
    while e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4) != 0 {
        let size = e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4);
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        let island = e
            .mem
            .u32(array.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
        add_word(e, world + WORLD_DIRTY_ISLANDS + 4, u32::MAX);
        if island == 0 {
            continue;
        }
        e.mem
            .set_u16(island + ISLAND_DIRTY_INDEX, NOT_IN_DIRTY_LIST);
        if e.mem.u8(island + ISLAND_FLAGS_25) & 0x30 != 0 {
            squeeze_null_entries(e, island + ISLAND_ARRAY_38);
            let flags = e.mem.u8(island + ISLAND_FLAGS_25);
            e.mem.set_u8(island + ISLAND_FLAGS_25, flags & 0xcf);
        }
        let flags = e.mem.u8(island + ISLAND_FLAGS_26);
        let wanted_state = (flags >> 2) & 3;
        let state = flags & 3;
        if wanted_state != state {
            if wanted_state != 0 {
                typed_call!(FAMILY,0x00cb_5100, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_internal_activate_island(e, Ptr::new(world), Ptr::new(island), 1));
            } else {
                typed_call!(FAMILY,0x00cb_5310, crate::havok::island_state_ops::hkpworldoperationutil::hkp_world_operation_util_internal_deactivate_island(e, Ptr::new(world), Ptr::new(island)));
            }
        } else if flags & 0x30 != 0 {
            e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xcf);
            let by_constraints = e.mem.u32(island + ISLAND_CONSTRAINT_COUNT) as i32;
            let by_entities = e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32;
            let wanted = if by_entities > by_constraints {
                by_entities
            } else {
                by_constraints
            };
            let partner = typed_call!(
                FAMILY,
                0x00cb_3d10,
                crate::havok::dispatch_ops::hkpworldoperationutil::find_small_sparse_active_island(
                    e,
                    Ptr::new(world),
                    Ptr::<()>::new(world + WORLD_ACTIVE_ISLANDS),
                    wanted,
                    Ptr::new(island)
                )
            );
            if !partner.is_null() {
                let entities = e.mem.u32(island + ISLAND_ENTITIES);
                let first_of_island = e.mem.u32(entities);
                let partner_entities = e.mem.u32(partner.addr() + ISLAND_ENTITIES);
                let first_of_partner = e.mem.u32(partner_entities);
                typed_call!(FAMILY,0x00cb_5570, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_merge_islands(e, Ptr::new(world), Ptr::new(first_of_island), Ptr::new(first_of_partner)));
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c9_10b0,
        crate::havok::hkpworld_a::check_determinism(e, Ptr::new(world))
    );
}
