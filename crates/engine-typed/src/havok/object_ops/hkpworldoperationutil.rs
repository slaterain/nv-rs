use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;
const AGENT_DEALLOCATE_ENTRY: u32 = 0x00cf_e020;
const AGENT_UTIL_GET_ISLAND_FROM_ENTRY: u32 = 0x00cc_0e20;
const ENTITY_COLLIDABLE: u32 = 0x10;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ISLAND_AGENT_TRACK: u32 = 0x58;
const LINKED_COLLIDABLE_ENTRIES: u32 = 0x00d0_81e0;
const MOTION_FIXED: u32 = 5;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ENTITY_ACTIONS: u32 = 0x208;
const ENTITY_ACTIONS_SIZE: u32 = 0x20c;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_REGISTER_ACTION: u32 = 0x00d0_7130;
const WORLD_FIXED_ISLAND: u32 = 0x20;
fn mark_island_dirty(e: &mut Engine, world: u32, island: u32) {
    if e.mem.u16(island + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST {
        let dirty_count = e.mem.u16(world + WORLD_DIRTY_ISLANDS + 4);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, dirty_count);
        push_word(e, world + WORLD_DIRTY_ISLANDS, island);
    }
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
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
const ENTITY_WORLD: u32 = 0x08;
fn array_free_storage(e: &mut Engine, array: u32, element_bytes: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn inplace_array_init(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, array + 12);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0010);
}
const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const AGENT_APPEND_TRACK: u32 = 0x00cf_f290;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const ENTITY_SORT_CONSTRAINTS_SLAVES: u32 = 0x00c9_c860;
const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const LINKED_COLLIDABLE_GET_ENTRIES_SORTED: u32 = 0x00d0_8260;
const LINKED_COLLIDABLE_SORT_ENTRIES: u32 = 0x00d0_8210;
const MOTION_KEYFRAMED: u32 = 4;
const SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
const WORLD_BLOCK_PENDING: u32 = 0x9c;
const WORLD_CRITICAL_ALLOWED: u32 = 0x9d;
const WORLD_LOCK_COUNT: u32 = 0x94;
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_STEP_TIME: u32 = 0x1d0;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
fn run_pending_operations(e: &mut Engine, world: u32) {
    if e.mem.u32(world + WORLD_PENDING_OPERATIONS) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
        );
    }
    if e.mem.u32(world + WORLD_PENDING_QUEUE_COUNT) == 1
        && e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS) != 0
    {
        typed_call!(
            FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
        );
    }
}
const WORLD_PENDING_BODY_OPERATIONS: u32 = 0x90;
const WORLD_PENDING_OPERATIONS: u32 = 0x8c;
const WORLD_PENDING_QUEUE_COUNT: u32 = 0xa4;
// Typed from 00cb3ee0
pub fn hkp_world_operation_util_remove_attached_agents_connecting_the_entity_and_a_fixed_partner_entity_plus(
    e: &mut Engine,
    island_track: Ptr,
    entity: Ptr,
    fixed_partner_track: Ptr,
    new_type: u32,
) {
    let entity_addr = entity.addr();
    let entries = e
        .call(
            LINKED_COLLIDABLE_ENTRIES,
            &args![entity_addr + ENTITY_COLLIDABLE],
        )
        .u32();
    let mut index = 0i32;
    while index < e.mem.i32(entries + 4) {
        let entry = e
            .mem
            .u32(entries)
            .wrapping_add((index as u32).wrapping_mul(8));
        let partner = e.mem.u32(entry + 4);
        let owner = partner.wrapping_add(e.mem.i8(partner + 0x10) as i32 as u32);
        if e.mem.u8(owner + ENTITY_MOTION_TYPE) as u32 == MOTION_FIXED {
            let agent = e.mem.u32(entry);
            e.call(
                AGENT_COPY_AND_RELINK_ENTRY,
                &args![fixed_partner_track.addr(), agent],
            );
            e.call(AGENT_DEALLOCATE_ENTRY, &args![island_track.addr(), agent]);
        } else if new_type == MOTION_FIXED {
            let agent = e.mem.u32(entry);
            let entity_island = e.mem.u32(entity_addr + ENTITY_ISLAND);
            let owner_island = e.mem.u32(owner + ENTITY_ISLAND);
            let found = e
                .call(
                    AGENT_UTIL_GET_ISLAND_FROM_ENTRY,
                    &args![agent, entity_island, owner_island],
                )
                .u32();
            if found == e.mem.u32(entity_addr + ENTITY_ISLAND) {
                let agent = e.mem.u32(entry);
                let owner_island = e.mem.u32(owner + ENTITY_ISLAND);
                e.call(
                    AGENT_COPY_AND_RELINK_ENTRY,
                    &args![owner_island + ISLAND_AGENT_TRACK, agent],
                );
                e.call(AGENT_DEALLOCATE_ENTRY, &args![island_track.addr(), agent]);
            }
        }
        index += 1;
    }
}

// Typed from 00cb4790
pub fn takes_over_the_actions_of_the_fixed_island(
    e: &mut Engine,
    world: Ptr,
    entity: Ptr,
    out: Ptr,
) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    if e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let actions = e.mem.u32(entity_addr + ENTITY_ACTIONS);
        let action = e.mem.u32(actions + index * 4);
        if e.mem.u32(action + 0xc) == e.mem.u32(world_addr + WORLD_FIXED_ISLAND) {
            push_word(e, out.addr(), action);
            e.call(ADD_REFERENCE, &args![action]);
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            e.call(ISLAND_REGISTER_ACTION, &args![island, action]);
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            let flags = e.mem.u8(island + ISLAND_FLAGS_25);
            e.mem
                .set_u8(island + ISLAND_FLAGS_25, (flags & 0xdf) | 0x10);
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            mark_island_dirty(e, world_addr, island);
        }
        index += 1;
        if index >= e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) as u32 {
            break;
        }
    }
}

// Typed from 00cb5000
pub fn removes_masters_then_slaves_last_first(e: &mut Engine, entity: Ptr, out: Ptr) {
    let entity_addr = entity.addr();
    let world = e.mem.u32(entity_addr + ENTITY_WORLD);
    let mut index = e.mem.u16(entity_addr + 0xb0) as i32 - 1;
    while index >= 0 {
        let data = e.mem.u32(entity_addr + 0xac);
        let constraint = e.mem.u32(data.wrapping_add(index as u32 * 0x30));
        e.call(ADD_REFERENCE, &args![constraint]);
        e.call(0x00cb_3dd0, &args![world, constraint, 0u32]);
        push_word(e, out.addr(), constraint);
        index -= 1;
    }
    let mut index = e.mem.i32(entity_addr + 0xb8) - 1;
    while index >= 0 {
        let data = e.mem.u32(entity_addr + 0xb4);
        let constraint = e.mem.u32(data.wrapping_add(index as u32 * 4));
        e.call(ADD_REFERENCE, &args![constraint]);
        e.call(0x00cb_3dd0, &args![world, constraint, 0u32]);
        push_word(e, out.addr(), constraint);
        index -= 1;
    }
}

// Typed from 00cb5dd0
pub fn moves_actions_that_involve_only_fixed_entities(
    e: &mut Engine,
    world: Ptr,
    entity: Ptr,
    out: Ptr,
) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
    // The inline array (data, size, capacity-and-flags, 16 words of storage). The exe's frame
    // (`SUB ESP,0x50`, four pushes): 0x60 bytes, the array at +0x14 with its storage at +0x20
    // (00cb5de8).
    e.with_stack(0x60, |e, frame| {
        let list = frame.addr() + 0x14;
        inplace_array_init(e, list);
        if e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) != 0 {
            let mut index = 0u32;
            loop {
                let actions = e.mem.u32(entity_addr + ENTITY_ACTIONS);
                let action = e.mem.u32(actions + index * 4);
                e.vcall(action, 0x10, &args![list]);
                let count = e.mem.i32(list + 4);
                let data = e.mem.u32(list);
                let mut only_fixed_or_this = true;
                let mut position = 0i32;
                while position < count {
                    let other = e.mem.u32(data.wrapping_add(position as u32 * 4));
                    if e.mem.u8(other + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                        && other != entity_addr
                    {
                        only_fixed_or_this = false;
                        break;
                    }
                    position += 1;
                }
                if only_fixed_or_this {
                    push_word(e, out.addr(), action);
                    e.call(ADD_REFERENCE, &args![action]);
                    e.call(ISLAND_REGISTER_ACTION, &args![island, action]);
                    let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                    e.mem
                        .set_u8(island + ISLAND_FLAGS_25, (flags & 0xdf) | 0x10);
                    mark_island_dirty(e, world_addr, island);
                }
                index += 1;
                if index >= e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) as u32 {
                    break;
                }
            }
        }
        array_free_storage(e, list, 4);
    });
}

// Typed from 00cb5f50
pub fn hkp_world_operation_util_add_actions_to_entitys_island(
    e: &mut Engine,
    world: Ptr,
    entity: Ptr,
    actions: Ptr,
) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
    // The exe's frame (`SUB ESP,0x4c`, four pushes): 0x5c bytes, the action's entity array at
    // +0x10 with its storage at +0x1c (00cb5f6d).
    e.with_stack(0x5c, |e, frame| {
        let list = frame.addr() + 0x10;
        inplace_array_init(e, list);
        if e.mem.i32(actions.addr() + 4) > 0 {
            let mut index = 0u32;
            loop {
                let data = e.mem.u32(actions.addr());
                let action = e.mem.u32(data + index * 4);
                let fixed_island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
                e.call(ISLAND_ADD_ACTION, &args![island, action]);
                e.call(REMOVE_REFERENCE, &args![action]);
                if island != fixed_island {
                    e.mem.set_u32(list + 4, 0);
                    e.vcall(action, 0x10, &args![list]);
                    let mut position = 0i32;
                    while position < e.mem.i32(list + 4) {
                        let other = e.mem.u32(e.mem.u32(list).wrapping_add(position as u32 * 4));
                        if other != entity_addr
                            && e.mem.u8(other + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                            && e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                            && e.mem.u32(other + ENTITY_ISLAND)
                                != e.mem.u32(entity_addr + ENTITY_ISLAND)
                        {
                            let other_world = e.mem.u32(other + ENTITY_WORLD);
                            e.call(0x00cb_5570, &args![other_world, other, entity_addr]);
                        }
                        position += 1;
                    }
                }
                index += 1;
                if index as i32 >= e.mem.i32(actions.addr() + 4) {
                    break;
                }
            }
        }
        array_free_storage(e, list, 4);
    });
}

// Typed from 00cb6f70
pub fn hkp_world_operation_util_set_rigid_body_motion_type(
    e: &mut Engine,
    entity: Ptr,
    new_type: u32,
    mode: u32,
    filter_update: u32,
) {
    let entity_addr = entity.addr();
    let old_type = e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32;
    if old_type == new_type {
        return;
    }
    if old_type == MOTION_FIXED {
        e.call(
            LINKED_COLLIDABLE_SORT_ENTRIES,
            &args![entity_addr + ENTITY_COLLIDABLE],
        );
        e.call(ENTITY_SORT_CONSTRAINTS_SLAVES, &args![entity_addr]);
    }
    let new_is_dynamic = !(new_type == MOTION_FIXED || new_type == MOTION_KEYFRAMED);
    let old_is_dynamic = !(old_type == MOTION_FIXED || old_type == MOTION_KEYFRAMED);
    if new_is_dynamic && !old_is_dynamic && e.mem.u32(entity_addr + 0x1f8) == 0 {
        return;
    }
    e.call(ADD_REFERENCE, &args![entity_addr]);
    let world = e.mem.u32(entity_addr + ENTITY_WORLD);
    if world == 0 || (old_type == MOTION_FIXED) == (new_type == MOTION_FIXED) {
        e.call(
            0x00cb_4230,
            &args![
                entity_addr,
                new_type,
                new_is_dynamic as u32,
                old_is_dynamic as u32,
                world
            ],
        );
        if world != 0 {
            typed_call!(
                FAMILY,
                0x00c9_46e0,
                crate::havok::hkpworld_k::update_collision_filter_on_entity(
                    e,
                    Ptr::new(world),
                    entity_addr,
                    filter_update as i32,
                    1u32
                )
            );
        }
    } else {
        // Frame: the constraints array 0 (inline, 16 words from 0xc), the actions array 0x50
        // (inline, from 0x5c), the agent track 0xa0 (0x200, then an inline array of one word
        // from 0xa4), the collision entries array 0xc0, the entity slot 0xd0.
        let frame = e.mem.alloc(0x100);
        let constraints = frame;
        let actions = frame + 0x50;
        let track = frame + 0xa0;
        let entries = frame + 0xc0;
        inplace_array_init(e, constraints);
        inplace_array_init(e, actions);
        e.mem.set_u32(track, 0x200);
        e.mem.set_u32(track + 4, track + 0x10);
        e.mem.set_u32(track + 8, 0);
        e.mem.set_u32(track + 0xc, 0x8000_0001);
        e.mem.set_u8(world + WORLD_BLOCK_PENDING, 1);
        e.mem.set_u8(world + WORLD_CRITICAL_ALLOWED, 0);
        typed_call!(
            FAMILY,
            0x00cb_5000,
            crate::havok::object_ops::hkpworldoperationutil::removes_masters_then_slaves_last_first(
                e,
                Ptr::new(entity_addr),
                Ptr::new(constraints)
            )
        );
        if new_type == MOTION_FIXED {
            typed_call!(FAMILY,0x00cb_5dd0, crate::havok::object_ops::hkpworldoperationutil::moves_actions_that_involve_only_fixed_entities(e, Ptr::new(world), Ptr::new(entity_addr), Ptr::new(actions)));
        } else {
            typed_call!(FAMILY,0x00cb_4790, crate::havok::object_ops::hkpworldoperationutil::takes_over_the_actions_of_the_fixed_island(e, Ptr::new(world), Ptr::new(entity_addr), Ptr::new(actions)));
        }
        let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
        typed_call!(FAMILY,0x00cb_3ee0, crate::havok::object_ops::hkpworldoperationutil::hkp_world_operation_util_remove_attached_agents_connecting_the_entity_and_a_fixed_partner_entity_plus(e, Ptr::new(island + ISLAND_AGENT_TRACK), Ptr::new(entity_addr), Ptr::new(track), new_type));
        if old_type != MOTION_FIXED {
            let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
            if e.mem.i32(island + ISLAND_ENTITY_COUNT) > 2 {
                let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                e.mem.set_u8(island + ISLAND_FLAGS_25, (flags & 0xfd) | 1);
            }
        }
        e.call(0x00cb_4740, &args![world, entity_addr]);
        e.call(
            0x00cb_4230,
            &args![
                entity_addr,
                new_type,
                new_is_dynamic as u32,
                old_is_dynamic as u32,
                world
            ],
        );
        e.call(0x00cb_4640, &args![world, entity_addr, mode]);
        typed_call!(FAMILY,0x00cb_5f50, crate::havok::object_ops::hkpworldoperationutil::hkp_world_operation_util_add_actions_to_entitys_island(e, Ptr::new(world), Ptr::new(entity_addr), Ptr::new(actions)));
        e.mem.set_u8(world + WORLD_CRITICAL_ALLOWED, 1);
        e.mem.set_u32(entries, 0);
        e.mem.set_u32(entries + 4, 0);
        e.mem.set_u32(entries + 8, 0x8000_0000);
        let mut index = 0i32;
        while index < e.mem.i32(constraints + 4) {
            let data = e.mem.u32(constraints);
            let constraint = e.mem.u32(data.wrapping_add(index as u32 * 4));
            e.call(0x00cb_3ca0, &args![world, constraint, 0u32]);
            e.call(REMOVE_REFERENCE, &args![constraint]);
            index += 1;
        }
        if new_type != MOTION_FIXED {
            e.call(
                LINKED_COLLIDABLE_GET_ENTRIES_SORTED,
                &args![entity_addr + ENTITY_COLLIDABLE, entries],
            );
            let mut index = 0i32;
            while index < e.mem.i32(entries + 4) {
                let data = e.mem.u32(entries);
                let partner = e.mem.u32(data.wrapping_add(index as u32 * 8 + 4));
                let owner = partner.wrapping_add(e.mem.i8(partner + 0x10) as i32 as u32);
                if e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                    && e.mem.u8(owner + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                    && e.mem.u32(entity_addr + ENTITY_ISLAND) != e.mem.u32(owner + ENTITY_ISLAND)
                {
                    let entity_world = e.mem.u32(entity_addr + ENTITY_WORLD);
                    e.call(0x00cb_5570, &args![entity_world, entity_addr, owner]);
                }
                index += 1;
            }
        }
        let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
        e.call(
            AGENT_APPEND_TRACK,
            &args![island + ISLAND_AGENT_TRACK, track],
        );
        if new_type == MOTION_FIXED {
            let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
            e.call(
                FREEZE_MOTION_STATE,
                &args![step_time, entity_addr + ENTITY_MOTION_STATE],
            );
            add_word(e, world + WORLD_LOCK_COUNT, 1);
            e.mem.set_u32(frame + 0xd0, entity_addr);
            let simulation = e.mem.u32(world + WORLD_SIMULATION);
            e.vcall(simulation, 0x20, &args![frame + 0xd0, 1u32, world, 7u32]);
            e.call(
                SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE,
                &args![frame + 0xd0, 1u32, world],
            );
            let entity_world = e.mem.u32(entity_addr + ENTITY_WORLD);
            typed_call!(
                FAMILY,
                0x00d0_17b0,
                crate::havok::callbacks::fire_inactive_entity_moved(
                    e,
                    Ptr::new(entity_world),
                    entity_addr
                )
            );
            add_word(e, world + WORLD_LOCK_COUNT, u32::MAX);
        }
        typed_call!(
            FAMILY,
            0x00c9_46e0,
            crate::havok::hkpworld_k::update_collision_filter_on_entity(
                e,
                Ptr::new(world),
                entity_addr,
                filter_update as i32,
                1u32
            )
        );
        e.mem.set_u8(world + WORLD_BLOCK_PENDING, 0);
        if e.mem.u32(world + WORLD_LOCK_COUNT) == 0 {
            run_pending_operations(e, world);
        }
        array_free_storage(e, entries, 8);
        array_free_storage(e, track + 4, 4);
        array_free_storage(e, actions, 4);
        array_free_storage(e, constraints, 4);
        e.mem.free(frame);
    }
    e.call(REMOVE_REFERENCE, &args![entity_addr]);
}
