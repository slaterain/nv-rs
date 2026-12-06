//! The runtime pieces of the translation's `units/crt/misc4.rs` (batch core-007): `_purecall` and
//! `_set_abort_behavior`, the `std::exception` family (the constructors of `exception`,
//! `bad_typeid` and `bad_exception`, `what`, and the scalar deleting destructors of `exception`,
//! `bad_cast` and `bad_exception`), `vprintf_helper`, `_ftelli64` and `_fseeki64`, `__cexit`,
//! `fast_error_exit`, `terminate`, `unexpected`, `_inconsistency`, the float `atan2` wrapper, and the
//! `__finally` blocks of the functions around them (LIBCMT/libcpmt of MSVC 2008). `strcmp` and
//! `type_info::operator==` of the same file are `string.rs`'s.
//!
//! A `__finally` block runs on its function's frame; the frame word or register it reads is its
//! argument here. The structured exception frames (`__SEH_prolog4`, the filters of `terminate` and
//! `_inconsistency` that catch what a handler throws) are not modelled, as in the translations: a
//! function runs its `__finally` block on the way out by calling it. `malloc` (`00ecd1c7`) is
//! overridable (HeapReplacer) and is called by address, as are the exception destructor,
//! `operator delete`, `abort`, `_getptd`, the message routines, the low-level stream routines and
//! the float `atan2` worker, which are not this family's.
//!
//! **Floats.** Only the `atan2` wrapper has one: it copies its two floats (`FLD`/`FSTP`, which
//! quiets a signalling NaN) and hands back the worker's `ST0`.

use super::{crt_b, math, runtime, stdio, string, FAMILY};
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `malloc` (`00ecd1c7`, overridable), `strcpy_s` (`00ec65a6`) and `operator delete`
/// (`00401030`), cdecl.
const MALLOC: u32 = 0x00ec_d1c7;
const STRCPY_S: u32 = 0x00ec_65a6;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `std::exception`'s destructor (`00ec79a1`, thiscall).
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;
/// The vtables of `std::exception` (`010f1fa4`), `std::bad_cast` (`010f1fc4`), `std::bad_typeid`
/// (`010f1fd0`) and `std::bad_exception` (`010f20a8`), and the text `what` answers for an exception
/// without one (`010f1fac`, "Unknown exception").
const EXCEPTION_VTABLE: u32 = 0x010f_1fa4;
const BAD_CAST_VTABLE: u32 = 0x010f_1fc4;
const BAD_TYPEID_VTABLE: u32 = 0x010f_1fd0;
const BAD_EXCEPTION_VTABLE: u32 = 0x010f_20a8;
const UNKNOWN_EXCEPTION: u32 = 0x010f_1fac;
/// `_NMSG_WRITE` (`00ed290c`), `abort` (`00ecf335`), `_getptd` (`00ed11de`) and `_FF_MSGBANNER`
/// (`00ed2ab7`), cdecl.
const NMSG_WRITE: u32 = 0x00ed_290c;
const ABORT: u32 = 0x00ec_f335;
const GETPTD: u32 = 0x00ed_11de;
const FF_MSGBANNER: u32 = 0x00ed_2ab7;
/// The encoded `_purecall` handler (`01270464`), the encoded `_inconsistency` hook (`0126fe10`),
/// the abort behaviour flags (`__abort_behavior`, `011c1cac`) and the error mode
/// (`__error_mode`, `0126fdb4`).
const PURECALL_HANDLER: u32 = 0x0127_0464;
const INCONSISTENCY_HOOK: u32 = 0x0126_fe10;
const ABORT_BEHAVIOR: u32 = 0x011c_1cac;
const ERROR_MODE: u32 = 0x0126_fdb4;
/// `_stbuf` (`00ed7d48`), `_ftbuf` (`00ed7de4`), `_ftelli64_nolock` (`00eded40`) and
/// `_fseeki64_nolock` (`00edf0d6`), cdecl.
const STBUF: u32 = 0x00ed_7d48;
const FTBUF: u32 = 0x00ed_7de4;
const FTELLI64_NOLOCK: u32 = 0x00ed_ed40;
const FSEEKI64_NOLOCK: u32 = 0x00ed_f0d6;
/// `_unlock` (`00edde5f`, cdecl: the lock number).
const UNLOCK: u32 = 0x00ed_de5f;
/// The float `atan2` worker (`004b5570`, cdecl: two floats; the result in `ST0`).
const ATAN2_FLOAT_WORKER: u32 = 0x004b_5570;

// Typed from 004b5550
/// The float `atan2` (cdecl: y, x as floats): the worker (`004b5570`) on copies of both, which
/// `FLD`/`FSTP` pass on quiet when they are signalling NaNs; its `ST0` is the result.
pub fn atan2_float(e: &mut Engine, y: f32, x: f32) -> f32 {
    e.call(ATAN2_FLOAT_WORKER, &args![x87_quiet(y), x87_quiet(x)])
        .f32()
}

// Typed from 00ec60fa
/// `_purecall` (LIBCMT/purevirt.c, no arguments): the handler `_set_purecall_handler` left
/// (decoded from `01270464`) runs when there is one, then runtime error 25 is written
/// (`_NMSG_WRITE(0x19)`), the abort message turned off (`_set_abort_behavior(0, 1)`) and `abort`
/// reached (a jump).
pub fn purecall(e: &mut Engine) {
    let encoded = e.mem.u32(PURECALL_HANDLER);
    let handler = typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded));
    if handler != 0 {
        e.call(handler, &args![]);
    }
    e.call(NMSG_WRITE, &args![0x19u32]);
    typed_call!(FAMILY, 0x00ec_f44c, set_abort_behavior(e, 0u32, 1u32));
    e.call(ABORT, &args![]);
}

/// A copy of the text at `text` in a new `malloc` block of its length plus one (`strlen`,
/// `malloc`, `strcpy_s`), or 0 when the allocation fails.
fn copy_text(e: &mut Engine, text: u32) -> u32 {
    let size = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text)).wrapping_add(1);
    let copy = e.call(MALLOC, &args![size]).u32();
    if copy != 0 {
        e.call(STRCPY_S, &args![copy, size, text]);
    }
    copy
}

// Typed from 00ec78f1
/// `std::exception::exception(const char* const&)` (thiscall, one word: the address of the text
/// pointer; `RET 4`): the `std::exception` vtable, a copy of the text at +4 (0 for a null text or
/// a failed allocation) and 1 ("owns its text") at +8. Answers `this`.
pub fn exception_from_text(e: &mut Engine, this: u32, text_ref: u32) -> u32 {
    e.mem.set_u32(this, EXCEPTION_VTABLE);
    let text = e.mem.u32(text_ref);
    let copy = if text != 0 { copy_text(e, text) } else { 0 };
    e.mem.set_u32(this.wrapping_add(4), copy);
    e.mem.set_u32(this.wrapping_add(8), 1);
    this
}

// Typed from 00ec7944
/// `std::exception`'s copy constructor (thiscall, one word: the other exception; `RET 4`): the
/// `std::exception` vtable and the other's "owns its text" word (+8); an owned text is copied (0
/// for none or a failed allocation), a borrowed one shared. Answers `this`.
pub fn exception_copy(e: &mut Engine, this: u32, other: u32) -> u32 {
    e.mem.set_u32(this, EXCEPTION_VTABLE);
    let owns = e.mem.u32(other.wrapping_add(8));
    e.mem.set_u32(this.wrapping_add(8), owns);
    let text = e.mem.u32(other.wrapping_add(4));
    let kept = if owns == 0 {
        text
    } else if text != 0 {
        copy_text(e, text)
    } else {
        0
    };
    e.mem.set_u32(this.wrapping_add(4), kept);
    this
}

// Typed from 00ec79b7
/// `std::exception::what` (thiscall, no stack words): the text (+4), or "Unknown exception"
/// (`010f1fac`) when there is none.
pub fn exception_what(e: &mut Engine, this: u32) -> u32 {
    let text = e.mem.u32(this.wrapping_add(4));
    if text != 0 {
        text
    } else {
        UNKNOWN_EXCEPTION
    }
}

/// An exception constructed from a text (`00ec78f1` on the address of the stack word holding
/// it), then given `vtable`. Answers `this`.
fn derived_from_text(e: &mut Engine, this: u32, text: u32, vtable: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, text);
        typed_call!(FAMILY, 0x00ec_78f1, exception_from_text(e, this, slot));
    });
    e.mem.set_u32(this, vtable);
    this
}

// Typed from 00ec7a0a
/// `std::bad_typeid::bad_typeid(const char*)` (thiscall, one word; `RET 4`): the exception
/// constructor on the address of its argument, then the `bad_typeid` vtable. Answers `this`.
pub fn bad_typeid_from_text(e: &mut Engine, this: u32, text: u32) -> u32 {
    derived_from_text(e, this, text, BAD_TYPEID_VTABLE)
}

// Typed from 00ec7a28
/// `std::bad_typeid`'s copy constructor (thiscall, one word; `RET 4`): the exception copy
/// constructor, then the `bad_typeid` vtable. Answers `this`.
pub fn bad_typeid_copy(e: &mut Engine, this: u32, other: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_7944, exception_copy(e, this, other));
    e.mem.set_u32(this, BAD_TYPEID_VTABLE);
    this
}

/// A scalar deleting destructor: `vtable` first when there is one, the exception destructor, then
/// `operator delete` when bit 0 of `flags` is set. Answers `this`.
fn deleting_destructor(e: &mut Engine, this: u32, flags: u32, vtable: Option<u32>) -> u32 {
    if let Some(vtable) = vtable {
        e.mem.set_u32(this, vtable);
    }
    e.call(EXCEPTION_DTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ec7a8a
/// `std::exception`'s scalar deleting destructor (thiscall, one word: the flags; `RET 4`).
pub fn exception_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, None)
}

// Typed from 00ec7aab
/// `std::bad_cast`'s scalar deleting destructor (thiscall, one word; `RET 4`): its vtable, then as
/// `std::exception`'s.
pub fn bad_cast_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, Some(BAD_CAST_VTABLE))
}

// Typed from 00ecbdd0
/// `vprintf_helper` (LIBCMT/vprintf.c; cdecl: output function, format, locale, argument list), on
/// `stdout` (`__iob_func() + 0x20`). A null format sets `errno` to `EINVAL` (0x16), reports the
/// invalid parameter and answers -1. Otherwise, with the stream locked, the output function
/// (cdecl: stream, format, locale, arguments) runs between `_stbuf` and `_ftbuf`, the `__finally`
/// block unlocks the stream, and the output function's result is answered.
pub fn vprintf_helper(e: &mut Engine, output: u32, format: u32, locale: u32, list: u32) -> i32 {
    let stream = typed_call!(FAMILY, 0x00ec_df44, super::crt_a::iob_func(e))
        .addr()
        .wrapping_add(0x20);
    if format == 0 {
        let errno = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
        e.mem.set_u32(errno.addr(), 0x16);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return -1;
    }
    typed_call!(FAMILY, 0x00ec_e01b, stdio::lock_file(e, Ptr::new(stream)));
    let buffering = e.call(STBUF, &args![stream]).u32();
    let result = e.call(output, &args![stream, format, locale, list]).i32();
    e.call(FTBUF, &args![buffering, stream]);
    typed_call!(FAMILY, 0x00ec_be58, vprintf_helper_finally(e, stream));
    result
}

/// `_unlock_file` of `stream`: what each `__finally` block of a stream function does.
fn unlock_stream(e: &mut Engine, stream: u32) {
    typed_call!(FAMILY, 0x00ec_e08e, stdio::unlock_file(e, Ptr::new(stream)));
}

// Typed from 00ecbe58
/// The `__finally` block of `vprintf_helper` (`00ecbdd0`): `_unlock_file` of the stream (`ESI`).
pub fn vprintf_helper_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ecc334
/// `fast_error_exit` (cdecl: the runtime error number): the banner (`_FF_MSGBANNER`) when the error
/// mode is 1 (`_OUT_TO_STDERR`), the message (`_NMSG_WRITE`), then `__crtExitProcess(255)`.
pub fn fast_error_exit(e: &mut Engine, error: u32) {
    if e.mem.u32(ERROR_MODE) == 1 {
        e.call(FF_MSGBANNER, &args![]);
    }
    e.call(NMSG_WRITE, &args![error]);
    typed_call!(FAMILY, 0x00ec_cca9, runtime::crt_exit_process(e, 0xff));
}

// Typed from 00eccef1
/// `__cexit` (no arguments): `doexit(0, 0, 1)`, the exit tables run and the call returning.
pub fn cexit(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ec_cd99, runtime::doexit(e, 0, 0, 1));
}

// Typed from 00ecd4c6
/// The `__finally` block of `fputc` (`00ecd3c2`): `_unlock_file` of the stream (`ESI`).
pub fn fputc_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ecd627
/// The `__finally` block of `ungetc` (`00ecd5bf`): `_unlock_file` of `[EBP+0xC]` (the stream).
pub fn ungetc_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ecd72d
/// The `__finally` block of `fgetc` (`00ecd631`): `_unlock_file` of the stream (`ESI`).
pub fn fgetc_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ecd8dc
/// The `__finally` block of `setvbuf` (`00ecd7e8`): `_unlock_file` of `[EBP+8]` (the stream).
pub fn setvbuf_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ece2d2
/// `std::bad_exception::bad_exception(const char*)` (thiscall, one word; `RET 4`): the exception
/// constructor on the address of its argument, then the `bad_exception` vtable. Answers `this`.
pub fn bad_exception_from_text(e: &mut Engine, this: u32, text: u32) -> u32 {
    derived_from_text(e, this, text, BAD_EXCEPTION_VTABLE)
}

// Typed from 00ece2fb
/// `std::bad_exception`'s scalar deleting destructor (thiscall, one word; `RET 4`): its vtable,
/// then as `std::exception`'s.
pub fn bad_exception_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, Some(BAD_EXCEPTION_VTABLE))
}

// Typed from 00ecf05a
/// The `__finally` block of `_tmpfile_helper` (`00ecef9e`): `_unlock_file` of `[EBP+8]`.
pub fn tmpfile_helper_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00ecf44c
/// `_set_abort_behavior` (cdecl: flags, mask): the bits of `mask` in `__abort_behavior`
/// (`011c1cac`) become those of `flags`. Answers the old value.
pub fn set_abort_behavior(e: &mut Engine, flags: u32, mask: u32) -> u32 {
    let old = e.mem.u32(ABORT_BEHAVIOR);
    e.mem
        .set_u32(ABORT_BEHAVIOR, (!mask & old) | (flags & mask));
    old
}

// Typed from 00ed14b4
/// `terminate` (no arguments): the thread's terminate handler (`_getptd()` +0x78) runs when there
/// is one, then `abort`.
pub fn terminate(e: &mut Engine) {
    let ptd = e.call(GETPTD, &args![]).u32();
    let handler = e.mem.u32(ptd.wrapping_add(0x78));
    if handler != 0 {
        e.call(handler, &args![]);
    }
    e.call(ABORT, &args![]);
}

// Typed from 00ed14ed
/// `unexpected` (no arguments): the thread's unexpected handler (`_getptd()` +0x7C) runs when there
/// is one, then `terminate` (a jump).
pub fn unexpected(e: &mut Engine) {
    let ptd = e.call(GETPTD, &args![]).u32();
    let handler = e.mem.u32(ptd.wrapping_add(0x7c));
    if handler != 0 {
        e.call(handler, &args![]);
    }
    typed_call!(FAMILY, 0x00ed_14b4, terminate(e));
}

// Typed from 00ed1500
/// `_inconsistency` (no arguments): the hook (decoded from `0126fe10`) runs when there is one, then
/// `terminate`.
pub fn inconsistency(e: &mut Engine) {
    let encoded = e.mem.u32(INCONSISTENCY_HOOK);
    let hook = typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded));
    if hook != 0 {
        e.call(hook, &args![]);
    }
    typed_call!(FAMILY, 0x00ed_14b4, terminate(e));
}

// Typed from 00ed1709
/// The `__finally` block of `type_info::_Type_info_dtor` (`00ed16a2`): `_unlock(0xE)`.
pub fn type_info_dtor_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![0xeu32]);
}

// Typed from 00ed4145
/// The `__finally` block of `__setmbcp` (`00ed3fe4`): `_unlock(0xD)`, the multibyte lock.
pub fn setmbcp_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![0xdu32]);
}

// Typed from 00edf08c
/// `_ftelli64` (cdecl: the stream): `_ftelli64_nolock` (`00eded40`) with the stream locked; its
/// 64-bit position (`EDX:EAX`) is answered.
pub fn ftelli64(e: &mut Engine, stream: u32) -> u64 {
    typed_call!(FAMILY, 0x00ec_e01b, stdio::lock_file(e, Ptr::new(stream)));
    let position = e.call(FTELLI64_NOLOCK, &args![stream]).u64();
    typed_call!(FAMILY, 0x00ed_f0cc, ftelli64_finally(e, stream));
    position
}

// Typed from 00edf0cc
/// The `__finally` block of `_ftelli64` (`00edf08c`): `_unlock_file` of `[EBP+8]` (the stream).
pub fn ftelli64_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

// Typed from 00edf172
/// `_fseeki64` (cdecl: stream, the 64-bit offset as two words, origin): `_fseeki64_nolock`
/// (`00edf0d6`) with the stream locked; its result is answered.
pub fn fseeki64(e: &mut Engine, stream: u32, low: u32, high: u32, origin: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_e01b, stdio::lock_file(e, Ptr::new(stream)));
    let result = e
        .call(FSEEKI64_NOLOCK, &args![stream, low, high, origin])
        .i32();
    typed_call!(FAMILY, 0x00ed_f1b7, fseeki64_finally(e, stream));
    result
}

// Typed from 00edf1b7
/// The `__finally` block of `_fseeki64` (`00edf172`): `_unlock_file` of `[EBP+8]` (the stream).
pub fn fseeki64_finally(e: &mut Engine, stream: u32) {
    unlock_stream(e, stream);
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_5550, atan2_float(f32, f32) -> f32),
        entry!(0x00ec_60fa, purecall()),
        entry!(0x00ec_78f1, exception_from_text(u32, u32) -> u32),
        entry!(0x00ec_7944, exception_copy(u32, u32) -> u32),
        entry!(0x00ec_79b7, exception_what(u32) -> u32),
        entry!(0x00ec_7a0a, bad_typeid_from_text(u32, u32) -> u32),
        entry!(0x00ec_7a28, bad_typeid_copy(u32, u32) -> u32),
        entry!(0x00ec_7a8a, exception_deleting_destructor(u32, u32) -> u32),
        entry!(0x00ec_7aab, bad_cast_deleting_destructor(u32, u32) -> u32),
        entry!(0x00ec_bdd0, vprintf_helper(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_be58, vprintf_helper_finally(u32)),
        entry!(0x00ec_c334, fast_error_exit(u32)),
        entry!(0x00ec_cef1, cexit()),
        entry!(0x00ec_d4c6, fputc_finally(u32)),
        entry!(0x00ec_d627, ungetc_finally(u32)),
        entry!(0x00ec_d72d, fgetc_finally(u32)),
        entry!(0x00ec_d8dc, setvbuf_finally(u32)),
        entry!(0x00ec_e2d2, bad_exception_from_text(u32, u32) -> u32),
        entry!(0x00ec_e2fb, bad_exception_deleting_destructor(u32, u32) -> u32),
        entry!(0x00ec_f05a, tmpfile_helper_finally(u32)),
        entry!(0x00ec_f44c, set_abort_behavior(u32, u32) -> u32),
        entry!(0x00ed_14b4, terminate()),
        entry!(0x00ed_14ed, unexpected()),
        entry!(0x00ed_1500, inconsistency()),
        entry!(0x00ed_1709, type_info_dtor_finally()),
        entry!(0x00ed_4145, setmbcp_finally()),
        entry!(0x00ed_f08c, ftelli64(u32) -> u64),
        entry!(0x00ed_f0cc, ftelli64_finally(u32)),
        entry!(0x00ed_f172, fseeki64(u32, u32, u32, u32) -> i32),
        entry!(0x00ed_f1b7, fseeki64_finally(u32)),
    ]
}
