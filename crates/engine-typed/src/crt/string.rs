//! The string routines: lengths, compares (plain, counted and case-blind in the C locale), copies,
//! `strcat_s`, `strncpy_s`, `strcspn`, the case conversions, and three small helpers of the runtime's
//! type information (`type_info::operator==`, `FindCompleteObject`, `PMDtoOffset`).
//!
//! The scans read whole chunks (never past the page of a byte the exe reads) and look for the byte
//! that ends them, where the exe reads a byte or an aligned dword at a time: the bytes compared and
//! the answer are the same.

use super::{chunk, low_byte, low_half, move_up, pair_room, signed, small, unsigned, FAMILY, SCAN};
use engine_core::{args, typed_call, Engine, Ptr};

/// `__locale_changed` (`0126fdf4`): 0 while the C locale is the global one.
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
/// `__strnicmp_l` (`00ec7dce`).
const STRNICMP_L: u32 = 0x00ec_7dce;
/// `EINVAL`, `ERANGE` and `STRUNCATE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const STRUNCATE: u32 = 0x50;

/// `*_errno() = code`, then the invalid-parameter report with five zeros.
fn report(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// `A` to `Z` folded to lower case (`c - 0x41 <= 0x19` unsigned, plus 0x20).
#[inline(always)]
fn fold(c: u8) -> u8 {
    if c.wrapping_sub(0x41) <= 0x19 {
        c + 0x20
    } else {
        c
    }
}

/// The length of the zero-terminated bytes at `text`.
pub(crate) fn length(e: &Engine, text: u32) -> u32 {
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

// Typed from 00ec6130
/// `strlen`, cdecl: the bytes before the terminating zero.
pub fn strlen(e: &mut Engine, text: u32) -> u32 {
    length(e, text)
}

// Typed from 00ec6da0
/// `strcmp`, cdecl: 0 for equal texts, else -1 or 1 by the first differing byte (unsigned).
pub fn strcmp(e: &mut Engine, a: u32, b: u32) -> i32 {
    let (mut x, mut y) = ([0u8; SCAN], [0u8; SCAN]);
    let mut done = 0u32;
    loop {
        let (pa, pb) = (a.wrapping_add(done), b.wrapping_add(done));
        let n = pair_room(pa, pb, u32::MAX);
        e.mem.read(pa, &mut x[..n]);
        e.mem.read(pb, &mut y[..n]);
        for i in 0..n {
            if x[i] != y[i] {
                return if x[i] < y[i] { -1 } else { 1 };
            }
            if x[i] == 0 {
                return 0;
            }
        }
        done = done.wrapping_add(small(n));
    }
}

// Typed from 00ec6370
/// `strcpy`, cdecl: destination, source; the source's bytes and their zero copied (`strcat`'s copy,
/// `00ec63e5`), the destination answered. The exe copies bytes until the source is 4-aligned, then
/// dwords, storing exactly the string and its zero: one run gives the same unless the destination is
/// above the source inside the string, where the exe reads dwords it has just written; there its
/// steps are kept ([`word_copy`]).
pub fn strcpy(e: &mut Engine, dst: u32, src: u32) -> u32 {
    let n = length(e, src).wrapping_add(1);
    if !(dst > src && dst < src.wrapping_add(n)) {
        move_up(e, dst, src, n);
    } else {
        word_copy(e, dst, src);
    }
    dst
}

/// Whether a dword may hold a zero byte: `((x + 0x7efefeff) ^ !x) & 0x81010100`, which never misses
/// one and flags some dwords without one.
#[inline(always)]
pub(crate) fn may_hold_zero(x: u32) -> bool {
    (x.wrapping_add(0x7efe_feff) ^ !x) & 0x8101_0100 != 0
}

/// `00ec63e5`'s steps: bytes until the source is 4-aligned (a zero is stored and ends it), then a
/// dword at a time, stored whole unless [`may_hold_zero`] flags it; a flagged dword ends with its
/// first zero (1, 2, 3 or 4 bytes stored) or, without one, is stored whole.
pub(crate) fn word_copy(e: &Engine, dst: u32, src: u32) {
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

// Typed from 00ec7690
/// `strchr`, cdecl: text, character; the first byte equal to the character's low byte, checked
/// before the terminator (so 0 finds the terminator), or null.
pub fn strchr(e: &mut Engine, text: u32, character: u32) -> u32 {
    let wanted = low_byte(character);
    let mut buf = [0u8; SCAN];
    let mut at = text;
    loop {
        let run = chunk(e, at, u32::MAX, &mut buf);
        for (i, &c) in run.iter().enumerate() {
            if c == wanted {
                return at.wrapping_add(small(i));
            }
            if c == 0 {
                return 0;
            }
        }
        at = at.wrapping_add(small(run.len()));
    }
}

// Typed from 00ec8a19
/// `strncmp`, cdecl: two strings and a count; the difference of the first pair of bytes (unsigned)
/// that differ or where the first string ends, within the count, else 0.
pub fn strncmp(e: &mut Engine, a: u32, b: u32, count: u32) -> i32 {
    let (mut x, mut y) = ([0u8; SCAN], [0u8; SCAN]);
    let mut done = 0u32;
    while done < count {
        let (pa, pb) = (a.wrapping_add(done), b.wrapping_add(done));
        let n = pair_room(pa, pb, count - done);
        e.mem.read(pa, &mut x[..n]);
        e.mem.read(pb, &mut y[..n]);
        for i in 0..n {
            if x[i] == 0 || x[i] != y[i] {
                return i32::from(x[i]) - i32::from(y[i]);
            }
        }
        done += small(n);
    }
    0
}

// Typed from 00ec67aa
/// `tolower`, cdecl: in the C locale `A` to `Z` get 0x20 added; otherwise `__tolower_l(c, NULL)`.
pub fn tolower(e: &mut Engine, c: u32) -> u32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return typed_call!(FAMILY, 0x00ec_6695, super::stat::tolower_l(e, c, 0u32));
    }
    if c.wrapping_sub(0x41) <= 0x19 {
        c.wrapping_add(0x20)
    } else {
        c
    }
}

// Typed from 00eca7f4
/// `toupper`, cdecl: in the C locale `a` to `z` lose 0x20; otherwise `__toupper_l(c, NULL)`.
pub fn toupper(e: &mut Engine, c: u32) -> u32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return typed_call!(FAMILY, 0x00ec_a6de, super::str2::toupper_l(e, c, 0u32));
    }
    if c.wrapping_sub(0x61) <= 0x19 {
        c.wrapping_sub(0x20)
    } else {
        c
    }
}

// Typed from 00ec68e4
/// `_stricmp`, cdecl: with a changed locale `__stricmp_l(a, b, NULL)`; a null string is `EINVAL`
/// with the report and `0x7fffffff`; otherwise `___ascii_stricmp` (a jump: its answer).
pub fn stricmp(e: &mut Engine, a: u32, b: u32) -> i32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return typed_call!(
            FAMILY,
            0x00ec_680f,
            super::stat::stricmp_l(e, Ptr::new(a), Ptr::new(b), 0u32)
        );
    }
    if a == 0 || b == 0 {
        report(e, EINVAL);
        return 0x7fff_ffff;
    }
    typed_call!(
        FAMILY,
        0x00ec_67d6,
        ascii_stricmp(e, Ptr::new(a), Ptr::new(b))
    )
}

// Typed from 00ec67d6
/// `___ascii_stricmp`, cdecl: byte by byte with `A` to `Z` folded to lower case, to the first
/// difference or the first string's end; the difference of the two folded bytes.
pub fn ascii_stricmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let (a, b) = (first.addr(), second.addr());
    let (mut x, mut y) = ([0u8; SCAN], [0u8; SCAN]);
    let mut done = 0u32;
    loop {
        let (pa, pb) = (a.wrapping_add(done), b.wrapping_add(done));
        let n = pair_room(pa, pb, u32::MAX);
        e.mem.read(pa, &mut x[..n]);
        e.mem.read(pb, &mut y[..n]);
        for i in 0..n {
            let (p, q) = (fold(x[i]), fold(y[i]));
            if p == 0 || p != q {
                return i32::from(p) - i32::from(q);
            }
        }
        done = done.wrapping_add(small(n));
    }
}

// Typed from 00ec7ec0
/// `_strnicmp`, cdecl: with a changed locale `__strnicmp_l(a, b, count, NULL)`; a null string or a
/// count above `0x7fffffff` is `EINVAL` with the report and `0x7fffffff`; else `___ascii_strnicmp`.
pub fn strnicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> i32 {
    if e.mem.u32(LOCALE_CHANGED) != 0 {
        return e.call(STRNICMP_L, &args![a, b, count, 0u32]).i32();
    }
    if a == 0 || b == 0 || count > 0x7fff_ffff {
        report(e, EINVAL);
        return 0x7fff_ffff;
    }
    typed_call!(FAMILY, 0x00ed_5bc0, ascii_strnicmp(e, a, b, count))
}

// Typed from 00ed5bc0
/// `___ascii_strnicmp`, cdecl: two strings and a count (0 answers 0). Byte by byte, `A` to `Z`
/// folded: the first difference answers -1 or 1 (unsigned); a zero byte in either ends it, the bytes
/// then compared raw; `count` equal bytes answer 0.
pub fn ascii_strnicmp(e: &mut Engine, first: u32, second: u32, count: u32) -> i32 {
    let order = |p: u8, q: u8| match p.cmp(&q) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Greater => 1,
    };
    let (mut x, mut y) = ([0u8; SCAN], [0u8; SCAN]);
    let mut done = 0u32;
    while done < count {
        let (pa, pb) = (first.wrapping_add(done), second.wrapping_add(done));
        let n = pair_room(pa, pb, count - done);
        e.mem.read(pa, &mut x[..n]);
        e.mem.read(pb, &mut y[..n]);
        for i in 0..n {
            if x[i] == 0 || y[i] == 0 {
                return order(x[i], y[i]);
            }
            let (p, q) = (fold(x[i]), fold(y[i]));
            if p != q {
                return order(p, q);
            }
        }
        done += small(n);
    }
    0
}

// Typed from 00ec6bd2
/// `strcat_s`, cdecl: destination, size, source; 0 or an error. A null destination or size 0 is
/// `EINVAL` with the report; a null source, or no end within the size, empties the destination and
/// is `EINVAL`. The source and its zero are copied while room is left; running out of room empties
/// the destination and is `ERANGE` with the report.
pub fn strcat_s(e: &mut Engine, dst: u32, size: u32, src: u32) -> u32 {
    if dst != 0 && size != 0 {
        if src != 0 {
            let mut at = dst;
            let mut room = size;
            loop {
                if e.mem.u8(at) == 0 {
                    break;
                }
                at = at.wrapping_add(1);
                room -= 1;
                if room == 0 {
                    break;
                }
            }
            if room != 0 {
                let mut from = src;
                loop {
                    let b = e.mem.u8(from);
                    e.mem.set_u8(at, b);
                    at = at.wrapping_add(1);
                    from = from.wrapping_add(1);
                    if b == 0 {
                        break;
                    }
                    room -= 1;
                    if room == 0 {
                        break;
                    }
                }
                if room != 0 {
                    return 0;
                }
                e.mem.set_u8(dst, 0);
                report(e, ERANGE);
                return ERANGE;
            }
        }
        e.mem.set_u8(dst, 0);
    }
    report(e, EINVAL);
    EINVAL
}

// Typed from 00ec8d5f
/// `strncpy_s`, cdecl: destination, size, source, count; 0, `STRUNCATE` or an error. A zero count
/// with a null destination and size 0 answers 0; a null destination or size 0 is `EINVAL` with the
/// report; a zero count empties the destination; a null source empties it and is `EINVAL`. With
/// `_TRUNCATE` (-1) the source and its zero while room is left, else at most `count` bytes and a zero
/// after them when the count ran out. Out of room: with `_TRUNCATE` the last byte becomes the zero
/// (`STRUNCATE`), else the destination is emptied (`ERANGE` with the report).
pub fn strncpy_s(e: &mut Engine, dst: u32, size: u32, src: u32, count: u32) -> u32 {
    if count == 0 && dst == 0 && size == 0 {
        return 0;
    }
    if dst != 0 && size != 0 {
        if count == 0 {
            e.mem.set_u8(dst, 0);
            return 0;
        }
        if src != 0 {
            let truncate = count == 0xffff_ffff;
            let (mut at, mut from, mut room, mut left) = (dst, src, size, count);
            loop {
                let b = e.mem.u8(from);
                e.mem.set_u8(at, b);
                at = at.wrapping_add(1);
                from = from.wrapping_add(1);
                if b == 0 {
                    break;
                }
                room -= 1;
                if room == 0 {
                    break;
                }
                if !truncate {
                    left -= 1;
                    if left == 0 {
                        break;
                    }
                }
            }
            if !truncate && left == 0 {
                e.mem.set_u8(at, 0);
            }
            if room != 0 {
                return 0;
            }
            if truncate {
                e.mem.set_u8(dst.wrapping_add(size).wrapping_sub(1), 0);
                return STRUNCATE;
            }
            e.mem.set_u8(dst, 0);
            report(e, ERANGE);
            return ERANGE;
        }
        e.mem.set_u8(dst, 0);
    }
    report(e, EINVAL);
    EINVAL
}

// Typed from 00ecdbb0
/// `strcspn`, cdecl: text, control; the length of the text's first run of bytes not in the control
/// set (a 256-bit map; the terminator is never in it).
pub fn strcspn(e: &mut Engine, text: u32, control: u32) -> u32 {
    let mut map = [0u8; 32];
    let mut at = control;
    loop {
        let c = e.mem.u8(at);
        if c == 0 {
            break;
        }
        at = at.wrapping_add(1);
        map[usize::from(c >> 3)] |= 1 << (c & 7);
    }
    let mut buf = [0u8; SCAN];
    let mut at = text;
    loop {
        let run = chunk(e, at, u32::MAX, &mut buf);
        for (i, &c) in run.iter().enumerate() {
            if c == 0 || map[usize::from(c >> 3)] & (1 << (c & 7)) != 0 {
                return at.wrapping_add(small(i)).wrapping_sub(text);
            }
        }
        at = at.wrapping_add(small(run.len()));
    }
}

// Typed from 00ec3bad
/// `_byteswap_ulong`, cdecl: the bytes reversed (the exe's adds of shifted parts carry nothing).
pub fn byteswap_ulong(_e: &mut Engine, value: u32) -> u32 {
    value.swap_bytes()
}

// Typed from 00ec40cc
/// `type_info::operator==` (thiscall, the other `type_info`): 1 when `strcmp` of the decorated names
/// (`+9`, the other's first) is 0.
pub fn type_info_equal(e: &mut Engine, this: u32, other: u32) -> u32 {
    let order: i32 = typed_call!(
        FAMILY,
        0x00ec_6da0,
        strcmp(e, other.wrapping_add(9), this.wrapping_add(9))
    );
    u32::from(order == 0)
}

// Typed from 00ec40ec
/// `FindCompleteObject`, the object in `ECX`: the object less its complete object locator's offset
/// (`+4`), and with a constructor displacement (`+8`) less the word at the object minus it too.
pub fn find_complete_object(e: &mut Engine, object: u32) -> u32 {
    let vtable = e.mem.u32(object);
    let locator = e.mem.u32(vtable.wrapping_sub(4));
    let mut complete = object.wrapping_sub(e.mem.u32(locator.wrapping_add(4)));
    let displacement = e.mem.u32(locator.wrapping_add(8));
    if displacement != 0 {
        complete = complete.wrapping_sub(e.mem.u32(object.wrapping_sub(displacement)));
    }
    complete
}

// Typed from 00ec4179
/// `PMDtoOffset`, the `PMD` in `EAX`, the complete object on the stack: `mdisp`, plus, when `pdisp`
/// (`+4`) is not negative, `pdisp` and the word at `vdisp` (`+8`) in the virtual base table there.
pub fn pmd_to_offset(e: &mut Engine, pmd: u32, object: u32) -> u32 {
    let pdisp = e.mem.u32(pmd.wrapping_add(4));
    let mut offset = 0u32;
    if signed(pdisp) >= 0 {
        let table = e.mem.u32(pdisp.wrapping_add(object));
        let vdisp = e.mem.u32(pmd.wrapping_add(8));
        offset = pdisp.wrapping_add(e.mem.u32(table.wrapping_add(vdisp)));
    }
    e.mem.u32(pmd).wrapping_add(offset)
}

// Typed from 00ec6380
/// `strcat`, cdecl: destination, source. Appends the source's bytes up to and with its
/// terminating zero at the destination's terminating zero and answers the destination. The
/// destination is scanned a byte at a time; the copy is `00ec63e5`'s ([`word_copy`]).
pub fn strcat(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    let mut at = destination.addr();
    while e.mem.u8(at) != 0 {
        at = at.wrapping_add(1);
    }
    word_copy(e, at, source.addr());
    destination
}

/// `_LocaleUpdate`'s inlined destructor: when the constructor set the "updated" byte (+0x0C),
/// clears bit 1 of the thread data's `_ownlocale` (+0x70).
fn locale_update_release(e: &mut Engine, update: u32) {
    if e.mem.u8(update + 0xc) != 0 {
        let thread = e.mem.u32(update + 8);
        let own = e.mem.u32(thread + 0x70);
        e.mem.set_u32(thread + 0x70, own & 0xffff_fffd);
    }
}

/// `_LocaleUpdate` (`00ec660e`, thiscall, the locale or null) and `__isctype_l` (`00ed41e7`,
/// cdecl: character, mask, locale object); the initial locale `strtol` passes while the C locale
/// is the global one (`011c2400`).
const ISCTYPE_L: u32 = 0x00ed_41e7;
const INITIAL_LOCALE: u32 = 0x011c_2400;

// Typed from 00ec8ad9
/// `strtoxl` (cdecl: locale, text, end, base, flags; flag 1 is unsigned, 2 negative, 4 overflow,
/// 8 a digit read). Takes the locale (`_LocaleUpdate`), stores `text` in `*end`; a null text or
/// a base outside 0 and 2..36 sets `errno` to `EINVAL` (0x16), reports an invalid parameter and
/// returns 0. Otherwise skips characters of type 8 (space, through `__isctype_l` when the
/// locale's `mb_cur_max` (+0xAC) is above 1, else the ctype table at +0xC8), takes a sign, picks
/// base 8, 10 or 16 for base 0 and skips a `0x`/`0X` prefix for base 16, then accumulates digits
/// (type 4) and letters (types 0x103) below the base. With no digit `*end` is `text` and the
/// result 0; on overflow (unsigned, or past `0x7FFFFFFF`/`0x80000000` signed) `errno` is
/// `ERANGE` (0x22) and the result `0xFFFFFFFF`, `0x7FFFFFFF` or `0x80000000`. `*end` is the
/// first unread character; a negative result is negated.
pub fn strtoxl(e: &mut Engine, locale: u32, text: u32, end: u32, base: i32, flags: u32) -> u32 {
    e.with_stack(0x14, |e, frame| {
        let update = frame.addr();
        typed_call!(
            FAMILY,
            0x00ec_660e,
            super::locale::locale_update(e, update, locale)
        );
        if end != 0 {
            e.mem.set_u32(end, text);
        }
        let invalid = text == 0 || (base != 0 && !(2..=0x24).contains(&base));
        if invalid {
            let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
            e.mem.set_u32(slot.addr(), 0x16);
            typed_call!(
                FAMILY,
                0x00ec_7c30,
                super::process::fn_00ec7c30(e, 0, 0, 0, 0, 0)
            );
            locale_update_release(e, update);
            return 0;
        }
        let mut flags = flags;
        let mut c = e.mem.u8(text);
        let mut value: u32 = 0;
        let mut p = text.wrapping_add(1);
        loop {
            let info = e.mem.u32(update);
            let space = if signed(e.mem.u32(info + 0xac)) > 1 {
                e.call(ISCTYPE_L, &args![u32::from(c), 8u32, update]).u32()
            } else {
                let table = e.mem.u32(info + 0xc8);
                u32::from(e.mem.u16(table + u32::from(c) * 2)) & 8
            };
            if space == 0 {
                break;
            }
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        if c == b'-' {
            flags |= 2;
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        } else if c == b'+' {
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        // Checked again after the sign (never true after the check above).
        if base < 0 || base == 1 || base > 0x24 {
            if end != 0 {
                e.mem.set_u32(end, text);
            }
            locale_update_release(e, update);
            return 0;
        }
        let mut base = base;
        let mut check_prefix = false;
        if base == 0 {
            if c != b'0' {
                base = 10;
            } else {
                let next = e.mem.u8(p);
                if next == b'x' || next == b'X' {
                    base = 16;
                    check_prefix = true;
                } else {
                    base = 8;
                }
            }
        } else if base == 16 && c == b'0' {
            check_prefix = true;
        }
        if check_prefix {
            let next = e.mem.u8(p);
            if next == b'x' || next == b'X' {
                p = p.wrapping_add(1);
                c = e.mem.u8(p);
                p = p.wrapping_add(1);
            }
        }
        let base = unsigned(base);
        let info = e.mem.u32(update);
        let table = e.mem.u32(info + 0xc8);
        let limit = u32::MAX / base;
        let last_digit = u32::MAX % base;
        loop {
            let kind = u32::from(e.mem.u16(table + u32::from(c) * 2));
            let digit = if kind & 4 != 0 {
                unsigned(i32::from(c as i8) - 0x30)
            } else if kind & 0x103 != 0 {
                let mut letter = i32::from(c as i8);
                if c.wrapping_sub(0x61) <= 0x19 {
                    letter -= 0x20;
                }
                unsigned(letter - 0x37)
            } else {
                break;
            };
            if digit >= base {
                break;
            }
            flags |= 8;
            if value < limit || (value == limit && digit <= last_digit) {
                value = value.wrapping_mul(base).wrapping_add(digit);
            } else {
                flags |= 4;
                if end == 0 {
                    break;
                }
            }
            c = e.mem.u8(p);
            p = p.wrapping_add(1);
        }
        p = p.wrapping_sub(1);
        if flags & 8 == 0 {
            if end != 0 {
                p = text;
            }
            value = 0;
        } else {
            let overflow = if flags & 4 != 0 {
                true
            } else if flags & 1 != 0 {
                false
            } else if flags & 2 != 0 {
                value > 0x8000_0000
            } else {
                value > 0x7fff_ffff
            };
            if overflow {
                let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
                e.mem.set_u32(slot.addr(), 0x22);
                value = if flags & 1 != 0 {
                    u32::MAX
                } else {
                    0x7fff_ffff + u32::from(flags & 2 != 0)
                };
            }
        }
        if end != 0 {
            e.mem.set_u32(end, p);
        }
        if flags & 2 != 0 {
            value = value.wrapping_neg();
        }
        locale_update_release(e, update);
        value
    })
}

// Typed from 00ec8d08
/// `strtol`, cdecl: `strtoxl(locale, text, end, base, 0)` with the initial locale object
/// `011c2400` while `__locale_changed` (`0126fdf4`) is 0, else a null locale (the thread's).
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

// Typed from 00ecc7b0
/// `strncpy`, cdecl: copies up to `count` bytes of the string at `source` to `dest`, padding
/// with zero bytes up to `count` once the terminator is copied, and returns `dest`. The exe's
/// word-at-a-time routine, kept label by label: bytes until `source` is 4-aligned, then 4-byte
/// words (a word holding a zero byte is detected with `(w ^ 0xffffffff) ^ (w + 0x7efefeff)` and
/// stored cut at the zero, the rest zero-filled by words), then the last `count % 4` bytes. It
/// reads whole aligned words, so it may read up to three bytes past the terminator, as the exe
/// does.
pub fn strncpy(e: &mut Engine, dest: Ptr, source: Ptr, count: u32) -> Ptr {
    /// The labels of the routine.
    #[derive(Clone, Copy)]
    enum At {
        L7dc,
        L7fe,
        L803,
        L81e,
        L826,
        L83c,
        L843,
        L848,
        L855,
        L85f,
        L8ad,
        L8b7,
        L8b9,
        L8c3,
    }
    if count == 0 {
        return dest;
    }
    let mut ecx = count;
    let mut ebx = count;
    let mut esi = source.addr();
    let mut edi = dest.addr();
    let mut eax = 0u32;
    let mut edx = 0u32;
    let mut at = if esi & 3 != 0 {
        At::L7dc
    } else {
        ecx >>= 2;
        if ecx != 0 {
            At::L85f
        } else {
            At::L803
        }
    };
    loop {
        match at {
            At::L7dc => {
                eax = (eax & !0xff) | u32::from(e.mem.u8(esi));
                esi = esi.wrapping_add(1);
                e.mem.set_u8(edi, low_byte(eax));
                edi = edi.wrapping_add(1);
                ecx = ecx.wrapping_sub(1);
                if ecx == 0 {
                    return dest;
                }
                if low_byte(eax) == 0 {
                    at = At::L81e;
                } else if esi & 3 != 0 {
                    at = At::L7dc;
                } else {
                    ebx = ecx;
                    ecx >>= 2;
                    at = if ecx != 0 { At::L85f } else { At::L7fe };
                }
            }
            At::L7fe => {
                ebx &= 3;
                if ebx == 0 {
                    return dest;
                }
                at = At::L803;
            }
            At::L803 => {
                eax = (eax & !0xff) | u32::from(e.mem.u8(esi));
                esi = esi.wrapping_add(1);
                e.mem.set_u8(edi, low_byte(eax));
                edi = edi.wrapping_add(1);
                if low_byte(eax) == 0 {
                    at = At::L848;
                } else {
                    ebx = ebx.wrapping_sub(1);
                    if ebx == 0 {
                        return dest;
                    }
                }
            }
            At::L81e => {
                at = if edi & 3 == 0 { At::L83c } else { At::L826 };
            }
            At::L826 => {
                e.mem.set_u8(edi, low_byte(eax));
                edi = edi.wrapping_add(1);
                ecx = ecx.wrapping_sub(1);
                if ecx == 0 {
                    return dest;
                }
                at = if edi & 3 != 0 { At::L826 } else { At::L83c };
            }
            At::L83c => {
                ebx = ecx;
                ecx >>= 2;
                at = if ecx != 0 { At::L8b7 } else { At::L843 };
            }
            At::L843 => {
                e.mem.set_u8(edi, low_byte(eax));
                edi = edi.wrapping_add(1);
                at = At::L848;
            }
            At::L848 => {
                ebx = ebx.wrapping_sub(1);
                if ebx == 0 {
                    return dest;
                }
                at = At::L843;
            }
            At::L855 => {
                e.mem.set_u32(edi, edx);
                edi = edi.wrapping_add(4);
                ecx = ecx.wrapping_sub(1);
                at = if ecx == 0 { At::L7fe } else { At::L85f };
            }
            At::L85f => {
                edx = 0x7efe_feff;
                eax = e.mem.u32(esi);
                edx = edx.wrapping_add(eax);
                eax ^= 0xffff_ffff;
                eax ^= edx;
                edx = e.mem.u32(esi);
                esi = esi.wrapping_add(4);
                if eax & 0x8101_0100 == 0 {
                    at = At::L855;
                } else if low_byte(edx) == 0 {
                    edx = 0;
                    e.mem.set_u32(edi, edx);
                    at = At::L8ad;
                } else if low_byte(edx >> 8) == 0 {
                    edx &= 0xff;
                    e.mem.set_u32(edi, edx);
                    at = At::L8ad;
                } else if edx & 0x00ff_0000 == 0 {
                    edx &= 0xffff;
                    e.mem.set_u32(edi, edx);
                    at = At::L8ad;
                } else if edx & 0xff00_0000 != 0 {
                    at = At::L855;
                } else {
                    e.mem.set_u32(edi, edx);
                    at = At::L8ad;
                }
            }
            At::L8ad => {
                edi = edi.wrapping_add(4);
                eax = 0;
                ecx = ecx.wrapping_sub(1);
                at = if ecx == 0 { At::L8c3 } else { At::L8b7 };
            }
            At::L8b7 => {
                eax = 0;
                at = At::L8b9;
            }
            At::L8b9 => {
                e.mem.set_u32(edi, eax);
                edi = edi.wrapping_add(4);
                ecx = ecx.wrapping_sub(1);
                at = if ecx != 0 { At::L8b9 } else { At::L8c3 };
            }
            At::L8c3 => {
                ebx &= 3;
                if ebx == 0 {
                    return dest;
                }
                at = At::L843;
            }
        }
    }
}
