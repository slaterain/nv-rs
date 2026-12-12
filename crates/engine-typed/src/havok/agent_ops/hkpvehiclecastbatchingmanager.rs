use super::layouts::HkpVehicleCastBatchingManager;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_STEP: u32 = 0x010e_be9c;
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
// Typed from 00e42960
pub fn step_vehicles_synchronously(
    e: &mut Engine,
    this: Ptr<HkpVehicleCastBatchingManager>,
    world: Ptr,
    thread_pool: Ptr,
    job_queue: Ptr,
    fourth: u32,
) {
    profile_record(e, LABEL_STEP);
    e.vcall(this.addr(), 0x1c, &args![]);
    let needed = e.vcall(this.addr(), 0x20, &args![fourth]).u32();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let scratch = e.mem.u32(router);
    let taken = needed.wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, taken.wrapping_add(scratch));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let semaphore = typed_call!(
        FAMILY,
        0x00c8_5620,
        crate::havok::sdk::hkmemoryrouter::hk_memory_router_aligned_alloc(
            e, allocator, 4u32, 0x80u32
        )
    );
    if semaphore != 0 {
        typed_call!(
            FAMILY,
            0x00d0_4350,
            crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(
                e,
                Ptr::new(semaphore),
                0u32,
                0x3e8u32
            )
        );
    }
    let flag = typed_call!(
        FAMILY,
        0x00e4_2940,
        crate::havok::scalar::simulation_mask(e, world)
    );
    e.vcall(
        this.addr(),
        0x24,
        &args![world, flag, fourth, job_queue, semaphore, scratch],
    );
    typed_call!(
        FAMILY,
        0x00c9_11a0,
        crate::havok::hkpworld_a::nothing_11a0(e, world)
    );
    e.vcall(thread_pool.addr(), 0xc, &args![job_queue, 0xbu32]);
    typed_call!(
        FAMILY,
        0x00d0_51b0,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_process_all_jobs(e, job_queue)
    );
    e.vcall(thread_pool.addr(), 0x10, &args![]);
    typed_call!(
        FAMILY,
        0x00d0_4380,
        crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(e, Ptr::new(semaphore))
    );
    typed_call!(
        FAMILY,
        0x00c9_11b0,
        crate::havok::hkpworld_d::unlock_read_only(e, world)
    );
    typed_call!(
        FAMILY,
        0x00d0_4370,
        crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(
            e,
            Ptr::new(semaphore)
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_5660,
        crate::havok::state_ops::hkmemoryrouter::hk_memory_router_aligned_free(
            e, allocator, semaphore
        )
    );
    e.vcall(
        this.addr(),
        0x28,
        &args![world.addr() + 0x1d0, fourth, scratch],
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, scratch);
    profile_record(e, LABEL_END);
}
