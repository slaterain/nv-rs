use engine_core::prelude::*;
const SYSTEM_CLOCK: u32 = 0x0126_9cc0;
// Typed from 00d60580
pub fn hk_stopwatch_get_ticks_per_second(e: &mut Engine) -> u64 {
    let clock = e.mem.u32(SYSTEM_CLOCK);
    e.vcall(clock, 0x10, &args![]).u64()
}
