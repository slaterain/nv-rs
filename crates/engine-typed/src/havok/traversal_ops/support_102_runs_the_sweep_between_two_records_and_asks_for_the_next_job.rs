use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df79d0
pub fn runs_the_sweep_between_two_records_and_asks_for_the_next_job(
    e: &mut Engine,
    queue: Ptr,
    job: Ptr,
) -> u32 {
    let at = job.addr();
    crate::havok::hkpworld_k::profile_record(e, 0x010d_ba08);
    let first = e.mem.u32(at.wrapping_add(0x18));
    let second = e.mem.u32(at.wrapping_add(0x34));
    let count = e.mem.u32(at.wrapping_add(0x38));
    typed_call!(FAMILY,0x00df_7760, crate::havok::scene_ops::support_102_the_handler_gets_the_records_and_both_result_sets_are_copied::the_handler_gets_the_records_and_both_result_sets_are_copied(e, job, Ptr::new(first), Ptr::new(second), count as i32));
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, queue, job.addr(), job, 0u32))
}

// Typed from 00df7c00
pub fn with_a_selector_calls_with_twelve_words(e: &mut Engine, queue: Ptr, job: Ptr) -> u32 {
    let at = job.addr();
    let word = |e: &Engine, offset: u32| e.mem.u32(at.wrapping_add(offset));
    crate::havok::hkpworld_k::profile_record(e, 0x010d_ba24);
    let selector = word(e, 0x20);
    let third_float = x87_quiet_bits(word(e, 0x3c));
    e.mem.set_u32(at.wrapping_add(0x48), 0);
    e.mem.set_u32(at.wrapping_add(0x50), 0);
    let second_float = x87_quiet_bits(word(e, 0x38));
    if selector != 0 {
        let words = [
            selector,
            word(e, 0x28),
            word(e, 0x2c),
            word(e, 0x30),
            word(e, 0x34),
            second_float,
            third_float,
            word(e, 0x40),
            word(e, 0x44),
            at.wrapping_add(0x48),
            word(e, 0x4c),
            at.wrapping_add(0x50),
        ];
        e.call(0x00e2_9cd0, &words);
    } else {
        let words = [
            word(e, 0x24),
            word(e, 0x2c),
            word(e, 0x30),
            word(e, 0x34),
            second_float,
            third_float,
            word(e, 0x40),
            word(e, 0x44),
            at.wrapping_add(0x48),
            word(e, 0x4c),
            at.wrapping_add(0x50),
        ];
        e.call(0x00e2_a010, &words);
    }
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, queue, job.addr(), job, 0u32))
}

// Typed from 00df7d60
pub fn stores_the_helpers_first_output_where_the_job_says(
    e: &mut Engine,
    queue: Ptr,
    job: Ptr,
) -> u32 {
    let at = job.addr();
    crate::havok::hkpworld_k::profile_record(e, 0x010d_ba3c);
    e.with_stack(0x10, |e, block| {
        let block = block.addr();
        let first = e.mem.u32(at.wrapping_add(0x38));
        let second = e.mem.u32(at.wrapping_add(0x3c));
        e.mem.set_u32(block.wrapping_add(8), first);
        e.mem.set_u32(block.wrapping_add(0xc), second);
        e.mem.set_u32(block, 0);
        let words = [
            block.wrapping_add(8),
            e.mem.u32(at.wrapping_add(0x24)),
            e.mem.u32(at.wrapping_add(0x28)),
            e.mem.u32(at.wrapping_add(0x30)),
            e.mem.u32(at.wrapping_add(0x20)),
            e.mem.u32(at.wrapping_add(0x34)),
            block,
        ];
        e.call(0x00d9_d880, &words);
        let target = e.mem.u32(at.wrapping_add(0x2c));
        let result = e.mem.u32(block);
        e.mem.set_u32(target, result);
    });
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, queue, job.addr(), job, 0u32))
}
