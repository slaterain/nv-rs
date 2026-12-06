use engine_core::prelude::*;

const GET_SYSTEM_TIME_AS_FILE_TIME_SLOT: u32 = 0x00fd_f184;
const GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x0301_0300;
const FILE_TIME_TICKS_PER_SECOND: u64 = 10_000_000;
const FILE_TIME_OF_1970: u64 = 116_444_736_000_000_000;

/// The clock reaches SpeedTree through the CRT's Windows import.
pub fn install_clock(e: &mut Engine, unix_seconds: fn(&Engine) -> u32) {
    e.map(0x00fd_f000, 0x1000);
    e.mem.set_u32(
        GET_SYSTEM_TIME_AS_FILE_TIME_SLOT,
        GET_SYSTEM_TIME_AS_FILE_TIME,
    );
    e.register_double(GET_SYSTEM_TIME_AS_FILE_TIME, move |e, a| {
        let ticks = u64::from(unix_seconds(e)) * FILE_TIME_TICKS_PER_SECOND + FILE_TIME_OF_1970;
        e.mem.set_u64(a[0], ticks);
        Ret::default()
    });
}
