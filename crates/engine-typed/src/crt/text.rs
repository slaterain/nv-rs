//! The C runtime's string copies and number conversions to and from text: `strcat`, `strncpy`,
//! `strtol` and its `strtoxl`, and `_gcvt` (LIBCMT's `strcat.asm`, `strncpy.asm`, `strtol.c`,
//! `gcvt.c`).
//!
//! The copies follow the family's memory rule: the source's length is found with whole chunks and
//! the bytes moved as one run, where the exe moves bytes and aligned dwords; the memory they leave is
//! the same unless the destination sits above the source inside the bytes copied, where the exe
//! reads dwords it has just written, and there its steps are kept. `strtoxl` reads the text a byte
//! at a time, as the exe does, and asks the locale as it does: through `_LocaleUpdate` and, for a
//! multibyte locale, `__isctype_l`.

use super::{
    chunk, fill, low_half, move_up, overlaps_above, signed, small, unsigned, FAMILY, SCAN,
};
use engine_core::x87::x87_load64;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `_LocaleUpdate::_LocaleUpdate` (`00ec660e`, thiscall: the object, the locale or null),
/// `__isctype_l` (`00ed41e7`, cdecl: character, mask, locale object), the invalid-parameter report
/// (`00ec7c30`) and `__gcvt_s` (`00ecdbf6`, cdecl: buffer, size, the double, digits).
const LOCALE_UPDATE: u32 = 0x00ec_660e;
const ISCTYPE_L: u32 = 0x00ed_41e7;
const INVALID_PARAMETER: u32 = 0x00ec_7c30;
const GCVT_S: u32 = 0x00ec_dbf6;
/// `__locale_changed` (`0126fdf4`): 0 while the C locale is the global one.
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
/// The initial locale object `strtol` passes while the locale is unchanged.
const INITIAL_LOCALE: u32 = 0x011c_2400;
/// `EINVAL` and `ERANGE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
/// `strtoxl`'s flags: unsigned, negative, overflowed, a digit read.
const UNSIGNED: u32 = 1;
const NEGATIVE: u32 = 2;
const OVERFLOW: u32 = 4;
const DIGIT_READ: u32 = 8;
/// The ctype bits `strtoxl` asks for: a space, a digit, and a letter (`_UPPER | _LOWER | _ALPHA`).
const SPACE: u32 = 8;
const DIGIT: u32 = 4;
const LETTER: u32 = 0x103;

/// The bytes before the terminating zero at `text`.
fn length(e: &Engine, text: u32) -> u32 {
    let mut buf = [0u8; SCAN];
    let mut at = text;
    loop {
        let run = chunk(e, at, u32::MAX, &mut buf);
        if let Some(i) = run.iter().position(|&c| c == 0) {
            return at.wrapping_add(small(i)).wrapping_sub(text);
        }
        at = at.wrapping_add(small(run.len()));
    }
}

/// The bytes of `text` up to and with its terminating zero, at most `count`.
fn counted_length(e: &Engine, text: u32, count: u32) -> u32 {
    let mut buf = [0u8; SCAN];
    let mut done = 0u32;
    while done < count {
        let run = chunk(e, text.wrapping_add(done), count - done, &mut buf);
        if let Some(i) = run.iter().position(|&c| c == 0) {
            return done + small(i) + 1;
        }
        done += small(run.len());
    }
    count
}

/// Whether a dword may hold a zero byte: `((x + 0x7efefeff) ^ !x) & 0x81010100`, which never misses
/// one and flags some dwords without one.
#[inline(always)]
fn may_hold_zero(x: u32) -> bool {
    (x.wrapping_add(0x7efe_feff) ^ !x) & 0x8101_0100 != 0
}

/// `00ec63e5`'s steps: bytes until the source is 4-aligned (a zero is stored and ends it), then a
/// dword at a time, stored whole unless [`may_hold_zero`] flags it; a flagged dword ends with its first
/// zero (1, 2, 3 or 4 bytes stored) or, without one, is stored whole.
fn word_copy(e: &Engine, dst: u32, src: u32) {
    let (mut d, mut s) = (dst, src);
    while s & 3 != 0 {
        let b = e.mem.u8(s);
        s = s.wrapping_add(1);
        e.mem.set_u8(d, b);
        if b == 0 {
            return;
        }
        d = d.wrapping_add(1);
    }
    loop {
        let x = e.mem.u32(s);
        s = s.wrapping_add(4);
        if may_hold_zero(x) {
            if x & 0xff == 0 {
                e.mem.set_u8(d, 0);
                return;
            }
            if x & 0xff00 == 0 {
                e.mem.set_u16(d, low_half(x));
                return;
            }
            if x & 0xff_0000 == 0 {
                e.mem.set_u16(d, low_half(x));
                e.mem.set_u8(d.wrapping_add(2), 0);
                return;
            }
            if x & 0xff00_0000 == 0 {
                e.mem.set_u32(d, x);
                return;
            }
        }
        e.mem.set_u32(d, x);
        d = d.wrapping_add(4);
    }
}

// Typed from 00ec6380
/// `strcat`, cdecl: destination, source; the source's bytes and their zero copied over the
/// destination's zero, the destination answered. The exe finds that zero a byte at a time up to a
/// 4-aligned address and then a dword at a time, and copies as `strcpy` does (`00ec63e5`): bytes until
/// the source is 4-aligned, then dwords, storing exactly the string and its zero. One run gives the
/// same unless the destination's end is above the source inside the string; there its steps are
/// kept ([`word_copy`]).
pub fn strcat(e: &mut Engine, destination: u32, source: u32) -> u32 {
    let end = destination.wrapping_add(length(e, destination));
    let n = length(e, source).wrapping_add(1);
    if overlaps_above(end, source, n) {
        word_copy(e, end, source);
    } else {
        move_up(e, end, source, n);
    }
    destination
}

/// `strncpy`'s steps (`00ecc7b0`), for a destination above the source inside the bytes it copies:
/// bytes until the source is 4-aligned, then the count's dwords, then its last `count % 4` bytes,
/// each read just before its store. A copied zero ends the copy, and the rest of the count is
/// zeros: after a byte, the bytes left; after a dword, that dword cut at its zero and the dwords and
/// bytes left. A dword [`may_hold_zero`] flags without a zero is stored whole.
fn strncpy_steps(e: &Engine, dest: u32, source: u32, count: u32) {
    let (mut d, mut s) = (dest, source);
    let mut left = count;
    while s & 3 != 0 {
        let b = e.mem.u8(s);
        s = s.wrapping_add(1);
        e.mem.set_u8(d, b);
        d = d.wrapping_add(1);
        left -= 1;
        if left == 0 {
            return;
        }
        if b == 0 {
            fill(e, d, 0, left);
            return;
        }
    }
    let mut dwords = left >> 2;
    while dwords != 0 {
        let x = e.mem.u32(s);
        s = s.wrapping_add(4);
        dwords -= 1;
        let cut = if !may_hold_zero(x) {
            None
        } else if x & 0xff == 0 {
            Some(0)
        } else if x & 0xff00 == 0 {
            Some(x & 0xff)
        } else if x & 0xff_0000 == 0 {
            Some(x & 0xffff)
        } else if x & 0xff00_0000 == 0 {
            Some(x)
        } else {
            None
        };
        e.mem.set_u32(d, cut.unwrap_or(x));
        d = d.wrapping_add(4);
        if cut.is_some() {
            fill(e, d, 0, dwords * 4 + (left & 3));
            return;
        }
    }
    let mut tail = left & 3;
    while tail != 0 {
        let b = e.mem.u8(s);
        s = s.wrapping_add(1);
        e.mem.set_u8(d, b);
        d = d.wrapping_add(1);
        tail -= 1;
        if b == 0 {
            fill(e, d, 0, tail);
            return;
        }
    }
}

// Typed from 00ecc7b0
/// `strncpy`, cdecl: destination, source, count; the source's bytes up to and with its zero, at most
/// the count, then zeros up to the count; the destination answered. The exe copies bytes until the
/// source is 4-aligned and then aligned dwords (reading up to three bytes past the zero, inside the
/// dword that holds it), and the memory it leaves is the bytes copied and the zeros: one run and a
/// fill, unless the destination is above the source inside the bytes copied, where its steps are kept
/// ([`strncpy_steps`]).
pub fn strncpy(e: &mut Engine, dest: u32, source: u32, count: u32) -> u32 {
    let n = counted_length(e, source, count);
    if overlaps_above(dest, source, n) {
        strncpy_steps(e, dest, source, count);
    } else {
        move_up(e, dest, source, n);
        fill(e, dest.wrapping_add(n), 0, count - n);
    }
    dest
}

/// The `_LocaleUpdate` destructor `strtoxl` inlines: when the constructor set the "updated" byte
/// (+0x0C), bit 1 of the thread data's `_ownlocale` (+0x70) is cleared.
fn locale_update_release(e: &Engine, update: u32) {
    if e.mem.u8(update.wrapping_add(0xc)) != 0 {
        let at = e.mem.u32(update.wrapping_add(8)).wrapping_add(0x70);
        let own = e.mem.u32(at);
        e.mem.set_u32(at, own & !2);
    }
}

/// The ctype bits of `c` in the locale info's table (+0xC8).
#[inline(always)]
fn ctype(e: &Engine, table: u32, c: u8) -> u32 {
    u32::from(e.mem.u16(table.wrapping_add(u32::from(c) * 2)))
}

// Typed from 00ec8ad9
/// `strtoxl`, cdecl: locale, text, end, base, flags (1 unsigned). Takes the locale into a
/// `_LocaleUpdate` in its frame and stores `text` in `*end`; a null text or a base other than 0 and
/// 2 to 36 sets `errno` to `EINVAL`, reports an invalid parameter and answers 0. Otherwise it skips
/// spaces (ctype 8: through `__isctype_l` when the locale's `mb_cur_max` (+0xAC) is above 1, else
/// the table at +0xC8), takes a sign, picks base 8, 10 or 16 for base 0 and skips a `0x` or `0X`
/// for base 16, then takes digits (ctype 4, the byte sign-extended less `'0'`) and letters (ctype
/// 0x103, folded to upper case, less 0x37) below the base. A value past `0xFFFFFFFF` sets the
/// overflow flag and goes on reading only when there is an `end`. With no digit `*end` is `text`
/// and the value 0; on overflow (or past `0x7FFFFFFF`, or `0x80000000` negative, when signed)
/// `errno` is `ERANGE` and the value `0xFFFFFFFF`, `0x7FFFFFFF` or `0x80000000`. `*end` is the first
/// byte not taken; a negative value is negated; the `_LocaleUpdate` is released at every exit. (The
/// exe checks the base again after the sign, with the same bounds: that check cannot fail.)
pub fn strtoxl(e: &mut Engine, locale: u32, text: u32, end: u32, base: i32, flags: u32) -> u32 {
    e.with_stack(0x14, |e, frame| {
        let update = frame.addr();
        e.call(LOCALE_UPDATE, &args![update, locale]);
        if end != 0 {
            e.mem.set_u32(end, text);
        }
        if text == 0 || (base != 0 && !(2..=0x24).contains(&base)) {
            let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
            e.mem.set_u32(slot.addr(), EINVAL);
            e.call(INVALID_PARAMETER, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
            locale_update_release(e, update);
            return 0;
        }
        let mut flags = flags;
        let mut c = e.mem.u8(text);
        let mut p = text.wrapping_add(1);
        let mut info = e.mem.u32(update);
        loop {
            let space = if signed(e.mem.u32(info.wrapping_add(0xac))) > 1 {
                let kind = e.call(ISCTYPE_L, &args![u32::from(c), SPACE, update]).u32();
                info = e.mem.u32(update);
                kind
            } else {
                ctype(e, e.mem.u32(info.wrapping_add(0xc8)), c) & SPACE
            };
            if space == 0 {
                break;
            }
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        if c == b'-' || c == b'+' {
            if c == b'-' {
                flags |= NEGATIVE;
            }
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        let base = if base == 0 && c != b'0' {
            10
        } else if base == 0 && !matches!(e.mem.u8(p), b'x' | b'X') {
            8
        } else {
            unsigned(if base == 0 { 16 } else { base })
        };
        if base == 16 && c == b'0' && matches!(e.mem.u8(p), b'x' | b'X') {
            c = e.mem.u8(p.wrapping_add(1));
            p = p.wrapping_add(2);
        }
        let table = e.mem.u32(info.wrapping_add(0xc8));
        let limit = u32::MAX / base;
        let last_digit = u32::MAX % base;
        let mut value = 0u32;
        loop {
            let kind = ctype(e, table, c);
            let wide = i32::from(i8::from_ne_bytes([c]));
            let digit = if kind & DIGIT != 0 {
                unsigned(wide - 0x30)
            } else if kind & LETTER != 0 {
                let upper = if c.wrapping_sub(b'a') <= 0x19 {
                    wide - 0x20
                } else {
                    wide
                };
                unsigned(upper - 0x37)
            } else {
                break;
            };
            if digit >= base {
                break;
            }
            flags |= DIGIT_READ;
            if value < limit || (value == limit && digit <= last_digit) {
                value = value.wrapping_mul(base).wrapping_add(digit);
            } else {
                flags |= OVERFLOW;
                if end == 0 {
                    break;
                }
            }
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        p = p.wrapping_sub(1);
        if flags & DIGIT_READ == 0 {
            if end != 0 {
                p = text;
            }
            value = 0;
        } else if flags & OVERFLOW != 0
            || (flags & UNSIGNED == 0
                && if flags & NEGATIVE != 0 {
                    value > 0x8000_0000
                } else {
                    value > 0x7fff_ffff
                })
        {
            let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
            e.mem.set_u32(slot.addr(), ERANGE);
            value = if flags & UNSIGNED != 0 {
                u32::MAX
            } else {
                0x7fff_ffff + u32::from(flags & NEGATIVE != 0)
            };
        }
        if end != 0 {
            e.mem.set_u32(end, p);
        }
        if flags & NEGATIVE != 0 {
            value = value.wrapping_neg();
        }
        locale_update_release(e, update);
        value
    })
}

// Typed from 00ec8d08
/// `strtol`, cdecl: text, end, base; `strtoxl(locale, text, end, base, 0)` with the initial locale
/// object (`011c2400`) while `__locale_changed` is 0, else a null locale (the thread's).
pub fn strtol(e: &mut Engine, text: u32, end: u32, base: i32) -> i32 {
    let locale = if e.mem.u32(LOCALE_CHANGED) == 0 {
        INITIAL_LOCALE
    } else {
        0
    };
    signed(typed_call!(
        FAMILY,
        0x00ec_8ad9,
        strtoxl(e, locale, text, end, base, 0)
    ))
}

// Typed from 00ecdd16
/// `_gcvt`, cdecl: value, digits, buffer; `__gcvt_s(buffer, -1, value, digits)` with the value as
/// `FLD`/`FSTP` copy it (a signalling NaN comes out quiet); the buffer when that answers 0, else
/// null.
pub fn gcvt(e: &mut Engine, value: f64, digits: i32, buffer: u32) -> u32 {
    let value = x87_load64(value.to_bits());
    let failed = e
        .call(GCVT_S, &args![buffer, 0xffff_ffffu32, value, digits])
        .u32();
    if failed == 0 {
        buffer
    } else {
        0
    }
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_6380, strcat(u32, u32) -> u32),
        entry!(0x00ec_c7b0, strncpy(u32, u32, u32) -> u32),
        entry!(
            0x00ec_8ad9,
            strtoxl(u32, u32, u32, i32, u32) -> u32
        ),
        entry!(0x00ec_8d08, strtol(u32, u32, i32) -> i32),
        entry!(0x00ec_dd16, gcvt(f64, i32, u32) -> u32),
    ]
}
