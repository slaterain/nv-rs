use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAX_THREADS: u32 = 6;
const THREAD_COUNT: u32 = 0x130;
// Typed from 00d2d330
pub fn hk_cpu_job_thread_pool_set_num_threads(e: &mut Engine, this: Ptr, wanted: i32) {
    let pool = this.addr();
    let wanted = wanted.min(MAX_THREADS as i32);
    if e.mem.i32(pool + THREAD_COUNT) < wanted {
        loop {
            e.call(0x00d2_d240, &args![this]).u32();
            if e.mem.i32(pool + THREAD_COUNT) >= wanted {
                break;
            }
        }
    }
    if e.mem.i32(pool + THREAD_COUNT) > wanted {
        loop {
            typed_call!(FAMILY,0x00d2_ce50, crate::havok::dispatch_ops::hkcpujobthreadpool::stop_last_thread_signals_waits_and_closes_it(e, this));
            if e.mem.i32(pool + THREAD_COUNT) <= wanted {
                break;
            }
        }
    }
}
