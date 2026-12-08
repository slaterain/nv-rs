//! The multibyte-string bodies (`engine_typed::crt::mbs`: `__mbsnbcmp_l`, `__mbsnbicmp_l`,
//! `_mbsnbcpy_l`, `__wcstombs_s_l`, `_strtod_l`, `__fltin2`) and the multibyte-to-wide conversion
//! (`engine_typed::crt::mbstowcs`: `_mbstowcs_l_helper`, `_mbstowcs_s_l`) against their
//! translations.
//!
//! On the parent's world, the family going by address ([`super::ByAddress`]), with a double-byte
//! multibyte information ([`MBC2`]: code page 932, lead bytes 0x81 to 0x9F and 0xE0 to 0xFC, the
//! lower-case letters mapped up, two upper-case ranges) in a locale of its own, and an `lconv` whose
//! decimal point is `.` in every locale information. `___strgtold12_l` and `__ld12tod` run as
//! translations. Standing in, each logging: the invalid-parameter report, `__invoke_watson`,
//! `GetLastError` (answering [`LAST_ERROR`]) and `__wcstombs_l_helper` (the wide text's length cut
//! to the count, each unit's low byte written; no text fails).

use super::locale3::{logs, LAST_ERROR};
use super::*;
use engine_typed::crt::{mbs, mbstowcs};

/// The page of this file's multibyte information, locale, `lconv`, wide text and texts.
const MBS: u32 = 0x050d_0000;
const MBC2: u32 = MBS;
const LOCALE_MB: u32 = MBS + 0x300;
const LCONV_MB: u32 = MBS + 0x400;
const WIDE: u32 = MBS + 0x600;
const TEXT_BASE: u32 = MBS + 0x800;
/// The overflow value `_strtod_l` loads.
const HUGE_VALUE: u32 = 0x011c_2a80;

/// The texts the comparisons and copies read: single bytes, a double byte in each upper-case range
/// and out of them, a lead byte with no trail, empty.
const TEXTS: [&[u8]; 11] = [
    b"abc",
    b"abd",
    b"ABC",
    b"\x82\x81x",
    b"\x82\x60x",
    b"a\x81",
    b"\x81",
    b"",
    b"\xe0\xa5z",
    b"\xe0\xb5z",
    b"ab\x81\x40",
];

/// The numbers `_strtod_l` and `__fltin2` read: spaces first, a sign and exponent, none, overflow
/// either way, underflow, empty.
const NUMBERS: [&[u8]; 8] = [
    b"  1.5",
    b"-2.25e3x",
    b"abc",
    b"1e999",
    b"-1e999",
    b"1e-999",
    b"",
    b"\t\n 42",
];

/// Text `i` of [`TEXTS`] (from 0) or [`NUMBERS`] (from 0x10), or none for `u32::MAX`.
fn text(i: u32) -> u32 {
    if i == u32::MAX {
        0
    } else {
        TEXT_BASE + 0x40 * i
    }
}

/// The world, the page [`MBS`] and the stand-ins.
fn mbs_world(e: &mut Engine, scenario: u32) {
    world(e, scenario, 0);
    e.map(MBS, 0x2000);
    e.mem.set_u32(MBC2, 1);
    e.mem.set_u32(MBC2 + 4, 932);
    e.mem.set_u32(MBC2 + 8, 1);
    e.mem.set_u32(MBC2 + 0xc, 0x411);
    for (i, word) in (0u32..).zip([0x8281u16, 0x829a, 0xffdf, 0xe0a0, 0xe0b0, 0x10]) {
        e.mem.set_u16(MBC2 + 0x10 + 2 * i, word);
    }
    for c in 0..0x100u32 {
        let lead = (0x81..=0x9f).contains(&c) || (0xe0..=0xfc).contains(&c);
        let lower = (0x61..=0x7a).contains(&c);
        let kind = if lead {
            4
        } else if lower {
            0x10
        } else {
            0
        };
        e.mem.set_u8(MBC2 + 0x1d + c, kind);
        e.mem
            .set_u8(MBC2 + 0x11d + c, if lower { c as u8 - 0x20 } else { 0 });
    }
    e.mem.set_u32(LOCALE_MB, INFO2);
    e.mem.set_u32(LOCALE_MB + 4, MBC2);
    e.mem.set_u32(LCONV_MB, LCONV_MB + 0x80);
    e.mem.write(LCONV_MB + 0x80, b".\0");
    for info in [INFO, INFO2, C_INFO] {
        e.mem.set_u32(info + 0xbc, LCONV_MB);
    }
    for (i, unit) in (0u32..).zip(b"hello\0") {
        e.mem.set_u16(WIDE + 2 * i, u16::from(*unit) | 0x100);
    }
    for (i, bytes) in (0u32..).zip(TEXTS).chain((0x10u32..).zip(NUMBERS)) {
        e.mem.write(TEXT_BASE + 0x40 * i, bytes);
        e.mem.set_u8(TEXT_BASE + 0x40 * i + bytes.len() as u32, 0);
    }
    e.mem.set_u64(HUGE_VALUE, f64::INFINITY.to_bits());
    e.register(0x00ec_7c30, |e, a| logs(e, 0x7c30, &a[..1], 0));
    e.register(0x00ec_7c56, |e, _| logs(e, 0x7c56, &[], 0));
    e.register(0x00ec_7b08, |e, _| logs(e, 0x7b08, &[], 0));
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    // `__wcstombs_l_helper(target, wide, count, locale)`.
    e.register(0x00ec_aa70, |e, a| {
        let _ = logs(e, 0xaa70, a, 0);
        let (target, wide, count) = (a[0], a[1], a[2]);
        if wide == 0 {
            return ret(u32::MAX);
        }
        let mut n = 0;
        while e.mem.u16(wide + 2 * n) != 0 {
            n += 1;
        }
        if target != 0 {
            n = n.min(count);
            for i in 0..n {
                e.mem.set_u8(target + i, e.mem.u16(wide + 2 * i) as u8);
            }
        }
        ret(n)
    });
}

/// A text the single-byte locale's `strncmp` and `_strnicmp` can read: none there becomes text 0.
fn readable(first: u32, locale: u32) -> u32 {
    if locale == LOCALE && first == 0 {
        text(0)
    } else {
        first
    }
}

const ALL_TEXTS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, u32::MAX];

/// `__mbsnbcmp_l` over single and double bytes, lead bytes cut off by the count or the text, no
/// text, no count, in the double-byte and a single-byte locale.
#[test]
fn mbs_mbsnbcmp_l() {
    Diff::new(entry!(0x00ec_b6df, mbs::mbsnbcmp_l(u32, u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(ALL_TEXTS),
            Input::Of(ALL_TEXTS),
            Input::Of(&[3, 0, 1, 2, 5, 0x10]),
            Input::Of(&[LOCALE_MB, LOCALE]),
        ])
        .setup(|e, case| {
            mbs_world(e, 0);
            let locale = case.word(3);
            vec![
                readable(text(case.word(0)), locale),
                readable(text(case.word(1)), locale),
                case.word(2),
                locale,
            ]
        })
        .run()
        .assert_same();
}

/// `__mbsnbicmp_l` as [`mbs_mbsnbcmp_l`], the cases mapped up.
#[test]
fn mbs_mbsnbicmp_l() {
    Diff::new(entry!(0x00ec_b863, mbs::mbsnbicmp_l(u32, u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(ALL_TEXTS),
            Input::Of(ALL_TEXTS),
            Input::Of(&[3, 0, 1, 2, 5, 0x10]),
            Input::Of(&[LOCALE_MB, LOCALE]),
        ])
        .setup(|e, case| {
            mbs_world(e, 0);
            let locale = case.word(3);
            vec![
                readable(text(case.word(0)), locale),
                readable(text(case.word(1)), locale),
                case.word(2),
                locale,
            ]
        })
        .run()
        .assert_same();
}

/// `_mbsnbcpy_l`: no target or source, a count ending in a lead byte, a zero trail, the rest
/// cleared, in the double-byte and a single-byte locale.
#[test]
fn mbs_mbsnbcpy_l() {
    Diff::new(entry!(0x00ec_a820, mbs::mbsnbcpy_l(u32, u32, u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[OUT + 0x400, 0]),
            Input::Of(&[10, 0, 5, 6, 7, 3, u32::MAX]),
            Input::Of(&[8, 0, 1, 2, 3, 4, 0x10]),
            Input::Of(&[LOCALE_MB, LOCALE]),
        ])
        .setup(|e, case| {
            mbs_world(e, 0);
            for i in 0..0x20 {
                e.mem.set_u8(OUT + 0x400 + i, 0x66);
            }
            vec![case.word(0), text(case.word(1)), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

/// `__wcstombs_s_l`: a target without a size and the reverse, a count past `INT_MAX`, the helper
/// failing, a result that fits, overflows or is truncated, with and without a count out.
#[test]
fn mbs_wcstombs_s_l() {
    Diff::new(entry!(
        0x00ec_accc,
        mbs::wcstombs_s_l(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[OUT + 0x500, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[WIDE, 0]),
        Input::Of(&[u32::MAX, 3, 0x20]),
    ])
    .setup(|e, case| {
        mbs_world(e, 0);
        let (target, size) = [
            (OUT + 0x400, 0x20),
            (OUT + 0x400, 5),
            (OUT + 0x400, 6),
            (0, 0),
            (0, 4),
            (OUT + 0x400, 0),
            (OUT + 0x400, 0x8000_0001),
        ][case.word(1) as usize];
        vec![
            case.word(0),
            target,
            size,
            case.word(2),
            case.word(3),
            LOCALE,
        ]
    })
    .run()
    .assert_same();
}

/// `_strtod_l` over [`NUMBERS`] and none, with and without an end out, the spaces found through the
/// table or `_isctype_l` (a multibyte `mb_cur_max`), in a locale and the C one.
#[test]
fn mbs_strtod_l() {
    Diff::new(entry!(0x00ec_de0e, mbs::strtod_l(u32, u32, u32) -> f64))
        .by_address()
        .inputs(&[
            Input::Of(&[0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, u32::MAX]),
            Input::Of(&[OUT + 0x500, 0]),
            Input::Of(&[LOCALE, INITIAL_LOCALE]),
            Input::Of(&[1, 2]),
        ])
        .setup(|e, case| {
            mbs_world(e, 0);
            e.mem.set_u32(INFO + 0xac, case.word(3));
            vec![text(case.word(0)), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn mbs_fltin2() {
    Diff::new(entry!(
        0x00ed_b0db,
        mbs::fltin2(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17]),
        Input::Of(&[LOCALE, INITIAL_LOCALE]),
    ])
    .setup(|e, case| {
        mbs_world(e, 0);
        let at = text(case.word(0));
        vec![OUT + 0x500, at, strlen(e, at), 0, 0, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The texts `_mbstowcs_l_helper` converts: lead bytes paired, a short one, a lead byte before the
/// terminator, none.
const WIDE_TEXTS: &[u32] = &[PAGE, OUT + 0x100, OUT + 0x110, 0];

/// `_mbstowcs_l_helper`: no count, no text, the C locale (measured or widened up to the count or the
/// terminator), another (measured, converted, too small and remeasured, the remeasure broken by a
/// lead byte, each conversion failing).
#[test]
fn mbstowcs_l_helper() {
    Diff::new(entry!(
        0x00ec_f064,
        mbstowcs::mbstowcs_l_helper(u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[OUT + 0x400, 0]),
        Input::Of(WIDE_TEXTS),
        Input::Of(&[0x20, 3, 0, 1, 2]),
        Input::Of(&[LOCALE, INITIAL_LOCALE, LOCALE2]),
        Input::Of(&[0, MB_FAIL0, MB_FAIL0 | MB_FAIL1]),
        Input::Of(&[0x7a, 5]),
    ])
    .setup(|e, case| {
        mbs_world(e, case.word(4));
        e.mem.write(OUT + 0x100, b"ab\0");
        e.mem.write(OUT + 0x110, b"ab\x81\0");
        e.mem.set_u32(LAST_ERROR, case.word(5));
        vec![case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// `_mbstowcs_s_l`: an output without a size and the reverse, a count past `INT_MAX`, the
/// conversion failing, a result that fits, overflows or is truncated, with and without a count out.
#[test]
fn mbstowcs_s_l() {
    Diff::new(entry!(
        0x00ec_f205,
        mbstowcs::mbstowcs_s_l(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[OUT + 0x500, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[PAGE, OUT + 0x100, 0]),
        Input::Of(&[u32::MAX, 3, 0x20]),
        Input::Of(&[LOCALE, INITIAL_LOCALE]),
        Input::Of(&[0, MB_FAIL0]),
    ])
    .setup(|e, case| {
        mbs_world(e, case.word(5));
        e.mem.write(OUT + 0x100, b"ab\0");
        e.mem.set_u32(LAST_ERROR, 0x7a);
        let (out, size) = [
            (OUT + 0x400, 0x20),
            (OUT + 0x400, 4),
            (0, 0),
            (0, 4),
            (OUT + 0x400, 0),
            (OUT + 0x400, 0x8000_0001),
        ][case.word(1) as usize];
        vec![
            case.word(0),
            out,
            size,
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}
