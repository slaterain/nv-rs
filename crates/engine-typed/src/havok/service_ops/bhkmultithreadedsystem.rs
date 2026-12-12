use super::layouts::BhkMultithreadedSystem;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SETTING_DESTRUCTOR: u32 = 0x0044_f4f0;
const ALLOCATOR_ALLOCATE: u32 = 0x04;
const JOB_QUEUE_INSTALL: u32 = 0x00d2_cca0;
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn free_word_array(e: &mut Engine, allocator: u32, storage: u32, capacity_word: i32) {
    if capacity_word >= 0 {
        let size = ((capacity_word as u32) & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, ALLOCATOR_FREE_ARRAY, &args![storage, size]);
    }
}
fn havok_allocator(e: &mut Engine) -> u32 {
    let holder = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(holder + 0x10)
}
const ALLOCATOR_FREE_ARRAY: u32 = 0x10;
// Typed from 00cbf430
pub fn destructor_releases_then_runs_the_base_destructor(
    e: &mut Engine,
    this: Ptr<BhkMultithreadedSystem>,
) {
    typed_call!(FAMILY,0x00cb_f2f0, crate::havok::dispatch_ops::bhkmultithreadedsystem::teardown_frees_queue_and_pool_only_when_owned(e, this.cast()));
    e.call(SETTING_DESTRUCTOR, &args![this]);
}

// Typed from 00cbf540
pub fn bhk_multithreaded_system_init_mt_system(
    e: &mut Engine,
    this: Ptr<BhkMultithreadedSystem>,
    thread_id: Ptr,
    _unused_1: u32,
) {
    let context = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(context);
    e.mem.set_u32(context, THREAD_CONTEXT_VALUE);
    typed_call!(FAMILY,0x00cb_f2f0, crate::havok::dispatch_ops::bhkmultithreadedsystem::teardown_frees_queue_and_pool_only_when_owned(e, this.cast()));
    let owner = e.mem.u32(thread_id.addr());
    e.set(this, BhkMultithreadedSystem::uiMTResourceOwner, owner);

    // The pool's creation info: 0x20 bytes, first word the setting's value;
    // its `hkArray` of words is at +0x10 (data), +0x14 (size), +0x18 (capacity word).
    // The exe's frame (exception record, `SUB ESP,0x40`, three pushes and the cookie): 0x5c
    // bytes, the pool info at +0x30 (00cbf5a0) and the queue info at +0x14 (00cbf5ea).
    e.with_stack(0x5c, |e, frame| {
        let frame = frame.addr();
        let pool_info = frame + 0x30;
        typed_call!(FAMILY,0x00d2_d380, crate::havok::scalar::hk_cpu_job_thread_pool_cinfo_construct(e, Ptr::new(pool_info)));
        let num_threads = e.get(this, BhkMultithreadedSystem::iNumThreadsValue);
        e.mem.set_u32(pool_info, num_threads);

        let allocator = havok_allocator(e);
        let pool = e
            .vcall(allocator, ALLOCATOR_ALLOCATE, &args![0x148u32])
            .u32();
        e.mem.set_u16(pool + 4, 0x148);
        let pool = typed_call!(FAMILY,0x00d2_d110, crate::havok::service_ops::hkcpujobthreadpool::construct_starts_the_threads_with_ideal_processors_from_the_thread_number(e, Ptr::new(pool), Ptr::new(pool_info))).addr();
        e.set(this, BhkMultithreadedSystem::pJobThreadPool, Ptr::new(pool));

        // The queue's creation info: 0x1c bytes, capacity field (+0x18) 10; its
        // `hkArray` of 12-byte elements is at +0xc.
        let queue_info = frame + 0x14;
        typed_call!(FAMILY,0x00d0_5450, crate::havok::dispatch_ops::hkjobqueue::sets_up_the_default_hardware_set_up(e, Ptr::new(queue_info)));
        e.mem.set_u32(queue_info + 0x18, 0xa);

        let allocator = havok_allocator(e);
        let queue = e
            .vcall(allocator, ALLOCATOR_ALLOCATE, &args![0x1c0u32])
            .u32();
        let queue = if queue != 0 {
            typed_call!(FAMILY,0x00d0_5490, crate::havok::service_ops::hkjobqueue::hk_job_queue_hk_job_queue(e, Ptr::new(queue), Ptr::new(queue_info))).addr()
        } else {
            0
        };
        e.set(this, BhkMultithreadedSystem::pJobQueue, Ptr::new(queue));
        e.call(JOB_QUEUE_INSTALL, &args![queue]);

        typed_call!(FAMILY,0x00cb_f490, crate::havok::dispatch_ops::bhkmultithreadedsystem::array_of_arrays_frees_unflagged_storage_and_resets(e, Ptr::new(queue_info)));

        // The pool info's word array is released without being reset.
        let allocator = havok_allocator(e);
        let storage = e.mem.u32(pool_info + 0x10);
        let capacity = e.mem.i32(pool_info + 0x18);
        e.mem.set_u32(pool_info + 0x14, 0);
        free_word_array(e, allocator, storage, capacity);
    });
    e.mem.set_u32(context, previous);
}
