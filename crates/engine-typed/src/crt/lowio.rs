//! The C runtime's low-level file handles (LIBCMT osfinfo.c, lseek.c, lseeki64.c, isatty.c,
//! close.c, write.c, open.c and their wide builds): the handle table `__pioinfo` (`01270960`, 64 pointers to blocks of
//! 32 `ioinfo` entries of 0x40 bytes: `osfhnd` +0, `osfile` +4, `pipech` +5, `lockinitflag` +8, the
//! entry's critical section +0xc, the text mode and Unicode bits +0x24) with `_nhandle`
//! (`0127094c`), and what opens, seeks, writes and closes through it. A handle's entry is found as
//! the exe finds it: the block by the handle shifted right by 5 (signed), the entry by its low five
//! bits, with no range check. The wide opens (`_wsopen_s`, `_wsopen_helper` and the wide
//! `__tsopen_nolock`) are the narrow ones' instructions with `CreateFileW` and a 16-bit Ctrl-Z test.
//!
//! The SEH frames of `_lseeki64`, `_close`, `_write`, `__lock_fhandle`, `_alloc_osfhnd`,
//! `__sopen_helper` and `_wsopen_helper` are not kept. `_lseeki64`, `_close`, `_write` and the open
//! helpers call their `__finally` blocks (natives in `glue`) on the way out, as the exe does; those of
//! `__lock_fhandle` and `_alloc_osfhnd` run inline, as their translations run them.

use super::{low_byte, signed, unsigned, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

/// `__pioinfo`, `_nhandle`, `__app_type` (1 for a console program) and `_umask`'s mask.
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const APP_TYPE: u32 = 0x011c_19b0;
const UMASK: u32 = 0x0126_fdb8;

/// `__invoke_watson` (`00ec7b08`, five words).
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// `__calloc_crt` (`00ed0d24`, cdecl: count, size).
const CALLOC_CRT: u32 = 0x00ed_0d24;
/// `_chsize_nolock` (`00ee5fc4`, cdecl: handle, 64-bit size) and `_get_fmode` (`00ee6236`, cdecl:
/// the address of a word).
const CHSIZE_NOLOCK: u32 = 0x00ee_5fc4;
const GET_FMODE: u32 = 0x00ee_6236;

/// The Windows imports this layer calls (import slots). `__tsopen_nolock` reads `CreateFileA`'s
/// word from the import table for its open and the retry (`MOV EDI, [slot]` then `CALL EDI`) and
/// calls that; every other call, its reopen included, calls the slot.
const IMPORT_GET_LAST_ERROR: u32 = 0x00fd_f094;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const IMPORT_CLOSE_HANDLE: u32 = 0x00fd_f07c;
const IMPORT_CREATE_FILE_A: u32 = 0x00fd_f088;
const IMPORT_CREATE_FILE_W: u32 = 0x00fd_f214;
const IMPORT_GET_FILE_TYPE: u32 = 0x00fd_f200;
const IMPORT_SET_STD_HANDLE: u32 = 0x00fd_f224;
const IMPORT_SET_FILE_POINTER: u32 = 0x00fd_f240;

/// `EACCES`, `EBADF`, `EINVAL` and `EMFILE`.
const EACCES: u32 = 0xd;
const EBADF: u32 = 9;
const EINVAL: u32 = 0x16;
const EMFILE: u32 = 0x18;
/// -1: no handle, a failure.
const NONE: u32 = 0xffff_ffff;
/// The handle `_get_osfhandle` and its kin refuse quietly.
const NO_FILE: u32 = 0xffff_fffe;
/// `ERROR_NEGATIVE_SEEK`.
const NEGATIVE_SEEK: u32 = 0x83;
/// The spin count each handle's critical section is set up with.
const SPIN: u32 = 0xfa0;

/// The `ioinfo` entry of a handle.
#[inline(always)]
pub(super) fn ioinfo(e: &Engine, handle: u32) -> u32 {
    let block = e
        .mem
        .u32(PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4)));
    block.wrapping_add((handle & 0x1f) << 6)
}

/// A handle inside the table: not negative and below `_nhandle`.
#[inline(always)]
pub(super) fn in_range(e: &Engine, handle: u32) -> bool {
    signed(handle) >= 0 && handle < e.mem.u32(NHANDLE)
}

/// Whether the handle's entry is open (`FOPEN`, bit 0 of `osfile`).
#[inline(always)]
fn is_open(e: &Engine, handle: u32) -> bool {
    e.mem.u8(ioinfo(e, handle).wrapping_add(4)) & 1 != 0
}

/// The handle's `FOPEN` bit cleared.
fn clear_open(e: &Engine, handle: u32) {
    let at = ioinfo(e, handle).wrapping_add(4);
    let file = e.mem.u8(at) & 0xfe;
    e.mem.set_u8(at, file);
}

/// `errno`'s slot.
fn errno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    slot.addr()
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot = errno_slot(e);
    e.mem.set_u32(slot, code);
}

/// The current `errno`.
fn errno_value(e: &mut Engine) -> u32 {
    let slot = errno_slot(e);
    e.mem.u32(slot)
}

/// `_doserrno`'s slot.
fn doserrno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, super::runtime::doserrno(e));
    slot.addr()
}

/// `_doserrno` set to `code`.
fn set_doserrno(e: &mut Engine, code: u32) {
    let slot = doserrno_slot(e);
    e.mem.set_u32(slot, code);
}

/// The invalid-parameter report with five zeros.
fn invalid_parameter(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// `_dosmaperr(code)`.
fn dosmaperr(e: &mut Engine, code: u32) {
    typed_call!(FAMILY, 0x00ec_8609, super::crt_c::dosmaperr(e, code));
}

/// `GetLastError()`.
fn last_error(e: &mut Engine) -> u32 {
    e.call(IMPORT_GET_LAST_ERROR, &args![]).u32()
}

/// A refused handle: `_doserrno` 0 and `errno` `EBADF`, in that order.
fn bad_handle(e: &mut Engine) {
    set_doserrno(e, 0);
    set_errno(e, EBADF);
}

/// A handle out of range or not open: [`bad_handle`] and the invalid-parameter report.
fn bad_handle_reported(e: &mut Engine) {
    bad_handle(e);
    invalid_parameter(e);
}

/// The standard handle (`STD_INPUT_HANDLE` .. `STD_ERROR_HANDLE`) a console program's handle 0, 1
/// or 2 also is.
fn standard_handle(handle: u32) -> Option<u32> {
    match handle {
        0 => Some(0xffff_fff6),
        1 => Some(0xffff_fff5),
        2 => Some(0xffff_fff4),
        _ => None,
    }
}

// Typed from 00ee2e45
/// `_get_osfhandle`, cdecl: the Windows handle of a CRT handle. -2 gives `_doserrno` 0, `EBADF`
/// and -1; a handle out of range or not open does the same with the invalid-parameter report.
pub fn get_osfhandle(e: &mut Engine, handle: u32) -> u32 {
    if handle == NO_FILE {
        bad_handle(e);
        return NONE;
    }
    if in_range(e, handle) {
        let entry = ioinfo(e, handle);
        if e.mem.u8(entry.wrapping_add(4)) & 1 != 0 {
            return e.mem.u32(entry);
        }
    }
    bad_handle_reported(e);
    NONE
}

// Typed from 00ee2d3e
/// `_set_osfhnd`, cdecl: handle, Windows handle. A handle in range whose `osfhnd` is still -1
/// takes the Windows handle (in a console program handles 0, 1 and 2 also become the standard
/// input, output and error through `SetStdHandle`) and answers 0; otherwise `EBADF`, `_doserrno`
/// 0 and -1.
pub fn set_osfhnd(e: &mut Engine, handle: u32, os_handle: u32) -> i32 {
    if in_range(e, handle) && e.mem.u32(ioinfo(e, handle)) == NONE {
        if e.mem.u32(APP_TYPE) == 1 {
            if let Some(standard) = standard_handle(handle) {
                e.call(IMPORT_SET_STD_HANDLE, &args![standard, os_handle]);
            }
        }
        let entry = ioinfo(e, handle);
        e.mem.set_u32(entry, os_handle);
        return 0;
    }
    set_errno(e, EBADF);
    set_doserrno(e, 0);
    -1
}

// Typed from 00ee2dbf
/// `_free_osfhnd`, cdecl: an open handle in range with a Windows handle gets `osfhnd` -1 (in a
/// console program handles 0, 1 and 2 clear the standard handle first) and answers 0; otherwise
/// `EBADF`, `_doserrno` 0 and -1.
pub fn free_osfhnd(e: &mut Engine, handle: u32) -> i32 {
    if in_range(e, handle) {
        let entry = ioinfo(e, handle);
        if e.mem.u8(entry.wrapping_add(4)) & 1 != 0 && e.mem.u32(entry) != NONE {
            if e.mem.u32(APP_TYPE) == 1 {
                if let Some(standard) = standard_handle(handle) {
                    e.call(IMPORT_SET_STD_HANDLE, &args![standard, 0u32]);
                }
            }
            let entry = ioinfo(e, handle);
            e.mem.set_u32(entry, NONE);
            return 0;
        }
    }
    set_errno(e, EBADF);
    set_doserrno(e, 0);
    -1
}

/// A free entry's lock set up under lock 0xa when no thread has (`lockinitflag` 0, checked again
/// under the lock): whether the set-up failed. `count_failure` says whether the flag counts up
/// after a failure too (`__lock_fhandle`) or only after a success (`_alloc_osfhnd`).
fn set_up_lock(e: &mut Engine, entry: u32, count_failure: bool) -> bool {
    let flag = entry.wrapping_add(8);
    let mut failed = false;
    typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 0xa));
    if e.mem.u32(flag) == 0 {
        let section = entry.wrapping_add(0xc);
        let done: u32 = typed_call!(
            FAMILY,
            0x00ed_e19c,
            super::threads::crt_init_crit_sec_and_spin_count(e, section, SPIN)
        );
        failed = done == 0;
        if !failed || count_failure {
            let count = e.mem.u32(flag).wrapping_add(1);
            e.mem.set_u32(flag, count);
        }
    }
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xa));
    failed
}

// Typed from 00ee2ebc
/// `__lock_fhandle`, cdecl: the handle's lock. A lock not set up yet (`lockinitflag` 0) is set up
/// under lock 0xa (`__crtInitCritSecAndSpinCount` with 4000; a failure makes the answer 0; the
/// flag counts up either way); then, when it is ready, its critical section is entered. Answers 1
/// or 0.
pub fn lock_fhandle(e: &mut Engine, handle: u32) -> u32 {
    let entry = ioinfo(e, handle);
    let mut ready = 1u32;
    if e.mem.u32(entry.wrapping_add(8)) == 0 && set_up_lock(e, entry, true) {
        ready = 0;
    }
    if ready != 0 {
        let section = ioinfo(e, handle).wrapping_add(0xc);
        e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
    }
    ready
}

// Typed from 00ee2f5c
/// `_unlock_fhandle`, cdecl: leaves the handle's critical section.
pub fn unlock_fhandle(e: &mut Engine, handle: u32) {
    let section = ioinfo(e, handle).wrapping_add(0xc);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00ee2f83
/// `_alloc_osfhnd`, cdecl, no arguments: a free CRT handle, locked, or -1. Lock 0xb is set up
/// (`__mtinitlocknum`; -1 when that fails) and taken. The 64 blocks are searched in order: each
/// entry of an existing block that is not open gets its lock set up under lock 0xa when no thread
/// has (a failure skips that entry and every free entry after it, the flag kept for the rest of the
/// search) and entered; an entry still not open is taken (`osfile` 1, `osfhnd` -1), else its lock
/// is left. The first missing block is allocated (`__calloc_crt`, 32 entries; `_nhandle` up by 32;
/// each entry `osfile` 0, `osfhnd` -1, `pipech` 0xa, `lockinitflag` 0) and its first entry taken
/// and locked (`__lock_fhandle`; -1 when that fails). Lock 0xb is left.
pub fn alloc_osfhnd(e: &mut Engine) -> u32 {
    if typed_call!(FAMILY, 0x00ed_de76, super::threads::mtinitlocknum(e, 0xb)) == 0 {
        return NONE;
    }
    typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 0xb));
    let mut answer = NONE;
    let mut failed = false;
    let mut block = 0u32;
    while block < 0x40 {
        let slot = PIOINFO.wrapping_add(4 * block);
        let mut entry = e.mem.u32(slot);
        if entry == 0 {
            let entries = e.call(CALLOC_CRT, &args![0x20u32, 0x40u32]).u32();
            if entries != 0 {
                e.mem.set_u32(slot, entries);
                let handles = e.mem.u32(NHANDLE).wrapping_add(0x20);
                e.mem.set_u32(NHANDLE, handles);
                let mut at = entries;
                while at < e.mem.u32(slot).wrapping_add(0x800) {
                    e.mem.set_u8(at.wrapping_add(4), 0);
                    e.mem.set_u32(at, NONE);
                    e.mem.set_u8(at.wrapping_add(5), 0xa);
                    e.mem.set_u32(at.wrapping_add(8), 0);
                    at = at.wrapping_add(0x40);
                }
                answer = block << 5;
                e.mem.set_u8(ioinfo(e, answer).wrapping_add(4), 1);
                if typed_call!(FAMILY, 0x00ee_2ebc, lock_fhandle(e, answer)) == 0 {
                    answer = NONE;
                }
            }
            break;
        }
        while entry < e.mem.u32(slot).wrapping_add(0x800) {
            if e.mem.u8(entry.wrapping_add(4)) & 1 == 0 {
                if e.mem.u32(entry.wrapping_add(8)) == 0 && set_up_lock(e, entry, false) {
                    failed = true;
                }
                if !failed {
                    let section = entry.wrapping_add(0xc);
                    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
                    if e.mem.u8(entry.wrapping_add(4)) & 1 == 0 {
                        e.mem.set_u8(entry.wrapping_add(4), 1);
                        e.mem.set_u32(entry, NONE);
                        let index = signed(entry.wrapping_sub(e.mem.u32(slot))) >> 6;
                        answer = unsigned(index).wrapping_add(block << 5);
                        break;
                    }
                    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
                }
            }
            entry = entry.wrapping_add(0x40);
        }
        if answer != NONE {
            break;
        }
        block += 1;
    }
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xb));
    answer
}

/// The handle's `FEOFLAG` (`osfile` 0x02) cleared after a seek.
fn clear_eof(e: &Engine, handle: u32) {
    let at = ioinfo(e, handle).wrapping_add(4);
    let file = e.mem.u8(at) & 0xfd;
    e.mem.set_u8(at, file);
}

// Typed from 00edd009
/// `_lseek_nolock`, cdecl: handle, offset, origin. A handle without a Windows handle gives `EBADF`
/// and -1; otherwise `SetFilePointer` (no high word) moves it; -1 with an error from
/// `GetLastError` goes through `_dosmaperr` and answers -1; else `FEOFLAG` is cleared and the new
/// position answered (-1 too when `GetLastError` says 0).
pub fn lseek_nolock(e: &mut Engine, handle: u32, offset: u32, origin: u32) -> u32 {
    let os_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, handle));
    if os_handle == NONE {
        set_errno(e, EBADF);
        return NONE;
    }
    let position = e
        .call(
            IMPORT_SET_FILE_POINTER,
            &args![os_handle, offset, 0u32, origin],
        )
        .u32();
    let error = if position == NONE { last_error(e) } else { 0 };
    if error != 0 {
        dosmaperr(e, error);
        return NONE;
    }
    clear_eof(e, handle);
    position
}

// Typed from 00ee1fa7
/// `_lseeki64_nolock`, cdecl: handle, 64-bit offset (two words), origin; answers the 64-bit
/// position (`EDX:EAX`). As `_lseek_nolock`, with the high word handed to `SetFilePointer` in a
/// local; -1 (both words) on failure, an error only when `GetLastError` reports one.
pub fn lseeki64_nolock(e: &mut Engine, handle: u32, low: u32, high: u32, origin: u32) -> u64 {
    let os_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, handle));
    if os_handle == NONE {
        set_errno(e, EBADF);
        return u64::MAX;
    }
    let (position, high) = e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), high);
        let position = e
            .call(
                IMPORT_SET_FILE_POINTER,
                &args![os_handle, low, word, origin],
            )
            .u32();
        (position, e.mem.u32(word.addr()))
    });
    if position == NONE {
        let error = last_error(e);
        if error != 0 {
            dosmaperr(e, error);
            return u64::MAX;
        }
    }
    clear_eof(e, handle);
    u64::from(position) | (u64::from(high) << 32)
}

// Typed from 00ee202c
/// `_lseeki64`, cdecl: handle, 64-bit offset (two words), origin. -2 gives `_doserrno` 0, `EBADF`
/// and -1; a handle out of range or not open the same with the invalid-parameter report.
/// Otherwise, with the handle locked, `_lseeki64_nolock` answers when it is still open (else
/// `EBADF`, `_doserrno` 0, -1), and the `__finally` block (`00ee213b`) unlocks the handle.
pub fn lseeki64(e: &mut Engine, handle: u32, low: u32, high: u32, origin: u32) -> u64 {
    if handle == NO_FILE {
        bad_handle(e);
        return u64::MAX;
    }
    if !in_range(e, handle) || !is_open(e, handle) {
        bad_handle_reported(e);
        return u64::MAX;
    }
    let _: u32 = typed_call!(FAMILY, 0x00ee_2ebc, lock_fhandle(e, handle));
    let position = if is_open(e, handle) {
        typed_call!(
            FAMILY,
            0x00ee_1fa7,
            lseeki64_nolock(e, handle, low, high, origin)
        )
    } else {
        set_errno(e, EBADF);
        set_doserrno(e, 0);
        u64::MAX
    };
    typed_call!(
        FAMILY,
        0x00ee_213b,
        super::glue::lseeki64_finally(e, handle)
    );
    position
}

// Typed from 00ee2145
/// `_isatty`, cdecl: the handle's `FDEV` bit (`osfile` 0x40); 0 for -2 (with `EBADF`) and for a
/// handle out of range (`EBADF` and the invalid-parameter report).
pub fn isatty(e: &mut Engine, handle: u32) -> u32 {
    if handle == NO_FILE {
        set_errno(e, EBADF);
        return 0;
    }
    if !in_range(e, handle) {
        set_errno(e, EBADF);
        invalid_parameter(e);
        return 0;
    }
    u32::from(e.mem.u8(ioinfo(e, handle).wrapping_add(4)) & 0x40)
}

// Typed from 00ed809e
/// `_close_nolock`, cdecl: the handle. A handle with a Windows handle is closed (`CloseHandle`)
/// unless it is handle 1 or 2 while the other of the two is open on the same Windows handle; a
/// failed close keeps `GetLastError`'s error. Then `_free_osfhnd`, `osfile` cleared, and with an
/// error `_dosmaperr` and -1, else 0.
pub fn close_nolock(e: &mut Engine, handle: u32) -> i32 {
    let mut error = 0u32;
    let os_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, handle));
    if os_handle != NONE {
        let first = e.mem.u32(PIOINFO);
        let other_open = (handle == 1 && e.mem.u8(first.wrapping_add(0x84)) & 1 != 0)
            || (handle == 2 && e.mem.u8(first.wrapping_add(0x44)) & 1 != 0);
        let shared = other_open && {
            let error_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, 2u32));
            let output_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, 1u32));
            output_handle == error_handle
        };
        if !shared {
            let os_handle: u32 = typed_call!(FAMILY, 0x00ee_2e45, get_osfhandle(e, handle));
            if e.call(IMPORT_CLOSE_HANDLE, &args![os_handle]).u32() == 0 {
                error = last_error(e);
            }
        }
    }
    let _: i32 = typed_call!(FAMILY, 0x00ee_2dbf, free_osfhnd(e, handle));
    e.mem.set_u8(ioinfo(e, handle).wrapping_add(4), 0);
    if error != 0 {
        dosmaperr(e, error);
        -1
    } else {
        0
    }
}

// Typed from 00ed813a
/// `_close`, cdecl: the handle. -2 gives `_doserrno` 0, `EBADF` and -1; a handle out of range or
/// not open the same with the invalid-parameter report. Otherwise, with the handle locked,
/// `_close_nolock` answers when it is still open (else `EBADF` and -1), and the `__finally` block
/// (`00ed81fd`) unlocks the handle.
pub fn close(e: &mut Engine, handle: u32) -> i32 {
    if handle == NO_FILE {
        bad_handle(e);
        return -1;
    }
    if !in_range(e, handle) || !is_open(e, handle) {
        bad_handle_reported(e);
        return -1;
    }
    let _: u32 = typed_call!(FAMILY, 0x00ee_2ebc, lock_fhandle(e, handle));
    let result = if is_open(e, handle) {
        typed_call!(FAMILY, 0x00ed_809e, close_nolock(e, handle))
    } else {
        set_errno(e, EBADF);
        -1
    };
    typed_call!(FAMILY, 0x00ed_81fd, super::glue::close_finally(e, handle));
    result
}

// Typed from 00edc743
/// `_write`, cdecl: handle, buffer, count. -2 gives `_doserrno` 0, `EBADF` and -1; a handle out of
/// range or not open the same with the invalid-parameter report. Otherwise, with the handle
/// locked, `_write_nolock` answers when it is still open (else `EBADF`, `_doserrno` 0, -1), and
/// the `__finally` block (`00edc815`) unlocks the handle.
pub fn write(e: &mut Engine, handle: u32, buffer: Ptr, count: u32) -> i32 {
    if handle == NO_FILE {
        bad_handle(e);
        return -1;
    }
    if !in_range(e, handle) || !is_open(e, handle) {
        bad_handle_reported(e);
        return -1;
    }
    let _: u32 = typed_call!(FAMILY, 0x00ee_2ebc, lock_fhandle(e, handle));
    let result = if is_open(e, handle) {
        typed_call!(
            FAMILY,
            0x00ed_c010,
            super::write::write_nolock(e, handle, buffer, count)
        )
    } else {
        set_errno(e, EBADF);
        set_doserrno(e, 0);
        -1
    };
    typed_call!(FAMILY, 0x00ed_c815, super::glue::write_finally(e, handle));
    result
}

/// How `__tsopen_nolock`'s steps after the open end.
enum Step {
    Done,
    /// The handle is closed (`_close_nolock`) and `errno` answered.
    Failed,
    /// A big-endian UTF-16 file: closed, `EINVAL` answered.
    Invalid,
}

/// What `__tsopen_nolock` keeps for its steps after the open: the address of the result handle
/// (each step reads the handle from there, as the exe does), the path, the share mode, the
/// `SECURITY_ATTRIBUTES`, the attributes, and whether it is the wide build.
struct Open {
    handle_out: u32,
    path: u32,
    share: u32,
    security: u32,
    attributes: u32,
    wide: bool,
}

impl Open {
    /// The import slot of `CreateFileW` for the wide build, `CreateFileA` for the narrow one.
    fn create_file_slot(&self) -> u32 {
        if self.wide {
            IMPORT_CREATE_FILE_W
        } else {
            IMPORT_CREATE_FILE_A
        }
    }

    /// The handle the result holds.
    fn handle(&self, e: &Engine) -> u32 {
        e.mem.u32(self.handle_out)
    }

    /// `CreateFileA` or `CreateFileW` (`function`: the import table's word or its slot) with this
    /// open's path,
    /// share mode, security and attributes.
    fn create(&self, e: &mut Engine, function: u32, access: u32, creation: u32) -> u32 {
        e.call(
            function,
            &args![
                self.path,
                access,
                self.share,
                self.security,
                creation,
                self.attributes,
                0u32
            ],
        )
        .u32()
    }

    /// `_lseek_nolock` of the handle.
    fn seek(&self, e: &mut Engine, offset: u32, origin: u32) -> u32 {
        let handle = self.handle(e);
        typed_call!(FAMILY, 0x00ed_d009, lseek_nolock(e, handle, offset, origin))
    }

    /// `_lseeki64_nolock` of the handle to 0 from `origin`.
    fn seek64(&self, e: &mut Engine, origin: u32) -> u64 {
        let handle = self.handle(e);
        typed_call!(
            FAMILY,
            0x00ee_1fa7,
            lseeki64_nolock(e, handle, 0u32, 0u32, origin)
        )
    }

    /// `_close_nolock` of the handle.
    fn close(&self, e: &mut Engine) {
        let handle = self.handle(e);
        let _: i32 = typed_call!(FAMILY, 0x00ed_809e, close_nolock(e, handle));
    }
}

/// A trailing Ctrl-Z (0x1a) cut off a text file opened read-write: a seek to the last byte
/// (`_lseek_nolock(-1, SEEK_END)`; a failure other than `ERROR_NEGATIVE_SEEK` in `_doserrno`
/// fails, that one skips the rest), the byte read (`_read_nolock`, 1 byte, into a local whose
/// first byte is 0; the wide build zeroes the whole word and tests its low 16 bits), the file cut
/// there when the read answers 0 with 0x1a (`_chsize_nolock` with the position sign-extended), and
/// a seek back to 0.
fn cut_ctrl_z(e: &mut Engine, open: &Open) -> Step {
    let end = open.seek(e, NONE, 2);
    if end == NONE {
        let slot = doserrno_slot(e);
        return if e.mem.u32(slot) == NEGATIVE_SEEK {
            Step::Done
        } else {
            Step::Failed
        };
    }
    let (read, last) = e.with_stack(4, |e, byte| {
        if open.wide {
            e.mem.set_u32(byte.addr(), 0);
        } else {
            e.mem.set_u8(byte.addr(), 0);
        }
        let handle = open.handle(e);
        let read: i32 = typed_call!(
            FAMILY,
            0x00ed_c94a,
            super::stdio_b::read_nolock(e, handle, byte, 1u32)
        );
        let last = if open.wide {
            e.mem.u16(byte.addr())
        } else {
            u16::from(e.mem.u8(byte.addr()))
        };
        (unsigned(read), last)
    });
    if read == 0 && last == 0x1a {
        let high = if signed(end) < 0 { NONE } else { 0 };
        let handle = open.handle(e);
        if e.call(CHSIZE_NOLOCK, &args![handle, end, high]).u32() == NONE {
            return Step::Failed;
        }
    }
    if open.seek(e, 0, 0) == NONE {
        return Step::Failed;
    }
    Step::Done
}

/// The byte-order mark written through `_write` until all of it is out (`EF BB BF` for mode 1,
/// `FF FE` for mode 2; nothing for mode 0); a failed write fails.
fn write_mark(e: &mut Engine, open: &Open, encoding: u8) -> Step {
    let (mark, length) = match encoding {
        1 => (0x00bf_bbefu32, 3u32),
        2 => (0xfeff, 2),
        _ => return Step::Done,
    };
    e.with_stack(4, |e, buffer| {
        let buffer = buffer.addr();
        e.mem.set_u32(buffer, mark);
        let mut written = 0u32;
        loop {
            let handle = open.handle(e);
            let wrote: i32 = typed_call!(
                FAMILY,
                0x00ed_c743,
                write(
                    e,
                    handle,
                    Ptr::new(buffer.wrapping_add(written)),
                    length.wrapping_sub(written)
                )
            );
            if wrote == -1 {
                return Step::Failed;
            }
            written = written.wrapping_add(unsigned(wrote));
            if signed(length) <= signed(written) {
                return Step::Done;
            }
        }
    })
}

/// The byte-order mark read (`_read_nolock`, 3 bytes, into a zeroed local; -1 fails): `EF BB BF`
/// sets mode 1; two or three bytes starting `FE FF` close the file with `EINVAL`, starting `FF FE`
/// seek past the mark (a failure fails) and set mode 2; anything else seeks back to 0. That last
/// seek fails the open when `_lseek_nolock` answers -1: the exe jumps (`00ee3702`) to the compare
/// at `00ee369d`, past the `AND EAX,EDX` at `00ee369b` that only the 64-bit seek's way runs, so it
/// tests the answer alone.
fn read_mark(e: &mut Engine, open: &Open, encoding: &mut u8) -> Step {
    e.with_stack(4, |e, buffer| {
        e.mem.set_u32(buffer.addr(), 0);
        let handle = open.handle(e);
        let read: i32 = typed_call!(
            FAMILY,
            0x00ed_c94a,
            super::stdio_b::read_nolock(e, handle, buffer, 3u32)
        );
        let read = unsigned(read);
        if read == NONE {
            return Step::Failed;
        }
        let mark = e.mem.u32(buffer.addr());
        if read == 3 && mark == 0x00bf_bbef {
            *encoding = 1;
            return Step::Done;
        }
        if read == 2 || read == 3 {
            let first = mark & 0xffff;
            if first == 0xfffe {
                open.close(e);
                set_errno(e, EINVAL);
                return Step::Invalid;
            }
            if first == 0xfeff {
                if open.seek(e, 2, 0) == NONE {
                    return Step::Failed;
                }
                *encoding = 2;
                return Step::Done;
            }
        }
        if open.seek(e, 0, 0) == NONE {
            Step::Failed
        } else {
            Step::Done
        }
    })
}

/// The mark step by the access: write-only files get the mark written when created or truncated
/// (creations 1, 2, 5) or empty (3, 4: the end found by `_lseeki64_nolock`; a non-empty one is
/// seeked back to 0); read-only files have it read; read-write files as write-only, but a
/// non-empty one has its mark read after the seek back.
fn mark(e: &mut Engine, open: &Open, access: u32, creation: u32, encoding: &mut u8) -> Step {
    let read_write = match access & 0xc000_0000 {
        0x4000_0000 => false,
        0x8000_0000 => return read_mark(e, open, encoding),
        0xc000_0000 => true,
        _ => return Step::Done,
    };
    match creation {
        1 | 2 | 5 => write_mark(e, open, *encoding),
        3 | 4 => {
            if open.seek64(e, 2) == 0 {
                return write_mark(e, open, *encoding);
            }
            if open.seek64(e, 0) == u64::MAX {
                return Step::Failed;
            }
            if read_write {
                read_mark(e, open, encoding)
            } else {
                Step::Done
            }
        }
        _ => Step::Done,
    }
}

// Typed from 00ee311d
/// `__tsopen_nolock`, cdecl with the result handle's address in `EAX` (the first word here) and
/// five stack words: the address of the caller's unlock flag, the path, the open flags, the share
/// flag and the permission mode. Answers 0 or an `errno`. `CreateFileA`'s access (read
/// 0x80000000, write 0x40000000, both 0xc0000000; write-only with `_O_APPEND` and a Unicode mode
/// reads too), share mode (`_SH_DENYRW` 0x10 .. `_SH_DENYNO` 0x40, `_SH_SECURE` 0x80 shares
/// reading for a read-only open), creation (from the `_O_CREAT`/`_O_TRUNC`/`_O_EXCL` bits) and
/// attributes (read-only when `_O_CREAT` with a mode `_umask` leaves without write;
/// `_O_TEMPORARY` adds delete-on-close, delete access and delete sharing; `_O_SHORT_LIVED`;
/// `_O_SEQUENTIAL` or `_O_RANDOM`) come from the arguments, the inheritance from `_O_NOINHERIT`
/// (in a `SECURITY_ATTRIBUTES` local) and text mode from `_O_BINARY`/`_O_TEXT`/the Unicode modes
/// or `_get_fmode`. Bad access bits or share flag: `_doserrno` 0, the result -1, `EINVAL` with the
/// invalid-parameter report. A handle comes from `_alloc_osfhnd` (none: `EMFILE`); the unlock flag
/// is set; the file is opened through the import table's `CreateFileA` word (a failed read-write
/// open with `_O_WRONLY` is retried write-only; a failure clears `FOPEN` and maps `GetLastError`); `GetFileType` 0 closes it (`EACCES` when
/// there is no error), a pipe sets `FPIPE`, a character device `FDEV`; the handle is stored
/// (`_set_osfhnd`) with `FOPEN` and the flags. A text file opened read-write that is no device or
/// pipe has a trailing Ctrl-Z cut off; a Unicode text file that is not a device gets its
/// byte-order mark handled. The entry's +0x24 takes the mode (low 7 bits) and `_O_WTEXT`'s bit;
/// `_O_APPEND` sets `FAPPEND` for a file that is no device or pipe; a file opened read-write only
/// to read its mark is reopened (`CloseHandle`, `CreateFileA` `OPEN_EXISTING` without read; a
/// failure maps the error and frees the handle).
pub fn tsopen_nolock(
    e: &mut Engine,
    handle_out: Ptr,
    unlock_flag: Ptr,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
) -> u32 {
    e.with_stack(0xc, |e, security| {
        tsopen_body(
            e,
            handle_out.addr(),
            unlock_flag.addr(),
            path.addr(),
            flags,
            share,
            mode,
            security.addr(),
            false,
        )
    })
}

// Typed from 00ee50ef
/// The wide `__tsopen_nolock` (`_wsopen_helper`'s), the same words as [`tsopen_nolock`] with a wide
/// path: its instructions are the narrow one's but for `CreateFileW` in both opens and the reopen,
/// and the Ctrl-Z test, which reads the last character into a zeroed word and tests 16 bits of it.
pub fn wtsopen_nolock(
    e: &mut Engine,
    handle_out: Ptr,
    unlock_flag: Ptr,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
) -> u32 {
    e.with_stack(0xc, |e, security| {
        tsopen_body(
            e,
            handle_out.addr(),
            unlock_flag.addr(),
            path.addr(),
            flags,
            share,
            mode,
            security.addr(),
            true,
        )
    })
}

/// `_doserrno` 0, the result -1, `EINVAL` with the invalid-parameter report: `EINVAL`.
fn open_invalid(e: &mut Engine, handle_out: u32) -> u32 {
    set_doserrno(e, 0);
    e.mem.set_u32(handle_out, NONE);
    set_errno(e, EINVAL);
    invalid_parameter(e);
    EINVAL
}

/// `__tsopen_nolock` with its `SECURITY_ATTRIBUTES` local, narrow or wide.
#[allow(clippy::too_many_arguments)]
fn tsopen_body(
    e: &mut Engine,
    handle_out: u32,
    unlock_flag: u32,
    path: u32,
    flags: u32,
    share: u32,
    mode: u32,
    security: u32,
    wide: bool,
) -> u32 {
    let mut flags = flags;
    let mut encoding: u8 = 0;
    e.mem.set_u32(security, 0xc);
    e.mem.set_u32(security.wrapping_add(4), 0);
    let mut osfile: u8 = if flags & 0x80 != 0 {
        e.mem.set_u32(security.wrapping_add(8), 0);
        0x10
    } else {
        e.mem.set_u32(security.wrapping_add(8), 1);
        0
    };
    let file_mode = e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        if e.call(GET_FMODE, &args![word]).u32() != 0 {
            e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
        }
        e.mem.u32(word.addr())
    });
    if flags & 0x8000 == 0 && (flags & 0x74000 != 0 || file_mode != 0x8000) {
        osfile |= 0x80;
    }
    let mut access = match flags & 3 {
        0 => 0x8000_0000u32,
        1 => {
            if flags & 8 != 0 && flags & 0x70000 != 0 {
                0xc000_0000
            } else {
                0x4000_0000
            }
        }
        2 => 0xc000_0000,
        _ => return open_invalid(e, handle_out),
    };
    let mut share_mode = match share {
        0x10 => 0u32,
        0x20 => 1,
        0x30 => 2,
        0x40 => 3,
        0x80 => u32::from(access == 0x8000_0000),
        _ => return open_invalid(e, handle_out),
    };
    let creation = match flags & 0x700 {
        0x100 => 4u32,
        0x200 | 0x600 => 5,
        0x300 => 2,
        0x500 | 0x700 => 1,
        _ => 3,
    };
    let mut attributes = 0x80u32;
    if flags & 0x100 != 0 && low_byte(!e.mem.u32(UMASK) & mode) & 0x80 == 0 {
        attributes = 1;
    }
    if flags & 0x40 != 0 {
        attributes |= 0x400_0000;
        access |= 0x1_0000;
        share_mode |= 4;
    }
    if flags & 0x1000 != 0 {
        attributes |= 0x100;
    }
    if flags & 0x20 != 0 {
        attributes |= 0x800_0000;
    } else if flags & 0x10 != 0 {
        attributes |= 0x1000_0000;
    }
    let handle: u32 = typed_call!(FAMILY, 0x00ee_2f83, alloc_osfhnd(e));
    e.mem.set_u32(handle_out, handle);
    if handle == NONE {
        set_doserrno(e, 0);
        e.mem.set_u32(handle_out, NONE);
        set_errno(e, EMFILE);
        return errno_value(e);
    }
    let open = Open {
        handle_out,
        path,
        share: share_mode,
        security,
        attributes,
        wide,
    };
    let create_file = e.mem.u32(open.create_file_slot());
    e.mem.set_u32(unlock_flag, 1);
    let mut os_handle = open.create(e, create_file, access, creation);
    if os_handle == NONE && access & 0xc000_0000 == 0xc000_0000 && flags & 1 != 0 {
        access &= 0x7fff_ffff;
        os_handle = open.create(e, create_file, access, creation);
    }
    if os_handle == NONE {
        clear_open(e, open.handle(e));
        let error = last_error(e);
        dosmaperr(e, error);
        return errno_value(e);
    }
    let kind = e.call(IMPORT_GET_FILE_TYPE, &args![os_handle]).u32();
    if kind == 0 {
        clear_open(e, open.handle(e));
        let error = last_error(e);
        dosmaperr(e, error);
        e.call(IMPORT_CLOSE_HANDLE, &args![os_handle]);
        if error == 0 {
            set_errno(e, EACCES);
        }
        return errno_value(e);
    }
    if kind == 2 {
        osfile |= 0x40;
    } else if kind == 3 {
        osfile |= 8;
    }
    let handle = open.handle(e);
    let _: i32 = typed_call!(FAMILY, 0x00ee_2d3e, set_osfhnd(e, handle, os_handle));
    osfile |= 1;
    e.mem
        .set_u8(ioinfo(e, open.handle(e)).wrapping_add(4), osfile);
    let modes_at = ioinfo(e, open.handle(e)).wrapping_add(0x24);
    let modes = e.mem.u8(modes_at) & 0x80;
    e.mem.set_u8(modes_at, modes);
    let device_or_pipe = osfile & 0x48;
    let mut step = Step::Done;
    if device_or_pipe == 0 && osfile & 0x80 != 0 && flags & 2 != 0 {
        step = cut_ctrl_z(e, &open);
    }
    if matches!(step, Step::Done) && osfile & 0x80 != 0 {
        if flags & 0x74000 == 0 {
            let default = file_mode & 0x74000;
            flags |= if default == 0 { 0x4000 } else { default };
        }
        match flags & 0x74000 {
            0x4000 => encoding = 0,
            0x10000 | 0x14000 => {
                if flags & 0x301 == 0x301 {
                    encoding = 2;
                }
            }
            0x20000 | 0x24000 => encoding = 2,
            0x40000 | 0x44000 => encoding = 1,
            _ => {}
        }
        if flags & 0x70000 != 0 && osfile & 0x40 == 0 {
            step = mark(e, &open, access, creation, &mut encoding);
        }
    }
    match step {
        Step::Done => {}
        Step::Failed => {
            open.close(e);
            return errno_value(e);
        }
        Step::Invalid => return EINVAL,
    }
    let modes_at = ioinfo(e, open.handle(e)).wrapping_add(0x24);
    let modes = e.mem.u8(modes_at);
    e.mem.set_u8(modes_at, modes ^ ((modes ^ encoding) & 0x7f));
    let modes_at = ioinfo(e, open.handle(e)).wrapping_add(0x24);
    let modes = e.mem.u8(modes_at);
    e.mem
        .set_u8(modes_at, (low_byte(flags >> 16) << 7) | (modes & 0x7f));
    if device_or_pipe == 0 && flags & 8 != 0 {
        let at = ioinfo(e, open.handle(e)).wrapping_add(4);
        let file = e.mem.u8(at) | 0x20;
        e.mem.set_u8(at, file);
    }
    if access & 0xc000_0000 == 0xc000_0000 && flags & 1 != 0 {
        e.call(IMPORT_CLOSE_HANDLE, &args![os_handle]);
        let reopened = open.create(e, open.create_file_slot(), access & 0x7fff_ffff, 3);
        if reopened == NONE {
            let error = last_error(e);
            dosmaperr(e, error);
            clear_open(e, open.handle(e));
            let handle = open.handle(e);
            let _: i32 = typed_call!(FAMILY, 0x00ee_2dbf, free_osfhnd(e, handle));
            return errno_value(e);
        }
        e.mem.set_u32(ioinfo(e, open.handle(e)), reopened);
    }
    0
}

/// `EINVAL` set, the invalid-parameter report: `EINVAL`.
fn helper_invalid(e: &mut Engine) -> u32 {
    set_errno(e, EINVAL);
    invalid_parameter(e);
    EINVAL
}

/// `__sopen_helper` or `_wsopen_helper`, cdecl: path, open flags, share flag, permission mode, the
/// address of the result handle, a "secure" flag. A null result pointer, or (the result set to -1)
/// a null path, or with the secure flag a mode with bits other than read and write (0x180) gives
/// `EINVAL` with the invalid-parameter report and answers 0x16. Otherwise `__tsopen_nolock` (the
/// result pointer in `EAX`, an unlock flag in a local) answers. The `__finally` block then unlocks
/// the handle when it set the flag, its `FOPEN` cleared first when the open failed, and a failed
/// open leaves -1 in the result.
#[allow(clippy::too_many_arguments)]
fn open_helper(
    e: &mut Engine,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
    handle_out: Ptr,
    secure: u32,
    wide: bool,
) -> u32 {
    if handle_out.addr() == 0 {
        return helper_invalid(e);
    }
    e.mem.set_u32(handle_out.addr(), NONE);
    if path.addr() == 0 || (secure != 0 && mode & 0xffff_fe7f != 0) {
        return helper_invalid(e);
    }
    let (result, unlock) = e.with_stack(4, |e, flag| {
        e.mem.set_u32(flag.addr(), 0);
        let result: u32 = if wide {
            typed_call!(
                FAMILY,
                0x00ee_50ef,
                wtsopen_nolock(e, handle_out, flag, path, flags, share, mode)
            )
        } else {
            typed_call!(
                FAMILY,
                0x00ee_311d,
                tsopen_nolock(e, handle_out, flag, path, flags, share, mode)
            )
        };
        (result, e.mem.u32(flag.addr()))
    });
    if wide {
        typed_call!(
            FAMILY,
            0x00ee_58ad,
            super::glue::wsopen_helper_finally(e, unlock, result, handle_out.addr())
        );
    } else {
        typed_call!(
            FAMILY,
            0x00ee_38da,
            super::glue::sopen_helper_finally(e, unlock, result, handle_out.addr())
        );
    }
    if result != 0 {
        e.mem.set_u32(handle_out.addr(), NONE);
    }
    result
}

// Typed from 00ee383c
/// `__sopen_helper`: [`open_helper`] with the narrow `__tsopen_nolock` and its `__finally` block
/// (`00ee38da`).
pub fn sopen_helper(
    e: &mut Engine,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
    handle_out: Ptr,
    secure: u32,
) -> u32 {
    open_helper(e, path, flags, share, mode, handle_out, secure, false)
}

// Typed from 00ee580f
/// `_wsopen_helper`: [`open_helper`] with the wide `__tsopen_nolock` (`00ee50ef`) and its own
/// `__finally` block (`00ee58ad`).
pub fn wsopen_helper(
    e: &mut Engine,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
    handle_out: Ptr,
    secure: u32,
) -> u32 {
    open_helper(e, path, flags, share, mode, handle_out, secure, true)
}

// Typed from 00ee3908
/// `_sopen_s`, cdecl: the address of the result handle, path, open flags, share flag, permission
/// mode: `__sopen_helper` with the secure flag set.
pub fn sopen_s(
    e: &mut Engine,
    handle_out: Ptr,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ee_383c,
        sopen_helper(e, path, flags, share, mode, handle_out, 1u32)
    )
}

// Typed from 00ee58db
/// `_wsopen_s`, the same words with a wide path: `_wsopen_helper` with the secure flag set.
pub fn wsopen_s(
    e: &mut Engine,
    handle_out: Ptr,
    path: Ptr,
    flags: u32,
    share: u32,
    mode: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ee_580f,
        wsopen_helper(e, path, flags, share, mode, handle_out, 1u32)
    )
}
