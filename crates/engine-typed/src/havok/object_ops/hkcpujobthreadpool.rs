use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESSING: u32 = 0x13c;
const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;
const SHARED: u32 = 0x128;
const THREAD_COUNT: u32 = 0x130;
fn record(this: u32, index: u32) -> u32 {
    this.wrapping_add(RECORDS)
        .wrapping_add(index.wrapping_mul(RECORD_SIZE))
}
const RECORDS: u32 = 8;
const RECORD_SIZE: u32 = 0x30;
const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;
const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;
const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;
const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;
const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;
const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;
const MONITOR_RESIZE: u32 = 0x00cb_0e50;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;
fn monitor_stream(e: &mut Engine) -> u32 {
    let index = e.global::<u32>(MONITOR_TLS_INDEX);
    e.call(API_TLS_GET_VALUE, &args![index]).u32()
}
const API_TLS_GET_VALUE: u32 = 0x00fd_f044;
const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
// Typed from 00d2cde0
pub fn hk_cpu_job_thread_pool_process_all_jobs(
    e: &mut Engine,
    this: Ptr,
    job_queue: u32,
    _unused_1: u32,
) {
    let pool = this.addr();
    e.mem.set_u32(pool + SHARED, job_queue);
    e.mem.set_u8(pool + PROCESSING, 1);
    let mut index = e.mem.i32(pool + THREAD_COUNT).wrapping_sub(1);
    while index >= 0 {
        e.call(
            SEMAPHORE_RELEASE,
            &args![record(pool, index as u32) + 0x24, 1u32],
        );
        index -= 1;
    }
}

// Typed from 00d2ce30
pub fn hk_cpu_job_thread_pool_is_processing(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + PROCESSING) != 0
}

// Typed from 00d2ce40
pub fn hk_cpu_job_thread_pool_get_num_threads(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + THREAD_COUNT)
}

// Typed from 00d2ced0
pub fn hk_cpu_job_thread_pool_clear_timer_data(e: &mut Engine, this: Ptr) {
    let pool = this.addr();
    if e.mem.i32(pool + THREAD_COUNT) > 0 {
        let mut index = 0u32;
        loop {
            let r = record(pool, index);
            let begin = e.mem.u32(r + 0x28);
            e.mem.set_u32(r + 0x2c, begin);
            e.mem.set_u8(r + 0x21, 1);
            index += 1;
            if index as i32 >= e.mem.i32(pool + THREAD_COUNT) {
                break;
            }
        }
    }
}

// Typed from 00d2cfb0
pub fn hk_worker_thread_func(e: &mut Engine, thread: Ptr) -> u32 {
    let r = thread.addr();
    let shared = e.mem.u32(r);
    let number = e.mem.u32(r + 0x18);
    let number_index = e.global::<u32>(THREAD_NUMBER_TLS_INDEX);
    e.call(API_TLS_SET_VALUE, &args![number_index, number]);
    let ideal_processor = e.mem.u32(r + 0x1c);
    let current_thread = e.call(API_GET_CURRENT_THREAD, &args![]).u32();
    e.call(
        API_SET_THREAD_IDEAL_PROCESSOR,
        &args![current_thread, ideal_processor],
    );
    e.with_stack(0x20, |e, router| {
        let router = router.addr();
        typed_call!(
            FAMILY,
            0x00c8_5770,
            crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(
                e,
                Ptr::new(router)
            )
        );
        let memory_system = typed_call!(
            FAMILY,
            0x00cb_bfc0,
            crate::havok::sdk::hkmemorysystem::hk_memory_system_get_instance(e)
        );
        e.vcall(memory_system, 0xc, &args![router, 0x010c_e79cu32, 3u32]);
        e.call(MEMORY_INIT_THREAD, &args![router]);
        if e.mem.i32(shared + 0x10) > 0 {
            let stream = monitor_stream(e);
            let size = e.mem.u32(shared + 0x10);
            e.call(MONITOR_RESIZE, &args![stream, size]);
        }
        let stream = monitor_stream(e);
        let begin = e.mem.u32(stream);
        e.mem.set_u32(r + 0x28, begin);
        let stream = monitor_stream(e);
        let current = e.mem.u32(stream + 4);
        e.mem.set_u32(r + 0x2c, current);
        e.call(SEMAPHORE_ACQUIRE, &args![r + 0x24]);
        while e.mem.u8(r + 0x20) == 0 {
            if e.mem.u8(r + 0x21) != 0 {
                let stream = monitor_stream(e);
                typed_call!(
                    FAMILY,
                    0x00cb_0da0,
                    crate::havok::scalar::hk_monitor_stream_reset(e, Ptr::new(stream))
                );
                let stream = monitor_stream(e);
                let current = e.mem.u32(stream + 4);
                e.mem.set_u32(r + 0x2c, current);
                e.mem.set_u8(r + 0x21, 0);
            }
            let queue = e.mem.u32(shared);
            e.call(JOB_QUEUE_PROCESS, &args![queue]);
            let stream = monitor_stream(e);
            let current = e.mem.u32(stream + 4);
            e.mem.set_u32(r + 0x2c, current);
            e.call(SEMAPHORE_RELEASE, &args![shared + 4, 1u32]);
            e.call(SEMAPHORE_ACQUIRE, &args![r + 0x24]);
        }
        e.call(MEMORY_QUIT_THREAD, &args![]);
        let memory_system = typed_call!(
            FAMILY,
            0x00cb_bfc0,
            crate::havok::sdk::hkmemorysystem::hk_memory_system_get_instance(e)
        );
        e.vcall(memory_system, 0x10, &args![router, 3u32]);
    });
    e.call(SEMAPHORE_RELEASE, &args![shared + 4, 1u32]);
    0
}

// Typed from 00d2d2c0
pub fn hk_cpu_job_thread_pool_append_timer_data(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
    allocator: u32,
) {
    let pool = this.addr();
    let array = array.addr();
    if e.mem.i32(pool + THREAD_COUNT) > 0 {
        let mut index = 0u32;
        loop {
            if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        8u32 as i32
                    )
                );
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            let element = data.wrapping_add(size.wrapping_mul(8));
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            let r = record(pool, index);
            let begin = e.mem.u32(r + 0x28);
            e.mem.set_u32(element, begin);
            let current = e.mem.u32(r + 0x2c);
            e.mem.set_u32(element + 4, current);
            index += 1;
            if index as i32 >= e.mem.i32(pool + THREAD_COUNT) {
                break;
            }
        }
    }
}
