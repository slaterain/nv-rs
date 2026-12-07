//! The runtime entry points of the translation's `units/crt/misc3.rs` (batch core-009): `strtoul`,
//! `__set_error_mode`, `siglookup`, `__validdrive`, `__getcwd`, `__strupr_s_l` and its body
//! `_strupr_s_l_stat`, `abort`, `raise`, `__raise_exc_ex`, `__getdcwd_nolock`, `__fullpath` and
//! `__fullpath_helper`.
//!
//! The SEH frames of `__getcwd` and `raise` are not kept: their `__finally` blocks (`00eccc1c`,
//! `00ede142`) are called on the way out, as the exe runs them. The `/GS` cookie checks are left
//! out, as in the translations. `abort` builds its exception record and `CONTEXT` in its frame;
//! the registers the exe saves there that the engine does not have (all but `EAX` and `ESP`) stay
//! zero, as in the translation.
//!
//! **Floats.** `__raise_exc_ex` copies the operand and result through the x87 (`FLD`/`FSTP` of a
//! float or a double, which quiets a signalling NaN), with [`engine_core::x87`]'s exact helpers.

use super::{
    crt_a, crt_b, crt_c, crt_e, lcmap, low_byte, math, runtime, signed, text, thread_data, threads,
    unsigned, FAMILY,
};
use engine_core::x87::{x87_load32, x87_load64, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__getcwd`'s and `raise`'s `__finally` blocks (`00eccc1c`; `00ede142`, the lock flag),
/// `___get_sigabrt` (`00eddfc1`), `__statfp` (`00ed5a9a`) and `__clrfp` (`00ed5aaa`), all cdecl.
const GETCWD_FINALLY: u32 = 0x00ec_cc1c;
const RAISE_FINALLY: u32 = 0x00ed_e142;
const GET_SIGABRT: u32 = 0x00ed_dfc1;
const STATFP: u32 = 0x00ed_5a9a;
const CLRFP: u32 = 0x00ed_5aaa;
/// `calloc` (`00eddd7d`: count, size) and `free` (`00ecd291`), which a heap replacer may override.
const CALLOC: u32 = 0x00ed_dd7d;
const FREE: u32 = 0x00ec_d291;
/// Import slots: `GetDriveTypeA`, `SetUnhandledExceptionFilter`, `UnhandledExceptionFilter`,
/// `RaiseException`, `GetFullPathNameA` and `GetLastError`.
const GET_DRIVE_TYPE_A: u32 = 0x00fd_f0e8;
const SET_UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f180;
const UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f17c;
const RAISE_EXCEPTION: u32 = 0x00fd_f154;
const GET_FULL_PATH_NAME_A: u32 = 0x00fd_f194;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `__locale_changed`, the initial locale (`__initiallocalestructinfo`), the error mode
/// (`__error_mode`) and the signal action table's length (`_XcptActTabCount`).
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const INITIAL_LOCALE: u32 = 0x011c_2400;
const ERROR_MODE: u32 = 0x0126_fdb4;
const SIGNAL_TABLE_COUNT: u32 = 0x011c_289c;
/// `__abort_behavior` (1 writes the message, 2 reports to Windows), the encoded global handlers of
/// `SIGINT`, `SIGBREAK`, `SIGABRT` and `SIGTERM`, and the floating-point entries of the action table
/// (`_First_FPE_Indx`, `_Num_FPE`).
const ABORT_BEHAVIOR: u32 = 0x011c_1cac;
const CTRLC_HANDLER: u32 = 0x0127_0710;
const CTRLBREAK_HANDLER: u32 = 0x0127_0714;
const ABORT_HANDLER: u32 = 0x0127_0718;
const TERM_HANDLER: u32 = 0x0127_071c;
const FIRST_FPE_INDEX: u32 = 0x011c_2890;
const FPE_COUNT: u32 = 0x011c_2894;
/// `EACCES`, `ENOMEM`, `EINVAL`, `ERANGE` and `EILSEQ`.
const EACCES: u32 = 0xd;
const ENOMEM: u32 = 0xc;
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;

/// `errno`'s slot.
fn errno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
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

/// `_doserrno` set to `code`.
fn set_doserrno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, runtime::doserrno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// The invalid-parameter report with five zeros.
fn report_invalid(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// `errno = code` and the report; `code` answered.
fn refuse(e: &mut Engine, code: u32) -> u32 {
    set_errno(e, code);
    report_invalid(e);
    code
}

/// `GetLastError` mapped to `errno` (`_dosmaperr`).
fn map_last_error(e: &mut Engine) {
    let error = e.call(GET_LAST_ERROR, &args![]).u32();
    typed_call!(FAMILY, 0x00ec_8609, crt_c::dosmaperr(e, error));
}

// Typed from 00ec8d33
/// `strtoul`, cdecl: text, end out, base. `strtoxl` with the unsigned flag, in the initial locale
/// while `__locale_changed` is 0, else with no locale (the thread's).
pub fn strtoul(e: &mut Engine, text: u32, end: u32, base: u32) -> u32 {
    let locale = if e.mem.u32(LOCALE_CHANGED) == 0 {
        INITIAL_LOCALE
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00ec_8ad9,
        text::strtoxl(e, locale, text, end, signed(base), 1u32)
    )
}

// Typed from 00ee1dac
/// `__set_error_mode`, cdecl, a mode: 0..2 sets the error mode and answers the old one, 3 answers
/// it unchanged; anything else (signed) sets `errno` to `EINVAL`, reports and answers -1.
pub fn set_error_mode(e: &mut Engine, mode: u32) -> u32 {
    match signed(mode) {
        0..=2 => {
            let old = e.mem.u32(ERROR_MODE);
            e.mem.set_u32(ERROR_MODE, mode);
            old
        }
        3 => e.mem.u32(ERROR_MODE),
        _ => {
            refuse(e, EINVAL);
            u32::MAX
        }
    }
}

// Typed from 00eddf8a
/// `siglookup`, `EDX` the signal, the action table on the stack (0xC-byte entries, the signal at
/// +4, `_XcptActTabCount` of them): the first entry with the signal, or null. The first entry is
/// compared before the count is looked at.
pub fn siglookup(e: &mut Engine, signal: u32, table: u32) -> u32 {
    let count = e.mem.u32(SIGNAL_TABLE_COUNT);
    let end = count.wrapping_mul(0xc).wrapping_add(table);
    let mut entry = table;
    loop {
        if e.mem.u32(entry.wrapping_add(4)) == signal {
            break;
        }
        entry = entry.wrapping_add(0xc);
        if entry >= end {
            break;
        }
    }
    if entry < end && e.mem.u32(entry.wrapping_add(4)) == signal {
        entry
    } else {
        0
    }
}

// Typed from 00ecca6c
/// `__validdrive`, cdecl, a drive number (1 = A): 0 (the current drive) is valid; otherwise its root
/// (`"X:\"`, written over the argument's stack slot) is valid unless `GetDriveTypeA` answers
/// `DRIVE_UNKNOWN` (0) or `DRIVE_NO_ROOT_DIR` (1).
pub fn validdrive(e: &mut Engine, drive: u32) -> u32 {
    if drive == 0 {
        return 1;
    }
    e.with_stack(4, |e, root| {
        let root = root.addr();
        e.mem.set_u32(root, drive);
        e.mem
            .write(root, &[low_byte(drive).wrapping_add(0x40), b':', b'\\', 0]);
        let kind = e.call(GET_DRIVE_TYPE_A, &args![root]).u32();
        u32::from(kind != 0 && kind != 1)
    })
}

// Typed from 00eccbdc
/// `__getcwd`, cdecl: target, size. Under lock 7, `__getdcwd_nolock(0, target, size)` answers; the
/// `__finally` block gives the lock back.
pub fn getcwd(e: &mut Engine, target: u32, size: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 7u32));
    let result: u32 = typed_call!(FAMILY, 0x00ec_caa5, getdcwd_nolock(e, 0u32, target, size));
    e.call(GETCWD_FINALLY, &args![]);
    result
}

// Typed from 00ecbc26
/// `__strupr_s_l`, cdecl: text, size, locale. With a `_LocaleUpdate` for the locale,
/// `_strupr_s_l_stat(text, size, update)` answers; the update's destructor clears bit 1 of the
/// thread's `_ownlocale` when the constructor set it.
pub fn strupr_s_l(e: &mut Engine, text: u32, size: u32, locale: u32) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            thread_data::locale_update(e, update, locale)
        );
        let result: u32 = typed_call!(FAMILY, 0x00ec_baa8, strupr_s_l_stat(e, text, size, update));
        super::locale::release(e, update);
        result
    })
}

// Typed from 00ecf335
/// `abort`, cdecl. With bit 0 of `__abort_behavior` the abort message (10) is written; a `SIGABRT`
/// handler (`___get_sigabrt`) gets `raise(SIGABRT)`. With bit 1 an `EXCEPTION_RECORD` (code
/// `0x40000015`, the rest cleared) and a `CONTEXT` (`ContextFlags` `0x10001`, `Eax` what `EAX` holds
/// by then, `raise`'s answer with a handler and the null handler without, `Esp` the frame's
/// `EBP + 4`) are built in its 0x328-byte frame and passed to `UnhandledExceptionFilter` after
/// `SetUnhandledExceptionFilter(NULL)`. Then `_exit(3)`, which does not come back.
pub fn abort(e: &mut Engine) {
    if e.mem.u8(ABORT_BEHAVIOR) & 1 != 0 {
        typed_call!(FAMILY, 0x00ed_290c, threads::nmsg_write(e, 10u32));
    }
    let mut eax = e.call(GET_SIGABRT, &args![]).u32();
    if eax != 0 {
        eax = typed_call!(FAMILY, 0x00ed_dfce, raise(e, 0x16u32));
    }
    if e.mem.u8(ABORT_BEHAVIOR) & 2 != 0 {
        // The frame below `EBP`: the record (`EBP-0x328`), the pointers (`EBP-0x2D8`) and the
        // `CONTEXT` (`EBP-0x2D0`); `EBP + 4` is the return address's slot.
        e.with_stack(0x328 + 8, |e, frame| {
            let frame = frame.addr();
            let ebp = frame + 0x328;
            let (record, pointers, context) = (frame, frame + 0x50, frame + 0x58);
            e.mem.set_u32(context + 0xb0, eax);
            e.mem.set_u32(context + 0xc4, ebp + 4);
            e.mem.set_u32(context, 0x0001_0001);
            let _: u32 = typed_call!(
                FAMILY,
                0x00ec_61c0,
                super::mem::memset(e, record, 0, 0x50u32)
            );
            e.mem.set_u32(pointers, record);
            e.mem.set_u32(record, 0x4000_0015);
            e.mem.set_u32(pointers + 4, context);
            e.call(SET_UNHANDLED_EXCEPTION_FILTER, &args![0u32]);
            e.call(UNHANDLED_EXCEPTION_FILTER, &args![pointers]);
        });
    }
    typed_call!(FAMILY, 0x00ec_cedb, runtime::exit_quick(e, 3u32));
    panic!("00ecf335 abort: _exit(3) ended the process");
}

// Typed from 00eddfce
/// `raise`, cdecl, a signal. `SIGINT`, `SIGBREAK`, `SIGABRT` (and its old number 6) and `SIGTERM`
/// use the global handlers (decoded, under lock 0); `SIGFPE`, `SIGILL` and `SIGSEGV` the thread's
/// action table (`_getptd_noexit`, none answers -1; `siglookup`). Any other signal sets `errno` to
/// `EINVAL`, reports and answers -1. `SIG_IGN` (1) answers 0; `SIG_DFL` (0) ends the process
/// (`_exit(3)`). For the thread's signals the exception pointers (+0x60) are saved and cleared, for
/// `SIGFPE` the code (+0x64) too (set to 0x8C) and every floating-point entry's handler is reset;
/// otherwise the handler's word becomes the encoded null. After the `__finally` block the handler
/// runs (`SIGFPE` with the code as a second argument) and what was saved is put back. 0 is
/// answered.
pub fn raise(e: &mut Engine, signal: u32) -> u32 {
    let global = match signal {
        2 => Some(CTRLC_HANDLER),
        6 | 0x16 => Some(ABORT_HANDLER),
        0x15 => Some(CTRLBREAK_HANDLER),
        0xf => Some(TERM_HANDLER),
        4 | 8 | 0xb => None,
        _ => {
            refuse(e, EINVAL);
            return u32::MAX;
        }
    };
    let mut ptd = 0u32;
    let (slot, handler) = match global {
        Some(slot) => {
            let encoded = e.mem.u32(slot);
            let handler: u32 = typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded));
            (slot, handler)
        }
        None => {
            ptd = typed_call!(FAMILY, 0x00ed_1165, threads::getptd_noexit(e));
            if ptd == 0 {
                return u32::MAX;
            }
            let table = e.mem.u32(ptd.wrapping_add(0x5c));
            let entry: u32 = typed_call!(FAMILY, 0x00ed_df8a, siglookup(e, signal, table));
            let slot = entry.wrapping_add(8);
            (slot, e.mem.u32(slot))
        }
    };
    if handler == 1 {
        return 0;
    }
    if handler == 0 {
        typed_call!(FAMILY, 0x00ec_cedb, runtime::exit_quick(e, 3u32));
    }
    let locked = u32::from(global.is_some());
    if locked != 0 {
        typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 0u32));
    }
    let thread_signal = global.is_none();
    let (mut saved_pointers, mut saved_code) = (0, 0);
    if thread_signal {
        saved_pointers = e.mem.u32(ptd.wrapping_add(0x60));
        e.mem.set_u32(ptd.wrapping_add(0x60), 0);
        if signal == 8 {
            saved_code = e.mem.u32(ptd.wrapping_add(0x64));
            e.mem.set_u32(ptd.wrapping_add(0x64), 0x8c);
        }
    }
    if signal == 8 {
        let mut index = e.mem.u32(FIRST_FPE_INDEX);
        loop {
            let end = e
                .mem
                .u32(FPE_COUNT)
                .wrapping_add(e.mem.u32(FIRST_FPE_INDEX));
            if signed(index) >= signed(end) {
                break;
            }
            let table = e.mem.u32(ptd.wrapping_add(0x5c));
            e.mem.set_u32(
                index.wrapping_mul(0xc).wrapping_add(table).wrapping_add(8),
                0,
            );
            index = index.wrapping_add(1);
        }
    } else {
        let null: u32 = typed_call!(FAMILY, 0x00ed_0f89, crt_a::encoded_null(e));
        e.mem.set_u32(slot, null);
    }
    e.call(RAISE_FINALLY, &args![locked]);
    if signal == 8 {
        let code = e.mem.u32(ptd.wrapping_add(0x64));
        e.call(handler, &args![signal, code]);
    } else {
        e.call(handler, &args![signal]);
    }
    if thread_signal {
        e.mem.set_u32(ptd.wrapping_add(0x60), saved_pointers);
        if signal == 8 {
            e.mem.set_u32(ptd.wrapping_add(0x64), saved_code);
        }
    }
    0
}

/// `word ^= (!source ^ word) & mask` on the record word at `at`: the bits of `mask` become the
/// complement of `source`'s.
fn set_from_complement(e: &Engine, at: u32, source: u32, mask: u32) {
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word ^ ((!source ^ word) & mask));
}

/// The record word at `at` or'ed with `bits`.
fn set_bits(e: &Engine, at: u32, bits: u32) {
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word | bits);
}

// Typed from 00ed5255
/// `__raise_exc_ex`, cdecl: the `_FPIEEE_RECORD`, the control word's address, the exception flags,
/// the operation code, the operand's and the result's addresses, and whether they are floats. The
/// record's cause, enable and status words are cleared; each flag (inexact 0x10, underflow 2,
/// overflow 1, divide-by-zero 4, invalid 8) sets its cause bit and picks the exception code (the
/// last one wins). The enable bits are the control word's masks inverted; the status bits come from
/// `__statfp`; the rounding mode and precision are copied from the control word, the operation code
/// stored at bit 5. The operand and result are stored (as floats or doubles, through the x87) with
/// their formats, the status cleared (`__clrfp`) and `RaiseException(code, 0, 1, &record)` raised.
/// Afterwards the control word takes the record's enable bits (each set one unmasks its exception),
/// rounding mode and precision (the precision cases also clear the rounding bits, as the exe's mask
/// `0xFFFFF3FF` does), and the result is stored back from the record.
#[allow(clippy::too_many_arguments)]
pub fn raise_exc_ex(
    e: &mut Engine,
    record: u32,
    control: u32,
    flags: u32,
    operation: u32,
    operand: u32,
    result: u32,
    is_float: u32,
) {
    let cause = record.wrapping_add(4);
    let enable = record.wrapping_add(8);
    let status = record.wrapping_add(0xc);
    e.mem.set_u32(cause, 0);
    e.mem.set_u32(enable, 0);
    e.mem.set_u32(status, 0);
    let mut code = flags;
    for (flag, bit, exception) in [
        (0x10u8, 1u32, 0xc000_008fu32),
        (2, 2, 0xc000_0093),
        (1, 4, 0xc000_0091),
        (4, 8, 0xc000_008e),
        (8, 0x10, 0xc000_0090),
    ] {
        if low_byte(flags) & flag != 0 {
            set_bits(e, cause, bit);
            code = exception;
        }
    }
    let word = e.mem.u32(control);
    set_from_complement(e, enable, word << 4, 0x10);
    set_from_complement(e, enable, word.wrapping_add(word), 8);
    set_from_complement(e, enable, word >> 1, 4);
    set_from_complement(e, enable, word >> 3, 2);
    set_from_complement(e, enable, word >> 5, 1);
    let fpu_status = low_byte(e.call(STATFP, &args![]).u32());
    for (bit, value) in [(1u8, 0x10u32), (4, 8), (8, 4), (0x10, 2), (0x20, 1)] {
        if fpu_status & bit != 0 {
            set_bits(e, status, value);
        }
    }
    let first = e.mem.u32(record);
    let first = match word & 0xc00 {
        0 => first & 0xffff_fffc,
        0x400 => (first & 0xffff_fffd) | 1,
        0x800 => (first & 0xffff_fffe) | 2,
        _ => first | 3,
    };
    let first = match word & 0x300 {
        0 => (first & 0xffff_ffeb) | 8,
        0x200 => (first & 0xffff_ffe7) | 4,
        0x300 => first & 0xffff_ffe3,
        _ => first,
    };
    e.mem
        .set_u32(record, first ^ ((operation << 5 ^ first) & 0x1_ffe0));
    let operand_format = record.wrapping_add(0x20);
    let result_format = record.wrapping_add(0x60);
    set_bits(e, operand_format, 1);
    if is_float != 0 {
        let w = e.mem.u32(operand_format);
        e.mem.set_u32(operand_format, w & 0xffff_ffe1);
        let value = x87_load32(e.mem.u32(operand));
        e.mem.set_u32(record.wrapping_add(0x10), x87_store32(value));
        set_bits(e, result_format, 1);
        let w = e.mem.u32(result_format);
        e.mem.set_u32(result_format, w & 0xffff_ffe1);
        let value = x87_load32(e.mem.u32(result));
        e.mem.set_u32(record.wrapping_add(0x50), x87_store32(value));
    } else {
        let w = e.mem.u32(operand_format);
        e.mem.set_u32(operand_format, (w & 0xffff_ffe3) | 2);
        let value = x87_load64(e.mem.u64(operand));
        e.mem.set_u64(record.wrapping_add(0x10), value.to_bits());
        set_bits(e, result_format, 1);
        let w = e.mem.u32(result_format);
        e.mem.set_u32(result_format, (w & 0xffff_ffe3) | 2);
        let value = x87_load64(e.mem.u64(result));
        e.mem.set_u64(record.wrapping_add(0x50), value.to_bits());
    }
    e.call(CLRFP, &args![]);
    // The argument array is the record's own stack slot (`LEA EAX, [EBP+8]`).
    let record = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, record);
        e.call(RAISE_EXCEPTION, &args![code, 0u32, 1u32, slot]);
        e.mem.u32(slot)
    });
    let enable = e.mem.u8(record.wrapping_add(8));
    for (bit, unmask) in [(0x10u8, 1u32), (8, 4), (4, 8), (2, 0x10), (1, 0x20)] {
        if enable & bit != 0 {
            let w = e.mem.u32(control);
            e.mem.set_u32(control, w & !unmask);
        }
    }
    let first = e.mem.u32(record);
    let w = e.mem.u32(control);
    let w = match first & 3 {
        0 => w & 0xffff_f3ff,
        1 => (w & 0xffff_f7ff) | 0x400,
        2 => (w & 0xffff_fbff) | 0x800,
        _ => w | 0xc00,
    };
    e.mem.set_u32(control, w);
    let w = match (first >> 2) & 7 {
        0 => (w & 0xffff_f3ff) | 0x300,
        1 => (w & 0xffff_f3ff) | 0x200,
        2 => w & 0xffff_f3ff,
        _ => w,
    };
    e.mem.set_u32(control, w);
    if is_float != 0 {
        let value = x87_load32(e.mem.u32(record.wrapping_add(0x50)));
        e.mem.set_u32(result, x87_store32(value));
    } else {
        let value = x87_load64(e.mem.u64(record.wrapping_add(0x50)));
        e.mem.set_u64(result, value.to_bits());
    }
}

// Typed from 00eccaa5
/// `__getdcwd_nolock`, cdecl: drive (0 the current one, 1 = A), target (null: a new block), size.
/// An invalid drive sets `_doserrno` to `ERROR_INVALID_DRIVE` and `errno` to `EACCES`, reports and
/// answers null; a target with a size of 0 or below `EINVAL`. The directory is `GetFullPathNameA` of
/// `"X:."` (or `"."` for the current drive's number 0): into the target, which must hold it (else
/// `ERANGE`, emptied); without one into a `calloc` block of the larger of the size and the needed
/// length (none: `ENOMEM`, `_doserrno` 8). A failing or short second call maps `GetLastError`
/// (`_dosmaperr`) and answers null (the block is not freed).
pub fn getdcwd_nolock(e: &mut Engine, drive: u32, target: u32, size: u32) -> u32 {
    let number = if drive != 0 {
        let valid: u32 = typed_call!(FAMILY, 0x00ec_ca6c, validdrive(e, drive));
        if valid == 0 {
            set_doserrno(e, 0xf);
            refuse(e, EACCES);
            return 0;
        }
        drive
    } else {
        typed_call!(FAMILY, 0x00ed_74ad, super::stat::getdrive(e))
    };
    let room = if target != 0 {
        if signed(size) <= 0 {
            refuse(e, EINVAL);
            return 0;
        }
        e.mem.set_u8(target, 0);
        size
    } else {
        0
    };
    // The frame: the file-part word (`EBP-0x8`) and the path text (`EBP-0x4`, four bytes).
    e.with_stack(8, |e, frame| {
        let file_part = frame.addr();
        let path = file_part + 4;
        if number != 0 {
            e.mem
                .write(path, &[low_byte(number).wrapping_add(0x40), b':', b'.', 0]);
        } else {
            e.mem.write(path, &[b'.', 0]);
        }
        let needed = e
            .call(GET_FULL_PATH_NAME_A, &args![path, room, target, file_part])
            .u32();
        if needed == 0 {
            map_last_error(e);
            return 0;
        }
        if target != 0 {
            if signed(needed) < signed(room) {
                return target;
            }
            set_errno(e, ERANGE);
            e.mem.set_u8(target, 0);
            return 0;
        }
        let size = if signed(needed) > signed(size) {
            needed
        } else {
            size
        };
        let block = e.call(CALLOC, &args![size, 1u32]).u32();
        if block == 0 {
            set_errno(e, ENOMEM);
            set_doserrno(e, 8);
            return 0;
        }
        let written = e
            .call(GET_FULL_PATH_NAME_A, &args![path, size, block, file_part])
            .u32();
        if written != 0 && signed(written) < signed(size) {
            return block;
        }
        map_last_error(e);
        0
    })
}

// Typed from 00ed707b
/// `__fullpath`, cdecl: target (null: a new block), relative path, size. No path, or an empty one,
/// is the current directory (`__getcwd`). Without a target the needed length (`GetFullPathNameA`
/// with no buffer; 0 maps `GetLastError`) or the size, whichever is larger, is allocated (`calloc`;
/// none: `ENOMEM`); a target needs a size (else `EINVAL`, reported). The full path is written there:
/// not fitting is `ERANGE`, a failure maps `GetLastError`, either freeing the block made here; else
/// the buffer.
pub fn fullpath(e: &mut Engine, target: u32, path: u32, size: u32) -> u32 {
    if path == 0 || e.mem.u8(path) == 0 {
        return typed_call!(FAMILY, 0x00ec_cbdc, getcwd(e, target, size));
    }
    let (buffer, room) = if target == 0 {
        let needed = e
            .call(GET_FULL_PATH_NAME_A, &args![path, 0u32, 0u32, 0u32])
            .u32();
        if needed == 0 {
            map_last_error(e);
            return 0;
        }
        let room = size.max(needed);
        let block = e.call(CALLOC, &args![room, 1u32]).u32();
        if block == 0 {
            set_errno(e, ENOMEM);
            return 0;
        }
        (block, room)
    } else {
        if size == 0 {
            refuse(e, EINVAL);
            return 0;
        }
        (target, size)
    };
    let written = e.with_stack(4, |e, file_part| {
        e.call(
            GET_FULL_PATH_NAME_A,
            &args![path, room, buffer, file_part.addr()],
        )
        .u32()
    });
    if written >= room {
        if target == 0 {
            e.call(FREE, &args![buffer]);
        }
        set_errno(e, ERANGE);
        return 0;
    }
    if written == 0 {
        if target == 0 {
            e.call(FREE, &args![buffer]);
        }
        map_last_error(e);
        return 0;
    }
    buffer
}

// Typed from 00ec91dc
/// `__fullpath_helper`, cdecl: target, path, size, an out word. `errno` is saved and cleared around
/// `__fullpath`; success restores it and answers the buffer. A failure other than `ERANGE` answers
/// null (leaving that `errno`); `ERANGE` restores `errno` and asks again for a new block, stored in
/// the out word and answered.
pub fn fullpath_helper(e: &mut Engine, target: u32, path: u32, size: u32, out: u32) -> u32 {
    let saved = errno_value(e);
    set_errno(e, 0);
    let result: u32 = typed_call!(FAMILY, 0x00ed_707b, fullpath(e, target, path, size));
    let slot = errno_slot(e);
    if result != 0 {
        e.mem.set_u32(slot, saved);
        return result;
    }
    if e.mem.u32(slot) != ERANGE {
        return 0;
    }
    set_errno(e, saved);
    let block: u32 = typed_call!(FAMILY, 0x00ed_707b, fullpath(e, 0u32, path, 0u32));
    e.mem.set_u32(out, block);
    block
}

// Typed from 00ecbaa8
/// `_strupr_s_l_stat`, `EDI` the text, then its size and the `_LocaleUpdate` object. No text, or no
/// end within the size (`_strnlen`; the text is emptied), is `EINVAL` (reported, answered). Without
/// a `LC_CTYPE` handle `a`..`z` become upper case in place and 0 is answered. Otherwise
/// `___crtLCMapStringA` (`LCMAP_UPPERCASE`, the locale's code page, failing on invalid characters)
/// gives the length (0: `EILSEQ`, answered), which must fit the size (else emptied, `ERANGE`), maps
/// into a `_malloca` buffer (none: `ENOMEM`) that `strcpy_s` copies back (a failed map is `EILSEQ`),
/// and the buffer is released (`__freea`).
pub fn strupr_s_l_stat(e: &mut Engine, text: u32, size: u32, update: u32) -> u32 {
    if text == 0 {
        return refuse(e, EINVAL);
    }
    let length: u32 = typed_call!(
        FAMILY,
        0x00ed_5d55,
        super::string_b::strnlen(e, Ptr::new(text), size)
    );
    if length >= size {
        e.mem.set_u8(text, 0);
        return refuse(e, EINVAL);
    }
    let info = e.mem.u32(update);
    let lcid = e.mem.u32(info.wrapping_add(0x14));
    if lcid == 0 {
        let mut at = text;
        while e.mem.u8(at) != 0 {
            let c = e.mem.u8(at);
            if c.is_ascii_lowercase() {
                e.mem.set_u8(at, c - 0x20);
            }
            at = at.wrapping_add(1);
        }
        return 0;
    }
    let code_page = e.mem.u32(info.wrapping_add(4));
    let needed: u32 = typed_call!(
        FAMILY,
        0x00ed_0883,
        super::stat::crt_lc_map_string_a(
            e,
            update,
            lcid,
            0x200u32,
            text,
            u32::MAX,
            0u32,
            0u32,
            code_page,
            1u32
        )
    );
    if needed == 0 {
        set_errno(e, EILSEQ);
        return errno_value(e);
    }
    if size < needed {
        e.mem.set_u8(text, 0);
        return refuse(e, ERANGE);
    }
    let mapped = if signed(needed) > 0 {
        lcmap::with_malloca(e, needed.wrapping_add(8), |e, buffer| {
            let info = e.mem.u32(update);
            let lcid = e.mem.u32(info.wrapping_add(0x14));
            let code_page = e.mem.u32(info.wrapping_add(4));
            let mapped: u32 = typed_call!(
                FAMILY,
                0x00ed_0883,
                super::stat::crt_lc_map_string_a(
                    e,
                    update,
                    lcid,
                    0x200u32,
                    text,
                    u32::MAX,
                    buffer,
                    needed,
                    code_page,
                    1u32
                )
            );
            let result = if mapped != 0 {
                let copied: i32 = typed_call!(
                    FAMILY,
                    0x00ec_65a6,
                    super::string_b::strcpy_s(e, Ptr::new(text), size, Ptr::new(buffer))
                );
                unsigned(copied)
            } else {
                set_errno(e, EILSEQ);
                EILSEQ
            };
            typed_call!(FAMILY, 0x00ec_8e14, crt_e::freea(e, buffer));
            result
        })
    } else {
        None
    };
    match mapped {
        Some(result) => result,
        None => {
            set_errno(e, ENOMEM);
            errno_value(e)
        }
    }
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_8d33, strtoul(u32, u32, u32) -> u32),
        entry!(0x00ee_1dac, set_error_mode(u32) -> u32),
        entry!(0x00ed_df8a, siglookup(u32, u32) -> u32),
        entry!(0x00ec_ca6c, validdrive(u32) -> u32),
        entry!(0x00ec_cbdc, getcwd(u32, u32) -> u32),
        entry!(0x00ec_bc26, strupr_s_l(u32, u32, u32) -> u32),
        entry!(0x00ec_baa8, strupr_s_l_stat(u32, u32, u32) -> u32),
        entry!(0x00ec_f335, abort()),
        entry!(0x00ed_dfce, raise(u32) -> u32),
        entry!(0x00ed_5255, raise_exc_ex(u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00ec_caa5, getdcwd_nolock(u32, u32, u32) -> u32),
        entry!(0x00ed_707b, fullpath(u32, u32, u32) -> u32),
        entry!(0x00ec_91dc, fullpath_helper(u32, u32, u32, u32) -> u32),
    ]
}
