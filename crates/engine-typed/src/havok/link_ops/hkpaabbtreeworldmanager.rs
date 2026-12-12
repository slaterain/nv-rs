use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn array_push(e: &mut Engine, array: u32, value: u32) {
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
const AABB_TREE_CALL: u32 = 0x00d9_bed0;
const LABEL_ACTIVE_TREE: u32 = 0x010c_d224;
const LABEL_CLEAR: u32 = 0x010c_d14c;
const LABEL_GATHER: u32 = 0x010c_d154;
const LABEL_INACTIVE_TREE: u32 = 0x010c_d214;
const LABEL_REBUILD: u32 = 0x010c_d140;
const LABEL_SPLIT_END: u32 = 0x0107_6f38;
fn profile_pair(e: &mut Engine, first: u32, second: u32) {
    profile_pair_stamp(e, first, second);
}
fn profile_record(e: &mut Engine, label: u32) {
    let (stream, cursor) = monitor_cursor(e);
    if let Some(cursor) = cursor {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn release_array(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, element: u32) {
    if capacity_word & 0x8000_0000 == 0 {
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn monitor_cursor(e: &mut Engine) -> (u32, Option<u32>) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    let room = cursor < e.mem.u32(stream + 0xc);
    (stream, room.then_some(cursor))
}
fn profile_pair_stamp(e: &mut Engine, first: u32, second: u32) -> Option<u32> {
    let (stream, cursor) = monitor_cursor(e);
    let cursor = cursor?;
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, first);
    e.mem.set_u32(cursor + 0xc, second);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 0x10);
    Some(stamp)
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_TREE_BUILD_TOTAL: u32 = 0x010c_d234;
// Typed from 00d08a90
pub fn marks_the_manager_and_records_the_collidable(e: &mut Engine, this: Ptr, entity: u32) {
    let base = this.addr();
    if e.mem.u8(base + 4) == 0 {
        return;
    }
    e.mem.set_u8(base + 0x49, 1);
    e.mem.set_u8(base + 0x48, 0);
    e.call(
        0x00d0_8940,
        &args![
            Ptr::<()>::new(base.wrapping_sub(0x20)),
            entity.wrapping_add(0x10),
        ],
    );
}

// Typed from 00d08ac0
pub fn gathers_the_active_islands_and_the_world_entities(e: &mut Engine, array: u32, world: u32) {
    let island_at = |e: &Engine, index: i32| {
        let islands = e.mem.u32(world + 0x28);
        e.mem.u32(islands.wrapping_add(4 * index as u32))
    };
    let mut island_index = 0i32;
    while island_index < e.mem.i32(world + 0x2c) {
        let mut island = island_at(e, island_index);
        let mut index = 0i32;
        while index < e.mem.i32(island + 0x4c) {
            let list = e.mem.u32(island + 0x48);
            let collidable = e
                .mem
                .u32(list.wrapping_add(4 * index as u32))
                .wrapping_add(0x10);
            array_push(e, array, collidable);
            island = island_at(e, island_index);
            index += 1;
        }
        island_index += 1;
    }
    let mut index = 0i32;
    while index < e.mem.i32(world + 0x114) {
        let list = e.mem.u32(world + 0x110);
        let entity = e.mem.u32(list.wrapping_add(4 * index as u32));
        let collidable = entity.wrapping_add(0x10);
        if e.mem.u32(collidable) != 0 {
            array_push(e, array, collidable);
        }
        index += 1;
    }
}

// Typed from 00d08b90
pub fn gathers_the_inactive_islands_and_the_fixed_island(e: &mut Engine, array: u32, world: u32) {
    let island_at = |e: &Engine, index: i32| {
        let islands = e.mem.u32(world + 0x34);
        e.mem.u32(islands.wrapping_add(4 * index as u32))
    };
    let mut island_index = 0i32;
    while island_index < e.mem.i32(world + 0x38) {
        let mut island = island_at(e, island_index);
        let mut index = 0i32;
        while index < e.mem.i32(island + 0x4c) {
            let list = e.mem.u32(island + 0x48);
            let collidable = e
                .mem
                .u32(list.wrapping_add(4 * index as u32))
                .wrapping_add(0x10);
            array_push(e, array, collidable);
            island = island_at(e, island_index);
            index += 1;
        }
        island_index += 1;
    }
    let fixed_island = e.mem.u32(world + 0x20);
    let skipped = e.mem.u32(world + 0x24);
    let mut index = 0i32;
    while index < e.mem.i32(fixed_island + 0x4c) {
        let list = e.mem.u32(fixed_island + 0x48);
        let entity = e.mem.u32(list.wrapping_add(4 * index as u32));
        if entity != skipped {
            array_push(e, array, entity.wrapping_add(0x10));
        }
        index += 1;
    }
}

// Typed from 00d08ff0
pub fn resets_the_array_then_gathers_everything(e: &mut Engine, array: u32, world: u32) {
    e.mem.set_u32(array + 4, 0);
    typed_call!(FAMILY,0x00d0_8ac0, crate::havok::link_ops::hkpaabbtreeworldmanager::gathers_the_active_islands_and_the_world_entities(e, array, world));
    typed_call!(FAMILY,0x00d0_8b90, crate::havok::link_ops::hkpaabbtreeworldmanager::gathers_the_inactive_islands_and_the_fixed_island(e, array, world));
}

// Typed from 00d09df0
pub fn full_build(e: &mut Engine, this: Ptr, job_queue: u32, thread_pool: u32) {
    let base = this.addr();
    e.with_stack(0xc, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        profile_pair(e, LABEL_ACTIVE_TREE, LABEL_GATHER);
        let world = e.mem.u32(base + 0x28);
        e.mem.set_u32(base + 0x48, 0);
        typed_call!(FAMILY,0x00d0_8ac0, crate::havok::link_ops::hkpaabbtreeworldmanager::gathers_the_active_islands_and_the_world_entities(e, base + 0x44, world));
        if e.mem.u8(base + 0x24) == 0 {
            let world = e.mem.u32(base + 0x28);
            typed_call!(FAMILY,0x00d0_8b90, crate::havok::link_ops::hkpaabbtreeworldmanager::gathers_the_inactive_islands_and_the_fixed_island(e, base + 0x44, world));
        }
        let mut index = 0i32;
        while index < e.mem.i32(base + 0x48) {
            let list = e.mem.u32(base + 0x44);
            let collidable = e.mem.u32(list.wrapping_add(4 * index as u32));
            typed_call!(FAMILY,0x00d0_8400, crate::havok::service_ops::hkpworldobject::hkp_world_object_set_tree_data(e, Ptr::new(collidable), 0xffffu16));
            index += 1;
        }
        profile_record(e, LABEL_CLEAR);
        profile_record(e, LABEL_REBUILD);
        typed_call!(FAMILY,0x00d0_99a0, crate::havok::service_ops::hkpaabbtreeworldmanager::builds_only_for_a_non_empty_active_list(e, this, base + 0x44, job_queue, thread_pool));
        profile_record(e, LABEL_SPLIT_END);
        if e.mem.u8(base + 0x24) != 0 {
            profile_pair(e, LABEL_INACTIVE_TREE, LABEL_GATHER);
            let world = e.mem.u32(base + 0x28);
            e.mem.set_u32(array + 4, 0);
            typed_call!(FAMILY,0x00d0_8b90, crate::havok::link_ops::hkpaabbtreeworldmanager::gathers_the_inactive_islands_and_the_fixed_island(e, array, world));
            profile_record(e, LABEL_CLEAR);
            let inactive_tree = e.mem.u32(base + 0xc);
            e.call(AABB_TREE_CALL, &args![inactive_tree]);
            profile_record(e, LABEL_REBUILD);
            typed_call!(FAMILY,0x00d0_9020, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::build_inactive_tree(e, this, array, job_queue, thread_pool));
            profile_record(e, LABEL_SPLIT_END);
        }
        typed_call!(FAMILY,0x00d0_8550, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::clears_the_flag_and_tail_calls_the_map_clear(e, this));
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        let data = e.mem.u32(array);
        release_array(e, allocator, data, capacity_word, 4);
    });
}

// Typed from 00d0a060
pub fn update_from_world(e: &mut Engine, this: Ptr, job_queue: u32, thread_pool: u32) {
    let base = this.addr();
    profile_record(e, LABEL_TREE_BUILD_TOTAL);
    let built = e.mem.u8(base + 0x2c) != 0;
    e.mem.set_u8(base + 0x68, 1);
    if !built {
        typed_call!(
            FAMILY,
            0x00d0_9df0,
            crate::havok::link_ops::hkpaabbtreeworldmanager::full_build(
                e,
                this,
                job_queue,
                thread_pool
            )
        );
        e.mem.set_u8(base + 0x2c, 1);
    } else {
        e.call(0x00d0_99d0, &args![this, job_queue, thread_pool]);
    }
    profile_record(e, LABEL_END);
}
