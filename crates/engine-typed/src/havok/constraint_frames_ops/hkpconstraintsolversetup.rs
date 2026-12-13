use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_NUM_ENTITIES: u32 = 0x010d_3d60;
const LABEL_NUM_JACOBIANS: u32 = 0x010d_3d70;
struct SchemaStream {
    cell: u32,
    limit: u32,
    chained: u32,
    base: u32,
    context: u32,
}
fn build_record_jacobian(e: &mut Engine, stream: &mut SchemaStream, record: u32) {
    let cursor = e.mem.u32(stream.cell);
    if cursor >= stream.limit {
        let header = x87_load32(e.mem.u32(cursor));
        let distance = stream.chained.wrapping_sub(cursor);
        let epsilon = e.mem.f64(CHAIN_EPSILON);
        e.mem.set_u32(cursor + 4, distance);
        stream.limit = 0xffff_ffff;
        let bits = store_float(rounded(header + epsilon));
        e.mem.set_u32(cursor, bits);
        e.mem.set_u8(cursor, 2);
        e.mem.set_u32(stream.cell, stream.chained);
    }
    let context = stream.context;
    let first = e.mem.u32(record + 4);
    let second = e.mem.u32(record + 8);
    let first_offset = e.mem.u32(first + 0xa4);
    let second_offset = e.mem.u32(second + 0xa4);
    e.mem
        .set_u32(context + 0x30, first_offset.wrapping_add(stream.base));
    e.mem
        .set_u32(context + 0x34, second_offset.wrapping_add(stream.base));
    e.mem.set_u32(context + 0x38, first.wrapping_add(0xf0));
    e.mem.set_u32(context + 0x3c, second.wrapping_add(0xf0));
    let constraint = e.mem.u32(record);
    e.mem.set_u32(context + 0x60, constraint);
    let word = e.mem.u32(record + 0x1c);
    e.mem.set_u32(context + 0x64, word);
    e.mem.set_u32(context + 0x6c, (first_offset >> 7) & 0xffff);
    e.mem.set_u32(context + 0x70, (second_offset >> 7) & 0xffff);
    let word = e.mem.u32(context + 0x64);
    e.mem.set_u32(context + 0x74, word);
    let atoms = e.mem.u32(record + 0xc);
    let size = u32::from(e.mem.u16(record + 0x10));
    if e.mem.u16(atoms) == 0x16 {
        typed_call!(FAMILY,0x00d7_2190, crate::havok::link_ops::hkpsimplecontactconstraintinfo::hk_simple_contact_constraint_data_build_jacobian(e, Ptr::new(atoms), Ptr::new(context), 1u8, Ptr::new(stream.cell)));
    } else {
        typed_call!(FAMILY,0x00d6_f460, crate::havok::link_ops::hkpbuildjacobianfromatoms::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(atoms), size, Ptr::new(context), Ptr::new(stream.cell)));
    }
}
fn profile_value_record(e: &mut Engine, label: u32, value: i32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_f32(cursor + 4, value as f32);
        e.mem.set_u32(stream + 4, cursor + 8);
    }
}
fn write_empty_accumulator(e: &mut Engine, at: u32) {
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u8(at, 1);
    for offset in [0x30, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
        zero_vector(e, at + offset);
    }
}
const CHAIN_EPSILON: u32 = 0x010c_9300;
fn zero_vector(e: &mut Engine, at: u32) {
    for word in 0..4 {
        e.mem.set_u32(at + 4 * word, 0);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
// Typed from 00d88b50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_constraint_solver_setup_solve(
    e: &mut Engine,
    motion_solver: u32,
    step_info: u32,
    context: Ptr,
    info: Ptr,
    buffer: u32,
    buffer_size: u32,
    entities: Ptr,
    count: i32,
) -> u32 {
    let (context, info, entities) = (context.addr(), info.addr(), entities.addr());
    let count_words = count as u32;
    let reserve = e.mem.u32(info + 0xc).wrapping_add(0x10);
    let lanes = e.mem.u32(info + 0x14).wrapping_mul(4).wrapping_add(0x17) & 0xffff_fff0;
    let accumulator_bytes = count_words.wrapping_mul(0x80).wrapping_add(0x90);
    let wanted = lanes.wrapping_add(reserve).wrapping_add(accumulator_bytes);
    let mut extra_size = 0u32;
    let mut extra_block = 0u32;
    let mut chained = 0u32;
    let mut result = 0u32;
    let mut main_size = wanted;
    let main_block;
    let mut base;
    let mut end;
    if buffer == 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x18);
        let (block, granted) = e.with_stack(0x10, |e, cell| {
            e.mem.set_u32(cell.addr(), wanted);
            let block = e.vcall(allocator, 0xc, &args![cell]).u32();
            (block, e.mem.u32(cell.addr()))
        });
        base = block;
        main_size = granted;
        main_block = base;
        end = base.wrapping_add(main_size);
    } else {
        main_block = 0;
        base = buffer;
        end = buffer.wrapping_add(buffer_size);
    }
    let mut limit;
    let mut chain_start;
    let mut reserve_end;
    loop {
        chain_start = base.wrapping_add(accumulator_bytes);
        reserve_end = chain_start.wrapping_add(reserve);
        limit = reserve_end;
        let mut fits = true;
        while reserve_end.wrapping_add(lanes) > end {
            if chain_start >= end {
                fits = false;
                break;
            }
            let stream_room = e.mem.u32(info + 8).wrapping_add(0x10);
            if limit < end {
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let cursor = e.mem.u32(router);
                let rounded = lanes.wrapping_add(0x7f) & 0xffff_ff80;
                e.mem.set_u32(router, rounded.wrapping_add(cursor));
                extra_block = cursor;
                reserve_end = cursor;
                end = cursor.wrapping_add(lanes);
            } else {
                let tail = end.wrapping_sub(stream_room);
                let shortfall = tail.wrapping_sub(chain_start) as i32;
                let kept = shortfall.max(0) as u32;
                let stream_bytes = e
                    .mem
                    .u32(info + 0xc)
                    .wrapping_sub(kept)
                    .wrapping_add(stream_room);
                extra_size = stream_bytes.wrapping_add(lanes);
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0xc);
                let block = e.vcall(allocator, 4, &args![extra_size]).u32();
                extra_block = block;
                end = extra_size.wrapping_add(block);
                if shortfall >= 0 {
                    chained = block;
                    limit = tail;
                    reserve_end = block.wrapping_add(stream_bytes);
                } else {
                    chain_start = block;
                    reserve_end = e.mem.u32(info + 0xc).wrapping_add(block).wrapping_add(0x10);
                    limit = reserve_end;
                    chained = 0;
                }
            }
        }
        if fits {
            break;
        }
        extra_size = reserve_end.wrapping_add(lanes).wrapping_sub(main_block);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let block = e.vcall(allocator, 4, &args![extra_size]).u32();
        extra_block = block;
        base = block;
        end = extra_size.wrapping_add(block);
    }
    write_empty_accumulator(e, base);
    for (index, offset) in (0..count).zip((0x80u32..).step_by(0x80)) {
        let entity = e.mem.u32(entities + 4 * index as u32);
        if e.mem.u32(entity + 0xa4) != offset {
            e.mem.set_u32(entity + 0xa4, offset);
        }
    }
    let accumulators_end = typed_call!(
        FAMILY,
        0x00d2_9830,
        crate::havok::motion::apply_forces_and_build_accumulators(
            e,
            Ptr::new(motion_solver),
            Ptr::new(entities),
            count,
            0xe0u32,
            Ptr::new(base.wrapping_add(0x80))
        )
    )
    .addr();
    e.mem.set_u8(accumulators_end, 3);
    for index in 0..e.mem.i32(info + 0x14) {
        e.mem.set_u32(reserve_end + 4 * index as u32, 0);
    }
    let mut stream = SchemaStream {
        cell: 0,
        limit,
        chained,
        base,
        context,
    };
    e.with_stack(0x440, |e, frame| {
        let cell = frame.addr();
        let array = cell + 0x10;
        let storage = cell + 0x20;
        stream.cell = cell;
        e.mem.set_u32(cell, chain_start);
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0100);
        let entities_end = entities.wrapping_add(count_words.wrapping_mul(4));
        let mut walk = entities;
        while walk < entities_end {
            let entity = e.mem.u32(walk);
            let first = e.mem.u32(entity + 0xac);
            let last = first.wrapping_add(u32::from(e.mem.u16(entity + 0xb0)).wrapping_mul(0x30));
            let mut record = first;
            while record < last {
                let flags = e.mem.u8(record + 0x12);
                if flags & 0xd != 0 {
                    let constraint = e.mem.u32(record);
                    e.mem.set_u32(context + 0x60, constraint);
                    let word = e.mem.u32(record + 0x1c);
                    e.mem.set_u32(context + 0x64, word);
                    let constraint = e.mem.u32(record);
                    let first_entity = e.mem.u32(constraint + 0x14);
                    let second_entity = e.mem.u32(constraint + 0x18);
                    let first_offset = e.mem.u32(first_entity + 0xa4);
                    e.mem
                        .set_u32(context + 0x30, first_offset.wrapping_add(base));
                    let second_offset = e.mem.u32(second_entity + 0xa4);
                    e.mem
                        .set_u32(context + 0x34, second_offset.wrapping_add(base));
                    let word = e.mem.u32(first_entity + 0x18);
                    e.mem.set_u32(context + 0x38, word);
                    let word = e.mem.u32(second_entity + 0x18);
                    e.mem.set_u32(context + 0x3c, word);
                    if flags & 9 != 0 {
                        let constraint = e.mem.u32(record);
                        let data = e.mem.u32(constraint + 0xc);
                        let data_word = e.mem.u32(data + 0x28);
                        typed_call!(FAMILY,0x00d9_2900, crate::havok::contact_callbacks_ops::hkpsimplecontactconstraintdata::hk_simple_contact_constraint_data_fire_callbacks(e, Ptr::new(data), Ptr::new(context), Ptr::new(data_word), 2u32));
                    }
                    if flags & 4 != 0 {
                        let constraint = e.mem.u32(record);
                        let data = e.mem.u32(constraint + 0xc);
                        e.vcall(data, 0x38, &args![context]);
                    }
                }
                if e.mem.u8(record + 0x13) < 4 {
                    build_record_jacobian(e, &mut stream, record);
                } else {
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let size = e.mem.u32(array + 4);
                    if size == e.mem.u32(array + 8) & 0x3fff_ffff {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32));
                    }
                    let size = e.mem.u32(array + 4);
                    let data = e.mem.u32(array);
                    e.mem
                        .set_u32(data.wrapping_add(size.wrapping_mul(4)), record);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                }
                record = record.wrapping_add(0x30);
            }
            walk = walk.wrapping_add(4);
        }
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(array + 4) {
            let data = e.mem.u32(array);
            let record = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            build_record_jacobian(e, &mut stream, record);
            index += 1;
        }
        let end_cursor = e.mem.u32(cell);
        e.mem.set_u32(end_cursor, 0);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (flags & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
    let solved = typed_call!(
        FAMILY,
        0x00d8_d030,
        crate::havok::solver::solve_constraints(e, step_info, chain_start, base, reserve_end)
    );
    let jacobians = e.mem.i32(info + 0x10);
    profile_value_record(e, LABEL_NUM_JACOBIANS, jacobians);
    profile_value_record(e, LABEL_NUM_ENTITIES, count);
    if solved == 1 {
        typed_call!(
            FAMILY,
            0x00df_0680,
            crate::havok::sdk::hkpsolverexport::hk_export_impulses_and_rhs(
                e,
                step_info,
                reserve_end,
                chain_start,
                base
            )
        );
        result = typed_call!(
            FAMILY,
            0x00d2_9bf0,
            crate::havok::motion::apply_accumulators(
                e,
                Ptr::new(step_info),
                Ptr::new(motion_solver),
                Ptr::new(base.wrapping_add(0x80)),
                Ptr::new(entities),
                count,
                0xe0u32
            )
        ) as u32;
        let first_entity = e.mem.u32(entities);
        let owner = e.mem.u32(first_entity + 8);
        let manager = e.mem.u32(owner + 0x78);
        typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(manager), Ptr::new(entities), count));
        let breach = e.mem.u32(chain_start);
        if breach != 0 {
            let world = e.mem.u32(info + 0x18);
            typed_call!(
                FAMILY,
                0x00d0_1700,
                crate::havok::callbacks::fire_contact_impulse_limit_breached(
                    e,
                    Ptr::new(world),
                    chain_start.wrapping_add(0x10),
                    breach
                )
            );
        }
    }
    if extra_block != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        e.vcall(allocator, 8, &args![extra_block, extra_size]);
    }
    if main_block != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x18);
        e.vcall(allocator, 0x10, &args![main_block, main_size]);
    }
    result
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
