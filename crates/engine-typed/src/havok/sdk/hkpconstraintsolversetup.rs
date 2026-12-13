use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SOLVE_RANGE: u32 = 0x00d8_aac0;
const BATCH_RECALC_AABB: u32 = 0x00d1_a330;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn write_empty_accumulator(e: &mut Engine, at: u32) {
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u8(at, 1);
    for offset in [0x30, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
        zero_vector(e, at + offset);
    }
}
fn zero_vector(e: &mut Engine, at: u32) {
    for word in 0..4 {
        e.mem.set_u32(at + 4 * word, 0);
    }
}
const BUILD_ATOM_JACOBIAN: u32 = 0x00d6_f460;
const BUILD_CONTACT_JACOBIAN: u32 = 0x00d7_2190;
const FIRE_CALLBACKS: u32 = 0x00d9_2900;
// Typed from 00d88340
pub fn sub_solve(e: &mut Engine, state: Ptr, flag: u32) {
    let at = state.addr();
    if flag == 0 {
        let first = e.mem.u32(at + 0x20);
        let second = e.mem.u32(at + 0x30);
        e.mem.set_u32(at + 0x2c, first);
        e.mem.set_u32(at + 0x3c, second);
    }
    let mut cursor = e.mem.u32(at + 0x4c);
    if cursor < e.mem.u32(at + 0x48) {
        loop {
            e.mem.set_u32(cursor, 0);
            cursor = cursor.wrapping_add(4);
            if cursor >= e.mem.u32(at + 0x48) {
                break;
            }
        }
    }
    let end = e.mem.u32(at + 0x48);
    e.mem.set_u32(at + 0x4c, end);
    for (start_field, end_field) in [(0x2c, 0x28), (0x3c, 0x38)] {
        let start = e.mem.u32(at + start_field);
        if start != e.mem.u32(at + end_field) {
            let solver = e.mem.u32(at + 4);
            let third = e.mem.u32(at + 0xc);
            let fourth = e.mem.u32(at + 0x40);
            e.call(SOLVE_RANGE, &args![solver, start, third, fourth]);
        }
    }
    let first = e.mem.u32(at + 0x28);
    let second = e.mem.u32(at + 0x38);
    e.mem.set_u32(at + 0x2c, first);
    e.mem.set_u32(at + 0x3c, second);
}

// Typed from 00d88580
pub fn one_step_integrate(
    e: &mut Engine,
    step_info: u32,
    second_word: u32,
    buffer: u32,
    entities: Ptr,
    count: i32,
) {
    for index in 0..count {
        let entity = e.mem.u32(entities.addr() + 4 * index as u32);
        e.with_stack(0xc0, |e, frame| {
            let motion_slot = frame.addr();
            let entity_slot = frame.addr() + 4;
            let record = frame.addr() + 0x20;
            e.mem.set_u32(entity_slot, entity);
            e.mem.set_u32(motion_slot, entity.wrapping_add(0xe0));
            let source = e.mem.u32(entity + 0xa4).wrapping_add(buffer);
            let kind = e.mem.u8(source);
            e.mem.set_u8(record, kind);
            let word = e.mem.u32(source + 4);
            e.mem.set_u32(record + 4, word);
            let float = x87_quiet_bits(e.mem.u32(source + 8));
            e.mem.set_u32(record + 8, float);
            for vector in 1..8 {
                copy_vector(e, source + 0x10 * vector, record + 0x10 * vector);
            }
            copy_vector(e, source + 0x10, record + 0x40);
            copy_vector(e, source + 0x20, record + 0x50);
            let old = e.mem.u8(entity + 0xe9);
            e.mem.set_u8(entity + 0xe9, 0xff);
            typed_call!(
                FAMILY,
                0x00d2_9bf0,
                crate::havok::motion::apply_accumulators(
                    e,
                    Ptr::new(step_info),
                    Ptr::new(second_word),
                    Ptr::new(record),
                    Ptr::new(motion_slot),
                    1u32 as i32,
                    0u32
                )
            );
            let entity_now = e.mem.u32(entity_slot);
            let owner = e.mem.u32(entity_now + 8);
            let manager = e.mem.u32(owner + 0x78);
            e.call(BATCH_RECALC_AABB, &args![manager, entity_slot, 1u32]);
            let motion = e.mem.u32(motion_slot);
            e.mem.set_u8(motion + 9, old);
        });
    }
}

// Typed from 00d88670
pub fn internal_add_accumulators(e: &mut Engine, state: Ptr, array: Ptr, count: u32) {
    if count == 0 {
        return;
    }
    let at = state.addr();
    let cursor = e.mem.u32(at + 0x14);
    if cursor == e.mem.u32(at + 0xc) {
        write_empty_accumulator(e, cursor);
        e.mem.set_u32(at + 0x14, cursor.wrapping_add(0x80));
        let lanes = e.mem.u32(at + 0x18);
        zero_vector(e, lanes + 0x10);
        zero_vector(e, lanes);
    }
    let mut offset = 0u32;
    for index in 0..count {
        let entity = e.mem.u32(array.addr() + 4 * index);
        let value = offset
            .wrapping_sub(e.mem.u32(at + 0xc))
            .wrapping_add(e.mem.u32(at + 0x14));
        e.mem.set_u32(entity + 0xa4, value);
        offset = offset.wrapping_add(0x80);
    }
    let saved = e.mem.u32(at + 0x14);
    let first = e.mem.u32(array.addr());
    let mut lane = ((e.mem.u32(first + 0xa4) >> 7) << 5).wrapping_add(e.mem.u32(at + 0x18));
    let solver = e.mem.u32(at);
    let end = typed_call!(
        FAMILY,
        0x00d2_9830,
        crate::havok::motion::apply_forces_and_build_accumulators(
            e,
            Ptr::new(solver),
            array,
            count as i32,
            0xe0u32,
            Ptr::new(saved)
        )
    )
    .addr();
    e.mem.set_u32(at + 0x14, end);
    for index in 0..count {
        let source = saved.wrapping_add(0x40).wrapping_add(0x80 * index);
        copy_vector(e, source, lane);
        copy_vector(e, source + 0x10, lane + 0x10);
        zero_vector(e, source);
        zero_vector(e, source + 0x10);
        lane = lane.wrapping_add(0x20);
    }
    let end = e.mem.u32(at + 0x14);
    e.mem.set_u8(end, 3);
}

// Typed from 00d88760
pub fn internal_add_jacobian_schemas(
    e: &mut Engine,
    state: Ptr,
    constraints: Ptr,
    count: u32,
    list: Ptr,
) {
    let at = state.addr();
    let list_at = list.addr();
    let end = constraints.addr().wrapping_add(count.wrapping_mul(4));
    let context = e.mem.u32(at + 8);
    let mut cursor = constraints.addr();
    e.with_stack(0x10, |e, stream_slot| {
        let slot = stream_slot.addr();
        if cursor < end {
            loop {
                let base = e.mem.u32(at + 0xc);
                let constraint = e.mem.u32(cursor);
                let info = e.mem.u32(constraint + 0x30);
                let entity_a = e.mem.u32(info + 4);
                let counter_index = u32::from(e.mem.u8(constraint + 0x1c) == 5);
                let offset_a = e.mem.u32(entity_a + 0xa4);
                let accumulator_a = offset_a.wrapping_add(base);
                let entity_b = e.mem.u32(info + 8);
                let offset_b = e.mem.u32(entity_b + 0xa4);
                let accumulator_b = offset_b.wrapping_add(base);
                e.mem.set_u32(context + 0x30, accumulator_a);
                e.mem.set_u32(context + 0x34, accumulator_b);
                let lanes = e.mem.u32(at + 0x18);
                let lane_a = ((offset_a >> 7) << 5).wrapping_add(lanes);
                let lane_b = ((offset_b >> 7) << 5).wrapping_add(lanes);
                copy_vector(e, lane_a, accumulator_a + 0x40);
                copy_vector(e, lane_a + 0x10, accumulator_a + 0x50);
                copy_vector(e, lane_b, accumulator_b + 0x40);
                copy_vector(e, lane_b + 0x10, accumulator_b + 0x50);
                e.mem.set_u32(context + 0x60, constraint);
                e.mem.set_u32(context + 0x38, entity_a.wrapping_add(0xf0));
                e.mem.set_u32(context + 0x3c, entity_b.wrapping_add(0xf0));
                let word = e.mem.u32(info + 0x1c);
                e.mem.set_u32(context + 0x64, word);
                e.mem.set_u32(context + 0x6c, (offset_a >> 7) & 0xffff);
                e.mem.set_u32(context + 0x70, (offset_b >> 7) & 0xffff);
                e.mem.set_u32(context + 0x74, word);
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let used = e.mem.u32(list_at + 4);
                if used == e.mem.u32(list_at + 8) & 0x3fff_ffff {
                    let allocator = e.mem.u32(router + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            list,
                            0xcu32 as i32
                        )
                    );
                }
                let used = e.mem.u32(list_at + 4);
                let element = e
                    .mem
                    .u32(list_at)
                    .wrapping_add(used.wrapping_mul(3).wrapping_mul(4));
                e.mem.set_u32(list_at + 4, used.wrapping_add(1));
                let counter = at + 0x28 + (counter_index << 4);
                e.mem.set_u32(element, constraint);
                let stream = e.mem.u32(counter);
                e.mem.set_u32(element + 4, stream);
                let mass_a = f32::from_bits(x87_quiet_bits(e.mem.u32(entity_a + 0x5c)));
                let mass_b = f32::from_bits(x87_quiet_bits(e.mem.u32(entity_b + 0x5c)));
                let smaller = if mass_b > mass_a { mass_a } else { mass_b };
                e.mem.set_u32(element + 8, smaller.to_bits());
                e.mem.set_u32(slot, stream);
                let data = e.mem.u32(constraint + 0xc);
                let kind = e.vcall(data, 0x20, &args![]).u32();
                if kind == 0xb {
                    let data = e.mem.u32(constraint + 0xc);
                    let data_word = e.mem.u32(data + 0x28);
                    e.call(FIRE_CALLBACKS, &args![data, context, data_word, 1u32]);
                }
                let info = e.mem.u32(constraint + 0x30);
                if e.mem.u8(info + 0x12) & 4 != 0 {
                    let data = e.mem.u32(constraint + 0xc);
                    e.vcall(data, 0x38, &args![context]);
                }
                let info = e.mem.u32(constraint + 0x30);
                let size = u32::from(e.mem.u16(info + 0x10));
                let atoms = e.mem.u32(info + 0xc);
                if e.mem.u16(atoms) == 0x16 {
                    e.call(
                        BUILD_CONTACT_JACOBIAN,
                        &args![atoms, context, 1u32, stream_slot],
                    );
                } else {
                    e.call(
                        BUILD_ATOM_JACOBIAN,
                        &args![atoms, size, context, stream_slot],
                    );
                }
                let advanced = e.mem.u32(slot);
                e.mem.set_u32(counter, advanced);
                let info = e.mem.u32(constraint + 0x30);
                let words = u32::from(e.mem.u16(info + 0x18)).wrapping_mul(4);
                let total = e.mem.u32(at + 0x48).wrapping_add(words);
                e.mem.set_u32(at + 0x48, total);
                for accumulator in [accumulator_a, accumulator_b] {
                    zero_vector(e, accumulator + 0x40);
                    zero_vector(e, accumulator + 0x50);
                }
                cursor = cursor.wrapping_add(4);
                if cursor >= end {
                    break;
                }
            }
        }
    });
    for field in [0x28, 0x38] {
        let stream = e.mem.u32(at + field);
        e.mem.set_u32(stream, 0);
    }
}
