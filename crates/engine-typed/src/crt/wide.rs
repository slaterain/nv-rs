//! Wide-character conversions and `%a` (batch core-013): `_wctomb_s_l` (wide `%C` and `%S`),
//! `__wcstombs_l_helper`, `__cftoa_l` (`%a`) and the compiler helpers `__alldvrm` and `__aullshr`
//! that `%a` uses.
//!
//! The `_LocaleUpdate` objects live in a guest stack frame of the translation's size, so the frames
//! compare word for word; their inlined destructor is [`super::locale::release`]. `__cftoa_l`
//! divides its exponent in place where the exe calls `__alldvrm`, as the translation does: the
//! exe takes the remainder from `EBX:ECX`, which the registered entry does not carry. No floats:
//! the double is read as its bits.

use super::{
    locale, low_byte, low_half, low_word, mem, runtime, signed, thread_data, unsigned, FAMILY,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `strrchr` (`00ec6e30`).
const STRRCHR: u32 = 0x00ec_6e30;
/// The import slots of KERNEL32 `WideCharToMultiByte` and `GetLastError`.
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `wcslen` (`00ecdb00`).
const WCSLEN: u32 = 0x00ec_db00;
/// `EINVAL`, `ERANGE` and `EILSEQ`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;
/// `ERROR_INSUFFICIENT_BUFFER`.
const INSUFFICIENT_BUFFER: u32 = 0x7a;

/// `errno`'s slot (`00ec85e3`).
fn errno_slot(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    slot.addr()
}

/// `errno` set to `code`, the invalid-parameter report with five zeros, and `code`.
fn report(e: &mut Engine, code: u32) -> u32 {
    let slot = errno_slot(e);
    e.mem.set_u32(slot, code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    code
}

/// `_LocaleUpdate::_LocaleUpdate(update, locale)`.
fn locale_update(e: &mut Engine, update: u32, locale: u32) {
    typed_call!(
        FAMILY,
        0x00ec_660e,
        thread_data::locale_update(e, update, locale)
    );
}

/// `memset(at, value, count)`.
fn fill(e: &mut Engine, at: u32, value: u32, count: u32) {
    typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, at, value, count));
}

// Typed from 00ee21a9
/// `_wctomb_s_l`, cdecl: the byte count out (may be null), the target (may be null), its size, the
/// wide character, the locale. No target with a size answers 0 with a count of 0. The count starts
/// at -1; a size above 0x7fffffff is `EINVAL`. In a locale without a `LC_CTYPE` handle a character
/// above 0xff empties the target (when there is room) and is `EILSEQ` (`errno` set, no report,
/// `errno` answered); a smaller one is the byte (no room: `ERANGE`, reported), count 1. Otherwise
/// `WideCharToMultiByte` in the locale's code page: a default character used is `EILSEQ`; a failure
/// other than `ERROR_INSUFFICIENT_BUFFER` is `EILSEQ`, that one empties the target and is `ERANGE`;
/// success sets the count. 0 on success.
pub fn wctomb_s_l(
    e: &mut Engine,
    count: u32,
    target: u32,
    size: u32,
    character: u32,
    locale: u32,
) -> u32 {
    if target == 0 && size > 0 {
        if count != 0 {
            e.mem.set_u32(count, 0);
        }
        return 0;
    }
    if count != 0 {
        e.mem.set_u32(count, 0xffff_ffff);
    }
    if size > 0x7fff_ffff {
        return report(e, EINVAL);
    }
    // The frame: the _LocaleUpdate object (EBP-0x10), the character's stack word (EBP+0x14) and
    // the "default used" word (EBP+0xc, reused).
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let wide = update.wrapping_add(0x10);
        let used_default = update.wrapping_add(0x14);
        e.mem.set_u32(wide, character);
        locale_update(e, update, locale);
        let info = e.mem.u32(update);
        let eilseq = |e: &mut Engine| {
            let slot = errno_slot(e);
            e.mem.set_u32(slot, EILSEQ);
            let slot = errno_slot(e);
            let code = e.mem.u32(slot);
            locale::release(e, update);
            code
        };
        let erange = |e: &mut Engine| {
            let code = report(e, ERANGE);
            locale::release(e, update);
            code
        };
        let done = |e: &mut Engine, written: u32| {
            if count != 0 {
                e.mem.set_u32(count, written);
            }
            locale::release(e, update);
            0u32
        };
        if e.mem.u32(info.wrapping_add(0x14)) == 0 {
            let c = low_half(character);
            if c > 0xff {
                if target != 0 && size > 0 {
                    fill(e, target, 0, size);
                }
                return eilseq(e);
            }
            if target != 0 {
                if size == 0 {
                    return erange(e);
                }
                e.mem.set_u8(target, low_byte(u32::from(c)));
            }
            return done(e, 1);
        }
        e.mem.set_u32(used_default, 0);
        let code_page = e.mem.u32(info.wrapping_add(4));
        let written = e
            .call(
                WIDE_CHAR_TO_MULTI_BYTE,
                &args![
                    code_page,
                    0u32,
                    wide,
                    1u32,
                    target,
                    size,
                    0u32,
                    used_default
                ],
            )
            .u32();
        if written != 0 {
            if e.mem.u32(used_default) != 0 {
                return eilseq(e);
            }
            return done(e, written);
        }
        if e.call(GET_LAST_ERROR, &args![]).u32() != INSUFFICIENT_BUFFER {
            return eilseq(e);
        }
        if target != 0 && size > 0 {
            fill(e, target, 0, size);
        }
        erange(e)
    })
}

// Typed from 00ee1a70
/// `__aullshr`, `EDX:EAX` shifted right (unsigned) by `CL`: 64 or more gives 0, 32..63 shifts the
/// high word into the low one.
pub fn aullshr(_e: &mut Engine, value: u64, count: u32) -> u64 {
    let cl = low_byte(count);
    if cl >= 0x40 {
        0
    } else if cl >= 0x20 {
        (value >> 32) >> (cl & 0x1f)
    } else {
        value >> cl
    }
}

/// A 64-bit word's bits as a signed value, and back.
fn signed64(value: u64) -> i64 {
    i64::from_ne_bytes(value.to_ne_bytes())
}

fn unsigned64(value: i64) -> u64 {
    u64::from_ne_bytes(value.to_ne_bytes())
}

// Typed from 00ee1990
/// `__alldvrm`: signed 64-bit division, two 64-bit stack arguments (`RET 0x10`): the truncating
/// quotient in `EDX:EAX`. Its remainder (`EBX:ECX`) is not carried: the one caller in the exe,
/// `__cftoa_l`, divides in place. A zero divisor faults (`DIV`), as here.
pub fn alldvrm(_e: &mut Engine, dividend: u64, divisor: u64) -> u64 {
    unsigned64(signed64(dividend).wrapping_div(signed64(divisor)))
}

/// The digit `__cftoa_l` writes for a nibble: `0`..`9`, then from `a` (or `A`) on (the nibble plus
/// 0x30, plus 0x27 or 7 above `9`; a 16-bit compare).
fn hex_digit(nibble: u64, letter_step: u32) -> u8 {
    let mut digit = u32::from(low_half(low_word(nibble)).wrapping_add(0x30));
    if low_half(digit) > 0x39 {
        digit = digit.wrapping_add(letter_step);
    }
    low_byte(digit)
}

/// The low 16 bits of a word, signed (`MOVSX`, a 16-bit compare).
fn signed_half(word: u32) -> i16 {
    i16::from_ne_bytes(low_half(word).to_ne_bytes())
}

/// `__aullshr` of the mantissa bits under `mask` by `shift` (sign-extended from 16 bits).
fn nibble(e: &mut Engine, bits: u64, mask: u64, shift: u32) -> u64 {
    let masked = bits & mask & 0x000f_ffff_ffff_ffff;
    let count = unsigned(i32::from(signed_half(shift)));
    typed_call!(FAMILY, 0x00ee_1a70, aullshr(e, masked, count))
}

/// One decimal digit of the exponent: the quotient of `rest` by `by` written at `at`, `rest` left
/// the remainder.
fn exponent_digit(e: &Engine, at: &mut u32, rest: &mut i64, by: i64) {
    let quotient = rest.wrapping_div(by);
    *rest = rest.wrapping_rem(by);
    e.mem.set_u8(
        *at,
        low_byte(low_word(unsigned64(quotient))).wrapping_add(0x30),
    );
    *at = at.wrapping_add(1);
}

// Typed from 00ed1da7
/// `__cftoa_l`, cdecl: the double's address, target, size, precision (negative taken as 0),
/// capitals, locale. A null target or a size of 0 is `EINVAL`; the target is emptied and a size not
/// above precision + 11 is `ERANGE` (each set in `errno`, reported and answered). An infinity or NaN
/// is formatted by `_cftoe` (size less 2, or -1 kept) two bytes in; its failure empties the target
/// and is answered, otherwise the sign is moved forward, `0x` (`0X`) written over the start and the
/// `e` (`strrchr`) of the exponent becomes `p` (`P`) with the text cut three bytes on. A finite
/// value is `[-]0x` then `1` (or `0` for a denormal or zero, whose exponent bias becomes 0x3fe, or 0
/// for zero), the locale's decimal point (none for precision 0), the precision's worth of mantissa
/// nibbles from the top (`__aullshr`), rounded up on the next nibble above 8 (trailing `f`s become
/// `0` and carry into the digit before, `9` becoming `a`; reaching the point increments the leading
/// digit), padded with `0`s; the point is dropped when empty; then `p`, the sign and the binary
/// exponent (less the bias) in decimal with 1 to 4 digits (divided by 1000, 100 and 10). 0 on
/// success.
pub fn cftoa_l(
    e: &mut Engine,
    value: u32,
    target: u32,
    size: u32,
    precision: i32,
    caps: u32,
    locale: u32,
) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        locale_update(e, update, locale);
        let mut precision = precision.max(0);
        let fail = |e: &mut Engine, code: u32| {
            let code = report(e, code);
            locale::release(e, update);
            code
        };
        if target == 0 || size == 0 {
            return fail(e, EINVAL);
        }
        e.mem.set_u8(target, 0);
        if size <= unsigned(precision).wrapping_add(0xb) {
            return fail(e, ERANGE);
        }
        let low = e.mem.u32(value);
        let high = e.mem.u32(value.wrapping_add(4));
        let small_x = if caps == 0 { b'x' } else { b'X' };
        let small_p = if caps == 0 { b'p' } else { b'P' };
        let mut at = target;
        if (high >> 20) & 0x7ff == 0x7ff {
            let inner_size = if size == 0xffff_ffff {
                size
            } else {
                size.wrapping_sub(2)
            };
            let inner = target.wrapping_add(2);
            let result: i32 = typed_call!(
                FAMILY,
                0x00ed_1d87,
                super::cvt::cftoe(
                    e,
                    Ptr::new(value),
                    Ptr::new(inner),
                    inner_size,
                    precision,
                    0u32
                )
            );
            let result = unsigned(result);
            if result != 0 {
                e.mem.set_u8(target, 0);
                locale::release(e, update);
                return result;
            }
            if e.mem.u8(inner) == b'-' {
                e.mem.set_u8(at, b'-');
                at = at.wrapping_add(1);
            }
            e.mem.set_u8(at, b'0');
            at = at.wrapping_add(1);
            e.mem.set_u8(at, small_x);
            at = at.wrapping_add(1);
            let mark = e.call(STRRCHR, &args![at, u32::from(b'e')]).u32();
            if mark != 0 {
                e.mem.set_u8(mark, small_p);
                e.mem.set_u8(mark.wrapping_add(3), 0);
            }
            locale::release(e, update);
            return 0;
        }
        if high & 0x8000_0000 != 0 {
            e.mem.set_u8(at, b'-');
            at = at.wrapping_add(1);
        }
        e.mem.set_u8(at, b'0');
        at = at.wrapping_add(1);
        e.mem.set_u8(at, small_x);
        at = at.wrapping_add(1);
        let letter_step = if caps != 0 { 7u32 } else { 0x27 };
        let mut bias = 0x3ffu32;
        if high & 0x7ff0_0000 == 0 {
            e.mem.set_u8(at, b'0');
            at = at.wrapping_add(1);
            bias = if low | (high & 0xfffff) == 0 {
                0
            } else {
                0x3fe
            };
        } else {
            e.mem.set_u8(at, b'1');
            at = at.wrapping_add(1);
        }
        let point = at;
        at = at.wrapping_add(1);
        if precision == 0 {
            e.mem.set_u8(point, 0);
        } else {
            let info = e.mem.u32(update);
            let decimal = e.mem.u32(info.wrapping_add(0xbc));
            let decimal = e.mem.u32(decimal);
            let c = e.mem.u8(decimal);
            e.mem.set_u8(point, c);
        }
        let bits = u64::from(low) | u64::from(high) << 32;
        if high & 0xfffff != 0 || low != 0 {
            let mut mask: u64 = 0x000f_0000_0000_0000;
            let mut shift: u32 = 0x30;
            while precision > 0 {
                let digit = nibble(e, bits, mask, shift);
                shift = shift.wrapping_sub(4);
                e.mem.set_u8(at, hex_digit(digit, letter_step));
                mask >>= 4;
                at = at.wrapping_add(1);
                precision -= 1;
                if signed_half(shift) < 0 {
                    break;
                }
            }
            if signed_half(shift) >= 0 && low_half(low_word(nibble(e, bits, mask, shift))) > 8 {
                let mut p = at.wrapping_sub(1);
                loop {
                    let c = e.mem.u8(p);
                    if c != b'f' && c != b'F' {
                        break;
                    }
                    e.mem.set_u8(p, b'0');
                    p = p.wrapping_sub(1);
                }
                if p == point {
                    let lead = p.wrapping_sub(1);
                    let c = e.mem.u8(lead);
                    e.mem.set_u8(lead, c.wrapping_add(1));
                } else {
                    let c = e.mem.u8(p);
                    if c == b'9' {
                        e.mem.set_u8(p, low_byte(letter_step).wrapping_add(0x3a));
                    } else {
                        e.mem.set_u8(p, c.wrapping_add(1));
                    }
                }
            }
        }
        if precision > 0 {
            fill(e, at, 0x30, unsigned(precision));
            at = at.wrapping_add(unsigned(precision));
        }
        if e.mem.u8(point) == 0 {
            at = point;
        }
        e.mem.set_u8(at, small_p);
        at = at.wrapping_add(1);
        let shifted: u64 = typed_call!(FAMILY, 0x00ee_1a70, aullshr(e, bits, 0x34u32));
        let mut exponent = i64::from(low_word(shifted) & 0x7ff).wrapping_sub(i64::from(bias));
        if exponent >= 0 {
            e.mem.set_u8(at, b'+');
        } else {
            e.mem.set_u8(at, b'-');
            exponent = exponent.wrapping_neg();
        }
        at = at.wrapping_add(1);
        let start = at;
        e.mem.set_u8(at, b'0');
        if exponent >= 1000 {
            exponent_digit(e, &mut at, &mut exponent, 1000);
        }
        if at != start || exponent >= 100 {
            exponent_digit(e, &mut at, &mut exponent, 100);
        }
        if at != start || exponent >= 10 {
            exponent_digit(e, &mut at, &mut exponent, 10);
        }
        e.mem.set_u8(
            at,
            low_byte(low_word(unsigned64(exponent))).wrapping_add(0x30),
        );
        e.mem.set_u8(at.wrapping_add(1), 0);
        locale::release(e, update);
        0
    })
}

// Typed from 00ecaa70
/// `__wcstombs_l_helper`, cdecl: target (may be null), wide text, count, locale. A target with a
/// count of 0 answers 0; no text sets `errno` to `EINVAL`, reports and answers -1. With no target
/// the converted length is answered: `wcslen` in a locale without a `LC_CTYPE` handle, else
/// `WideCharToMultiByte` of the whole text less its zero. With a target: without a handle each
/// character above 0xff is `EILSEQ`, the others are stored as bytes up to the count or the zero
/// (not counted); in a single-byte code page (`mb_cur_max` 1) the count is cut to the text's end
/// and converted at once, the answer less a converted zero; otherwise the whole text is converted
/// into the count and, when that is too small (`ERROR_INSUFFICIENT_BUFFER`), character by character
/// into a five-byte buffer, each whole character that still fits copied (stopping at a zero). A
/// default character used, a failed conversion or a character over five bytes is `EILSEQ` (`errno`
/// set, -1). The `_LocaleUpdate`'s destructor runs on every way out after it. The exe's stack
/// cookie check is left out, as in the translation.
pub fn wcstombs_l_helper(e: &mut Engine, target: u32, text: u32, count: u32, locale: u32) -> u32 {
    if target != 0 && count == 0 {
        return 0;
    }
    if text == 0 {
        report(e, EINVAL);
        return 0xffff_ffff;
    }
    // The frame: the _LocaleUpdate object (EBP-0x20), the "default used" word (EBP-0x10) and the
    // character buffer (EBP-0xc).
    e.with_stack(0x20, |e, frame| {
        let update = frame.addr();
        let used_default = update.wrapping_add(0x10);
        let buffer = update.wrapping_add(0x14);
        e.mem.set_u32(used_default, 0);
        locale_update(e, update, locale);
        let info = e.mem.u32(update);
        let done = |e: &mut Engine, answer: u32| {
            locale::release(e, update);
            answer
        };
        let eilseq = |e: &mut Engine| {
            let slot = errno_slot(e);
            e.mem.set_u32(slot, EILSEQ);
            locale::release(e, update);
            0xffff_ffff
        };
        let convert = |e: &mut Engine, from: u32, n: u32, to: u32, size: u32| {
            let code_page = e.mem.u32(info.wrapping_add(4));
            e.call(
                WIDE_CHAR_TO_MULTI_BYTE,
                &args![code_page, 0u32, from, n, to, size, 0u32, used_default],
            )
            .u32()
        };
        if target == 0 {
            if e.mem.u32(info.wrapping_add(0x14)) == 0 {
                let len = e.call(WCSLEN, &args![text]).u32();
                return done(e, len);
            }
            let n = convert(e, text, 0xffff_ffff, 0, 0);
            if n == 0 || e.mem.u32(used_default) != 0 {
                return eilseq(e);
            }
            return done(e, n.wrapping_sub(1));
        }
        if e.mem.u32(info.wrapping_add(0x14)) == 0 {
            let mut written = 0u32;
            let mut at = text;
            while written < count {
                if e.mem.u16(at) > 0xff {
                    return eilseq(e);
                }
                let byte = e.mem.u8(at);
                e.mem.set_u8(target.wrapping_add(written), byte);
                let c = e.mem.u16(at);
                at = at.wrapping_add(2);
                if c == 0 {
                    break;
                }
                written += 1;
            }
            return done(e, written);
        }
        if e.mem.u32(info.wrapping_add(0xac)) == 1 {
            let mut count = count;
            let mut left = count;
            let mut at = text;
            if left > 0 {
                while e.mem.u16(at) != 0 {
                    at = at.wrapping_add(2);
                    left -= 1;
                    if left == 0 {
                        break;
                    }
                }
                if left != 0 && e.mem.u16(at) == 0 {
                    count = unsigned((signed(at.wrapping_sub(text)) >> 1).wrapping_add(1));
                }
            }
            let n = convert(e, text, count, target, count);
            if n == 0 || e.mem.u32(used_default) != 0 {
                return eilseq(e);
            }
            if e.mem.u8(target.wrapping_add(n).wrapping_sub(1)) != 0 {
                return done(e, n);
            }
            return done(e, n.wrapping_sub(1));
        }
        let n = convert(e, text, 0xffff_ffff, target, count);
        if n != 0 {
            if e.mem.u32(used_default) != 0 {
                return eilseq(e);
            }
            return done(e, n.wrapping_sub(1));
        }
        if e.mem.u32(used_default) != 0
            || e.call(GET_LAST_ERROR, &args![]).u32() != INSUFFICIENT_BUFFER
        {
            return eilseq(e);
        }
        let mut written = 0u32;
        let mut at = text;
        while written < count {
            let size = e.mem.u32(info.wrapping_add(0xac));
            let k = convert(e, at, 1, buffer, size);
            if k == 0 || e.mem.u32(used_default) != 0 || signed(k) < 0 || k > 5 {
                return eilseq(e);
            }
            if k.wrapping_add(written) > count {
                break;
            }
            let mut stop = false;
            for i in 0..k {
                let c = e.mem.u8(buffer.wrapping_add(i));
                e.mem.set_u8(target.wrapping_add(written), c);
                if c == 0 {
                    stop = true;
                    break;
                }
                written += 1;
            }
            if stop {
                break;
            }
            at = at.wrapping_add(2);
        }
        done(e, written)
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ee_21a9, wctomb_s_l(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ed_1da7, cftoa_l(u32, u32, u32, i32, u32, u32) -> u32),
        entry!(0x00ee_1a70, aullshr(u64, u32) -> u64),
        entry!(0x00ee_1990, alldvrm(u64, u64) -> u64),
        entry!(0x00ec_aa70, wcstombs_l_helper(u32, u32, u32, u32) -> u32),
    ]
}
