use super::layouts::HkpContinuousSimulation;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EVENT_TIME: u32 = 0;
const TOI_EVENT_SIZE: u32 = 0x70;
const WORLD_SIMULATION: u32 = 8;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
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
const ABORT_FLAG: u32 = 0x0126_9200;
const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
const ENTITY_COLLIDABLE: u32 = 0x10;
const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
const ENTRIES_DETERMINISTIC_UNCHECKED: u32 = 0x00d0_81d0;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const OUTPUT_EXTRA: u32 = 0x3080;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_TT_RECOLLIDE_PSI: u32 = 0x010c_cd50;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn heap_free(e: &mut Engine, pointer: u32, bytes: u32) {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 0x10, &args![pointer, bytes]);
}
fn map_first_used(e: &Engine, map: u32) -> i32 {
    map_scan(e, map, 0)
}
fn map_next_used(e: &Engine, map: u32, slot: i32) -> i32 {
    map_scan(e, map, slot + 1)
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
fn push_pair_grow(e: &mut Engine, array: u32, first: u32, second: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let element = e.mem.u32(array) + 8 * size;
    e.mem.set_u32(element, first);
    e.mem.set_u32(element + 4, second);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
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
fn map_scan(e: &Engine, map: u32, from: i32) -> i32 {
    let hash_mask = e.mem.i32(map + 8);
    let mut slot = from;
    while slot <= hash_mask && e.mem.u32(e.mem.u32(map) + 8 * slot as u32) == 0xffff_ffff {
        slot += 1;
    }
    slot
}
fn profile_stream(e: &mut Engine) -> u32 {
    let slot = e.global::<u32>(PROFILE_SLOT);
    e.call(TLS_GET_VALUE, &args![slot]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
// Typed from 00d0bd00
pub fn hkp_continuous_simulation_warp_time(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    delta: f32,
) {
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    let simulation = Ptr::<HkpContinuousSimulation>::new(e.mem.u32(world + WORLD_SIMULATION));
    let count = e.get(simulation, HkpContinuousSimulation::event_count);
    for i in 0..count {
        let events = e.get(simulation, HkpContinuousSimulation::event_data);
        let time_address = events + i as u32 * TOI_EVENT_SIZE + EVENT_TIME;
        let time = e.mem.f32(time_address);
        e.mem.set_f32(
            time_address,
            crate::native::to_float(time as f64 + delta as f64),
        );
    }
}

// Typed from 00d0bfc0
pub fn hkp_continuous_simulation_remove_collision_information_for_agent(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entry: u32,
) {
    let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
    while i >= 0 {
        let events = e.get(this, HkpContinuousSimulation::event_data);
        let manager = e
            .mem
            .u32(events + i as u32 * TOI_EVENT_SIZE + EVENT_CONTACT_MANAGER);
        if manager == e.mem.u32(entry + ENTRY_CONTACT_MANAGER) {
            remove_event_at(e, this, i);
        }
        i -= 1;
    }
}

// Typed from 00d0de70
pub fn hkp_continuous_simulation_collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    input: u32,
    map: u32,
) {
    profile_record(e, PROFILE_TT_RECOLLIDE_PSI);
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let visited = e.mem.alloc(12);
    e.mem.set_u32(visited, 0);
    e.mem.set_u32(visited + 4, 0);
    e.mem.set_u32(visited + 8, 0xffff_ffff);
    let allocator = heap_allocator(e);
    e.call(MAP_RESERVE, &args![visited, allocator, 0u32]);
    let pairs = e.mem.alloc(12);
    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 4, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    let mut slot = map_first_used(e, map);
    while slot <= e.mem.i32(map + 8) {
        let body = e.mem.u32(e.mem.u32(map) + 8 * slot as u32 + 4);
        let entries = e
            .call(
                ENTRIES_DETERMINISTIC_UNCHECKED,
                &args![body + ENTITY_COLLIDABLE],
            )
            .u32();
        let entry_count = e.mem.i32(entries + 4);
        let mut j = 0;
        while j < entry_count {
            let entry = e.mem.u32(e.mem.u32(entries) + 8 * j as u32);
            let seen = e
                .call(MAP_GET_WITH_DEFAULT, &args![visited, entry, 0u32])
                .u32();
            if seen == 0 {
                let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
                let block = dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20);
                let creation = e.mem.u32(block + 0x10);
                let byte = e.mem.u8(block + 0x14);
                let at_rest = 0.0f32 == e.mem.f32(body + ENTITY_INV_DELTA_TIME);
                if creation == 0 || (byte != 0 && at_rest) {
                    let mut island = e.mem.u32(body + ENTITY_SIMULATION_ISLAND);
                    if e.mem.u8(body + ENTITY_MOTION_TYPE) == 5 {
                        let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                        let body_b = collidable_b.wrapping_add(
                            e.mem.i8(collidable_b + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                        );
                        let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                        let body_a = collidable_a.wrapping_add(
                            e.mem.i8(collidable_a + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                        );
                        let other = body_b ^ body_a ^ body;
                        island = e.mem.u32(other + ENTITY_SIMULATION_ISLAND);
                    }
                    let allocator = heap_allocator(e);
                    e.call(MAP_INSERT, &args![visited, allocator, entry, 0u32]);
                    push_pair_grow(e, pairs, entry, island);
                }
            }
            j += 1;
        }
        e.call(REMOVE_REFERENCE, &args![body]);
        slot = map_next_used(e, map, slot);
    }
    e.call(MAP_CLEAR, &args![map]);
    let pair_count = e.mem.i32(pairs + 4);
    if pair_count > 0 {
        e.with_stack(0x30c8, |e, output| {
            let output = output.addr();
            let mut k = 0;
            while k < pair_count {
                let pair = e.mem.u32(pairs) + 8 * k as u32;
                let entry = e.mem.u32(pair);
                let island = e.mem.u32(pair + 4);
                e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
                e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
                e.mem.set_u32(output + 4, island);
                e.mem.set_u32(
                    output + OUTPUT_TOI_TIME,
                    x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                );
                e.mem.set_u32(output, output + 0x10);
                e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                let dispatcher = e.mem.u32(input);
                let quality_info = dispatcher
                    .wrapping_add(((e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6) as u32)
                    .wrapping_add(0x1c20);
                e.mem.set_u32(input + 0x60, quality_info);
                let creation = e.mem.u32(quality_info + 0x10);
                e.mem.set_u32(input + 0x14, creation);
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(input), Ptr::new(output)); words entry,input,output,manager);
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    return;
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
                k += 1;
            }
        });
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    profile_record(e, PROFILE_END);
    let capacity = e.mem.u32(pairs + 8);
    e.mem.set_u32(pairs + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(pairs);
        heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
    }
    e.mem.free(pairs);
    let allocator = heap_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![visited, allocator]);
    e.call(MAP_DESTRUCTOR, &args![visited]);
    e.mem.free(visited);
}
