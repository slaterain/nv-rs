use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df6850
pub fn walks_the_entries_and_accumulates(e: &mut Engine, owner: u32, job: u32) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_b904);
    let count = e.mem.i32(job + 0x30);
    let mut entry = e.mem.u32(job + 0x2c);
    if count > 0 {
        e.with_stack(4, |e, cell| {
            let cell = cell.addr();
            for _ in 0..count {
                let kept = e.mem.u32(entry + 0x24);
                let mut budget = e.mem.u32(entry + 0x20);
                e.mem.set_u32(entry + 0x28, 0);
                e.mem.set_u32(cell, kept);
                let first = e.mem.u32(job + 0x20);
                if first != 0 {
                    let used = typed_call!(FAMILY,0x00d1_d540, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_float16_into_buffer_wrapper(e, Ptr::new(first), Ptr::new(entry), Ptr::new(cell), budget as i32));
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                    budget = budget.wrapping_sub(used);
                }
                let second = e.mem.u32(job + 0x24);
                if second != 0 {
                    let used = typed_call!(FAMILY,0x00d1_d4d0, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_into_buffer_wrapper(e, Ptr::new(second), Ptr::new(entry), Ptr::new(cell), budget as i32));
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                    budget = budget.wrapping_sub(used);
                }
                let third = e.mem.u32(job + 0x28);
                if third != 0 {
                    let used = typed_call!(FAMILY,0x00d1_b930, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::queries_into_the_cursor(e, third, entry, cell, budget));
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                }
                entry = entry.wrapping_add(0x30);
            }
        });
    }
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(owner), job, Ptr::new(job), 0u32))
}

// Typed from 00df6950
pub fn calls_the_helper_for_each_pointer_of_each_entry(
    e: &mut Engine,
    owner: u32,
    job: u32,
) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_b918);
    let count = e.mem.i32(job + 0x28);
    let mut entry = e.mem.u32(job + 0x24);
    if count > 0 {
        e.with_stack(4, |e, cell| {
            let cell = cell.addr();
            for _ in 0..count {
                let kept = e.mem.u32(entry + 0x24);
                let mut budget = e.mem.u32(entry + 0x20);
                e.mem.set_u32(entry + 0x28, 0);
                e.mem.set_u32(cell, kept);
                if e.mem.i32(job + 0x2c) > 0 {
                    let mut index = 0u32;
                    loop {
                        let pointer = e.mem.u32(job + 0x30 + 4 * index);
                        if pointer != 0 {
                            let used = typed_call!(FAMILY,0x00d1_b930, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::queries_into_the_cursor(e, pointer, entry, cell, budget));
                            let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                            e.mem.set_u32(entry + 0x28, total);
                            budget = budget.wrapping_sub(used);
                        }
                        index += 1;
                        if (index as i32) >= e.mem.i32(job + 0x2c) {
                            break;
                        }
                    }
                }
                entry = entry.wrapping_add(0x30);
            }
        });
    }
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(owner), job, Ptr::new(job), 0u32))
}
