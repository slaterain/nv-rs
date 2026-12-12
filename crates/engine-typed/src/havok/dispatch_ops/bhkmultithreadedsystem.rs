use super::layouts::BhkMultithreadedSystem;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALLOCATOR_FREE_SIZED: u32 = 0x08;
const JOB_QUEUE_CLEANUP: u32 = 0x00d0_55c0;
const JOB_THREAD_POOL_CLEANUP: u32 = 0x00c9_05b0;
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn havok_allocator(e: &mut Engine) -> u32 {
    let holder = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(holder + 0x10)
}
const ALLOCATOR_FREE_ARRAY: u32 = 0x10;
fn free_word_array(e: &mut Engine, allocator: u32, storage: u32, capacity_word: i32) {
    if capacity_word >= 0 {
        let size = ((capacity_word as u32) & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, ALLOCATOR_FREE_ARRAY, &args![storage, size]);
    }
}
// Typed from 00cbf2f0
pub fn teardown_frees_queue_and_pool_only_when_owned(
    e: &mut Engine,
    this: Ptr<BhkMultithreadedSystem>,
) {
    let context = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(context);
    e.mem.set_u32(context, THREAD_CONTEXT_VALUE);
    if e.get(this, BhkMultithreadedSystem::uiMTResourceOwner) != 0 {
        let queue = e.get(this, BhkMultithreadedSystem::pJobQueue);
        if !queue.is_null() {
            e.call(JOB_QUEUE_CLEANUP, &args![queue]);
            let allocator = havok_allocator(e);
            e.vcall(allocator, ALLOCATOR_FREE_SIZED, &args![queue, 0x1c0u32]);
        }
        let pool = e.get(this, BhkMultithreadedSystem::pJobThreadPool);
        e.set(this, BhkMultithreadedSystem::pJobQueue, Ptr::NULL);
        if !pool.is_null() {
            e.call(JOB_THREAD_POOL_CLEANUP, &args![pool]);
        }
        e.set(this, BhkMultithreadedSystem::pJobThreadPool, Ptr::NULL);
    }
    e.set(this, BhkMultithreadedSystem::uiMTResourceOwner, 0);
    e.mem.set_u32(context, previous);
}

// Typed from 00cbf490
pub fn array_of_arrays_frees_unflagged_storage_and_resets(e: &mut Engine, this: Ptr) {
    let allocator = havok_allocator(e);
    let data = e.mem.u32(this.addr() + 0xc);
    let count = e.mem.i32(this.addr() + 0x10);
    let mut element = data;
    for _ in 0..count.max(0) {
        let element_allocator = havok_allocator(e);
        let capacity = e.mem.i32(element + 8);
        e.mem.set_u32(element + 4, 0);
        let storage = e.mem.u32(element);
        free_word_array(e, element_allocator, storage, capacity);
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + 8, 0x8000_0000);
        element = element.wrapping_add(0xc);
    }
    let capacity = e.mem.i32(this.addr() + 0x14);
    e.mem.set_u32(this.addr() + 0x10, 0);
    if capacity >= 0 {
        let size = ((capacity as u32) & 0x3fff_ffff).wrapping_mul(12);
        e.vcall(allocator, ALLOCATOR_FREE_ARRAY, &args![data, size]);
    }
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x14, 0x8000_0000);
}
