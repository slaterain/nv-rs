use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn build_task_collection(
    e: &mut Engine,
    task: u32,
    flag: u8,
    island: u32,
    (chunks, groups): (u32, u32),
    frame: u32,
) {
    profile_record(e, LABEL_TT_BUILD_JAC_TASK);
    let count = e.mem.u32(task + 0x4c);
    let entities = e.mem.u32(task + 0x48);
    let entities_end = entities.wrapping_add(count.wrapping_mul(4));
    let table_bytes = count.wrapping_mul(4);
    let array_low = frame + ARRAY_LOW;
    let array_high = frame + ARRAY_HIGH;
    for array in [array_low, array_high] {
        let wanted = e.mem.i32(task + 0x1c);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        reserve_pairs(e, array, wanted);
    }
    let constraint_count = e.mem.u32(task + 0x1c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let records = e.mem.u32(router);
    let records_size = constraint_count.wrapping_shl(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, records.wrapping_add(records_size));

    let mut entries = 0x40i32;
    if count as i32 > entries {
        loop {
            entries = entries.wrapping_add(entries);
            if entries >= count as i32 {
                break;
            }
        }
    }
    let map_bytes = (entries as u32).wrapping_mul(16);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let map_storage = e.vcall(allocator, 4, &args![map_bytes]).u32();
    let map = frame + ENTITY_MAP;
    e.call(MAP_CONSTRUCT, &args![map, map_storage, map_bytes]);
    if count as i32 > 0 {
        for index in 0..count {
            let entity = e.mem.u32(entities.wrapping_add(4 * index));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00cb_1870,
                crate::havok::map_storage_ops::hkmap::hk_map_base_u32_insert(
                    e,
                    Ptr::new(map),
                    Ptr::new(allocator),
                    entity,
                    index
                )
            );
        }
    }
    let none = frame + NO_ENTITY_CELL;
    let pair = frame + PAIR_RECORD;
    let mut all_flagged = 1u32;
    let mut offset = 0x80u32;
    let mut entity_index = 0u32;
    let mut cursor = entities;
    if cursor < entities_end {
        loop {
            let entity = e.mem.u32(cursor);
            if offset != e.mem.u32(entity + 0xa4) {
                e.mem.set_u32(entity + 0xa4, offset);
            }
            let mut constraint = e.mem.u32(entity + 0xac);
            offset = offset.wrapping_add(0x80);
            let end = constraint.wrapping_add(u32::from(e.mem.u16(entity + 0xb0)) * 0x30);
            while constraint < end {
                let own_side = u32::from(e.mem.u8(constraint + 0x1a));
                let other_side = 1u32.wrapping_sub(own_side);
                e.mem.set_u32(pair, constraint);
                e.mem.set_u16(
                    pair.wrapping_add(4 + 2 * own_side),
                    u16::from_le_bytes([
                        entity_index.to_le_bytes()[0],
                        entity_index.to_le_bytes()[1],
                    ]),
                );
                let other = e.mem.u32(constraint.wrapping_add(4 + 4 * other_side));
                let found = typed_call!(
                    FAMILY,
                    0x00cb_1930,
                    crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(
                        e,
                        Ptr::new(map),
                        other,
                        0xffffu32
                    )
                );
                e.mem.set_u16(
                    pair.wrapping_add(4 + 2 * other_side),
                    u16::from_le_bytes([found.to_le_bytes()[0], found.to_le_bytes()[1]]),
                );
                all_flagged &= u32::from(e.mem.u8(constraint + 0x1b) != 0);
                let array = if e.mem.u8(constraint + 0x13) < 4 {
                    array_low
                } else {
                    array_high
                };
                let at = e
                    .mem
                    .u32(array)
                    .wrapping_add(e.mem.u32(array + 4).wrapping_mul(8));
                if at != 0 {
                    let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
                    e.mem.set_u32(at, first);
                    e.mem.set_u32(at + 4, second);
                }
                let size = e.mem.u32(array + 4);
                e.mem.set_u32(array + 4, size.wrapping_add(1));
                constraint = constraint.wrapping_add(0x30);
            }
            entity_index = entity_index.wrapping_add(1);
            cursor = cursor.wrapping_add(4);
            if cursor >= entities_end {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(MAP_RELEASE, &args![map]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    e.vcall(allocator, 8, &args![map_storage, map_bytes]);
    profile_number(e, LABEL_MI_NUM_ENTITIES, count as i32);
    let constraints = e.mem.i32(task + 0x1c);
    profile_number(e, LABEL_MI_NUM_CONSTRAINTS, constraints);
    let jacobians = e.mem.i32(task + 0x10);
    profile_number(e, LABEL_MI_NUM_JACOBIANS, jacobians);
    let not_flagged = u8::from(all_flagged == 0);
    e.mem.set_u8(island + 0x59, not_flagged);
    e.mem.set_u8(island + 0x58, u8::from(not_flagged != 0));
    let make_groups = not_flagged == 0;
    e.mem.set_u16(groups + 4, 0);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let pending_base = e.mem.u32(router);
    e.mem.set_u32(router, pending_base.wrapping_add(0x480));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let table = e.vcall(allocator, 4, &args![table_bytes]).u32();
    let mut state = Collection {
        island,
        chunks,
        groups,
        records,
        records_used: 0,
        pending_base,
        pending: 0,
        sum_first: e.mem.u32(island + 0x3c),
        sum_second: e.mem.u32(island + 0x40),
        make_groups,
        last_group_pass: 0xffff_ffff,
        pass: 0xffff_ffff,
        previous_chunk: 0,
        last_group: 0,
        earlier_group: 0,
        earliest_group: 0,
        series_counter: groups + 4,
    };
    for phase in 0..2 {
        let array = if phase == 0 {
            state.previous_chunk = 0;
            array_low
        } else {
            array_high
        };
        if e.mem.u32(array + 4) == 0 {
            continue;
        }
        loop {
            if count as i32 > 0 {
                for index in 0..count {
                    e.mem.set_u32(table + 4 * index, 0);
                }
            }
            let data = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            state.pass = state.pass.wrapping_add(1);
            let mut group_number = 1u32;
            let end = data.wrapping_add(size.wrapping_mul(8));
            let mut read = data;
            let mut write = data;
            if read < end {
                loop {
                    e.mem.set_u32(none, 0);
                    let slot_first = table_slot(table, none, e.mem.u16(read + 4));
                    let slot_second = table_slot(table, none, e.mem.u16(read + 6));
                    if state.pending == 0x90 {
                        state.flush(e, 0x90);
                        group_number += u32::from(state.make_groups);
                    }
                    if flag != 0 && group_number as i32 > 1 {
                        while read < end {
                            let (first, second) = (e.mem.u32(read), e.mem.u32(read + 4));
                            e.mem.set_u32(write, first);
                            e.mem.set_u32(write + 4, second);
                            read = read.wrapping_add(8);
                            write = write.wrapping_add(8);
                        }
                        break;
                    }
                    let value_first = e.mem.u32(slot_first);
                    let free = (value_first == 0 || value_first == group_number) && {
                        let value_second = e.mem.u32(slot_second);
                        value_second == 0 || value_second == group_number
                    };
                    if free {
                        let at = state
                            .pending_base
                            .wrapping_add(state.pending.wrapping_mul(8));
                        if at != 0 {
                            let (first, second) = (e.mem.u32(read), e.mem.u32(read + 4));
                            e.mem.set_u32(at, first);
                            e.mem.set_u32(at + 4, second);
                        }
                        state.pending += 1;
                        e.mem.set_u32(slot_first, group_number);
                        e.mem.set_u32(slot_second, group_number);
                    } else {
                        let (first, second) = (e.mem.u32(read), e.mem.u32(read + 4));
                        e.mem.set_u32(write, first);
                        e.mem.set_u32(write + 4, second);
                        write = write.wrapping_add(8);
                    }
                    read = read.wrapping_add(8);
                    if read >= end {
                        break;
                    }
                }
            }
            if state.pending != 0 {
                let pending = state.pending;
                state.flush(e, pending);
            }
            let remaining = (write.wrapping_sub(data) as i32) >> 3;
            e.mem.set_u32(array + 4, remaining as u32);
            if remaining == 0 {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    e.vcall(allocator, 8, &args![table, table_bytes]);
    if state.make_groups {
        let counter = e.mem.u16(state.series_counter);
        state.close_series(e, counter);
        e.mem.set_u8(state.last_group + 0x1c, 1);
        let used = u32::from(e.mem.u16(island + 0x54));
        let start = used.wrapping_add(1).wrapping_shl(7);
        let base = e.mem.u32(island + 0x30);
        e.mem.set_u32(island + 0x34, start.wrapping_add(base));
        let groups_total =
            u16::from_le_bytes(((used >> 7) + 1).to_le_bytes()[..2].try_into().unwrap());
        e.mem.set_u16(island + 0x38, groups_total);
        e.mem.set_u16(island + 0x3a, groups_total);
    }
    e.mem.set_u32(chunks + 0xc, 0);
    e.mem.set_u32(chunks + 8, 0);
    if state.records_used != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let copies = e
            .vcall(allocator, 4, &args![state.records_used.wrapping_mul(8)])
            .u32();
        e.mem.set_u32(chunks + 0xc, state.records_used);
        e.mem.set_u32(chunks + 8, copies);
        for index in 0..state.records_used {
            let record = state.records + 16 * index;
            let (constraint, entry) = (e.mem.u32(record), e.mem.u32(record + 8));
            e.mem.set_u32(copies + 8 * index, constraint);
            e.mem.set_u32(copies + 8 * index + 4, entry);
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, pending_base);
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, records);

    for array in [array_high, array_low] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if capacity & NOT_OWNED == 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(8)],
            );
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
    }
    profile_record(e, PROFILE_END);
}
const ARRAY_HIGH: u32 = 0x10;
const ARRAY_LOW: u32 = 0x00;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
struct Collection {
    island: u32,

    chunks: u32,
    groups: u32,

    records: u32,
    records_used: u32,

    pending_base: u32,
    pending: u32,

    sum_first: u32,
    sum_second: u32,

    make_groups: bool,

    last_group_pass: u32,
    pass: u32,

    previous_chunk: u32,
    last_group: u32,
    earlier_group: u32,
    earliest_group: u32,
    series_counter: u32,
}
const ENTITY_MAP: u32 = 0x20;
const LABEL_MI_NUM_CONSTRAINTS: u32 = 0x010d_3f08;
const LABEL_MI_NUM_ENTITIES: u32 = 0x010d_3d60;
const LABEL_MI_NUM_JACOBIANS: u32 = 0x010d_3d70;
const LABEL_TT_BUILD_JAC_TASK: u32 = 0x010d_3f1c;
const MAP_CONSTRUCT: u32 = 0x00cb_1830;
const MAP_RELEASE: u32 = 0x00a2_9680;
const NOT_OWNED: u32 = 0x8000_0000;
const NO_ENTITY_CELL: u32 = 0x48;
const PAIR_RECORD: u32 = 0x50;
fn profile_number(e: &mut Engine, label: u32, value: i32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_f32(cursor + 4, value as f32);
        e.mem.set_u32(stream + 4, cursor + 8);
    }
}
fn reserve_pairs(e: &mut Engine, array: u32, wanted: i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                8u32 as i32
            )
        );
    }
}
fn table_slot(table: u32, none: u32, index: u16) -> u32 {
    if index == 0xffff {
        none
    } else {
        table.wrapping_add(u32::from(index) * 4)
    }
}
pub(crate) fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
fn integrate(e: &mut Engine, owner: u32, queue: u32, job: u32, frame: u32) -> u32 {
    let task = e.mem.u32(job + 0x14);
    let mut buffer = SolverBuffer {
        size: 0,
        granted: 0,
        address: 0,
    };
    if e.mem.u32(task + 0xc) != 0 {
        buffer.size = typed_call!(
            FAMILY,
            0x00d8_89f0,
            crate::havok::service_ops::hkpconstraintsolversetup::calc_buffer_size(
                e,
                Ptr::new(task)
            )
        );
        (buffer.granted, buffer.address) = take_buffer(e, frame + SIZE_CELL, buffer.size);
        while buffer.address == 0 {
            let index: u32 = e.global(TLS_INDEX);
            let saved = e.call(TLS_GET_VALUE, &args![index]).u32();
            let index: u32 = e.global(TLS_INDEX);
            e.call(TLS_SET_VALUE, &args![index, 1u32]);
            let handed_out = typed_call!(FAMILY,0x00d0_5190, crate::havok::link_ops::hkjobqueue::get_next_job_without_a_finished_job_just_finds_one(e, Ptr::new(queue), Ptr::new(frame + REQUEST_BLOCK), 1u32));
            let index: u32 = e.global(TLS_INDEX);
            e.call(TLS_SET_VALUE, &args![index, saved]);
            if handed_out == 0 {
                return give_job_back(e, queue, job, frame);
            }

            (buffer.granted, buffer.address) = take_buffer(e, frame + SIZE_CELL, buffer.granted);
        }
    }
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_INIT);
    let world = e.mem.u32(owner);
    let step_info = world.wrapping_add(0x1d0);
    if e.mem.u8(world + 0xb0) == 0 {
        profile_record(e, LABEL_ST_ACTIONS);
        if e.mem.i32(task + 0x3c) > 0 {
            let mut index = 0u32;
            loop {
                let action = e.mem.u32(e.mem.u32(task + 0x38).wrapping_add(4 * index));
                if action != 0 {
                    e.vcall(action, 0xc, &args![step_info]);
                }
                index += 1;
                if index as i32 >= e.mem.i32(task + 0x3c) {
                    break;
                }
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    let object = e.vcall(heap, 4, &args![0x80u32]).u32();
    let island = if object != 0 {
        for offset in [0x14, 0x18, 0x1c, 0x5c, 0x60] {
            e.mem.set_u32(object + offset, 0);
        }
        e.mem.set_u32(object + 0xc, 1);
        e.mem.set_u32(object + 0x10, 1);
        e.mem.set_u32(object + 0x64, 0x8000_0000);
        for offset in [0x68, 0x6c, 0x70, 0x74, 0x78] {
            e.mem.set_u32(object + offset, 0);
        }
        e.mem.set_u16(object + 0x7c, 0);
        object
    } else {
        0
    };
    profile_record(e, LABEL_ST_ISLAND_SPLITTING);
    let count = e.mem.u32(task + 0x4c);
    let entities = e.mem.u32(task + 0x48);
    e.mem.set_u16(
        island + 0x54,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    e.mem.set_u32(island + 0x50, entities);
    let flags = e.mem.u16(task + 0x50);
    e.mem.set_u16(island + 0x56, flags);
    e.mem.set_u32(island + 4, 0);
    e.mem.set_u32(island + 8, 1);
    for offset in [0x14, 0x18, 0x24, 0x68, 0x30] {
        e.mem.set_u32(island + offset, 0);
    }
    profile_record(e, LABEL_ST_SPLIT_ISLANDS);
    let counter = e.mem.u8(task + 0x24).wrapping_add(1);
    e.mem.set_u8(task + 0x24, counter);
    let mask = e.mem.u8(task + 0x25);
    let split = if mask & 0xc == 0 {
        mask & 3 != 0 && counter & 7 == 0 && e.mem.u8(e.mem.u32(owner) + 0xc8) != 0
    } else {
        let entity_count = e.mem.i32(task + 0x4c);
        let constraint_count = e.mem.i32(task + 0x1c);
        let larger = if entity_count > constraint_count {
            entity_count
        } else {
            constraint_count
        };
        if larger < e.mem.i32(e.mem.u32(owner) + 0xb4) {
            counter & 7 == 0
        } else {
            e.mem.set_u8(task + 0x25, mask & 0xf3);
            counter & 3 == 0
        }
    };
    if e.mem.u32(task + 0xc) == 0 {
        let world = e.mem.u32(owner);
        if e.mem.u8(world + 0xb1) != 0 {
            queue_island_jobs(
                e,
                owner,
                queue,
                job,
                frame,
                (task, island),
                buffer.granted,
                split,
            );
            return typed_call!(
                FAMILY,
                0x00d0_5020,
                crate::havok::link_ops::hkjobqueue::hk_job_queue_finish_add_and_get_next_job(
                    e,
                    Ptr::new(queue),
                    0u32,
                    0u32,
                    Ptr::new(job),
                    0u32
                )
            );
        }
        profile_record(e, LABEL_ST_SINGLE_OBJ);
        let result = typed_call!(
            FAMILY,
            0x00d2_8a30,
            crate::havok::motion::apply_forces_and_step(
                e,
                Ptr::new(step_info.wrapping_add(0x10)),
                Ptr::new(step_info),
                Ptr::new(step_info.wrapping_add(0x30)),
                Ptr::new(e.mem.u32(task + 0x48)),
                e.mem.u32(task + 0x4c) as i32,
                0xe0u32
            )
        );
        let world_word = e.mem.u32(e.mem.u32(task + 0x18) + 0x78);
        let (entity_list, entity_count) = (e.mem.u32(task + 0x48), e.mem.u32(task + 0x4c));
        typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(world_word), Ptr::new(entity_list), entity_count as i32));
        if result <= 5 {
            e.mem.set_u32(island + 8, 0);
        }
    } else {
        let larger = {
            let (entity_count, constraint_count) = (e.mem.i32(task + 0x4c), e.mem.i32(task + 0x1c));
            if constraint_count > entity_count {
                constraint_count
            } else {
                entity_count
            }
        };
        let threshold = e.mem.u32(e.mem.u32(owner + 0x110) + 0xb4);
        if larger as u32 >= threshold {
            let cached = (count, entities);
            return solve_with_jobs(
                e,
                owner,
                queue,
                job,
                frame,
                (task, island),
                cached,
                &buffer,
                split,
            );
        }
        profile_record(e, LABEL_ST_SOLVER_1CPU);
        for word in 0..0x20 {
            let value = e.mem.u32(owner + 0x10 + 4 * word);
            e.mem.set_u32(frame + SOLVE_COPY + 4 * word, value);
        }
        let result = e
            .call(
                SOLVE,
                &args![
                    step_info,
                    step_info.wrapping_add(0x10),
                    frame + SOLVE_COPY,
                    task,
                    buffer.address,
                    buffer.size,
                    entities,
                    count
                ],
            )
            .i32();
        if result <= 5 {
            e.mem.set_u32(island + 8, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x18);
        e.vcall(allocator, 0x10, &args![buffer.address, buffer.granted]);
    }
    finish_island(e, queue, job, task, island, split)
}
const LABEL_ST_ACTIONS: u32 = 0x010c_c5b0;
const LABEL_ST_INIT: u32 = 0x010c_c5bc;
const LABEL_ST_ISLAND_SPLITTING: u32 = 0x010d_3f64;
const LABEL_ST_SINGLE_OBJ: u32 = 0x010d_3f48;
const LABEL_ST_SOLVER_1CPU: u32 = 0x010d_3f38;
const LABEL_ST_SPLIT_ISLANDS: u32 = 0x010d_3f54;
const REQUEST_BLOCK: u32 = 0x020;
const SIZE_CELL: u32 = 0x0a0;
const SOLVE: u32 = 0x00d8_8b50;
const SOLVE_COPY: u32 = 0x180;
struct SolverBuffer {
    size: u32,
    granted: u32,
    address: u32,
}
const TLS_INDEX: u32 = 0x0126_87c8;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
fn finish_island(e: &mut Engine, queue: u32, job: u32, task: u32, island: u32, split: bool) -> u32 {
    if split {
        typed_call!(FAMILY,0x00d9_42f0, crate::havok::object_ops::support_96_the_island_flags_are_masked_and_the_split_gets_an_empty_array::the_island_flags_are_masked_and_the_split_gets_an_empty_array(e, task, island + 0x5c));
    }
    profile_record(e, LABEL_JOB_END);
    e.mem.set_u8(island + 0x20, 1);
    set_block_header(e, job, 0xc, 2);
    e.mem.set_u16(job + 4, 0x30);
    e.mem.set_u16(job + 0x20, 1);
    e.mem.set_u32(job + 0x18, island);
    typed_call!(
        FAMILY,
        0x00d0_5020,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_finish_add_and_get_next_job(
            e,
            Ptr::new(queue),
            0u32,
            0u32,
            Ptr::new(job),
            0u32
        )
    );
    0
}
fn give_job_back(e: &mut Engine, queue: u32, job: u32, frame: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00d0_4b50,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job(
            e,
            Ptr::new(queue),
            Ptr::new(job),
            1u32
        )
    );
    e.mem.set_u8(frame + FINISH_BLOCK, 0x10);
    e.mem.set_u8(frame + FINISH_BLOCK + 1, 0);
    typed_call!(
        FAMILY,
        0x00d0_4d80,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_finish_job(
            e,
            Ptr::new(queue),
            Ptr::new(frame + FINISH_BLOCK),
            0u32
        )
    );
    for word in 0..0x20 {
        let value = e.mem.u32(frame + REQUEST_BLOCK + 4 * word);
        e.mem.set_u32(job + 4 * word, value);
    }
    0
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn queue_island_jobs(
    e: &mut Engine,
    owner: u32,
    queue: u32,
    job: u32,
    frame: u32,
    (task, island): (u32, u32),
    granted: u32,
    split: bool,
) {
    for offset in [0x14, 0x1c, 0x30, 0x3c, 0x40, 0x18] {
        e.mem.set_u32(island + offset, 0);
    }
    let (word_10, word_14) = (e.mem.u32(task + 0x10), e.mem.u32(task + 0x14));
    e.mem.set_u32(island + 0x44, word_10);
    e.mem.set_u32(island + 0x48, word_14);
    e.mem.set_u32(island + 0x1c, granted);
    e.mem.set_u8(island + 0x21, u8::from(split));
    e.mem.set_u32(island + 0x78, 0);
    e.mem.set_u32(island + 0x4c, owner.wrapping_add(0x10));
    let count = e.mem.u32(task + 0x4c);
    let blocks = (count.wrapping_sub(1) >> 7).wrapping_add(1);
    e.mem
        .set_u32(island + 4, blocks.wrapping_add(u32::from(split)));
    set_block_header(e, job, 0xb, 2);
    e.mem.set_u16(job + 4, 0x40);
    e.mem.set_u32(job + 0x20, 0);
    e.mem.set_u16(job + 0x36, 0);
    let low = e.mem.u16(island + 0x54);
    e.mem.set_u16(job + 0x34, low);
    let word_14 = e.mem.u32(island + 0x14);
    e.mem.set_u32(job + 0x30, word_14);
    e.mem.set_u8(job + 0x3c, 0);
    e.mem.set_u32(job + 0x18, island);
    e.mem.set_u8(job + 0x3c, 1);
    e.mem.set_u8(job + 2, 1);
    e.mem.set_u8(island + 0x20, 1);
    e.mem.set_u32(island, blocks);
    profile_record(e, LABEL_JOB_END);
    let token = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(
            e,
            Ptr::new(queue),
            frame + LOCK_SCRATCH
        )
    );
    if split {
        let add_lanes = frame + ADD_BLOCK;
        set_block_header(e, add_lanes, 5, 2);
        e.mem.set_u16(add_lanes + 4, 0x20);
        let (word_10, word_14, word_18, word_1c) = (
            e.mem.u16(job + 0x10),
            e.mem.u32(job + 0x14),
            e.mem.u32(job + 0x18),
            e.mem.u32(job + 0x1c),
        );
        e.mem.set_u16(add_lanes + 0x10, word_10);
        e.mem.set_u32(add_lanes + 0x14, word_14);
        e.mem.set_u32(add_lanes + 0x18, word_18);
        e.mem.set_u32(add_lanes + 0x1c, word_1c);
        typed_call!(
            FAMILY,
            0x00d0_4b00,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_queue_locked(
                e,
                Ptr::new(queue),
                Ptr::new(token),
                Ptr::new(add_lanes),
                0u32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(
            e,
            Ptr::new(queue),
            token
        )
    );
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn solve_with_jobs(
    e: &mut Engine,
    owner: u32,
    queue: u32,
    job: u32,
    frame: u32,
    (task, island): (u32, u32),
    (count, entities): (u32, u32),
    buffer: &SolverBuffer,
    split: bool,
) -> u32 {
    profile_record(e, LABEL_ST_SETUP_JOBS);
    typed_call!(
        FAMILY,
        0x00d8_83c0,
        crate::havok::dispatch_ops::hkpconstraintsolversetup::calc_buffer_offsets_for_solve(
            e,
            Ptr::new(task),
            buffer.address,
            buffer.size,
            Ptr::new(island)
        )
    );
    let (word_10, word_14) = (e.mem.u32(task + 0x10), e.mem.u32(task + 0x14));
    e.mem.set_u32(island + 0x44, word_10);
    e.mem.set_u32(island + 0x1c, buffer.granted);
    e.mem.set_u32(island + 0x48, word_14);
    e.mem.set_u8(island + 0x21, u8::from(split));
    e.mem.set_u32(island + 0x4c, owner.wrapping_add(0x10));
    let blocks = count.wrapping_sub(1) >> 7;
    e.mem.set_u32(
        island + 4,
        blocks.wrapping_add(1).wrapping_add(u32::from(split)),
    );
    e.mem.set_u8(island + 0x20, 0);
    e.mem.set_u32(island, blocks.wrapping_add(2));
    e.mem.set_u16(job + 0x24, 0);
    e.mem.set_u8(job + 2, 1);
    e.mem.set_u8(job, 1);
    e.mem.set_u32(job + 0x18, island);
    e.mem.set_u32(job + 0x20, entities);
    e.mem.set_u16(
        job + 0x26,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    typed_call!(
        FAMILY,
        0x00d0_4b50,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job(
            e,
            Ptr::new(queue),
            Ptr::new(job),
            0u32
        )
    );
    let results = frame + COLLECTION_OUT;
    let groups = results;
    let chunks = results + 8;
    let world = e.mem.u32(owner);
    let flag = u32::from(e.mem.u8(world.wrapping_add(0x1d0).wrapping_add(0x134)));
    typed_call!(FAMILY,0x00d9_5130, crate::havok::solver_tasks_ops::hkpcpuintegratejob::create_build_jacobian_and_solve_jacobian_task_collection(e, Ptr::new(task), flag, Ptr::new(island), Ptr::new(chunks), Ptr::new(groups)));
    profile_record(e, LABEL_JOB_END);
    for (offset, from) in [
        (0x68, chunks),
        (0x6c, chunks + 4),
        (0x70, chunks + 8),
        (0x74, chunks + 12),
    ] {
        let value = e.mem.u32(from);
        e.mem.set_u32(island + offset, value);
    }
    let value = e.mem.u32(groups);
    e.mem.set_u32(island + 0x78, value);
    let counter = e.mem.u16(groups + 4);
    e.mem.set_u32(island + 0x7c, u32::from(counter));
    let done = frame + DONE_BLOCK;
    set_block_header(e, done, 2, 1);
    e.mem.set_u16(done + 4, 0x30);
    let (word_10, word_14, word_1c) = (
        e.mem.u16(job + 0x10),
        e.mem.u32(job + 0x14),
        e.mem.u32(job + 0x1c),
    );
    e.mem.set_u16(done + 0x10, word_10);
    e.mem.set_u32(done + 0x14, word_14);
    e.mem.set_u32(done + 0x18, island);
    e.mem.set_u32(done + 0x1c, word_1c);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(queue), done, Ptr::new(job), 0u32))
}
fn take_buffer(e: &mut Engine, cell: u32, requested: u32) -> (u32, u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x18);
    e.mem.set_u32(cell, requested);
    let address = e.vcall(allocator, 0xc, &args![cell]).u32();
    (e.mem.u32(cell), address)
}
const ADD_BLOCK: u32 = 0x0c0;
const COLLECTION_OUT: u32 = 0x100;
const DONE_BLOCK: u32 = 0x0e0;
const FINISH_BLOCK: u32 = 0x000;
const LABEL_ST_SETUP_JOBS: u32 = 0x010d_3f2c;
const LOCK_SCRATCH: u32 = 0x200;
fn set_block_header(e: &mut Engine, block: u32, kind: u8, flag: u8) {
    e.mem.set_u8(block, kind);
    e.mem.set_u8(block + 1, 0);
    e.mem.set_u8(block + 2, flag);
    e.mem.set_u16(block + 6, 0xffff);
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_JOB_END: u32 = 0x0107_6f38;
const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
// Typed from 00d95130
pub fn create_build_jacobian_and_solve_jacobian_task_collection(
    e: &mut Engine,
    task: Ptr,
    flag: u32,
    island: Ptr,
    chunks: Ptr,
    groups: Ptr,
) {
    let (task, island, chunks, groups) = (task.addr(), island.addr(), chunks.addr(), groups.addr());
    e.with_stack(0x80, |e, frame| {
        build_task_collection(
            e,
            task,
            flag.to_le_bytes()[0],
            island,
            (chunks, groups),
            frame.addr(),
        );
    });
}

// Typed from 00d95cf0
pub fn integrate_job(e: &mut Engine, owner: Ptr, queue: u32, job: Ptr) -> u32 {
    let owner = owner.addr();
    let job = job.addr();
    e.with_stack(0x400, |e, frame| {
        integrate(e, owner, queue, job, frame.addr())
    })
}
impl Collection {
    /// Turns the first `count` pending pairs into a chunk of 0x1000 bytes (heap allocator, slot
    /// 4): the chunk is linked after the previous one (`+0`, with the running sum at `+0x10`),
    /// counted in the out structure and filled with an entry of 0x1C bytes per pair at `+0x18`;
    /// pairs whose constraint has bits in its byte at `+0x12` (mask `0xB`) also get a record. The
    /// sums grow by the constraints' words at `+0x14` and (times 4) `+0x18`; afterwards the first
    /// one is 0x10 larger and the second one rounded up to 16. When groups are made, a 0x30-byte
    /// group object is allocated, linked after the last group, chained through the series
    /// when the pass has changed and filled with the sums of this chunk.
    fn flush(&mut self, e: &mut Engine, count: u32) {
        let (first_before, second_before) = (self.sum_first, self.sum_second);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        let chunk = e.vcall(heap, 4, &args![0x1000u32]).u32();
        if chunk != 0 {
            e.mem.set_u32(chunk + 0x14, 0);
            e.mem.set_u32(chunk + 0x10, 0);
            e.mem.set_u32(chunk, 0);
        }
        if self.previous_chunk == 0 {
            e.mem.set_u32(self.chunks, chunk);
            e.mem.set_u32(self.chunks + 4, 0);
        } else {
            e.mem.set_u32(self.previous_chunk, chunk);
            e.mem.set_u32(self.previous_chunk + 0x10, self.sum_first);
        }
        let chunks = e.mem.u32(self.chunks + 4);
        e.mem.set_u32(self.chunks + 4, chunks.wrapping_add(1));
        e.mem.set_u32(chunk + 4, self.island);
        e.mem.set_u32(chunk + 0x14, count);
        let word_30 = e.mem.u32(self.island + 0x30);
        e.mem.set_u32(chunk + 8, word_30);
        e.mem.set_u32(chunk + 0xc, self.sum_first);
        for index in 0..count {
            let entry = chunk + 0x18 + 0x1c * index;
            let pending = self.pending_base + 8 * index;
            let constraint = e.mem.u32(pending);
            if e.mem.u8(constraint + 0x12) & 0xb != 0 {
                let record = self.records + 16 * self.records_used;
                self.records_used += 1;
                e.mem.set_u32(record, constraint);
                let pair = e.mem.u32(pending + 4);
                e.mem.set_u32(record + 4, pair);
                e.mem.set_u32(record + 8, entry);
            }
            let words = [
                (0x00, e.mem.u32(constraint + 0xc)),
                (0x04, e.mem.u32(constraint)),
                (0x08, e.mem.u32(constraint + 0x1c)),
                (0x0c, e.mem.u32(constraint + 4).wrapping_add(0xf0)),
                (0x10, e.mem.u32(constraint + 8).wrapping_add(0xf0)),
            ];
            for (offset, value) in words {
                e.mem.set_u32(entry + offset, value);
            }
            let halves = [
                (0x14, e.mem.u16(constraint + 0x10)),
                (0x16, e.mem.u16(constraint + 0x20)),
                (0x18, e.mem.u16(pending + 4).wrapping_add(1)),
                (0x1a, e.mem.u16(pending + 6).wrapping_add(1)),
            ];
            for (offset, value) in halves {
                e.mem.set_u16(entry + offset, value);
            }
            self.sum_first = self
                .sum_first
                .wrapping_add(u32::from(e.mem.u16(constraint + 0x14)));
            self.sum_second = self
                .sum_second
                .wrapping_add(4 * u32::from(e.mem.u16(constraint + 0x18)));
        }
        self.sum_second = self.sum_second.wrapping_add(0xf) & 0xffff_fff0;
        self.sum_first = self.sum_first.wrapping_add(0x10);
        self.pending = 0;
        e.mem.set_u32(chunk + 0x10, self.sum_first);
        self.previous_chunk = chunk;
        if self.make_groups {
            self.make_group(e, first_before, second_before);
        }
    }

    /// The group object `flush` makes after a chunk (see there); `first_before` and
    /// `second_before` are the sums before the chunk.
    fn make_group(&mut self, e: &mut Engine, first_before: u32, second_before: u32) {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        let group = e.vcall(heap, 4, &args![0x30u32]).u32();
        if group != 0 {
            e.mem.set_u32(group, 0);
            e.mem.set_u8(group + 0x1c, 0);
            e.mem.set_u16(group + 0x1e, 0);
            e.mem.set_u32(group + 0x20, 0);
        }
        if self.last_group != 0 {
            e.mem.set_u32(self.last_group, group);
        }
        if self.pass != self.last_group_pass {
            if self.pass == 0 {
                e.mem.set_u32(self.groups, group);
            }
            self.last_group_pass = self.pass;
            if self.last_group != 0 {
                let counter = e.mem.u16(self.series_counter);
                self.close_series(e, counter);
                e.mem.set_u8(self.last_group + 0x1c, 1);
                self.series_counter = self.last_group + 0x1e;
            }
            self.earliest_group = self.earlier_group;
            self.earlier_group = group;
        }
        let counter = e.mem.u16(self.series_counter);
        e.mem.set_u16(self.series_counter, counter.wrapping_add(1));
        e.mem.set_u32(group + 4, self.island);
        let word_30 = e.mem.u32(self.island + 0x30);
        e.mem.set_u32(group + 8, word_30);
        e.mem.set_u32(group + 0xc, first_before);
        e.mem.set_u32(group + 0x10, second_before);
        e.mem
            .set_u32(group + 0x14, self.sum_first.wrapping_sub(first_before));
        e.mem
            .set_u32(group + 0x18, self.sum_second.wrapping_sub(second_before));
        self.last_group = group;
    }

    /// Writes the series' length `counter` (16 bits at `+0x1E`) and the group that ends the series
    /// (`+0x20`) into the groups from the earliest one on, through their links (`+0`), up to
    /// the earlier group.
    fn close_series(&self, e: &mut Engine, counter: u16) {
        let mut group = self.earliest_group;
        while group != 0 && group != self.earlier_group {
            e.mem.set_u16(group + 0x1e, counter);
            e.mem.set_u32(group + 0x20, self.earlier_group);
            group = e.mem.u32(group);
        }
    }
}
