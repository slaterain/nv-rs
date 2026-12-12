use engine_core::prelude::*;

// Typed from 00d04550
pub fn jumps_to_hook_a_of_the_jobs_type(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    job: Ptr,
    word: u32,
) -> u32 {
    let job_type = u32::from(e.mem.u8(job.addr().wrapping_add(1)));
    let hook = e
        .mem
        .u32(this.addr().wrapping_add(job_type << 4).wrapping_add(0xf8));
    e.call(hook, &args![this, data, job, word]).u32()
}

// Typed from 00d04570
pub fn jumps_to_hook_b_of_the_jobs_type(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    job: Ptr,
    word: u32,
) -> u32 {
    let job_type = u32::from(e.mem.u8(job.addr().wrapping_add(1)));
    let hook = e
        .mem
        .u32(this.addr().wrapping_add(job_type << 4).wrapping_add(0xfc));
    e.call(hook, &args![this, data, job, word]).u32()
}
