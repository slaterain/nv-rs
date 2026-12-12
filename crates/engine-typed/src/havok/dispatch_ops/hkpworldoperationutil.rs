use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WORLD_CONSTRAINT_UTIL_ADD: u32 = 0x00d2_7ac0;
const WORLD_LOCK_COUNT: u32 = 0x94;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
fn release_critical_lock(e: &mut Engine, world: u32) {
    if add_word(e, world + WORLD_LOCK_COUNT, u32::MAX) == 0
        && e.mem.u8(world + WORLD_BLOCK_PENDING) == 0
    {
        run_pending_operations(e, world);
    }
}
const WORLD_BLOCK_PENDING: u32 = 0x9c;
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
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const WORLD_MIN_ISLAND_SIZE: u32 = 0xb4;
const WORLD_WANT_ISLANDS: u32 = 0xc8;
const WORLD_CONSTRAINT_LISTENERS_SIZE: u32 = 0x144;
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_UNIQUE_ID: u32 = 0xd4;
const ENTITY_WORLD: u32 = 0x08;
const ISLAND_BYTE_24: u32 = 0x24;
const ISLAND_CONSTRUCTOR: u32 = 0x00d0_7830;
const ISLAND_INDEX: u32 = 0x20;
const MOTION_FIXED: u32 = 5;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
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
const ENTITY_ISLAND: u32 = 0xcc;
const UNION_FIND_REINDEX: u32 = 0x00d2_82c0;
fn entity_rank(e: &Engine, world: u32, entity: u32) -> i32 {
    let mut second = i32::from(e.mem.u16(entity + ENTITY_RANK_WORD_SECOND));
    if i32::from(e.mem.u8(world + WORLD_RANK_BYTE_SECOND)) == second >> 14 {
        second >>= 7;
    }
    let mut first = i32::from(e.mem.u16(entity + ENTITY_RANK_WORD_FIRST));
    if i32::from(e.mem.u8(world + WORLD_RANK_BYTE_FIRST)) == first >> 14 {
        first >>= 7;
    }
    (second & 0x7f).max(first & 0x7f)
}
fn union_find_entry(e: &Engine, union_find: u32, index: u32) -> u32 {
    let inner = e.mem.u32(union_find);
    let data = e.mem.u32(inner);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
fn word_at(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(4))
}
const ENTITY_RANK_WORD_FIRST: u32 = 0xea;
const ENTITY_RANK_WORD_SECOND: u32 = 0xec;
const WORLD_RANK_BYTE_FIRST: u32 = 0x305;
const WORLD_RANK_BYTE_SECOND: u32 = 0x306;
const ENTITY_MASTER_COUNT: u32 = 0xb0;
const WORLD_RANKING_ENABLED: u32 = 0xd5;
fn mark_island_dirty(e: &mut Engine, world: u32, island: u32) {
    if e.mem.u16(island + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST {
        let dirty_count = e.mem.u16(world + WORLD_DIRTY_ISLANDS + 4);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, dirty_count);
        push_word(e, world + WORLD_DIRTY_ISLANDS, island);
    }
}
const INTERNAL_MERGE_TWO_ISLANDS: u32 = 0x00cb_4c60;
const ENTITY_COLLIDABLE: u32 = 0x10;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_DISPATCHER: u32 = 0x64;
const WORLD_SIMULATION: u32 = 0x08;
fn scratch_array_create(e: &mut Engine, array: u32, world: u32) {
    let capacity = e.mem.u32(world + WORLD_BROAD_PHASE_QUERY_SIZE);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let saved = e.mem.u32(router);
    let bytes = capacity.wrapping_mul(8).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, bytes.wrapping_add(saved));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    e.mem.set_u32(array + 0xc, saved);
}
fn scratch_array_destroy(e: &mut Engine, array: u32) {
    let saved = e.mem.u32(array + 0xc);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    array_free_storage(e, array, 8);
}
const WORLD_BROAD_PHASE_QUERY_SIZE: u32 = 0x338;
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
fn sort_compare(e: &mut Engine, compare: u32, slot: u32, a: u32, b: u32) -> bool {
    let result = e.call(compare, &args![slot, a, b]).u32();
    e.mem.u8(result) != 0
}
// Typed from 00cb3ca0
pub fn hkp_world_operation_util_add_constraint_immediately(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
    notify: u32,
) -> Ptr {
    let world_addr = world.addr();
    add_word(e, world_addr + WORLD_LOCK_COUNT, 1);
    e.call(
        WORLD_CONSTRAINT_UTIL_ADD,
        &args![world_addr, constraint.addr()],
    );
    if notify != 0 {
        typed_call!(
            FAMILY,
            0x00d0_0960,
            crate::havok::callbacks::fire_constraint_added(
                e,
                Ptr::new(world_addr),
                constraint.addr()
            )
        );
    }
    release_critical_lock(e, world_addr);
    constraint
}

// Typed from 00cb3d10
pub fn find_small_sparse_active_island(
    e: &mut Engine,
    world: Ptr,
    array: Ptr,
    extra: i32,
    skip: Ptr,
) -> Ptr {
    let world_addr = world.addr();
    let minimum = e.mem.i32(world_addr + WORLD_MIN_ISLAND_SIZE);
    if extra >= minimum || e.mem.u8(world_addr + WORLD_WANT_ISLANDS) == 0 {
        return Ptr::new(0);
    }
    let size = e.mem.i32(array.addr() + 4);
    let below_window = size.wrapping_sub(0x14);
    let lowest = if below_window < 0 { 0 } else { below_window };
    let data = e.mem.u32(array.addr());
    let mut index = size.wrapping_sub(1);
    while index >= lowest {
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if island != skip.addr() {
            let entities = e.mem.i32(island + ISLAND_ENTITY_COUNT);
            let constraints = e.mem.i32(island + ISLAND_CONSTRAINT_COUNT);
            let island_size = if entities > constraints {
                entities
            } else {
                constraints
            };
            if e.mem.u8(island + ISLAND_FLAGS_26) & 0xc != 0
                && island_size.wrapping_add(extra) < minimum
            {
                let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                e.mem.set_u8(island + ISLAND_FLAGS_25, (flags & 0xf7) | 4);
                return Ptr::new(island);
            }
        }
        index -= 1;
    }
    Ptr::new(0)
}

// Typed from 00cb3dd0
pub fn hkp_world_operation_util_remove_constraint_immediately(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
    notify: u32,
) {
    let world_addr = world.addr();
    let constraint_addr = constraint.addr();
    let owner = e.mem.u32(constraint_addr + 8);
    let flags = e.mem.u8(owner + ISLAND_FLAGS_25);
    e.mem.set_u8(owner + ISLAND_FLAGS_25, (flags & 0xfd) | 1);
    let locked = e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0;
    if !locked {
        e.mem.set_u32(world_addr + WORLD_LOCK_COUNT, 1);
    }
    if notify != 0 && e.mem.u32(world_addr + WORLD_CONSTRAINT_LISTENERS_SIZE) != 0 {
        typed_call!(
            FAMILY,
            0x00d0_0a00,
            crate::havok::callbacks::fire_constraint_removed(
                e,
                Ptr::new(world_addr),
                constraint_addr
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d2_7820,
        crate::havok::sdk::hkpworldconstraintutil::hkp_world_constraint_util_remove_constraint(
            e,
            Ptr::new(constraint_addr)
        )
    );
    if !locked {
        release_critical_lock(e, world_addr);
    }
}

// Typed from 00cb3fd0
pub fn hkp_world_operation_util_remove_island_from_dirty_list(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
) {
    let index = e.mem.u16(island.addr() + ISLAND_DIRTY_INDEX);
    if index != NOT_IN_DIRTY_LIST {
        let data = e.mem.u32(world.addr() + WORLD_DIRTY_ISLANDS);
        e.mem.set_u32(data + index as u32 * 4, 0);
        e.mem
            .set_u16(island.addr() + ISLAND_DIRTY_INDEX, NOT_IN_DIRTY_LIST);
    }
}

// Typed from 00cb4640
pub fn hkp_world_operation_util_add_entity_si(e: &mut Engine, world: Ptr, entity: Ptr, mode: u32) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    e.mem.set_u32(entity_addr + ENTITY_WORLD, world_addr);
    if e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 == MOTION_FIXED {
        let fixed = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
        typed_call!(FAMILY,0x00d0_7420, crate::havok::record_ops::hkpsimulationisland::hkp_simulation_island_internal_add_entity(e, Ptr::new(fixed), Ptr::new(entity_addr)));
        return;
    }
    let island;
    if e.mem.u8(world_addr + WORLD_WANT_ISLANDS) == 0 {
        let active = e.mem.u32(world_addr + WORLD_ACTIVE_ISLANDS);
        island = e.mem.u32(active);
    } else {
        let sparse = mode == 1;
        let list;
        if sparse {
            list = world_addr + WORLD_ACTIVE_ISLANDS;
            let found = typed_call!(
                FAMILY,
                0x00cb_3d10,
                crate::havok::dispatch_ops::hkpworldoperationutil::find_small_sparse_active_island(
                    e,
                    Ptr::new(world_addr),
                    Ptr::new(list),
                    4u32 as i32,
                    Ptr::new(0u32)
                )
            )
            .addr();
            if found != 0 {
                typed_call!(FAMILY,0x00d0_7420, crate::havok::record_ops::hkpsimulationisland::hkp_simulation_island_internal_add_entity(e, Ptr::new(found), Ptr::new(entity_addr)));
                return;
            }
        } else {
            list = world_addr + WORLD_INACTIVE_ISLANDS;
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![0x6cu32]).u32();
        e.mem.set_u16(block + 4, 0x6c);
        island = e.call(ISLAND_CONSTRUCTOR, &args![block, world_addr]).u32();
        let flag = u8::from(sparse);
        let old = e.mem.u8(island + ISLAND_FLAGS_26);
        e.mem.set_u8(
            island + ISLAND_FLAGS_26,
            (((flag << 2) | (old & 0xf3)) & 0xfc) | flag,
        );
        let count = e.mem.u16(list + 4);
        e.mem.set_u16(island + ISLAND_INDEX, count);
        e.mem
            .set_u8(island + ISLAND_BYTE_24, count.to_le_bytes()[0]);
        push_word(e, list, island);
    }
    typed_call!(
        FAMILY,
        0x00d0_7420,
        crate::havok::record_ops::hkpsimulationisland::hkp_simulation_island_internal_add_entity(
            e,
            Ptr::new(island),
            Ptr::new(entity_addr)
        )
    );
    let id = e.mem.u8(entity_addr + ENTITY_UNIQUE_ID);
    e.mem.set_u8(island + ISLAND_BYTE_24, id);
}

// Typed from 00cb4740
pub fn hkp_world_operation_util_remove_entity_si(e: &mut Engine, world: Ptr, entity: Ptr) {
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
    e.mem.set_u32(entity_addr + ENTITY_WORLD, 0);
    typed_call!(FAMILY,0x00d0_71b0, crate::havok::record_ops::hkpsimulationisland::remove_entity_moves_the_last_one_into_its_slot(e, Ptr::new(island), Ptr::new(entity_addr)));
    if e.mem.u16(island + ISLAND_INDEX) != 0xffff
        && e.mem.u32(island + ISLAND_ENTITY_COUNT) == 0
        && e.mem.u8(world.addr() + WORLD_WANT_ISLANDS) != 0
    {
        e.call(0x00cb_4000, &args![world.addr(), island]);
        e.vcall(island, 0, &args![1u32]);
    }
}

// Typed from 00cb4890
pub fn marking_numbers_the_marked_groups_and_reindexes(
    e: &mut Engine,
    entities: u32,
    union_find: u32,
    world: u32,
    parents: u32,
    group_flags: u32,
) {
    let count = e.mem.i32(parents + 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let marks = e.mem.u32(router);
    let size = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(marks));
    for index in 0..count.max(0) as u32 {
        e.mem.set_u32(marks + index * 4, 0);
    }
    let mut index = 0i32;
    while index < e.mem.i32(entities + 4) {
        let data = e.mem.u32(entities);
        let entity = e.mem.u32(word_at(data, index));
        if entity_rank(e, world, entity) <= 5 {
            let group = union_find_entry(e, union_find, index as u32);
            e.mem.set_u32(word_at(marks, group as i32), 1);
        }
        index += 1;
    }
    let flags = e.mem.u32(group_flags);
    e.mem.set_u8(flags, 1);
    let mut next = 1u32;
    for index in 0..count.max(0) {
        let slot = word_at(marks, index);
        if e.mem.u32(slot) != 0 {
            e.mem.set_u32(slot, 0);
        } else {
            e.mem.set_u32(slot, next);
            let flags = e.mem.u32(group_flags);
            e.mem.set_u8(flags.wrapping_add(next), 0);
            next += 1;
        }
    }
    if (next as i32) <= count {
        let restored = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), marks);
            e.call(UNION_FIND_REINDEX, &args![union_find, slot, next, parents]);
            e.mem.u32(slot.addr())
        });
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, restored);
    } else {
        let flags = e.mem.u32(group_flags);
        e.mem.set_u8(flags, 0);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, marks);
    }
}

// Typed from 00cb49e0
pub fn splitting_merges_light_groups_without_ranking(
    e: &mut Engine,
    world: u32,
    union_find: u32,
    entities: u32,
    parents: u32,
    group_flags: u32,
) {
    let count = e.mem.i32(parents + 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let weights = e.mem.u32(router);
    let size = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(weights));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let marks = e.mem.u32(router);
    e.mem.set_u32(router, size.wrapping_add(marks));
    for index in 0..count.max(0) {
        e.mem.set_u32(word_at(marks, index), 0);
        e.mem.set_u32(word_at(weights, index), 0);
    }
    let ranked = e.mem.u8(world + WORLD_RANKING_ENABLED) != 0;
    let mut index = 0i32;
    while index < e.mem.i32(entities + 4) {
        let data = e.mem.u32(entities);
        let entity = e.mem.u32(word_at(data, index));
        let group = union_find_entry(e, union_find, index as u32);
        if !ranked || entity_rank(e, world, entity) <= 5 {
            e.mem.set_u32(word_at(marks, group as i32), 1);
        }
        let weight = u32::from(e.mem.u16(entity + ENTITY_MASTER_COUNT)).max(1);
        add_word(e, word_at(weights, group as i32), weight);
        index += 1;
    }
    for index in 0..count.max(0) {
        if e.mem.u32(word_at(marks, index)) == 0 {
            e.mem.set_u32(word_at(weights, index), 0xffff_ffff);
        }
    }
    let mut next_group = 0i32;
    if count > 0 {
        let mut weight_cursor = weights;
        let mut mark_cursor = marks;
        let mut first_later = 1i32;
        let mut remaining = count;
        loop {
            let mut running = e.mem.i32(weight_cursor);
            if running != -2 {
                let group = next_group;
                next_group += 1;
                let flags = e.mem.u32(group_flags);
                e.mem.set_u8(flags.wrapping_add(group as u32), 0);
                e.mem.set_i32(mark_cursor, group);
                if running >= 0 && first_later < count {
                    let mut later = first_later;
                    let mut cursor = weight_cursor + 4;
                    loop {
                        let limit = e.mem.i32(world + WORLD_MIN_ISLAND_SIZE);
                        if running.wrapping_add(10) >= limit {
                            break;
                        }
                        let other = e.mem.i32(cursor);
                        if other >= 0 {
                            let total = other.wrapping_add(running);
                            if total < limit {
                                let flags = e.mem.u32(group_flags);
                                e.mem.set_u8(flags.wrapping_add(group as u32), 1);
                                let mark = marks.wrapping_sub(weights).wrapping_add(cursor);
                                e.mem.set_i32(mark, group);
                                running = total;
                                e.mem.set_i32(cursor, -2);
                            }
                        }
                        later += 1;
                        cursor += 4;
                        if later >= count {
                            break;
                        }
                    }
                }
            }
            mark_cursor += 4;
            first_later += 1;
            weight_cursor += 4;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let restored = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), marks);
        e.call(
            UNION_FIND_REINDEX,
            &args![union_find, slot, next_group as u32, parents],
        );
        e.mem.u32(slot.addr())
    });
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, restored);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, weights);
}

// Typed from 00cb5420
pub fn hkp_world_operation_util_mark_island_inactive(e: &mut Engine, world: Ptr, island: Ptr) {
    let (world, island) = (world.addr(), island.addr());
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xf3);
    mark_island_dirty(e, world, island);
}

// Typed from 00cb5500
pub fn marks_and_lists_the_island(e: &mut Engine, world: Ptr, island: Ptr) {
    let island_addr = island.addr();
    let flags = e.mem.u8(island_addr + ISLAND_FLAGS_26);
    if flags & 0xc == 0 && flags & 3 != 0 {
        e.mem
            .set_u8(island_addr + ISLAND_FLAGS_26, (flags & 0xdf) | 0x10);
    }
    let flags = e.mem.u8(island_addr + ISLAND_FLAGS_26);
    e.mem
        .set_u8(island_addr + ISLAND_FLAGS_26, (flags & 0xf7) | 4);
    mark_island_dirty(e, world.addr(), island_addr);
}

// Typed from 00cb5570
pub fn hkp_world_operation_util_merge_islands(e: &mut Engine, world: Ptr, first: Ptr, second: Ptr) {
    let world_addr = world.addr();
    if e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0 {
        // The exe's frame (`SUB ESP,0xc`, two pushes): 0x14 bytes, the record at +0x8 (00cb559a).
        e.with_stack(0x14, |e, frame| {
            let record = frame.addr() + 8;
            e.mem.set_u8(record, 0xc);
            e.mem.set_u32(record + 4, first.addr());
            e.mem.set_u32(record + 8, second.addr());
            typed_call!(
                FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    Ptr::new(world_addr),
                    Ptr::new(record)
                )
            );
        });
    } else {
        let first_island = e.mem.u32(first.addr() + ENTITY_ISLAND);
        let second_island = e.mem.u32(second.addr() + ENTITY_ISLAND);
        e.call(
            INTERNAL_MERGE_TWO_ISLANDS,
            &args![world_addr, first_island, second_island],
        );
    }
}

// Typed from 00cb5c10
pub fn hkp_world_operation_util_remove_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) == 0 {
        return;
    }
    // The exe's frame (`SUB ESP,0x10`, four pushes): 0x20 bytes, the pair array at +0x10
    // (00cb5c46). The entity goes to the simulation through its own argument slot, +0x28 past
    // the return address at +0x20 (`LEA EDX,[ESP+0x34]` after three pushes, 00cb5c39).
    e.with_stack(0x2c, |e, frame| {
        let frame = frame.addr();
        let array = frame + 0x10;
        let entity_slot = frame + 0x28;
        e.mem.set_u32(frame + 0x24, world_addr);
        e.mem.set_u32(entity_slot, entity_addr);
        let simulation = e.mem.u32(world_addr + WORLD_SIMULATION);
        e.vcall(
            simulation,
            0x20,
            &args![entity_slot, 1u32, world_addr, 1u32],
        );
        scratch_array_create(e, array, world_addr);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x1c, &args![collidable + 0x14, array]);
        let count = e.mem.i32(array + 4);
        if count > 0 {
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(data), count));
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5d00
pub fn hkp_world_operation_util_remove_phantom_bp(e: &mut Engine, world: Ptr, phantom: Ptr) {
    let world_addr = world.addr();
    // The exe's frame (`SUB ESP,0x10`, three pushes): 0x1c bytes, the pair array at +0xc
    // (00cb5d12).
    e.with_stack(0x1c, |e, frame| {
        let array = frame.addr() + 0xc;
        scratch_array_create(e, array, world_addr);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x1c, &args![phantom.addr() + 0x24, array]);
        let count = e.mem.u32(array + 4);
        if count != 0 {
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(data), count as i32));
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb7460
pub fn answers_the_word_or_0x200(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    if key.wrapping_add(1) == e.mem.u32(this.addr() + 8) {
        e.mem.u32(this.addr())
    } else {
        0x200
    }
}

// Typed from 00cb74d0
pub fn hkp_constraint_owner_add_constraint_info(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    info: Ptr,
) {
    let internal = e.mem.u32(constraint.addr() + 0x30);
    if internal == 0 {
        return;
    }
    let owner = this.addr();
    let info = info.addr();
    let first = e.mem.i32(info);
    let current = e.mem.i32(owner + 8);
    let mut maximum = if current > first { current } else { first };
    e.mem.set_i32(owner + 8, maximum);
    let second = e.mem.i32(info + 4);
    if maximum <= second {
        maximum = second;
    }
    e.mem.set_i32(owner + 8, maximum);
    let (second_word, third_word, fourth_word) = (
        e.mem.u32(info + 4),
        e.mem.u32(info + 8),
        e.mem.u32(info + 0xc),
    );
    add_word(e, owner + 0xc, second_word);
    add_word(e, owner + 0x10, third_word);
    add_word(e, owner + 0x14, fourth_word);
    let fourth_sum = (e.mem.u16(internal + 0x18) as u32).wrapping_add(e.mem.u32(info + 0xc));
    let second_sum = (e.mem.u16(internal + 0x14) as u32).wrapping_add(e.mem.u32(info + 4));
    let third = e.mem.u16(info + 8);
    let counter = e.mem.u16(internal + 0x16).wrapping_add(third);
    e.mem.set_u16(internal + 0x16, counter);
    e.mem.set_u16(
        internal + 0x18,
        u16::from_le_bytes([fourth_sum.to_le_bytes()[0], fourth_sum.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        internal + 0x14,
        u16::from_le_bytes([second_sum.to_le_bytes()[0], second_sum.to_le_bytes()[1]]),
    );
    let counter = e.mem.u16(internal + 0x14) as i32;
    let current = e.mem.i32(owner + 8);
    e.mem
        .set_i32(owner + 8, if current > counter { current } else { counter });
}

// Typed from 00dd7d00
pub fn hk_algorithm_quick_sort_recursive_hkp_simulation_island(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    compare: u32,
) {
    visit_hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, array, low, high, compare)
}

fn visit_hk_algorithm_quick_sort_recursive_hkp_simulation_island(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    compare: u32,
) {
    e.with_stack(4, |e, slots| {
        let (first_slot, second_slot) = (slots.addr() + 2, slots.addr() + 3);
        let mut low = low;
        loop {
            let mut lower = low;
            let mut upper = high;
            let pivot = e.mem.u32(word_at(array, lower.wrapping_add(upper) >> 1));
            loop {
                let mut candidate = e.mem.u32(word_at(array, lower));
                while sort_compare(e, compare, first_slot, candidate, pivot) {
                    candidate = e.mem.u32(word_at(array, lower.wrapping_add(1)));
                    lower = lower.wrapping_add(1);
                }
                let mut candidate = e.mem.u32(word_at(array, upper));
                while sort_compare(e, compare, second_slot, pivot, candidate) {
                    candidate = e.mem.u32(word_at(array, upper.wrapping_sub(1)));
                    upper = upper.wrapping_sub(1);
                }
                if upper < lower {
                    break;
                }
                if upper != lower {
                    let at_lower = e.mem.u32(word_at(array, lower));
                    let at_upper = e.mem.u32(word_at(array, upper));
                    e.mem.set_u32(word_at(array, upper), at_lower);
                    e.mem.set_u32(word_at(array, lower), at_upper);
                }
                upper = upper.wrapping_sub(1);
                lower = lower.wrapping_add(1);
                if lower > upper {
                    break;
                }
            }
            if low < upper {
                visit_hk_algorithm_quick_sort_recursive_hkp_simulation_island(
                    e, array, low, upper, compare,
                );
            }
            low = lower;
            if lower >= high {
                break;
            }
        }
    });
}
