use super::layouts::HkpContinuousSimulation;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROFILE_LT: u32 = 0x0107_6f38;
const PROFILE_LT_BROAD_PHASE: u32 = 0x010c_c624;
const PROFILE_ST_3AXIS_SWEEP: u32 = 0x010c_c5fc;
const PROFILE_ST_GATHER_AABBS: u32 = 0x010c_d3e8;
const PROFILE_ST_REMOVE_DUP: u32 = 0x010c_c5f0;
const WORLD_BROAD_PHASE: u32 = 0x58;
fn broad_phase_lock(e: &mut Engine, broad_phase: u32) {
    if e.mem.u32(broad_phase + 0x10) != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7050,
            crate::havok::object_ops::hkpbroadphase::hkp_broad_phase_lock_implementation(
                e,
                Ptr::new(broad_phase)
            )
        );
    }
}
fn broad_phase_unlock(e: &mut Engine, broad_phase: u32) {
    if e.mem.u32(broad_phase + 0x10) != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7060,
            crate::havok::state_ops::hkpbroadphase::hkp_broad_phase_unlock_implementation(
                e,
                Ptr::new(broad_phase)
            )
        );
    }
}
fn gather_aabbs(e: &mut Engine, entities: u32, count: i32, world: u32, aabbs: u32, handles: u32) {
    e.with_stack(4, |e, slot| {
        for i in 0..count {
            let body = e.mem.u32(entities + 4 * i as u32);
            e.mem.set_u32(handles + 4 * i as u32, body + 0x24);
            let bounds = body + 0x30;
            if e.mem.u32(bounds) > e.mem.u32(bounds + 0x10) {
                e.mem.set_u32(slot.addr(), body);
                let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
                typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(input), Ptr::new(slot.addr()), 1u32 as i32));
            }
            let shift = u32::from(e.mem.u8(bounds + 0xf)) & 31;
            let out = aabbs + 0x20 * i as u32;
            for axis in 0..3u32 {
                let low = e.mem.u32(bounds + 4 * axis);
                let low_offset = u32::from(e.mem.u8(bounds + 0xc + axis)) << shift;
                e.mem.set_u32(out + 4 * axis, low.wrapping_sub(low_offset));
                let high = e.mem.u32(bounds + 0x10 + 4 * axis);
                let high_offset = u32::from(e.mem.u8(bounds + 0x1c + axis)) << shift;
                e.mem
                    .set_u32(out + 0x10 + 4 * axis, high.wrapping_add(high_offset));
            }
        }
    });
}
fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn profile_record_pair(e: &mut Engine, label: u32, second: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
fn stack_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        top.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    top
}
fn stack_release(e: &mut Engine, top: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}
const WORLD_COLLISION_INPUT: u32 = 0x78;
fn profile_stream(e: &mut Engine) -> u32 {
    let slot = e.global::<u32>(PROFILE_SLOT);
    e.call(TLS_GET_VALUE, &args![slot]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
const MAP_INSERT: u32 = 0x00cb_1870;
const TOI_EVENT_SIZE: u32 = 0x70;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn notify_event_island(e: &mut Engine, event: u32) {
    let first = e.mem.u32(event + EVENT_ENTITY_A);
    let island = if e.mem.u8(first + ENTITY_MOTION_TYPE) == 5 {
        e.mem
            .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
    } else {
        e.mem.u32(first + ENTITY_SIMULATION_ISLAND)
    };
    let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
    e.vcall(manager, 0x20, &args![island, event + EVENT_PROPERTIES]);
}
fn remove_event_at(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, index: i32) {
    let size = e.get(this, HkpContinuousSimulation::event_count) - 1;
    e.set(this, HkpContinuousSimulation::event_count, size);
    if size != index {
        let data = e.get(this, HkpContinuousSimulation::event_data);
        let last = e
            .mem
            .bytes(data + size as u32 * TOI_EVENT_SIZE, TOI_EVENT_SIZE);
        e.mem.write(data + index as u32 * TOI_EVENT_SIZE, &last);
    }
}
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
const EVENT_PROPERTIES: u32 = 0x18;
const SIM_ENTITIES_MAP: u32 = 0x3c;
const STATISTICS_BASE_ARGUMENT: u32 = 0x0126_9514;
const STATISTICS_NAME_ENTITIES_MAP: u32 = 0x010c_d3f8;
const STATISTICS_NAME_TOI_EVENTS: u32 = 0x010c_d434;
const STATISTICS_NAME_TOI_RESOURCE_MANAGER: u32 = 0x010c_d420;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_ENTITY_DATA: u32 = 0x48;
fn push_word_grow(e: &mut Engine, array: u32, value: u32) {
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
    push_word(e, array, value);
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(e.mem.u32(array) + 4 * size, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const SIMULATION_VTABLE: u32 = 0x010c_d45c;
const SIM_EVENT_ARRAY: u32 = 0x30;
const WORLD_SIZE_OF_TOI_EVENT_QUEUE: u32 = 0x334;
const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
const ENTITY_COLLIDABLE: u32 = 0x10;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const ENTITY_SWEPT_TRANSFORM: u32 = 0x130;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
fn heap_free(e: &mut Engine, pointer: u32, bytes: u32) {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 0x10, &args![pointer, bytes]);
}
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_ST_ADD_AGENTS: u32 = 0x010c_c5d8;
const PROFILE_ST_REMOVE_AGENTS: u32 = 0x010c_c5e4;
const PROFILE_TT_WAIT_FOR_EXPORT: u32 = 0x010c_d3d8;
const WORLD_BROAD_PHASE_DISPATCHER: u32 = 0x64;
const WORLD_BROAD_PHASE_UPDATE_SIZE: u32 = 0x33c;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const ABORT_FLAG: u32 = 0x0126_9200;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ENTITY_UID: u32 = 0xd4;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const OUTPUT_EXTRA: u32 = 0x3080;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PROFILE_TT_NARROW_PHASE_TOI: u32 = 0x010c_d440;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn time_was_set(e: &Engine, output: u32) -> bool {
    f64::from(e.mem.f32(output + OUTPUT_TOI_TIME)) != e.mem.f64(TOI_TIME_SENTINEL)
}
const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
const ENTITY_QUALITY_TYPE: u32 = 0x2a;
const EVENT_TIME: u32 = 0;
const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const PROFILE_TT_SIMPLE_TOI: u32 = 0x010c_d4e4;
fn world_lock(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT);
    e.mem.set_u32(
        world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT,
        count.wrapping_add(1),
    );
}
fn world_unlock(e: &mut Engine, world: u32) {
    let count = e
        .mem
        .u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT)
        .wrapping_sub(1);
    e.mem
        .set_u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT, count);
    if count == 0 && e.mem.u8(world + WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS) == 0 {
        if e.mem.u32(world + WORLD_PENDING_OPERATIONS_COUNT) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1120,
                crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
            );
        }
        if e.mem.u32(world + WORLD_PENDING_OPERATION_QUEUE_COUNT) == 1
            && e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS_COUNT) != 0
        {
            typed_call!(
                FAMILY,
                0x00c9_1140,
                crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
            );
        }
    }
}
const WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const WORLD_CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const WORLD_PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const WORLD_PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;
const COMPARE_CONSTRAINTS: u32 = 0x00d0_bc80;
const COMPARE_ENTITIES: u32 = 0x00d0_bc60;
const ENTITY_MASTER_CONSTRAINTS: u32 = 0xac;
const ENTITY_MASTER_CONSTRAINT_COUNT: u32 = 0xb0;
const ENTITY_SLAVE_CONSTRAINTS: u32 = 0xb4;
const ENTITY_SLAVE_CONSTRAINT_COUNT: u32 = 0xb8;
const ENTITY_WORLD: u32 = 8;
const INSTANCE_INTERNAL: u32 = 0x30;
const WORLD_SIMULATION: u32 = 8;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn toi_visit_constraint(
    e: &mut Engine,
    internal: u32,
    body: u32,
    min_priority: i32,
    time: f32,
    flags: u32,
    new_bodies: u32,
    constraints: u32,
) {
    let instance = e.mem.u32(internal);
    let priority = i32::from(e.mem.u8(instance + INSTANCE_PRIORITY));
    if min_priority > priority {
        return;
    }
    let other =
        e.mem.u32(internal + INTERNAL_ENTITY_B) ^ e.mem.u32(internal + INTERNAL_ENTITY_A) ^ body;
    if e.mem.u8(other + ENTITY_MOTION_TYPE) == 5 {
        push_word_grow(e, constraints, instance);
        return;
    }
    let state_address = |e: &Engine| {
        e.mem
            .u32(flags)
            .wrapping_add(u32::from(e.mem.u16(other + ENTITY_STORAGE_INDEX)))
    };
    if e.mem.u8(state_address(e)) == 0x10 {
        return;
    }
    push_word_grow(e, constraints, instance);
    if e.mem.u8(state_address(e)) >= 2 {
        return;
    }
    push_word_grow(e, new_bodies, other);
    let address = state_address(e);
    if e.mem.u8(address) == 0 {
        e.mem.set_u8(address, 1);
        typed_call!(
            FAMILY,
            0x00cf_1510,
            crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(
                e,
                Ptr::new(other + ENTITY_SWEPT_TRANSFORM),
                x87_quiet(time),
                Ptr::new(other + ENTITY_MOTION_STATE)
            )
        );
    }
    let address = state_address(e);
    e.mem.set_u8(address, 2);
}
const INSTANCE_PRIORITY: u32 = 0x1c;
const INTERNAL_ENTITY_A: u32 = 4;
const INTERNAL_ENTITY_B: u32 = 8;
const COLLISION_INPUT_STEP_INFO: u32 = 0x50;
const PROFILE_TT_COLLIDE: u32 = 0x010c_c64c;
const PROFILE_TT_ISLAND_POST_COLLIDE_CB: u32 = 0x010c_c634;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_INTEGER_2F4: u32 = 0x2f4;
const WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT: u32 = 0x198;
const WORLD_SCALED_2EC: u32 = 0x2ec;
const WORLD_SCALED_2F0: u32 = 0x2f0;
const WORLD_STEP_INFO: u32 = 0x1d0;
const WORLD_VALUE_300: u32 = 0x300;
const COLLISION_VISITOR: u32 = 0x00d0_daa0;
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
const SET_UP_TOI_SOLVER: u32 = 0x00d8_8470;
const SOLVE_STEP_JACOBIANS: u32 = 0x00d8_aac0;
fn invalidate_bodies_and_clear(e: &mut Engine, bodies: u32, input: u32) {
    let mut k = 0;
    while e.mem.i32(bodies + 4) > k {
        let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
        typed_call!(
            FAMILY,
            0x00cc_0ea0,
            crate::havok::sdk::hkpworldagentutil::hkp_world_agent_util_invalidate_tim(
                e,
                Ptr::new(body),
                input
            )
        );
        k += 1;
    }
    e.mem.set_u32(bodies + 4, 0);
}
fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn release_solve_arrays(
    e: &mut Engine,
    manager_bodies: u32,
    solve_bodies: u32,
    records: u32,
    saved_top_slot: u32,
) {
    release_array(e, manager_bodies, 4);
    let saved = e.mem.u32(saved_top_slot);
    if saved == e.mem.u32(solve_bodies) {
        e.mem.set_u32(solve_bodies + 4, 0);
    }
    stack_release(e, saved);
    release_array(e, solve_bodies, 4);
    release_array(e, records, 12);
}
fn set_body_state(e: &mut Engine, flags: u32, body: u32, state: u8) {
    let index = e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
    let table = e.mem.u32(flags);
    e.mem.set_u8(index.wrapping_add(table), state);
}
fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (i, lane) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
const PROFILE_TT_POST_SIM_CB: u32 = 0x010c_c540;
const WORLD_POST_SIMULATION_LISTENER_COUNT: u32 = 0x168;
const ADD_REFERENCES: u32 = 0x00c9_0670;
const TOI_SOLVER_FIRST_PARAMETER: u32 = 0x0101_6248;
const TOI_SOLVER_SECOND_PARAMETER: u32 = 0x0104_f498;
const PROFILE_LT_TOI: u32 = 0x010c_d540;
const PROFILE_ST_COLLIDE: u32 = 0x010c_d514;
const PROFILE_ST_PENDING_OPERATIONS: u32 = 0x010c_d520;
const PROFILE_ST_SOLVE_TOI: u32 = 0x010c_d534;
const PROCESS_REFERENCE_ARRAY: u32 = 0x00c9_0740;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WORLD_VIOLATED_CONSTRAINT_ARRAY: u32 = 0x1b8;
// Typed from 00d0c030
pub fn hkp_continuous_simulation_collide_entities_broad_phase_continuous_find_pairs(
    e: &mut Engine,
    entities: u32,
    n: i32,
    world: u32,
    added: u32,
    removed: u32,
) {
    if n == 0 {
        return;
    }
    profile_record_pair(e, PROFILE_LT_BROAD_PHASE, PROFILE_ST_GATHER_AABBS);
    let aabbs = stack_alloc(e, (n as u32) << 5);
    let handles = stack_alloc(e, (n as u32) << 2);
    gather_aabbs(e, entities, n, world, aabbs, handles);
    profile_record(e, PROFILE_ST_3AXIS_SWEEP);
    let broad_phase = e.mem.u32(world + WORLD_BROAD_PHASE);
    broad_phase_lock(e, broad_phase);
    e.vcall(broad_phase, 0x2c, &args![handles, aabbs, n, added, removed]);
    let broad_phase = e.mem.u32(world + WORLD_BROAD_PHASE);
    broad_phase_unlock(e, broad_phase);
    stack_release(e, handles);
    stack_release(e, aabbs);
    if e.mem.i32(added + 4).wrapping_add(e.mem.i32(removed + 4)) > 0 {
        profile_record(e, PROFILE_ST_REMOVE_DUP);
        typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(added), Ptr::new(removed)));
    }
    profile_record(e, PROFILE_LT);
}

// Typed from 00d0c290
pub fn c290_cancels_the_events_of_the_listed_bodies(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
) {
    if e.get(this, HkpContinuousSimulation::event_count) == 0 {
        return;
    }
    // The exe's frame (`SUB ESP,0xc`, four pushes): 0x1c bytes, the map at +0x10 (00d0c2ac).
    e.with_stack(0x1c, |e, frame| {
        let map = frame.addr() + 0x10;
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        typed_call!(
            FAMILY,
            0x00cb_1fe0,
            crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
                e,
                Ptr::new(map),
                Ptr::new(allocator),
                count
            )
        );
        for i in 0..count {
            let key = e.mem.u32(entities + 4 * i as u32);
            let allocator = heap_allocator(e);
            e.call(MAP_INSERT, &args![map, allocator, key, 0u32]);
        }
        let mut i = 0;
        while i < e.get(this, HkpContinuousSimulation::event_count) {
            let event =
                e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
            let first_key = e.mem.u32(event + EVENT_ENTITY_A);
            let first = typed_call!(
                FAMILY,
                0x00cb_18f0,
                crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(
                    e,
                    Ptr::new(map),
                    first_key
                )
            ) as i32;
            let second_key = e.mem.u32(event + EVENT_ENTITY_B);
            let second = typed_call!(
                FAMILY,
                0x00cb_18f0,
                crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(
                    e,
                    Ptr::new(map),
                    second_key
                )
            ) as i32;
            let hash_mod = e.mem.i32(map + 8);
            if first <= hash_mod || second <= hash_mod {
                notify_event_island(e, event);
                remove_event_at(e, this, i);
                i -= 1;
            }
            i += 1;
        }
        let allocator = heap_allocator(e);
        typed_call!(
            FAMILY,
            0x00cb_1a90,
            crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
                e,
                Ptr::new(map),
                Ptr::new(allocator)
            )
        );
        e.call(MAP_DESTRUCTOR, &args![map]);
    });
}

// Typed from 00d0c8d0
pub fn hkp_continuous_simulation_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    collector: u32,
    _unused_1: u32,
) {
    let this_address = this.addr();
    let capacity = e.get(this, HkpContinuousSimulation::event_capacity);
    if (capacity as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.get(this, HkpContinuousSimulation::event_data);
        let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, data, (capacity & 0x3fff_ffff).wrapping_mul(TOI_EVENT_SIZE)));
        let count = e.get(this, HkpContinuousSimulation::event_count);
        e.vcall(
            collector,
            0x14,
            &args![
                3u32,
                STATISTICS_NAME_TOI_EVENTS,
                data,
                (count as u32).wrapping_mul(TOI_EVENT_SIZE),
                allocated
            ],
        );
    }
    let manager = e.get(this, HkpContinuousSimulation::toi_resource_manager);
    e.vcall(
        collector,
        0xc,
        &args![STATISTICS_NAME_TOI_RESOURCE_MANAGER, manager.addr(), 0u32],
    );
    let map = this_address + SIM_ENTITIES_MAP;
    let map_size = typed_call!(
        FAMILY,
        0x00cb_17e0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_get_mem_size(e, Ptr::new(map))
    );
    let map_data = e.mem.u32(map);
    let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, map_data, map_size));
    let map_data = e.mem.u32(map);
    e.vcall(
        collector,
        0x14,
        &args![
            1u32,
            STATISTICS_NAME_ENTITIES_MAP,
            map_data,
            map_size,
            allocated
        ],
    );
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            Ptr::new(this_address),
            Ptr::new(collector),
            Ptr::new(STATISTICS_BASE_ARGUMENT)
        )
    );
}

// Typed from 00d0c970
pub fn hkp_continuous_simulation_reset_collision_information_for_entities(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
    unused_3: u32,
    flags: u32,
) {
    typed_call!(
        FAMILY,
        0x00cf_a430,
        crate::havok::sdk::hkpsimulation::hkp_simulation_reset_collision_information_for_entities(
            e,
            this.cast(),
            entities,
            count,
            unused_3,
            flags.to_le_bytes()[0]
        ); words this, entities, count, unused_3, flags
    );
    if flags & 1 != 0 {
        if count == 1 {
            let entity = e.mem.u32(entities);
            typed_call!(FAMILY,0x00d0_c3e0, crate::havok::dispatch_ops::hkpcontinuoussimulation::c3e0_cancels_the_events_of_one_body(e, this.cast(), entity));
        } else {
            typed_call!(FAMILY,0x00d0_c290, crate::havok::patching_ops::hkpcontinuoussimulation::c290_cancels_the_events_of_the_listed_bodies(e, this.cast(), entities, count));
        }
    }
}

// Typed from 00d0cde0
pub fn hk_ls_backstep_and_freeze_entire_island(
    e: &mut Engine,
    time: f32,
    island: u32,
    flags: u32,
    added: u32,
) {
    let mut i = 0;
    while e.mem.i32(island + ISLAND_ENTITY_COUNT) > i {
        let body = e
            .mem
            .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
        let motion_state = body + ENTITY_MOTION_STATE;
        typed_call!(FAMILY,0x00cf_1b10, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_back_step_motion_state(e, x87_quiet(time), Ptr::new(motion_state)));
        let state_slot = e.mem.u32(flags) + i as u32;
        if e.mem.u8(state_slot) != 0x10 {
            push_word_grow(e, added, body);
            e.mem.set_u8(e.mem.u32(flags) + i as u32, 0x10);
        }
        let end_center = e.mem.bytes(motion_state + 0x50, 16);
        e.mem.write(motion_state + 0x40, &end_center);
        let end_rotation = e.mem.bytes(motion_state + 0x70, 16);
        e.mem.write(motion_state + 0x60, &end_rotation);
        e.mem
            .set_u32(motion_state + 0x4c, x87_quiet_bits(time.to_bits()));
        let world = e.mem.u32(island + 0x18);
        let psi_time = typed_call!(
            FAMILY,
            0x00c9_1030,
            crate::havok::hkpworld_a::current_psi_time(e, Ptr::new(world))
        );
        let inverse = crate::native::to_float(1.0 / (psi_time as f64 - time as f64));
        e.mem.set_f32(motion_state + 0x5c, inverse);
        i += 1;
    }
}

// Typed from 00d0d020
pub fn hkp_continuous_simulation_new(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
) -> Ptr<HkpContinuousSimulation> {
    let this_address = this.addr();
    typed_call!(
        FAMILY,
        0x00cf_87c0,
        crate::havok::dispatch_ops::hkpsimulation::hkp_simulation_construct(e, this.cast(), world)
    );
    e.set(this, HkpContinuousSimulation::vtable, SIMULATION_VTABLE);
    e.set(this, HkpContinuousSimulation::event_data, 0);
    e.set(this, HkpContinuousSimulation::event_count, 0);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0000);
    let map = this_address + SIM_ENTITIES_MAP;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = heap_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1fe0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
            e,
            Ptr::new(map),
            Ptr::new(allocator),
            0u32 as i32
        )
    );
    e.set(this, HkpContinuousSimulation::byte_10, 1);
    let allocator = heap_allocator(e);
    let manager = e.vcall(allocator, 4, &args![0x10u32]).u32();
    e.mem.set_u16(manager + 4, 0x10);
    let manager = typed_call!(FAMILY,0x00d9_fb90, crate::havok::scene_ops::hkpdefaulttoiresourcemgr::constructor_sets_the_version_word_the_vtable_and_the_start_size(e, Ptr::new(manager))).addr();
    e.set(
        this,
        HkpContinuousSimulation::toi_resource_manager,
        Ptr::new(manager),
    );
    e.set(this, HkpContinuousSimulation::processed_toi_count, 0);
    let wanted = e.mem.i32(world + WORLD_SIZE_OF_TOI_EVENT_QUEUE);
    let allocator = heap_allocator(e);
    let capacity = (e.get(this, HkpContinuousSimulation::event_capacity) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let reserve = if wanted >= doubled { wanted } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this_address + SIM_EVENT_ARRAY),
                reserve,
                TOI_EVENT_SIZE as i32
            )
        );
    }
    this
}

// Typed from 00d0d0d0
pub fn hkp_continuous_simulation_destroy(e: &mut Engine, this: Ptr<HkpContinuousSimulation>) {
    let this_address = this.addr();
    let manager = e.get(this, HkpContinuousSimulation::toi_resource_manager);
    e.set(this, HkpContinuousSimulation::vtable, SIMULATION_VTABLE);
    if manager.addr() != 0 {
        e.vcall(manager.addr(), 0, &args![1u32]);
    }
    let map = this_address + SIM_ENTITIES_MAP;
    let allocator = heap_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(MAP_DESTRUCTOR, &args![map]);
    let allocator = heap_allocator(e);
    let capacity = e.get(this, HkpContinuousSimulation::event_capacity);
    e.set(this, HkpContinuousSimulation::event_count, 0);
    if (capacity as i32) >= 0 {
        let data = e.get(this, HkpContinuousSimulation::event_data);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(TOI_EVENT_SIZE)],
        );
    }
    e.set(this, HkpContinuousSimulation::event_data, 0);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00cf_86d0,
        crate::havok::fields::object_reset_word_ov2(e, this.cast())
    );
}

// Typed from 00d0d2c0
pub fn hk_ls_collect_agent_entries_to_process(
    e: &mut Engine,
    entity: u32,
    min_quality: i32,
    time: f32,
    flags: u32,
    output: u32,
) {
    // The exe's frame (`SUB ESP,0xc`, four pushes): 0x1c bytes, the sorted entries at +0x10
    // (00d0d2c8).
    e.with_stack(0x1c, |e, frame| {
        let local = frame.addr() + 0x10;
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00d0_8260, crate::havok::dispatch_ops::hkplinkedcollidable::hkp_linked_collidable_get_collision_entries_sorted(e, Ptr::new(entity + ENTITY_COLLIDABLE), Ptr::new(local)));
        let mut i = 0;
        while e.mem.i32(local + 4) > i {
            let pair = e.mem.u32(local) + 8 * i as u32;
            let entry = e.mem.u32(pair);
            if min_quality <= e.mem.u8(entry + ENTRY_QUALITY_INDEX) as i32 {
                let collidable = e.mem.u32(pair + 4);
                let other = collidable
                    .wrapping_add(e.mem.i8(collidable + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
                let mut collect = true;
                if e.mem.u8(other + ENTITY_MOTION_TYPE) != 5 {
                    let slot = e.mem.u32(flags) + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32;
                    let state = e.mem.u8(slot);
                    if state >= 8 {
                        collect = false;
                    } else if state == 0 {
                        e.mem.set_u8(slot, 1);
                        typed_call!(FAMILY,0x00cf_1510, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(e, Ptr::new(other + ENTITY_SWEPT_TRANSFORM), x87_quiet(time), Ptr::new(other + ENTITY_MOTION_STATE)));
                    }
                }
                if collect {
                    push_word_grow(e, output, entry);
                }
            }
            i += 1;
        }
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
        }
    });
}

// Typed from 00d0d3f0
pub fn hkp_continuous_simulation_collide_entities_broad_phase_continuous(
    e: &mut Engine,
    entities: u32,
    n: i32,
    world: u32,
    export_flag: u32,
) {
    if n == 0 {
        return;
    }
    profile_record_pair(e, PROFILE_LT_BROAD_PHASE, PROFILE_ST_GATHER_AABBS);
    // The exe's frame (`SUB ESP,0x38`, four pushes): 0x48 bytes, the removed pairs at +0x28 and
    // the added pairs at +0x38 (00d0d445 / 00d0d482; each 16 bytes with the saved stack top).
    e.with_stack(0x48, |e, frame| {
        let added = frame.addr() + 0x38;
        let removed = frame.addr() + 0x28;
        let pair_capacity = e.mem.u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE);
        for array in [added, removed] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        let added_top = stack_alloc(e, pair_capacity.wrapping_mul(8));
        e.mem.set_u32(added + 8, pair_capacity | 0x8000_0000);
        e.mem.set_u32(added, added_top);
        let pair_capacity = e.mem.u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE);
        let removed_top = stack_alloc(e, pair_capacity.wrapping_mul(8));
        e.mem.set_u32(removed, removed_top);
        e.mem.set_u32(removed + 8, pair_capacity | 0x8000_0000);
        let aabbs = stack_alloc(e, (n as u32) << 5);
        let handles = stack_alloc(e, (n as u32) << 2);
        gather_aabbs(e, entities, n, world, aabbs, handles);
        profile_record(e, PROFILE_ST_3AXIS_SWEEP);
        let broad_phase = e.mem.u32(world + WORLD_BROAD_PHASE);
        broad_phase_lock(e, broad_phase);
        e.vcall(broad_phase, 0x2c, &args![handles, aabbs, n, added, removed]);
        let broad_phase = e.mem.u32(world + WORLD_BROAD_PHASE);
        broad_phase_unlock(e, broad_phase);
        stack_release(e, handles);
        stack_release(e, aabbs);
        if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
            profile_record(e, PROFILE_ST_REMOVE_DUP);
            typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(added), Ptr::new(removed)));
        }
        if export_flag != 0 {
            profile_record(e, PROFILE_TT_WAIT_FOR_EXPORT);
            loop {
                if e.mem.u8(export_flag) == 1 {
                    break;
                }
                if e.mem.u8(export_flag) == 2 {
                    break;
                }
            }
            profile_record(e, PROFILE_END);
        }
        if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
            profile_record(e, PROFILE_ST_REMOVE_AGENTS);
            let island = e.mem.u32(e.mem.u32(entities) + ENTITY_SIMULATION_ISLAND);
            typed_call!(FAMILY,0x00c9_11d0, crate::havok::hkpworld_b::lock_island_for_constraint_update(e, Ptr::new(world), island));
            let dispatcher = e.mem.u32(world + WORLD_BROAD_PHASE_DISPATCHER);
            let removed_data = e.mem.u32(removed);
            let removed_size = e.mem.u32(removed + 4);
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(removed_data), removed_size as i32));
            let added_size = e.mem.u32(added + 4);
            let allocator = heap_allocator(e);
            let accepted = e.vcall(allocator, 0x24, &args![added_size << 10]).u8() != 0;
            if accepted {
                profile_record(e, PROFILE_ST_ADD_AGENTS);
                let filter = e.mem.u32(world + WORLD_COLLISION_FILTER);
                let filter_part = if filter != 0 { filter + 8 } else { 0 };
                let dispatcher = e.mem.u32(world + WORLD_BROAD_PHASE_DISPATCHER);
                let added_data = e.mem.u32(added);
                typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(added_data), added_size as i32, Ptr::new(filter_part)));
            }
            let island = e.mem.u32(e.mem.u32(entities) + ENTITY_SIMULATION_ISLAND);
            typed_call!(FAMILY,0x00c9_1210, crate::havok::hkpworld_b::unlock_island_for_constraint_update(e, Ptr::new(world), island));
        }
        profile_record(e, PROFILE_LT);
        // Release the pair arrays: the stack memory in reverse order, and the
        // heap memory of an array that outgrew it.
        for (array, top) in [(removed, removed_top), (added, added_top)] {
            if e.mem.u32(array) == top {
                e.mem.set_u32(array + 4, 0);
            }
            stack_release(e, top);
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(array);
                heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
            }
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
    });
}

// Typed from 00d0db40
pub fn hkp_continuous_simulation_collide_entities_of_one_island_narrow_phase_continuous_toi_only(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
    input: u32,
    map: u32,
) {
    let first = e.mem.u32(entities);
    let island = e.mem.u32(first + ENTITY_SIMULATION_ISLAND);
    let island_size = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let flags = stack_alloc(e, island_size);
    let flags_capacity = island_size | 0x8000_0000;
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(flags),
            0u32 as i32,
            island_size
        )
    );
    e.with_stack(0x30c8, |e, output| {
        let output = output.addr();
        e.mem.set_u32(
            output + OUTPUT_TOI_TIME,
            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
        );
        e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
        e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
        e.mem.set_u32(output + 4, island);
        profile_record(e, PROFILE_TT_NARROW_PHASE_TOI);
        let local = e.mem.alloc(12);
        let mut i = 0;
        'bodies: while i < count {
            let body = e.mem.u32(entities + 4 * i as u32);
            let storage_index = e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            e.mem.set_u8(flags + storage_index, 1);
            e.mem.set_u32(local, 0);
            e.mem.set_u32(local + 4, 0);
            e.mem.set_u32(local + 8, 0x8000_0000);
            typed_call!(FAMILY,0x00d0_8260, crate::havok::dispatch_ops::hkplinkedcollidable::hkp_linked_collidable_get_collision_entries_sorted(e, Ptr::new(body + ENTITY_COLLIDABLE), Ptr::new(local)));
            let mut j = 0;
            while j < e.mem.i32(local + 4) {
                let pair = e.mem.u32(local) + 8 * j as u32;
                let other_collidable = e.mem.u32(pair + 4);
                let other = other_collidable.wrapping_add(
                    e.mem.i8(other_collidable + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                );
                let skip = e.mem.u32(other + ENTITY_SIMULATION_ISLAND) == island
                    && e.mem
                        .u8(flags + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32)
                        != 0;
                if !skip {
                    let entry = e.mem.u32(pair);
                    let world = e.get(this, HkpContinuousSimulation::world).addr();
                    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
                    let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                    let quality_base = dispatcher.wrapping_add(quality as u32);
                    if e.mem.u32(quality_base + 0x1c30) != 0 && e.mem.u8(quality_base + 0x1c34) == 0
                    {
                        e.mem.set_u32(
                            output + OUTPUT_TOI_TIME,
                            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                        );
                        e.mem.set_u32(output, output + 0x10);
                        e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                        let input_dispatcher = e.mem.u32(input);
                        let quality_info = input_dispatcher
                            .wrapping_add(
                                ((e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6) as u32,
                            )
                            .wrapping_add(0x1c20);
                        e.mem.set_u32(input + 0x60, quality_info);
                        let creation = e.mem.u32(quality_info + 0x10);
                        e.mem.set_u32(input + 0x14, creation);
                        let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                        typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(input), Ptr::new(output)); words entry,input,output,manager);
                        if e.global::<u32>(ABORT_FLAG) == 1 {
                            release_array(e, local, 8);
                            break 'bodies;
                        }
                        if e.mem.u32(output) != output + 0x10 {
                            let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                            let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                            let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                            e.vcall(
                                manager,
                                0x18,
                                &args![collidable_a, collidable_b, input, output],
                            );
                        }
                        if time_was_set(e, output) {
                            typed_call!(FAMILY,0x00d0_d150, crate::havok::dispatch_ops::hkpcontinuoussimulation::hkp_continuous_simulation_add_toi_event(e, this.cast(), output, entry));
                        }
                    } else {
                        let uid = e.mem.u32(body + ENTITY_UID);
                        let known = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map), uid, 0u32));
                        if known == 0 {
                            e.call(ADD_REFERENCE, &args![body]);
                            let uid = e.mem.u32(body + ENTITY_UID);
                            let allocator = heap_allocator(e);
                            e.call(MAP_INSERT, &args![map, allocator, uid, body]);
                        }
                    }
                }
                j += 1;
            }
            release_array(e, local, 8);
            i += 1;
        }
        e.mem.free(local);
    });
    profile_record(e, PROFILE_END);
    stack_release(e, flags);
    if (flags_capacity as i32) >= 0 {
        heap_free(e, flags, flags_capacity & 0x3fff_ffff);
    }
}

// Typed from 00d0e210
pub fn hkp_continuous_simulation_handle_simple_toi(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
    event: u32,
    _unused_1: u32,
    time: f32,
) {
    profile_record(e, PROFILE_TT_SIMPLE_TOI);
    let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, simulation_world);
    e.with_stack(0x30, |e, block| {
        let first = block.addr();
        let second = first + 0xc;
        e.mem.set_u32(first, first + 0x18);
        e.mem.set_u32(first + 4, 0);
        e.mem.set_u32(first + 8, 0x8000_0002);
        let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
        e.vcall(manager, 0x48, &args![event, x87_quiet(time), first]);
        e.mem.set_u32(second, first + 0x20);
        e.mem.set_u32(second + 4, 0);
        e.mem.set_u32(second + 8, 0x8000_0002);
        for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
            let body = e.mem.u32(event + slot);
            if e.mem.u8(body + ENTITY_QUALITY_TYPE) == 3 {
                let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                e.call(
                    FREEZE_MOTION_STATE,
                    &args![event_time, body + ENTITY_MOTION_STATE],
                );
                let collision_input = e.mem.u32(world + WORLD_COLLISION_INPUT);
                typed_call!(
                    FAMILY,
                    0x00cc_0ea0,
                    crate::havok::sdk::hkpworldagentutil::hkp_world_agent_util_invalidate_tim(
                        e,
                        Ptr::new(body),
                        collision_input
                    )
                );
                let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
                while i >= 0 {
                    let queued = e.get(this, HkpContinuousSimulation::event_data)
                        + i as u32 * TOI_EVENT_SIZE;
                    if e.mem.u32(queued + EVENT_ENTITY_A) == body
                        || e.mem.u32(queued + EVENT_ENTITY_B) == body
                    {
                        notify_event_island(e, queued);
                        remove_event_at(e, this, i);
                    }
                    i -= 1;
                }
                push_word(e, second, body);
            }
        }
        notify_event_island(e, event);
        let moved = e.mem.u32(second + 4);
        if moved != 0 {
            let collision_input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            let this_address = this.addr();
            let bodies = e.mem.u32(second);
            e.vcall(
                this_address,
                0x3c,
                &args![
                    bodies,
                    moved,
                    collision_input,
                    this_address + SIM_ENTITIES_MAP
                ],
            );
        }
        for array in [second, first] {
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(array);
                heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(4));
            }
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
    });
    let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, simulation_world);
    profile_record(e, PROFILE_END);
}

// Typed from 00d0e4b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_ls_toi_activate_entities_and_check_constraints(
    e: &mut Engine,
    input: u32,
    min_priority: i32,
    time: f32,
    entities: u32,
    flags: u32,
    new_entities: u32,
    constraints: u32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let saved_top = e.mem.u32(router);
    e.mem.set_u32(router, saved_top + 0x1000);
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x44`, three pushes): 0x50 bytes from a
    // 16-byte boundary, the collected entries at +0x30 (00d0e4c6).
    e.with_stack(0x50 + 0x10, |e, raw| {
        let collected = ((raw.addr() + 0xf) & !0xf) + 0x30;
        e.mem.set_u32(collected, saved_top);
        e.mem.set_u32(collected + 4, 0);
        e.mem.set_u32(collected + 8, 0x8000_03e8);
        let mut i = 0;
        while i < e.mem.i32(entities + 4) {
            let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
            let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            if e.mem.u8(slot) == 0 {
                e.mem.set_u8(slot, 1);
                typed_call!(FAMILY,0x00cf_1510, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(e, Ptr::new(body + ENTITY_SWEPT_TRANSFORM), x87_quiet(time), Ptr::new(body + ENTITY_MOTION_STATE)));
            }
            let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            e.mem.set_u8(slot, 8);
            typed_call!(FAMILY,0x00d0_d2c0, crate::havok::patching_ops::hkpcontinuoussimulation::hk_ls_collect_agent_entries_to_process(e, body, min_priority, time, flags, collected));
            i += 1;
        }
        let old_start = e.mem.u32(input + 0x50);
        let old_end = e.mem.u32(input + 0x54);
        let old_delta = e.mem.u32(input + 0x58);
        let old_inverse = e.mem.u32(input + 0x5c);
        e.mem.set_u32(input + 0x54, x87_quiet_bits(time.to_bits()));
        let delta = crate::native::to_float(time as f64 - e.mem.f32(input + 0x50) as f64);
        e.mem.set_u32(input + 0x58, x87_quiet_bits(delta.to_bits()));
        let inverse = if 0.0 < delta {
            crate::native::to_float(1.0 / delta as f64)
        } else {
            0.0
        };
        e.mem.set_f32(input + 0x5c, inverse);
        let first_body = e.mem.u32(e.mem.u32(entities));
        let simulation = e
            .mem
            .u32(e.mem.u32(first_body + ENTITY_WORLD) + WORLD_SIMULATION);
        let island = e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND);
        let flagged_simulation = (simulation & 0xffff_ff00) | 1;
        let collected_data = e.mem.u32(collected);
        let collected_size = e.mem.u32(collected + 4);
        e.vcall(
            simulation,
            0x48,
            &args![
                collected_data,
                collected_size,
                input,
                island,
                flagged_simulation
            ],
        );
        e.mem.set_u32(input + 0x50, old_start);
        e.mem.set_u32(input + 0x54, old_end);
        e.mem.set_u32(input + 0x58, old_delta);
        e.mem.set_u32(input + 0x5c, old_inverse);
        if saved_top == e.mem.u32(collected) {
            e.mem.set_u32(collected + 4, 0);
        }
        stack_release(e, saved_top);
        let capacity = e.mem.u32(collected + 8);
        e.mem.set_u32(collected + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(collected);
            heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(4));
        }
    });
    let mut k = 0;
    while k < e.mem.i32(entities + 4) {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * k as u32);
        let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
        e.mem.set_u8(slot, 0x10);
        let master_count = e.mem.u16(body + ENTITY_MASTER_CONSTRAINT_COUNT) as u32;
        for j in 0..master_count {
            let internal = e.mem.u32(body + ENTITY_MASTER_CONSTRAINTS) + 0x30 * j;
            toi_visit_constraint(
                e,
                internal,
                body,
                min_priority,
                time,
                flags,
                new_entities,
                constraints,
            );
        }
        let constraints_before = e.mem.i32(constraints + 4);
        let entities_before = e.mem.i32(new_entities + 4);
        let slave_count = e.mem.i32(body + ENTITY_SLAVE_CONSTRAINT_COUNT);
        for m in 0..slave_count {
            let instance = e
                .mem
                .u32(e.mem.u32(body + ENTITY_SLAVE_CONSTRAINTS) + 4 * m as u32);
            let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
            toi_visit_constraint(
                e,
                internal,
                body,
                min_priority,
                time,
                flags,
                new_entities,
                constraints,
            );
        }
        let added = e.mem.i32(constraints + 4) - constraints_before;
        if added > 1 {
            let start = e.mem.u32(constraints) + 4 * constraints_before as u32;
            typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, start, 0u32 as i32, added - 1i32, COMPARE_CONSTRAINTS));
        }
        let added = e.mem.i32(new_entities + 4) - entities_before;
        if added > 1 {
            let start = e.mem.u32(new_entities) + 4 * entities_before as u32;
            typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, start, 0u32 as i32, added - 1i32, COMPARE_ENTITIES));
        }
        k += 1;
    }
}

// Typed from 00d0ef40
pub fn hkp_continuous_simulation_collide_internal(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    step_info: u32,
) {
    profile_record(e, PROFILE_TT_COLLIDE);
    if e.get(this, HkpContinuousSimulation::word_28) != 0 {
        let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
        while i >= 0 {
            let event =
                e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
            notify_event_island(e, event);
            i -= 1;
        }
        e.set(this, HkpContinuousSimulation::event_count, 0);
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    for k in 0..4 {
        let word = e.mem.u32(step_info + 4 * k);
        e.mem.set_u32(world + WORLD_STEP_INFO + 4 * k, word);
    }
    let input = e
        .mem
        .u32(e.get(this, HkpContinuousSimulation::world).addr() + WORLD_COLLISION_INPUT);
    for k in 0..4 {
        let word = e.mem.u32(step_info + 4 * k);
        e.mem
            .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * k, word);
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    let scaled = e.mem.f32(world + WORLD_VALUE_300) as f64 * e.mem.f32(step_info + 8) as f64;
    e.mem
        .set_f32(world + WORLD_SCALED_2EC, crate::native::to_float(scaled));
    let scaled = e.mem.i32(world + WORLD_INTEGER_2F4) as f64 * e.mem.f32(step_info + 12) as f64;
    e.mem
        .set_f32(world + WORLD_SCALED_2F0, crate::native::to_float(scaled));
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let islands = e.get(this, HkpContinuousSimulation::world).addr() + WORLD_ACTIVE_ISLANDS;
    let mut i = 0;
    while e.mem.i32(islands + 4) > i {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * i as u32);
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        let entities = e.mem.u32(island + ISLAND_ENTITY_DATA);
        let count = e.mem.i32(island + ISLAND_ENTITY_COUNT);
        typed_call!(FAMILY,0x00d0_d3f0, crate::havok::patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous(e, entities, count, world, 0));
        if e.global::<u32>(ABORT_FLAG) == 1 {
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            world_unlock(e, world);
            profile_record(e, PROFILE_END);
            return;
        }
        i += 1;
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let islands = e.get(this, HkpContinuousSimulation::world).addr() + WORLD_ACTIVE_ISLANDS;
    let mut i = 0;
    while e.mem.i32(islands + 4) > i {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * i as u32);
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
        typed_call!(FAMILY,0x00d0_d8b0, crate::havok::service_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_island_narrow_phase_continuous(e, this.cast(), island, input));
        if e.global::<u32>(ABORT_FLAG) == 1 {
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            world_unlock(e, world);
            profile_record(e, PROFILE_END);
            return;
        }
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        if e.mem.u32(world + WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT) != 0 {
            profile_record(e, PROFILE_TT_ISLAND_POST_COLLIDE_CB);
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            typed_call!(
                FAMILY,
                0x00d0_1650,
                crate::havok::callbacks::fire_island_post_collide_callback(
                    e,
                    Ptr::new(world),
                    island,
                    step_info
                )
            );
            profile_record(e, PROFILE_END);
        }
        i += 1;
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    profile_record(e, PROFILE_END);
}

// Typed from 00d0f2e0
pub fn visit_collisions_with_base_simulation(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    typed_call!(FAMILY,0x00cf_9480, crate::havok::vector_ops::hkpsimulation::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(e, this, first, second as i32, third, COLLISION_VISITOR, 0u32));
}

// Typed from 00d0f300
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_ls_localized_solve_toi(
    e: &mut Engine,
    limits: u32,
    solver: u32,
    event: u32,
    manager: u32,
    world: u32,
    bodies: u32,
    flags: u32,
    time: f32,
) -> u32 {
    e.with_stack(0x810, |e, frame| {
        let b = frame.addr();
        // Local arrays (data, size, capacity words; storage behind them).
        let records = b + 0x500;
        let solve_bodies = b + 0x10;
        let manager_bodies = b + 0x40;
        let new_bodies = b + 0x150;
        let constraints = b + 0x260;
        let critical = b + 0x370;
        let counter = b + 0x24;
        let rounds_left = b + 0x28;
        let island_slot = b + 0x2c;
        let saved_top_slot = b + 0x1c;
        let first_slot = b + 0x34;
        let second_slot = b + 0x38;
        let counter_copy = b + 0x3c;
        let flag_byte = b + 0xf;
        let byte_a = b + 0x23;
        let byte_b = b + 0x33;

        e.mem.set_u32(records, b + 0x50c);
        e.mem.set_u32(records + 4, 0);
        e.mem.set_u32(records + 8, 0x8000_0040);
        e.mem.set_u32(counter, 0);
        let first_body = e.mem.u32(event + EVENT_ENTITY_A);
        let island = if e.mem.u8(first_body + ENTITY_MOTION_TYPE) == 5 {
            e.mem
                .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
        } else {
            e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND)
        };
        let island_count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
        e.mem.set_u32(island_slot, island);
        e.mem.set_u32(solve_bodies, 0);
        e.mem.set_u32(solve_bodies + 4, 0);
        e.mem.set_u32(solve_bodies + 8, 0x8000_0000);
        let saved_top = stack_alloc(e, island_count.wrapping_mul(4));
        e.mem.set_u32(solve_bodies + 8, island_count | 0x8000_0000);
        e.mem.set_u32(solve_bodies, saved_top);
        e.mem.set_u32(saved_top_slot, saved_top);

        let event_time = e.mem.f32(event + EVENT_TIME);
        for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
            let body = e.mem.u32(event + slot);
            if e.mem.u8(body + ENTITY_MOTION_TYPE) != 5 {
                let size = e.mem.u32(solve_bodies + 4);
                e.mem.set_u32(e.mem.u32(solve_bodies) + 4 * size, body);
                e.mem.set_u32(solve_bodies + 4, size + 1);
                typed_call!(FAMILY,0x00cf_1510, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(e, Ptr::new(body + ENTITY_SWEPT_TRANSFORM), x87_quiet(event_time), Ptr::new(body + ENTITY_MOTION_STATE)));
                set_body_state(e, flags, body, 2);
            }
        }

        e.mem.set_u32(manager_bodies, b + 0x4c);
        e.mem.set_u32(manager_bodies + 4, 0);
        e.mem.set_u32(manager_bodies + 8, 0x8000_0040);
        // 00d0f41e-00d0f447: `MOV ECX,[EBX+0x14]` (EBX the event) then `CALL [[ECX]+0x48]`:
        // the event's contact manager is asked, not the resource manager at `[EBP+0x14]`
        // (whose vtable `010d4310` holds 0 at +0x48: the call stopped on "open function
        // 00000000" in 00d100a0 when a time-of-impact had to be solved).
        let contact_manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
        e.vcall(
            contact_manager,
            0x48,
            &args![event, x87_quiet(time), manager_bodies],
        );

        if e.mem.u32(manager_bodies + 4) == 0 {
            for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
                let body = e.mem.u32(event + slot);
                if e.mem.u8(body + ENTITY_MOTION_TYPE) != 5 {
                    let motion_state = body + ENTITY_MOTION_STATE;
                    typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(motion_state), Ptr::new(motion_state + 0x70)));
                    let vector = read_vec4(e, motion_state + 0x80);
                    let row_1 = read_vec4(e, motion_state + 0x10);
                    let row_0 = read_vec4(e, motion_state);
                    let row_2 = read_vec4(e, motion_state + 0x20);
                    let base = read_vec4(e, motion_state + 0x50);
                    let result: [f32; 4] = std::array::from_fn(|lane| {
                        let sum = vector[1] * row_1[lane] + vector[0] * row_0[lane];
                        base[lane] - (sum + vector[2] * row_2[lane])
                    });
                    write_vec4(e, motion_state + 0x30, result);
                }
            }
            release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
            return 1;
        }

        // The first two bodies the manager returned.
        let manager_data = e.mem.u32(manager_bodies);
        let first = e.mem.u32(manager_data);
        e.mem.set_u32(first_slot, first);
        if e.mem.i32(manager_bodies + 4) > 1 {
            let second = e.mem.u32(manager_data + 4);
            e.mem.set_u32(second_slot, second);
        } else {
            e.mem.set_u32(second_slot, 0);
        }
        typed_call!(FAMILY,0x00d8_92d0, crate::havok::registry::hk_solve_upload(e));
        let data = e.mem.u32(solve_bodies);
        let size = e.mem.u32(solve_bodies + 4);
        typed_call!(FAMILY,0x00d8_8670, crate::havok::sdk::hkpconstraintsolversetup::internal_add_accumulators(e, Ptr::new(solver), Ptr::new(data), size));
        e.mem.set_u32(new_bodies, b + 0x15c);
        e.mem.set_u32(new_bodies + 8, 0x8000_0040);
        e.mem.set_u32(constraints + 8, 0x8000_0040);
        e.mem.set_u8(flag_byte, 1);
        e.mem.set_u32(new_bodies + 4, 0);
        e.mem.set_u32(constraints, b + 0x26c);
        e.mem.set_u32(constraints + 4, 0);
        let rounds = e.mem.i32(limits + 0x10);
        e.mem.set_i32(rounds_left, rounds);
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);

        if rounds > 0 {
            'rounds: loop {
                e.mem.set_u32(constraints + 4, 0);
                e.mem.set_u32(new_bodies + 4, 0);
                let current = e.mem.u32(counter);
                e.mem.set_u32(counter_copy, current);
                'round: {
                    if e.mem.u8(flag_byte) == 0 {
                        if (current as i32) >= e.mem.i32(records + 4) {
                            break 'round;
                        }
                        e.mem.set_u32(manager_bodies + 4, 0);
                        let min_priority = e.mem.i32(limits);
                        typed_call!(FAMILY,0x00d0_cb00, crate::havok::service_ops::hkpcontinuoussimulation::hk_ls_toi_check_validity_of_constraints(e, solver, input, records, counter_copy, min_priority, flags, solve_bodies, manager_bodies));
                        if e.mem.u32(manager_bodies + 4) == 0 {
                            break 'round;
                        }
                    }
                    let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                    let min_priority = e.mem.i32(limits);
                    typed_call!(FAMILY,0x00d0_e4b0, crate::havok::patching_ops::hkpcontinuoussimulation::hk_ls_toi_activate_entities_and_check_constraints(e, input, min_priority, event_time, manager_bodies, flags, new_bodies, constraints));
                    e.mem.set_u8(flag_byte, 0);
                    let fits = 'fits: {
                        let data = e.mem.u32(new_bodies);
                        let size = e.mem.u32(new_bodies + 4);
                        let r = typed_call!(FAMILY,0x00d8_8310, crate::havok::scalar::buffer_has_room(e, Ptr::new(byte_b), Ptr::new(solver), data, size)).addr();
                        if e.mem.u8(r) == 0 {
                            break 'fits false;
                        }
                        let data = e.mem.u32(constraints);
                        let size = e.mem.u32(constraints + 4);
                        let r = e
                            .call(SET_UP_TOI_SOLVER, &args![byte_a, solver, data, size])
                            .u32();
                        if e.mem.u8(r) == 0 {
                            break 'fits false;
                        }
                        let record_count = e.mem.i32(records + 4);
                        let constraint_count = e.mem.i32(constraints + 4);
                        if e.mem.i32(limits + 0xc) < constraint_count.wrapping_add(record_count) {
                            break 'fits false;
                        }
                        let result_size = e.mem.i32(bodies + 4);
                        let total = e
                            .mem
                            .i32(new_bodies + 4)
                            .wrapping_add(result_size)
                            .wrapping_add(e.mem.i32(solve_bodies + 4));
                        if e.mem.i32(limits + 4) < total {
                            break 'fits false;
                        }
                        let activated = e.mem.i32(manager_bodies + 4).wrapping_add(result_size);
                        if e.mem.i32(limits + 8) < activated {
                            break 'fits false;
                        }
                        true
                    };
                    if fits {
                        let data = e.mem.u32(new_bodies);
                        let size = e.mem.u32(new_bodies + 4);
                        typed_call!(FAMILY,0x00d8_8670, crate::havok::sdk::hkpconstraintsolversetup::internal_add_accumulators(e, Ptr::new(solver), Ptr::new(data), size));
                        let data = e.mem.u32(constraints);
                        let size = e.mem.u32(constraints + 4);
                        typed_call!(FAMILY,0x00d8_8760, crate::havok::sdk::hkpconstraintsolversetup::internal_add_jacobian_schemas(e, Ptr::new(solver), Ptr::new(data), size, Ptr::new(records)));
                        let updated = e.mem.u32(counter_copy);
                        e.mem.set_u32(counter, updated);
                        // Bodies that reached state 0x10 leave the local array.
                        let mut size = e.mem.i32(solve_bodies + 4);
                        let mut i = 0;
                        while i < size {
                            let data = e.mem.u32(solve_bodies);
                            let body = e.mem.u32(data + 4 * i as u32);
                            let slot =
                                e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
                            if e.mem.u8(slot) == 0x10 {
                                size -= 1;
                                e.mem.set_i32(solve_bodies + 4, size);
                                if size != i {
                                    let last = e.mem.u32(data + 4 * size as u32);
                                    e.mem.set_u32(data + 4 * i as u32, last);
                                }
                                i -= 1;
                            }
                            i += 1;
                        }
                        // The manager's bodies are appended to the caller's array.
                        let append_at = e.mem.u32(bodies + 4);
                        let allocator = heap_allocator(e);
                        let data = e.mem.u32(manager_bodies);
                        let size = e.mem.u32(manager_bodies + 4);
                        e.call(
                            ARRAY_INSERT_AT,
                            &args![bodies, allocator, append_at, data, size],
                        );
                        let needed = e
                            .mem
                            .i32(new_bodies + 4)
                            .wrapping_add(e.mem.i32(solve_bodies + 4));
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let allocator = e.mem.u32(router + 0x10);
                        let capacity = (e.mem.u32(solve_bodies + 8) & 0x3fff_ffff) as i32;
                        if capacity < needed {
                            let doubled = capacity.wrapping_add(capacity);
                            let wanted = if needed < doubled { doubled } else { needed };
                            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(solve_bodies), wanted, 4u32 as i32));
                        }
                        let mut k = 0;
                        while e.mem.i32(new_bodies + 4) > k {
                            let body = e.mem.u32(e.mem.u32(new_bodies) + 4 * k as u32);
                            if e.mem.u8(body + ENTITY_MOTION_TYPE) != 4 {
                                let size = e.mem.u32(solve_bodies + 4);
                                e.mem.set_u32(e.mem.u32(solve_bodies) + 4 * size, body);
                                e.mem.set_u32(solve_bodies + 4, size.wrapping_add(1));
                            }
                            k += 1;
                        }
                        let constraint_count = e.mem.i32(constraints + 4);
                        typed_call!(FAMILY,0x00d0_be80, crate::havok::dispatch_ops::hkpcontinuoussimulation::be80_moves_records_touching_fixed_or_keyframed_bodies_to_the_front(e, records, counter, constraint_count));
                        typed_call!(FAMILY,0x00d0_c6d0, crate::havok::dispatch_ops::hkpcontinuoussimulation::c6d0_moves_the_records_whose_bodies_are_both_at_state_0x10(e, records, counter, flags));
                        typed_call!(FAMILY,0x00d8_8340, crate::havok::sdk::hkpconstraintsolversetup::sub_solve(e, Ptr::new(solver), 1u32));
                        if e.mem.u32(constraints + 4) != 0 || e.mem.u32(new_bodies + 4) != 0 {
                            continue 'rounds;
                        }
                        break 'round;
                    }
                    // The solver does not accept the additions.
                    let mut k = 0;
                    while e.mem.i32(manager_bodies + 4) > k {
                        let body = e.mem.u32(e.mem.u32(manager_bodies) + 4 * k as u32);
                        set_body_state(e, flags, body, 8);
                        k += 1;
                    }
                    let mut k = 0;
                    while e.mem.i32(new_bodies + 4) > k {
                        let body = e.mem.u32(e.mem.u32(new_bodies) + 4 * k as u32);
                        set_body_state(e, flags, body, 1);
                        k += 1;
                    }
                    if e.vcall(manager, 0x14, &args![]).u32() == 2 {
                        let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                        let island = e.mem.u32(island_slot);
                        typed_call!(FAMILY,0x00d0_cde0, crate::havok::patching_ops::hkpcontinuoussimulation::hk_ls_backstep_and_freeze_entire_island(e, event_time, island, flags, bodies));
                        invalidate_bodies_and_clear(e, bodies, input);
                        release_array(e, constraints, 4);
                        release_array(e, new_bodies, 4);
                        release_solve_arrays(
                            e,
                            manager_bodies,
                            solve_bodies,
                            records,
                            saved_top_slot,
                        );
                        return 0;
                    }
                }
                // End of a round.
                typed_call!(FAMILY,0x00d8_8340, crate::havok::sdk::hkpconstraintsolversetup::sub_solve(e, Ptr::new(solver), 0u32));
                let left = e.mem.i32(rounds_left).wrapping_sub(1);
                e.mem.set_i32(rounds_left, left);
                if left <= 0 {
                    break;
                }
            }
        }

        // After the rounds.
        'checked: {
            if e.mem.u32(solver + 0x30) == e.mem.u32(solver + 0x38) {
                break 'checked;
            }
            typed_call!(FAMILY,0x00d0_bf30, crate::havok::dispatch_ops::hkpcontinuoussimulation::hk_ls_toi_reset_velocity_accumulators_for_entities(e, solver, solve_bodies));
            typed_call!(FAMILY,0x00d0_ceb0, crate::havok::service_ops::hkpcontinuoussimulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, flag_byte, solver, records, input, 0));
            if e.mem.u8(flag_byte) != 0 {
                break 'checked;
            }
            let mut n = e.mem.i32(limits + 0x14).wrapping_sub(1);
            while n >= 0 {
                let first = e.mem.u32(solver + 4);
                let second = e.mem.u32(solver + 0x30);
                let third = e.mem.u32(solver + 0xc);
                let fourth = e.mem.u32(solver + 0x40);
                e.call(SOLVE_STEP_JACOBIANS, &args![first, second, third, fourth]);
                typed_call!(FAMILY,0x00d0_bf30, crate::havok::dispatch_ops::hkpcontinuoussimulation::hk_ls_toi_reset_velocity_accumulators_for_entities(e, solver, solve_bodies));
                let r = typed_call!(FAMILY,0x00d0_ceb0, crate::havok::service_ops::hkpcontinuoussimulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, byte_a, solver, records, input, 0));
                if e.mem.u8(r) != 0 {
                    break 'checked;
                }
                n = n.wrapping_sub(1);
            }
            e.mem.set_u32(critical, b + 0x37c);
            e.mem.set_u32(critical + 4, 0);
            e.mem.set_u32(critical + 8, 0x8000_0020);
            typed_call!(FAMILY,0x00d0_ceb0, crate::havok::service_ops::hkpcontinuoussimulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, byte_a, solver, records, input, critical));
            if e.vcall(manager, 0x10, &args![critical]).u32() == 2 {
                let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                let island = e.mem.u32(island_slot);
                typed_call!(FAMILY,0x00d0_cde0, crate::havok::patching_ops::hkpcontinuoussimulation::hk_ls_backstep_and_freeze_entire_island(e, event_time, island, flags, bodies));
                invalidate_bodies_and_clear(e, bodies, input);
                release_array(e, critical, 12);
                release_array(e, constraints, 4);
                release_array(e, new_bodies, 4);
                release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
                return 0;
            }
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(critical + 8);
            e.mem.set_u32(critical + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(critical);
                e.vcall(
                    allocator,
                    0x10,
                    &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
                );
            }
        }

        // The event's bodies go into an empty result array.
        if e.mem.u32(bodies + 4) == 0 {
            let allocator = heap_allocator(e);
            typed_call!(FAMILY,0x00d1_0710, crate::havok::patching_ops::hkpcontinuoussimulation::d10710_inserts_with_the_array_function_and_a_final_1(e, bodies, allocator, 0, first_slot));
            let first = e.mem.u32(e.mem.u32(bodies));
            set_body_state(e, flags, first, 0x10);
            if e.mem.u32(second_slot) != 0 {
                let allocator = heap_allocator(e);
                typed_call!(FAMILY,0x00d1_0710, crate::havok::patching_ops::hkpcontinuoussimulation::d10710_inserts_with_the_array_function_and_a_final_1(e, bodies, allocator, 1, second_slot));
                let second = e.mem.u32(e.mem.u32(bodies) + 4);
                set_body_state(e, flags, second, 0x10);
            }
        }
        let mut k = 0;
        while e.mem.i32(bodies + 4) > k {
            let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
            let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
            typed_call!(FAMILY,0x00cf_1b10, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_back_step_motion_state(e, event_time, Ptr::new(body + ENTITY_MOTION_STATE)));
            k += 1;
        }
        let data = e.mem.u32(bodies);
        let size = e.mem.u32(bodies + 4);
        let first = e.mem.u32(solver + 4);
        let second = e.mem.u32(solver);
        let third = e.mem.u32(solver + 0xc);
        typed_call!(FAMILY,0x00d8_8580, crate::havok::sdk::hkpconstraintsolversetup::one_step_integrate(e, first, second, third, Ptr::new(data), size as i32));
        let island = e.mem.u32(island_slot);
        typed_call!(FAMILY,0x00d0_c790, crate::havok::dispatch_ops::hkpcontinuoussimulation::hk_ls_restore_transform_on_bodies_with_updated_transform(e, island, flags, solver));
        let mut k = 0;
        while e.mem.i32(bodies + 4) > k {
            let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
            typed_call!(FAMILY,0x00cc_0ea0, crate::havok::sdk::hkpworldagentutil::hkp_world_agent_util_invalidate_tim(e, Ptr::new(body), input));
            k += 1;
        }
        release_array(e, constraints, 4);
        release_array(e, new_bodies, 4);
        release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
        0
    })
}

// Typed from 00d0fe00
pub fn hkp_continuous_simulation_advance_time(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
) -> u32 {
    let result = typed_call!(FAMILY,0x00d0_ed10, crate::havok::link_ops::hkpcontinuoussimulation::hkp_continuous_simulation_advance_time_internal(e, this.cast()));
    let target = e.get(this, HkpContinuousSimulation::float_20);
    let current = e.get(this, HkpContinuousSimulation::float_14);
    if target <= current {
        if e.mem.u32(this.addr() + SIM_ENTITIES_MAP + 4) & 0x7fff_ffff != 0 {
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            e.vcall(
                this.addr(),
                0x40,
                &args![input, this.addr() + SIM_ENTITIES_MAP],
            );
        }
        if e.global::<u32>(ABORT_FLAG) == 1 {
            return 3;
        }
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        if e.mem.u32(world + WORLD_POST_SIMULATION_LISTENER_COUNT) != 0 {
            profile_record(e, PROFILE_TT_POST_SIM_CB);
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            typed_call!(
                FAMILY,
                0x00d0_1380,
                crate::havok::callbacks::fire_post_simulation_callback(e, Ptr::new(world))
            );
            profile_record(e, PROFILE_END);
        }
    }
    result
}

// Typed from 00d0fed0
pub fn hkp_continuous_simulation_reintegrate_and_recollide_entities(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
    world: u32,
    mode: u32,
) {
    world_lock(e, world);
    let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
    let start = x87_quiet(e.get(this, HkpContinuousSimulation::float_14));
    let saved = [
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 4),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 8),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 12),
    ];
    let end = x87_quiet(e.get(this, HkpContinuousSimulation::float_18));
    let delta = crate::native::to_float(end as f64 - start as f64);
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0 / delta as f64)
    };
    let step = [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ];
    for (k, word) in step.iter().enumerate() {
        e.mem.set_u32(
            input
                + COLLISION_INPUT_STEP_INFO
                + 4 * u32::try_from(k).expect("index fits in a game word"),
            *word,
        );
    }
    let reintegrate = mode & 1 != 0;
    e.with_stack(0x10, |e, step_block| {
        for (k, word) in step.iter().enumerate() {
            e.mem.set_u32(step_block.addr() + 4 * u32::try_from(k).expect("index fits in a game word"), *word);
        }
        if reintegrate {
            for i in 0..count {
                let body = e.mem.u32(entities + 4 * i as u32);
                if e.mem.u8(body + ENTITY_MOTION_TYPE) != 5 {
                    let current = x87_quiet(e.get(this, HkpContinuousSimulation::float_14));
                    typed_call!(FAMILY,0x00cf_1b10, crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_back_step_motion_state(e, current, Ptr::new(body + ENTITY_MOTION_STATE)));
                }
            }
            typed_call!(FAMILY,0x00d2_8680, crate::havok::scene_ops::hkprigidmotionutil::hk_rigid_motion_util_step(e, Ptr::new(step_block.addr()), Ptr::new(entities), count, 0xe0u32));
            let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(input), Ptr::new(entities), count));
        }
    });
    e.vcall(this.addr(), 0x20, &args![entities, count, world, 1u32]);
    if mode & 2 != 0 {
        typed_call!(FAMILY,0x00d0_d3f0, crate::havok::patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous(e, entities, count, world, 0));
    }
    if mode & 4 != 0 {
        let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
        typed_call!(FAMILY,0x00d0_f2e0, crate::havok::patching_ops::hkpcontinuoussimulation::visit_collisions_with_base_simulation(e, this.addr(), entities, count as u32, input));
    } else if reintegrate {
        e.vcall(this.addr(), 0x20, &args![entities, count, world, 2u32]);
    }
    world_unlock(e, world);
    let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
    for (k, word) in saved.iter().enumerate() {
        e.mem.set_u32(
            input
                + COLLISION_INPUT_STEP_INFO
                + 4 * u32::try_from(k).expect("index fits in a game word"),
            *word,
        );
    }
}

// Typed from 00d100a0
pub fn hkp_continuous_simulation_simulate_toi(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
    event: u32,
    first_value: f32,
    second_value: f32,
) {
    e.with_stack(0x400, |e, frame| {
        let b = frame.addr();
        let limits = b + 0x30;
        let event_time_slot = b + 0x20;
        let solve_bodies = b + 0x50;
        let solver = b + 0x160;
        let solver_block = b + 0x1b0;
        let query_in = b + 0x2e0;
        let table_slot = b + 0x18;
        let island_slot = b + 0x14;
        let this_address = this.addr();
        let events_array = this_address + SIM_EVENT_ARRAY;

        for (k, word) in [3u32, 0x3e8, 0x3e8, 0x3e8, 4, 4, 0, 0].iter().enumerate() {
            e.mem.set_u32(limits + 4 * u32::try_from(k).expect("index fits in a game word"), *word);
        }
        let manager = e
            .get(this, HkpContinuousSimulation::toi_resource_manager)
            .addr();
        let answer = e
            .vcall(manager, 0xc, &args![event, events_array, limits])
            .u32();
        if answer == 1 {
            return;
        }
        let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
        world_lock(e, simulation_world);
        let event_time = x87_quiet(e.mem.f32(event));
        e.mem.set_f32(event_time_slot, event_time);
        e.mem.set_u32(solve_bodies, b + 0x5c);
        e.mem.set_u32(solve_bodies + 4, 0);
        e.mem.set_u32(solve_bodies + 8, 0x8000_0040);
        let psi_time = x87_quiet(typed_call!(FAMILY,0x00c9_1030, crate::havok::hkpworld_a::current_psi_time(e, Ptr::new(world))));
        e.mem.set_f32(b + 0x24, psi_time);
        let delta = crate::native::to_float(psi_time as f64 - event_time as f64);
        e.mem.set_f32(b + 0x28, delta);
        let inverse = crate::native::to_float(1.0 / delta as f64);
        e.mem.set_f32(b + 0x2c, inverse);
        typed_call!(FAMILY,0x00d1_05b0, crate::havok::dispatch_ops::hkpcontinuoussimulation::d105b0_copies_the_block_and_quiets_the_floats(e, solver_block, world + 0x1e0));
        e.mem.set_f32(solver_block + 0x120, 1.0);
        let first = x87_quiet(first_value);
        e.mem.set_f32(solver_block + 0x10c, first);
        e.mem.set_u32(solver_block + 0x114, 1);
        e.mem
            .set_f32(solver_block + 0x110, crate::native::to_float(1.0 / first as f64));
        e.mem.set_u32(solver_block + 0x118, 1);
        write_vec4(e, solver_block + 0x10, [0.0; 4]);
        write_vec4(e, solver_block + 0x20, [0.0; 4]);
        let first_float = x87_quiet(e.global::<f32>(TOI_SOLVER_FIRST_PARAMETER));
        let second_float = x87_quiet(e.global::<f32>(TOI_SOLVER_SECOND_PARAMETER));
        typed_call!(FAMILY,0x00c9_0e60, crate::havok::hkpworld_d::solver_info(e, Ptr::new(solver_block), first_float, second_float));
        let violated = e.mem.u32(world + WORLD_VIOLATED_CONSTRAINT_ARRAY);
        typed_call!(FAMILY,0x00cf_a6e0, crate::havok::link_ops::hkpsimulation::hkp_constraint_query_in_set(e, Ptr::new(query_in), Ptr::new(solver_block), Ptr::new(event_time_slot), violated));
        let zero_a = e.mem.u32(b + 0x48);
        let zero_b = e.mem.u32(b + 0x4c);
        typed_call!(FAMILY,0x00d8_81d0, crate::havok::sdk::support_96_nothing_beyond_the_record_is_written::nothing_beyond_the_record_is_written(e, event_time_slot, solver_block, query_in, zero_a, zero_b, solver));
        profile_record_pair(e, PROFILE_LT_TOI, PROFILE_ST_SOLVE_TOI);
        let first_body = e.mem.u32(event + EVENT_ENTITY_A);
        let island = if e.mem.u8(first_body + ENTITY_MOTION_TYPE) == 5 {
            e.mem
                .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
        } else {
            e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND)
        };
        let island_count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
        e.mem.set_u32(island_slot, island);
        let table = stack_alloc(e, island_count);
        e.mem.set_u32(b + 0xc, table);
        typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(table), 0u32 as i32, island_count));
        e.mem.set_u32(table_slot, table);
        let solved = typed_call!(FAMILY,0x00d0_f300, crate::havok::patching_ops::hkpcontinuoussimulation::hk_ls_localized_solve_toi(e, limits, solver, event, manager, world, solve_bodies, table_slot, x87_quiet(second_value)));
        typed_call!(FAMILY,0x00d8_8300, crate::havok::registry::shutdown_solver(e); words solver);
        notify_event_island(e, event);
        if solved == 0 {
            let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
            while i >= 0 {
                let queued =
                    e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
                let body_a = e.mem.u32(queued + EVENT_ENTITY_A);
                let body_b = e.mem.u32(queued + EVENT_ENTITY_B);
                let state_of = |e: &Engine, body: u32| {
                    e.mem
                        .u8(e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32 + table)
                };
                let matches = (e.mem.u32(body_a + ENTITY_SIMULATION_ISLAND) == island
                    && state_of(e, body_a) == 0x10)
                    || (e.mem.u32(body_b + ENTITY_SIMULATION_ISLAND) == island
                        && state_of(e, body_b) == 0x10);
                if matches {
                    notify_event_island(e, queued);
                    remove_event_at(e, this, i);
                }
                i -= 1;
            }
            let data = e.mem.u32(solve_bodies);
            let size = e.mem.u32(solve_bodies + 4);
            e.call(ADD_REFERENCES, &args![data, size, 4u32]);
        } else {
            e.mem.set_u32(solve_bodies + 4, 0);
        }
        stack_release(e, table);
        e.vcall(manager, 0x18, &args![event, events_array, limits]);
        profile_record(e, PROFILE_ST_PENDING_OPERATIONS);
        profile_record(e, PROFILE_ST_COLLIDE);
        let mut size = e.mem.i32(solve_bodies + 4);
        if size != 0 {
            let mut i = size - 1;
            while i >= 0 {
                let data = e.mem.u32(solve_bodies);
                let body = e.mem.u32(data + 4 * i as u32);
                if e.mem.u32(body + ENTITY_WORLD) == 0 {
                    size -= 1;
                    e.mem.set_i32(solve_bodies + 4, size);
                    if size != i {
                        let last = e.mem.u32(data + 4 * size as u32);
                        e.mem.set_u32(data + 4 * i as u32, last);
                    }
                    e.call(REMOVE_REFERENCE, &args![body]);
                    size = e.mem.i32(solve_bodies + 4);
                }
                i -= 1;
            }
            let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            let data = e.mem.u32(solve_bodies);
            if size != 0 {
                typed_call!(FAMILY,0x00d0_d3f0, crate::havok::patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous(e, data, size, world, 0));
                if e.global::<u32>(ABORT_FLAG) != 1 {
                    e.vcall(
                        this_address,
                        0x3c,
                        &args![data, size, input, this_address + SIM_ENTITIES_MAP],
                    );
                }
            }
            let data = e.mem.u32(solve_bodies);
            let size = e.mem.u32(solve_bodies + 4);
            e.call(PROCESS_REFERENCE_ARRAY, &args![data, size, 4u32]);
        }
        let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
        world_unlock(e, simulation_world);
        profile_record(e, PROFILE_LT);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(solve_bodies + 8);
        e.mem.set_u32(solve_bodies + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(solve_bodies);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00d10710
pub fn d10710_inserts_with_the_array_function_and_a_final_1(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    e.call(ARRAY_INSERT_AT, &args![this, first, second, third, 1u32]);
}

// Typed from 00d10730
pub fn hkp_continuous_simulation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    flags: u32,
) -> Ptr<HkpContinuousSimulation> {
    typed_call!(
        FAMILY,
        0x00d0_d0d0,
        crate::havok::patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_destroy(
            e,
            this.cast()
        )
    );
    if flags & 1 != 0 {
        let allocator = heap_allocator(e);
        let size = e.mem.u16(this.addr() + 4) as u32;
        e.vcall(allocator, 0x08, &args![this.addr(), size]);
    }
    this
}
