//! The file-handle and message-box pieces of the translation's `units/crt/files.rs` (batch
//! core-009): `__fcloseall`, `_setmode_nolock`, `_chsize_nolock` and `___crtMessageBoxA` (LIBCMT of
//! MSVC 2008).
//!
//! Every call the exe makes is made: `_lock`, `errno`, `_doserrno`, `_lseeki64_nolock`,
//! `_get_osfhandle`, `_write_nolock` and the pointer encoding are this family's (`typed_call!`);
//! `fclose` and `free` (overridable), `__fcloseall`'s `__finally` block and the Windows imports go
//! by address. `__fcloseall`'s SEH frame is not modelled, as in the translation: its `__finally`
//! block runs on the way out by a call.

use super::{crt_a, crt_b, lowio, math, runtime, signed, threads, unsigned, words, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__fcloseall`'s `__finally` block (`00edf496`), `fclose` (`00ec9907`, overridable) and `free`
/// (`00ecd291`, overridable).
const FCLOSEALL_FINALLY: u32 = 0x00ed_f496;
const FCLOSE: u32 = 0x00ec_9907;
const FREE: u32 = 0x00ec_d291;
/// The import slots of KERNEL32 `DeleteCriticalSection`, `GetProcessHeap`, `HeapAlloc`,
/// `HeapFree`, `SetEndOfFile`, `GetLastError`, `LoadLibraryA` and `GetProcAddress`.
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const GET_PROCESS_HEAP: u32 = 0x00fd_f20c;
const HEAP_ALLOC: u32 = 0x00fd_f1a0;
const HEAP_FREE: u32 = 0x00fd_f1a4;
const SET_END_OF_FILE: u32 = 0x00fd_f210;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const LOAD_LIBRARY_A: u32 = 0x00fd_f0b0;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
/// The stream table (`__piob`, `01270a70`) and its length (`_nstream`, `01271a80`); the handle
/// table (`__pioinfo`, `01270960`).
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
const PIOINFO: u32 = 0x0127_0960;
/// The encoded USER32 functions `___crtMessageBoxA` keeps: `MessageBoxA`, `GetActiveWindow`,
/// `GetLastActivePopup`, `GetProcessWindowStation`, `GetUserObjectInformationA`; and the names it
/// loads them by.
const MESSAGE_BOX: u32 = 0x0127_0804;
const ACTIVE_WINDOW: u32 = 0x0127_0808;
const LAST_ACTIVE_POPUP: u32 = 0x0127_080c;
const WINDOW_STATION: u32 = 0x0127_0810;
const USER_OBJECT_INFORMATION: u32 = 0x0127_0814;
const USER32_NAME: u32 = 0x010f_f034;
const MESSAGE_BOX_NAME: u32 = 0x010f_f028;
const ACTIVE_WINDOW_NAME: u32 = 0x010f_f018;
const LAST_ACTIVE_POPUP_NAME: u32 = 0x010f_f004;
const USER_OBJECT_INFORMATION_NAME: u32 = 0x010f_efe8;
const WINDOW_STATION_NAME: u32 = 0x010f_efd0;
/// `ENOMEM`, `EACCES`, `ERROR_ACCESS_DENIED`, `_O_TEXT` and `_O_BINARY`.
const ENOMEM: u32 = 0xc;
const EACCES: u32 = 0xd;
const ERROR_ACCESS_DENIED: u32 = 5;
const O_TEXT: u32 = 0x4000;
const O_BINARY: u32 = 0x8000;

/// `errno`'s slot.
fn errno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    slot.addr()
}

/// The current `errno` (`MOV EAX, [errno]`).
fn errno_value(e: &mut Engine) -> u32 {
    let slot = errno_slot(e);
    e.mem.u32(slot)
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot = errno_slot(e);
    e.mem.set_u32(slot, code);
}

/// `_doserrno`'s slot.
fn doserrno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
    slot.addr()
}

/// The stream in slot `offset` of `__piob` (read afresh, as the exe does each time).
fn stream_at(e: &Engine, offset: u32) -> u32 {
    let table = e.mem.u32(PIOB);
    e.mem.u32(table.wrapping_add(offset))
}

// Typed from 00edf400
/// `__fcloseall` (no arguments): under lock 1, every stream from the fourth on (`__piob`,
/// `_nstream` of them, signed) that is in use (flags 0x83) is closed (`fclose`; each success
/// counted), and the dynamically made ones (index 20 on) lose their critical section
/// (`DeleteCriticalSection`, +0x20), are freed and their slot cleared. The `__finally` block gives
/// the lock back; the count is answered.
pub fn fcloseall(e: &mut Engine) -> u32 {
    let mut closed = 0u32;
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 1u32));
    let mut index = 3u32;
    while signed(index) < signed(e.mem.u32(NSTREAM)) {
        let offset = index.wrapping_mul(4);
        let stream = stream_at(e, offset);
        if stream != 0 {
            if e.mem.u8(stream.wrapping_add(0xc)) & 0x83 != 0
                && e.call(FCLOSE, &args![stream]).u32() != 0xffff_ffff
            {
                closed = closed.wrapping_add(1);
            }
            if signed(index) >= 0x14 {
                let stream = stream_at(e, offset);
                e.call(DELETE_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
                let stream = stream_at(e, offset);
                e.call(FREE, &args![stream]);
                let table = e.mem.u32(PIOB);
                e.mem.set_u32(table.wrapping_add(offset), 0);
            }
        }
        index = index.wrapping_add(1);
    }
    e.call(FCLOSEALL_FINALLY, &args![]);
    closed
}

// Typed from 00ee617a
/// `_setmode_nolock` (cdecl: handle, mode). The handle's entry (`__pioinfo`) changes: `_O_TEXT`
/// (0x4000) sets `FTEXT` (0x80 of `osfile`, +0x4) and the ANSI text mode (+0x24, keeping bit 0x80);
/// `_O_BINARY` (0x8000) clears `FTEXT`; `_O_WTEXT`/`_O_U16TEXT` (0x10000, 0x20000) set it with
/// UTF-16 (2), `_O_U8TEXT` (0x40000) with UTF-8 (1); any other mode changes nothing. The old mode
/// is answered: `_O_BINARY` without `FTEXT`, else `_O_WTEXT` for a Unicode text mode (the 7-bit
/// field, sign-extended) or `_O_TEXT`.
pub fn setmode_nolock(e: &mut Engine, handle: u32, mode: u32) -> u32 {
    let block_slot = PIOINFO.wrapping_add(((signed(handle) >> 5) as u32).wrapping_mul(4));
    let offset = (handle & 0x1f) << 6;
    let entry = e.mem.u32(block_slot).wrapping_add(offset);
    let text_byte = e.mem.u8(entry.wrapping_add(0x24));
    let text_mode = (text_byte.wrapping_add(text_byte) as i8) >> 1;
    let was_text = e.mem.u8(entry.wrapping_add(4)) & 0x80 != 0;
    let set_text = |e: &mut Engine, keep: u8, or: u8| {
        let osfile = e.mem.u8(entry.wrapping_add(4));
        e.mem.set_u8(entry.wrapping_add(4), osfile | 0x80);
        let at = e
            .mem
            .u32(block_slot)
            .wrapping_add(offset)
            .wrapping_add(0x24);
        let byte = e.mem.u8(at);
        e.mem.set_u8(at, (byte & keep) | or);
    };
    match mode {
        O_TEXT => set_text(e, 0x80, 0),
        O_BINARY => {
            let osfile = e.mem.u8(entry.wrapping_add(4));
            e.mem.set_u8(entry.wrapping_add(4), osfile & 0x7f);
        }
        0x1_0000 | 0x2_0000 => set_text(e, 0x82, 2),
        0x4_0000 => set_text(e, 0x81, 1),
        _ => {}
    }
    if !was_text {
        O_BINARY
    } else if text_mode != 0 {
        0x1_0000
    } else {
        O_TEXT
    }
}

/// `_lseeki64_nolock(handle, offset, origin)`.
fn seek(e: &mut Engine, handle: u32, offset: u64, origin: u32) -> u64 {
    let (low, high) = words(offset);
    typed_call!(
        FAMILY,
        0x00ee_1fa7,
        lowio::lseeki64_nolock(e, handle, low, high, origin)
    )
}

// Typed from 00ee5fc4
/// `_chsize_nolock` (cdecl: handle, new size as two words). The position and the end are found
/// (`_lseeki64_nolock`; a failure answers `errno`). Growing writes zeros from a 0x1000-byte zeroed
/// heap block (`GetProcessHeap`, `HeapAlloc`; none: `ENOMEM`) in binary mode, at most 0x1000 bytes
/// a time (`_write_nolock`; a failure with `ERROR_ACCESS_DENIED` in `_doserrno` is `EACCES`, and
/// stops with -1); the mode is restored and the block freed. Shrinking seeks to the size and ends
/// the file there (`SetEndOfFile`; a failure is `EACCES` with the system error in `_doserrno`). A
/// failure answers `errno`; otherwise the position is restored (its failure also answers `errno`)
/// and 0 answered.
pub fn chsize_nolock(e: &mut Engine, handle: u32, size_low: u32, size_high: u32) -> u32 {
    let size = u64::from(size_low) | u64::from(size_high) << 32;
    let position = seek(e, handle, 0, 1);
    if position == u64::MAX {
        return errno_value(e);
    }
    let end = seek(e, handle, 0, 2);
    if end == u64::MAX {
        return errno_value(e);
    }
    let mut extend = size.wrapping_sub(end) as i64;
    if extend > 0 {
        let heap = e.call(GET_PROCESS_HEAP, &args![]).u32();
        let block = e.call(HEAP_ALLOC, &args![heap, 8u32, 0x1000u32]).u32();
        if block == 0 {
            set_errno(e, ENOMEM);
            return errno_value(e);
        }
        let old_mode = typed_call!(FAMILY, 0x00ee_617a, setmode_nolock(e, handle, O_BINARY));
        let mut failed = false;
        loop {
            let count = if extend >= 0x1000 {
                0x1000
            } else {
                words(extend as u64).0
            };
            let written: i32 = typed_call!(
                FAMILY,
                0x00ed_c010,
                super::write::write_nolock(e, handle, Ptr::new(block), count)
            );
            let written = unsigned(written);
            if written == 0xffff_ffff {
                let slot = doserrno_slot(e);
                if e.mem.u32(slot) == ERROR_ACCESS_DENIED {
                    set_errno(e, EACCES);
                }
                failed = true;
                break;
            }
            extend = extend.wrapping_sub(i64::from(signed(written)));
            if extend <= 0 {
                break;
            }
        }
        typed_call!(FAMILY, 0x00ee_617a, setmode_nolock(e, handle, old_mode));
        let heap = e.call(GET_PROCESS_HEAP, &args![]).u32();
        e.call(HEAP_FREE, &args![heap, 0u32, block]);
        if failed {
            return errno_value(e);
        }
    } else if extend < 0 {
        if seek(e, handle, size, 0) == u64::MAX {
            return errno_value(e);
        }
        let os_handle = typed_call!(FAMILY, 0x00ee_2e45, lowio::get_osfhandle(e, handle));
        let ended = e.call(SET_END_OF_FILE, &args![os_handle]).u32();
        if ended == 0 {
            set_errno(e, EACCES);
            let slot = doserrno_slot(e);
            let error = e.call(GET_LAST_ERROR, &args![]).u32();
            e.mem.set_u32(slot, error);
            return errno_value(e);
        }
    }
    if seek(e, handle, position, 0) == u64::MAX {
        return errno_value(e);
    }
    0
}

/// A USER32 function by name, kept encoded at `slot`; the encoded word.
fn keep_encoded(e: &mut Engine, library: u32, name: u32, slot: u32) -> u32 {
    let function = e.call(GET_PROC_ADDRESS, &args![library, name]).u32();
    let encoded = typed_call!(FAMILY, 0x00ed_0f17, crt_b::encode_pointer(e, function));
    e.mem.set_u32(slot, encoded);
    encoded
}

/// The decoded word at `slot`.
fn decoded(e: &mut Engine, slot: u32) -> u32 {
    let encoded = e.mem.u32(slot);
    typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded))
}

/// Whether the process's window station is visible: `GetProcessWindowStation` and
/// `GetUserObjectInformationA(station, UOI_FLAGS, &flags, 0xc, &needed)` (the flags at
/// `EBP-0x14`, the length at `EBP-0x8`) both answering, and `WSF_VISIBLE` set.
fn station_visible(e: &mut Engine, station_function: u32, information: u32) -> bool {
    e.with_stack(0x10, |e, frame| {
        let flags = frame.addr();
        let needed = flags.wrapping_add(0xc);
        let station = e.call(station_function, &args![]).u32();
        station != 0
            && e.call(information, &args![station, 1u32, flags, 0xcu32, needed])
                .u32()
                != 0
            && e.mem.u8(flags.wrapping_add(8)) & 1 != 0
    })
}

// Typed from 00ee1c43
/// `___crtMessageBoxA` (cdecl: text, caption, type). On first use USER32 is loaded
/// (`LoadLibraryA`; none, or no `MessageBoxA`, answers 0) and its functions kept encoded
/// (`GetProcessWindowStation` only when `GetUserObjectInformationA` is there). When the process's
/// window station is not visible (`UOI_FLAGS` without `WSF_VISIBLE`, or either call failing) the
/// box is a service notification (`MB_SERVICE_NOTIFICATION`, 0x200000) without an owner; otherwise
/// the owner is the active window's last active pop-up. `MessageBoxA(owner, text, caption, type)`
/// is answered.
pub fn crt_message_box_a(e: &mut Engine, text: u32, caption: u32, kind: u32) -> u32 {
    let null = typed_call!(FAMILY, 0x00ed_0f89, crt_a::encoded_null(e));
    let mut owner = 0u32;
    let mut kind = kind;
    if e.mem.u32(MESSAGE_BOX) == 0 {
        let library = e.call(LOAD_LIBRARY_A, &args![USER32_NAME]).u32();
        if library == 0 {
            return 0;
        }
        let message_box = e
            .call(GET_PROC_ADDRESS, &args![library, MESSAGE_BOX_NAME])
            .u32();
        if message_box == 0 {
            return 0;
        }
        let encoded = typed_call!(FAMILY, 0x00ed_0f17, crt_b::encode_pointer(e, message_box));
        e.mem.set_u32(MESSAGE_BOX, encoded);
        keep_encoded(e, library, ACTIVE_WINDOW_NAME, ACTIVE_WINDOW);
        keep_encoded(e, library, LAST_ACTIVE_POPUP_NAME, LAST_ACTIVE_POPUP);
        let information = keep_encoded(
            e,
            library,
            USER_OBJECT_INFORMATION_NAME,
            USER_OBJECT_INFORMATION,
        );
        if information != 0 {
            keep_encoded(e, library, WINDOW_STATION_NAME, WINDOW_STATION);
        }
    }
    let mut find_owner = true;
    if e.mem.u32(WINDOW_STATION) != null && e.mem.u32(USER_OBJECT_INFORMATION) != null {
        let station_function = decoded(e, WINDOW_STATION);
        let information = decoded(e, USER_OBJECT_INFORMATION);
        if station_function != 0
            && information != 0
            && !station_visible(e, station_function, information)
        {
            kind |= 0x20_0000;
            find_owner = false;
        }
    }
    if find_owner && e.mem.u32(ACTIVE_WINDOW) != null {
        let active = decoded(e, ACTIVE_WINDOW);
        if active != 0 {
            owner = e.call(active, &args![]).u32();
            if owner != 0 && e.mem.u32(LAST_ACTIVE_POPUP) != null {
                let popup = decoded(e, LAST_ACTIVE_POPUP);
                if popup != 0 {
                    owner = e.call(popup, &args![owner]).u32();
                }
            }
        }
    }
    let message_box = decoded(e, MESSAGE_BOX);
    if message_box == 0 {
        return 0;
    }
    e.call(message_box, &args![owner, text, caption, kind])
        .u32()
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_f400, fcloseall() -> u32),
        entry!(0x00ee_617a, setmode_nolock(u32, u32) -> u32),
        entry!(0x00ee_5fc4, chsize_nolock(u32, u32, u32) -> u32),
        entry!(0x00ee_1c43, crt_message_box_a(u32, u32, u32) -> u32),
    ]
}
