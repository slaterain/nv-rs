use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AABB_TREE_INSERT: u32 = 0x00d9_c610;
const AABB_TREE_REMOVE: u32 = 0x00d9_c7d0;
const LABEL_ADDED_NODES: u32 = 0x010c_d1ac;
const LABEL_CLEAR: u32 = 0x010c_d14c;
const LABEL_CLEAR_TREE: u32 = 0x010c_d1f0;
const LABEL_DYNAMIC_BUILD: u32 = 0x010c_d160;
const LABEL_FIND_ACTIVATED: u32 = 0x010c_d198;
const LABEL_FIND_INACTIVATED: u32 = 0x010c_d1dc;
const LABEL_GATHER: u32 = 0x010c_d154;
const LABEL_INCREMENTAL_BUILD: u32 = 0x010c_d200;
const LABEL_REBUILD: u32 = 0x010c_d140;
const LABEL_REMOVED_NODES: u32 = 0x010c_d180;
const LABEL_SPLIT_END: u32 = 0x0107_6f38;
const LABEL_UPDATE_ACTIVE: u32 = 0x010c_d170;
const LABEL_UPDATE_INACTIVE_TREE: u32 = 0x010c_d1c4;
fn next_occupied_slot(e: &Engine, base: u32, start: i32) -> i32 {
    let last = e.mem.i32(base + 0x58);
    let mut index = start;
    if index <= last {
        let slots = e.mem.u32(base + 0x50);
        while index <= last && e.mem.u32(slots.wrapping_add(8 * index as u32)) == 0xffff_ffff {
            index += 1;
        }
    }
    index
}
fn profile_counter(e: &mut Engine, label: u32) {
    let (stream, cursor) = monitor_cursor(e);
    if let Some(cursor) = cursor {
        e.mem.set_u32(cursor, label);
        e.mem.set_f32(cursor + 4, 1.0);
        e.mem.set_u32(stream + 4, cursor + 8);
    }
}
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
fn tree_data(e: &mut Engine, collidable: u32) -> u16 {
    u16::from_le_bytes((typed_call!(FAMILY,0x00d0_83e0, crate::havok::query_ops::support_91_the_adjusted_part_is_asked_for_its_word::the_adjusted_part_is_asked_for_its_word(e, Ptr::new(collidable)))).to_le_bytes()[..2].try_into().unwrap())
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
// Typed from 00d099d0
pub fn incremental_build(e: &mut Engine, this: Ptr, job_queue: u32, thread_pool: u32) {
    let base = this.addr();
    let size = e.mem.u32(base + 0x48);
    e.with_stack(0x50, |e, frame| {
        let b = frame.addr();
        e.mem.set_u32(b + 0x24, 0);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let advance = (size.wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
        e.mem.set_u32(router, top.wrapping_add(advance));
        e.mem.set_u32(b + 0x20, top);
        e.mem.set_u32(b + 0x28, size | 0x8000_0000);
        e.mem.set_u32(b + 0x2c, top);
        e.mem.set_u8(b + 0x17, 0);
        if e.mem.u8(base + 0x24) != 0 {
            profile_pair(e, LABEL_INCREMENTAL_BUILD, LABEL_CLEAR_TREE);
            profile_record(e, LABEL_FIND_INACTIVATED);
            if e.mem.u8(base + 0x69) != 0 {
                let all_scanned = typed_call!(FAMILY,0x00d0_8800, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::scan_active_list_and_get_inactivated(e, this, b + 0x20));
                profile_record(e, LABEL_UPDATE_INACTIVE_TREE);
                e.mem.set_u8(b + 0x17, u8::from(all_scanned));
                let tree = e.mem.u32(base + 0xc);
                let mut index = 0i32;
                while index < e.mem.i32(b + 0x24) {
                    let list = e.mem.u32(b + 0x20);
                    let collidable = e.mem.u32(list.wrapping_add(4 * index as u32));
                    let shape = e.mem.u32(collidable);
                    let transform = e.mem.u32(collidable + 8);
                    e.vcall(shape, 0x1c, &args![transform, 0u32, b + 0x30]);
                    profile_counter(e, LABEL_ADDED_NODES);
                    let handle = e
                        .call(AABB_TREE_INSERT, &args![tree, b + 0x30, collidable])
                        .u32();
                    let list = e.mem.u32(b + 0x20);
                    let collidable = e.mem.u32(list.wrapping_add(4 * index as u32));
                    typed_call!(FAMILY,0x00d0_8400, crate::havok::service_ops::hkpworldobject::hkp_world_object_set_tree_data(e, Ptr::new(collidable), u16::from_le_bytes((handle).to_le_bytes()[..2].try_into().unwrap())));
                    index += 1;
                }
                e.mem.set_u8(base + 0x69, 0);
            }
            profile_record(e, LABEL_FIND_ACTIVATED);
            let tree = e.mem.u32(base + 0xc);
            let mut slot = next_occupied_slot(e, base, 0);
            while slot <= e.mem.i32(base + 0x58) {
                let slots = e.mem.u32(base + 0x50);
                let key = e.mem.u32(slots.wrapping_add(8 * slot as u32));
                let value = e.mem.u32(slots.wrapping_add(8 * slot as u32 + 4));
                let handle = tree_data(e, key);
                if value == 1 && handle != 0xffff && e.mem.u8(key + 0x18) == 1 {
                    profile_counter(e, LABEL_REMOVED_NODES);
                    let handle = tree_data(e, key);
                    e.call(AABB_TREE_REMOVE, &args![tree, u32::from(handle)]);
                    typed_call!(FAMILY,0x00d0_8c90, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::push_back_to_active_list(e, this, key));
                }
                slot = next_occupied_slot(e, base, slot + 1);
            }
            profile_record(e, LABEL_UPDATE_ACTIVE);
            typed_call!(FAMILY,0x00d0_99a0, crate::havok::service_ops::hkpaabbtreeworldmanager::builds_only_for_a_non_empty_active_list(e, this, base + 0x44, job_queue, thread_pool));
            profile_record(e, LABEL_SPLIT_END);
        } else {
            profile_pair(e, LABEL_DYNAMIC_BUILD, LABEL_GATHER);
            let world = e.mem.u32(base + 0x28);
            e.mem.set_u32(base + 0x48, 0);
            typed_call!(FAMILY,0x00d0_8ff0, crate::havok::link_ops::hkpaabbtreeworldmanager::resets_the_array_then_gathers_everything(e, base + 0x44, world));
            profile_record(e, LABEL_CLEAR);
            profile_record(e, LABEL_REBUILD);
            let world = e.mem.u32(base + 0x28);
            typed_call!(FAMILY,0x00d0_94a0, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::build_kd_tree(e, this, base + 0x10, base + 0x44, world, job_queue, thread_pool));
            profile_record(e, LABEL_SPLIT_END);
        }
        typed_call!(FAMILY,0x00d0_8550, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::clears_the_flag_and_tail_calls_the_map_clear(e, this));
        if e.mem.u8(b + 0x17) != 0 {
            e.mem.set_u8(base + 0x69, 1);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let restored = e.mem.u32(b + 0x2c);
        e.mem.set_u32(router, restored);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(b + 0x28);
        let data = e.mem.u32(b + 0x20);
        release_array(e, allocator, data, capacity_word, 4);
    });
}
