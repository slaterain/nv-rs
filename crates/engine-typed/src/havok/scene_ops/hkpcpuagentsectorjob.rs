use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const BUFFER_AT: i32 = -0x110;
const DEFERRED_OWNER_VTABLE: u32 = 0x010d_3df8;
const FLOAT_MAX: u32 = 0x0104_da48;
const FRAME_INPUT: u32 = 0x180;
const FRAME_SIZE: u32 = 0x3300;
const INPUT_JOB_WORDS: u32 = 0x50;
const INPUT_MIN_TOI: u32 = 0x30b0;
const INPUT_OWNER: u32 = 0x84;
const INPUT_SCRATCH: u32 = 0x64;
const INPUT_ZEROED_WORDS: u32 = 0x30d0;
const OWNER_AT: i32 = -0x140;
fn at(base: u32, offset: i32) -> u32 {
    base.wrapping_add(offset as u32)
}
fn narrow_phase_list(e: &mut Engine, owner: u32, job: u32, input: u32) {
    profile_record(e, LABEL_TT_TOI);
    let count = i32::from(e.mem.u16(job + 0x28));
    if count != 0 {
        let mut offset = u32::from(e.mem.u16(job + 0x2a))
            .wrapping_mul(u32::from(e.mem.u16(job + 0x24)))
            .wrapping_mul(4);
        let mut done = 0;
        loop {
            let list = e.mem.u32(job + 0x2c);
            let entry = e.mem.u32(offset.wrapping_add(list));
            let class = i32::from(e.mem.u8(entry + 0xc) as i8) << 6;
            let dispatcher = e.mem.u32(input);
            if e.mem.u8(job + 0x40) != 0 {
                e.mem
                    .set_u32(input + INPUT_PAIR_INFO, dispatcher.wrapping_add(0x1de0));
                let value = e
                    .mem
                    .u32(dispatcher.wrapping_add(class as u32).wrapping_add(0x1c30));
                e.mem.set_u32(input + INPUT_VALUE, value);
            } else {
                let info = dispatcher.wrapping_add(class as u32).wrapping_add(0x1c20);
                e.mem.set_u32(input + INPUT_PAIR_INFO, info);
                let value = e.mem.u32(info + 0x10);
                e.mem.set_u32(input + INPUT_VALUE, value);
            }
            process_entry(e, owner, input, entry, false);
            if e.mem.u32(STOP_FLAG) == 1 {
                break;
            }
            offset = offset.wrapping_add(4);
            done += 1;
            if done >= i32::from(e.mem.u16(job + 0x28)) {
                break;
            }
        }
    }
    store_results(e, job, input);
    profile_record(e, LABEL_ET_TOI);
}
fn narrow_phase_sectors(e: &mut Engine, owner: u32, job: u32, input: u32) {
    let world = e.mem.u32(job + 0x14);
    profile_record(e, LABEL_TT);
    let mut remaining = i32::from(e.mem.u16(job + 0x28)) - 1;
    let first = e.mem.u32(job + 0x40);
    let mut chunk_offset = first.wrapping_mul(4);
    let mut entry = e
        .mem
        .u32(chunk_offset.wrapping_add(e.mem.u32(world + 0x5c)));
    let mut chunk = first.wrapping_add(1);
    let mut end = entry.wrapping_add(chunk_bytes(e, world, chunk));

    let mut next = entry.wrapping_add(0x80);
    let mut after = next.wrapping_add(0x80);
    if next >= end {
        next = 0;
        after = 0;
    } else if after >= end {
        after = 0;
    }
    loop {
        let class = i32::from(e.mem.u8(entry + 0xc) as i8) << 6;
        let info = e
            .mem
            .u32(input)
            .wrapping_add(class as u32)
            .wrapping_add(0x1c20);
        e.mem.set_u32(input + INPUT_PAIR_INFO, info);
        let value = e.mem.u32(info + 0x10);
        e.mem.set_u32(input + INPUT_VALUE, value);
        process_entry(e, owner, input, entry, true);
        let following = after;
        if e.mem.u32(STOP_FLAG) == 1 {
            break;
        }
        if after != 0 {
            after = after.wrapping_add(0x80);
            if after >= end {
                chunk_offset = chunk_offset.wrapping_add(4);
                chunk = chunk.wrapping_add(1);
                remaining -= 1;
                if remaining < 0 {
                    after = 0;
                } else {
                    after = e
                        .mem
                        .u32(e.mem.u32(world + 0x5c).wrapping_add(chunk_offset));
                    end = after.wrapping_add(chunk_bytes(e, world, chunk));
                }
            }
        }
        let current = next;
        entry = next;
        next = following;
        if current == 0 {
            break;
        }
    }
    if e.mem.u32(job + 0x20) == 0 {
        let deferred = at(input, OWNER_AT);
        let buffer = at(input, BUFFER_AT);
        let counters = [
            e.mem.u32(deferred + 8),
            e.mem.u32(deferred + 0xc),
            e.mem.u32(deferred + 0x10),
            e.mem.u32(deferred + 0x14),
        ];
        let size = e.mem.u32(buffer + 4);
        if counters[3] | counters[2] | counters[1] | counters[0] != 0 || size != 0 {
            let lock_object = e.mem.u32(owner);
            typed_call!(
                FAMILY,
                0x00c9_11d0,
                crate::havok::hkpworld_b::lock_island_for_constraint_update(
                    e,
                    Ptr::new(lock_object),
                    world
                )
            );
            let widest = (e.mem.i32(world + 8)).max(counters[0] as i32);
            e.mem.set_u32(world + 8, widest as u32);
            for (offset, counter) in [(0xc, counters[1]), (0x10, counters[2]), (0x14, counters[3])]
            {
                let total = e.mem.u32(world + offset).wrapping_add(counter);
                e.mem.set_u32(world + offset, total);
            }
            if size != 0 {
                let commands = buffer.wrapping_add(e.mem.u32(buffer));
                typed_call!(FAMILY,0x00df_25f0, crate::havok::sdk::support_101_the_flags_are_merged_into_the_object_behind_the_body::the_records_run_until_one_of_another_type(e, lock_object, Ptr::new(commands), size));
            }
            typed_call!(
                FAMILY,
                0x00c9_1210,
                crate::havok::hkpworld_b::unlock_island_for_constraint_update(
                    e,
                    Ptr::new(lock_object),
                    world
                )
            );
        }
    } else {
        store_results(e, job, input);
    }
    profile_record(e, LABEL_ET);
}
const INPUT_PAIR_INFO: u32 = 0x60;
const INPUT_VALUE: u32 = 0x14;
const LABEL_ET: u32 = 0x010d_3e28;
const LABEL_ET_TOI: u32 = 0x010d_3e14;
const LABEL_TT: u32 = 0x010c_c54c;
const LABEL_TT_TOI: u32 = 0x010c_d440;
const STOP_FLAG: u32 = 0x0126_9200;
fn chunk_bytes(e: &Engine, world: u32, chunk: u32) -> u32 {
    if chunk == e.mem.u32(world + 0x60) {
        e.mem.u32(world + 0x58)
    } else {
        0x200
    }
}
fn process_entry(e: &mut Engine, owner: u32, input: u32, entry: u32, early: bool) {
    let read = |e: &Engine| {
        (
            e.mem.u32(entry + 0x10),
            e.mem.u32(entry + 0x14),
            e.mem.u32(owner + 0x110),
        )
    };
    let early_words = early.then(|| read(e));
    e.mem
        .set_u32(input + INPUT_MIN_TOI, x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
    e.mem
        .set_u32(input + INPUT_OUTPUT_CURSOR, input + INPUT_OUTPUT_BUFFER);
    e.mem.set_u32(input + INPUT_CLEARED_WORD, 0);
    let agent = e.mem.u32(entry + 8);
    typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(input), Ptr::new(input + INPUT_OUTPUT_CURSOR)); words entry,input,input + INPUT_OUTPUT_CURSOR,agent);
    let (first, second, world) = early_words.unwrap_or_else(|| read(e));
    if e.mem.u32(input + INPUT_OUTPUT_CURSOR) != input + INPUT_OUTPUT_BUFFER {
        let agent = e.mem.u32(entry + 8);
        e.vcall(
            agent,
            0x18,
            &args![first, second, input, input + INPUT_OUTPUT_CURSOR],
        );
    }
    let min_toi = f64::from(x87_quiet(e.mem.f32(input + INPUT_MIN_TOI)));
    if min_toi != e.global::<f64>(DOUBLE_MAX) {
        typed_call!(FAMILY,0x00d0_2e70, crate::havok::scene_ops::hkpmultithreadedsimulation::add_toi_event_with_critical_section_lock(e, Ptr::new(world), input + INPUT_OUTPUT_CURSOR, entry, world + 0x100));
    }
    let deferred = at(input, OWNER_AT);
    let buffer = at(input, BUFFER_AT);
    let lock_count = e.mem.i32(deferred + 0x18);
    if lock_count == 0 {
        e.mem.set_u32(deferred + 0x20, 0);
    } else {
        let slot = buffer
            .wrapping_add(e.mem.u32(buffer))
            .wrapping_add(e.mem.u32(buffer + 4));
        if lock_count > 0 {
            e.mem.set_u8(at(input, COMMAND_TAG_ADD_AT), 0);
            let tag = e.mem.u32(at(input, COMMAND_TAG_ADD_AT));
            e.mem.set_u32(slot, tag);
            let constraint = e.mem.u32(deferred + 0x1c);
            e.mem.set_u32(slot + 4, constraint);
            let request = e.mem.u32(deferred + 0x20);
            e.mem.set_u32(slot + 8, request);
            e.mem.set_u32(deferred + 0x20, 0);
        } else {
            e.mem.set_u8(at(input, COMMAND_TAG_REMOVE_AT), 1);
            let tag = e.mem.u32(at(input, COMMAND_TAG_REMOVE_AT));
            e.mem.set_u32(slot, tag);
            let constraint = e.mem.u32(deferred + 0x1c);
            e.mem.set_u32(slot + 4, constraint);
        }
        e.mem
            .set_u32(buffer + 4, e.mem.u32(buffer + 4).wrapping_add(0x10));
    }
    e.mem.set_u32(deferred + 0x18, 0);
}
fn store_results(e: &mut Engine, job: u32, input: u32) {
    let deferred = at(input, OWNER_AT);
    let buffer = at(input, BUFFER_AT);
    let index = i32::from(e.mem.u16(job + 0x24) as i16);
    let table = e.mem.u32(job + 0x20);
    let block = e
        .mem
        .u32(table.wrapping_add(0xc).wrapping_add((index * 4) as u32));
    for word in 0..4 {
        let counter = e.mem.u32(deferred + 8 + 4 * word);
        e.mem.set_u32(block + 4 * word, counter);
    }
    let size = e.mem.u32(buffer + 4);
    if size != 0 {
        let mut to = block
            .wrapping_add(0x10)
            .wrapping_add(e.mem.u32(block + 0x10));
        let mut from = buffer.wrapping_add(e.mem.u32(buffer));
        for _ in 0..(size as i32 >> 4).max(0) {
            for word in 0..4 {
                let value = e.mem.u32(from + 4 * word);
                e.mem.set_u32(to + 4 * word, value);
            }
            to = to.wrapping_add(0x10);
            from = from.wrapping_add(0x10);
        }
        e.mem.set_u32(block + 0x14, size);
    }
}
const COMMAND_TAG_ADD_AT: i32 = -0x14c;
const COMMAND_TAG_REMOVE_AT: i32 = -0x154;
const DOUBLE_MAX: u32 = 0x0104_e138;
const INPUT_CLEARED_WORD: u32 = 0x3100;
const INPUT_OUTPUT_BUFFER: u32 = 0x90;
const INPUT_OUTPUT_CURSOR: u32 = 0x80;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d93380
pub fn hk_cpu_agent_sector_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let input = frame.addr() + FRAME_INPUT;
        let owner = owner.addr();
        let job = job.addr();
        for word in 0..0x14 {
            let value = e.mem.u32(owner + 0x90 + 4 * word);
            e.mem.set_u32(input + 4 * word, value);
        }
        e.mem.set_u32(input + INPUT_SCRATCH, 0);
        typed_call!(FAMILY,0x00cf_a7d0, crate::havok::sdk::support_91_copies_the_listed_fields_and_nothing_else::copies_the_listed_fields_and_nothing_else(e, Ptr::new(input), Ptr::new(owner + 0x90)));
        for word in 0..4 {
            let value = e.mem.u32(job + 0x30 + 4 * word);
            e.mem.set_u32(input + INPUT_JOB_WORDS + 4 * word, value);
        }
        let deferred = at(input, OWNER_AT);
        e.mem.set_u16(deferred + 6, 1);
        e.mem.set_u32(deferred, DEFERRED_OWNER_VTABLE);
        typed_call!(FAMILY,0x00d9_3310, crate::havok::dispatch_ops::hkpcpuagentsectorjob::sets_the_three_words(e, Ptr::<()>::new(at(input, BUFFER_AT))))
            .cast::<()>();
        e.mem
            .set_u32(input + INPUT_MIN_TOI, x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
        e.mem.set_u32(input + INPUT_ZEROED_WORDS, 0);
        e.mem.set_u32(input + INPUT_ZEROED_WORDS + 4, 0);
        for offset in [8, 0xc, 0x10, 0x14, 0x18, 0x20] {
            e.mem.set_u32(deferred + offset, 0);
        }
        e.mem.set_u32(input + INPUT_OWNER, deferred);
        if e.mem.u8(job) == 0xd {
            narrow_phase_sectors(e, owner, job, input);
        } else {
            narrow_phase_list(e, owner, job, input);
        }
        let result = typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32));
        e.mem.set_u32(deferred, BASE_VTABLE);
        let scratch = e.mem.u32(input + INPUT_SCRATCH);
        if scratch != 0 {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![scratch, 0x200u32]);
        }
        result
    })
}
