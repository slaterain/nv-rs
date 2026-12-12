use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}
const ENTRY_SIZE: u32 = 0x80;
fn copy_entry(e: &mut Engine, from: u32, to: u32) {
    for word in 0..ENTRY_SIZE / 4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn drop_last_entry_slot(e: &mut Engine, track: u32) {
    let used = e.mem.u32(track).wrapping_sub(ENTRY_SIZE);
    e.mem.set_u32(track, used);
    let sectors = track + 4;
    if used == 0 {
        let last = last_sector(e, track);
        let size = e.mem.i32(sectors + 4);
        e.mem.set_i32(sectors + 4, size.wrapping_sub(1));
        router_free(e, last, SECTOR_SIZE);
        e.mem.set_u32(track, SECTOR_SIZE);
    }
    let capacity = e.mem.u32(sectors + 8);
    if (capacity as i32) < 0 {
        return;
    }
    let wanted = rounded_capacity(e.mem.i32(sectors + 4));
    if wanted < 1 {
        let allocator = router_allocator(e);
        typed_call!(
            FAMILY,
            0x00c9_09d0,
            crate::havok::group_ops::hkarrayutil::hk_array_util_reduce(
                e,
                Ptr::new(allocator),
                Ptr::new(sectors),
                4u32 as i32,
                Ptr::new(sectors + 0xc),
                1u32 as i32
            )
        );
    } else if wanted < (capacity & 0x3fff_ffff) as i32 {
        let allocator = router_allocator(e);
        typed_call!(
            FAMILY,
            0x00c9_09d0,
            crate::havok::group_ops::hkarrayutil::hk_array_util_reduce(
                e,
                Ptr::new(allocator),
                Ptr::new(sectors),
                4u32 as i32,
                Ptr::new(0u32),
                wanted
            )
        );
    }
}
fn last_sector(e: &Engine, track: u32) -> u32 {
    let size = e.mem.u32(track + 8);
    let data = e.mem.u32(track + 4);
    e.mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4))
}
fn relink_entry(e: &mut Engine, entry: u32) {
    let first_index = u32::from(e.mem.u16(entry + 4));
    let second_index = u32::from(e.mem.u16(entry + 6));
    let first_collidable = e.mem.u32(entry + 0x10);
    let first_entries = e.mem.u32(first_collidable + 0x50);
    e.mem.set_u32(first_entries + first_index * 8, entry);
    let second_collidable = e.mem.u32(entry + 0x14);
    let second_entries = e.mem.u32(second_collidable + 0x50);
    e.mem.set_u32(second_entries + second_index * 8, entry);
}
const SECTOR_SIZE: u32 = 0x200;
fn rounded_capacity(size: i32) -> i32 {
    let mut value = (size as u32).wrapping_add(3);
    value |= value >> 16;
    value |= value >> 8;
    value |= value >> 4;
    value |= value >> 2;
    ((value >> 1) | value).wrapping_add(1) as i32
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let allocator = router_allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}
type Vec4 = [f32; 4];
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn add_to_entry_list(e: &mut Engine, collidable: u32) -> u32 {
    let allocator = router_allocator(e);
    let array = collidable + 0x50;
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
// Typed from 00cfdbe0
pub fn hk_agent_nn_machine_invalidate_tim_in_agent(e: &mut Engine, entry: Ptr, input: Ptr) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => me + 0x20,
        4 | 12 => {
            let time = x87_quiet(e.mem.f32(WARP_MISMATCH_TIME));
            e.mem.set_f32(me + 0x18, time);
            for word in 0..4 {
                e.mem.set_u32(me + 0x20 + 4 * word, 0);
            }
            me + 0x30
        }
        _ => return,
    };
    let dispatcher = e.mem.u32(input.addr());
    let function = dispatcher_function(e, me, dispatcher, 0x16d0);
    if function != 0 {
        e.call(function, &args![me, agent_data, input]);
    }
}

// Typed from 00cfdc90
pub fn hk_agent_nn_machine_warp_time_in_agent(
    e: &mut Engine,
    entry: Ptr,
    time_a: f32,
    time_b: f32,
    input: Ptr,
) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => me + 0x20,
        4 | 12 => {
            // An unordered (NaN) compare is not equal, as the `FUCOMP` flags say.
            let stored = e.mem.f32(me + 0x18);
            let new_time = if time_a == stored {
                x87_quiet(time_b)
            } else {
                x87_quiet(e.mem.f32(WARP_MISMATCH_TIME))
            };
            e.mem.set_f32(me + 0x18, new_time);
            me + 0x30
        }
        _ => return,
    };
    let dispatcher = e.mem.u32(input.addr());
    let function = dispatcher_function(e, me, dispatcher, 0x16d4);
    if function != 0 {
        e.call(
            function,
            &args![
                me,
                agent_data,
                x87_quiet_bits(time_a.to_bits()),
                x87_quiet_bits(time_b.to_bits()),
                input
            ],
        );
    }
}

// Typed from 00cfdd70
pub fn hk_agent_nn_machine_find_agent(e: &mut Engine, first: Ptr, second: Ptr) -> Ptr {
    let (searched, wanted) = if e.mem.i32(first.addr() + 0x54) > e.mem.i32(second.addr() + 0x54) {
        (second.addr(), first.addr())
    } else {
        (first.addr(), second.addr())
    };
    let count = e.mem.i32(searched + 0x54);
    if count > 0 {
        let data = e.mem.u32(searched + 0x50);
        for index in 0..count as u32 {
            if e.mem.u32(data + index * 8 + 4) == wanted {
                return Ptr::new(e.mem.u32(data + index * 8));
            }
        }
    }
    Ptr::NULL
}

// Typed from 00cfdf60
pub fn hk_agent_nn_machine_get_agent_type(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    agent_type: Ptr,
    swapped: Ptr,
) {
    let dispatcher = e.mem.u32(input.addr());
    let type_a = e.mem.u32(e.mem.u32(first.addr()) + 0xc);
    let type_b = e.mem.u32(e.mem.u32(second.addr()) + 0xc);
    let index = (type_a << 5).wrapping_add(type_b);
    let table = if e.mem.u32(input.addr() + 0x14) == 0 {
        0xeb0
    } else {
        0x12b0
    };
    let found = u32::from(e.mem.u8(dispatcher.wrapping_add(index).wrapping_add(table)));
    let mut flag = e.mem.u32(
        dispatcher
            .wrapping_add(found.wrapping_mul(0x50))
            .wrapping_add(0x16f0),
    ) == 2;
    if found == 1 {
        let selector = u32::from(
            e.mem.u8(dispatcher
                .wrapping_add(type_a.wrapping_add(0xd) << 5)
                .wrapping_add(type_b)),
        );
        flag = e
            .mem
            .u8(dispatcher.wrapping_add(selector.wrapping_add(0x7c).wrapping_mul(0x14)))
            != 0;
    }
    e.mem.set_u32(swapped.addr(), u32::from(flag));
    if flag {
        let reversed = (type_b << 5).wrapping_add(type_a);
        let reversed_type = e
            .mem
            .u8(dispatcher.wrapping_add(reversed).wrapping_add(table));
        e.mem.set_u32(agent_type.addr(), u32::from(reversed_type));
    } else {
        e.mem.set_u32(agent_type.addr(), found);
    }
}

// Typed from 00cfe020
pub fn hk_agent_nn_machine_internal_deallocate_entry(e: &mut Engine, track: Ptr, entry: Ptr) {
    let me = track.addr();
    let used = e.mem.u32(me);
    let last = last_sector(e, me)
        .wrapping_add(used)
        .wrapping_sub(ENTRY_SIZE);
    if entry.addr() != last {
        copy_entry(e, last, entry.addr());
        relink_entry(e, entry.addr());
    }
    drop_last_entry_slot(e, me);
}

// Typed from 00cfe1d0
pub fn hk_agent_machine_process_transformed_shapes(
    e: &mut Engine,
    body: Ptr,
    bodies: Ptr,
    transforms: Ptr,
    _unused_4: u32,
    changed: Ptr,
) -> Ptr {
    let mut body = body.addr();
    let mut bodies = bodies.addr();
    let mut transforms = transforms.addr();
    let mut shape = e.mem.u32(body);
    while e.mem.u32(shape + 0xc) == 0xf {
        let record = e.mem.u32(body + 8);
        let rotation = [
            load_vec(e, record),
            load_vec(e, record + 0x10),
            load_vec(e, record + 0x20),
        ];
        // The record's rotation applied to the shape's three columns and its translation.
        for column in 0..4u32 {
            let source = load_vec(e, shape + 0x30 + 0x10 * column);
            let product: Vec4 = std::array::from_fn(|lane| {
                (source[1] * rotation[1][lane] + source[0] * rotation[0][lane])
                    + source[2] * rotation[2][lane]
            });
            store_vec(e, transforms + 0x10 * column, product);
        }
        let record_translation = load_vec(e, record + 0x30);
        let moved = load_vec(e, transforms + 0x30);
        let translation: Vec4 = std::array::from_fn(|lane| record_translation[lane] + moved[lane]);
        store_vec(e, transforms + 0x30, translation);
        copy_vec(e, record + 0x40, transforms + 0x40);
        copy_vec(e, record + 0x50, transforms + 0x50);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(transforms + 0x60),
                Ptr::new(record + 0x60),
                Ptr::new(shape + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(transforms + 0x70),
                Ptr::new(record + 0x70),
                Ptr::new(shape + 0x20)
            )
        );
        // The offset from the shape's translation, seen from inside the shape: the rows of
        // the shape's rotation are gathered with UNPCKLPS, UNPCKHPS, MOVLHPS, MOVHLPS and
        // SHUFPS (the fourth lanes take the odd values 'y' and 'w' of the last column).
        let offset_source = load_vec(e, record + 0x80);
        let shape_translation = load_vec(e, shape + 0x60);
        let offset: Vec4 =
            std::array::from_fn(|lane| offset_source[lane] - shape_translation[lane]);
        let first = load_vec(e, shape + 0x30);
        let second = load_vec(e, shape + 0x40);
        let third = load_vec(e, shape + 0x50);
        let x_rows = [first[0], second[0], third[0], third[1]];
        let y_rows = [first[1], second[1], third[1], third[3]];
        let z_rows = [first[2], second[2], third[2], third[3]];
        let local: Vec4 = std::array::from_fn(|lane| {
            (offset[1] * y_rows[lane] + offset[0] * x_rows[lane]) + offset[2] * z_rows[lane]
        });
        store_vec(e, transforms + 0x80, local);
        copy_vec(e, record + 0x90, transforms + 0x90);
        let extra = x87_quiet(e.mem.f32(record + 0xa0));
        e.mem.set_f32(transforms + 0xa0, extra);
        if bodies != 0 {
            e.mem.set_u32(bodies + 0xc, body);
            e.mem.set_u32(bodies + 8, transforms);
        }
        let child = e.mem.u32(shape + 0x14);
        transforms = transforms.wrapping_add(0xb0);
        e.mem.set_u32(bodies, child);
        e.mem.set_u32(bodies + 4, 0);
        body = bodies;
        shape = child;
        bodies = bodies.wrapping_add(0x10);
        e.mem.set_u8(changed.addr(), 8);
    }
    Ptr::new(body)
}

// Typed from 00cfe820
pub fn hk_agent_nn_machine_allocate_entry(e: &mut Engine, track: Ptr) -> Ptr {
    let me = track.addr();
    let used = e.mem.u32(me);
    if used < SECTOR_SIZE {
        let sector = last_sector(e, me);
        e.mem.set_u32(me, used + ENTRY_SIZE);
        return Ptr::new(sector.wrapping_add(used));
    }
    let allocator = router_allocator(e);
    let sector = e.vcall(allocator, 4, &args![SECTOR_SIZE]).u32();
    let allocator = router_allocator(e);
    let sectors = me + 4;
    if e.mem.u32(sectors + 4) == e.mem.u32(sectors + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(sectors),
                4u32 as i32
            )
        );
    }
    let size = e.mem.u32(sectors + 4);
    let data = e.mem.u32(sectors);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), sector);
    e.mem.set_u32(sectors + 4, size.wrapping_add(1));
    e.mem.set_u32(me, ENTRY_SIZE);
    Ptr::new(sector)
}

// Typed from 00cfe8a0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_agent_nn_machine_create_agent(
    e: &mut Engine,
    track: Ptr,
    collidable_a: Ptr,
    record_a: Ptr,
    collidable_b: Ptr,
    record_b: Ptr,
    flags: u32,
    agent_type: u32,
    ctx: Ptr,
    word: u32,
) -> Ptr {
    let (collidable_a, collidable_b) = (collidable_a.addr(), collidable_b.addr());
    let ctx = ctx.addr();
    let dispatcher = e.mem.u32(ctx);
    let entry = typed_call!(
        FAMILY,
        0x00cf_e820,
        crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_allocate_entry(e, track)
    )
    .cast::<()>()
    .addr();
    e.mem.set_u32(entry + 0x10, collidable_a);
    e.mem.set_u32(entry + 8, word);
    e.mem.set_u32(entry + 0x14, collidable_b);
    let count = e.mem.u16(collidable_a + 0x54);
    e.mem.set_u16(entry + 4, count);
    let count = e.mem.u16(collidable_b + 0x54);
    e.mem.set_u16(entry + 6, count);
    let slot_a = add_to_entry_list(e, collidable_a);
    let slot_b = add_to_entry_list(e, collidable_b);
    e.mem.set_u32(slot_a, entry);
    e.mem.set_u32(slot_b, entry);
    e.mem.set_u32(slot_a + 4, collidable_b);
    e.mem.set_u32(slot_b + 4, collidable_a);
    let (record_a, record_b) = (record_a.addr(), record_b.addr());
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, record_a);
        e.mem.set_u32(base + 4, record_b);
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base + 0xc, ctx);
        let entry_word = e.mem.u32(entry + 8);
        e.mem.set_u32(base + 0x10, entry_word);
        let (motion_a, motion_b) = (e.mem.u32(record_a + 8), e.mem.u32(record_b + 8));
        e.call(0x00cb_22f0, &args![base + 0x20, motion_a, motion_b]);
        // The signed bytes at +0x1a of the collidables pick the table cell.
        let cell = i32::from(e.mem.u8(collidable_b + 0x1a) as i8)
            + 10 * i32::from(e.mem.u8(collidable_a + 0x1a) as i8);
        let table = e.mem.u32(ctx);
        let value = e
            .mem
            .u8(table.wrapping_add(cell as u32).wrapping_add(0x1bb0));
        e.mem.set_u8(entry + 0xc, value);
        let table = e.mem.u32(ctx);
        let pointer = table
            .wrapping_add((i32::from(value as i8) << 6) as u32)
            .wrapping_add(0x1c20);
        e.mem.set_u32(ctx + 0x60, pointer);
        e.mem.set_u8(entry + 1, agent_type.to_le_bytes()[0]);
        let record = dispatcher.wrapping_add(agent_type.wrapping_mul(0x50));
        let data = if e.mem.u32(record + 0x16d8) == 0 {
            e.mem.set_u8(entry, flags.to_le_bytes()[0] | 2);
            entry + 0x20
        } else {
            e.mem.set_u8(entry, flags.to_le_bytes()[0] | 4);
            copy_float(e, WARP_MISMATCH_TIME, entry + 0x18);
            for word in 0..4 {
                e.mem.set_u32(entry + 0x20 + 4 * word, 0);
            }
            entry + 0x30
        };
        let record = dispatcher.wrapping_add((agent_type & 0xff).wrapping_mul(0x50));
        let function = e.mem.u32(record + 0x16b0);
        e.call(function, &args![base, entry, data]);
    });
    e.mem.set_u8(entry + 3, 0x80);
    Ptr::new(entry)
}

// Typed from 00cfea30
pub fn hk_agent_nn_machine_destroy_agent(
    e: &mut Engine,
    track: Ptr,
    entry: Ptr,
    dispatcher: Ptr,
    context: u32,
) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => Some(me + 0x20),
        4 | 12 => Some(me + 0x30),
        _ => None,
    };
    if let Some(agent_data) = agent_data {
        // The table entry is called without a null test, as the code does.
        let function = dispatcher_function(e, me, dispatcher.addr(), 0x16b4);
        let partner_data = e.mem.u32(me + 8);
        e.call(
            function,
            &args![me, agent_data, partner_data, context, dispatcher],
        );
    }
    for side in 0..2u32 {
        let collidable = e.mem.u32(me + 0x10 + 4 * side);
        let index = u32::from(e.mem.u16(me + 4 + 2 * side));
        let size = e.mem.i32(collidable + 0x54).wrapping_sub(1);
        e.mem.set_i32(collidable + 0x54, size);
        let array = collidable + 0x50;
        if size as u32 != index {
            let data = e.mem.u32(array);
            for word in 0..2 {
                let value = e.mem.u32(data + (size as u32) * 8 + 4 * word);
                e.mem.set_u32(data + index * 8 + 4 * word, value);
            }
        }
        if (index as i32) < size {
            let data = e.mem.u32(array);
            let moved = e.mem.u32(data + index * 8);
            let side_of_moved = u32::from(e.mem.u32(moved + 0x10) != collidable);
            e.mem.set_u16(
                moved + 4 + side_of_moved * 2,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        }
        let allocator = router_allocator(e);
        let wanted = rounded_capacity(e.mem.i32(array + 4));
        if wanted < (e.mem.u32(array + 8) & 0x3fff_ffff) as i32 {
            typed_call!(
                FAMILY,
                0x00c9_09d0,
                crate::havok::group_ops::hkarrayutil::hk_array_util_reduce(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    8u32 as i32,
                    Ptr::new(0u32),
                    wanted
                )
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00cf_e020,
        crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_internal_deallocate_entry(
            e, track, entry
        )
    );
}

// Typed from 00cfeba0
pub fn hk_agent_nn_machine_update_shape_collection_filter(
    e: &mut Engine,
    entry: Ptr,
    input: Ptr,
    argument: u32,
) {
    // The exe aligns ESP, then `SUB ESP,0x614` and three pushes: a 0x620-byte frame with the
    // changed flag at +0x1b, the body arrays at +0x20 and +0x60 and the transform arrays at +0xa0
    // and +0x360 (00cfebe1..00cfec13).
    with_aligned_frame(e, 0x620, |e, frame| {
        let me = entry.addr();
        let mut kind = u32::from(e.mem.u8(me));
        let mut first = e.mem.u32(me + 0x10);
        let mut second = e.mem.u32(me + 0x14);
        let agent_data = loop {
            match kind {
                2 | 6 => break me + 0x20,
                4 => break me + 0x30,
                10 | 12 | 14 => {
                    let first_bodies = frame + 0x20;
                    let first_transforms = frame + 0xa0;
                    let second_bodies = frame + 0x60;
                    let second_transforms = frame + 0x360;
                    let changed = frame + 0x1b;
                    first = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(first), Ptr::new(first_bodies), Ptr::new(first_transforms), 4, Ptr::new(changed))).cast::<()>()
                    .addr();
                    second = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(second), Ptr::new(second_bodies), Ptr::new(second_transforms), 4, Ptr::new(changed))).cast::<()>()
                    .addr();
                    kind &= 0xf7;
                }
                _ => {
                    return;
                }
            }
        };
        let dispatcher = e.mem.u32(input.addr());
        let function = dispatcher_function(e, me, dispatcher, 0x16c8);
        if function != 0 {
            let partner_data = e.mem.u32(me + 8);
            e.call(
                function,
                &args![me, agent_data, first, second, input, partner_data, argument],
            );
        }
    })
}

// Typed from 00cfeca0
pub fn hk_agent_nn_machine_copy_and_relink_agent_entry(
    e: &mut Engine,
    track: Ptr,
    source: Ptr,
) -> Ptr {
    let entry = typed_call!(
        FAMILY,
        0x00cf_e820,
        crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_allocate_entry(e, track)
    )
    .cast::<()>();
    copy_entry(e, source.addr(), entry.addr());
    relink_entry(e, entry.addr());
    entry
}

// Typed from 00cff290
pub fn hk_agent_nn_machine_append_track(e: &mut Engine, target: Ptr, source: Ptr) {
    let to = target.addr();
    let from = source.addr();
    while e.mem.u32(to) != SECTOR_SIZE && e.mem.u32(from + 8) != 0 {
        let used = e.mem.u32(from);
        let last = last_sector(e, from)
            .wrapping_add(used)
            .wrapping_sub(ENTRY_SIZE);
        typed_call!(FAMILY,0x00cf_eca0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_copy_and_relink_agent_entry(e, target, Ptr::new(last))).cast::<()>();
        drop_last_entry_slot(e, from);
    }
    let remaining = e.mem.u32(from + 8);
    if remaining != 0 {
        let sectors = e.mem.u32(from + 4);
        let target_count = e.mem.u32(to + 8);
        let allocator = router_allocator(e);
        e.call(
            ARRAY_INSERT_AT,
            &args![to + 4, allocator, target_count, sectors, remaining],
        );
        let used = e.mem.u32(from);
        e.mem.set_u32(to, used);
        e.mem.set_u32(from + 8, 0);
        e.mem.set_u32(from, SECTOR_SIZE);
    }
}
