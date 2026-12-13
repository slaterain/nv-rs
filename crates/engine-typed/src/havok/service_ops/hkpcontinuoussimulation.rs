use super::layouts::HkpContinuousSimulation;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_CENTER_OF_MASS_0: u32 = 0x130;
const ENTITY_CENTER_OF_MASS_1: u32 = 0x140;
const ENTITY_DELTA_ANGLE: u32 = 0x180;
const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
const ENTITY_SOLVER_DATA: u32 = 0xa4;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const INSTANCE_INTERNAL: u32 = 0x30;
const INSTANCE_PRIORITY: u32 = 0x1c;
const INTERNAL_ENTITY_A: u32 = 4;
const INTERNAL_ENTITY_B: u32 = 8;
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
fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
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
fn take_record_to_front(e: &mut Engine, records: u32, counter: u32, record: u32) {
    let slot = e.mem.u32(counter);
    e.mem.set_u32(counter, slot.wrapping_add(1));
    let target = e.mem.u32(records) + 12u32.wrapping_mul(slot);
    swap_records(e, record, target);
}
fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (i, lane) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(e.mem.u32(array) + 4 * size, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn swap_records(e: &mut Engine, first: u32, second: u32) {
    let a = [e.mem.u32(first), e.mem.u32(first + 4), e.mem.u32(first + 8)];
    let b = [
        e.mem.u32(second),
        e.mem.u32(second + 4),
        e.mem.u32(second + 8),
    ];
    for (i, word) in b.iter().enumerate() {
        e.mem.set_u32(
            first + 4 * u32::try_from(i).expect("index fits in a game word"),
            *word,
        );
    }
    for (i, word) in a.iter().enumerate() {
        e.mem.set_u32(
            second + 4 * u32::try_from(i).expect("index fits in a game word"),
            *word,
        );
    }
}
const INSTANCE_DATA: u32 = 0xc;
const ABORT_FLAG: u32 = 0x0126_9200;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const ISLAND_BYTES_USED: u32 = 0x58;
const ISLAND_SECTORS: u32 = 0x5c;
const ISLAND_SECTOR_COUNT: u32 = 0x60;
const OUTPUT_EXTRA: u32 = 0x3080;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_TT_NARROW_PHASE: u32 = 0x010c_c54c;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn time_was_set(e: &Engine, output: u32) -> bool {
    f64::from(e.mem.f32(output + OUTPUT_TOI_TIME)) != e.mem.f64(TOI_TIME_SENTINEL)
}
const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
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
// Typed from 00d0cb00
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_ls_toi_check_validity_of_constraints(
    e: &mut Engine,
    context: u32,
    conversion_info: u32,
    records: u32,
    counter: u32,
    min_priority: i32,
    flags: u32,
    entities: u32,
    out_entities: u32,
) {
    let entity_count = e.mem.u32(entities + 4);
    let saved_top = stack_alloc(e, entity_count << 5);
    let mut cursor = saved_top;
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let accumulator = e
            .mem
            .u32(body + ENTITY_SOLVER_DATA)
            .wrapping_add(e.mem.u32(context + 0xc));
        let linear = e.mem.bytes(accumulator + 0x10, 16);
        e.mem.write(cursor, &linear);
        cursor += 0x10;
        let angular = e.mem.bytes(accumulator + 0x20, 16);
        e.mem.write(cursor, &angular);
        cursor += 0x10;
        let start = read_vec4(e, body + ENTITY_CENTER_OF_MASS_0);
        let end = read_vec4(e, body + ENTITY_CENTER_OF_MASS_1);
        let factor = x87_quiet(e.mem.f32(body + ENTITY_INV_DELTA_TIME));
        let delta_angle = read_vec4(e, body + ENTITY_DELTA_ANGLE);
        let mut displacement = [0.0f32; 4];
        let mut angular_displacement = [0.0f32; 4];
        for lane in 0..4 {
            displacement[lane] = factor * (end[lane] - start[lane]);
            angular_displacement[lane] = factor * delta_angle[lane];
        }
        write_vec4(e, accumulator + 0x10, displacement);
        write_vec4(e, accumulator + 0x20, angular_displacement);
        i += 1;
    }
    let mut i = e.mem.i32(counter);
    if i < e.mem.i32(records + 4) {
        e.with_stack(0x400, |e, velocities| {
            while i < e.mem.i32(records + 4) {
                let record = e.mem.u32(records) + 12 * i as u32;
                let instance = e.mem.u32(record);
                let priority = e.mem.u8(instance + INSTANCE_PRIORITY) as i32;
                if min_priority <= priority {
                    let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
                    let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
                    let table = e.mem.u32(flags);
                    let first_state = e
                        .mem
                        .u8(table + e.mem.u16(first + ENTITY_STORAGE_INDEX) as u32);
                    let other = if first_state == 0x10 {
                        e.mem.u32(internal + INTERNAL_ENTITY_B)
                    } else {
                        first
                    };
                    let other_slot = table + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32;
                    if e.mem.u8(other_slot) & 4 != 0 {
                        take_record_to_front(e, records, counter, record);
                    } else {
                        let count = typed_call!(FAMILY,0x00d9_f6f0, crate::havok::vector_ops::hkpsolvergettoivelocities::hk_solve_get_toi_violating_constraint_velocity(e, e.mem.u32(context + 4), e.mem.u32(record + 4), e.mem.u32(context + 0xc), 0x100u32 as i32, velocities.addr())) as i32;
                        let scale = x87_quiet(e.mem.f32(e.mem.u32(context) + 8));
                        let worst: i32 = typed_call!(FAMILY,0x00d0_bd30, crate::havok::dispatch_ops::hkpcontinuoussimulation::hk_ls_are_velocities_ok(e, scale, record, velocities.addr(), count, conversion_info));
                        if worst != -1 {
                            let state = e.mem.u8(other_slot);
                            e.mem.set_u8(other_slot, state | 4);
                            push_word_grow(e, out_entities, other);
                            take_record_to_front(e, records, counter, record);
                        }
                    }
                }
                i += 1;
            }
        });
    }
    let mut cursor = saved_top;
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let accumulator = e
            .mem
            .u32(body + ENTITY_SOLVER_DATA)
            .wrapping_add(e.mem.u32(context + 0xc));
        let linear = e.mem.bytes(cursor, 16);
        e.mem.write(accumulator + 0x10, &linear);
        cursor += 0x10;
        let angular = e.mem.bytes(cursor, 16);
        e.mem.write(accumulator + 0x20, &angular);
        cursor += 0x10;
        i += 1;
    }
    stack_release(e, saved_top);
}

// Typed from 00d0ceb0
pub fn hk_ls_toi_check_final_validity_of_critical_constraints(
    e: &mut Engine,
    result: u32,
    context: u32,
    records: u32,
    conversion_info: u32,
    out_records: u32,
) -> u32 {
    let mut all_fine = 1u8;
    let stopped = e.mem.i32(records + 4) > 0
        && e.with_stack(0x400, |e, velocities| {
            let mut i = 0;
            while i < e.mem.i32(records + 4) {
                let record = e.mem.u32(records) + 12 * i as u32;
                let instance = e.mem.u32(record);
                if e.mem.u8(instance + INSTANCE_PRIORITY) == 5 {
                    let count = typed_call!(FAMILY,0x00d9_f6f0, crate::havok::vector_ops::hkpsolvergettoivelocities::hk_solve_get_toi_violating_constraint_velocity(e, e.mem.u32(context + 4), e.mem.u32(record + 4), e.mem.u32(context + 0xc), 0x100u32 as i32, velocities.addr())) as i32;
                    let scale = x87_quiet(e.mem.f32(e.mem.u32(context) + 8));
                    let worst: i32 = typed_call!(FAMILY,0x00d0_bd30, crate::havok::dispatch_ops::hkpcontinuoussimulation::hk_ls_are_velocities_ok(e, scale, record, velocities.addr(), count, conversion_info));
                    if worst >= 0 {
                        if out_records == 0 {
                            return true;
                        }
                        all_fine = 0;
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let capacity = e.mem.u32(out_records + 8) & 0x3fff_ffff;
                        if e.mem.u32(out_records + 4) == capacity {
                            let allocator = e.mem.u32(router + 0x10);
                            typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(out_records), 0xcu32 as i32));
                        }
                        let size = e.mem.u32(out_records + 4);
                        let element = e.mem.u32(out_records) + 12 * size;
                        e.mem.set_u32(out_records + 4, size + 1);
                        e.mem.set_u32(element, instance);
                        let data = e.mem.u32(instance + INSTANCE_DATA);
                        let kind = e.vcall(data, 0x20, &args![]).u32();
                        let (second, third) = if kind == 0xb {
                            let block = e.mem.u32(e.mem.u32(instance + INSTANCE_DATA) + 0x28);
                            let second =
                                (u32::from_ne_bytes(worst.to_ne_bytes()) << 5).wrapping_add(block).wrapping_add(0x30);
                            let block = e.mem.u32(e.mem.u32(instance + INSTANCE_DATA) + 0x28);
                            let stride = e.mem.u8(block + 0xa) as i32;
                            let index = i16::from_le_bytes(worst.to_le_bytes()[..2].try_into().unwrap());
let by_index = u32::from_ne_bytes(stride.wrapping_mul(i32::from(index)).to_ne_bytes());
                            let third = (e.mem.u16(block + 6) as u32)
                                .wrapping_shl(5)
                                .wrapping_add(by_index.wrapping_add(block))
                                .wrapping_add(0x30);
                            (second, third)
                        } else {
                            (0, 0)
                        };
                        e.mem.set_u32(element + 4, second);
                        e.mem.set_u32(element + 8, third);
                    }
                }
                i += 1;
            }
            false
        });
    // Stopping early stores 0 and leaves the rest of the records alone.
    e.mem.set_u8(result, if stopped { 0 } else { all_fine });
    result
}

// Typed from 00d0d8b0
pub fn hkp_continuous_simulation_collide_island_narrow_phase_continuous(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    island: u32,
    input: u32,
) {
    profile_record(e, PROFILE_TT_NARROW_PHASE);
    e.with_stack(0x30b0, |e, output| {
        let output = output.addr();
        e.mem.set_u32(
            output + OUTPUT_TOI_TIME,
            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
        );
        e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
        e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
        e.mem.set_u32(output + 4, island);
        let mut sector = 0;
        while sector < e.mem.i32(island + ISLAND_SECTOR_COUNT) {
            let start = e
                .mem
                .u32(e.mem.u32(island + ISLAND_SECTORS) + 4 * sector as u32);
            sector += 1;
            let end = if sector == e.mem.i32(island + ISLAND_SECTOR_COUNT) {
                e.mem.u32(island + ISLAND_BYTES_USED).wrapping_add(start)
            } else {
                start + 0x200
            };
            let mut entry = start;
            while entry < end {
                let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                let dispatcher = e.mem.u32(input);
                let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                let quality_info = dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20);
                e.mem.set_u32(input + 0x60, quality_info);
                e.mem.set_u32(
                    output + OUTPUT_TOI_TIME,
                    x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                );
                let creation = e.mem.u32(quality_info + 0x10);
                e.mem.set_u32(input + 0x14, creation);
                e.mem.set_u32(output, output + 0x10);
                e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(input), Ptr::new(output)); words entry,input,output,manager);
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    return;
                }
                if e.mem.u32(output) != output + 0x10 {
                    let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                    e.vcall(
                        manager,
                        0x18,
                        &args![collidable_a, collidable_b, input, output],
                    );
                }
                if time_was_set(e, output) {
                    typed_call!(FAMILY,0x00d0_d150, crate::havok::dispatch_ops::hkpcontinuoussimulation::hkp_continuous_simulation_add_toi_event(e, this.cast(), output, entry));
                }
                entry = entry.wrapping_add(e.mem.u8(entry + 3) as u32);
            }
        }
    });
    profile_record(e, PROFILE_END);
}
