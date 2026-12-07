//! The wide-character conversions, `%a` and the shift and division helpers
//! (`engine_typed::crt::wide`), each against its translation.
//!
//! Beyond the family's world: the locales of [`super::text_arith::locales`] (an object with
//! `mb_cur_max` 1 and code page 1252, one with 2 and code page 932, or none: the thread's, with its
//! `_ownlocale` bit 1 clear or set), each info with or without a `LC_CTYPE` handle and with `,` as
//! its decimal point; the texts `_cftoe` reads for an infinity or NaN; and what stands in:
//! `WideCharToMultiByte` (a character below 0x100 is its byte, another two bytes in code page 932
//! and the default character in 1252, 0xfffe fails, and what does not fit fails with
//! `ERROR_INSUFFICIENT_BUFFER`), `GetLastError` and `SetLastError` over one word, and `strrchr`,
//! each logging its words. `wcslen` and `_cftoe` run as they are.

use super::text_arith::{locales, INFO, MB_INFO};
use super::*;
use engine_typed::crt::wide;

/// The last error, the `lconv` both infos point at and its decimal point, the double `__cftoa_l`
/// formats, the wide texts and the target.
const LAST_ERROR: u32 = OUT + 0x3fc;
const LCONV: u32 = OUT + 0x380;
const POINT: u32 = OUT + 0x388;
const DOUBLE_AT: u32 = OUT + 0x3e0;
const WIDE_TEXTS: u32 = PAGE + 0x800;
const TARGET: u32 = OUT + 0x40;
const COUNT_OUT: u32 = OUT + 0x10;

/// `WideCharToMultiByte(code page, flags, from, count, to, size, default, used)`.
fn wide_char_to_multi_byte(e: &mut Engine, a: &[u32]) -> Ret {
    let (page, from, n, to, size, used) = (a[0], a[2], a[3], a[4], a[5], a[7]);
    log(e, 0xf170, n);
    log(e, 0xf170, size);
    let mut bytes = Vec::new();
    let mut i = 0;
    while n == u32::MAX || i < n {
        let c = e.mem.u16(from + 2 * i);
        i += 1;
        match c {
            0xfffe => {
                e.mem.set_u32(LAST_ERROR, 0x57);
                return ret(0);
            }
            0..=0xff => bytes.push(c as u8),
            _ if page == 932 => bytes.extend([(c >> 8) as u8 | 0x80, c as u8]),
            _ => {
                if used != 0 {
                    e.mem.set_u32(used, 1);
                }
                bytes.push(b'?');
            }
        }
        if n == u32::MAX && c == 0 {
            break;
        }
    }
    if size == 0 {
        return ret(bytes.len() as u32);
    }
    if bytes.len() as u32 > size {
        e.mem.set_u32(LAST_ERROR, 0x7a);
        return ret(0);
    }
    e.mem.write(to, &bytes);
    ret(bytes.len() as u32)
}

/// The world of a test: the family's, the locales with the handle or not, the texts, and the
/// stand-ins; the locale argument for `kind`.
fn wide_world(e: &mut Engine, kind: u32, handle: bool) -> u32 {
    world(e);
    let locale = locales(e, kind);
    for (info, page) in [(INFO, 1252), (MB_INFO, 932)] {
        e.mem.set_u32(info + 4, page);
        e.mem.set_u32(info + 0x14, if handle { 0x409 } else { 0 });
        e.mem.set_u32(info + 0xbc, LCONV);
    }
    e.mem.set_u32(LCONV, POINT);
    e.mem.write(POINT, b",\0");
    e.map(0x0110_0000, 0x1000);
    for (at, text) in [
        (0x0110_0894, &b"1#QNAN\0"[..]),
        (0x0110_089c, b"1#INF\0"),
        (0x0110_08a4, b"1#IND\0"),
        (0x0110_08ac, b"1#SNAN\0"),
        (0x010f_2a48, b"e+000\0"),
    ] {
        e.mem.write(at, text);
    }
    for (i, text) in WIDE.iter().enumerate() {
        let at = WIDE_TEXTS + 0x40 * i as u32;
        for (j, c) in text.iter().enumerate() {
            e.mem.set_u16(at + 2 * j as u32, *c);
        }
        e.mem.set_u16(at + 2 * text.len() as u32, 0);
    }
    e.mem.set_u32(LAST_ERROR, 0);
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00fd_f1dc, |e, a| {
        e.mem.set_u32(LAST_ERROR, a[0]);
        ret(0)
    });
    e.register(0x00fd_f170, wide_char_to_multi_byte);
    e.register(0x00ec_6e30, |e, a| {
        log(e, 0x6e30, a[1]);
        let text = e.mem.cstr(a[0]);
        let found = text.iter().rposition(|c| u32::from(*c) == a[1] & 0xff);
        ret(found.map_or(0, |i| a[0] + i as u32))
    });
    locale
}

/// How the locale is given ([`locales`]) and whether its info has a `LC_CTYPE` handle.
static LOCALE_CASES: [u32; 8] = indexes();

fn locale_case(e: &mut Engine, case: u32) -> u32 {
    wide_world(e, case % 4, case < 4)
}

// ---- _wctomb_s_l ----

#[test]
fn wide_wctomb_s_l() {
    Diff::new(entry!(
        0x00ee_21a9,
        wide::wctomb_s_l(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[COUNT_OUT, 0]),
        Input::Of(&[TARGET, 0]),
        Input::Of(&[5, 0, 1, 2, 0x8000_0000]),
        Input::Of(&[0x41, 0xe9, 0x3042, 0xfffe, 0x1_0041, 0x0100]),
        Input::Of(&LOCALE_CASES),
    ])
    .max_cases(600)
    .setup(|e, case| {
        let locale = locale_case(e, case.word(4));
        let mut words = case.words()[..4].to_vec();
        words.push(locale);
        words
    })
    .run()
    .assert_same();
}

// ---- __wcstombs_l_helper ----

/// The wide texts: plain, one character two bytes in code page 932 (the default character in 1252),
/// Latin-1 letters, empty, one that fails, a long one.
const WIDE: &[&[u16]] = &[
    &[0x61, 0x62, 0x63],
    &[0x61, 0x3042, 0x62],
    &[0xe9, 0x74, 0xe9],
    &[],
    &[0x61, 0xfffe, 0x62],
    &[
        0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x20, 0x77, 0x69, 0x64, 0x65, 0x20, 0x77, 0x6f, 0x72, 0x6c,
        0x64,
    ],
    &[0x3042, 0x3044, 0x3046],
];

#[test]
fn wide_wcstombs_l_helper() {
    Diff::new(entry!(
        0x00ec_aa70,
        wide::wcstombs_l_helper(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[TARGET, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0x20, 0, 1, 2, 3, 4, 5, 0xffff_ffff]),
        Input::Of(&LOCALE_CASES),
    ])
    .max_cases(800)
    .setup(|e, case| {
        let locale = locale_case(e, case.word(3));
        let text = if case.word(1) < WIDE.len() as u32 {
            WIDE_TEXTS + 0x40 * case.word(1)
        } else {
            0
        };
        vec![case.word(0), text, case.word(2), locale]
    })
    .run()
    .assert_same();
}

// ---- __cftoa_l, __aullshr, __alldvrm ----

/// The doubles `%a` formats: ordinary ones, a denormal and the zeros, ones whose rounding carries
/// (through `f`s into the leading digit, and a `9` that becomes `a`), the largest exponents of each
/// sign (four exponent digits), and the infinities and NaNs (through `_cftoe`).
const HEX_DOUBLES: &[u64] = &[
    0x3ff0_0000_0000_0000,
    0xbff8_0000_0000_0000,
    0x3fb9_9999_9999_999a,
    0x0000_0000_0000_0001,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x3fff_ffff_ffff_ffff,
    0x3ff0_0000_0000_0009,
    0x3ff9_8000_0000_0000,
    0x3ff0_09ff_ffff_ffff,
    0x7fef_ffff_ffff_ffff,
    0x0010_0000_0000_0000,
    0x41e0_0000_0000_0000,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff0_0000_0000_0001,
];
static HEX_INDEXES: [u32; 17] = indexes();

#[test]
fn wide_cftoa_l() {
    Diff::new(entry!(
        0x00ed_1da7,
        wide::cftoa_l(u32, u32, u32, i32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&HEX_INDEXES),
        Input::Of(&[TARGET, 0]),
        Input::Of(&[0x40, 0, 0x0e, 0x0f, 0xffff_ffff]),
        Input::Of(&[3, 0, 1, 2, 13, 20, 0xffff_ffff]),
        Input::Of(&[0, 1]),
        Input::Of(&LOCALE_CASES),
    ])
    .max_cases(900)
    .setup(|e, case| {
        let locale = locale_case(e, case.word(5));
        e.mem.set_u64(DOUBLE_AT, HEX_DOUBLES[case.word(0) as usize]);
        vec![
            DOUBLE_AT,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            locale,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn wide_aullshr() {
    Diff::new(entry!(0x00ee_1a70, wide::aullshr(u64, u32) -> u64))
        .common()
        .inputs(&[
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
            Input::Of(&[8, 0, 1, 4, 0x1f, 0x20, 0x21, 0x3f, 0x40, 0x108, 0xff]),
        ])
        .run()
        .assert_same();
}

#[test]
fn wide_alldvrm() {
    Diff::new(entry!(0x00ee_1990, wide::alldvrm(u64, u64) -> u64))
        .common()
        .inputs(&[
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
            Input::Of(&[10, 1, 7, 0xffff_ffff, 0x8000_0000, 1000, 0]),
            Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000]),
        ])
        .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0)
        .run()
        .assert_same();
}
