use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAX_THREADS: u32 = 6;
const THREAD_COUNT: u32 = 0x130;
fn record(this: u32, index: u32) -> u32 {
    this.wrapping_add(RECORDS)
        .wrapping_add(index.wrapping_mul(RECORD_SIZE))
}
const RECORDS: u32 = 8;
const RECORD_SIZE: u32 = 0x30;
const PROCESSING: u32 = 0x13c;
const SHARED: u32 = 0x128;
fn create_thread(e: &mut Engine, this: u32, record: u32) -> u32 {
    let extra = e.mem.u32(this + 0x140);
    let stack_size = e.mem.u32(this + 0x144);
    e.call(
        THREAD_CREATE,
        &args![
            record + 8,
            WORKER_THREAD_FUNCTION,
            record,
            extra,
            stack_size
        ],
    )
    .u32()
}
fn processor_count(e: &mut Engine) -> i32 {
    e.with_stack(0x24, |e, info| {
        e.call(API_GET_SYSTEM_INFO, &args![info]);
        e.mem.i32(info.addr() + 0x14)
    })
}
const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
const THREAD_CREATE: u32 = 0x00d8_7940;
const WORKER_THREAD_FUNCTION: u32 = 0x00d2_cfb0;
// Typed from 00d2cf00
pub fn hk_cpu_job_thread_pool_destruct(e: &mut Engine, this: Ptr) {
    let pool = this.addr();
    e.mem.set_u32(pool, 0x010c_e774);
    typed_call!(
        FAMILY,
        0x00d2_ce90,
        crate::havok::dispatch_ops::hkcpujobthreadpool::hk_cpu_job_thread_pool_wait_for_completion(
            e, this
        )
    );
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(pool + THREAD_COUNT) {
        let r = record(pool, index);
        e.mem.set_u8(r + 0x20, 1);
        typed_call!(
            FAMILY,
            0x00d0_4390,
            crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_release(
                e,
                Ptr::new(r + 0x24),
                1u32
            )
        );
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(pool + THREAD_COUNT) {
        typed_call!(
            FAMILY,
            0x00d0_4380,
            crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(
                e,
                Ptr::new(pool + 0x12c)
            )
        );
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c9_0410,
        crate::havok::sdk::hkreferencedobject::set_lock_mode(e, 0u32)
    );
    typed_call!(
        FAMILY,
        0x00d0_4370,
        crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(
            e,
            Ptr::new(pool + 0x12c)
        )
    );
    for index in (0..MAX_THREADS).rev() {
        let r = record(pool, index);
        typed_call!(
            FAMILY,
            0x00d0_4370,
            crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(
                e,
                Ptr::new(r + 0x24)
            )
        );
        typed_call!(
            FAMILY,
            0x00d8_7a70,
            crate::havok::object_ops::hkwin32thread::hk_thread_dtor(e, Ptr::new(r + 8))
        );
    }
    e.mem.set_u32(pool, 0x0102_e388);
}

// Typed from 00d2d110
pub fn construct_starts_the_threads_with_ideal_processors_from_the_thread_number(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
) -> Ptr {
    let pool = this.addr();
    let info = info.addr();
    e.mem.set_u16(pool + 6, 1);
    e.mem.set_u32(pool, 0x010c_e774);
    for index in 0..MAX_THREADS {
        typed_call!(FAMILY,0x00d2_cda0, crate::havok::dispatch_ops::hkcpujobthreadpool::record_init_clears_the_record_but_not_the_clear_timer_byte(e, Ptr::<()>::new(record(pool, index))))
            .cast::<()>();
    }
    typed_call!(FAMILY,0x00d2_cd80, crate::havok::dispatch_ops::hkcpujobthreadpool::shared_semaphore_construct_uses_zero_and_six(e, Ptr::<()>::new(pool + SHARED)))
        .cast::<()>();
    e.mem.set_u8(pool + PROCESSING, 0);
    let value = e.mem.u32(info + 0x1c);
    e.mem.set_u32(pool + 0x140, value);
    let value = e.mem.u32(info + 8);
    e.mem.set_u32(pool + 0x144, value);
    let value = e.mem.u32(info + 4);
    e.mem.set_u32(pool + 0x134, value);
    let value = e.mem.u32(info + 0xc);
    e.mem.set_u32(pool + 0x138, value);
    let mut count = e.mem.i32(info);
    if count > MAX_THREADS as i32 {
        count = 5;
    }
    e.mem.set_u32(pool + THREAD_COUNT, count as u32);
    let processors = processor_count(e);
    let mut offset = 0u32;
    let mut index = 0u32;
    while (index as i32) < count {
        let r = record(pool, index);
        e.mem.set_u32(r, pool + SHARED);
        e.mem.set_u32(r + 0x18, index + 1);
        e.mem.set_u32(r + 0x28, 0);
        e.mem.set_u32(r + 0x2c, 0);
        e.mem.set_u8(r + 0x20, 0);
        e.mem.set_u8(r + 0x21, 0);
        let ideal = if e.mem.i32(info + 0x14) > 0 {
            let array = e.mem.u32(info + 0x10);
            e.mem.u32(array.wrapping_add(offset))
        } else {
            // A processor count of 0 divides by zero (#DE) in the exe.
            ((index as i32 + 1) % processors) as u32
        };
        e.mem.set_u32(r + 0x1c, ideal);
        create_thread(e, pool, r);
        offset = offset.wrapping_add(4);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c9_0410,
        crate::havok::sdk::hkreferencedobject::set_lock_mode(e, 1u32)
    );
    this
}
