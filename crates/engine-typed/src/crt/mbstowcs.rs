//! The multibyte-to-wide conversion of the translation's `units/crt/mbstowcs.rs` (batch core-009,
//! LIBCMT/mbstowcs.c): `_mbstowcs_l_helper` and `_mbstowcs_s_l`.
//!
//! The `_LocaleUpdate` object is a 0x10-byte stack block filled by its constructor (`00ec660e`), and
//! its inlined destructor clears bit 1 of the thread's `_ownlocale` when the constructor set it.

use super::{locale, math, runtime, string, thread_data, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Import slots: `MultiByteToWideChar` and `GetLastError`.
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `EINVAL`, `ERANGE`, `EILSEQ` and `STRUNCATE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;
const STRUNCATE: u32 = 0x50;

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

/// The invalid-parameter report with five zeros.
fn report_invalid(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// A `_LocaleUpdate` object for `locale` (a 0x10-byte stack block) while `f` runs, released after.
fn with_locale_update<R>(e: &mut Engine, locale: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            thread_data::locale_update(e, update, locale)
        );
        let result = f(e, update);
        locale::release(e, update);
        result
    })
}

// Typed from 00ecf064
/// `_mbstowcs_l_helper` (cdecl: wide out, text, count, locale). With an output: 0 for a zero count;
/// else the first wide character is cleared. A null text sets `errno` to `EINVAL`, reports it and
/// answers -1. In the "C" locale (no `LC_CTYPE` handle, locale information +0x14) the bytes are
/// widened up to and without the terminator or `count` (that many answered), or measured
/// (`strlen`) without an output; in another locale `MultiByteToWideChar` converts ([`convert`]).
pub fn mbstowcs_l_helper(e: &mut Engine, out: u32, text: u32, count: u32, locale: u32) -> i32 {
    if out != 0 {
        if count == 0 {
            return 0;
        }
        e.mem.set_u16(out, 0);
    }
    if text == 0 {
        set_errno(e, EINVAL);
        report_invalid(e);
        return -1;
    }
    with_locale_update(e, locale, |e, update| {
        let info = e.mem.u32(update);
        let handle = e.mem.u32(info.wrapping_add(0x14));
        let code_page = e.mem.u32(info.wrapping_add(4));
        if handle != 0 {
            return convert(e, out, text, count, code_page, update);
        }
        if out == 0 {
            let length: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text));
            return super::signed(length);
        }
        let mut n = 0u32;
        while n < count {
            let c = e.mem.u8(text.wrapping_add(n));
            e.mem.set_u16(out.wrapping_add(n * 2), u16::from(c));
            if c == 0 {
                break;
            }
            n += 1;
        }
        super::signed(n)
    })
}

/// `_mbstowcs_l_helper` in a locale with a `LC_CTYPE` handle: `MultiByteToWideChar`
/// (`MB_PRECOMPOSED | MB_ERR_INVALID_CHARS`, terminated) answers its length less the terminator.
/// Without an output that is the measure. With one, an output too small (`GetLastError` 0x7A) has
/// the text measured to `count` characters (lead bytes, `_isleadbyte_l`, pairing with the next
/// byte; a lead byte before the terminator fails) and converted without the terminator. An invalid
/// sequence sets `EILSEQ` (clearing the first output character) and answers -1.
fn convert(e: &mut Engine, out: u32, text: u32, count: u32, code_page: u32, update: u32) -> i32 {
    let room = if out != 0 { count } else { 0 };
    let converted = e
        .call(
            MULTI_BYTE_TO_WIDE_CHAR,
            &args![code_page, 9u32, text, u32::MAX, out, room],
        )
        .u32();
    if converted != 0 {
        return super::signed(converted.wrapping_sub(1));
    }
    if out == 0 {
        set_errno(e, EILSEQ);
        return -1;
    }
    if e.call(GET_LAST_ERROR, &args![]).u32() != 0x7a {
        set_errno(e, EILSEQ);
        e.mem.set_u16(out, 0);
        return -1;
    }
    let mut left = count;
    let mut at = text;
    let mut broken = false;
    while left != 0 {
        let c = e.mem.u8(at);
        left -= 1;
        if c == 0 {
            break;
        }
        let lead: u32 = typed_call!(
            FAMILY,
            0x00ed_419c,
            locale::isleadbyte_l(e, u32::from(c), update)
        );
        if lead != 0 {
            at = at.wrapping_add(1);
            if e.mem.u8(at) == 0 {
                broken = true;
                break;
            }
        }
        at = at.wrapping_add(1);
    }
    let converted = if broken {
        0
    } else {
        e.call(
            MULTI_BYTE_TO_WIDE_CHAR,
            &args![code_page, 1u32, text, at.wrapping_sub(text), out, count],
        )
        .u32()
    };
    if converted != 0 {
        return super::signed(converted);
    }
    set_errno(e, EILSEQ);
    e.mem.set_u16(out, 0);
    -1
}

// Typed from 00ecf205
/// `_mbstowcs_s_l` (cdecl: converted count out, wide out, size in words, text, count, locale): an
/// output without a size, or a size without an output, is `EINVAL` (reported). The output and the
/// count out start cleared; at most `min(count, size)` characters convert (`_mbstowcs_l_helper`;
/// above `INT_MAX` is `EINVAL`). A failed conversion answers `errno`. The result counts the
/// terminator; one that does not fit is `ERANGE` (reported), or, with `_TRUNCATE` (-1), cut to the
/// size and answered `STRUNCATE`. The output is terminated and the count stored. Answers 0
/// otherwise.
pub fn mbstowcs_s_l(
    e: &mut Engine,
    converted: u32,
    out: u32,
    size: u32,
    text: u32,
    count: u32,
    locale: u32,
) -> u32 {
    if (out == 0) != (size == 0) {
        set_errno(e, EINVAL);
        report_invalid(e);
        return EINVAL;
    }
    if out != 0 {
        e.mem.set_u16(out, 0);
    }
    if converted != 0 {
        e.mem.set_u32(converted, 0);
    }
    with_locale_update(e, locale, |e, update| {
        let limit = count.min(size);
        if limit > 0x7fff_ffff {
            set_errno(e, EINVAL);
            report_invalid(e);
            return EINVAL;
        }
        let length: i32 = typed_call!(
            FAMILY,
            0x00ec_f064,
            mbstowcs_l_helper(e, out, text, limit, update)
        );
        if length == -1 {
            if out != 0 {
                e.mem.set_u16(out, 0);
            }
            let slot = errno_slot(e);
            return e.mem.u32(slot);
        }
        let mut length = unsigned(length).wrapping_add(1);
        let mut status = 0;
        if out != 0 {
            if length > size {
                if count != u32::MAX {
                    e.mem.set_u16(out, 0);
                    set_errno(e, ERANGE);
                    report_invalid(e);
                    return ERANGE;
                }
                length = size;
                status = STRUNCATE;
            }
            e.mem
                .set_u16(out.wrapping_add(length.wrapping_sub(1).wrapping_mul(2)), 0);
        }
        if converted != 0 {
            e.mem.set_u32(converted, length);
        }
        status
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_f064, mbstowcs_l_helper(u32, u32, u32, u32) -> i32),
        entry!(
            0x00ec_f205,
            mbstowcs_s_l(u32, u32, u32, u32, u32, u32) -> u32
        ),
    ]
}
