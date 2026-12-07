//! The low-level write of the translation's `units/crt/lowio.rs` (batch core-009, LIBCMT/write.c):
//! `_write_nolock` (binary, text mode with LF written as CR-LF, the UTF-16 and UTF-8 modes and the
//! console path) and the two functions it calls that nothing else does, `_mbtowc` and
//! `__putwch_nolock`. The handle table is [`super::lowio`]'s.
//!
//! `_write_nolock`'s 0x1AE4-byte frame is a stack block with the exe's offsets below its `EBP`; the
//! stack probe (`__alloca_probe` with 0x1AE4) only touches the stack's pages and is left out, as are
//! the `/GS` cookie checks, as in the translation.

use super::{crt_c, low_half, lowio, math, runtime, signed, threads, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__initconout` (`00ee626f`), cdecl.
const INITCONOUT: u32 = 0x00ee_626f;
/// Import slots: `WriteFile`, `GetLastError`, `WideCharToMultiByte`, `GetConsoleCP`,
/// `GetConsoleMode`, `WriteConsoleW`, `GetConsoleOutputCP` and `WriteConsoleA`.
const WRITE_FILE: u32 = 0x00fd_f0dc;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_CONSOLE_CP: u32 = 0x00fd_f204;
const GET_CONSOLE_MODE: u32 = 0x00fd_f23c;
const WRITE_CONSOLE_W: u32 = 0x00fd_f218;
const GET_CONSOLE_OUTPUT_CP: u32 = 0x00fd_f21c;
const WRITE_CONSOLE_A: u32 = 0x00fd_f220;
/// `__putwch_nolock`'s globals: whether `WriteConsoleW` is used (2 untried, 1 it worked, 0 not
/// supported) and the console output handle `__initconout` opens (-2 not opened yet, -1 failed).
const CONSOLE_WIDE: u32 = 0x011c_2f6c;
const CONSOLE_OUT: u32 = 0x011c_2f74;

/// `_write_nolock`'s frame, as offsets below `EBP`: the console mode, then the console code page;
/// the count `WriteFile` writes (the console path's at its own word); the wide character `_mbtowc`
/// makes, which is also the Windows error kept for the end; the buffer the text modes fill (0x1400
/// bytes), the UTF-8 output (0xD55 bytes), the UTF-16 copy made for it (0x6A8 bytes) and the console
/// path's multibyte character (5 bytes).
const FRAME: u32 = 0x1ae4;
const CONSOLE_MODE: u32 = 0x1ae4;
const WRITTEN: u32 = 0x1ad4;
const CONSOLE_WRITTEN: u32 = 0x1ac4;
const WIDE: u32 = 0x1ac0;
const LF_BUFFER: u32 = 0x1ab8;
const UTF8_BUFFER: u32 = 0x1410;
const WIDE_BUFFER: u32 = 0x6b8;
const CHARACTER: u32 = 0xc;
/// `EBADF`, `EINVAL` and `ENOSPC`.
const EBADF: u32 = 9;
const EINVAL: u32 = 0x16;
const ENOSPC: u32 = 0x1c;
/// `WEOF`.
const WEOF: u32 = 0xffff;

/// `_write_nolock`'s two counters: the bytes accounted for and the CRs it added; the answer is
/// their difference.
#[derive(Default)]
struct Counts {
    characters: u32,
    added: u32,
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `_doserrno` set to `code`.
fn set_doserrno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// A refused write: `_doserrno` 0, `errno` `EINVAL` and the invalid-parameter report.
fn refuse(e: &mut Engine) {
    set_doserrno(e, 0);
    set_errno(e, EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// `00edc6a7`: `GetLastError` kept at the wide character's word.
fn keep_last_error(e: &mut Engine, ebp: u32) {
    let error = e.call(GET_LAST_ERROR, &args![]).u32();
    e.mem.set_u32(ebp - WIDE, error);
}

/// `WriteFile(the handle's osfhnd, from, count, written, NULL)`.
fn write_os(e: &mut Engine, handle: u32, from: u32, count: u32, written: u32) -> u32 {
    let os = e.mem.u32(lowio::ioinfo(e, handle));
    e.call(WRITE_FILE, &args![os, from, count, written, 0u32])
        .u32()
}

// Typed from 00edc010
/// `_write_nolock`, cdecl: handle, buffer, count. A count of 0 answers 0. A null buffer, or an odd
/// count on a UTF-16 or UTF-8 handle (`ioinfo` +0x24 bits 0-6 sign-extended, 2 or 1), sets
/// `_doserrno` 0 and `errno` `EINVAL`, reports and answers -1. An append handle (`FAPPEND`,
/// `osfile` 0x20) is moved to its end first (`_lseeki64_nolock(handle, 0, SEEK_END)`). A text handle
/// that is a console is written a character at a time ([`write_console`]), any other through
/// [`write_file`]. The answer is the bytes taken from the buffer (the bytes written less the CRs
/// added). With nothing written: a failed Windows call's error gives `EBADF` and `_doserrno` 5 for
/// `ERROR_ACCESS_DENIED` (5), else `_dosmaperr`, and -1; no error answers 0 for a device (`FDEV`
/// 0x40) whose buffer starts with Ctrl-Z (0x1A), else `errno` `ENOSPC`, `_doserrno` 0 and -1.
pub fn write_nolock(e: &mut Engine, handle: u32, buffer: Ptr, count: u32) -> i32 {
    let start = buffer.addr();
    if count == 0 {
        return 0;
    }
    if start == 0 {
        refuse(e);
        return -1;
    }
    let entry = lowio::ioinfo(e, handle);
    let mode = mode_of(e.mem.u8(entry + 0x24));
    if (mode == 2 || mode == 1) && count & 1 != 0 {
        refuse(e);
        return -1;
    }
    if e.mem.u8(entry + 4) & 0x20 != 0 {
        let _: u64 = typed_call!(
            FAMILY,
            0x00ee_1fa7,
            lowio::lseeki64_nolock(e, handle, 0u32, 0u32, 2u32)
        );
    }
    e.with_stack(FRAME, |e, frame| {
        write_frame(e, handle, start, count, mode, frame.addr() + FRAME)
    })
}

/// The text mode of an `ioinfo` +0x24 byte: bits 0-6 sign-extended (`ADD BL,BL; SAR BL,1`).
fn mode_of(byte: u8) -> i8 {
    i8::from_ne_bytes([byte << 1]) >> 1
}

/// `_write_nolock` from `00edc0f7` on, with `EBP` at `ebp`. A text handle (`FTEXT` 0x80) that is a
/// device (`_isatty`) and a console (`GetConsoleMode` succeeds) takes the console path unless it is
/// ANSI in the "C" locale (the thread's locale information, `_getptd()` +0x6C, has no `LC_CTYPE`
/// handle at +0x14).
fn write_frame(e: &mut Engine, handle: u32, start: u32, count: u32, mode: i8, ebp: u32) -> i32 {
    let mut counts = Counts::default();
    let mut console = false;
    let device: u32 = typed_call!(FAMILY, 0x00ee_2145, lowio::isatty(e, handle));
    if device != 0 && e.mem.u8(lowio::ioinfo(e, handle) + 4) & 0x80 != 0 {
        let ptd: u32 = typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e));
        let c_locale = e.mem.u32(e.mem.u32(ptd + 0x6c) + 0x14) == 0;
        let os = e.mem.u32(lowio::ioinfo(e, handle));
        let ok = e
            .call(GET_CONSOLE_MODE, &args![os, ebp - CONSOLE_MODE])
            .u32();
        console = ok != 0 && (!c_locale || mode != 0);
    }
    if console {
        write_console(e, handle, start, count, mode, ebp, &mut counts);
    } else {
        write_file(e, handle, start, count, mode, ebp, &mut counts);
    }
    if counts.characters != 0 {
        return signed(counts.characters.wrapping_sub(counts.added));
    }
    let error = e.mem.u32(ebp - WIDE);
    if error != 0 {
        if error == 5 {
            set_errno(e, EBADF);
            set_doserrno(e, 5);
        } else {
            typed_call!(FAMILY, 0x00ec_8609, crt_c::dosmaperr(e, error));
        }
        return -1;
    }
    if e.mem.u8(lowio::ioinfo(e, handle) + 4) & 0x40 != 0 && e.mem.u8(start) == 0x1a {
        return 0;
    }
    set_errno(e, ENOSPC);
    set_doserrno(e, 0);
    -1
}

/// `_mbtowc(wide, from, size)` through this family's `_mbtowc`.
fn to_wide(e: &mut Engine, wide: u32, from: u32, size: u32) -> i32 {
    typed_call!(FAMILY, 0x00ee_3a3f, mbtowc(e, wide, from, size))
}

/// `_isleadbyte` of the byte the console write is at, sign-extended as the exe passes it.
fn lead_byte(e: &mut Engine, c: u8) -> bool {
    let lead: u32 = typed_call!(
        FAMILY,
        0x00ed_41d4,
        super::scanf::isleadbyte(e, unsigned(i32::from(i8::from_ne_bytes([c]))))
    );
    lead != 0
}

/// `_write_nolock`'s console path (`00edc157`..`00edc3a0`). ANSI characters become a wide character
/// (`_mbtowc`; a lead byte takes the next byte too, and a lead byte at the very end is kept in
/// `ioinfo` +0x34 with +0x38 set, to go before the next write's first byte), are converted to the
/// console's code page (`GetConsoleCP`, `WideCharToMultiByte` into 5 bytes) and written with
/// `WriteFile`, an LF followed by a CR written alone. UTF-16 and UTF-8 handles write each 16-bit
/// unit with `__putwch_nolock`, an LF followed by a CR. Any other mode takes nothing and loops for
/// ever, as the exe does (the runtime only sets 0, 1 and 2).
fn write_console(
    e: &mut Engine,
    handle: u32,
    start: u32,
    count: u32,
    mode: i8,
    ebp: u32,
    counts: &mut Counts,
) {
    let code_page = e.call(GET_CONSOLE_CP, &args![]).u32();
    e.mem.set_u32(ebp - CONSOLE_MODE, code_page);
    let mut at = start;
    e.mem.set_u32(ebp - CONSOLE_WRITTEN, 0);
    let wide = ebp - WIDE;
    let character = ebp - CHARACTER;
    let mut used = 0u32;
    loop {
        if mode == 0 {
            let c = e.mem.u8(at);
            let newline = c == b'\n';
            let entry = lowio::ioinfo(e, handle);
            let converted = if e.mem.u32(entry + 0x38) != 0 {
                let lead = e.mem.u8(entry + 0x34);
                e.mem.set_u8(character, lead);
                e.mem.set_u8(character + 1, c);
                e.mem.set_u32(entry + 0x38, 0);
                to_wide(e, wide, character, 2)
            } else if lead_byte(e, c) {
                let left = start.wrapping_sub(at).wrapping_add(count);
                if left <= 1 {
                    counts.characters = counts.characters.wrapping_add(1);
                    let b = e.mem.u8(at);
                    let entry = lowio::ioinfo(e, handle);
                    e.mem.set_u8(entry + 0x34, b);
                    e.mem.set_u32(entry + 0x38, 1);
                    return;
                }
                let r = to_wide(e, wide, at, 2);
                if r == -1 {
                    return;
                }
                at = at.wrapping_add(1);
                used = used.wrapping_add(1);
                r
            } else {
                to_wide(e, wide, at, 1)
            };
            if converted == -1 {
                return;
            }
            at = at.wrapping_add(1);
            used = used.wrapping_add(1);
            let code_page = e.mem.u32(ebp - CONSOLE_MODE);
            let size = e
                .call(
                    WIDE_CHAR_TO_MULTI_BYTE,
                    &args![code_page, 0u32, wide, 1u32, character, 5u32, 0u32, 0u32],
                )
                .u32();
            if size == 0 {
                return;
            }
            if write_os(e, handle, character, size, ebp - CONSOLE_WRITTEN) == 0 {
                keep_last_error(e, ebp);
                return;
            }
            counts.characters = used.wrapping_add(counts.added);
            if signed(e.mem.u32(ebp - CONSOLE_WRITTEN)) < signed(size) {
                return;
            }
            if newline {
                e.mem.set_u8(character, 0xd);
                if write_os(e, handle, character, 1, ebp - CONSOLE_WRITTEN) == 0 {
                    keep_last_error(e, ebp);
                    return;
                }
                if signed(e.mem.u32(ebp - CONSOLE_WRITTEN)) < 1 {
                    return;
                }
                counts.added = counts.added.wrapping_add(1);
                counts.characters = counts.characters.wrapping_add(1);
            }
        } else if mode == 1 || mode == 2 {
            let c = u32::from(e.mem.u16(at));
            let newline = c == 0xa;
            at = at.wrapping_add(2);
            used = used.wrapping_add(2);
            e.mem.set_u32(wide, c);
            let w = e.mem.u32(wide);
            let put: u32 = typed_call!(FAMILY, 0x00ee_46af, putwch_nolock(e, w));
            if low_half(put) != e.mem.u16(wide) {
                keep_last_error(e, ebp);
                return;
            }
            counts.characters = counts.characters.wrapping_add(2);
            if newline {
                e.mem.set_u32(wide, 0xd);
                let put: u32 = typed_call!(FAMILY, 0x00ee_46af, putwch_nolock(e, 0xdu32));
                if low_half(put) != e.mem.u16(wide) {
                    keep_last_error(e, ebp);
                    return;
                }
                counts.characters = counts.characters.wrapping_add(1);
                counts.added = counts.added.wrapping_add(1);
            }
        }
        if used >= count {
            return;
        }
    }
}

/// `_write_nolock`'s path for a handle that is not a console (`00edc3a5`..`00edc6a5`): a binary
/// handle is one `WriteFile`; a text one goes through its mode's loop.
fn write_file(
    e: &mut Engine,
    handle: u32,
    start: u32,
    count: u32,
    mode: i8,
    ebp: u32,
    counts: &mut Counts,
) {
    let entry = lowio::ioinfo(e, handle);
    if e.mem.u8(entry + 4) & 0x80 == 0 {
        if write_os(e, handle, start, count, ebp - WRITTEN) == 0 {
            keep_last_error(e, ebp);
            return;
        }
        counts.characters = e.mem.u32(ebp - WRITTEN);
        e.mem.set_u32(ebp - WIDE, 0);
        return;
    }
    e.mem.set_u32(ebp - WIDE, 0);
    match mode {
        0 => write_text(e, handle, start, count, ebp, counts, Unit::Byte),
        2 => write_text(e, handle, start, count, ebp, counts, Unit::Wide),
        _ => write_utf8(e, handle, start, count, ebp, counts),
    }
}

/// The unit the ANSI and UTF-16 text loops copy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Byte,
    Wide,
}

/// `_write_nolock`'s ANSI (`00edc3c9`..`00edc48e`) and UTF-16 (`00edc493`..`00edc56e`) text loops:
/// the units copied into the 0x1400-byte buffer with a CR before each LF (up to 0x13FF bytes, or
/// 0x13FE for UTF-16, at a time), each buffer written with `WriteFile`; a short write ends it.
fn write_text(
    e: &mut Engine,
    handle: u32,
    start: u32,
    count: u32,
    ebp: u32,
    counts: &mut Counts,
    unit: Unit,
) {
    let (step, full) = match unit {
        Unit::Byte => (1u32, 0x13ffu32),
        Unit::Wide => (2, 0x13fe),
    };
    let mut from = start;
    let buffer = ebp - LF_BUFFER;
    loop {
        let mut taken = from.wrapping_sub(start);
        let mut stored = 0u32;
        let mut to = buffer;
        while taken < count {
            let c = match unit {
                Unit::Byte => u16::from(e.mem.u8(from)),
                Unit::Wide => e.mem.u16(from),
            };
            from = from.wrapping_add(step);
            taken = taken.wrapping_add(step);
            if c == 0xa {
                counts.added = counts.added.wrapping_add(step);
                put_unit(e, to, 0xd, unit);
                to = to.wrapping_add(step);
                stored = stored.wrapping_add(step);
            }
            put_unit(e, to, c, unit);
            to = to.wrapping_add(step);
            stored = stored.wrapping_add(step);
            if stored >= full {
                break;
            }
        }
        let size = to.wrapping_sub(buffer);
        if write_os(e, handle, buffer, size, ebp - WRITTEN) == 0 {
            keep_last_error(e, ebp);
            return;
        }
        let written = e.mem.u32(ebp - WRITTEN);
        counts.characters = counts.characters.wrapping_add(written);
        if signed(written) < signed(size) || from.wrapping_sub(start) >= count {
            return;
        }
    }
}

/// One unit stored: a byte for ANSI, a 16-bit unit for UTF-16.
fn put_unit(e: &Engine, at: u32, c: u16, unit: Unit) {
    match unit {
        Unit::Byte => e.mem.set_u8(at, c.to_le_bytes()[0]),
        Unit::Wide => e.mem.set_u16(at, c),
    }
}

/// `_write_nolock`'s UTF-8 text loop (`00edc573`..`00edc672`; also any mode but 0 and 2): 16-bit
/// units into the 0x6A8-byte buffer (a CR unit before each LF), converted to UTF-8
/// (`WideCharToMultiByte(CP_UTF8, ...)` into 0xD55 bytes) and written until all of it is written.
fn write_utf8(e: &mut Engine, handle: u32, start: u32, count: u32, ebp: u32, counts: &mut Counts) {
    let mut from = start;
    let wide = ebp - WIDE_BUFFER;
    let utf8 = ebp - UTF8_BUFFER;
    loop {
        let mut taken = from.wrapping_sub(start);
        let mut stored = 0u32;
        let mut to = wide;
        while taken < count {
            let c = e.mem.u16(from);
            from = from.wrapping_add(2);
            taken = taken.wrapping_add(2);
            if c == 0xa {
                e.mem.set_u16(to, 0xd);
                to = to.wrapping_add(2);
                stored = stored.wrapping_add(2);
            }
            stored = stored.wrapping_add(2);
            e.mem.set_u16(to, c);
            to = to.wrapping_add(2);
            if stored >= 0x6a8 {
                break;
            }
        }
        let units = unsigned(signed(to.wrapping_sub(wide)) / 2);
        let bytes = e
            .call(
                WIDE_CHAR_TO_MULTI_BYTE,
                &args![0xfde9u32, 0u32, wide, units, utf8, 0xd55u32, 0u32, 0u32],
            )
            .u32();
        if bytes == 0 {
            keep_last_error(e, ebp);
            return;
        }
        let mut sent = 0u32;
        loop {
            let at = utf8.wrapping_add(sent);
            let left = bytes.wrapping_sub(sent);
            if write_os(e, handle, at, left, ebp - WRITTEN) == 0 {
                keep_last_error(e, ebp);
                break;
            }
            sent = sent.wrapping_add(e.mem.u32(ebp - WRITTEN));
            if signed(bytes) <= signed(sent) {
                break;
            }
        }
        if signed(bytes) > signed(sent) {
            return;
        }
        counts.characters = from.wrapping_sub(start);
        if counts.characters >= count {
            return;
        }
    }
}

// Typed from 00ee3a3f
/// `_mbtowc`, cdecl: wide out, text, size: `_mbtowc_l(out, text, size, NULL)`, the current locale.
pub fn mbtowc(e: &mut Engine, out: u32, text: u32, size: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x00ee_3928,
        super::scanf::mbtowc_l(e, out, text, size, 0u32)
    )
}

// Typed from 00ee46af
/// `__putwch_nolock`, cdecl: the character word. While `WriteConsoleW` is not known to be
/// unsupported: the console output handle is opened first if it is not yet (-2, `__initconout`);
/// -1 answers `WEOF`. `WriteConsoleW(handle, &the argument, 1, &written, NULL)` succeeding marks it
/// used (1) and answers the character; failing answers `WEOF` unless it was untried (2) and the
/// error is `ERROR_CALL_NOT_IMPLEMENTED` (0x78), which marks it unsupported (0). Then the character
/// is converted to the console's output code page (`GetConsoleOutputCP`, `WideCharToMultiByte` into
/// 5 bytes) and written with `WriteConsoleA` (a handle of -1 or a failure: `WEOF`). The character is
/// answered in `AX` (`MOV AX,[EBP+8]`), the upper half of `EAX` that of the console call's result.
pub fn putwch_nolock(e: &mut Engine, character: u32) -> u32 {
    // The count written (`EBP-0x10`), the multibyte bytes (`EBP-0xC`) and the argument's copy
    // (`EBP+8`).
    e.with_stack(0x1c, |e, frame| {
        let ebp = frame.addr() + 0x10;
        let argument = ebp + 8;
        e.mem.set_u32(argument, character);
        put_console(e, ebp - 0x10, ebp - 0xc, argument)
    })
}

/// `__putwch_nolock`'s body with its frame's slots.
fn put_console(e: &mut Engine, written: u32, bytes: u32, argument: u32) -> u32 {
    if e.mem.u32(CONSOLE_WIDE) != 0 {
        if e.mem.u32(CONSOLE_OUT) == 0xffff_fffe {
            e.call(INITCONOUT, &args![]);
        }
        let out = e.mem.u32(CONSOLE_OUT);
        if out == u32::MAX {
            return WEOF;
        }
        let ok = e
            .call(WRITE_CONSOLE_W, &args![out, argument, 1u32, written, 0u32])
            .u32();
        if ok != 0 {
            e.mem.set_u32(CONSOLE_WIDE, 1);
            return (ok & 0xffff_0000) | u32::from(e.mem.u16(argument));
        }
        if e.mem.u32(CONSOLE_WIDE) != 2 {
            return WEOF;
        }
        if e.call(GET_LAST_ERROR, &args![]).u32() != 0x78 {
            return WEOF;
        }
        e.mem.set_u32(CONSOLE_WIDE, 0);
    }
    let code_page = e.call(GET_CONSOLE_OUTPUT_CP, &args![]).u32();
    let size = e
        .call(
            WIDE_CHAR_TO_MULTI_BYTE,
            &args![code_page, 0u32, argument, 1u32, bytes, 5u32, 0u32, 0u32],
        )
        .u32();
    let out = e.mem.u32(CONSOLE_OUT);
    if out == u32::MAX {
        return WEOF;
    }
    let ok = e
        .call(WRITE_CONSOLE_A, &args![out, bytes, size, written, 0u32])
        .u32();
    if ok == 0 {
        return WEOF;
    }
    (ok & 0xffff_0000) | u32::from(e.mem.u16(argument))
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_c010, write_nolock(u32, Ptr, u32) -> i32),
        entry!(0x00ee_3a3f, mbtowc(u32, u32, u32) -> i32),
        entry!(0x00ee_46af, putwch_nolock(u32) -> u32),
    ]
}
