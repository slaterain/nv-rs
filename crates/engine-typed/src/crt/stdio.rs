//! The C runtime's streams (`FILE`): opening, writing, flushing, closing, locking, `fprintf`,
//! `_vsnprintf` and `_access` (LIBCMT's `fopen.c`, `fclose.c`, `fwrite.c`, `fflush.c`, `_file.c`,
//! `fprintf.c`, `vsnprint.c`, `access.c`).
//!
//! A stream is LIBCMT's `FILE`: the pointer (+0), the count left in its buffer (+4), the buffer's
//! base (+8), the flags (+0xc), the handle (+0x10), the buffer size (+0x18), a temporary file's
//! name (+0x1c) and, outside the static `_iob` table, its own critical section (+0x20).
//!
//! `fclose` (`00ec9907`) is overridable (`data/overridable.tsv`: ModLimitFix and nv-rs's direct
//! file access replace it), so nothing here calls it, and `free` (`00ecd291`, HeapReplacer's) is
//! called by address. The structured exception frames of `fprintf`, `fclose`, `_fsopen` and
//! `fwrite` are not modelled: their `__finally` unlock runs inline, as in the translation, and so
//! does the one `_fsopen` reaches through `__local_unwind4` for an empty path. The low-level I/O
//! (`_fileno`, `_write`, `_close`, `_freebuf`, `_getstream`, `_openfile`, `_stbuf`, `_ftbuf`,
//! `_output_l`, `_flsbuf`, `_vsnprintf_l`), the locks (`_lock`, `_unlock`), the error routines and
//! the Windows imports are called by address.

use super::{math, mem, signed, unsigned, FAMILY};
use engine_core::abi::{Ret, RetVal};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The invalid-parameter report (`00ec7c30`, cdecl, five words), `__doserrno` (`00ec85f6`) and
/// `_dosmaperr` (`00ec8609`, cdecl: the Windows error).
const INVALID_PARAMETER: u32 = 0x00ec_7c30;
const DOSERRNO: u32 = 0x00ec_85f6;
const DOSMAPERR: u32 = 0x00ec_8609;
/// `_lock` (`00eddf39`) and `_unlock` (`00edde5f`), cdecl: the lock number.
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
/// `EnterCriticalSection` and `LeaveCriticalSection` (KERNEL32 import slots).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// `GetFileAttributesA` and `GetLastError` (KERNEL32 import slots).
const GET_FILE_ATTRIBUTES: u32 = 0x00fd_f160;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `_fileno` (`00ed806c`), `_write` (`00edc743`: handle, buffer, count), `_close` (`00ed813a`),
/// `_freebuf` (`00ed8207`) and `free` (`00ecd291`, overridable).
const FILENO: u32 = 0x00ed_806c;
const WRITE: u32 = 0x00ed_c743;
const CLOSE: u32 = 0x00ed_813a;
const FREEBUF: u32 = 0x00ed_8207;
const FREE: u32 = 0x00ec_d291;
/// `_getstream` (`00ed8501`: a free stream, locked, or 0) and `_openfile` (`00ed8238`: path,
/// mode, share flag, stream).
const GETSTREAM: u32 = 0x00ed_8501;
const OPENFILE: u32 = 0x00ed_8238;
/// `_stbuf` (`00ed7d48`: the stream, answers a flag), `_output_l` (`00ed2f21`: stream, format,
/// locale, argument list), `_ftbuf` (`00ed7de4`: the flag, the stream) and `_flsbuf`
/// (`00ed2d64`: the character, the stream).
const STBUF: u32 = 0x00ed_7d48;
const OUTPUT_L: u32 = 0x00ed_2f21;
const FTBUF: u32 = 0x00ed_7de4;
const FLSBUF: u32 = 0x00ed_2d64;
/// `_vsnprintf_l` (`00ecdd3e`: destination, count, format, locale, argument list).
const VSNPRINTF_L: u32 = 0x00ec_dd3e;

/// `_iob`, the standard streams' table: its first and last streams (0x20 bytes each).
const IOB_FIRST: u32 = 0x011c_1a08;
const IOB_LAST: u32 = 0x011c_1c68;
/// `__pioinfo` (64 pointers to blocks of 32 `ioinfo` entries of 0x40 bytes) and `__badioinfo`.
const PIOINFO: u32 = 0x0127_0960;
const BAD_IOINFO: u32 = 0x011c_26f0;
/// The `printf` `%n` permission word and the security cookie.
const PRINTF_COUNT_OUTPUT: u32 = 0x0126_fda8;
const SECURITY_COOKIE: u32 = 0x011c_16bc;

/// The stream's flags (`_flag`, +0xc).
const FLAGS: u32 = 0xc;
/// `EINVAL`, `EMFILE` and `EACCES`.
const EINVAL: u32 = 0x16;
const EMFILE: u32 = 0x18;
const EACCES: u32 = 0xd;

/// `errno` (`00ec85e3`) set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `errno` set to `EINVAL` and the invalid-parameter report with five zeros, as each refusal does.
fn refuse(e: &mut Engine) {
    set_errno(e, EINVAL);
    e.call(INVALID_PARAMETER, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
}

/// The stream's flags with `bits` set.
fn set_flags(e: &mut Engine, stream: u32, bits: u32) {
    let flags = e.mem.u32(stream + FLAGS) | bits;
    e.mem.set_u32(stream + FLAGS, flags);
}

/// The `ioinfo` entry of a handle as `fprintf` addresses it: `__badioinfo` for -1 and -2, else
/// the block (`SAR` by 5) and the low five bits times 0x40 in it, unchecked.
fn ioinfo(e: &Engine, handle: u32) -> u32 {
    if handle == 0xffff_ffff || handle == 0xffff_fffe {
        return BAD_IOINFO;
    }
    let block = e
        .mem
        .u32(PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4)));
    block.wrapping_add((handle & 0x1f) << 6)
}

/// The `_lock` number of a stream in `_iob` (0x10 and its index), or `None` for another stream.
fn iob_lock(stream: u32) -> Option<u32> {
    (IOB_FIRST..=IOB_LAST)
        .contains(&stream)
        .then(|| unsigned(signed(stream - IOB_FIRST) >> 5).wrapping_add(0x10))
}

/// `fprintf` itself: stream, format and the argument words. A null stream or format is refused
/// (`EINVAL`, the invalid-parameter report, -1) without locking. Otherwise, with the stream
/// locked: a stream that is not a string stream (no 0x40) whose handle's `ioinfo` entry has a
/// text mode (+0x24 & 0x7f) or the unicode bit (& 0x80) is refused the same way; else `_stbuf`,
/// `_output_l(stream, format, NULL, the arguments)`, whose answer is the result, and `_ftbuf`. The
/// argument words go to the stack as the `va_list`. The stream is then unlocked.
pub fn fprintf(e: &mut Engine, stream: Ptr, format: Ptr, arguments: &[u32]) -> i32 {
    let stream = stream.addr();
    if stream == 0 || format.addr() == 0 {
        refuse(e);
        return -1;
    }
    typed_call!(FAMILY, 0x00ec_e01b, lock_file(e, Ptr::new(stream)));
    let mut result = 0;
    if e.mem.u8(stream + FLAGS) & 0x40 == 0 {
        let handle = e.call(FILENO, &args![stream]).u32();
        if e.mem.u8(ioinfo(e, handle) + 0x24) & 0x7f != 0
            || e.mem.u8(ioinfo(e, handle) + 0x24) & 0x80 != 0
        {
            refuse(e);
            result = -1;
        }
    }
    if result == 0 {
        let flag = e.call(STBUF, &args![stream]).u32();
        let size = 4 * u32::try_from(arguments.len().max(1)).expect("fprintf: too many words");
        result = e.with_stack(size, |e, list| {
            let mut at = list.addr();
            for word in arguments {
                e.mem.set_u32(at, *word);
                at += 4;
            }
            e.call(OUTPUT_L, &args![stream, format, 0u32, list]).i32()
        });
        e.call(FTBUF, &args![flag, stream]);
    }
    typed_call!(FAMILY, 0x00ec_e08e, unlock_file(e, Ptr::new(stream)));
    result
}

// Typed from 00ec9774
/// `fprintf` (LIBCMT/fprintf.c), cdecl and variadic: stream, format, then however many argument
/// words the caller pushed ([`fprintf`]).
pub fn fprintf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    fprintf(e, Ptr::new(words[0]), Ptr::new(words[1]), &words[2..]).into_ret()
}

// Typed from 00ec9890
/// `_fclose_nolock` (LIBCMT/fclose.c), cdecl, the stream. A null stream is refused (`EINVAL`, the
/// invalid-parameter report, -1). A stream in use (read, write or read-write: flags & 0x83) is
/// flushed (`_flush`, whose answer is the result), its buffer freed (`_freebuf`) and its handle
/// closed (`_close` of `_fileno`); a failed close makes the result -1, else a temporary file's
/// name (+0x1c) is freed and cleared. The flags are cleared either way; an unused stream answers
/// -1.
pub fn fclose_nolock(e: &mut Engine, stream: Ptr) -> i32 {
    let stream = stream.addr();
    if stream == 0 {
        refuse(e);
        return -1;
    }
    let mut result = -1;
    if e.mem.u8(stream + FLAGS) & 0x83 != 0 {
        result = typed_call!(FAMILY, 0x00ec_d8e6, flush(e, Ptr::new(stream)));
        e.call(FREEBUF, &args![stream]);
        let handle = e.call(FILENO, &args![stream]).u32();
        if e.call(CLOSE, &args![handle]).i32() < 0 {
            result = -1;
        } else {
            let name = e.mem.u32(stream + 0x1c);
            if name != 0 {
                e.call(FREE, &args![name]);
                e.mem.set_u32(stream + 0x1c, 0);
            }
        }
    }
    e.mem.set_u32(stream + FLAGS, 0);
    result
}

// Typed from 00ec9907
/// `fclose` (LIBCMT/fclose.c), cdecl, the stream. A null stream is refused (`EINVAL`, the
/// invalid-parameter report, -1); a string stream (flags & 0x40) has its flags cleared and answers
/// -1. Otherwise `_fclose_nolock` answers, with the stream locked around it.
pub fn fclose(e: &mut Engine, stream: Ptr) -> i32 {
    let stream = stream.addr();
    if stream == 0 {
        refuse(e);
        return -1;
    }
    if e.mem.u8(stream + FLAGS) & 0x40 != 0 {
        e.mem.set_u32(stream + FLAGS, 0);
        return -1;
    }
    typed_call!(FAMILY, 0x00ec_e01b, lock_file(e, Ptr::new(stream)));
    let result = typed_call!(FAMILY, 0x00ec_9890, fclose_nolock(e, Ptr::new(stream)));
    typed_call!(FAMILY, 0x00ec_e08e, unlock_file(e, Ptr::new(stream)));
    result
}

// Typed from 00ec9983
/// `_fsopen` (LIBCMT/fopen.c), cdecl: path, mode, share flag. A null path or mode, or an empty
/// mode, is refused (`EINVAL`, the invalid-parameter report, null). Otherwise a stream comes from
/// `_getstream` (none: `EMFILE`, null). An empty path sets `EINVAL` and answers null; any other is
/// opened by `_openfile`, which answers. The stream is unlocked either way.
pub fn fsopen(e: &mut Engine, path: Ptr, mode: Ptr, share: u32) -> Ptr {
    let (path, mode) = (path.addr(), mode.addr());
    if path == 0 || mode == 0 || e.mem.u8(mode) == 0 {
        refuse(e);
        return Ptr::new(0);
    }
    let stream = e.call(GETSTREAM, &args![]).u32();
    if stream == 0 {
        set_errno(e, EMFILE);
        return Ptr::new(0);
    }
    let opened = if e.mem.u8(path) == 0 {
        set_errno(e, EINVAL);
        0
    } else {
        e.call(OPENFILE, &args![path, mode, share, stream]).u32()
    };
    typed_call!(FAMILY, 0x00ec_e08e, unlock_file(e, Ptr::new(stream)));
    Ptr::new(opened)
}

// Typed from 00ec9a47
/// `fopen` (LIBCMT/fopen.c), cdecl: `_fsopen(path, mode, _SH_DENYNO (0x40))`.
pub fn fopen(e: &mut Engine, path: Ptr, mode: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ec_9983, fsopen(e, path, mode, 0x40))
}

// Typed from 00ec9df9
/// `_get_printf_count_output` (LIBCMT/printf.c), no arguments: 1 when the `%n` word equals the
/// security cookie with bit 0 set (what `_set_printf_count_output(1)` stores), else 0.
pub fn get_printf_count_output(e: &mut Engine) -> u32 {
    u32::from(e.mem.u32(PRINTF_COUNT_OUTPUT) == e.mem.u32(SECURITY_COOKIE) | 1)
}

// Typed from 00ecaf24
/// `_fwrite_nolock` (LIBCMT/fwrite.c), cdecl: buffer, element size, count, stream. 0 for a zero
/// size or count; a null stream or buffer, or a count above `0xffffffff / size`, is refused
/// (`EINVAL`, the invalid-parameter report, 0). The total (`size * count`) goes out in a loop,
/// with the buffer size taken from the stream (+0x18) when it has a buffer (flags & 0x10c), else
/// 0x1000. While the stream has room in its buffer (flags & 0x108 and a count not 0) the bytes are
/// copied into it (`memcpy`, as many as fit; a negative count is an error). Else a whole number of
/// buffer sizes (all, for a buffer size of 0) goes straight to the handle (`_write` of `_fileno`,
/// after `_flush` when buffered). Else one byte goes through `_flsbuf`, and the buffer size is
/// read again (1 when not positive). An error sets `_IOERR` (0x20; not for a failed flush or
/// `_flsbuf`) and answers the whole elements written so far; a finished write answers the count.
pub fn fwrite_nolock(e: &mut Engine, buffer: Ptr, size: u32, count: u32, stream: Ptr) -> u32 {
    if size == 0 || count == 0 {
        return 0;
    }
    let (buffer, stream) = (buffer.addr(), stream.addr());
    if stream == 0 || buffer == 0 || count > u32::MAX / size {
        refuse(e);
        return 0;
    }
    let total = size * count;
    let elements = |left: u32| (total - left) / size;
    let mut data = buffer;
    let mut left = total;
    let mut buffer_size = if e.mem.u32(stream + FLAGS) & 0x10c != 0 {
        e.mem.u32(stream + 0x18)
    } else {
        0x1000
    };
    while left != 0 {
        let buffered = e.mem.u32(stream + FLAGS) & 0x108;
        let room = e.mem.u32(stream + 4);
        if buffered != 0 && room != 0 {
            if signed(room) < 0 {
                set_flags(e, stream, 0x20);
                return elements(left);
            }
            let chunk = left.min(room);
            let target = e.mem.u32(stream);
            typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, target, data, chunk));
            let room = e.mem.u32(stream + 4).wrapping_sub(chunk);
            e.mem.set_u32(stream + 4, room);
            let pointer = e.mem.u32(stream).wrapping_add(chunk);
            e.mem.set_u32(stream, pointer);
            left -= chunk;
            data = data.wrapping_add(chunk);
        } else if left >= buffer_size {
            if buffered != 0 && typed_call!(FAMILY, 0x00ec_d8e6, flush(e, Ptr::new(stream))) != 0 {
                return elements(left);
            }
            let chunk = if buffer_size == 0 {
                left
            } else {
                left - left % buffer_size
            };
            let handle = e.call(FILENO, &args![stream]).u32();
            let written = e.call(WRITE, &args![handle, data, chunk]).u32();
            if written == 0xffff_ffff {
                set_flags(e, stream, 0x20);
                return elements(left);
            }
            let done = written.min(chunk);
            data = data.wrapping_add(done);
            left -= done;
            if written < chunk {
                set_flags(e, stream, 0x20);
                return elements(left);
            }
        } else {
            let character = unsigned(i32::from(e.mem.i8(data)));
            if e.call(FLSBUF, &args![character, stream]).i32() == -1 {
                return elements(left);
            }
            data = data.wrapping_add(1);
            left -= 1;
            buffer_size = e.mem.u32(stream + 0x18);
            if signed(buffer_size) <= 0 {
                buffer_size = 1;
            }
        }
    }
    count
}

// Typed from 00ecb086
/// `fwrite` (LIBCMT/fwrite.c), cdecl: buffer, element size, count, stream. 0 for a zero size or
/// count; a null stream is refused (`EINVAL`, the invalid-parameter report, 0). Otherwise
/// `_fwrite_nolock` answers, with the stream locked around it.
pub fn fwrite(e: &mut Engine, buffer: Ptr, size: u32, count: u32, stream: Ptr) -> u32 {
    if size == 0 || count == 0 {
        return 0;
    }
    if stream.addr() == 0 {
        refuse(e);
        return 0;
    }
    typed_call!(FAMILY, 0x00ec_e01b, lock_file(e, stream));
    let written = typed_call!(
        FAMILY,
        0x00ec_af24,
        fwrite_nolock(e, buffer, size, count, stream)
    );
    typed_call!(FAMILY, 0x00ec_e08e, unlock_file(e, stream));
    written
}

// Typed from 00ecbe7c
/// `_access_s` (LIBCMT/access.c), cdecl: path, mode. A null path or a mode with bits other than 2
/// and 4 sets `_doserrno` 0 and `errno` `EINVAL`, reports the invalid parameter and answers
/// `EINVAL`. Otherwise the path's attributes (`GetFileAttributesA`): none maps the Windows error
/// (`_dosmaperr` of `GetLastError`) and answers `errno`; a read-only file that is not a directory,
/// asked for writing (mode bit 2), sets `_doserrno` 5 and `errno` `EACCES` and answers `errno`;
/// anything else answers 0.
pub fn access_s(e: &mut Engine, path: Ptr, mode: u32) -> u32 {
    if path.addr() == 0 || mode & 0xffff_fff9 != 0 {
        let dos = e.call(DOSERRNO, &args![]).u32();
        e.mem.set_u32(dos, 0);
        refuse(e);
        return EINVAL;
    }
    let attributes = e.call(GET_FILE_ATTRIBUTES, &args![path]).u32();
    if attributes == 0xffff_ffff {
        let code = e.call(GET_LAST_ERROR, &args![]).u32();
        e.call(DOSMAPERR, &args![code]);
    } else if attributes & 0x10 == 0 && attributes & 1 != 0 && mode & 2 != 0 {
        let dos = e.call(DOSERRNO, &args![]).u32();
        e.mem.set_u32(dos, 5);
        set_errno(e, EACCES);
    } else {
        return 0;
    }
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.u32(slot.addr())
}

// Typed from 00ecbf05
/// `_access` (LIBCMT/access.c), cdecl: path, mode: 0 when `_access_s` answers 0, else -1.
pub fn access(e: &mut Engine, path: Ptr, mode: u32) -> i32 {
    let error: u32 = typed_call!(FAMILY, 0x00ec_be7c, access_s(e, path, mode));
    if error == 0 {
        0
    } else {
        -1
    }
}

// Typed from 00ecd8e6
/// `_flush` (LIBCMT/fflush.c), cdecl, the stream. A stream being written (`_IOWRT` in the low two
/// bits) with a buffer (`_IOMYBUF|_IOYOURBUF`) that holds bytes writes them (`_write` of
/// `_fileno`): a short write sets `_IOERR` and answers -1, a whole one clears `_IOWRT` for a
/// read-write stream (0x80). The pointer goes back to the base and the count to 0. Answers 0 or
/// -1.
pub fn flush(e: &mut Engine, stream: Ptr) -> i32 {
    let stream = stream.addr();
    let flags = e.mem.u32(stream + FLAGS);
    let mut result = 0;
    if flags & 3 == 2 && flags & 0x108 != 0 {
        let base = e.mem.u32(stream + 8);
        let held = e.mem.u32(stream).wrapping_sub(base);
        if signed(held) > 0 {
            let handle = e.call(FILENO, &args![stream]).u32();
            if e.call(WRITE, &args![handle, base, held]).u32() == held {
                let flags = e.mem.u32(stream + FLAGS);
                if flags & 0x80 != 0 {
                    e.mem.set_u32(stream + FLAGS, flags & !2);
                }
            } else {
                set_flags(e, stream, 0x20);
                result = -1;
            }
        }
    }
    let base = e.mem.u32(stream + 8);
    e.mem.set_u32(stream + 4, 0);
    e.mem.set_u32(stream, base);
    result
}

// Typed from 00ecddf1
/// `_vsnprintf` (LIBCMT/vsnprint.c), cdecl: destination, count, format, argument list:
/// `_vsnprintf_l` with a null locale.
pub fn vsnprintf(e: &mut Engine, destination: Ptr, count: u32, format: Ptr, list: u32) -> i32 {
    e.call(VSNPRINTF_L, &args![destination, count, format, 0u32, list])
        .i32()
}

// Typed from 00ecdf44
/// `__iob_func` (LIBCMT/_file.c), no arguments: the address of `_iob`, the standard streams'
/// table.
pub fn iob_func(_e: &mut Engine) -> Ptr {
    Ptr::new(IOB_FIRST)
}

// Typed from 00ece01b
/// `_lock_file` (LIBCMT/_file.c), cdecl, the stream: a stream of `_iob` takes its `_lock` (0x10
/// and its index) and then gets `_IOLOCKED` (0x8000); another stream enters its own critical
/// section (+0x20).
pub fn lock_file(e: &mut Engine, stream: Ptr) {
    let stream = stream.addr();
    match iob_lock(stream) {
        Some(number) => {
            e.call(LOCK, &args![number]);
            set_flags(e, stream, 0x8000);
        }
        None => {
            e.call(ENTER_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
        }
    }
}

// Typed from 00ece05c
/// `_lock_file2` (LIBCMT/_file.c), cdecl: the stream's index and the stream. An index below 20
/// (signed) takes `_lock` 0x10 and the index and then sets `_IOLOCKED`; another enters the
/// stream's critical section (+0x20).
pub fn lock_file2(e: &mut Engine, index: i32, stream: Ptr) {
    let stream = stream.addr();
    if index < 0x14 {
        e.call(LOCK, &args![unsigned(index).wrapping_add(0x10)]);
        set_flags(e, stream, 0x8000);
    } else {
        e.call(ENTER_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
    }
}

// Typed from 00ece08e
/// `_unlock_file` (LIBCMT/_file.c), cdecl, the stream: a stream of `_iob` loses `_IOLOCKED` and
/// then leaves its `_lock`; another stream leaves its own critical section (+0x20).
pub fn unlock_file(e: &mut Engine, stream: Ptr) {
    let stream = stream.addr();
    match iob_lock(stream) {
        Some(number) => {
            let flags = e.mem.u32(stream + FLAGS) & !0x8000;
            e.mem.set_u32(stream + FLAGS, flags);
            e.call(UNLOCK, &args![number]);
        }
        None => {
            e.call(LEAVE_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
        }
    }
}

// Typed from 00ece0ca
/// `_unlock_file2` (LIBCMT/_file.c), cdecl: the stream's index and the stream. An index below 20
/// (signed) loses `_IOLOCKED` and then leaves `_lock` 0x10 and the index; another leaves the
/// stream's critical section (+0x20).
pub fn unlock_file2(e: &mut Engine, index: i32, stream: Ptr) {
    let stream = stream.addr();
    if index < 0x14 {
        let flags = e.mem.u32(stream + FLAGS) & !0x8000;
        e.mem.set_u32(stream + FLAGS, flags);
        e.call(UNLOCK, &args![unsigned(index).wrapping_add(0x10)]);
    } else {
        e.call(LEAVE_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
    }
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00ec_9774, fprintf_entry as AbiFn),
        entry!(0x00ec_9890, fclose_nolock(Ptr) -> i32),
        entry!(0x00ec_9907, fclose(Ptr) -> i32),
        entry!(0x00ec_9983, fsopen(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ec_9a47, fopen(Ptr, Ptr) -> Ptr),
        entry!(0x00ec_9df9, get_printf_count_output() -> u32),
        entry!(0x00ec_af24, fwrite_nolock(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00ec_b086, fwrite(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00ec_be7c, access_s(Ptr, u32) -> u32),
        entry!(0x00ec_bf05, access(Ptr, u32) -> i32),
        entry!(0x00ec_d8e6, flush(Ptr) -> i32),
        entry!(0x00ec_ddf1, vsnprintf(Ptr, u32, Ptr, u32) -> i32),
        entry!(0x00ec_df44, iob_func() -> Ptr),
        entry!(0x00ec_e01b, lock_file(Ptr)),
        entry!(0x00ec_e05c, lock_file2(i32, Ptr)),
        entry!(0x00ec_e08e, unlock_file(Ptr)),
        entry!(0x00ec_e0ca, unlock_file2(i32, Ptr)),
    ]
}
