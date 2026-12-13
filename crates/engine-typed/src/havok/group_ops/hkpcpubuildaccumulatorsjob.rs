use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_ST_BUILD_ACCUMULATORS: u32 = 0x010d_3ef4;
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_JOB_END: u32 = 0x0107_6f38;
const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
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
// Typed from 00d94df0
pub fn hk_cpu_build_accumulators_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_BUILD_ACCUMULATORS);
    let job = job.addr();
    let index = u32::from(e.mem.u16(job + 0x24));
    let set = e.mem.u32(job + 0x18);
    let accumulators = (index + 1)
        .wrapping_shl(7)
        .wrapping_add(e.mem.u32(set + 0x30));
    let motions = e.mem.u32(job + 0x20).wrapping_add(index.wrapping_mul(4));
    let count = u32::from(e.mem.u16(job + 0x26));
    typed_call!(
        FAMILY,
        0x00d2_9830,
        crate::havok::motion::apply_forces_and_build_accumulators(
            e,
            Ptr::new(owner.addr().wrapping_add(0xe0)),
            Ptr::new(motions),
            count as i32,
            0xe0u32,
            Ptr::new(accumulators)
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
