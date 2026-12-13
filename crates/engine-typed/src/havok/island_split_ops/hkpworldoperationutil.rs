use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SPLIT_FRAME_BYTES: u32 = 0x1c0;
fn split_simulation_island_body(
    e: &mut Engine,
    frame: u32,
    island: u32,
    world: u32,
    list: u32,
    extra: u32,
) {
    let union_find = frame + SPLIT_UNION_FIND;
    let union_find_array = frame + SPLIT_UNION_FIND_ARRAY;
    let sizes = frame + SPLIT_GROUP_SIZES;
    let flags_holder = frame + SPLIT_FLAGS_HOLDER;
    let entity_count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let router_start = e.mem.u32(router);
    let table_bytes = entity_count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem
        .set_u32(router, table_bytes.wrapping_add(router_start));
    e.mem.set_u32(union_find_array, router_start);
    let count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    typed_call!(FAMILY,0x00d2_7f70, crate::havok::collection_ops::support_92_constructor_makes_every_node_a_root::constructor_makes_every_node_a_root(e, Ptr::new(union_find), Ptr::new(union_find_array), count as i32));
    let nothing_to_split = typed_call!(
        FAMILY,
        0x00d0_74c0,
        crate::havok::sdk::hkpsimulationisland::pairs_entity_indexes_with_ids_in_the_first_pass(
            e, island, union_find
        )
    );
    if nothing_to_split {
        let flags = e.mem.u8(island + ISLAND_FLAGS_25);
        e.mem.set_u8(island + ISLAND_FLAGS_25, flags & 0xf3);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, router_start);
        return;
    }

    e.mem.set_u32(sizes, sizes + 0xc);
    e.mem.set_u32(sizes + 4, 0);
    e.mem.set_u32(sizes + 8, 0x8000_0020);
    typed_call!(FAMILY,0x00d2_8120, crate::havok::collection_ops::support_92_constructor_makes_every_node_a_root::numbering_groups_collects_their_sizes(e, Ptr::new(union_find), Ptr::new(sizes)));
    let groups = e.mem.u32(sizes + 4);

    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let flags = e.mem.u32(router);
    e.mem.set_u32(
        router,
        (groups.wrapping_add(0x80) & 0xffff_ff80).wrapping_add(flags),
    );
    e.mem.set_u32(flags_holder, flags);
    let marked = e.mem.u8(island + ISLAND_FLAGS_25) & ISLAND_FLAGS_MASK_MARKED != 0;
    let mut only_one_group = false;
    if marked {
        if e.mem.u8(world + WORLD_RANKING_ENABLED) == 0 {
            typed_call!(FAMILY,0x00cb_49e0, crate::havok::dispatch_ops::hkpworldoperationutil::splitting_merges_light_groups_without_ranking(e, world, union_find, island + ISLAND_ENTITIES, sizes, flags_holder));
        } else {
            typed_call!(FAMILY,0x00cb_4890, crate::havok::dispatch_ops::hkpworldoperationutil::marking_numbers_the_marked_groups_and_reindexes(e, island + ISLAND_ENTITIES, union_find, world, sizes, flags_holder));
            only_one_group = e.mem.u32(sizes + 4) == 1;
        }
    } else if e.mem.u32(world + WORLD_MIN_ISLAND_SIZE) == 0 {
        typed_call!(
            FAMILY,
            0x00cb_1280,
            crate::havok::callback_ops::hkstring::hk_string_mem_set(
                e,
                Ptr::new(flags),
                0u32 as i32,
                e.mem.u32(sizes + 4).wrapping_add(1)
            )
        );
    } else {
        typed_call!(FAMILY,0x00cb_49e0, crate::havok::dispatch_ops::hkpworldoperationutil::splitting_merges_light_groups_without_ranking(e, world, union_find, island + ISLAND_ENTITIES, sizes, flags_holder));
    }
    if only_one_group {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, flags);
        release_split_frame(e, sizes, union_find_array);
        return;
    }

    let picked = typed_call!(FAMILY,0x00d2_81b0, crate::havok::collection_ops::support_92_constructor_makes_every_node_a_root::moving_the_biggest_group_to_the_front_renumbers_the_nodes(e, Ptr::new(union_find), Ptr::new(sizes))) as u32;
    let at_picked = e.mem.u8(flags.wrapping_add(picked));
    let at_first = e.mem.u8(flags);
    e.mem.set_u8(flags, at_picked);
    e.mem.set_u8(flags.wrapping_add(picked), at_first);
    let group_sizes = e.mem.u32(sizes);
    let first_group_size = e.mem.u32(group_sizes);
    let old_count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let groups = e.mem.u32(sizes + 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if groups == 1 {
        e.mem.set_u32(router, flags);
        release_split_frame(e, sizes, union_find_array);
        return;
    }

    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        (groups.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top),
    );
    let islands = top;
    let marked_bit = (e.mem.u8(flags) != 0) as u8 * 4;
    let island_flags = e.mem.u8(island + ISLAND_FLAGS_25);
    e.mem.set_u8(
        island + ISLAND_FLAGS_25,
        island_flags ^ ((marked_bit ^ island_flags) & ISLAND_FLAGS_MASK_MARKED),
    );
    e.mem.set_u32(islands, island);
    let mut group = 1u32;
    while (group as i32) < (groups as i32) {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let block = e
            .vcall(allocator, ALLOCATOR_ALLOCATE, &args![0x6cu32])
            .u32();
        e.mem.set_u16(block + 4, 0x6c);
        let created = e.call(ISLAND_CONSTRUCTOR, &args![block, world]).u32();
        let created_flags = e.mem.u8(created + ISLAND_FLAGS_26);
        e.mem
            .set_u8(created + ISLAND_FLAGS_26, (created_flags & 0xf5) | 5);
        let marked_bit = (e.mem.u8(flags.wrapping_add(group)) != 0) as u8 * 4;
        let created_flags = e.mem.u8(created + ISLAND_FLAGS_25);
        e.mem.set_u8(
            created + ISLAND_FLAGS_25,
            created_flags ^ ((marked_bit ^ created_flags) & ISLAND_FLAGS_MASK_MARKED),
        );
        let list_size = e.mem.u16(list + 4);
        e.mem.set_u16(created + ISLAND_INDEX, list_size);
        push_word(e, list, created);
        e.mem.set_u32(islands + group * 4, created);
        let size_data = e.mem.u32(sizes);
        let group_size = e.mem.u32(size_data.wrapping_add(group * 4));
        let entities = created + ISLAND_ENTITIES;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = (e.mem.u32(entities + 8) & 0x3fff_ffff) as i32;
        if capacity < group_size as i32 {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(entities),
                    group_size as i32,
                    4u32 as i32
                )
            );
        }
        group += 1;
    }

    let old_entities = e.mem.u32(island + ISLAND_ENTITIES);
    let moving = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let entities_array = island + ISLAND_ENTITIES;
    if extra != 0 {
        typed_call!(
            FAMILY,
            0x00d9_ec10,
            crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                e,
                Ptr::new(entities_array),
                Ptr::new(extra)
            )
        );
        e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 0);
        let first_size = e.mem.u32(e.mem.u32(sizes));
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = (e.mem.u32(entities_array + 8) & 0x3fff_ffff) as i32;
        if capacity < first_size as i32 {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(entities_array),
                    first_size as i32,
                    4u32 as i32
                )
            );
        }
    } else {
        e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 0);
    }
    let mut index = 0u32;
    while (index as i32) < (moving as i32) {
        let union_find_values = e.mem.u32(union_find_array);
        let group = e.mem.u32(union_find_values.wrapping_add(index * 4));
        let target = e.mem.u32(islands.wrapping_add(group * 4));
        let entity = e.mem.u32(old_entities.wrapping_add(index * 4));
        e.mem.set_u32(entity + ENTITY_ISLAND, target);
        let position = e.mem.u32(target + ISLAND_ENTITY_COUNT);
        e.mem.set_u16(
            entity + ENTITY_INDEX_IN_ISLAND,
            u16::from_le_bytes([position.to_le_bytes()[0], position.to_le_bytes()[1]]),
        );
        let target_entities = e.mem.u32(target + ISLAND_ENTITIES);
        e.mem.set_u32(
            target_entities.wrapping_add(position.wrapping_mul(4)),
            entity,
        );
        e.mem
            .set_u32(target + ISLAND_ENTITY_COUNT, position.wrapping_add(1));
        if island != target {
            let mut record = e.mem.u32(entity + ENTITY_MASTERS);
            let mut done = 0u32;
            if 0 < e.mem.u16(entity + ENTITY_MASTERS_COUNT) {
                loop {
                    let owner = e.mem.u32(island + 8);
                    let first_counter = u32::from(e.mem.u16(record + 0x14));
                    let second_counter = u32::from(e.mem.u16(record + 0x16));
                    let third_counter = u32::from(e.mem.u16(record + 0x18));
                    add_word(e, island + ISLAND_CONSTRAINT_COUNT, u32::MAX);
                    let instance = e.mem.u32(record);
                    let linked = e.mem.u32(instance + 0x30);
                    if linked != 0 {
                        for (offset, counter) in [
                            (0xcu32, first_counter),
                            (0x10, second_counter),
                            (0x14, third_counter),
                        ] {
                            let value = e.mem.u32(island + offset).wrapping_sub(counter);
                            e.mem.set_u32(island + offset, value);
                        }
                        let linked = e.mem.u32(instance + 0x30);
                        for (offset, counter) in [
                            (0x16u32, second_counter),
                            (0x18, third_counter),
                            (0x14, first_counter),
                        ] {
                            let value =
                                e.mem.u16(linked + offset).wrapping_sub(u16::from_le_bytes([
                                    counter.to_le_bytes()[0],
                                    counter.to_le_bytes()[1],
                                ]));
                            e.mem.set_u16(linked + offset, value);
                        }
                    }
                    add_word(e, target + ISLAND_CONSTRAINT_COUNT, 1);
                    let instance = e.mem.u32(record);
                    e.mem.set_u32(instance + 8, target);
                    let info = e.mem.alloc(0x10);
                    e.mem.set_u32(info, owner);
                    e.mem.set_u32(info + 4, first_counter);
                    e.mem.set_u32(info + 8, second_counter);
                    e.mem.set_u32(info + 0xc, third_counter);
                    let instance = e.mem.u32(record);
                    typed_call!(FAMILY,0x00cb_74d0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_constraint_owner_add_constraint_info(e, Ptr::new(target), Ptr::new(instance), Ptr::new(info)));
                    e.mem.free(info);
                    done += 1;
                    record = record.wrapping_add(CONSTRAINT_RECORD_BYTES);
                    if (done as i32) >= i32::from(e.mem.u16(entity + ENTITY_MASTERS_COUNT)) {
                        break;
                    }
                }
            }
        }
        index += 1;
    }

    let fixed_island = e.mem.u32(world + WORLD_FIXED_ISLAND);
    let words_data = e.mem.u32(island + ISLAND_ARRAY_38);
    let words_count = e.mem.u32(island + ISLAND_ARRAY_38 + 4);
    e.mem.set_u32(island + ISLAND_ARRAY_38 + 4, 0);
    let entity_array = frame + SPLIT_ENTITY_ARRAY;
    let mut word_index = 0u32;
    while (word_index as i32) < (words_count as i32) {
        let item = e.mem.u32(words_data.wrapping_add(word_index * 4));
        if item != 0 {
            e.mem.set_u32(entity_array, entity_array + 0xc);
            e.mem.set_u32(entity_array + 4, 0);
            e.mem.set_u32(entity_array + 8, 0x8000_0010);
            e.vcall(item, CONSTRAINT_GET_ENTITIES, &args![entity_array]);
            let entity_total = e.mem.u32(entity_array + 4);
            let mut owner = 0u32;
            if (entity_total as i32) > 0 {
                let entity_data = e.mem.u32(entity_array);
                let mut at = 0u32;
                loop {
                    let entity = e.mem.u32(entity_data.wrapping_add(at * 4));
                    owner = e.mem.u32(entity + ENTITY_ISLAND);
                    if owner != fixed_island {
                        break;
                    }
                    at += 1;
                    if (at as i32) >= (entity_total as i32) {
                        break;
                    }
                }
            }
            free_stack_array(e, entity_array);
            e.mem.set_u32(item + 0xc, owner);
            e.mem.set_u32(entity_array, 0);
            e.mem.set_u32(entity_array + 8, 0x8000_0000);
            push_word(e, owner + ISLAND_ARRAY_38, item);
        }
        word_index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c9_11f0,
        crate::havok::hkpworld_a::lock_island_constraint_update(e, Ptr::new(world), island)
    );

    let few_remain =
        (old_count.wrapping_sub(first_group_size) as i32).wrapping_mul(8) < (old_count as i32);
    if few_remain {
        let track = island + ISLAND_TRACK_USED;
        let mut sector_index = 0u32;
        while (sector_index as i32) < (e.mem.u32(island + ISLAND_TRACK_SECTOR_COUNT) as i32) {
            let sectors = e.mem.u32(island + ISLAND_TRACK_SECTORS);
            let mut start = e.mem.u32(sectors.wrapping_add(sector_index * 4));
            let length = typed_call!(
                FAMILY,
                0x00cb_7460,
                crate::havok::dispatch_ops::hkpworldoperationutil::answers_the_word_or_0x200(
                    e,
                    Ptr::new(track),
                    sector_index
                )
            );
            let mut cursor = start;
            if start < length.wrapping_add(start) {
                loop {
                    let owner = agent_entry_island(e, cursor);
                    if owner == island {
                        cursor = cursor.wrapping_add(u32::from(e.mem.u8(cursor + 3)));
                    } else {
                        let offset = cursor.wrapping_sub(start);
                        typed_call!(FAMILY,0x00cf_eca0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_copy_and_relink_agent_entry(e, Ptr::new(owner + 0x58), Ptr::new(cursor)));
                        typed_call!(FAMILY,0x00cf_e020, crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_internal_deallocate_entry(e, Ptr::new(track), Ptr::new(cursor)));
                        if (sector_index as i32)
                            >= (e.mem.u32(island + ISLAND_TRACK_SECTOR_COUNT) as i32)
                        {
                            break;
                        }
                        let sectors = e.mem.u32(island + ISLAND_TRACK_SECTORS);
                        start = e.mem.u32(sectors.wrapping_add(sector_index * 4));
                        cursor = start.wrapping_add(offset);
                    }
                    let length = typed_call!(FAMILY,0x00cb_7460, crate::havok::dispatch_ops::hkpworldoperationutil::answers_the_word_or_0x200(e, Ptr::new(track), sector_index));
                    if cursor >= length.wrapping_add(start) {
                        break;
                    }
                }
            }
            sector_index += 1;
        }
    } else {
        let sector_array = frame + SPLIT_SECTOR_ARRAY;
        let storage = sector_array + 0xc;
        let used_word = sector_array + 0x20;
        e.mem.set_u32(sector_array, storage);
        e.mem.set_u32(sector_array + 4, 0);
        e.mem.set_u32(sector_array + 8, 0x8000_0001);
        e.mem.set_u32(used_word, SECTOR_BYTES);
        let sector_count = e.mem.u32(island + ISLAND_TRACK_SECTOR_COUNT) as i32;
        if sector_count == 1 {
            let sectors = e.mem.u32(island + ISLAND_TRACK_SECTORS);
            let only = e.mem.u32(sectors);
            e.mem.set_u32(storage, only);
            e.mem.set_u32(sector_array + 4, 1);
            e.mem.set_u32(island + ISLAND_TRACK_SECTOR_COUNT, 0);
        } else if sector_count > 1 {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = (e.mem.u32(sector_array + 8) & 0x3fff_ffff) as i32;
            if capacity < 2 {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(sector_array),
                        2u32 as i32,
                        4u32 as i32
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00d9_ec10,
                crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                    e,
                    Ptr::new(sector_array),
                    Ptr::new(island + ISLAND_TRACK_SECTORS)
                )
            );
        }
        let sector_total = e.mem.u32(sector_array + 4) as i32;
        let last_used = e.mem.u32(island + ISLAND_TRACK_USED);
        e.mem
            .set_u32(island + ISLAND_TRACK_USED, e.mem.u32(used_word));
        e.mem.set_u32(used_word, last_used);
        let mut sector_index = 0i32;
        while sector_index < sector_total {
            let sector_data = e.mem.u32(sector_array);
            let sector = e
                .mem
                .u32(sector_data.wrapping_add((sector_index as u32) * 4));
            sector_index += 1;
            let sector_bytes = if sector_index == (e.mem.u32(sector_array + 4) as i32) {
                e.mem.u32(used_word)
            } else {
                SECTOR_BYTES
            };
            let end = sector.wrapping_add(sector_bytes);
            let mut cursor = sector;
            if cursor < end {
                loop {
                    let owner = agent_entry_island(e, cursor);
                    typed_call!(FAMILY,0x00cf_eca0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_copy_and_relink_agent_entry(e, Ptr::new(owner + 0x58), Ptr::new(cursor)));
                    cursor = cursor.wrapping_add(u32::from(e.mem.u8(cursor + 3)));
                    if cursor >= end {
                        break;
                    }
                }
            }
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(
                allocator,
                ALLOCATOR_FREE_BLOCK,
                &args![sector, SECTOR_BYTES],
            );
            if sector_index >= (e.mem.u32(sector_array + 4) as i32) {
                break;
            }
        }
        free_stack_array(e, sector_array);
    }
    typed_call!(
        FAMILY,
        0x00c9_1230,
        crate::havok::hkpworld_a::unlock_island_constraint_update(e, Ptr::new(world), island)
    );

    let capacity_word = e.mem.u32(island + ISLAND_TRACK_CAPACITY);
    let track_sectors = island + ISLAND_TRACK_SECTORS;
    if (capacity_word as i32) >= 0 {
        let mut smeared = e.mem.u32(track_sectors + 4).wrapping_add(3);
        smeared |= smeared >> 16;
        smeared |= smeared >> 8;
        smeared |= smeared >> 4;
        smeared |= smeared >> 2;
        let wanted = ((smeared >> 1) | smeared).wrapping_add(1) as i32;
        if wanted < 1 {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_09d0,
                crate::havok::group_ops::hkarrayutil::hk_array_util_reduce(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(track_sectors),
                    4u32 as i32,
                    Ptr::new(track_sectors + 0xc),
                    1u32 as i32
                )
            );
        } else if wanted < (capacity_word & 0x3fff_ffff) as i32 {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_09d0,
                crate::havok::group_ops::hkarrayutil::hk_array_util_reduce(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(track_sectors),
                    4u32 as i32,
                    Ptr::new(0u32),
                    wanted
                )
            );
        }
    }
    let mut group = 1u32;
    while (group as i32) < (groups as i32) {
        let created = e.mem.u32(islands.wrapping_add(group * 4));
        let byte = e
            .mem
            .u8(island + ISLAND_BYTE_INDEX)
            .wrapping_add(group.to_le_bytes()[0]);
        e.mem.set_u8(created + ISLAND_BYTE_INDEX, byte);
        group += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, islands);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, flags);
    release_split_frame(e, sizes, union_find_array);
}
const ALLOCATOR_ALLOCATE: u32 = 0x04;
const ALLOCATOR_FREE_BLOCK: u32 = 0x08;
const CONSTRAINT_GET_ENTITIES: u32 = 0x10;
const CONSTRAINT_RECORD_BYTES: u32 = 0x30;
const ENTITY_INDEX_IN_ISLAND: u32 = 0xa8;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_MASTERS: u32 = 0xac;
const ENTITY_MASTERS_COUNT: u32 = 0xb0;
const ISLAND_ARRAY_38: u32 = 0x38;
const ISLAND_BYTE_INDEX: u32 = 0x24;
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_CONSTRUCTOR: u32 = 0x00d0_7830;
const ISLAND_ENTITIES: u32 = 0x48;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_FLAGS_MASK_MARKED: u8 = 0xc;
const ISLAND_INDEX: u32 = 0x20;
const ISLAND_TRACK_CAPACITY: u32 = 0x64;
const ISLAND_TRACK_SECTORS: u32 = 0x5c;
const ISLAND_TRACK_SECTOR_COUNT: u32 = 0x60;
const ISLAND_TRACK_USED: u32 = 0x58;
const SECTOR_BYTES: u32 = 0x200;
const SPLIT_ENTITY_ARRAY: u32 = 0x100;
const SPLIT_FLAGS_HOLDER: u32 = 0xc0;
const SPLIT_GROUP_SIZES: u32 = 0x20;
const SPLIT_SECTOR_ARRAY: u32 = 0x180;
const SPLIT_UNION_FIND: u32 = 0;
const SPLIT_UNION_FIND_ARRAY: u32 = 0x10;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_MIN_ISLAND_SIZE: u32 = 0xb4;
const WORLD_RANKING_ENABLED: u32 = 0xd5;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
fn agent_entry_island(e: &Engine, entry: u32) -> u32 {
    let island_behind = |collidable: u32| {
        let adjust = i32::from(e.mem.i8(collidable + 0x10)) as u32;
        e.mem
            .u32(collidable.wrapping_add(adjust).wrapping_add(0xcc))
    };
    let first = island_behind(e.mem.u32(entry + 0x10));
    if e.mem.u16(first + ISLAND_INDEX) == NOT_IN_DIRTY_LIST {
        island_behind(e.mem.u32(entry + 0x14))
    } else {
        first
    }
}
fn free_stack_array(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, ALLOCATOR_FREE_ARRAY, &args![data, bytes]);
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
fn release_split_frame(e: &mut Engine, sizes: u32, union_find_array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(sizes + 8);
    e.mem.set_u32(sizes + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(sizes);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, ALLOCATOR_FREE_ARRAY, &args![data, bytes]);
    }
    e.mem.set_u32(sizes, 0);
    let start = e.mem.u32(union_find_array);
    e.mem.set_u32(sizes + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, start);
}
const ALLOCATOR_FREE_ARRAY: u32 = 0x10;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
// Typed from 00cb6060
pub fn hkp_world_operation_util_split_simulation_island(
    e: &mut Engine,
    island: Ptr,
    world: Ptr,
    list: Ptr,
    extra: Ptr,
) {
    let frame = e.mem.alloc(SPLIT_FRAME_BYTES);
    split_simulation_island_body(
        e,
        frame,
        island.addr(),
        world.addr(),
        list.addr(),
        extra.addr(),
    );
    e.mem.free(frame);
}
