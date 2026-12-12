use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_TT_SPLIT_ISLE: u32 = 0x010d_3e78;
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
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d94340
pub fn hk_cpu_split_simulation_island_job(
    e: &mut Engine,
    _owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    profile_record(e, LABEL_TT_SPLIT_ISLE);
    let job = job.addr();
    let first = e.mem.u32(job + 0x14);
    let island = e.mem.u32(job + 0x18);
    typed_call!(FAMILY,0x00d9_42f0, crate::havok::object_ops::support_96_the_island_flags_are_masked_and_the_split_gets_an_empty_array::the_island_flags_are_masked_and_the_split_gets_an_empty_array(e, first, island.wrapping_add(0x5c)));
    profile_record(e, PROFILE_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
