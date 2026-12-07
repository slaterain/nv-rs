//! The multibyte-string and conversion bodies of the translation's `units/crt/mbs.rs` (batch
//! core-009), which the null-locale wrappers call: `__mbsnbcmp_l`, `__mbsnbicmp_l`, `_mbsnbcpy_l`,
//! `__wcstombs_s_l`, `_strtod_l` and `__fltin2`.
//!
//! The `_LocaleUpdate` object (0x10 bytes: the locale information, the multibyte information, the
//! thread's data, the "updated" byte) is a stack block filled by its constructor (`00ec660e`); the
//! multibyte information holds the code page flag (+0x8), the two upper-case ranges (+0x10..+0x1A:
//! low, high, delta twice), the character types (+0x1D, bit 0x4 a lead byte, 0x10 a lower-case
//! single byte) and the case map (+0x11D). The `/GS` cookie check of `__fltin2` is left out, as in
//! the translation.
//!
//! **Floats.** `_strtod_l` answers its double in `ST0`, loaded as stored (the overflow value
//! negated after a `-`, `FCHS`); nothing is rounded.

use super::{locale, math, mem, runtime, signed, string, text, thread_data, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__wcstombs_l_helper` (`00ecaa70`), `___strgtold12_l` (`00edb182`) and `__ld12tod`
/// (`00ee3a59`), cdecl.
const WCSTOMBS_L_HELPER: u32 = 0x00ec_aa70;
const STRGTOLD12_L: u32 = 0x00ed_b182;
const LD12TOD: u32 = 0x00ee_3a59;
/// The overflow answer `_strtod_l` loads (a double: +infinity in the image).
const HUGE_VALUE: u32 = 0x011c_2a80;

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `errno = code` and the invalid-parameter report with five zeros.
fn report(e: &mut Engine, code: u32) {
    set_errno(e, code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// A `_LocaleUpdate` object for `locale` at `update`.
fn update_locale(e: &mut Engine, update: u32, locale: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_660e,
        thread_data::locale_update(e, update, locale)
    );
}

/// Whether `byte` is a lead byte in the multibyte information.
fn lead_byte(e: &Engine, mbc: u32, byte: u8) -> bool {
    e.mem
        .u8(mbc.wrapping_add(0x1d).wrapping_add(u32::from(byte)))
        & 4
        != 0
}

/// A double-byte character through the upper-case ranges (`CMP`/`JC`/`JA`, then `ADD` of the
/// delta): the first range, else the second.
fn upper_double(e: &Engine, mbc: u32, c: u16) -> u16 {
    let word = |offset: u32| e.mem.u16(mbc.wrapping_add(offset));
    if c >= word(0x10) && c <= word(0x12) {
        c.wrapping_add(word(0x14))
    } else if c >= word(0x16) && c <= word(0x18) {
        c.wrapping_add(word(0x1a))
    } else {
        c
    }
}

/// A single-byte character through the case map when it is a lower-case one (bit 0x10).
fn upper_single(e: &Engine, mbc: u32, c: u16) -> u16 {
    let at = mbc.wrapping_add(u32::from(c));
    if e.mem.u8(at.wrapping_add(0x1d)) & 0x10 != 0 {
        u16::from(e.mem.u8(at.wrapping_add(0x11d)))
    } else {
        c
    }
}

/// The answer for two characters that differ: 1 when the second is below the first (`SBB`,
/// `AND 2`, `DEC`), else -1.
fn order(first: u16, second: u16) -> i32 {
    if second < first {
        1
    } else {
        -1
    }
}

// Typed from 00ecb6df
/// `__mbsnbcmp_l`, cdecl: two texts, a byte count, a locale. A count of 0 answers 0. In a
/// single-byte code page `strncmp`. Otherwise either text null sets `errno` to `EINVAL`, reports and
/// answers 0x7FFFFFFF; else [`compare`].
pub fn mbsnbcmp_l(e: &mut Engine, first: u32, second: u32, count: u32, locale: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        update_locale(e, update, locale);
        let mbc = e.mem.u32(update.wrapping_add(4));
        let result = if e.mem.u32(mbc.wrapping_add(8)) == 0 {
            typed_call!(
                FAMILY,
                0x00ec_8a19,
                string::strncmp(e, first, second, count)
            )
        } else if first == 0 || second == 0 {
            report(e, 0x16);
            0x7fff_ffff
        } else {
            compare(e, mbc, first, second, count, false)
        };
        locale::release(e, update);
        result
    })
}

/// The walk `__mbsnbcmp_l` and `__mbsnbicmp_l` share: characters are read a lead byte and its trail
/// at a time (a trail of 0, or none left in the count, reads as 0) and compared as words; the count
/// drops for each first-text byte and each second-text trail. A first-text lead byte with nothing
/// left compares the second text's byte, unmapped, with 0 (equal when that is a lead byte too).
/// `ignore_case` maps both characters to upper case, single bytes through the case map and double
/// bytes through the ranges.
fn compare(e: &Engine, mbc: u32, first: u32, second: u32, count: u32, ignore_case: bool) -> i32 {
    let (mut a, mut b, mut left) = (first, second, count);
    loop {
        let byte = e.mem.u8(a);
        left = left.wrapping_sub(1);
        a = a.wrapping_add(1);
        let c1 = if lead_byte(e, mbc, byte) {
            if left == 0 {
                let other = e.mem.u8(b);
                if lead_byte(e, mbc, other) || other == 0 {
                    return 0;
                }
                return order(0, u16::from(other));
            }
            let trail = e.mem.u8(a);
            if trail == 0 {
                0
            } else {
                a = a.wrapping_add(1);
                let c = u16::from(byte) << 8 | u16::from(trail);
                if ignore_case {
                    upper_double(e, mbc, c)
                } else {
                    c
                }
            }
        } else if ignore_case {
            upper_single(e, mbc, u16::from(byte))
        } else {
            u16::from(byte)
        };
        let other = e.mem.u8(b);
        b = b.wrapping_add(1);
        let c2 = if lead_byte(e, mbc, other) {
            if left == 0 {
                0
            } else {
                let trail = e.mem.u8(b);
                left = left.wrapping_sub(1);
                if trail == 0 {
                    0
                } else {
                    b = b.wrapping_add(1);
                    let c = u16::from(other) << 8 | u16::from(trail);
                    if ignore_case {
                        upper_double(e, mbc, c)
                    } else {
                        c
                    }
                }
            }
        } else if ignore_case {
            upper_single(e, mbc, u16::from(other))
        } else {
            u16::from(other)
        };
        if c2 != c1 {
            return order(c1, c2);
        }
        if c1 == 0 || left == 0 {
            return 0;
        }
    }
}

// Typed from 00ecb863
/// `__mbsnbicmp_l`, cdecl: two texts, a byte count, a locale; as `__mbsnbcmp_l` ignoring case (the
/// `_LocaleUpdate` is made first; a single-byte code page uses `_strnicmp`).
pub fn mbsnbicmp_l(e: &mut Engine, first: u32, second: u32, count: u32, locale: u32) -> i32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        update_locale(e, update, locale);
        let mbc = e.mem.u32(update.wrapping_add(4));
        let result = if count == 0 {
            0
        } else if e.mem.u32(mbc.wrapping_add(8)) == 0 {
            typed_call!(
                FAMILY,
                0x00ec_7ec0,
                string::strnicmp(e, first, second, count)
            )
        } else if first == 0 || second == 0 {
            report(e, 0x16);
            0x7fff_ffff
        } else {
            compare(e, mbc, first, second, count, true)
        };
        locale::release(e, update);
        result
    })
}

// Typed from 00eca820
/// `_mbsnbcpy_l`, cdecl: target, source, byte count, locale. A null target or source with a count
/// sets `errno` to `EINVAL`, reports and answers null. In a single-byte code page `strncpy`.
/// Otherwise bytes are copied a character at a time: a lead byte whose trail does not fit in the
/// count is replaced by 0; a zero (a single one, or a trail, which also clears its lead byte) ends
/// the copy and the rest of the count is cleared (`memset`). The target is answered.
pub fn mbsnbcpy_l(e: &mut Engine, target: u32, source: u32, count: u32, locale: u32) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        update_locale(e, update, locale);
        if (target == 0 || source == 0) && count != 0 {
            report(e, 0x16);
            locale::release(e, update);
            return 0;
        }
        let mbc = e.mem.u32(update.wrapping_add(4));
        if e.mem.u32(mbc.wrapping_add(8)) == 0 {
            let result: u32 =
                typed_call!(FAMILY, 0x00ec_c7b0, text::strncpy(e, target, source, count));
            locale::release(e, update);
            return result;
        }
        let (mut to, mut from, mut left) = (target, source, count);
        while left != 0 {
            let byte = e.mem.u8(from);
            left -= 1;
            e.mem.set_u8(to, byte);
            to = to.wrapping_add(1);
            from = from.wrapping_add(1);
            let ended = if lead_byte(e, mbc, byte) {
                if left == 0 {
                    e.mem.set_u8(to.wrapping_sub(1), 0);
                    break;
                }
                let trail = e.mem.u8(from);
                left -= 1;
                e.mem.set_u8(to, trail);
                to = to.wrapping_add(1);
                from = from.wrapping_add(1);
                if trail == 0 {
                    e.mem.set_u8(to.wrapping_sub(2), 0);
                }
                trail == 0
            } else {
                byte == 0
            };
            if ended {
                if left != 0 {
                    let _: u32 = typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, to, 0, left));
                }
                break;
            }
        }
        locale::release(e, update);
        target
    })
}

// Typed from 00ecaccc
/// `__wcstombs_s_l`, cdecl: byte count out, target, its size, wide text, count (-1 is
/// `_TRUNCATE`), locale. A target without a size, or a size without a target, is `EINVAL`
/// (reported, answered). The target and count out are emptied; the count is cut to the size, and
/// one above 0x7FFFFFFF is `EINVAL`. `__wcstombs_l_helper` failing empties the target again and
/// answers `errno`. Otherwise the converted length plus the zero: more than the size empties the
/// target and is `ERANGE` (reported), or with `_TRUNCATE` is cut to the size and `STRUNCATE` (0x50)
/// answered; the target's last byte is cleared and the length stored. 0 otherwise.
pub fn wcstombs_s_l(
    e: &mut Engine,
    out: u32,
    target: u32,
    size: u32,
    wide: u32,
    count: u32,
    locale: u32,
) -> u32 {
    if (target == 0) != (size == 0) {
        report(e, 0x16);
        return 0x16;
    }
    if target != 0 {
        e.mem.set_u8(target, 0);
    }
    if out != 0 {
        e.mem.set_u32(out, 0);
    }
    let limit = count.min(size);
    if limit > 0x7fff_ffff {
        report(e, 0x16);
        return 0x16;
    }
    let converted = e
        .call(WCSTOMBS_L_HELPER, &args![target, wide, limit, locale])
        .u32();
    if converted == u32::MAX {
        if target != 0 {
            e.mem.set_u8(target, 0);
        }
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
        return e.mem.u32(slot.addr());
    }
    let mut length = converted.wrapping_add(1);
    let mut result = 0;
    if target != 0 {
        if length > size {
            if count != u32::MAX {
                e.mem.set_u8(target, 0);
                if size <= length {
                    report(e, 0x22);
                    return 0x22;
                }
            }
            length = size;
            result = 0x50;
        }
        e.mem.set_u8(target.wrapping_add(length).wrapping_sub(1), 0);
    }
    if out != 0 {
        e.mem.set_u32(out, length);
    }
    result
}

// Typed from 00ecde0e
/// `_strtod_l`, cdecl: text, end out, locale; the double in `ST0`. The end starts at the text. A
/// null text sets `errno` to `EINVAL`, reports and answers 0. Leading spaces (type 0x8: `_isctype_l`
/// in a multibyte locale, else the locale's type table) are skipped and `__fltin2` reads the number
/// (the text's `strlen`, no scale or decimal shift); the end becomes the text plus the bytes read.
/// Flags 0x240 (nothing read) answer 0 with the end back at the start; 0x81 (overflow) answer the
/// overflow value, negated after a `-`, with `ERANGE`; 0x100 (underflow) answers the value with
/// `ERANGE` when it compares equal to 0; otherwise the value.
pub fn strtod_l(e: &mut Engine, text: u32, end: u32, locale: u32) -> f64 {
    // The frame: the `__fltin2` result (`EBP-0x30`) and the `_LocaleUpdate` object (`EBP-0x18`).
    e.with_stack(0x30, |e, frame| {
        let flt = frame.addr();
        let update = flt.wrapping_add(0x18);
        update_locale(e, update, locale);
        if end != 0 {
            e.mem.set_u32(end, text);
        }
        if text == 0 {
            report(e, 0x16);
            locale::release(e, update);
            return 0.0;
        }
        let mut at = text;
        loop {
            let info = e.mem.u32(update);
            let c = e.mem.u8(at);
            let space = if signed(e.mem.u32(info.wrapping_add(0xac))) > 1 {
                typed_call!(
                    FAMILY,
                    0x00ed_41e7,
                    locale::isctype_l(e, i32::from(c), 8u32, update)
                )
            } else {
                let table = e.mem.u32(info.wrapping_add(0xc8));
                u32::from(e.mem.u16(table.wrapping_add(u32::from(c) * 2))) & 8
            };
            if space == 0 {
                break;
            }
            at = at.wrapping_add(1);
        }
        let len: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, at));
        let result: u32 = typed_call!(
            FAMILY,
            0x00ed_b0db,
            fltin2(e, flt, at, len, 0u32, 0u32, update)
        );
        if end != 0 {
            let read = e.mem.u32(result.wrapping_add(4));
            e.mem.set_u32(end, read.wrapping_add(at));
        }
        let flags = e.mem.u32(result);
        let value = if flags & 0x240 != 0 {
            if end != 0 {
                e.mem.set_u32(end, text);
            }
            0.0
        } else if flags & 0x81 != 0 {
            let huge = f64::from_bits(e.mem.u64(HUGE_VALUE));
            let value = if e.mem.u8(at) == b'-' { -huge } else { huge };
            set_errno(e, 0x22);
            value
        } else {
            let value = f64::from_bits(e.mem.u64(result.wrapping_add(0x10)));
            if flags & 0x100 != 0 && value == 0.0 {
                set_errno(e, 0x22);
                0.0
            } else {
                value
            }
        };
        locale::release(e, update);
        value
    })
}

// Typed from 00edb0db
/// `__fltin2`, cdecl: the result (`_flt`: flags, bytes read, the double at +0x10), the text, its
/// length, scale and decimal shift (none of the three read), a `_LocaleUpdate`.
/// `___strgtold12_l` reads the text into a 12-byte long double (with its end); a failed read (bit
/// 0x4) gives flag 0x200 and 0.0. Otherwise `__ld12tod` converts it: an overflow (read bit 0x2, or
/// the conversion answering 1) gives 0x80, an underflow (bit 0x1, or 2) 0x100. The bytes read and
/// the double are stored and the result answered.
pub fn fltin2(
    e: &mut Engine,
    flt: u32,
    text: u32,
    _len: u32,
    _scale: u32,
    _shift: u32,
    locale: u32,
) -> u32 {
    // The frame: the end (`EBP-0x24`), the double (`EBP-0x1C`) and the long double (`EBP-0x10`).
    e.with_stack(0x24, |e, frame| {
        let end = frame.addr();
        let double = end + 8;
        let ld12 = end + 0x14;
        let read = e
            .call(
                STRGTOLD12_L,
                &args![ld12, end, text, 0u32, 0u32, 0u32, 0u32, locale],
            )
            .u32();
        let mut flags = 0u32;
        if read & 4 != 0 {
            flags = 0x200;
            e.mem.set_u64(double, 0);
        } else {
            let converted = e.call(LD12TOD, &args![ld12, double]).u32();
            if read & 2 != 0 || converted == 1 {
                flags = 0x80;
            }
            if read & 1 != 0 || converted == 2 {
                flags |= 0x100;
            }
        }
        let stop = e.mem.u32(end);
        e.mem.set_u32(flt.wrapping_add(4), stop.wrapping_sub(text));
        let value = e.mem.u64(double);
        e.mem.set_u64(flt.wrapping_add(0x10), value);
        e.mem.set_u32(flt, flags);
        flt
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_b6df, mbsnbcmp_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_b863, mbsnbicmp_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_a820, mbsnbcpy_l(u32, u32, u32, u32) -> u32),
        entry!(
            0x00ec_accc,
            wcstombs_s_l(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_de0e, strtod_l(u32, u32, u32) -> f64),
        entry!(
            0x00ed_b0db,
            fltin2(u32, u32, u32, u32, u32, u32) -> u32
        ),
    ]
}
