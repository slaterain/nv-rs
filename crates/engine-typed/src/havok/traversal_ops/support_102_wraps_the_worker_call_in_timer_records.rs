use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df6f80
pub fn wraps_the_worker_call_in_timer_records(e: &mut Engine, owner: u32, job: u32) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_b978);
    let first = e.mem.u32(job + 0x18);
    let second = e.mem.u32(job + 0x28);
    let third = e.mem.u32(job + 0x2c);
    typed_call!(FAMILY,0x00df_6e00, crate::havok::scene_ops::support_102_the_handler_gets_the_two_records_and_the_results_are_copied::the_handler_gets_the_two_records_and_the_results_are_copied(e, Ptr::new(job), Ptr::new(first), Ptr::new(second), third as i32));
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(owner), job, Ptr::new(job), 0u32))
}
