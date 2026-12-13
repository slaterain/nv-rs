use engine_core::prelude::*;
const WARP_TIME: u32 = 0x00da_35f0;
// Typed from 00d32b40
pub fn warp_active_agent_time(
    e: &mut Engine,
    _unused_0: u32,
    entry: Ptr,
    time_1: u32,
    time_2: u32,
    word_5: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 != 0 {
        return entry.addr();
    }
    let first = x87_quiet_bits(time_1);
    let second = x87_quiet_bits(time_2);
    e.call(
        WARP_TIME,
        &args![entry.addr() + 0x10, first, second, word_5],
    )
    .u32()
}
