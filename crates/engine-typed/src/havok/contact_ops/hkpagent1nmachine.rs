use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INVALIDATE_TIME_FUNCTION: u32 = 0x16d0;
const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
struct Walk {
    entry: u32,
    limit: u32,
    next_cell: u32,
}
fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}
fn entry_size(e: &Engine, entry: u32) -> u32 {
    u32::from(e.mem.u8(entry + 3))
}
const WARP_TIME_FUNCTION: u32 = 0x16d4;
const DESTROY_FUNCTION: u32 = 0x16b4;
const UPDATE_FILTER_FUNCTION: u32 = 0x16c8;
const SECTOR_SIZE: u32 = 0x200;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let allocator = router_allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}
fn take_sector(e: &mut Engine) -> u32 {
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![SECTOR_SIZE]).u32();
    if block != 0 {
        e.mem.set_u32(block, 0);
    }
    block
}
fn copy_units(e: &mut Engine, from: u32, to: u32, units: i32) {
    let mut done = 0u32;
    let mut left = units;
    loop {
        for word in 0..4 {
            let value = e.mem.u32(from + 16 * done + 4 * word);
            e.mem.set_u32(to + 16 * done + 4 * word, value);
        }
        done += 1;
        left -= 1;
        if left <= 0 {
            break;
        }
    }
}
fn copy_units_words(e: &mut Engine, from: u32, to: u32) {
    for word in 0..8 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00da3510
pub fn hk_agent1n_machine_invalidate_tim(e: &mut Engine, track: Ptr, input: Ptr) {
    let track = track.addr();
    let input = input.addr();
    let mut walk = Walk::start(e, track);
    loop {
        let entry = walk.entry;
        match e.mem.u8(entry) {
            0 => walk.entry += entry_size(e, entry),
            1 => return,
            kind @ (2 | 3 | 6 | 10 | 11 | 14 | 4 | 5 | 12 | 13) => {
                let agent_data = if matches!(kind, 4 | 5 | 12 | 13) {
                    let time = x87_quiet(e.mem.f32(WARP_MISMATCH_TIME));
                    e.mem.set_f32(entry + 0xc, time);
                    for word in 0..4 {
                        e.mem.set_u32(entry + 0x10 + 4 * word, 0);
                    }
                    entry + 0x20
                } else {
                    entry + 0x10
                };
                walk.entry += entry_size(e, entry);
                let dispatcher = e.mem.u32(input);
                let function = dispatcher_function(e, entry, dispatcher, INVALIDATE_TIME_FUNCTION);
                if function != 0 {
                    e.call(function, &args![entry, agent_data, input]);
                }
            }
            _ => walk.stuck("00da3510"),
        }
        walk.advance(e, track);
    }
}

// Typed from 00da35f0
pub fn hk_agent1n_machine_warp_time(
    e: &mut Engine,
    track: Ptr,
    time_a: f32,
    time_b: f32,
    input: Ptr,
) {
    let track = track.addr();
    let input = input.addr();
    let mut walk = Walk::start(e, track);
    loop {
        let entry = walk.entry;
        match e.mem.u8(entry) {
            0 => walk.entry += entry_size(e, entry),
            1 => return,
            kind @ (2 | 3 | 6 | 10 | 11 | 14 | 4 | 5 | 12 | 13) => {
                let agent_data = if matches!(kind, 4 | 5 | 12 | 13) {
                    // An unordered (NaN) compare is not equal, as the `FUCOMPP` flags say.
                    let stored = e.mem.f32(entry + 0xc);
                    let new_time = if time_a == stored {
                        x87_quiet(time_b)
                    } else {
                        x87_quiet(e.mem.f32(WARP_MISMATCH_TIME))
                    };
                    e.mem.set_f32(entry + 0xc, new_time);
                    entry + 0x20
                } else {
                    entry + 0x10
                };
                walk.entry += entry_size(e, entry);
                let dispatcher = e.mem.u32(input);
                let function = dispatcher_function(e, entry, dispatcher, WARP_TIME_FUNCTION);
                if function != 0 {
                    e.call(
                        function,
                        &args![
                            entry,
                            agent_data,
                            x87_quiet_bits(time_a.to_bits()),
                            x87_quiet_bits(time_b.to_bits()),
                            input
                        ],
                    );
                }
            }
            _ => walk.stuck("00da35f0"),
        }
        walk.advance(e, track);
    }
}

// Typed from 00da3f90
pub fn destroys_the_agent_when_the_flag_is_clear(
    e: &mut Engine,
    context: Ptr,
    entry: Ptr,
    third: u32,
) -> Ptr {
    let (ctx, entry) = (context.addr(), entry.addr());
    // The exe keeps the flag byte (+0x17), the body record (+0x20), the bodies (+0x30), the
    // body buffer (+0x70) and the transforms (+0x270) in one frame.
    e.with_stack(0x530, |e, frame| {
        let frame = frame.addr();
        let entry_word = e.mem.u32(entry + 8);
        let first = e.mem.u32(ctx + 0x10);
        let holder = e.mem.u32(first + 0xc) + 0xc;
        let ctx0 = e.mem.u32(ctx);
        let ctx1 = e.mem.u32(ctx + 4);
        let ctx3 = e.mem.u32(ctx + 0xc);
        let flag = frame + 0x17;
        let result = e
            .vcall(holder, 4, &args![flag, first, ctx0, ctx1, ctx3, entry_word])
            .u32();
        let dispatcher = e.mem.u32(e.mem.u32(ctx + 0x10));
        if e.mem.u8(result) == 0 {
            let ctx5 = e.mem.u32(ctx + 0x14);
            let ctx6 = e.mem.u32(ctx + 0x18);
            let function = dispatcher_function(e, entry, dispatcher, DESTROY_FUNCTION);
            e.call(function, &args![entry, third, ctx5, ctx6, dispatcher]);
            return Ptr::new(entry);
        }
        let function = dispatcher_function(e, entry, dispatcher, UPDATE_FILTER_FUNCTION);
        if function != 0 {
            let ctx3 = e.mem.u32(ctx + 0xc);
            let body = e.vcall(ctx3, 0x14, &args![entry_word, frame + 0x70]).u32();
            let flags = e.mem.u8(entry);
            let ctx1 = e.mem.u32(ctx + 4);
            let ctx1_word = e.mem.u32(ctx1 + 8);
            let ctx0 = e.mem.u32(ctx);
            let record = frame + 0x20;
            e.mem.set_u32(record, body);
            e.mem.set_u32(record + 4, entry_word);
            e.mem.set_u32(record + 8, ctx1_word);
            e.mem.set_u32(record + 0xc, ctx1);
            let mut transformed = record;
            if flags & 8 != 0 {
                e.mem.set_u8(flag, 0);
                transformed = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(record), Ptr::new(frame + 0x30), Ptr::new(frame + 0x270), 4u32, Ptr::new(flag))).addr();
            }
            let ctx4 = e.mem.u32(ctx + 0x10);
            let ctx5 = e.mem.u32(ctx + 0x14);
            let ctx6 = e.mem.u32(ctx + 0x18);
            let (left, right) = if matches!(e.mem.u8(entry) & 7, 3 | 5) {
                (transformed, ctx0)
            } else {
                (ctx0, transformed)
            };
            e.call(
                function,
                &args![entry, third, left, right, ctx4, ctx5, ctx6],
            );
        }
        Ptr::new(entry + entry_size(e, entry))
    })
}

// Typed from 00da40e0
pub fn destroys_the_agent_when_the_flag_is_clear_ov2(
    e: &mut Engine,
    context: Ptr,
    entry: Ptr,
    third: u32,
) -> Ptr {
    let (ctx, entry) = (context.addr(), entry.addr());
    // The exe keeps the flag bytes (+0xb, +0xf), the body records (+0x18, +0x28), the bodies
    // (+0x40, +0x80), the body buffers (+0xc0, +0x580) and the transforms (+0x2c0, +0x780) in
    // one frame.
    e.with_stack(0xa40, |e, frame| {
        let frame = frame.addr();
        let first = e.mem.u32(ctx + 0x10);
        let holder = e.mem.u32(first + 0xc) + 0xc;
        let word_eight = e.mem.u32(entry + 8);
        let word_four = e.mem.u32(entry + 4);
        let ctx0 = e.mem.u32(ctx);
        let ctx1 = e.mem.u32(ctx + 4);
        let ctx2 = e.mem.u32(ctx + 8);
        let ctx3 = e.mem.u32(ctx + 0xc);
        let result = e
            .vcall(
                holder,
                0,
                &args![
                    frame + 0xb,
                    first,
                    ctx0,
                    ctx1,
                    ctx2,
                    ctx3,
                    word_four,
                    word_eight
                ],
            )
            .u32();
        let dispatcher = e.mem.u32(e.mem.u32(ctx + 0x10));
        if e.mem.u8(result) == 0 {
            let ctx5 = e.mem.u32(ctx + 0x14);
            let ctx6 = e.mem.u32(ctx + 0x18);
            let function = dispatcher_function(e, entry, dispatcher, DESTROY_FUNCTION);
            e.call(function, &args![entry, third, ctx5, ctx6, dispatcher]);
            return Ptr::new(entry);
        }
        let function = dispatcher_function(e, entry, dispatcher, UPDATE_FILTER_FUNCTION);
        if function != 0 {
            let ctx3 = e.mem.u32(ctx + 0xc);
            let body_a = e.vcall(ctx3, 0x14, &args![word_eight, frame + 0x580]).u32();
            let ctx2 = e.mem.u32(ctx + 8);
            let body_b = e.vcall(ctx2, 0x14, &args![word_four, frame + 0xc0]).u32();
            let flags = e.mem.u8(entry);
            let ctx1 = e.mem.u32(ctx + 4);
            let ctx1_word = e.mem.u32(ctx1 + 8);
            let ctx0 = e.mem.u32(ctx);
            let ctx0_word = e.mem.u32(ctx0 + 8);
            // The record of the first collidable (the context's word +0, with the body for the
            // entry's word +4) and that of the second.
            let first_record = frame + 0x18;
            let second_record = frame + 0x28;
            e.mem.set_u32(first_record, body_b);
            e.mem.set_u32(first_record + 4, word_four);
            e.mem.set_u32(first_record + 8, ctx0_word);
            e.mem.set_u32(first_record + 0xc, ctx0);
            e.mem.set_u32(second_record, body_a);
            e.mem.set_u32(second_record + 4, word_eight);
            e.mem.set_u32(second_record + 8, ctx1_word);
            e.mem.set_u32(second_record + 0xc, ctx1);
            let (mut left, mut right) = (first_record, second_record);
            if flags & 8 != 0 {
                e.mem.set_u8(frame + 0xf, 0);
                right = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(second_record), Ptr::new(frame + 0x80), Ptr::new(frame + 0x2c0), 4u32, Ptr::new(frame + 0xf))).addr();
                left = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(first_record), Ptr::new(frame + 0x40), Ptr::new(frame + 0x780), 4u32, Ptr::new(frame + 0xf))).addr();
            }
            let ctx4 = e.mem.u32(ctx + 0x10);
            let ctx5 = e.mem.u32(ctx + 0x14);
            let ctx6 = e.mem.u32(ctx + 0x18);
            let (one, two) = if matches!(e.mem.u8(entry) & 7, 3 | 5) {
                (right, left)
            } else {
                (left, right)
            };
            e.call(function, &args![entry, third, one, two, ctx4, ctx5, ctx6]);
        }
        Ptr::new(entry + entry_size(e, entry))
    })
}

// Typed from 00da42b0
pub fn hk_agent1n_machine_destroy(
    e: &mut Engine,
    track: Ptr,
    dispatcher: Ptr,
    argument_a: u32,
    argument_b: u32,
) {
    let track = track.addr();
    let dispatcher = dispatcher.addr();
    let sectors = e.mem.u32(track);
    let mut walk = Walk::start(e, track);
    let mut index = 0u32;
    loop {
        let entry = walk.entry;
        match e.mem.u8(entry) {
            0 => walk.entry += entry_size(e, entry),
            1 => {
                let sector = e.mem.u32(sectors + 4 * index);
                if sector != 0 {
                    router_free(e, sector, SECTOR_SIZE);
                }
                let allocator = router_allocator(e);
                let capacity = e.mem.u32(track + 8);
                e.mem.set_u32(track + 4, 0);
                if capacity & 0x8000_0000 == 0 {
                    let data = e.mem.u32(track);
                    e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
                }
                e.mem.set_u32(track + 8, 0x8000_0000);
                e.mem.set_u32(track, 0);
                return;
            }
            kind @ (2 | 3 | 6 | 10 | 11 | 14 | 4 | 5 | 12 | 13) => {
                let agent_data = if matches!(kind, 4 | 5 | 12 | 13) {
                    entry + 0x20
                } else {
                    entry + 0x10
                };
                walk.entry += entry_size(e, entry);
                let function = dispatcher_function(e, entry, dispatcher, DESTROY_FUNCTION);
                e.call(
                    function,
                    &args![entry, agent_data, argument_a, argument_b, dispatcher],
                );
            }
            _ => walk.stuck("00da42b0"),
        }
        if walk.entry >= walk.limit {
            let done = e.mem.u32(sectors + 4 * index);
            index += 1;
            if done != 0 {
                router_free(e, done, SECTOR_SIZE);
            }
            let next = e.mem.u32(e.mem.u32(track) + 4 * index);
            walk.entry = next + 0x10;
            walk.limit = next.wrapping_add(e.mem.u32(next)).wrapping_add(0x10);
        }
    }
}

// Typed from 00da4430
pub fn makes_a_track_with_one_end_sector(e: &mut Engine, track: Ptr) {
    let track = track.addr();
    e.mem.set_u32(track + 4, 0);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(track + 8) & 0x3fff_ffff;
    if (capacity as i32) < 4 {
        let mut wanted = capacity * 2;
        if (wanted as i32) <= 4 {
            wanted = 4;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(track),
                wanted as i32,
                4u32 as i32
            )
        );
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(track + 8) & 0x3fff_ffff;
    if e.mem.u32(track + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(track), 4u32 as i32)
        );
    }
    let size = e.mem.u32(track + 4);
    e.mem.set_u32(track + 4, size.wrapping_add(1));
    let sector = take_sector(e);
    let data = e.mem.u32(track);
    e.mem.set_u32(data, sector);
    e.mem.set_u8(sector + 0x13, 0x10);
    e.mem.set_u8(sector + 0x10, 1);
    e.mem.set_u32(sector + 0x18, 0xffff_ffff);
    e.mem.set_u32(sector + 0x14, 0xffff_ffff);
    e.mem.set_u32(sector, 0x10);
}

// Typed from 00da44d0
pub fn hk_agent1n_machine_visit_all_agents(e: &mut Engine, track: Ptr, input: Ptr, callback: u32) {
    let track = track.addr();
    let input = input.addr();
    e.with_stack(0xa0, |e, scratch| {
        let temp = scratch.addr();
        let temp_end = temp + 0x80;
        let copy = temp_end;
        let mut previous = e.mem.u32(e.mem.u32(track));
        let mut spare = 0u32;
        let mut output_index = 0u32;
        let mut output = take_sector(e);
        let mut read = previous + 0x10;
        let mut write = output.wrapping_add(0x10);
        let mut read_limit = previous
            .wrapping_add(e.mem.u32(previous))
            .wrapping_add(0x10);
        let mut write_limit = output.wrapping_add(0x200);
        let mut input_index = 1i32;
        let mut used = 0u32;
        let mut in_temp = false;
        loop {
            // Copy the entry, then the input words, and let the callback handle it.
            let units = i32::from(e.mem.u8(read + 3) >> 4);
            copy_units(e, read, write, units);
            read += entry_size(e, read);
            copy_units_words(e, input, copy);
            match e.mem.u8(write) & 0xf7 {
                1 => write += 0x10,
                2 | 3 | 6 => {
                    write = e.call(callback, &args![copy, write, write + 0x10]).u32();
                }
                4 | 5 => {
                    write = e.call(callback, &args![copy, write, write + 0x20]).u32();
                }
                _ => {}
            }
            if read == read_limit {
                if spare != 0 {
                    router_free(e, spare, SECTOR_SIZE);
                }
                spare = previous;
                if input_index >= e.mem.i32(track + 4) {
                    // The input is used up: store the last output sector.
                    if in_temp {
                        let bytes = write.wrapping_sub(temp);
                        copy_units(e, temp, output + used + 0x10, (bytes as i32) >> 4);
                        used = used.wrapping_add(bytes);
                    } else {
                        used = write.wrapping_sub(output).wrapping_sub(0x10);
                    }
                    e.mem.set_u32(output, used);
                    let size = output_index.wrapping_add(1);
                    let allocator = router_allocator(e);
                    let capacity = e.mem.u32(track + 8) & 0x3fff_ffff;
                    if (capacity as i32) < size as i32 {
                        let mut wanted = capacity.wrapping_mul(2);
                        if (size as i32) >= wanted as i32 {
                            wanted = size;
                        }
                        typed_call!(
                            FAMILY,
                            0x00c9_08c0,
                            crate::havok::world::reserve(
                                e,
                                Ptr::new(allocator),
                                Ptr::new(track),
                                wanted as i32,
                                4u32 as i32
                            )
                        );
                    }
                    let data = e.mem.u32(track);
                    e.mem.set_u32(track + 4, size);
                    e.mem.set_u32(data + 4 * output_index, output);
                    if previous != 0 {
                        router_free(e, previous, SECTOR_SIZE);
                    }
                    return;
                }
                let sector = e.mem.u32(e.mem.u32(track) + 4 * input_index as u32);
                read = sector + 0x10;
                previous = sector;
                read_limit = sector.wrapping_add(e.mem.u32(sector)).wrapping_add(0x10);
                input_index += 1;
            }
            if write.wrapping_add(0x80) <= write_limit {
                continue;
            }
            if !in_temp {
                used = write.wrapping_sub(output).wrapping_sub(0x10);
                in_temp = true;
                write = temp;
                write_limit = temp_end;
                continue;
            }
            let bytes = write.wrapping_sub(temp);
            if (bytes as i32) <= 0x1f0 - used as i32 {
                copy_units(e, temp, output + used + 0x10, (bytes as i32) >> 4);
                used = used.wrapping_add(bytes);
                if (used as i32) < 0x1f0 {
                    write = temp;
                    continue;
                }
                in_temp = false;
            }
            // Store the full output sector and start a new one.
            e.mem.set_u32(output, used);
            if (output_index as i32) >= input_index {
                let allocator = router_allocator(e);
                let size = e.mem.u32(track + 4);
                let new_size = size.wrapping_add(1);
                let shift = size.wrapping_sub(input_index as u32);
                let capacity = e.mem.u32(track + 8) & 0x3fff_ffff;
                if (capacity as i32) < new_size as i32 {
                    let mut wanted = capacity.wrapping_mul(2);
                    if (new_size as i32) >= wanted as i32 {
                        wanted = new_size;
                    }
                    typed_call!(
                        FAMILY,
                        0x00c9_08c0,
                        crate::havok::world::reserve(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(track),
                            wanted as i32,
                            4u32 as i32
                        )
                    );
                }
                let source = e.mem.u32(track) + 4 * input_index as u32;
                typed_call!(
                    FAMILY,
                    0x00d2_cc70,
                    crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(
                        e,
                        source + 4,
                        source,
                        shift * 4
                    )
                );
                input_index += 1;
                e.mem.set_u32(track + 4, new_size);
            }
            let data = e.mem.u32(track);
            e.mem.set_u32(data + 4 * output_index, output);
            output_index += 1;
            if spare != 0 {
                output = spare;
                spare = 0;
            } else {
                output = take_sector(e);
            }
            write = output.wrapping_add(0x10);
            write_limit = output.wrapping_add(0x200);
            if in_temp {
                copy_units(e, temp, write, (bytes as i32) >> 4);
                write = write.wrapping_add(bytes);
                in_temp = false;
            }
        }
    });
}
impl Walk {
    /// Starts at the first entry of the first sector.
    fn start(e: &Engine, track: u32) -> Walk {
        let sector = e.mem.u32(e.mem.u32(track));
        Walk {
            entry: sector + 0x10,
            limit: sector.wrapping_add(e.mem.u32(sector)).wrapping_add(0x10),
            next_cell: 4,
        }
    }

    /// When `entry` has reached the end of the sector's used bytes (unsigned compare), moves to
    /// the first entry of the next sector.
    fn advance(&mut self, e: &Engine, track: u32) {
        if self.entry >= self.limit {
            let sector = e.mem.u32(e.mem.u32(track).wrapping_add(self.next_cell));
            self.next_cell += 4;
            self.limit = sector.wrapping_add(e.mem.u32(sector)).wrapping_add(0x10);
            self.entry = sector + 0x10;
        }
    }

    /// The exe's loops do not move on at an entry of a type they do not know: they would run
    /// forever while the entry is before the end of its sector.
    fn stuck(&self, address: &str) {
        if self.entry < self.limit {
            panic!("endless loop at an entry of an unknown type in {address}");
        }
    }
}
