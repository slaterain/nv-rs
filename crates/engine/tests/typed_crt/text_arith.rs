//! The string copies and text conversions (`engine_typed::crt::text`) and `ceil`, `_CIasin` and
//! `__aulldvrm` (`engine_typed::crt::arith`), each against its translation.
//!
//! What stands in, beyond the family's world: the thread's `TlsGetValue`, `FlsGetValue` (the thread
//! data block is [`PTD`]) and last error, so `_LocaleUpdate` finds the thread's through `_getptd`,
//! which runs translated for the conversions;
//! `__handle_qnan1` and `__except1`, `ceil`'s error reports, each logging its words (their own
//! `_ctrlfp` goes by address where `ceil`'s translation calls it as a function); and `__gcvt_s`,
//! logging its words. `_CIasin`'s SSE2 body reads its tables from pages left zero.

use super::*;
use engine_typed::crt::{arith, text};

/// A page of the locale infos, the ctype table, the locale objects and the texts `strtoxl` reads.
const LOCALE: u32 = 0x0508_0000;
/// A locale info with `mb_cur_max` 1 and one with 2, both with the table at [`TABLE`].
pub(super) const INFO: u32 = LOCALE;
pub(super) const MB_INFO: u32 = LOCALE + 0x200;
/// The multibyte info the objects and the thread hold.
const MBC: u32 = LOCALE + 0x100;
/// Locale objects (`_locale_tstruct`: locale info, multibyte info) for each info.
const LOCALE_OBJECT: u32 = LOCALE + 0x180;
const MB_LOCALE_OBJECT: u32 = LOCALE + 0x188;
/// The ctype table (256 words).
const TABLE: u32 = LOCALE + 0x400;
/// The texts, 0x20 bytes apart.
const TEXTS_AT: u32 = LOCALE + 0x800;
/// Where `strtoxl` stores the end.
const END: u32 = OUT + 0x1f0;
/// `TlsGetValue`'s, `GetLastError`'s and `SetLastError`'s import slots, and the `FlsGetValue` the
/// first answers.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const FLS_GET_VALUE: u32 = 0x0077_0000;
/// The CRT's TLS and FLS indexes, `__ptlocinfo` and `__ptmbcinfo`, the initial locale object and
/// `__locale_changed`.
const TLS_INDEX: u32 = 0x011c_1cc0;
const FLS_INDEX: u32 = 0x011c_1cbc;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
const INITIAL_LOCALE: u32 = 0x011c_2400;

/// The ctype bits of a byte: spaces (and 0xa0) 8, digits 0x84, letters 0x101 and 0x102, 0xb2 a
/// digit and 0xe9 a lower-case letter (both negative as signed bytes).
fn ctype(c: u8) -> u16 {
    match c {
        0x09..=0x0d | b' ' | 0xa0 => 8,
        b'0'..=b'9' => 0x84,
        b'A'..=b'Z' => 0x101,
        b'a'..=b'z' | 0xe9 => 0x102,
        0xb2 => 4,
        _ => 0,
    }
}

/// The texts `strtoxl` and `strtol` read, by index.
const TEXTS: &[&[u8]] = &[
    b"1F",
    b"0x1fz",
    b"  -42abc",
    b"\t+017",
    b"0X10",
    b"129",
    b"0",
    b"zZ",
    b"102",
    b"7fffffff",
    b"-80000000",
    b"80000000",
    b"-80000001",
    b"123456789012",
    b"",
    b" -x",
    b"0x",
    b"4294967295",
    b"4294967296",
    b"-1",
    b"0777",
    b"08",
    b"+",
    b"0xg",
    b"\xa0\x0b 7\xb2",
    b"9\xe9",
    b"-0x80000000",
    b"ffffffffff1",
    b"Zz9",
    b"-",
];
const TEXT_INDEXES: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29,
];

/// The text at an index.
fn text_at(i: u32) -> u32 {
    TEXTS_AT + 0x20 * i
}

/// [`with`] for `_LocaleUpdate`'s callers: `_getptd` finds [`PTD`] through the stand-ins
/// [`locales`] sets.
fn with_getptd(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        globals(e, case.word(case.0.len() - 1));
        f(e, case)
    }
}

/// How the locale is given: an object, a multibyte object, none with the thread's `_ownlocale` bit 1
/// clear (so it is set and cleared again), none with it set.
pub(super) const LOCALE_KINDS: &[u32] = &[0, 1, 2, 3];

/// The locales, the texts and the thread's locale; the locale argument for a kind.
pub(super) fn locales(e: &mut Engine, kind: u32) -> u32 {
    e.map(LOCALE, 0x1000);
    for (info, mb_cur_max) in [(INFO, 1), (MB_INFO, 2)] {
        e.mem.set_u32(info + 0xac, mb_cur_max);
        e.mem.set_u32(info + 0xc8, TABLE);
    }
    for c in 0..=255u8 {
        e.mem.set_u16(TABLE + 2 * u32::from(c), ctype(c));
    }
    for (object, info) in [
        (LOCALE_OBJECT, INFO),
        (MB_LOCALE_OBJECT, MB_INFO),
        (INITIAL_LOCALE, INFO),
    ] {
        e.mem.set_u32(object, info);
        e.mem.set_u32(object + 4, MBC);
    }
    for (i, text) in TEXTS.iter().enumerate() {
        let at = text_at(i as u32);
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
    }
    e.mem.set_u32(GLOBAL_LOCALE_INFO, INFO);
    e.mem.set_u32(GLOBAL_MBC_INFO, MBC);
    e.mem.set_u32(TLS_INDEX, 5);
    e.mem.set_u32(FLS_INDEX, 3);
    e.mem.set_u32(PTD + 0x68, MBC);
    e.mem.set_u32(PTD + 0x6c, INFO);
    e.mem.set_u32(PTD + 0x70, if kind == 3 { 7 } else { 5 });
    e.mem.set_u32(PTD + 8, 0x77);
    e.register(TLS_GET_VALUE, |_, _| ret(FLS_GET_VALUE));
    e.register(GET_LAST_ERROR, |_, _| ret(0));
    e.register(SET_LAST_ERROR, |_, _| ret(0));
    e.register(FLS_GET_VALUE, |_, _| ret(PTD));
    match kind {
        0 => LOCALE_OBJECT,
        1 => MB_LOCALE_OBJECT,
        _ => 0,
    }
}

// ---- The copies ----

/// Destinations for `strcat`, with a prefix of the given length already there: aligned and not.
const CAT_DESTINATIONS: &[u32] = &[OUT + 0x100, OUT + 0x101, OUT + 0x102, OUT + 0x103];
/// The prefix lengths: none, each alignment of its end, past a scan chunk.
const PREFIXES: &[u32] = &[0, 1, 2, 3, 4, 5, 7, 0x45];
/// Sources: the strings, and some of them from an odd byte on (each alignment of the source and of
/// its zero).
const SOURCES: &[u32] = &[
    PAGE + 0x10,
    PAGE,
    PAGE + 0x11,
    PAGE + 0x12,
    PAGE + 0x13,
    PAGE + 0x31,
    PAGE + 0x52,
    PAGE + 0x80,
    PAGE + 0x100,
    PAGE + 0x103,
    PAGE + 0xffb,
    PAGE + 0xffd,
];

#[test]
fn strcat() {
    Diff::new(entry!(0x00ec_6380, text::strcat(u32, u32) -> u32))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(CAT_DESTINATIONS),
            Input::Of(PREFIXES),
            Input::Of(SOURCES),
            Input::Of(&[0]),
        ])
        .max_cases(400)
        .setup(with(|e, case| {
            let destination = case.word(0);
            let prefix: Vec<u8> = (0..case.word(1)).map(|i| b'a' + (i % 26) as u8).collect();
            e.mem.write(destination, &prefix);
            e.mem.set_u8(destination + prefix.len() as u32, 0);
            vec![destination, case.word(2)]
        }))
        .run()
        .assert_same();
}

/// Where the overlapping `strcat`s lay out their strings, in the writable page.
const OVERLAP_AT: u32 = OUT + 0x200;

/// 0x80 nonzero bytes at [`OVERLAP_AT`] for the strings to go over: letters (kind 0), or 0x80s,
/// which make every dword the exe's steps read there flagged without a zero (kind 1).
fn overlap_filler(e: &Engine, kind: u32) {
    for at in OVERLAP_AT..OVERLAP_AT + 0x80 {
        let byte = if kind == 0 {
            b'k' + (at % 16) as u8
        } else {
            0x80
        };
        e.mem.set_u8(at, byte);
    }
}

/// `strcat` onto a string whose last 1, 2 or 3 bytes are the source (at each alignment), so the
/// destination's end is above the source inside it and the exe's dword steps read what they have
/// written. Each dword they read holds that many written bytes and then bytes from past the
/// string, which are nonzero up to one more zero: one of the dword's bytes 1 to 3 in the first,
/// second or third dword, so the steps end there, after dwords flagged without a zero for the 0x80
/// filler. The nonzero bytes after it show each zero the steps store.
#[test]
fn strcat_overlapping() {
    Diff::new(entry!(0x00ec_6380, text::strcat(u32, u32) -> u32))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
        ])
        .max_cases(240)
        .setup(with(|e, case| {
            let (shared, source) = (case.word(0), OVERLAP_AT + 0x10 + case.word(1));
            let (destination, end) = (source - 3, source + shared);
            overlap_filler(e, case.word(3));
            e.mem.write(destination, b"pqr");
            e.mem.write(source, &b"ABC"[..shared as usize]);
            e.mem.set_u8(end, 0);
            let (dword, byte) = (case.word(2) / 3, case.word(2) % 3);
            let first_read = ((source + 3) & !3) + shared;
            e.mem
                .set_u8(first_read + 4 * dword + byte % (4 - shared), 0);
            vec![destination, source]
        }))
        .run()
        .assert_same();
}

/// `strcat` onto a string that ends 1 to 3 bytes below the source (at each alignment), so the copy
/// overwrites the source from below, with nonzero bytes past both strings.
#[test]
fn strcat_overlapping_below() {
    Diff::new(entry!(0x00ec_6380, text::strcat(u32, u32) -> u32))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let destination = OVERLAP_AT + 0x10 + case.word(1);
            let source = destination + 2 + case.word(0);
            overlap_filler(e, case.word(2));
            e.mem.write(destination, b"pq\0");
            e.mem.write(source, b"ABCDEFGHIJ\0");
            vec![destination, source]
        }))
        .run()
        .assert_same();
}

/// Where `strncpy` writes: in the other page (aligned and not), or from the source plus or minus a
/// few bytes (codes 0x100 plus the distance above it, where the exe's steps are kept inside the copy,
/// and 0x200 less the distance below it; where that leaves the page, the other page).
const NCPY_DESTINATIONS: &[u32] = &[
    OUT + 0x100,
    OUT + 0x101,
    OUT + 0x102,
    OUT + 0x103,
    0x101,
    0x102,
    0x103,
    0x104,
    0x105,
    0x107,
    0x1ff,
    0x1fb,
];
/// Counts: none, short, around the dword steps, past a scan chunk.
const NCPY_COUNTS: &[u32] = &[5, 0, 1, 2, 3, 4, 6, 7, 8, 9, 0x10, 0x13, 0x41, 0x60];

#[test]
fn strncpy() {
    Diff::new(entry!(0x00ec_c7b0, text::strncpy(u32, u32, u32) -> u32))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(NCPY_DESTINATIONS),
            Input::Of(SOURCES),
            Input::Of(NCPY_COUNTS),
            Input::Of(&[0]),
        ])
        .max_cases(1200)
        .setup(with(|e, case| {
            for i in 0x100..0x200u32 {
                e.mem.set_u8(OUT + i, (i * 7 + 3) as u8);
            }
            let (code, source, count) = (case.word(0), case.word(1), case.word(2));
            let near = match code {
                c if c >= OUT => Some(c),
                c if c >= 0x1f0 => source.checked_sub(0x200 - c).filter(|d| *d >= PAGE),
                c => Some(source + (c - 0x100)),
            };
            let destination = near
                .filter(|d| code >= OUT || d + count <= PAGE + 0x1000)
                .unwrap_or(OUT + 0x180 + code % 4);
            vec![destination, source, count]
        }))
        .run()
        .assert_same();
}

// ---- The conversions ----

#[test]
fn strtoxl() {
    Diff::new(entry!(
        0x00ec_8ad9,
        text::strtoxl(u32, u32, u32, i32, u32) -> u32
    ))
    .family(&crt::CRT)
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(TEXT_INDEXES),
        Input::Of(&[10, 0, 16, 8, 2, 36]),
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
    ])
    .max_cases(800)
    .setup(with_getptd(|e, case| {
        let locale = locales(e, 0);
        let end = if case.word(2) == 1 { END } else { 0 };
        vec![
            locale,
            text_at(case.word(0)),
            end,
            case.word(1),
            case.word(3),
        ]
    }))
    .run()
    .assert_same();
}

/// `strtoxl` through each way of giving the locale, a bad base or text, and the flags a caller may
/// pass.
#[test]
fn strtoxl_locales_and_bad_arguments() {
    Diff::new(entry!(
        0x00ec_8ad9,
        text::strtoxl(u32, u32, u32, i32, u32) -> u32
    ))
    .family(&crt::CRT)
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(LOCALE_KINDS),
        Input::Of(&[2, 24, 10, 26, 0, 14, 18, 0xffff_ffff]),
        Input::Of(&[0, 10, 16, 1, 37, 0xffff_ffff, 0x8000_0000]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0]),
    ])
    .max_cases(500)
    .setup(with_getptd(|e, case| {
        let locale = locales(e, case.word(0));
        let text = match case.word(1) {
            0xffff_ffff => 0,
            i => text_at(i),
        };
        let end = if case.word(3) == 1 { END } else { 0 };
        vec![locale, text, end, case.word(2), case.word(4)]
    }))
    .run()
    .assert_same();
}

#[test]
fn strtol() {
    Diff::new(entry!(0x00ec_8d08, text::strtol(u32, u32, i32) -> i32))
        .family(&crt::CRT)
        .max_calls(MAX_CALLS)
        .inputs(&[
            Input::Of(TEXT_INDEXES),
            Input::Of(&[10, 0, 16, 7]),
            Input::Flag,
            Input::Of(&[0, 0x10]),
        ])
        .max_cases(400)
        .setup(with_getptd(|e, case| {
            locales(e, 2);
            let end = if case.word(2) == 1 { END } else { 0 };
            vec![text_at(case.word(0)), end, case.word(1)]
        }))
        .run()
        .assert_same();
}

/// `__gcvt_s`'s stand-in: its words logged; it fails (`EINVAL`) for no digits.
fn gcvt_s_stand_in(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xdbf6, *w);
    }
    ret(if a[4] == 0 { 0x16 } else { 0 })
}

/// `_gcvt` over `__gcvt_s`'s stand-in. `__gcvt_s` is the family's (batch core-009, tested over its
/// locale and conversions in `cvt`) and `_gcvt` reaches it with `typed_call!`; the family is not
/// named and the address goes by address, so the member is doubled on both sides.
#[test]
fn gcvt() {
    Diff::new(entry!(0x00ec_dd16, text::gcvt(f64, i32, u32) -> u32))
        .max_calls(MAX_CALLS)
        .goes_by_address(&[0x00ec_dbf6])
        .inputs(&[
            Input::F64,
            Input::Of(&[6, 1, 0, 17, 0xffff_ffff]),
            Input::Of(&[0]),
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            e.register(0x00ec_dbf6, gcvt_s_stand_in);
            let mut w = words(case.f64(0)).to_vec();
            w.extend([case.word(1), OUT + 0x100]);
            w
        }))
        .run()
        .assert_same();
}

// ---- ceil, _CIasin, __aulldvrm ----

/// `ceil`'s constants as the exe has them; the error reports it reaches run as they are.
fn ceil_world(e: &mut Engine) {
    e.mem.set_u64(0x010f_1ff0, 1.0f64.to_bits());
    e.mem.set_u64(0x010f_1ff8, 1.0f64.to_bits());
    e.mem.set_u64(0x010f_2000, 0x433);
    e.mem.set_u64(0x010f_2008, 0x433);
    e.mem.set_u64(0x010f_2010, 0);
    e.mem.set_u64(0x010f_2020, 0x7ff);
    e.mem.set_u64(0x010f_2030, (-0.0f64).to_bits());
    e.mem.set_u32(0x011c_278c, 0x1b3f);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
}

/// The error reports' stand-ins: each of the x87 body's logs its words and answers the double after
/// the code; `___libm_error_support`'s logs its code and where its second and third pointers lie
/// from its first, and rewrites the double through the third, so all three must be the one slot
/// `ceil` loads its answer from.
fn ceil_report_stand_ins(e: &mut Engine) {
    e.register(0x00ed_5837, |e, a| report_stand_in(e, 0x5837, a, 1));
    e.register(0x00ed_588c, |e, a| report_stand_in(e, 0x588c, a, 2));
    e.register(0x00ed_429f, |e, a| {
        log(e, 0x429f, a[3]);
        log(e, 0x429f, a[1].wrapping_sub(a[0]));
        log(e, 0x429f, a[2].wrapping_sub(a[0]));
        let v = e.mem.u64(a[2]) ^ 1;
        e.mem.set_u64(a[2], v);
        ret(0)
    });
}

/// An error report's stand-in: its words logged, and twice the double at word `at` answered.
fn report_stand_in(e: &mut Engine, tag: u32, a: &[u32], at: usize) -> Ret {
    for w in a {
        log(e, tag, *w);
    }
    Ret {
        st0: f64::from_bits(u64::from(a[at]) | u64::from(a[at + 1]) << 32) * 2.0,
        ..Ret::default()
    }
}

/// Doubles for `ceil`: each side of the exponents its SSE2 body tests, halves, and integers.
const CEIL_VALUES: &[u64] = &[
    0x3fef_ffff_ffff_ffff,
    0xbfef_ffff_ffff_ffff,
    0x4330_0000_0000_0000,
    0x432f_ffff_ffff_ffff,
    0xc330_0000_0000_0001,
    0xc32f_ffff_ffff_ffff,
    0x4004_0000_0000_0000,
    0xc004_0000_0000_0000,
    0x4008_0000_0000_0000,
    0x7ff4_0000_0000_0000,
    0xfff0_0000_0000_0001,
];

#[test]
fn ceil() {
    Diff::new(entry!(0x00ec_9e10, arith::ceil(f64) -> f64))
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .max_calls(MAX_CALLS)
        .sets_control_word()
        .control_words(&CONTROL_WORDS.iter().map(|&w| w as u16).collect::<Vec<_>>())
        .inputs(&[Input::F64, Input::Of(&[0, 4])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            ceil_world(e);
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

/// `ceil` at the edges of its SSE2 body's ranges and of the x87 body's classes.
#[test]
fn ceil_edges() {
    Diff::new(entry!(0x00ec_9e10, arith::ceil(f64) -> f64))
        .family(&crt::CRT)
        .family(&leaf::LEAVES)
        .max_calls(MAX_CALLS)
        .sets_control_word()
        .control_words(&[0x027f, 0x007f, 0x005f])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Of(&[0, 4]),
        ])
        .setup(with(|e, case| {
            ceil_world(e);
            let x = CEIL_VALUES[case.word(0) as usize];
            vec![x as u32, (x >> 32) as u32]
        }))
        .run()
        .assert_same();
}

/// The class `__sptype`'s stand-in answers (the word at [`OUT`]).
fn sptype_stand_in(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x5981, a[1]);
    ret(e.mem.u32(OUT))
}

/// `ceil`'s x87 body for an infinity or NaN, whatever class `__sptype` answers: the real one only
/// answers 1 to 3 for the quiet copy it is given, so the error report of operation 8 needs another.
/// The reports are stand-ins, so the family's natives go by address here.
#[test]
fn ceil_classes() {
    Diff::new(entry!(0x00ec_9e10, arith::ceil(f64) -> f64))
        .goes_by_address(&[
            0x00ee_23bc,
            0x00ed_5981,
            0x00ed_5837,
            0x00ed_588c,
            0x00ed_429f,
        ])
        .family(&leaf::LEAVES)
        .max_calls(MAX_CALLS)
        .sets_control_word()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff]),
            Input::Of(&[9, 10]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            ceil_world(e);
            ceil_report_stand_ins(e);
            e.register(0x00ed_5981, sptype_stand_in);
            e.mem.set_u32(OUT, case.word(0));
            let x = CEIL_VALUES[case.word(1) as usize];
            vec![x as u32, (x >> 32) as u32]
        }))
        .run()
        .assert_same();
}

/// With the SSE2 switch on, `_CIasin` goes to `asin_sse2_register` (a CRT native), whose
/// translation reaches `00ed773e` plainly.
#[test]
fn ci_asin() {
    Diff::new(entry!(0x00ec_9650, arith::ci_asin(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_773e])
        .inputs(&[Input::F64, Input::Of(&[0, 4, 1, 3])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            e.map(0x010f_3000, 0x2000);
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

#[test]
fn aulldvrm() {
    Diff::new((0x00ec_c4f0, arith::aulldvrm_entry as AbiFn))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0x1234_5678, 0, 1, 7, 0x8000_0000, 0xffff_ffff]),
            Input::Of(&[0xffff_ffff, 0, 1, 0x7fff_ffff, 0x8000_0000, 0x0001_0000]),
            Input::Of(&[7, 1, 3, 0xffff_ffff, 0x8000_0000, 0]),
            Input::Of(&[0, 1, 2, 0xffff_ffff, 0x8000_0000, 0x7fff_ffff]),
        ])
        .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0)
        .max_cases(500)
        .run()
        .assert_same();
}
