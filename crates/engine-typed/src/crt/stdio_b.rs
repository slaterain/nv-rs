//! The runtime pieces of the translation's `units/crt/stdio.rs` (batch core-013): the reading side
//! of the `FILE` streams (`_fopen_s`, `_feof`, `fgets`, `fread`, `fread_s` and `_fread_nolock_s`,
//! `ftell` and `_ftell_nolock`, `fseek` and `_fseek_nolock`), the low-level `_read`,
//! `_read_nolock` and `_lseek`, `printf`, `rename`, `strtok_s`, and the `__finally` blocks of
//! `fgets` and `fclose` (LIBCMT/MSVC 2008).
//!
//! A stream is LIBCMT's `FILE` (see [`super::stdio`]); a handle's `ioinfo` entry is found as the
//! exe finds it ([`super::lowio::ioinfo`]). The structured exception frames of `fgets`, `ftell`,
//! `fseek`, `fread_s`, `printf`, `_read` and `_lseek` are not modelled: their `__finally` unlock
//! runs inline, as in the translations. The `/GS` cookie check of `strtok_s` is left out.
//! `__malloc_crt`, `free` (overridable) and the kernel's functions are called by address;
//! `_filbuf`, the stream locks, `_fileno`, `_flush`, `_fsopen`, the handle locks and seeks, the
//! copies and `_output_l` with its buffer routines are this family's.
//!
//! `_read_nolock` reads a text handle's bytes in place: CR-LF becomes LF, Ctrl-Z ends a file, a CR
//! at the end of the data reads one character more (kept as look-ahead on a pipe or device, read
//! again on a file); a UTF-16 handle does the same on 16-bit units, and a UTF-8 handle reads into a
//! `__malloc_crt` buffer, cuts an incomplete sequence off the end and converts the rest with
//! `MultiByteToWideChar`. No floats.

use super::{low_byte, lowio, math, mem, runtime, signed, unsigned, words, FAMILY};
use engine_core::abi::{Ret, RetVal};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// KERNEL32 import slots: `ReadFile`, `GetLastError`, `MultiByteToWideChar` and `MoveFileA`.
const READ_FILE: u32 = 0x00fd_f080;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const MOVE_FILE_A: u32 = 0x00fd_f188;
/// `__malloc_crt` (`00ed0cdf`, cdecl: size) and `free` (`00ecd291`, overridable).
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
/// The UTF-8 trail-byte counts by lead byte (`011c2790`, 256 bytes).
const UTF8_TRAIL_BYTES: u32 = 0x011c_2790;
/// The stream's pointer (+0), count (+4), base (+8), flags (+0xC) and buffer size (+0x18).
const COUNT: u32 = 4;
const BASE: u32 = 8;
const FLAGS: u32 = 0xc;
const BUFFER_SIZE: u32 = 0x18;
/// The `ioinfo` entry's `osfile` (+4), `pipech` (+5), its mode bits (+0x24), the two more
/// look-ahead bytes (+0x25, +0x26), the UTF-8 start position (+0x28) and the "converted" flag
/// (+0x30).
const OSFILE: u32 = 4;
const PIPECH: u32 = 5;
const MODE: u32 = 0x24;
const PIPECH2: u32 = 0x25;
const PIPECH3: u32 = 0x26;
const START: u32 = 0x28;
const CONVERTED: u32 = 0x30;
/// `EBADF`, `ENOMEM`, `EINVAL`, `ERANGE` and `EILSEQ`.
const EBADF: u32 = 9;
const ENOMEM: u32 = 0xc;
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;
/// -1, and the handle `_read` and `_lseek` refuse quietly.
const NONE: u32 = 0xffff_ffff;
const NO_FILE: u32 = 0xffff_fffe;
/// `_read_nolock`'s "answer the count" word.
const COUNTED: i32 = -2;

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    super::stdio::set_errno(e, code);
}

/// `errno` set to `EINVAL` and the invalid-parameter report with five zeros.
fn refuse(e: &mut Engine) {
    super::stdio::refuse(e);
}

/// The invalid-parameter report with five zeros.
fn report(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// The current `errno`.
fn errno_value(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.u32(slot.addr())
}

/// `_doserrno` set to `code`.
fn set_doserrno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `_dosmaperr` of `code`.
fn dosmaperr(e: &mut Engine, code: u32) {
    typed_call!(FAMILY, 0x00ec_8609, super::crt_c::dosmaperr(e, code));
}

/// `GetLastError`.
fn last_error(e: &mut Engine) -> u32 {
    e.call(GET_LAST_ERROR, &args![]).u32()
}

/// `_lock_file` of the stream.
fn lock(e: &mut Engine, stream: Ptr) {
    typed_call!(FAMILY, 0x00ec_e01b, super::stdio::lock_file(e, stream));
}

/// `_unlock_file` of the stream.
fn unlock(e: &mut Engine, stream: Ptr) {
    typed_call!(FAMILY, 0x00ec_e08e, super::stdio::unlock_file(e, stream));
}

/// `_fileno` of the stream.
fn fileno(e: &mut Engine, stream: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ed_806c,
        super::crt_e::fileno(e, Ptr::new(stream))
    )
}

/// The handle's `ioinfo` entry.
fn ioinfo(e: &Engine, handle: u32) -> u32 {
    lowio::ioinfo(e, handle)
}

/// The handle's `osfile` byte.
fn osfile(e: &Engine, handle: u32) -> u8 {
    e.mem.u8(ioinfo(e, handle).wrapping_add(OSFILE))
}

/// The handle's `osfile` byte set to `value`.
fn set_osfile(e: &Engine, handle: u32, value: u8) {
    e.mem.set_u8(ioinfo(e, handle).wrapping_add(OSFILE), value);
}

/// The stream's flags with `bits` set.
fn set_flags(e: &Engine, stream: u32, bits: u32) {
    let flags = e.mem.u32(stream + FLAGS) | bits;
    e.mem.set_u32(stream + FLAGS, flags);
}

/// `_lseeki64_nolock(handle, offset (sign-extended), SEEK_CUR)`.
fn seek_back(e: &mut Engine, handle: u32, low: u32) {
    let high = unsigned(signed(low) >> 31);
    let _: u64 = typed_call!(
        FAMILY,
        0x00ee_1fa7,
        lowio::lseeki64_nolock(e, handle, low, high, 1u32)
    );
}

// Typed from 00ec9a5e
/// `_fopen_s`, cdecl: out stream, path, mode. A null out pointer is refused (`EINVAL`, the
/// invalid-parameter report, `EINVAL`). Otherwise the stream from `_fsopen(path, mode, 0x80)` is
/// stored; null answers the current `errno`, a stream 0.
pub fn fopen_s(e: &mut Engine, out: Ptr, path: Ptr, mode: Ptr) -> u32 {
    if out.addr() == 0 {
        refuse(e);
        return EINVAL;
    }
    let stream: Ptr = typed_call!(
        FAMILY,
        0x00ec_9983,
        super::stdio::fsopen(e, path, mode, 0x80u32)
    );
    e.mem.set_u32(out.addr(), stream.addr());
    if stream.addr() == 0 {
        errno_value(e)
    } else {
        0
    }
}

// Typed from 00ecdacc
/// `_feof`, cdecl: the stream. A null stream is refused (`EINVAL`, the invalid-parameter report,
/// 0); otherwise the stream's `_IOEOF` bit (0x10).
pub fn feof(e: &mut Engine, stream: Ptr) -> u32 {
    if stream.addr() == 0 {
        refuse(e);
        return 0;
    }
    e.mem.u32(stream.addr() + FLAGS) & 0x10
}

/// The `ioinfo` entry `fgets` reads for a stream's handle: `__badioinfo` for -1 and -2.
fn stream_ioinfo(e: &Engine, handle: u32) -> u32 {
    if handle == NONE || handle == NO_FILE {
        0x011c_26f0
    } else {
        ioinfo(e, handle)
    }
}

// Typed from 00ecc104
/// `fgets`, cdecl: buffer, count, stream. A null buffer with a count, a negative count or a null
/// stream is refused (`EINVAL`, the invalid-parameter report, null); a count of 0 answers null.
/// Otherwise, with the stream locked: a stream that is not a string (`_IOSTRG`) whose handle is in
/// a UTF-8/UTF-16 mode (+0x24 & 0x7f) or Unicode (& 0x80) is refused the same way. Else up to
/// `count - 1` characters are copied (from the buffer, `_filbuf` when the count goes negative)
/// through the first `\n`, and a zero added; an end or error before any character answers null
/// without a zero, after some ends the line. The stream is unlocked. Answers the buffer.
pub fn fgets(e: &mut Engine, buffer: Ptr, count: i32, stream: Ptr) -> Ptr {
    let (buffer, stream) = (buffer.addr(), stream.addr());
    if (buffer == 0 && count != 0) || count < 0 || stream == 0 {
        refuse(e);
        return Ptr::new(0);
    }
    if count == 0 {
        return Ptr::new(0);
    }
    lock(e, Ptr::new(stream));
    let mut result = buffer;
    if e.mem.u8(stream + FLAGS) & 0x40 == 0 {
        let handle = fileno(e, stream);
        if e.mem.u8(stream_ioinfo(e, handle) + MODE) & 0x7f != 0
            || e.mem.u8(stream_ioinfo(e, handle) + MODE) & 0x80 != 0
        {
            refuse(e);
            result = 0;
        }
    }
    if result != 0 {
        let mut at = buffer;
        let mut left = count;
        loop {
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
            let available = e.mem.u32(stream + COUNT).wrapping_sub(1);
            e.mem.set_u32(stream + COUNT, available);
            let character = if signed(available) < 0 {
                let c: i32 = typed_call!(
                    FAMILY,
                    0x00ed_c81f,
                    super::scanf::filbuf(e, Ptr::new(stream))
                );
                unsigned(c)
            } else {
                let from = e.mem.u32(stream);
                let c = u32::from(e.mem.u8(from));
                e.mem.set_u32(stream, from.wrapping_add(1));
                c
            };
            if character == NONE {
                if at == buffer {
                    result = 0;
                }
                break;
            }
            e.mem.set_u8(at, low_byte(character));
            at = at.wrapping_add(1);
            if low_byte(character) == b'\n' {
                break;
            }
        }
        if result != 0 {
            e.mem.set_u8(at, 0);
        }
    }
    unlock(e, Ptr::new(stream));
    Ptr::new(result)
}

// Typed from 00ecc5f8
/// `strtok_s`, cdecl: string, delimiters, context. A null context or delimiters, or a null string
/// with a null `*context`, is refused (`EINVAL`, the invalid-parameter report, null). Otherwise the
/// delimiters (with their zero) go into a 256-bit map; the scan starts at the string (or
/// `*context`), skips delimiters, then runs to the next delimiter, which becomes a zero and is
/// stepped over, or to the end. `*context` gets where the scan stopped; the answer is the token's
/// start, or null when the token is empty.
pub fn strtok_s(e: &mut Engine, string: Ptr, delimiters: Ptr, context: Ptr) -> Ptr {
    let context = context.addr();
    let mut delimiter = delimiters.addr();
    if context == 0 || delimiter == 0 || (string.addr() == 0 && e.mem.u32(context) == 0) {
        refuse(e);
        return Ptr::new(0);
    }
    let mut map = [0u8; 32];
    loop {
        let d = e.mem.u8(delimiter);
        map[usize::from(d >> 3)] |= 1 << (d & 7);
        delimiter = delimiter.wrapping_add(1);
        if d == 0 {
            break;
        }
    }
    let in_map = |c: u8| map[usize::from(c >> 3)] & (1 << (c & 7)) != 0;
    let mut at = if string.addr() != 0 {
        string.addr()
    } else {
        e.mem.u32(context)
    };
    loop {
        let c = e.mem.u8(at);
        if !in_map(c) || c == 0 {
            break;
        }
        at = at.wrapping_add(1);
    }
    let start = at;
    while e.mem.u8(at) != 0 {
        if in_map(e.mem.u8(at)) {
            e.mem.set_u8(at, 0);
            at = at.wrapping_add(1);
            break;
        }
        at = at.wrapping_add(1);
    }
    e.mem.set_u32(context, at);
    Ptr::new(if start != at { start } else { 0 })
}

/// A handle out of range or not open as `_read` and `_lseek` refuse it: `_doserrno` 0, `EBADF`
/// and the invalid-parameter report.
fn bad_handle_reported(e: &mut Engine) {
    set_doserrno(e, 0);
    set_errno(e, EBADF);
    report(e);
}

// Typed from 00edcf0c
/// `_read`, cdecl: handle, buffer, count. -2 gives `_doserrno` 0, `EBADF` and -1; a handle out of
/// range or not open the same with the invalid-parameter report; a count above 0x7fffffff
/// `_doserrno` 0, `EINVAL` and the report, -1. Otherwise, with the handle locked
/// (`__lock_fhandle`), `_read_nolock` answers when it is still open (else `EBADF`, `_doserrno` 0,
/// -1), and the handle is unlocked.
pub fn read(e: &mut Engine, handle: u32, buffer: Ptr, count: u32) -> i32 {
    if handle == NO_FILE {
        set_doserrno(e, 0);
        set_errno(e, EBADF);
        return -1;
    }
    if !lowio::in_range(e, handle) || osfile(e, handle) & 1 == 0 {
        bad_handle_reported(e);
        return -1;
    }
    if count > 0x7fff_ffff {
        set_doserrno(e, 0);
        set_errno(e, EINVAL);
        report(e);
        return -1;
    }
    let _: u32 = typed_call!(FAMILY, 0x00ee_2ebc, lowio::lock_fhandle(e, handle));
    let result = if osfile(e, handle) & 1 != 0 {
        typed_call!(FAMILY, 0x00ed_c94a, read_nolock(e, handle, buffer, count))
    } else {
        set_errno(e, EBADF);
        set_doserrno(e, 0);
        -1
    };
    typed_call!(FAMILY, 0x00ee_2f5c, lowio::unlock_fhandle(e, handle));
    result
}

/// `_read_nolock`'s refusal: `_doserrno` 0, `EINVAL`, the invalid-parameter report and -1.
fn read_refused(e: &mut Engine) -> i32 {
    set_doserrno(e, 0);
    set_errno(e, EINVAL);
    report(e);
    -1
}

/// `ReadFile(the handle's osfhnd, at, count, count_slot, null)`: whether it succeeded and the
/// count it stored.
fn read_os(e: &mut Engine, handle: u32, at: u32, count: u32, count_slot: u32) -> (u32, u32) {
    let os = e.mem.u32(ioinfo(e, handle));
    let ok = e
        .call(READ_FILE, &args![os, at, count, count_slot, 0u32])
        .u32();
    (ok, e.mem.u32(count_slot))
}

/// The look-ahead read after a CR at the end of the data (`size` bytes into `peek_slot`): false
/// when it failed with a Windows error or read nothing.
fn read_look_ahead(
    e: &mut Engine,
    handle: u32,
    peek_slot: u32,
    size: u32,
    count_slot: u32,
) -> bool {
    let (ok, _) = read_os(e, handle, peek_slot, size, count_slot);
    if ok == 0 && last_error(e) != 0 {
        return false;
    }
    e.mem.u32(count_slot) != 0
}

// Typed from 00edc94a
/// `_read_nolock`, cdecl: handle, buffer, count. -2 gives `_doserrno` 0, `EBADF` and -1; a handle
/// out of range or not open the same with the invalid-parameter report. A count above 0x7fffffff,
/// a null buffer, or an odd count in UTF-8 (mode 1, +0x24 bits 0-6 sign-extended) or UTF-16 (mode
/// 2) is refused (`_doserrno` 0, `EINVAL`, the report, -1). A count of 0 or a handle at its end
/// (`FEOFLAG`) answers 0. UTF-8 reads into a `__malloc_crt` buffer of half the count (at least 4;
/// none: `ENOMEM`, `_doserrno` 8, -1) and records the position at +0x28; the others read straight
/// into the buffer (UTF-16 with the count made even). A pipe or device first gives back its
/// look-ahead bytes; then `ReadFile`: a failure, or a count read that is negative or above the
/// count asked, maps `GetLastError` (`ERROR_ACCESS_DENIED`: `EBADF`, `_doserrno` 5, -1;
/// `ERROR_BROKEN_PIPE`: 0; else `_dosmaperr`, -1). A binary handle answers the bytes read; a text
/// one is turned as the module says, and a UTF-8 buffer freed at the end.
pub fn read_nolock(e: &mut Engine, handle: u32, buffer: Ptr, count: u32) -> i32 {
    let buffer = buffer.addr();
    if handle == NO_FILE {
        set_doserrno(e, 0);
        set_errno(e, EBADF);
        return -1;
    }
    if !lowio::in_range(e, handle) {
        bad_handle_reported(e);
        return -1;
    }
    let flags = osfile(e, handle);
    if flags & 1 == 0 {
        bad_handle_reported(e);
        return -1;
    }
    if count > 0x7fff_ffff {
        return read_refused(e);
    }
    if count == 0 || flags & 2 != 0 {
        return 0;
    }
    if buffer == 0 {
        return read_refused(e);
    }
    let mode = i8::from_ne_bytes([e.mem.u8(ioinfo(e, handle) + MODE) << 1]) >> 1;
    let mut size = count;
    let work = match mode {
        1 => {
            if count & 1 != 0 {
                return read_refused(e);
            }
            size = (count >> 1).max(4);
            let work = e.call(MALLOC_CRT, &args![size]).u32();
            if work == 0 {
                set_errno(e, ENOMEM);
                set_doserrno(e, 8);
                return -1;
            }
            let position: u64 = typed_call!(
                FAMILY,
                0x00ee_1fa7,
                lowio::lseeki64_nolock(e, handle, 0u32, 0u32, 1u32)
            );
            let entry = ioinfo(e, handle);
            let (low, high) = words(position);
            e.mem.set_u32(entry + START, low);
            e.mem.set_u32(entry + START + 4, high);
            work
        }
        2 => {
            if count & 1 != 0 {
                return read_refused(e);
            }
            size = count & !1;
            buffer
        }
        _ => buffer,
    };
    let (total, result) = e.with_stack(8, |e, slots| {
        let count_slot = slots.addr();
        let read = Read {
            handle,
            buffer,
            count,
            work,
            mode,
            count_slot,
            peek_slot: count_slot + 4,
        };
        read.past_checks(e, size)
    });
    if work != buffer {
        e.call(FREE, &args![work]);
    }
    if result == COUNTED {
        signed(total)
    } else {
        result
    }
}

/// One `_read_nolock` past its checks: the handle, the caller's buffer and count, the buffer read
/// into (the caller's, or the UTF-8 one), the mode, and the two stack words (the count `ReadFile`
/// stores and the look-ahead character).
struct Read {
    handle: u32,
    buffer: u32,
    count: u32,
    work: u32,
    mode: i8,
    count_slot: u32,
    peek_slot: u32,
}

impl Read {
    /// A look-ahead byte at +`offset` of the entry given back into `at` while there is room:
    /// whether one was (`pipech` 0xA marks none).
    fn give_back(&self, e: &Engine, offset: u32, at: &mut u32, size: &mut u32) -> bool {
        let c = e.mem.u8(ioinfo(e, self.handle) + offset);
        if c == 0xa || *size == 0 {
            return false;
        }
        e.mem.set_u8(*at, c);
        *at = at.wrapping_add(1);
        *size = size.wrapping_sub(1);
        e.mem.set_u8(ioinfo(e, self.handle) + offset, 0xa);
        true
    }

    /// `_read_nolock` from the look-ahead bytes on: the count and the result word (-2 for "answer
    /// the count", else the answer).
    fn past_checks(&self, e: &mut Engine, mut size: u32) -> (u32, i32) {
        let handle = self.handle;
        let mut total = 0u32;
        let mut at = self.work;
        if osfile(e, handle) & 0x48 != 0 && self.give_back(e, PIPECH, &mut at, &mut size) {
            total = 1;
            if self.mode != 0 && self.give_back(e, PIPECH2, &mut at, &mut size) {
                total = 2;
                if self.mode == 1 && self.give_back(e, PIPECH3, &mut at, &mut size) {
                    total = 3;
                }
            }
        }
        let (ok, got) = read_os(e, handle, at, size, self.count_slot);
        if ok == 0 || signed(got) < 0 || got > size {
            let error = last_error(e);
            if error == 5 {
                set_errno(e, EBADF);
                set_doserrno(e, 5);
                return (total, -1);
            }
            if error == 0x6d {
                return (total, 0);
            }
            dosmaperr(e, error);
            return (total, -1);
        }
        total = total.wrapping_add(got);
        if osfile(e, handle) & 0x80 == 0 {
            return (total, COUNTED);
        }
        let first_lf = got != 0
            && if self.mode == 2 {
                e.mem.u16(self.work) == 0xa
            } else {
                e.mem.u8(self.work) == 0xa
            };
        let flags = osfile(e, handle);
        set_osfile(e, handle, if first_lf { flags | 4 } else { flags & 0xfb });
        let end = self.work.wrapping_add(total);
        if self.mode == 2 {
            return (self.text_utf16(e, end), COUNTED);
        }
        let to = self.text_bytes(e, end);
        let kept = to.wrapping_sub(self.work);
        if self.mode != 1 || kept == 0 {
            return (kept, COUNTED);
        }
        self.utf8(e, to, kept)
    }

    /// Ctrl-Z: a file gets `FEOFLAG` (2) and false; a device true, as it keeps the character.
    fn ctrl_z_kept(&self, e: &Engine) -> bool {
        let flags = osfile(e, self.handle);
        if flags & 0x40 == 0 {
            set_osfile(e, self.handle, flags | 2);
            false
        } else {
            true
        }
    }

    /// The text pass on bytes from the work buffer to `end`: where the kept bytes end.
    fn text_bytes(&self, e: &mut Engine, end: u32) -> u32 {
        let handle = self.handle;
        let mut from = self.work;
        let mut to = self.work;
        while from < end {
            let c = e.mem.u8(from);
            if c == 0x1a {
                if self.ctrl_z_kept(e) {
                    e.mem.set_u8(to, c);
                    to = to.wrapping_add(1);
                }
                break;
            }
            if c != 0xd {
                e.mem.set_u8(to, c);
                to = to.wrapping_add(1);
                from = from.wrapping_add(1);
                continue;
            }
            if from < end.wrapping_sub(1) {
                if e.mem.u8(from.wrapping_add(1)) == 0xa {
                    from = from.wrapping_add(2);
                    e.mem.set_u8(to, 0xa);
                } else {
                    from = from.wrapping_add(1);
                    e.mem.set_u8(to, 0xd);
                }
                to = to.wrapping_add(1);
                continue;
            }
            from = from.wrapping_add(1);
            if !read_look_ahead(e, handle, self.peek_slot, 1, self.count_slot) {
                e.mem.set_u8(to, 0xd);
                to = to.wrapping_add(1);
                continue;
            }
            let peek = e.mem.u8(self.peek_slot);
            if osfile(e, handle) & 0x48 != 0 {
                if peek == 0xa {
                    e.mem.set_u8(to, 0xa);
                } else {
                    e.mem.set_u8(to, 0xd);
                    e.mem.set_u8(ioinfo(e, handle) + PIPECH, peek);
                }
                to = to.wrapping_add(1);
            } else if to == self.work && peek == 0xa {
                e.mem.set_u8(to, 0xa);
                to = to.wrapping_add(1);
            } else {
                seek_back(e, handle, NONE);
                if peek != 0xa {
                    e.mem.set_u8(to, 0xd);
                    to = to.wrapping_add(1);
                }
            }
        }
        to
    }

    /// The text pass on 16-bit units from the work buffer to `end`: the bytes kept.
    fn text_utf16(&self, e: &mut Engine, end: u32) -> u32 {
        let handle = self.handle;
        let mut from = self.work;
        let mut to = self.work;
        while from < end {
            let c = e.mem.u16(from);
            if c == 0x1a {
                if self.ctrl_z_kept(e) {
                    e.mem.set_u16(to, c);
                    to = to.wrapping_add(2);
                }
                break;
            }
            if c != 0xd {
                e.mem.set_u16(to, c);
                to = to.wrapping_add(2);
                from = from.wrapping_add(2);
                continue;
            }
            if from < end.wrapping_sub(2) {
                if e.mem.u16(from.wrapping_add(2)) == 0xa {
                    from = from.wrapping_add(4);
                    e.mem.set_u16(to, 0xa);
                } else {
                    from = from.wrapping_add(2);
                    e.mem.set_u16(to, 0xd);
                }
                to = to.wrapping_add(2);
                continue;
            }
            from = from.wrapping_add(2);
            if !read_look_ahead(e, handle, self.peek_slot, 2, self.count_slot) {
                e.mem.set_u16(to, 0xd);
                to = to.wrapping_add(2);
                continue;
            }
            let peek = e.mem.u16(self.peek_slot);
            if osfile(e, handle) & 0x48 != 0 {
                if peek == 0xa {
                    e.mem.set_u16(to, 0xa);
                } else {
                    e.mem.set_u16(to, 0xd);
                    let entry = ioinfo(e, handle);
                    e.mem.set_u8(entry + PIPECH, e.mem.u8(self.peek_slot));
                    let entry = ioinfo(e, handle);
                    e.mem.set_u8(entry + PIPECH2, e.mem.u8(self.peek_slot + 1));
                    e.mem.set_u8(ioinfo(e, handle) + PIPECH3, 0xa);
                }
                to = to.wrapping_add(2);
            } else if to == self.work && peek == 0xa {
                e.mem.set_u16(to, 0xa);
                to = to.wrapping_add(2);
            } else {
                seek_back(e, handle, 0xffff_fffe);
                if peek != 0xa {
                    e.mem.set_u16(to, 0xd);
                    to = to.wrapping_add(2);
                }
            }
        }
        to.wrapping_sub(self.work)
    }

    /// The trail-byte count of `lead` from the UTF-8 table, sign-extended.
    fn trail(e: &Engine, lead: u8) -> i32 {
        i32::from(i8::from_ne_bytes([e
            .mem
            .u8(UTF8_TRAIL_BYTES + u32::from(lead))]))
    }

    /// The UTF-8 end: an incomplete sequence cut off the end of the `kept` bytes ending at `to`
    /// (kept as look-ahead on a pipe or device, read again on a file), the rest converted into the
    /// caller's buffer.
    fn utf8(&self, e: &mut Engine, to: u32, kept: u32) -> (u32, i32) {
        let handle = self.handle;
        let mut last = to.wrapping_sub(1);
        let c = e.mem.u8(last);
        let stop = if c < 0x80 {
            last.wrapping_add(1)
        } else {
            let mut length = 1i32;
            let mut lead = c;
            while e.mem.u8(UTF8_TRAIL_BYTES + u32::from(lead)) == 0 {
                if length > 4 || last < self.work {
                    break;
                }
                last = last.wrapping_sub(1);
                lead = e.mem.u8(last);
                length += 1;
            }
            let lead = e.mem.u8(last);
            let trail = Self::trail(e, lead);
            if trail == 0 {
                set_errno(e, EILSEQ);
                return (kept, -1);
            }
            if trail + 1 == length {
                last.wrapping_add(unsigned(length))
            } else if osfile(e, handle) & 0x48 != 0 {
                let mut at = last.wrapping_add(1);
                e.mem.set_u8(ioinfo(e, handle) + PIPECH, lead);
                if length >= 2 {
                    let b = e.mem.u8(at);
                    e.mem.set_u8(ioinfo(e, handle) + PIPECH2, b);
                    at = at.wrapping_add(1);
                }
                if length == 3 {
                    let b = e.mem.u8(at);
                    e.mem.set_u8(ioinfo(e, handle) + PIPECH3, b);
                    at = at.wrapping_add(1);
                }
                at.wrapping_sub(unsigned(length))
            } else {
                seek_back(e, handle, unsigned(length).wrapping_neg());
                last
            }
        };
        let bytes = stop.wrapping_sub(self.work);
        let characters = e
            .call(
                MULTI_BYTE_TO_WIDE_CHAR,
                &args![
                    0xfde9u32,
                    0u32,
                    self.work,
                    bytes,
                    self.buffer,
                    self.count >> 1
                ],
            )
            .u32();
        if characters == 0 {
            let error = last_error(e);
            dosmaperr(e, error);
            return (kept, -1);
        }
        let entry = ioinfo(e, handle);
        e.mem
            .set_u32(entry + CONVERTED, u32::from(characters != bytes));
        (characters.wrapping_add(characters), COUNTED)
    }
}

// Typed from 00edd07e
/// `_lseek`, cdecl: handle, offset, origin. -2 gives `_doserrno` 0, `EBADF` and -1; a handle out of
/// range or not open the same with the invalid-parameter report. Otherwise, with the handle locked,
/// `_lseek_nolock` answers when it is still open (else `EBADF`, `_doserrno` 0, -1), and the handle
/// is unlocked.
pub fn lseek(e: &mut Engine, handle: u32, offset: u32, origin: u32) -> u32 {
    if handle == NO_FILE {
        set_doserrno(e, 0);
        set_errno(e, EBADF);
        return NONE;
    }
    if !lowio::in_range(e, handle) || osfile(e, handle) & 1 == 0 {
        bad_handle_reported(e);
        return NONE;
    }
    let _: u32 = typed_call!(FAMILY, 0x00ee_2ebc, lowio::lock_fhandle(e, handle));
    let result = if osfile(e, handle) & 1 != 0 {
        typed_call!(
            FAMILY,
            0x00ed_d009,
            lowio::lseek_nolock(e, handle, offset, origin)
        )
    } else {
        set_errno(e, EBADF);
        set_doserrno(e, 0);
        NONE
    };
    typed_call!(FAMILY, 0x00ee_2f5c, lowio::unlock_fhandle(e, handle));
    result
}

/// `_lseek(handle, offset, origin)`.
fn seek(e: &mut Engine, handle: u32, offset: u32, origin: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_d07e, lseek(e, handle, offset, origin))
}

/// The `\n` bytes from `from` up to `end`.
fn newlines(e: &Engine, from: u32, end: u32) -> u32 {
    let mut count = 0u32;
    let mut at = from;
    while at < end {
        if e.mem.u8(at) == b'\n' {
            count = count.wrapping_add(1);
        }
        at = at.wrapping_add(1);
    }
    count
}

// Typed from 00ecb3c5
/// `_ftell_nolock`, cdecl: the stream. A null stream is refused (`EINVAL`, the invalid-parameter
/// report, -1). A negative count is cleared; the handle's position (`_lseek(handle, 0, SEEK_CUR)`)
/// negative answers -1. A stream without a buffer in use answers the position less the count.
/// Otherwise the offset in the buffer, plus one per `\n` before the pointer for a text handle of a
/// read or write stream; a stream that is neither and not `_IORW` gives `EINVAL` and -1. At
/// position 0 that offset answers. A read stream with nothing buffered answers the position; with
/// bytes buffered the position less what the buffer read, for a text handle counted at the end of
/// the file (`SEEK_END` equal to the position) with a `\n` each and one more for `_IOCTRLZ`, else
/// (the position put back with `SEEK_SET`, -1 on failure) 0x200 or the buffer size and one more
/// for `FCRLF`; plus the offset.
pub fn ftell_nolock(e: &mut Engine, stream: Ptr) -> u32 {
    let s = stream.addr();
    if s == 0 {
        refuse(e);
        return NONE;
    }
    let handle = fileno(e, s);
    if signed(e.mem.u32(s + COUNT)) < 0 {
        e.mem.set_u32(s + COUNT, 0);
    }
    let mut position = seek(e, handle, 0, 1);
    if signed(position) < 0 {
        return NONE;
    }
    let flag = e.mem.u32(s + FLAGS);
    if flag & 0x108 == 0 {
        return position.wrapping_sub(e.mem.u32(s + COUNT));
    }
    let ptr = e.mem.u32(s);
    let base = e.mem.u32(s + BASE);
    let mut offset = ptr.wrapping_sub(base);
    if flag & 3 != 0 {
        if osfile(e, handle) & 0x80 != 0 {
            offset = offset.wrapping_add(newlines(e, base, ptr));
        }
    } else if flag & 0x80 == 0 {
        set_errno(e, EINVAL);
        return NONE;
    }
    if position == 0 {
        return offset;
    }
    if e.mem.u8(s + FLAGS) & 1 != 0 {
        let count = e.mem.u32(s + COUNT);
        if count == 0 {
            offset = 0;
        } else {
            let mut read = ptr.wrapping_sub(base).wrapping_add(count);
            if osfile(e, handle) & 0x80 != 0 {
                if seek(e, handle, 0, 2) == position {
                    let start = e.mem.u32(s + BASE);
                    read = read.wrapping_add(newlines(e, start, read.wrapping_add(start)));
                    if e.mem.u32(s + FLAGS) & 0x2000 != 0 {
                        read = read.wrapping_add(1);
                    }
                } else {
                    if signed(seek(e, handle, position, 0)) < 0 {
                        return NONE;
                    }
                    let flag = e.mem.u32(s + FLAGS);
                    read = if read > 0x200 || flag & 8 == 0 || flag & 0x400 != 0 {
                        e.mem.u32(s + BUFFER_SIZE)
                    } else {
                        0x200
                    };
                    if osfile(e, handle) & 4 != 0 {
                        read = read.wrapping_add(1);
                    }
                }
            }
            position = position.wrapping_sub(read);
        }
    }
    offset.wrapping_add(position)
}

// Typed from 00ecb562
/// `ftell`, cdecl: the stream. A null stream is refused (`EINVAL`, the invalid-parameter report,
/// -1); otherwise `_ftell_nolock` with the stream locked.
pub fn ftell(e: &mut Engine, stream: Ptr) -> u32 {
    if stream.addr() == 0 {
        refuse(e);
        return NONE;
    }
    lock(e, stream);
    let result = typed_call!(FAMILY, 0x00ec_b3c5, ftell_nolock(e, stream));
    unlock(e, stream);
    result
}

// Typed from 00ecb5d0
/// `_fseek_nolock`, cdecl: stream, offset, origin. A stream that is not read, write or `_IORW`
/// gives `EINVAL` and -1. Otherwise `_IOEOF` is cleared, `SEEK_CUR` becomes `SEEK_SET` from
/// `_ftell_nolock`, the stream is flushed (`_flush`); an `_IORW` stream loses its read/write bits,
/// a read stream with its own buffer (`_IOMYBUF`, not `_IOSETVBUF`) gets the buffer size 0x200;
/// then `_lseek` on its handle: 0, or -1 when that failed.
pub fn fseek_nolock(e: &mut Engine, stream: Ptr, offset: u32, origin: u32) -> u32 {
    let s = stream.addr();
    let flag = e.mem.u32(s + FLAGS);
    if flag & 0x83 == 0 {
        set_errno(e, EINVAL);
        return NONE;
    }
    e.mem.set_u32(s + FLAGS, flag & !0x10);
    let (mut offset, mut origin) = (offset, origin);
    if origin == 1 {
        let here = typed_call!(FAMILY, 0x00ec_b3c5, ftell_nolock(e, stream));
        offset = offset.wrapping_add(here);
        origin = 0;
    }
    let _: i32 = typed_call!(FAMILY, 0x00ec_d8e6, super::stdio::flush(e, stream));
    let flag = e.mem.u32(s + FLAGS);
    if flag & 0x80 != 0 {
        e.mem.set_u32(s + FLAGS, flag & !3);
    } else if flag & 1 != 0 && flag & 8 != 0 && flag & 0x400 == 0 {
        e.mem.set_u32(s + BUFFER_SIZE, 0x200);
    }
    let handle = fileno(e, s);
    let position = seek(e, handle, offset, origin);
    u32::from(position != NONE).wrapping_sub(1)
}

// Typed from 00ecb65a
/// `fseek`, cdecl: stream, offset, origin. A null stream or an origin other than 0, 1 and 2 is
/// refused (`EINVAL`, the invalid-parameter report, -1); otherwise `_fseek_nolock` with the stream
/// locked.
pub fn fseek(e: &mut Engine, stream: Ptr, offset: u32, origin: u32) -> u32 {
    if stream.addr() == 0 || origin > 2 {
        refuse(e);
        return NONE;
    }
    lock(e, stream);
    let result = typed_call!(FAMILY, 0x00ec_b5d0, fseek_nolock(e, stream, offset, origin));
    unlock(e, stream);
    result
}

/// `memset(at, 0, size)` unless the size is -1 (unknown), as `fread_s` clears a destination.
fn clear(e: &mut Engine, at: u32, size: u32) {
    if size != NONE {
        let _: u32 = typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, at, 0u32, size));
    }
}

// Typed from 00ecb108
/// `_fread_nolock_s`, cdecl: destination, its size, element size, count, stream. A zero element
/// size or count answers 0; a null destination, or a null stream or a count above `0xffffffff /
/// element size` (the destination cleared first unless its size is -1), is refused (`EINVAL`, the
/// invalid-parameter report, 0). Otherwise `element size * count` bytes come from the stream's
/// buffer while it holds some (`memcpy_s`; a negative count is an error), else straight from the
/// handle in whole buffer sizes (at most 0x7fffffff; `_read`) when at least that many are left,
/// else a byte at a time through `_filbuf`. More than the destination holds clears it (unless its
/// size is -1) with `ERANGE`, the report and 0. An end of file sets `_IOEOF`, an error `_IOERR`;
/// both answer the whole elements read. All of it read answers the count.
pub fn fread_nolock_s(
    e: &mut Engine,
    destination: Ptr,
    size: u32,
    element: u32,
    count: u32,
    stream: Ptr,
) -> u32 {
    let start = destination.addr();
    let s = stream.addr();
    if element == 0 || count == 0 {
        return 0;
    }
    if start == 0 {
        refuse(e);
        return 0;
    }
    if s == 0 || count > NONE / element {
        clear(e, start, size);
        refuse(e);
        return 0;
    }
    let too_small = |e: &mut Engine| {
        clear(e, start, size);
        set_errno(e, ERANGE);
        report(e);
        0u32
    };
    let total = element.wrapping_mul(count);
    let mut left = total;
    let mut at = start;
    let mut room = size;
    let mut buffer_size = if e.mem.u32(s + FLAGS) & 0x10c != 0 {
        e.mem.u32(s + BUFFER_SIZE)
    } else {
        0x1000
    };
    if total == 0 {
        return count;
    }
    let partial = |left: u32| total.wrapping_sub(left) / element;
    while left != 0 {
        let buffered = e.mem.u32(s + COUNT);
        if e.mem.u32(s + FLAGS) & 0x10c != 0 && buffered != 0 {
            if signed(buffered) < 0 {
                set_flags(e, s, 0x20);
                return partial(left);
            }
            let n = left.min(buffered);
            if n > room {
                return too_small(e);
            }
            let from = e.mem.u32(s);
            let _: u32 = typed_call!(
                FAMILY,
                0x00ec_7c66,
                mem::memcpy_s(e, Ptr::new(at), room, Ptr::new(from), n)
            );
            let available = e.mem.u32(s + COUNT).wrapping_sub(n);
            e.mem.set_u32(s + COUNT, available);
            let pointer = e.mem.u32(s).wrapping_add(n);
            e.mem.set_u32(s, pointer);
            at = at.wrapping_add(n);
            left = left.wrapping_sub(n);
            room = room.wrapping_sub(n);
        } else if left >= buffer_size {
            let most = left.min(0x7fff_ffff);
            let n = if buffer_size != 0 {
                most - most % buffer_size
            } else {
                most
            };
            if n > room {
                return too_small(e);
            }
            let handle = fileno(e, s);
            let got: i32 = typed_call!(FAMILY, 0x00ed_cf0c, read(e, handle, Ptr::new(at), n));
            let got = unsigned(got);
            if got == 0 {
                set_flags(e, s, 0x10);
                return partial(left);
            }
            if got == NONE {
                set_flags(e, s, 0x20);
                return partial(left);
            }
            at = at.wrapping_add(got);
            left = left.wrapping_sub(got);
            room = room.wrapping_sub(got);
        } else {
            let character: i32 =
                typed_call!(FAMILY, 0x00ed_c81f, super::scanf::filbuf(e, Ptr::new(s)));
            let character = unsigned(character);
            if character == NONE {
                return partial(left);
            }
            if room == 0 {
                return too_small(e);
            }
            e.mem.set_u8(at, low_byte(character));
            at = at.wrapping_add(1);
            buffer_size = e.mem.u32(s + BUFFER_SIZE);
            left = left.wrapping_sub(1);
            room = room.wrapping_sub(1);
        }
    }
    count
}

// Typed from 00ecb312
/// `fread_s`, cdecl: destination, its size, element size, count, stream. A zero element size or
/// count answers 0; a null stream clears the destination (unless its size is -1) and is refused
/// (`EINVAL`, the invalid-parameter report, 0). Otherwise `_fread_nolock_s` with the stream locked.
pub fn fread_s(
    e: &mut Engine,
    destination: Ptr,
    size: u32,
    element: u32,
    count: u32,
    stream: Ptr,
) -> u32 {
    if element == 0 || count == 0 {
        return 0;
    }
    if stream.addr() == 0 {
        clear(e, destination.addr(), size);
        refuse(e);
        return 0;
    }
    lock(e, stream);
    let result = typed_call!(
        FAMILY,
        0x00ec_b108,
        fread_nolock_s(e, destination, size, element, count, stream)
    );
    unlock(e, stream);
    result
}

// Typed from 00ecb3a8
/// `fread`, cdecl: destination, element size, count, stream: `fread_s` with the destination size
/// -1.
pub fn fread(e: &mut Engine, destination: Ptr, element: u32, count: u32, stream: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00ec_b312,
        fread_s(e, destination, NONE, element, count, stream)
    )
}

/// `stdout`: `__iob_func() + 0x20`.
fn stdout(e: &mut Engine) -> Ptr {
    let iob: Ptr = typed_call!(FAMILY, 0x00ec_df44, super::crt_a::iob_func(e));
    Ptr::new(iob.addr().wrapping_add(0x20))
}

/// `printf` itself: the format and the argument words. A null format is refused (`EINVAL`, the
/// invalid-parameter report, -1). Otherwise `stdout` (`__iob_func() + 0x20`, asked again at each
/// step, as the exe does) is locked (`_lock_file2(1, ..)`), given a temporary buffer (`_stbuf`),
/// written with `_output_l(stdout, format, NULL, the arguments)`, the buffer taken back (`_ftbuf`)
/// and unlocked; answers `_output_l`'s count. The argument words go to the stack as the `va_list`.
pub fn printf(e: &mut Engine, format: Ptr, arguments: &[u32]) -> i32 {
    if format.addr() == 0 {
        refuse(e);
        return -1;
    }
    let stream = stdout(e);
    typed_call!(
        FAMILY,
        0x00ec_e05c,
        super::stdio::lock_file2(e, 1i32, stream)
    );
    let stream = stdout(e);
    let flag: u32 = typed_call!(FAMILY, 0x00ed_7d48, super::stream::stbuf(e, stream));
    let size = 4 * u32::try_from(arguments.len().max(1)).expect("printf: too many words");
    let result = e.with_stack(size, |e, list| {
        let mut at = list.addr();
        for word in arguments {
            e.mem.set_u32(at, *word);
            at += 4;
        }
        let stream = stdout(e);
        typed_call!(
            FAMILY,
            0x00ed_2f21,
            super::output::output_l(e, stream, format, 0u32, list.addr())
        )
    });
    let stream = stdout(e);
    typed_call!(FAMILY, 0x00ed_7de4, super::stream::ftbuf(e, flag, stream));
    let stream = stdout(e);
    typed_call!(
        FAMILY,
        0x00ec_e0ca,
        super::stdio::unlock_file2(e, 1i32, stream)
    );
    result
}

// Typed from 00ec9d4a
/// `printf`, cdecl and variadic: the format, then however many argument words the caller pushed
/// ([`printf`]).
pub fn printf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    printf(e, Ptr::new(words[0]), &words[1..]).into_ret()
}

// Typed from 00ec862c
/// `rename`, cdecl: old name, new name. `MoveFileA(old, new)`; when it fails, `GetLastError()` is
/// the error, else 0. A nonzero error goes through `_dosmaperr` and answers -1; otherwise 0.
pub fn rename(e: &mut Engine, old: Ptr, new: Ptr) -> i32 {
    let moved = e.call(MOVE_FILE_A, &args![old, new]).u32();
    let error = if moved == 0 { last_error(e) } else { 0 };
    if error != 0 {
        dosmaperr(e, error);
        return -1;
    }
    0
}

// Typed from 00ecc244
/// The `__finally` block of `fgets` (`00ecc104`, which runs the same unlock inline): on `fgets`'s
/// frame with the stream in `ESI` (the one word here), `_unlock_file(stream)`.
pub fn fgets_finally(e: &mut Engine, stream: Ptr) {
    unlock(e, stream);
}

// Typed from 00ec997b
/// The `__finally` block of `fclose` (`00ec9907`, overridable, which runs the same unlock inline):
/// on `fclose`'s frame with the stream in `ESI` (the one word here), `_unlock_file(stream)`.
pub fn fclose_finally(e: &mut Engine, stream: Ptr) {
    unlock(e, stream);
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_862c, rename(Ptr, Ptr) -> i32),
        entry!(0x00ec_997b, fclose_finally(Ptr)),
        entry!(0x00ec_9a5e, fopen_s(Ptr, Ptr, Ptr) -> u32),
        (0x00ec_9d4a, printf_entry as AbiFn),
        entry!(0x00ec_b108, fread_nolock_s(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x00ec_b312, fread_s(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x00ec_b3a8, fread(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00ec_b3c5, ftell_nolock(Ptr) -> u32),
        entry!(0x00ec_b562, ftell(Ptr) -> u32),
        entry!(0x00ec_b5d0, fseek_nolock(Ptr, u32, u32) -> u32),
        entry!(0x00ec_b65a, fseek(Ptr, u32, u32) -> u32),
        entry!(0x00ec_c104, fgets(Ptr, i32, Ptr) -> Ptr),
        entry!(0x00ec_c244, fgets_finally(Ptr)),
        entry!(0x00ec_c5f8, strtok_s(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ec_dacc, feof(Ptr) -> u32),
        entry!(0x00ed_c94a, read_nolock(u32, Ptr, u32) -> i32),
        entry!(0x00ed_cf0c, read(u32, Ptr, u32) -> i32),
        entry!(0x00ed_d07e, lseek(u32, u32, u32) -> u32),
    ]
}
