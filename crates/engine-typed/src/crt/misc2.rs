//! The smaller C runtime pieces of the translation's `units/crt/misc2.rs`: the null-locale wrappers
//! (`_mbsnbcpy`, `_wcstombs`, `_wcstombs_s`, `_mbsnbcmp`, `_mbsnbicmp`, the game's own copies of
//! the two compares, and `strtod`), `std::exception`'s destructor, the flushing family
//! (`_fflush_nolock`, `flsall`, `fflush`, `_flushall`), `wcslen`, the error texts
//! (`_get_sys_err_msg`, `strerror`, `__sys_nerr`, `__sys_errlist`), `_commit`, `___get_sigabrt`,
//! `__statfp` and `__clrfp`, and the `__finally` blocks that give a lock or a handle back.
//!
//! A `__finally` block runs on its function's frame; the frame words it reads are its arguments,
//! as the translations take them. The exe's structured exception frames (`__SEH_prolog4`) are not
//! modelled, as in the translations: `flsall`, `fflush` and `_commit` run their `__finally` blocks
//! on the way out by calling them. Of the x87 status word `__statfp` and `__clrfp` read the precision
//! flag the engine keeps, as their translations do. No floats are computed here; `strtod` hands back
//! the double its callee leaves. `free` (`00ecd291`, overridable) and the locale-taking routines
//! the wrappers pass on to are called by address; `_lock`, `_unlock`, the handle locks, the stream
//! locks, `_flush`, `_fileno` and `__iob_func` are this family's (`threads.rs`, `lowio.rs`,
//! `stdio.rs`, `crt_e.rs`, `crt_a.rs`).

use super::{crt_a, crt_e, lowio, math, runtime, signed, stdio, threads, unsigned, FAMILY};
use engine_core::x87::{x87_set_precision_flag, x87_status_word};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `free` (`00ecd291`, overridable), cdecl, one word.
const FREE: u32 = 0x00ec_d291;
/// `__calloc_crt` (`00ed0d24`, overridable), `strcpy_s` (`00ec65a6`) and `__invoke_watson`
/// (`00ec7b08`).
const CALLOC_CRT: u32 = 0x00ed_0d24;
const STRCPY_S: u32 = 0x00ec_65a6;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// The routines the null-locale wrappers pass on to, the locale last: `_mbsnbcpy_l`
/// (`00eca820`), `__wcstombs_l_helper` (`00ecaa70`), `__wcstombs_s_l` (`00ecaccc`),
/// `__mbsnbcmp_l` (`00ecb6df`), `__mbsnbicmp_l` (`00ecb863`) and `_strtod_l` (`00ecde0e`: two
/// words and a locale, a double in `ST0`).
const MBSNBCPY_L: u32 = 0x00ec_a820;
const WCSTOMBS_L_HELPER: u32 = 0x00ec_aa70;
const WCSTOMBS_S_L: u32 = 0x00ec_accc;
const MBSNBCMP_L: u32 = 0x00ec_b6df;
const MBSNBICMP_L: u32 = 0x00ec_b863;
const STRTOD_L: u32 = 0x00ec_de0e;
/// The import slots of KERNEL32 `FlushFileBuffers` and `GetLastError`.
const FLUSH_FILE_BUFFERS: u32 = 0x00fd_f138;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `std::exception`'s vtable (`010f1fa4`).
const EXCEPTION_VTABLE: u32 = 0x010f_1fa4;
/// `__piob`, the stream table (`01270a70`), and `_nstream`, its length (`01271a80`).
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
/// The stream's flags (`_flag`, +0xc): in use (`_IOREAD|_IOWRT|_IORW`), being written
/// (`_IOWRT`) and opened for commit (`_IOCOMMIT`).
const FLAGS: u32 = 0xc;
const IN_USE: u8 = 0x83;
const WRITING: u8 = 0x2;
const COMMIT_ON_FLUSH: u32 = 0x4000;
/// The stdout stream's place in `_iob` (`__iob_func()` + 0x20).
const STDOUT: u32 = 0x20;
/// The handle table (`__pioinfo`, 32 0x40-byte entries a block) and its length (`_nhandle`).
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
/// `strerror`'s fallback text (the "out of memory" message), `_sys_nerr`, `_sys_errlist` and the
/// encoded `SIGABRT` handler.
const STRERROR_FALLBACK: u32 = 0x010f_2060;
const SYS_NERR_WORD: u32 = 0x011c_2a78;
const SYS_ERRLIST_TABLE: u32 = 0x011c_29c8;
const SIGABRT_HANDLER: u32 = 0x0127_0718;
/// The size of the thread's `strerror` buffer (+0x24 of its CRT data block).
const STRERROR_BUFFER: u32 = 0x86;
/// `EBADF`.
const EBADF: u32 = 9;

// Typed from 0071cfd0
/// `_mbsnbcmp` (the game's own copy), cdecl: its three words passed to `_mbsnbcmp` (`00ecb849`).
pub fn game_mbsnbcmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_b849, mbsnbcmp(e, a, b, count))
}

// Typed from 0071cff0
/// `_mbsnicmp` (the game's own copy), cdecl: its three words passed to `_mbsnbicmp` (`00ecba8e`).
pub fn game_mbsnicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_ba8e, mbsnbicmp(e, a, b, count))
}

// Typed from 00ec79a1
/// `std::exception::~exception`, thiscall: the vtable becomes `std::exception`'s and, when the
/// "owns its text" word (+0x8, read before the store) is set, the text (+0x4) is freed.
pub fn exception_destructor(e: &mut Engine, this: u32) {
    let owns = e.mem.u32(this.wrapping_add(8));
    e.mem.set_u32(this, EXCEPTION_VTABLE);
    if owns != 0 {
        let text = e.mem.u32(this.wrapping_add(4));
        e.call(FREE, &args![text]);
    }
}

// Typed from 00ec9de6
/// `printf`'s `__finally` block: `_unlock_file2(1, stdout)`.
pub fn printf_finally(e: &mut Engine) {
    let iob: Ptr = typed_call!(FAMILY, 0x00ec_df44, crt_a::iob_func(e));
    typed_call!(
        FAMILY,
        0x00ec_e0ca,
        stdio::unlock_file2(e, 1, Ptr::new(iob.addr().wrapping_add(STDOUT)))
    );
}

// Typed from 00eca903
/// `_mbsnbcpy`, cdecl: target, source, byte count; `_mbsnbcpy_l` with no locale.
pub fn mbsnbcpy(e: &mut Engine, target: u32, source: u32, count: u32) -> u32 {
    e.call(MBSNBCPY_L, &args![target, source, count, 0u32])
        .u32()
}

// Typed from 00ecacb2
/// `_wcstombs`, cdecl: target, wide text, count; `__wcstombs_l_helper` with no locale.
pub fn wcstombs(e: &mut Engine, target: u32, text: u32, count: u32) -> u32 {
    e.call(WCSTOMBS_L_HELPER, &args![target, text, count, 0u32])
        .u32()
}

// Typed from 00ecad86
/// `_wcstombs_s`, cdecl: count out, target, its size, wide text, count; `__wcstombs_s_l` with no
/// locale.
pub fn wcstombs_s(e: &mut Engine, out: u32, target: u32, size: u32, text: u32, count: u32) -> u32 {
    e.call(WCSTOMBS_S_L, &args![out, target, size, text, count, 0u32])
        .u32()
}

// Typed from 00ecb39e
/// `_fread_s`'s `__finally` block: `__unlock_file` of its stream (`[EBP+0x18]`).
pub fn fread_s_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb5c6
/// `_ftell`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn ftell_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb6d5
/// `_fseek`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn fseek_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecb849
/// `_mbsnbcmp`, cdecl: two texts and a byte count; `__mbsnbcmp_l` with no locale.
pub fn mbsnbcmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    e.call(MBSNBCMP_L, &args![a, b, count, 0u32]).u32()
}

// Typed from 00ecba8e
/// `_mbsnbicmp`, cdecl: two texts and a byte count; `__mbsnbicmp_l` with no locale.
pub fn mbsnbicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    e.call(MBSNBICMP_L, &args![a, b, count, 0u32]).u32()
}

// Typed from 00eccc1c
/// `_getcwd`'s `__finally` block: `_unlock(7)` (the environment lock).
pub fn getcwd_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 7u32));
}

// Typed from 00ecd94e
/// `_fflush_nolock`, cdecl, a stream. Null flushes every stream (`flsall(0)`). Otherwise `_flush`
/// failing answers -1; a stream opened for commit (0x4000) is committed (`_commit` of `_fileno`),
/// a failure answering -1; else 0.
pub fn fflush_nolock(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return typed_call!(FAMILY, 0x00ec_d996, flsall(e, 0u32));
    }
    let flushed: i32 = typed_call!(FAMILY, 0x00ec_d8e6, stdio::flush(e, Ptr::new(stream)));
    if flushed != 0 {
        return u32::MAX;
    }
    if e.mem.u32(stream.wrapping_add(FLAGS)) & COMMIT_ON_FLUSH != 0 {
        let handle: u32 = typed_call!(FAMILY, 0x00ed_806c, crt_e::fileno(e, Ptr::new(stream)));
        return if typed_call!(FAMILY, 0x00ed_f1c1, commit(e, handle)) != 0 {
            u32::MAX
        } else {
            0
        };
    }
    0
}

// Typed from 00ecd996
/// `flsall`, cdecl, the mode: 1 flushes every stream in use and answers how many flushed (did not
/// answer -1); 0 flushes those being written and answers -1 when one failed, else 0; any other
/// mode flushes nothing and answers 0. Under `_lock(1)` each set slot of `__piob` (below
/// `_nstream`, signed) whose stream is in use is locked (`_lock_file2`), read again from the table
/// and checked again, flushed (`_fflush_nolock`) and unlocked (the inner `__finally` block).
pub fn flsall(e: &mut Engine, mode: u32) -> u32 {
    let mut flushed = 0u32;
    let mut failed = 0u32;
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 1u32));
    let mut index = 0u32;
    while signed(index) < signed(e.mem.u32(NSTREAM)) {
        let stream = slot_stream(e, index);
        if stream != 0 && e.mem.u8(stream.wrapping_add(FLAGS)) & IN_USE != 0 {
            typed_call!(
                FAMILY,
                0x00ec_e05c,
                stdio::lock_file2(e, signed(index), Ptr::new(stream))
            );
            let stream = slot_stream(e, index);
            let flags = e.mem.u8(stream.wrapping_add(FLAGS));
            if flags & IN_USE != 0 {
                if mode == 1 {
                    if typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream)) != u32::MAX {
                        flushed = flushed.wrapping_add(1);
                    }
                } else if mode == 0
                    && flags & WRITING != 0
                    && typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream)) == u32::MAX
                {
                    failed = u32::MAX;
                }
            }
            typed_call!(FAMILY, 0x00ec_da38, flsall_finally_stream(e, index));
        }
        index = index.wrapping_add(1);
    }
    typed_call!(FAMILY, 0x00ec_da67, flsall_finally(e));
    if mode == 1 {
        flushed
    } else {
        failed
    }
}

/// The stream in `__piob`'s slot `index`.
fn slot_stream(e: &Engine, index: u32) -> u32 {
    let table = e.mem.u32(PIOB);
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00ecda38
/// `flsall`'s inner `__finally` block: `_unlock_file2(index, __piob[index])`, the index being the
/// frame's loop word.
pub fn flsall_finally_stream(e: &mut Engine, index: u32) {
    let stream = slot_stream(e, index);
    typed_call!(
        FAMILY,
        0x00ec_e0ca,
        stdio::unlock_file2(e, signed(index), Ptr::new(stream))
    );
}

// Typed from 00ecda67
/// `flsall`'s outer `__finally` block: `_unlock(1)`.
pub fn flsall_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 1u32));
}

// Typed from 00ecda70
/// `fflush`, cdecl, a stream: null flushes every stream (`flsall(0)`); otherwise `_fflush_nolock`
/// with the stream locked (`_lock_file`, then the `__finally` block's `__unlock_file`).
pub fn fflush(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return typed_call!(FAMILY, 0x00ec_d996, flsall(e, 0u32));
    }
    typed_call!(FAMILY, 0x00ec_e01b, stdio::lock_file(e, Ptr::new(stream)));
    let result = typed_call!(FAMILY, 0x00ec_d94e, fflush_nolock(e, stream));
    typed_call!(FAMILY, 0x00ec_dab9, fflush_finally(e, stream));
    result
}

// Typed from 00ecdab9
/// `fflush`'s `__finally` block: `__unlock_file` of its stream (`[EBP+8]`).
pub fn fflush_finally(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecdac3
/// `_flushall`: `flsall(1)`, how many streams flushed.
pub fn flushall(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ec_d996, flsall(e, 1u32))
}

// Typed from 00ecdb00
/// `wcslen`, cdecl: the number of 16-bit characters before the zero one.
pub fn wcslen(e: &mut Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u16(text.wrapping_add(length.wrapping_mul(2))) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

// Typed from 00ecdb1a
/// `_get_sys_err_msg`, cdecl, an error number: its text from `_sys_errlist`; a number below 0 or
/// not below `_sys_nerr` (signed) takes `_sys_nerr`'s own entry (the "unknown error" one).
pub fn get_sys_err_msg(e: &mut Engine, number: u32) -> u32 {
    let mut index = number;
    let in_range = signed(number) >= 0 && {
        let count: u32 = typed_call!(FAMILY, 0x00ed_f2a2, sys_nerr(e));
        signed(number) < signed(e.mem.u32(count))
    };
    if !in_range {
        let count: u32 = typed_call!(FAMILY, 0x00ed_f2a2, sys_nerr(e));
        index = e.mem.u32(count);
    }
    let table: u32 = typed_call!(FAMILY, 0x00ed_f2a8, sys_errlist(e));
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00ecdb42
/// `strerror`, cdecl, an error number. Without the thread's data (`_getptd_noexit`), or when its
/// 0x86-byte buffer (+0x24, made with `__calloc_crt` on first use) cannot be had, the fallback
/// text. Otherwise the message is copied into the buffer (`strcpy_s`; a failure calls
/// `__invoke_watson`), which is answered.
pub fn strerror(e: &mut Engine, number: u32) -> u32 {
    let ptd = typed_call!(FAMILY, 0x00ed_1165, threads::getptd_noexit(e));
    if ptd == 0 {
        return STRERROR_FALLBACK;
    }
    let slot = ptd.wrapping_add(0x24);
    if e.mem.u32(slot) == 0 {
        let buffer = e.call(CALLOC_CRT, &args![STRERROR_BUFFER, 1u32]).u32();
        e.mem.set_u32(slot, buffer);
        if buffer == 0 {
            return STRERROR_FALLBACK;
        }
    }
    let buffer = e.mem.u32(slot);
    let message: u32 = typed_call!(FAMILY, 0x00ec_db1a, get_sys_err_msg(e, number));
    let refused = e
        .call(STRCPY_S, &args![buffer, STRERROR_BUFFER, message])
        .u32();
    if refused != 0 {
        e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
    }
    buffer
}

// Typed from 00ecdf2d
/// `strtod`, cdecl: text and end pointer; `_strtod_l` with no locale, the double it leaves in
/// `ST0`.
pub fn strtod(e: &mut Engine, a: u32, b: u32) -> f64 {
    e.call(STRTOD_L, &args![a, b, 0u32]).f64()
}

// Typed from 00ed049c
/// `_setlocale`'s `__finally` block around copying the thread's locale: `_unlock(0xc)`.
pub fn setlocale_copy_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xcu32));
}

// Typed from 00ed04a8
/// `_setlocale`'s `__finally` block around publishing the new locale: `_unlock(0xc)`.
pub fn setlocale_publish_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xcu32));
}

// Typed from 00ed5a9a
/// `__statfp`: the x87 status word (`FSTSW`), sign-extended. Of it the engine keeps the precision
/// flag (0x20); the rest reads 0 (no other exception flag, stack top 0), as the translation answers.
pub fn statfp(_e: &mut Engine) -> u32 {
    u32::from(x87_status_word())
}

// Typed from 00ed5aaa
/// `__clrfp`: the x87 status word (`FNSTSW`), sign-extended, as [`statfp`] answers it, then its
/// exception flags cleared (`FNCLEX`).
pub fn clrfp(_e: &mut Engine) -> u32 {
    let status = u32::from(x87_status_word());
    x87_set_precision_flag(false);
    status
}

// Typed from 00edcfff
/// `__read`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn read_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, lowio::unlock_fhandle(e, handle));
}

// Typed from 00edd150
/// `__lseek`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn lseek_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, lowio::unlock_fhandle(e, handle));
}

// Typed from 00eddfc1
/// `___get_sigabrt`: the `SIGABRT` handler, decoded (`__decode_pointer`).
pub fn get_sigabrt(e: &mut Engine) -> u32 {
    let encoded = e.mem.u32(SIGABRT_HANDLER);
    typed_call!(
        FAMILY,
        0x00ed_0f92,
        super::crt_b::decode_pointer(e, encoded)
    )
}

// Typed from 00ede142
/// `_raise`'s `__finally` block: `_unlock(0)` when the frame's "locked" word (`EBP-0x1c`) is set.
pub fn raise_finally(e: &mut Engine, locked: u32) {
    if locked != 0 {
        typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0u32));
    }
}

/// `errno` set to `EBADF`.
fn set_ebadf(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EBADF);
}

/// Whether a handle's `ioinfo` entry is open (`FOPEN`, bit 0 of its `osfile` byte, +4): the block
/// (`SAR` by 5) and the low five bits times 0x40 in it, unchecked.
fn handle_open(e: &Engine, handle: u32) -> bool {
    let block_slot = PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4));
    let entry = e.mem.u32(block_slot).wrapping_add((handle & 0x1f) << 6);
    e.mem.u8(entry.wrapping_add(4)) & 1 != 0
}

// Typed from 00edf1c1
/// `_commit`, cdecl, a handle. -2 sets `errno` to `EBADF` and answers -1; a handle outside
/// `0.._nhandle` or not open also reports the invalid parameter. With the handle locked
/// (`___lock_fhandle`) and still open, `FlushFileBuffers(_get_osfhandle(handle))`; its failure's
/// `GetLastError` goes to `_doserrno`, `errno` becomes `EBADF` and -1 is answered; success answers
/// 0. A handle closed meanwhile is `EBADF` too. The `__finally` block unlocks it.
pub fn commit(e: &mut Engine, handle: u32) -> u32 {
    if handle == 0xffff_fffe {
        set_ebadf(e);
        return 0xffff_ffff;
    }
    if signed(handle) < 0 || handle >= e.mem.u32(NHANDLE) || !handle_open(e, handle) {
        set_ebadf(e);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return 0xffff_ffff;
    }
    typed_call!(FAMILY, 0x00ee_2ebc, lowio::lock_fhandle(e, handle));
    let result = if handle_open(e, handle) {
        let os_handle = typed_call!(FAMILY, 0x00ee_2e45, lowio::get_osfhandle(e, handle));
        let error = if e.call(FLUSH_FILE_BUFFERS, &args![os_handle]).u32() == 0 {
            e.call(GET_LAST_ERROR, &args![]).u32()
        } else {
            0
        };
        if error == 0 {
            0
        } else {
            let dos: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
            e.mem.set_u32(dos.addr(), error);
            set_ebadf(e);
            0xffff_ffff
        }
    } else {
        set_ebadf(e);
        0xffff_ffff
    };
    typed_call!(FAMILY, 0x00ed_f298, commit_finally(e, handle));
    result
}

// Typed from 00edf298
/// `_commit`'s `__finally` block: `__unlock_fhandle` of its handle (`[EBP+8]`).
pub fn commit_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, lowio::unlock_fhandle(e, handle));
}

// Typed from 00edf2a2
/// `__sys_nerr`: the address of `_sys_nerr`.
pub fn sys_nerr(_e: &mut Engine) -> u32 {
    SYS_NERR_WORD
}

// Typed from 00edf2a8
/// `__sys_errlist`: the address of `_sys_errlist`.
pub fn sys_errlist(_e: &mut Engine) -> u32 {
    SYS_ERRLIST_TABLE
}

// Typed from 00edf496
/// `__fcloseall`'s `__finally` block: `_unlock(0x1)`.
pub fn fcloseall_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0x1u32));
}

// Typed from 00ee2782
/// `__tzset_nolock`'s `__finally` block: `_unlock(0x7)`.
pub fn tzset_nolock_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0x7u32));
}

// Typed from 00ee2c31
/// `___tzset`'s `__finally` block: `_unlock(0x6)`.
pub fn tzset_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0x6u32));
}

// Typed from 00ee2c72
/// `__isindst`'s `__finally` block: `_unlock(0x6)`.
pub fn isindst_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0x6u32));
}

// Typed from 00ee2f53
/// `___lock_fhandle`'s `__finally` block: `_unlock(0xa)`.
pub fn lock_fhandle_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xau32));
}

// Typed from 00ee3056
/// `__alloc_osfhnd`'s inner `__finally` block, around making a handle block's locks:
/// `_unlock(0xa)`.
pub fn alloc_osfhnd_lock_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xau32));
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_cfd0, game_mbsnbcmp(u32, u32, u32) -> u32),
        entry!(0x0071_cff0, game_mbsnicmp(u32, u32, u32) -> u32),
        entry!(0x00ec_79a1, exception_destructor(u32)),
        entry!(0x00ec_9de6, printf_finally()),
        entry!(0x00ec_a903, mbsnbcpy(u32, u32, u32) -> u32),
        entry!(0x00ec_acb2, wcstombs(u32, u32, u32) -> u32),
        entry!(
            0x00ec_ad86,
            wcstombs_s(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_b39e, fread_s_finally(u32)),
        entry!(0x00ec_b5c6, ftell_finally(u32)),
        entry!(0x00ec_b6d5, fseek_finally(u32)),
        entry!(0x00ec_b849, mbsnbcmp(u32, u32, u32) -> u32),
        entry!(0x00ec_ba8e, mbsnbicmp(u32, u32, u32) -> u32),
        entry!(0x00ec_cc1c, getcwd_finally()),
        entry!(0x00ec_d94e, fflush_nolock(u32) -> u32),
        entry!(0x00ec_d996, flsall(u32) -> u32),
        entry!(0x00ec_da38, flsall_finally_stream(u32)),
        entry!(0x00ec_da67, flsall_finally()),
        entry!(0x00ec_da70, fflush(u32) -> u32),
        entry!(0x00ec_dab9, fflush_finally(u32)),
        entry!(0x00ec_dac3, flushall() -> u32),
        entry!(0x00ec_db00, wcslen(u32) -> u32),
        entry!(0x00ec_db1a, get_sys_err_msg(u32) -> u32),
        entry!(0x00ec_db42, strerror(u32) -> u32),
        entry!(0x00ec_df2d, strtod(u32, u32) -> f64),
        entry!(0x00ed_049c, setlocale_copy_finally()),
        entry!(0x00ed_04a8, setlocale_publish_finally()),
        entry!(0x00ed_5a9a, statfp() -> u32),
        entry!(0x00ed_5aaa, clrfp() -> u32),
        entry!(0x00ed_cfff, read_finally(u32)),
        entry!(0x00ed_d150, lseek_finally(u32)),
        entry!(0x00ed_dfc1, get_sigabrt() -> u32),
        entry!(0x00ed_e142, raise_finally(u32)),
        entry!(0x00ed_f1c1, commit(u32) -> u32),
        entry!(0x00ed_f298, commit_finally(u32)),
        entry!(0x00ed_f2a2, sys_nerr() -> u32),
        entry!(0x00ed_f2a8, sys_errlist() -> u32),
        entry!(0x00ed_f496, fcloseall_finally()),
        entry!(0x00ee_2782, tzset_nolock_finally()),
        entry!(0x00ee_2c31, tzset_finally()),
        entry!(0x00ee_2c72, isindst_finally()),
        entry!(0x00ee_2f53, lock_fhandle_finally()),
        entry!(0x00ee_3056, alloc_osfhnd_lock_finally()),
    ]
}
