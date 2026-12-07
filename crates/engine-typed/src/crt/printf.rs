//! The string `printf` family of the translation's `units/crt/printf.rs` (batch core-012): `sprintf`,
//! `vsprintf` and `_vsprintf_l`, `vsprintf_s`, `_vsprintf_s_l` and `_vsnprintf_helper`, `_snprintf`
//! and `_vsnprintf_l`; and the floating-point helpers the `printf` cores reach through the encoded
//! `_cfltcvt_tab`: `__cfltcvt_l` and `__cfltcvt`, `__cftog_l`, `__forcdecpt_l` and `__forcdecpt`,
//! `__cropzeros_l` and `__cropzeros`, `__positive` and `__fassign` (LIBCMT of MSVC 2008).
//! `_output_s_l` of the same file is [`super::output`]'s, beside `_output_l`.
//!
//! The string functions write through a `FILE` on their own frame (`_IOWRT | _IOSTRG`, 0x42; `_ptr`
//! and `_base` the buffer, `_cnt` the room capped at `0x7fffffff`), as the exe does, and the core
//! (`_output_l` or the output function given) and `_flsbuf` do the rest. The variadic ones take the
//! words their caller pushed and give the core the address of their copy, as the exe gives the
//! address of its own stack words.
//!
//! The conversions `__cfltcvt_l` picks between (`__cftoe_l`, `__cftof_l`, `__cftoa_l`) and
//! `__cftog_l`'s helpers (`__fltout2`, `__fptostr`, `__cftof2_l`, `__cftoe2_l`), `__fassign_l` and
//! `isdigit` are not this family's: they are called by address. `__cftog_l`'s stack cookie check
//! (`00ec408c`) is not made, as in its translation.
//!
//! **Floats.** Only `__positive` reads one: `FLDZ; FCOMP qword` and the status word's C0 and C3,
//! which no precision or rounding changes.

use super::{signed, unsigned, FAMILY};
use engine_core::abi::{Ret, RetVal};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `EINVAL` and `ERANGE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
/// `_output_s_l` (`00ed4685`), the output function `_vsprintf_s_l` hands `_vsnprintf_helper`.
const OUTPUT_S_L: u32 = 0x00ed_4685;
/// The conversions `__cfltcvt_l` picks between: `__cftoe_l` (`00ed1cb7`), `__cftof_l`
/// (`00ed2211`), `__cftoa_l` (`00ed1da7`); `__cftog_l`'s helpers `__fltout2` (`00edf36b`),
/// `__fptostr` (`00ee18cb`), `__cftof2_l` (`00ed211a`) and `__cftoe2_l` (`00ed1b48`); `__fassign_l`
/// (`00ed1aa7`) and `isdigit` (`00ec8860`), cdecl.
const CFTOE_L: u32 = 0x00ed_1cb7;
const CFTOF_L: u32 = 0x00ed_2211;
const CFTOA_L: u32 = 0x00ed_1da7;
const FLTOUT2: u32 = 0x00ed_f36b;
const FPTOSTR: u32 = 0x00ee_18cb;
const CFTOF2_L: u32 = 0x00ed_211a;
const CFTOE2_L: u32 = 0x00ed_1b48;
const FASSIGN_L: u32 = 0x00ed_1aa7;
const ISDIGIT: u32 = 0x00ec_8860;

/// The frame's string stream (0x20 bytes): `_ptr` +0, `_cnt` +4, `_base` +8, `_flag` +0xc.
const FILE_SIZE: u32 = 0x20;
/// `_IOWRT | _IOSTRG`.
const STRING_STREAM: u32 = 0x42;
/// The most room a string stream gets.
const ROOM_MAX: u32 = 0x7fff_ffff;

/// `errno` set to `code`, then the invalid-parameter report with five zeros.
fn report(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// The frame's string stream over `buffer` with `room` bytes.
fn string_stream(e: &mut Engine, file: u32, buffer: u32, room: u32) {
    e.mem.set_u32(file + 4, room);
    e.mem.set_u32(file + 0xc, STRING_STREAM);
    e.mem.set_u32(file + 8, buffer);
    e.mem.set_u32(file, buffer);
}

/// The room for a count: the count, at most `0x7fffffff`.
fn room(count: u32) -> u32 {
    if count > ROOM_MAX {
        ROOM_MAX
    } else {
        count
    }
}

/// The terminating zero: `_cnt` counted down; still not negative, a zero at `_ptr` (`None`); else
/// `_flsbuf(0, stream)`, whose answer is given.
fn put_terminator(e: &mut Engine, file: u32) -> Option<i32> {
    let left = e.mem.i32(file + 4).wrapping_sub(1);
    e.mem.set_i32(file + 4, left);
    if left >= 0 {
        let at = e.mem.u32(file);
        e.mem.set_u8(at, 0);
        None
    } else {
        Some(typed_call!(
            FAMILY,
            0x00ed_2d64,
            super::stream::flsbuf(e, 0u32, Ptr::new(file))
        ))
    }
}

/// `_output_l` on the stream at `file`.
fn output(e: &mut Engine, file: u32, format: u32, locale: u32, list: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x00ed_2f21,
        super::output::output_l(e, Ptr::new(file), Ptr::new(format), locale, list)
    )
}

/// The caller's argument words copied to a local, `f` run with its address (a `va_list`).
fn with_arguments<R>(e: &mut Engine, words: &[u32], f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let size = 4 * u32::try_from(words.len().max(1)).expect("printf: too many words");
    e.with_stack(size, |e, list| {
        let mut at = list.addr();
        for word in words {
            e.mem.set_u32(at, *word);
            at += 4;
        }
        f(e, list.addr())
    })
}

/// `_output_l` into a string stream over `buffer` with `room` bytes, a terminating zero after it
/// when `terminate` says so. Answers `_output_l`'s answer.
fn string_output(
    e: &mut Engine,
    buffer: u32,
    room: u32,
    format: u32,
    locale: u32,
    list: u32,
    terminate: bool,
) -> i32 {
    e.with_stack(FILE_SIZE, |e, file| {
        let file = file.addr();
        string_stream(e, file, buffer, room);
        let result = output(e, file, format, locale, list);
        if terminate {
            put_terminator(e, file);
        }
        result
    })
}

/// `sprintf` (cdecl, variadic: buffer, format, then the words the caller pushed). A null format,
/// then a null buffer, sets `errno` to `EINVAL`, reports and answers -1. Otherwise `_output_l`
/// writes into the frame's string stream (room `0x7fffffff`) with a null locale, the terminating
/// zero follows, and `_output_l`'s answer is given.
pub fn sprintf(e: &mut Engine, buffer: u32, format: u32, words: &[u32]) -> i32 {
    if format == 0 || buffer == 0 {
        report(e, EINVAL);
        return -1;
    }
    with_arguments(e, words, |e, list| {
        string_output(e, buffer, ROOM_MAX, format, 0, list, true)
    })
}

// Typed from 00ec623a
/// `sprintf`'s registry entry: buffer, format, then however many words the caller pushed
/// ([`sprintf`]).
pub fn sprintf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    sprintf(e, words[0], words[1], &words[2..]).into_ret()
}

// Typed from 00ec6c46
/// `_vsprintf_l`, cdecl: buffer, format, locale, argument list. As [`sprintf`] with the locale and
/// list given.
pub fn vsprintf_l(e: &mut Engine, buffer: u32, format: u32, locale: u32, list: u32) -> i32 {
    if format == 0 || buffer == 0 {
        report(e, EINVAL);
        return -1;
    }
    string_output(e, buffer, ROOM_MAX, format, locale, list, true)
}

// Typed from 00ec6cc4
/// `vsprintf`, cdecl: buffer, format, argument list: `_vsprintf_l` with a null locale.
pub fn vsprintf(e: &mut Engine, buffer: u32, format: u32, list: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x00ec_6c46,
        vsprintf_l(e, buffer, format, 0u32, list)
    )
}

// Typed from 00ec6a61
/// `_vsnprintf_helper`, cdecl: the output function, buffer, count, format, locale, argument list.
/// A null format, or a null buffer with a nonzero count, is `EINVAL` with the report and -1.
/// Otherwise the output function (cdecl: stream, format, locale, list) writes into the frame's
/// string stream (room the count, at most `0x7fffffff`); with no buffer its answer is given. A
/// non-negative answer gets the terminating zero and is given, unless the zero went to `_flsbuf`
/// and it answered -1. Then, as for a negative answer, the buffer's last byte (`count - 1`) is
/// cleared and the answer is -1 when the room left was not negative before it, -2 when it was.
pub fn vsnprintf_helper(
    e: &mut Engine,
    output: u32,
    buffer: u32,
    count: u32,
    format: u32,
    locale: u32,
    list: u32,
) -> i32 {
    if format == 0 || (count != 0 && buffer == 0) {
        report(e, EINVAL);
        return -1;
    }
    e.with_stack(FILE_SIZE, |e, file| {
        let file = file.addr();
        string_stream(e, file, buffer, room(count));
        let result = e.call(output, &args![file, format, locale, list]).i32();
        if buffer == 0 {
            return result;
        }
        if result >= 0 && put_terminator(e, file) != Some(-1) {
            return result;
        }
        let fitted = e.mem.i32(file + 4) >= 0;
        e.mem.set_u8(buffer.wrapping_add(count).wrapping_sub(1), 0);
        if fitted {
            -1
        } else {
            -2
        }
    })
}

// Typed from 00ec6b2d
/// `_vsprintf_s_l`, cdecl: buffer, size, format, locale, argument list. A null format, then a null
/// buffer or a size of 0, is `EINVAL` with the report and -1. Otherwise `_vsnprintf_helper` with
/// `_output_s_l`; a negative answer clears the buffer's first byte, and -2 (it did not fit) sets
/// `ERANGE`, reports and answers -1. Any other answer is given.
pub fn vsprintf_s_l(
    e: &mut Engine,
    buffer: u32,
    size: u32,
    format: u32,
    locale: u32,
    list: u32,
) -> i32 {
    if format == 0 || buffer == 0 || size == 0 {
        report(e, EINVAL);
        return -1;
    }
    let result = typed_call!(
        FAMILY,
        0x00ec_6a61,
        vsnprintf_helper(e, OUTPUT_S_L, buffer, size, format, locale, list)
    );
    if result < 0 {
        e.mem.set_u8(buffer, 0);
    }
    if result == -2 {
        report(e, ERANGE);
        return -1;
    }
    result
}

// Typed from 00ec6bb5
/// `vsprintf_s`, cdecl: buffer, size, format, argument list: `_vsprintf_s_l` with a null locale.
pub fn vsprintf_s(e: &mut Engine, buffer: u32, size: u32, format: u32, list: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x00ec_6b2d,
        vsprintf_s_l(e, buffer, size, format, 0u32, list)
    )
}

/// `_snprintf` and `_vsnprintf_l`'s check: a null format, or a null buffer with a nonzero count,
/// is `EINVAL` with the report (false).
fn counted_valid(e: &mut Engine, buffer: u32, count: u32, format: u32) -> bool {
    if format == 0 || (count != 0 && buffer == 0) {
        report(e, EINVAL);
        return false;
    }
    true
}

/// `_snprintf` (cdecl, variadic: buffer, count, format, then the words the caller pushed): as
/// `_vsnprintf_l` with a null locale and the words' address as the list.
pub fn snprintf(e: &mut Engine, buffer: u32, count: u32, format: u32, words: &[u32]) -> i32 {
    if !counted_valid(e, buffer, count, format) {
        return -1;
    }
    with_arguments(e, words, |e, list| {
        string_output(e, buffer, room(count), format, 0, list, buffer != 0)
    })
}

// Typed from 00eca38d
/// `_snprintf`'s registry entry: buffer, count, format, then however many words the caller pushed
/// ([`snprintf`]).
pub fn snprintf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    snprintf(e, words[0], words[1], words[2], &words[3..]).into_ret()
}

// Typed from 00ecdd3e
/// `_vsnprintf_l`, cdecl: buffer, count, format, locale, argument list. A null format, or a null
/// buffer with a nonzero count, is `EINVAL` with the report and -1. Otherwise `_output_l` writes
/// into the frame's string stream (room the count, at most `0x7fffffff`); with a buffer the
/// terminating zero is put (a full buffer sends it to `_flsbuf`, which writes nothing).
/// `_output_l`'s answer is given (-1 when the text did not fit).
pub fn vsnprintf_l(
    e: &mut Engine,
    buffer: u32,
    count: u32,
    format: u32,
    locale: u32,
    list: u32,
) -> i32 {
    if !counted_valid(e, buffer, count, format) {
        return -1;
    }
    string_output(e, buffer, room(count), format, locale, list, buffer != 0)
}

// ---- The floating-point helpers ----

// Typed from 00ed23e3
/// `__cfltcvt_l`, cdecl: the double's address, buffer, size, the format character, precision,
/// capitals, locale. `e`/`E`: `__cftoe_l(value, buffer, size, precision, capitals, locale)`; `f`:
/// `__cftof_l(value, buffer, size, precision, locale)`; `a`/`A`: `__cftoa_l` with the `%e` words;
/// anything else `__cftog_l` with them. The conversion's answer is given.
#[allow(clippy::too_many_arguments)]
pub fn cfltcvt_l(
    e: &mut Engine,
    value: u32,
    buffer: u32,
    size: u32,
    format: i32,
    precision: u32,
    capitals: u32,
    locale: u32,
) -> i32 {
    match format {
        0x65 | 0x45 => e
            .call(
                CFTOE_L,
                &args![value, buffer, size, precision, capitals, locale],
            )
            .i32(),
        0x66 => e
            .call(CFTOF_L, &args![value, buffer, size, precision, locale])
            .i32(),
        0x61 | 0x41 => e
            .call(
                CFTOA_L,
                &args![value, buffer, size, precision, capitals, locale],
            )
            .i32(),
        _ => typed_call!(
            FAMILY,
            0x00ed_22e9,
            cftog_l(e, value, buffer, size, signed(precision), capitals, locale)
        ),
    }
}

// Typed from 00ed246b
/// `__cfltcvt`, cdecl: `__cfltcvt_l` with a null locale.
pub fn cfltcvt(
    e: &mut Engine,
    value: u32,
    buffer: u32,
    size: u32,
    format: i32,
    precision: u32,
    capitals: u32,
) -> i32 {
    typed_call!(
        FAMILY,
        0x00ed_23e3,
        cfltcvt_l(e, value, buffer, size, format, precision, capitals, 0u32)
    )
}

/// `__cftog_l`'s frame (`SUB ESP,0x30`): the `_strflt` at its bottom (sign, `decpt`, flag, the
/// digits' address), the magnitude before rounding at +0x10 and the 0x16 digit bytes at +0x14.
const CFTOG_FRAME: u32 = 0x30;
const CFTOG_MAGNITUDE: u32 = 0x10;
const CFTOG_DIGITS: u32 = 0x14;

// Typed from 00ed22e9
/// `__cftog_l`, cdecl: the double's address, buffer, size, precision, capitals, locale.
/// `__fltout2` fills the `_strflt` and its digits; then a null buffer or a size of 0 is `EINVAL`
/// with the report, answered. The magnitude is `decpt - 1`; `__fptostr` rounds to the precision's
/// digits into the buffer past the sign's place (the size less that place, unless it is -1); its
/// error clears the buffer's first byte and is answered. With the magnitude after rounding from -4
/// up to below the precision the `%f` layout is taken: when rounding raised the magnitude the last
/// digit is dropped (the byte before the digits' zero cleared), then `__cftof2_l(flt, buffer, size,
/// precision, 1, locale)`; otherwise `__cftoe2_l(buffer, size, precision, capitals, flt, 1,
/// locale)`. Their answer is given.
pub fn cftog_l(
    e: &mut Engine,
    value: u32,
    buffer: u32,
    size: u32,
    precision: i32,
    capitals: u32,
    locale: u32,
) -> i32 {
    e.with_stack(CFTOG_FRAME, |e, frame| {
        let flt = frame.addr();
        let before_at = flt + CFTOG_MAGNITUDE;
        let digits = flt + CFTOG_DIGITS;
        let low = e.mem.u32(value);
        let high = e.mem.u32(value.wrapping_add(4));
        e.call(FLTOUT2, &args![low, high, flt, digits, 0x16u32]);
        if buffer == 0 || size == 0 {
            report(e, EINVAL);
            return signed(EINVAL);
        }
        let decpt = e.mem.u32(flt + 4);
        e.mem.set_u32(before_at, decpt.wrapping_sub(1));
        let sign_place = u32::from(e.mem.u32(flt) == 0x2d);
        let mut at = buffer.wrapping_add(sign_place);
        let room = if size == u32::MAX {
            size
        } else {
            size.wrapping_sub(sign_place)
        };
        let error = e
            .call(FPTOSTR, &args![at, room, unsigned(precision), flt])
            .u32();
        if error != 0 {
            e.mem.set_u8(buffer, 0);
            return signed(error);
        }
        let magnitude = signed(e.mem.u32(flt + 4).wrapping_sub(1));
        let raised = signed(e.mem.u32(before_at)) < magnitude;
        if magnitude < -4 || magnitude >= precision {
            return e
                .call(
                    CFTOE2_L,
                    &args![
                        buffer,
                        size,
                        unsigned(precision),
                        capitals,
                        flt,
                        1u32,
                        locale
                    ],
                )
                .i32();
        }
        if raised {
            loop {
                let byte = e.mem.u8(at);
                at = at.wrapping_add(1);
                if byte == 0 {
                    break;
                }
            }
            e.mem.set_u8(at.wrapping_sub(2), 0);
        }
        e.call(
            CFTOF2_L,
            &args![flt, buffer, size, unsigned(precision), 1u32, locale],
        )
        .i32()
    })
}

/// The `_LocaleUpdate` object's end: bit 1 of the thread's `_ownlocale` (+0x70) cleared when the
/// constructor set its "updated" byte (+0xc).
fn release_locale(e: &Engine, update: u32) {
    if e.mem.u8(update + 0xc) != 0 {
        let thread = e.mem.u32(update + 8);
        let own = e.mem.u32(thread.wrapping_add(0x70));
        e.mem.set_u32(thread.wrapping_add(0x70), own & 0xffff_fffd);
    }
}

/// The locale's decimal point: the first byte of the `lconv`'s first text (`locinfo + 0xbc`).
fn decimal_point(e: &Engine, update: u32) -> u8 {
    let info = e.mem.u32(update);
    let lconv = e.mem.u32(info.wrapping_add(0xbc));
    e.mem.u8(e.mem.u32(lconv))
}

/// `tolower` of a byte, sign-extended as the exe passes it.
fn lower(e: &mut Engine, byte: u8) -> u32 {
    let c = unsigned(i32::from(i8::from_ne_bytes([byte])));
    typed_call!(FAMILY, 0x00ec_67aa, super::string::tolower(e, c))
}

// Typed from 00ed1996
/// `__forcdecpt_l`, cdecl: buffer, locale. Takes the locale (`_LocaleUpdate` on a local). Unless
/// the first character is an exponent (`tolower` of it is `e`) the digits after it are skipped
/// (`isdigit`); a following `x` (`tolower`) skips two more. The locale's decimal point goes there
/// and the rest of the text moves up by one, its zero included.
pub fn forcdecpt_l(e: &mut Engine, buffer: u32, locale: u32) {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let mut at = buffer;
        if lower(e, e.mem.u8(at)) != 0x65 {
            loop {
                at = at.wrapping_add(1);
                let byte = u32::from(e.mem.u8(at));
                if e.call(ISDIGIT, &args![byte]).u32() == 0 {
                    break;
                }
            }
        }
        if lower(e, e.mem.u8(at)) == 0x78 {
            at = at.wrapping_add(2);
        }
        let point = decimal_point(e, update);
        let mut held = e.mem.u8(at);
        e.mem.set_u8(at, point);
        loop {
            at = at.wrapping_add(1);
            let next = e.mem.u8(at);
            e.mem.set_u8(at, held);
            held = next;
            if e.mem.u8(at) == 0 {
                break;
            }
        }
        release_locale(e, update);
    });
}

// Typed from 00ed1a09
/// `__cropzeros_l`, cdecl: buffer, locale. Takes the locale (`_LocaleUpdate` on a local). The text
/// is searched for the locale's decimal point (read once); with none nothing changes. After it, up
/// to an `e`, `E` or the end, the trailing `0`s are dropped, the point too when only it is left
/// before them (read again); the rest (the exponent and the zero) moves down over them.
pub fn cropzeros_l(e: &mut Engine, buffer: u32, locale: u32) {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let mut at = buffer;
        let mut byte = e.mem.u8(at);
        if byte != 0 {
            let point = decimal_point(e, update);
            while byte != point {
                at = at.wrapping_add(1);
                byte = e.mem.u8(at);
                if byte == 0 {
                    break;
                }
            }
        }
        let found = e.mem.u8(at);
        at = at.wrapping_add(1);
        if found != 0 {
            loop {
                let c = e.mem.u8(at);
                if c == 0 || c == b'e' || c == b'E' {
                    break;
                }
                at = at.wrapping_add(1);
            }
            let mut from = at;
            loop {
                at = at.wrapping_sub(1);
                if e.mem.u8(at) != b'0' {
                    break;
                }
            }
            if e.mem.u8(at) == decimal_point(e, update) {
                at = at.wrapping_sub(1);
            }
            loop {
                let c = e.mem.u8(from);
                at = at.wrapping_add(1);
                from = from.wrapping_add(1);
                e.mem.set_u8(at, c);
                if c == 0 {
                    break;
                }
            }
        }
        release_locale(e, update);
    });
}

// Typed from 00ed1a8b
/// `__positive`, cdecl: the double's address. `FLDZ; FCOMP qword; TEST AH,0x41; JP`: 1 when zero
/// compares below the double or equal to it (C0 or C3 alone), 0 when above (both clear) or
/// unordered (both set, a NaN).
pub fn positive(e: &mut Engine, value: u32) -> u32 {
    let x = f64::from_bits(e.mem.u64(value));
    let c0 = 0.0 < x || x.is_nan();
    let c3 = 0.0 == x || x.is_nan();
    u32::from(c0 != c3)
}

// Typed from 00ed1ae9
/// `__fassign`, cdecl: flag, destination, text: `__fassign_l` with a null locale.
pub fn fassign(e: &mut Engine, flag: u32, destination: u32, text: u32) {
    e.call(FASSIGN_L, &args![flag, destination, text, 0u32]);
}

// Typed from 00ed1b22
/// `__forcdecpt`, cdecl: `__forcdecpt_l(buffer, NULL)`.
pub fn forcdecpt(e: &mut Engine, buffer: u32) {
    typed_call!(FAMILY, 0x00ed_1996, forcdecpt_l(e, buffer, 0u32));
}

// Typed from 00ed1b35
/// `__cropzeros`, cdecl: `__cropzeros_l(buffer, NULL)`.
pub fn cropzeros(e: &mut Engine, buffer: u32) {
    typed_call!(FAMILY, 0x00ed_1a09, cropzeros_l(e, buffer, 0u32));
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00ec_623a, sprintf_entry as AbiFn),
        entry!(0x00ec_6c46, vsprintf_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_6cc4, vsprintf(u32, u32, u32) -> i32),
        entry!(
            0x00ec_6a61,
            vsnprintf_helper(u32, u32, u32, u32, u32, u32) -> i32
        ),
        entry!(0x00ec_6b2d, vsprintf_s_l(u32, u32, u32, u32, u32) -> i32),
        entry!(0x00ec_6bb5, vsprintf_s(u32, u32, u32, u32) -> i32),
        (0x00ec_a38d, snprintf_entry as AbiFn),
        entry!(0x00ec_dd3e, vsnprintf_l(u32, u32, u32, u32, u32) -> i32),
        entry!(
            0x00ed_23e3,
            cfltcvt_l(u32, u32, u32, i32, u32, u32, u32) -> i32
        ),
        entry!(0x00ed_246b, cfltcvt(u32, u32, u32, i32, u32, u32) -> i32),
        entry!(0x00ed_22e9, cftog_l(u32, u32, u32, i32, u32, u32) -> i32),
        entry!(0x00ed_1996, forcdecpt_l(u32, u32)),
        entry!(0x00ed_1a09, cropzeros_l(u32, u32)),
        entry!(0x00ed_1a8b, positive(u32) -> u32),
        entry!(0x00ed_1ae9, fassign(u32, u32, u32)),
        entry!(0x00ed_1b22, forcdecpt(u32)),
        entry!(0x00ed_1b35, cropzeros(u32)),
    ]
}
