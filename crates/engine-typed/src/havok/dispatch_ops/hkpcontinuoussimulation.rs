use super::layouts::HkpContinuousSimulation;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
const EVENT_FLAGS: u32 = 0x27;
const INSTANCE_PRIORITY: u32 = 0x1c;
const INSTANCE_INTERNAL: u32 = 0x30;
const INTERNAL_ENTITY_A: u32 = 4;
const INTERNAL_ENTITY_B: u32 = 8;
fn is_fixed_or_keyframed(e: &Engine, body: u32) -> bool {
    let kind = e.mem.u8(body + ENTITY_MOTION_TYPE);
    kind == 5 || kind == 4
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
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_ANGULAR_VELOCITY: u32 = 0x1c0;
const ENTITY_LINEAR_VELOCITY: u32 = 0x1b0;
const ENTITY_SOLVER_DATA: u32 = 0xa4;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const TOI_EVENT_SIZE: u32 = 0x70;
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
const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
const EVENT_PROPERTIES: u32 = 0x18;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_ENTITY_DATA: u32 = 0x48;
fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (i, lane) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const ERROR_OBJECT: u32 = 0x0126_8360;
const ERROR_SOURCE_NAME: u32 = 0x010c_d4a8;
const EVENT_CONTACT_POINT: u32 = 0x50;
const EVENT_QUALITY_BYTE: u32 = 8;
const EVENT_SEPARATING_VELOCITY: u32 = 4;
const EVENT_TIME: u32 = 0;
const OUTPUT_CONTACT_POINT: u32 = 0x3010;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_SEPARATING_VELOCITY: u32 = 0x3034;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const TOI_QUEUE_FULL_TEXT: u32 = 0x010c_cc70;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
// Typed from 00d0bc20
pub fn bc20_marks_the_event_and_stores_whether_bit_three_is_clear(
    e: &mut Engine,
    result: u32,
    event: u32,
    arg: u32,
) -> u32 {
    let flags = e.mem.u8(event + EVENT_FLAGS);
    e.mem.set_u8(event + EVENT_FLAGS, flags | 1);
    let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
    e.vcall(manager, 0x44, &args![event, arg]);
    let flags = e.mem.u8(event + EVENT_FLAGS);
    e.mem.set_u8(result, !(flags >> 3) & 1);
    result
}

// Typed from 00d0bd30
pub fn hk_ls_are_velocities_ok(
    e: &mut Engine,
    scale: f32,
    info: u32,
    velocities: u32,
    count: i32,
    context: u32,
) -> i32 {
    let instance = e.mem.u32(info);
    let priority = e.mem.i8(instance + INSTANCE_PRIORITY) as i32;
    let dispatcher = e.mem.u32(context);
    let table_limit = e
        .mem
        .f32(dispatcher.wrapping_add((priority << 6) as u32) + 0x1c54);
    let mut limit = table_limit * e.mem.f32(info + 8);
    let mut found = -1;
    for i in 0..count {
        let velocity = e.mem.f32(velocities + 4 * i as u32);
        let scaled = velocity.abs() * scale;
        if limit < scaled {
            limit = scaled;
            found = i;
        }
    }
    found
}

// Typed from 00d0be80
pub fn be80_moves_records_touching_fixed_or_keyframed_bodies_to_the_front(
    e: &mut Engine,
    array: u32,
    counter: u32,
    n: i32,
) {
    let size = e.mem.i32(array + 4);
    let mut i = size.wrapping_sub(n);
    while i < size {
        let record = e.mem.u32(array) + 12 * i as u32;
        let instance = e.mem.u32(record);
        let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
        let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
        let second = e.mem.u32(internal + INTERNAL_ENTITY_B);
        if is_fixed_or_keyframed(e, first) || is_fixed_or_keyframed(e, second) {
            let slot = e.mem.u32(counter);
            e.mem.set_u32(counter, slot.wrapping_add(1));
            let target = e.mem.u32(array) + 12 * slot;
            swap_records(e, record, target);
        }
        i += 1;
    }
}

// Typed from 00d0bf30
pub fn hk_ls_toi_reset_velocity_accumulators_for_entities(
    e: &mut Engine,
    context: u32,
    entities: u32,
) {
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let solver_data = e.mem.u32(body + ENTITY_SOLVER_DATA);
        let accumulator = e.mem.u32(context + 0xc).wrapping_add(solver_data);
        let velocity = e.mem.bytes(body + ENTITY_LINEAR_VELOCITY, 16);
        e.mem.write(accumulator + 0x10, &velocity);
        let saved = e.mem.bytes(accumulator + 0x50, 16);
        let table = e.mem.u32(context + 0x18);
        let source = table.wrapping_add((solver_data >> 7) << 5) + 0x10;
        let replacement = e.mem.bytes(source, 16);
        e.mem.write(accumulator + 0x50, &replacement);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(accumulator + 0x20),
                Ptr::new(accumulator + 0x50),
                Ptr::new(body + ENTITY_ANGULAR_VELOCITY)
            )
        );
        e.mem.write(accumulator + 0x50, &saved);
        i += 1;
    }
}

// Typed from 00d0c3e0
pub fn c3e0_cancels_the_events_of_one_body(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entity: u32,
) {
    let mut i = 0;
    while e.get(this, HkpContinuousSimulation::event_count) > i {
        let event = e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
        if e.mem.u32(event + EVENT_ENTITY_A) == entity
            || e.mem.u32(event + EVENT_ENTITY_B) == entity
        {
            notify_event_island(e, event);
            remove_event_at(e, this, i);
            i -= 1;
        }
        i += 1;
    }
}

// Typed from 00d0c6d0
pub fn c6d0_moves_the_records_whose_bodies_are_both_at_state_0x10(
    e: &mut Engine,
    array: u32,
    counter: u32,
    flags: u32,
) {
    let mut i = e.mem.i32(counter);
    while i < e.mem.i32(array + 4) {
        let record = e.mem.u32(array) + 12 * i as u32;
        let instance = e.mem.u32(record);
        let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
        let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
        let table = e.mem.u32(flags);
        let first_state = e
            .mem
            .u8(table + e.mem.u16(first + ENTITY_STORAGE_INDEX) as u32);
        if first_state == 0x10 {
            let second = e.mem.u32(internal + INTERNAL_ENTITY_B);
            let second_state = e
                .mem
                .u8(table + e.mem.u16(second + ENTITY_STORAGE_INDEX) as u32);
            if second_state == 0x10 {
                let slot = e.mem.u32(counter);
                e.mem.set_u32(counter, slot.wrapping_add(1));
                let target = e.mem.u32(array) + 12 * slot;
                swap_records(e, record, target);
            }
        }
        i += 1;
    }
}

// Typed from 00d0c790
pub fn hk_ls_restore_transform_on_bodies_with_updated_transform(
    e: &mut Engine,
    island: u32,
    flags: u32,
    context: u32,
) {
    let mut i = 0;
    while e.mem.i32(island + ISLAND_ENTITY_COUNT) > i {
        let state = e.mem.u8(e.mem.u32(flags) + i as u32);
        if state == 1 || state == 2 {
            let body = e
                .mem
                .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
            let motion_state = body + ENTITY_MOTION_STATE;
            typed_call!(
                FAMILY,
                0x00cb_2d90,
                crate::havok::maths::rotation_from_quaternion(
                    e,
                    Ptr::new(motion_state),
                    Ptr::new(motion_state + 0x70)
                )
            );
            let vector = read_vec4(e, motion_state + 0x80);
            let row0 = read_vec4(e, motion_state);
            let row1 = read_vec4(e, motion_state + 0x10);
            let row2 = read_vec4(e, motion_state + 0x20);
            let base = read_vec4(e, motion_state + 0x50);
            let mut result = [0.0f32; 4];
            for lane in 0..4 {
                let sum = vector[1] * row1[lane] + vector[0] * row0[lane];
                result[lane] = base[lane] - (sum + vector[2] * row2[lane]);
            }
            write_vec4(e, motion_state + 0x30, result);
        }
        if state == 8 || state == 2 {
            let body = e
                .mem
                .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
            let solver_data = e.mem.u32(body + ENTITY_SOLVER_DATA);
            let accumulator = e.mem.u32(context + 0xc).wrapping_add(solver_data);
            let table = e.mem.u32(context + 0x18);
            let source = table.wrapping_add((solver_data >> 7) << 5) + 0x10;
            let replacement = e.mem.bytes(source, 16);
            e.mem.write(accumulator + 0x50, &replacement);
            let velocity = e.mem.bytes(accumulator + 0x10, 16);
            e.mem.write(body + ENTITY_LINEAR_VELOCITY, &velocity);
            let r0 = read_vec4(e, accumulator + 0x50);
            let r1 = read_vec4(e, accumulator + 0x60);
            let r2 = read_vec4(e, accumulator + 0x70);
            let v = read_vec4(e, accumulator + 0x20);
            // The shuffles build three columns out of the three rows.
            let column0 = [r0[0], r1[0], r2[0], r2[1]];
            let column1 = [r0[1], r1[1], r2[1], r2[3]];
            let column2 = [r0[2], r1[2], r2[2], r2[3]];
            let mut result = [0.0f32; 4];
            for lane in 0..4 {
                let sum = v[1] * column1[lane] + v[0] * column0[lane];
                result[lane] = sum + v[2] * column2[lane];
            }
            write_vec4(e, body + ENTITY_ANGULAR_VELOCITY, result);
        }
        i += 1;
    }
}

// Typed from 00d0d150
pub fn hkp_continuous_simulation_add_toi_event(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    output: u32,
    entry: u32,
) {
    let size = e.get(this, HkpContinuousSimulation::event_count);
    let capacity = e.get(this, HkpContinuousSimulation::event_capacity) & 0x3fff_ffff;
    if size as u32 == capacity {
        // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x218`, two pushes): 0x220 bytes from a
        // 16-byte boundary, the stream at +0x14 (00d0d175) and its text buffer at +0x20
        // (00d0d170).
        e.with_stack(0x220 + 0x10, |e, raw| {
            let frame = (raw.addr() + 0xf) & !0xf;
            let stream = frame + 0x14;
            let text_buffer = frame + 0x20;
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), text_buffer, 0x200u32));
            e.call(STREAM_WRITE_TEXT, &args![stream, TOI_QUEUE_FULL_TEXT]);
            let error_object = e.mem.u32(ERROR_OBJECT);
            e.vcall(
                error_object,
                0xc,
                &args![
                    1u32,
                    0xf032_3454u32,
                    text_buffer,
                    ERROR_SOURCE_NAME,
                    0x43bu32
                ],
            );
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
        });
        return;
    }
    let data = e.get(this, HkpContinuousSimulation::event_data);
    e.set(this, HkpContinuousSimulation::event_count, size + 1);
    let event = data + size as u32 * TOI_EVENT_SIZE;
    e.mem.set_f32(event + 0x18, 0.0);
    e.mem.set_f32(event + 0x1c, 0.0);
    e.mem.set_u32(
        event + EVENT_TIME,
        x87_quiet_bits(e.mem.u32(output + OUTPUT_TOI_TIME)),
    );
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
    let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
    let quality_byte = e
        .mem
        .u8(dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c34));
    e.mem.set_u8(event + EVENT_QUALITY_BYTE, quality_byte);
    e.mem.set_u32(
        event + EVENT_SEPARATING_VELOCITY,
        x87_quiet_bits(e.mem.u32(output + OUTPUT_SEPARATING_VELOCITY)),
    );
    let contact_point = e.mem.bytes(output + OUTPUT_CONTACT_POINT, 32);
    e.mem.write(event + EVENT_CONTACT_POINT, &contact_point);
    let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
    let body_a =
        collidable_a.wrapping_add(e.mem.i8(collidable_a + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
    e.mem.set_u32(event + EVENT_ENTITY_A, body_a);
    let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
    let body_b =
        collidable_b.wrapping_add(e.mem.i8(collidable_b + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
    e.mem.set_u32(event + EVENT_ENTITY_B, body_b);
    for k in 0..5 {
        let word = e.mem.u32(output + OUTPUT_PROPERTIES + 4 * k);
        e.mem.set_u32(event + EVENT_PROPERTIES + 4 * k, word);
    }
    let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
    e.mem.set_u32(event + EVENT_CONTACT_MANAGER, manager);
    for k in 0..7 {
        let word = e.mem.u32(output + OUTPUT_PROPERTIES + 0x14 + 4 * k);
        e.mem.set_u32(event + EVENT_PROPERTIES + 0x14 + 4 * k, word);
    }
}

// Typed from 00d105b0
pub fn d105b0_copies_the_block_and_quiets_the_floats(e: &mut Engine, this: u32, source: u32) {
    const FLOATS: [u32; 14] = [
        0x0, 0x4, 0x8, 0xc, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x10c, 0x110, 0x11c, 0x120, 0x128,
    ];
    for offset in FLOATS {
        let bits = e.mem.u32(source + offset);
        e.mem.set_u32(this + offset, x87_quiet_bits(bits));
    }
    let bytes = e.mem.bytes(source + 0x10, 0x40);
    e.mem.write(this + 0x10, &bytes);
    let bytes = e.mem.bytes(source + 0x64, 0xa8);
    e.mem.write(this + 0x64, &bytes);
    let bytes = e.mem.bytes(source + 0x114, 8);
    e.mem.write(this + 0x114, &bytes);
    let bytes = e.mem.bytes(source + 0x124, 4);
    e.mem.write(this + 0x124, &bytes);
}
