use engine_core::prelude::*;

const GET_SYSTEM_TIME_AS_FILE_TIME_SLOT: u32 = 0x00fd_f184;
const GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x0301_0300;
const FILE_TIME_TICKS_PER_SECOND: u64 = 10_000_000;
const FILE_TIME_OF_1970: u64 = 116_444_736_000_000_000;
#[allow(dead_code)]
pub const FLS_GETTER: u32 = 0x0e7f_0000;

/// The CRT finds `block` through the FLS getter stored in its TLS slot. A null block also
/// makes allocation fail, so `__getptd_noexit` returns no data.
#[allow(dead_code)]
pub fn thread_data(e: &mut Engine, block: u32) {
    const THREAD_GLOBALS: u32 = 0x011c_1000;
    const PAGE_SIZE: u32 = 0x1000;
    const GET_LAST_ERROR: u32 = 0x00fd_f094;
    const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CALLOC_CRT: u32 = 0x00ed_0d24;
    e.map(THREAD_GLOBALS, PAGE_SIZE);
    e.register(GET_LAST_ERROR, |_, _| 0u32.into_ret());
    e.register(SET_LAST_ERROR, |_, _| 0u32.into_ret());
    e.register(TLS_GET_VALUE, |_, _| FLS_GETTER.into_ret());
    e.register_double(FLS_GETTER, move |_, _| block.into_ret());
    if block == 0 {
        e.register(CALLOC_CRT, |_, _| 0u32.into_ret());
    }
}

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
