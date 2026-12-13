use super::layouts::HkpContinuousSimulation;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABORT_FLAG: u32 = 0x0126_9200;
const COLLISION_INPUT_STEP_INFO: u32 = 0x50;
const ENTITY_UID: u32 = 0xd4;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const EVENT_QUALITY_BYTE: u32 = 8;
const EVENT_TIME: u32 = 0;
const TOI_EVENT_SIZE: u32 = 0x70;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_ROTATE_NORMAL: u32 = 0xdc;
const WORLD_STEP_INFO: u32 = 0x1d0;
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
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_TT_PHYSICS: u32 = 0x010c_c568;
const PROFILE_TT_RECOLLIDE_AFTER_STEP_FAILURE: u32 = 0x010c_d4f8;
const PROFILE_TT_TOIS: u32 = 0x010c_d4f0;
const SNAP_SIMULATE_TIME: u32 = 0x00cf_89c0;
fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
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
// Typed from 00d0bc80
pub fn orders_by_the_key_of_the_picked_object(
    e: &mut Engine,
    out: Ptr,
    first: Ptr,
    second: Ptr,
) -> u32 {
    let key = |e: &Engine, list: u32| -> u32 {
        let index = u32::from(e.mem.u8(list.wrapping_add(0x1a)));
        let object = e
            .mem
            .u32(list.wrapping_add(index.wrapping_mul(4)).wrapping_add(4));
        e.mem.u32(object.wrapping_add(0xd4))
    };
    let first_list = e.mem.u32(first.addr().wrapping_add(0x30));
    let second_list = e.mem.u32(second.addr().wrapping_add(0x30));
    let less = if key(e, first_list) < key(e, second_list) {
        true
    } else if key(e, first_list) == key(e, second_list) {
        first_list < second_list
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(less));
    out.addr()
}

// Typed from 00d0e9c0
pub fn hkp_continuous_simulation_handle_all_tois_till(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    time: f32,
) -> u32 {
    // +0 result byte, +4 rotate-normal value, +0x10 copy of the event.
    e.with_stack(0x90, |e, scratch| {
        let result_byte = scratch.addr();
        let rotate_normal = scratch.addr() + 4;
        let copy = scratch.addr() + 0x10;
        loop {
            let locked_world = e.get(this, HkpContinuousSimulation::world).addr();
            world_lock(e, locked_world);
            loop {
                let mut best_time = x87_quiet(time);
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                let rotate = x87_quiet(e.mem.f32(world + WORLD_ROTATE_NORMAL));
                e.mem.set_f32(rotate_normal, rotate);
                let mut best: i32 = -1;
                let events = e.get(this, HkpContinuousSimulation::event_data);
                let mut best_event = 0u32;
                let count = e.get(this, HkpContinuousSimulation::event_count);
                for i in 0..count {
                    let event = events + i as u32 * TOI_EVENT_SIZE;
                    let event_time = e.mem.f32(event + EVENT_TIME);
                    if best_time > event_time {
                        best = i;
                        best_time = x87_quiet(event_time);
                        best_event = event;
                    } else if best_time == event_time && best != -1 {
                        let first = e.mem.u32(e.mem.u32(event + EVENT_ENTITY_A) + ENTITY_UID);
                        let second = e.mem.u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_UID);
                        let best_first = e
                            .mem
                            .u32(e.mem.u32(best_event + EVENT_ENTITY_A) + ENTITY_UID);
                        let best_second = e
                            .mem
                            .u32(e.mem.u32(best_event + EVENT_ENTITY_B) + ENTITY_UID);
                        if first < best_first || (first == best_first && second < best_second) {
                            best = i;
                            best_time = x87_quiet(event_time);
                            best_event = event;
                        }
                    }
                }
                if best < 0 {
                    world_unlock(e, locked_world);
                    return 0;
                }
                typed_call!(FAMILY,0x00d0_bc20, crate::havok::dispatch_ops::hkpcontinuoussimulation::bc20_marks_the_event_and_stores_whether_bit_three_is_clear(e, result_byte, best_event, rotate_normal));
                if e.mem.u8(result_byte) == 0 {
                    remove_event_at(e, this, best);
                    continue;
                }
                let bytes = e.mem.bytes(best_event, TOI_EVENT_SIZE);
                e.mem.write(copy, &bytes);
                remove_event_at(e, this, best);
                let event_time = x87_quiet(e.mem.f32(copy + EVENT_TIME));
                e.set(this, HkpContinuousSimulation::float_14, event_time);
                let end = x87_quiet(e.get(this, HkpContinuousSimulation::float_18));
                let delta = crate::native::to_float(end as f64 - event_time as f64);
                let inverse = if delta == 0.0 {
                    0.0
                } else {
                    crate::native::to_float(1.0 / delta as f64)
                };
                let step = [
                    event_time.to_bits(),
                    end.to_bits(),
                    delta.to_bits(),
                    inverse.to_bits(),
                ];
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
                for (k, word) in step.iter().enumerate() {
                    e.mem.set_u32(world + WORLD_STEP_INFO + 4 * u32::try_from(k).expect("index fits in a game word"), *word);
                    e.mem
                        .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * u32::try_from(k).expect("index fits in a game word"), *word);
                }
                let rotate = e.mem.f32(rotate_normal);
                let this_value = x87_quiet(e.get(this, HkpContinuousSimulation::float_1c));
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                if e.mem.u8(copy + EVENT_QUALITY_BYTE) != 0 {
                    e.call(0x00d0_e210, &args![this,
                        world,
                        copy,
                        this_value.to_bits(),
                        rotate,]);
                } else {
                    e.vcall(this.addr(), 0x44, &args![world, copy, this_value, rotate]);
                }
                let processed = e.get(this, HkpContinuousSimulation::processed_toi_count);
                e.set(
                    this,
                    HkpContinuousSimulation::processed_toi_count,
                    processed.wrapping_add(1),
                );
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    world_unlock(e, locked_world);
                    return 3;
                }
                world_unlock(e, locked_world);
                break;
            }
        }
    })
}

// Typed from 00d0ed10
pub fn hkp_continuous_simulation_advance_time_internal(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
) -> u32 {
    profile_record(e, PROFILE_TT_PHYSICS);
    if e.get(this, HkpContinuousSimulation::word_28) != 0 {
        profile_record(e, PROFILE_TT_RECOLLIDE_AFTER_STEP_FAILURE);
        let result = typed_call!(
            FAMILY,
            0x00cf_8820,
            crate::havok::dispatch_ops::hkpsimulation::hkp_simulation_re_collide_after_step_failure(
                e,
                this.cast()
            )
        );
        if result != 0 {
            profile_record(e, PROFILE_END);
            profile_record(e, PROFILE_END);
            return result;
        }
        profile_record(e, PROFILE_END);
    }
    let target = x87_quiet(e.call(SNAP_SIMULATE_TIME, &args![this]).f32());
    if e.get(this, HkpContinuousSimulation::event_count) != 0 {
        profile_record(e, PROFILE_TT_TOIS);
        let result = typed_call!(FAMILY,0x00d0_e9c0, crate::havok::link_ops::hkpcontinuoussimulation::hkp_continuous_simulation_handle_all_tois_till(e, this.cast(), target));
        if result != 0 {
            e.set(this, HkpContinuousSimulation::word_28, result);
            profile_record(e, PROFILE_END);
            profile_record(e, PROFILE_END);
            return result;
        }
        profile_record(e, PROFILE_END);
    }
    e.set(this, HkpContinuousSimulation::word_28, 0);
    e.set(this, HkpContinuousSimulation::float_14, target);
    profile_record(e, PROFILE_END);
    0
}
