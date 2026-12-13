use engine_core::prelude::*;
// Typed from 00dd8e00
pub fn hk_windows_system_clock_get_tick_counter(e: &mut Engine, _this: Ptr) -> u64 {
    if e.repeatable {
        e.clock_now_us().wrapping_mul(1000)
    } else {
        engine_core::thread_cpu::read_time_stamp_counter()
    }
}
