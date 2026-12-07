//! The start-up of the runtime's heap, handle and stream tables, from the translation's
//! `units/crt/startup.rs` (batch core-012, LIBCMT of MSVC 2008): `_heap_init`, `_RTC_Initialize`
//! and `_ioinit`, which `mainCRTStartup` runs, and `__initstdio`, one of the C initializers `_cinit`
//! runs through `_initterm_e`.
//!
//! The KERNEL32 imports and `__calloc_crt` are called by address; `__crtInitCritSecAndSpinCount`
//! is this family's. The structured exception frame around `_ioinit`'s `GetStartupInfoA` is not
//! modelled, as in the translation.

use super::{lowio, signed, threads, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The KERNEL32 import slots: `HeapCreate` (options, initial size, maximum size),
/// `GetStartupInfoA` (the info), `GetStdHandle` (which), `GetFileType` (handle) and
/// `SetHandleCount` (count), stdcall.
const HEAP_CREATE: u32 = 0x00fd_f254;
const GET_STARTUP_INFO_A: u32 = 0x00fd_f190;
const GET_STD_HANDLE: u32 = 0x00fd_f1e0;
const GET_FILE_TYPE: u32 = 0x00fd_f200;
const SET_HANDLE_COUNT: u32 = 0x00fd_f1fc;
/// `__calloc_crt` (`00ed0d24`, cdecl: count, size).
const CALLOC_CRT: u32 = 0x00ed_0d24;
/// `_crtheap` (`012705bc`) and `__active_heap` (`01270948`).
const CRT_HEAP: u32 = 0x0127_05bc;
const ACTIVE_HEAP: u32 = 0x0127_0948;
/// `_RTC_Initialize`'s table (`0113ec34` to `0113ec34`: empty in this exe).
const RTC_START: u32 = 0x0113_ec34;
const RTC_END: u32 = 0x0113_ec34;
/// `__pioinfo` (`01270960`, the blocks of 32 `ioinfo` entries of 0x40 bytes) and `_nhandle`
/// (`0127094c`).
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
/// A block of `ioinfo` entries: 32 of 0x40 bytes.
const BLOCK_HANDLES: u32 = 0x20;
const ENTRY: u32 = 0x40;
const BLOCK_BYTES: u32 = 0x800;
/// The most handles a parent may pass.
const MAX_PASSED: i32 = 0x800;
/// The spin count each handle's critical section is set up with.
const SPIN: u32 = 0xfa0;
/// `_nstream` (`01271a80`), `__piob` (`01270a70`) and `_iob` (`011c1a08`, 20 streams of 0x20 bytes
/// to `011c1c88`).
const NSTREAM: u32 = 0x0127_1a80;
const PIOB: u32 = 0x0127_0a70;
const IOB: u32 = 0x011c_1a08;
const IOB_END: u32 = 0x011c_1c88;
const STREAM: u32 = 0x20;
/// The streams `_iob` holds, and the table's size when `_nstream` is 0.
const IOB_STREAMS: i32 = 0x14;
const DEFAULT_STREAMS: i32 = 0x200;
/// No handle (`INVALID_HANDLE_VALUE`) and the handle of a standard stream that has none (-2).
const NO_HANDLE: u32 = u32::MAX;
const NO_STD_HANDLE: u32 = 0xffff_fffe;
/// `osfile`'s `FOPEN`, `FPIPE`, `FDEV` and `FTEXT`.
const FOPEN: u8 = 1;
const FPIPE: u8 = 8;
const FDEV: u8 = 0x40;
const FTEXT: u8 = 0x80;

// Typed from 00eddb6a
/// `_heap_init`, cdecl: the multi-thread flag. `_crtheap` is `HeapCreate(flag == 0, 0x1000, 0)`
/// (`HEAP_NO_SERIALIZE` only for a single-threaded start); none answers 0, else `__active_heap`
/// becomes 1 (the system heap) and 1 is answered.
pub fn heap_init(e: &mut Engine, multithreaded: u32) -> u32 {
    let options = u32::from(multithreaded == 0);
    let heap = e.call(HEAP_CREATE, &args![options, 0x1000u32, 0u32]).u32();
    e.mem.set_u32(CRT_HEAP, heap);
    if heap == 0 {
        return 0;
    }
    e.mem.set_u32(ACTIVE_HEAP, 1);
    1
}

// Typed from 00eddb1e
/// `_RTC_Initialize`, no arguments: calls each non-null function of its table (none in this exe).
pub fn rtc_initialize(e: &mut Engine) {
    let mut at = RTC_START;
    while at < RTC_END {
        let function = e.mem.u32(at);
        if function != 0 {
            e.call(function, &args![]);
        }
        at = at.wrapping_add(4);
    }
}

/// An `ioinfo` entry as `_ioinit` starts it: no handle, `osfile` 0, the pipe and UTF-8 look-ahead
/// bytes 10 (`+5`, `+0x25`, `+0x26`), the lock flag (`+8`), `+0x38` and `+0x34` 0; `+0x24` cleared
/// (`first`) or only its bit 7 kept.
fn clear_entry(e: &mut Engine, entry: u32, first: bool) {
    e.mem.set_u8(entry.wrapping_add(4), 0);
    e.mem.set_u32(entry, NO_HANDLE);
    e.mem.set_u8(entry.wrapping_add(5), 0xa);
    e.mem.set_u32(entry.wrapping_add(8), 0);
    let byte = if first {
        0
    } else {
        e.mem.u8(entry.wrapping_add(0x24)) & 0x80
    };
    e.mem.set_u8(entry.wrapping_add(0x24), byte);
    e.mem.set_u8(entry.wrapping_add(0x25), 0xa);
    e.mem.set_u8(entry.wrapping_add(0x26), 0xa);
    e.mem.set_u32(entry.wrapping_add(0x38), 0);
    e.mem.set_u8(entry.wrapping_add(0x34), 0);
}

/// Every entry of the block `slot` points at started, while below the block's end as `slot` gives
/// it.
fn clear_block(e: &mut Engine, slot: u32, first_block: u32, first: bool) {
    let mut entry = first_block;
    while entry < e.mem.u32(slot).wrapping_add(BLOCK_BYTES) {
        clear_entry(e, entry, first);
        entry = entry.wrapping_add(ENTRY);
    }
}

/// An entry given a handle: its lock set up (`__crtInitCritSecAndSpinCount(entry + 0xc, 0xfa0)`)
/// and, when that worked, its lock flag counted up. False when the set-up failed.
fn init_lock(e: &mut Engine, entry: u32) -> bool {
    let ready = typed_call!(
        FAMILY,
        0x00ed_e19c,
        threads::crt_init_crit_sec_and_spin_count(e, entry.wrapping_add(0xc), SPIN)
    );
    if ready == 0 {
        return false;
    }
    let locks = e.mem.u32(entry.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(entry.wrapping_add(8), locks);
    true
}

/// Whether a handle is one: neither -1 nor -2.
fn is_handle(handle: u32) -> bool {
    handle != NO_HANDLE && handle != NO_STD_HANDLE
}

/// The handles a parent passed (`lpReserved2`: a count, the `osfile` bytes, the handles; at most
/// 0x800): more blocks as needed (stopping at the first failed allocation), then each open one
/// (`osfile` bit 0, a pipe or a known file type) in its entry with a lock. False when a lock's
/// set-up failed.
fn take_passed(e: &mut Engine, reserved: u32) -> bool {
    let mut count = signed(e.mem.u32(reserved));
    let mut flags = reserved.wrapping_add(4);
    let mut handles = flags.wrapping_add(unsigned(count));
    count = count.min(MAX_PASSED);
    let mut index = 1u32;
    while signed(e.mem.u32(NHANDLE)) < count {
        let more = e.call(CALLOC_CRT, &args![BLOCK_HANDLES, ENTRY]).u32();
        if more == 0 {
            count = signed(e.mem.u32(NHANDLE));
            break;
        }
        let slot = PIOINFO.wrapping_add(index.wrapping_mul(4));
        e.mem.set_u32(slot, more);
        let total = e.mem.u32(NHANDLE).wrapping_add(BLOCK_HANDLES);
        e.mem.set_u32(NHANDLE, total);
        clear_block(e, slot, more, false);
        index = index.wrapping_add(1);
    }
    let mut i = 0i32;
    while i < count {
        let handle = e.mem.u32(handles);
        let flag = e.mem.u8(flags);
        let open = is_handle(handle)
            && flag & FOPEN != 0
            && (flag & FPIPE != 0 || e.call(GET_FILE_TYPE, &args![handle]).u32() != 0);
        if open {
            let entry = lowio::ioinfo(e, unsigned(i));
            let handle = e.mem.u32(handles);
            e.mem.set_u32(entry, handle);
            let flag = e.mem.u8(flags);
            e.mem.set_u8(entry.wrapping_add(4), flag);
            if !init_lock(e, entry) {
                return false;
            }
        }
        i += 1;
        flags = flags.wrapping_add(1);
        handles = handles.wrapping_add(4);
    }
    true
}

/// Handle `i` of 0..2 when the parent passed none: `FOPEN|FTEXT` with `GetStdHandle(-10 - i)`; a
/// handle with a file type is kept (`FDEV` for a character device, `FPIPE` for a pipe) with a lock,
/// else it is `FDEV` with no handle (-2). False when the lock's set-up failed.
fn take_std(e: &mut Engine, entry: u32, i: u32) -> bool {
    e.mem.set_u8(entry.wrapping_add(4), FOPEN | FTEXT);
    let which = 0xffff_fff6u32.wrapping_sub(i);
    let handle = e.call(GET_STD_HANDLE, &args![which]).u32();
    let kind = if handle != NO_HANDLE && handle != 0 {
        e.call(GET_FILE_TYPE, &args![handle]).u32()
    } else {
        0
    };
    if kind == 0 {
        let flag = e.mem.u8(entry.wrapping_add(4)) | FDEV;
        e.mem.set_u8(entry.wrapping_add(4), flag);
        e.mem.set_u32(entry, NO_STD_HANDLE);
        return true;
    }
    e.mem.set_u32(entry, handle);
    let extra = match kind & 0xff {
        2 => FDEV,
        3 => FPIPE,
        _ => 0,
    };
    if extra != 0 {
        let flag = e.mem.u8(entry.wrapping_add(4)) | extra;
        e.mem.set_u8(entry.wrapping_add(4), flag);
    }
    init_lock(e, entry)
}

// Typed from 00ed7e18
/// `_ioinit`, no arguments: 0, or -1 when an allocation or a lock's set-up fails.
/// `GetStartupInfoA`; the first block of 32 `ioinfo` entries (`__calloc_crt(0x20, 0x40)`) goes to
/// `__pioinfo[0]` with `_nhandle` 32, each entry started. Handles a parent passed (`cbReserved2`
/// and `lpReserved2`) are taken. Then handles 0..2: one passed stays and is text (`FTEXT`);
/// otherwise the standard handle is taken. Finally `SetHandleCount(_nhandle)`.
pub fn ioinit(e: &mut Engine) -> i32 {
    e.with_stack(0x44, |e, info| {
        let info = info.addr();
        e.call(GET_STARTUP_INFO_A, &args![info]);
        let block = e.call(CALLOC_CRT, &args![BLOCK_HANDLES, ENTRY]).u32();
        if block == 0 {
            return -1;
        }
        e.mem.set_u32(PIOINFO, block);
        e.mem.set_u32(NHANDLE, BLOCK_HANDLES);
        clear_block(e, PIOINFO, block, true);
        let reserved = e.mem.u32(info.wrapping_add(0x34));
        if e.mem.u16(info.wrapping_add(0x32)) != 0 && reserved != 0 && !take_passed(e, reserved) {
            return -1;
        }
        for i in 0..3u32 {
            let entry = e.mem.u32(PIOINFO).wrapping_add(i * ENTRY);
            let handle = e.mem.u32(entry);
            if is_handle(handle) {
                let flag = e.mem.u8(entry.wrapping_add(4)) | FTEXT;
                e.mem.set_u8(entry.wrapping_add(4), flag);
            } else if !take_std(e, entry, i) {
                return -1;
            }
        }
        let handles = e.mem.u32(NHANDLE);
        e.call(SET_HANDLE_COUNT, &args![handles]);
        0
    })
}

// Typed from 00ecdf4a
/// `__initstdio`, a C initializer, no arguments: `_nstream` becomes 512 when 0 and at least 20
/// (signed); `__piob` is `__calloc_crt(_nstream, 4)`, or with `_nstream` 20 `__calloc_crt(20, 4)`
/// when that fails (answering 0x1a when that fails too). The first 20 slots hold the `_iob`
/// streams; `stdin`, `stdout` and `stderr` whose handle is -1, -2 or 0 get `_file` -2. Answers 0.
pub fn initstdio(e: &mut Engine) -> u32 {
    let mut count = signed(e.mem.u32(NSTREAM));
    if count == 0 {
        count = DEFAULT_STREAMS;
        e.mem.set_u32(NSTREAM, unsigned(count));
    } else if count < IOB_STREAMS {
        count = IOB_STREAMS;
        e.mem.set_u32(NSTREAM, unsigned(count));
    }
    let table = e.call(CALLOC_CRT, &args![unsigned(count), 4u32]).u32();
    e.mem.set_u32(PIOB, table);
    if table == 0 {
        e.mem.set_u32(NSTREAM, unsigned(IOB_STREAMS));
        let table = e
            .call(CALLOC_CRT, &args![unsigned(IOB_STREAMS), 4u32])
            .u32();
        e.mem.set_u32(PIOB, table);
        if table == 0 {
            return 0x1a;
        }
    }
    let mut offset = 0u32;
    let mut stream = IOB;
    while stream < IOB_END {
        let table = e.mem.u32(PIOB);
        e.mem.set_u32(table.wrapping_add(offset), stream);
        stream = stream.wrapping_add(STREAM);
        offset = offset.wrapping_add(4);
    }
    for index in 0..3u32 {
        let handle = e.mem.u32(lowio::ioinfo(e, index));
        if !is_handle(handle) || handle == 0 {
            e.mem.set_u32(
                IOB.wrapping_add(index * STREAM).wrapping_add(0x10),
                NO_STD_HANDLE,
            );
        }
    }
    0
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_db6a, heap_init(u32) -> u32),
        entry!(0x00ed_db1e, rtc_initialize()),
        entry!(0x00ed_7e18, ioinit() -> i32),
        entry!(0x00ec_df4a, initstdio() -> u32),
    ]
}
