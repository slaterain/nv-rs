use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const THREAD_CONSTRUCT: u32 = 0x00d8_7910;
const THREAD_CLOSE: u32 = 0x00d8_7920;
const THREAD_COUNT: u32 = 0x130;
fn record(this: u32, index: u32) -> u32 {
    this.wrapping_add(RECORDS)
        .wrapping_add(index.wrapping_mul(RECORD_SIZE))
}
const RECORDS: u32 = 8;
const RECORD_SIZE: u32 = 0x30;
const PROCESSING: u32 = 0x13c;
// Typed from 00d2cd80
pub fn shared_semaphore_construct_uses_zero_and_six(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d0_4350,
        crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(
            e,
            Ptr::new(this.addr() + 4),
            0u32,
            6u32
        )
    );
    this
}

// Typed from 00d2cda0
pub fn record_init_clears_the_record_but_not_the_clear_timer_byte(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    let r = this.addr();
    e.call(THREAD_CONSTRUCT, &args![r + 8]);
    typed_call!(
        FAMILY,
        0x00d0_4350,
        crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(
            e,
            Ptr::new(r + 0x24),
            0u32,
            1u32
        )
    );
    e.mem.set_u32(r + 0x28, 0);
    e.mem.set_u32(r + 0x2c, 0);
    e.mem.set_u8(r + 0x20, 0);
    e.mem.set_u32(r + 0x18, 0xffff_ffff);
    e.mem.set_u32(r, 0);
    this
}

// Typed from 00d2ce50
pub fn stop_last_thread_signals_waits_and_closes_it(e: &mut Engine, this: Ptr) -> u32 {
    let pool = this.addr();
    let count = e.mem.u32(pool + THREAD_COUNT).wrapping_sub(1);
    e.mem.set_u32(pool + THREAD_COUNT, count);
    let r = record(pool, count);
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
    typed_call!(
        FAMILY,
        0x00d0_4380,
        crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(
            e,
            Ptr::new(pool + 0x12c)
        )
    );
    e.call(THREAD_CLOSE, &args![r + 8]).u32()
}

// Typed from 00d2ce90
pub fn hk_cpu_job_thread_pool_wait_for_completion(e: &mut Engine, this: Ptr) {
    let pool = this.addr();
    if e.mem.u8(pool + PROCESSING) != 0 {
        if e.mem.i32(pool + THREAD_COUNT) > 0 {
            let mut waited = 0;
            loop {
                typed_call!(
                    FAMILY,
                    0x00d0_4380,
                    crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(
                        e,
                        Ptr::new(pool + 0x12c)
                    )
                );
                waited += 1;
                if waited >= e.mem.i32(pool + THREAD_COUNT) {
                    break;
                }
            }
        }
        e.mem.set_u8(pool + PROCESSING, 0);
    }
}
