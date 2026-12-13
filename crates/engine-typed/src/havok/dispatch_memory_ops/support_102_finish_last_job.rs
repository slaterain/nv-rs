use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df7a90
pub fn finish_last_job(e: &mut Engine, _unused_1: u32, _unused_2: u32, job: Ptr) -> u32 {
    let kind = e.mem.u8(job.addr());
    let counter = e.mem.u32(job.addr().wrapping_add(0x14));
    if kind <= 5 {
        let left = e.mem.u32(counter).wrapping_sub(1);
        e.mem.set_u32(counter, left);
        if left == 0 {
            typed_call!(FAMILY,0x00df_7a60, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore::the_completion_adds_one_and_releases_the_semaphore(e, job));
        }
    }
    1
}
