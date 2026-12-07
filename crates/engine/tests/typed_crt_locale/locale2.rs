//! `setlocale`'s machinery (`engine_typed::crt::locale2`) against its translations:
//! `__copytlocinfo_nolock`, `sync_legacy_variables_lk`, `_free_locale` and its two `__finally`
//! blocks, `__strcats`, `___lc_strtolc`, `___lc_lctostr`, `__setlocale_get_all`, `__expandlocale`,
//! `__setlocale_set_cat`, `__setlocale_nolock`, `___init_time` and `___init_numeric`.
//!
//! On [`super::locale3::mb_world`], the family going by address ([`super::ByAddress`]), with the
//! exe's category table (its names, and init callbacks standing in that log and fail as
//! [`CALLBACK_FAILS`] says), separators and texts where the exe has them. Standing in besides:
//! `___get_qualified_locale` (the language's first letter picks the locale, `x` failing; the code
//! page given or the locale's), `__get_lc_time` (filling the block, or failing), the
//! invalid-parameter report and `__invoke_watson`, each logging.

use super::locale3::{logs, mb_world, MALLOC_CRT_FAILS};
use super::*;
use engine_core::abi::Unread;
use engine_core::AbiFn;
use engine_typed::crt::locale2;

/// A page for the locale information under test, its counts, blocks and texts.
const L2: u32 = 0x050c_0000;
const INFO_L2: u32 = L2;
/// The count words the category records point at (two per category: name, wide name).
const COUNTS: u32 = L2 + 0x100;
/// Short texts `__strcats` appends.
const SHORT: u32 = L2 + 0x300;
/// The time block an information may hold (its count at +0xB4) and an `lconv` (0x30 bytes).
const TIME_BLOCK: u32 = L2 + 0x400;
const LCONV: u32 = L2 + 0x500;
/// A `_locale_t` pair `_free_locale` frees, and a multibyte information it may release.
const PAIR: u32 = L2 + 0x600;
const MBC_BLOCK: u32 = L2 + 0x800;
/// The types `___crtGetStringTypeA`'s stand-in gives 1..0x7F for 0x409 (its ANSI path), masked:
/// the C locale's when [`C_CTYPE_WORD`] points here.
const MATCH: u32 = L2 + 0xb00;
/// The test's texts ([`TEXTS`]), 0x100 bytes apart.
const TEXT_BASE: u32 = L2 + 0x2000;

/// The init callbacks' stand-ins (category n at `CALLBACK + 0x10 * n`) and the callbacks that fail
/// (bit n: category n).
const CALLBACK: u32 = 0x050f_0000;
const CALLBACK_FAILS: u32 = CFG + 0x320;
/// `__get_lc_time` fails when nonzero.
const LC_TIME_FAILS: u32 = CFG + 0x324;

/// The exe's category table, texts and globals.
const CATEGORY_TABLE: u32 = 0x010f_2100;
const LABELS: u32 = 0x010f_2300;
const C_NAME_STATIC: u32 = 0x011c_2318;
const INITIAL_INFO: u32 = 0x011c_2320;
const C_CTYPE_WORD: u32 = 0x011c_1cb0;
const C_LC_TIME: u32 = 0x011c_2a98;
const C_LCONV: u32 = 0x011c_19d4;

const TEXTS: [&[u8]; 24] = [
    b"English_United States.1252",
    b"C",
    b"Japanese",
    b".932",
    b"xx_Bad",
    b"English_Too_Many",
    b"",
    b"English_UUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUUU.1252,zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    b"LC_COLLATE=C;LC_CTYPE=English_United States.1252;LC_TIME=Japanese",
    b"LC_TIME=C;",
    b"LC_BAD=C;LC_NUMERIC=C",
    b"LC_CTYPE",
    b"LC_CTYPE=",
    b"LC_CTYPE=;LC_TIME=C",
    b"LC_X;=C",
    b"LC_COLLATE=Japanese;LC_MONETARY=xx",
    b".",
    b"English.1252",
    b"English,x",
    b"_US",
    b"Eng.lish",
    b"English_United_X",
    b"A_B.C_D",
    b"A_B.12345678901234567,x",
];

/// The address of text `i`.
const fn text(i: u32) -> u32 {
    TEXT_BASE + 0x100 * i
}

/// A text of 0x40 letters, and one of 0xF0 (past `__setlocale_get_all`'s room five times).
const LONG_LANGUAGE: u32 = TEXT_BASE + 0x1800;
const LONG_NAME: u32 = TEXT_BASE + 0x1900;

fn write_text(e: &Engine, at: u32, text: &[u8]) {
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// `___get_qualified_locale(names, LC_ID, names)`: a language starting with `x` fails; `E` is 0x409,
/// `J` 0x411, others 0x400 and the letter; the code page is the names' own or the locale's (932 for
/// 0x411, else 1252).
fn qualified_locale(e: &mut Engine, a: &[u32]) -> Ret {
    let (names, id) = (a[0], a[1]);
    let first = e.mem.u8(names);
    let _ = logs(e, 0x0ff8, &[u32::from(first)], 0);
    if first == b'x' {
        return ret(0);
    }
    let language: u16 = match first {
        b'E' => 0x409,
        b'J' => 0x411,
        c => 0x400 | u16::from(c),
    };
    let mut code_page = 0u16;
    let mut at = names + 0x80;
    while e.mem.u8(at).is_ascii_digit() {
        code_page = code_page
            .wrapping_mul(10)
            .wrapping_add(u16::from(e.mem.u8(at) - b'0'));
        at += 1;
    }
    if code_page == 0 {
        code_page = if language == 0x411 { 932 } else { 1252 };
    }
    e.mem.set_u16(id, language);
    e.mem.set_u16(id + 2, language);
    e.mem.set_u16(id + 4, code_page);
    ret(1)
}

/// An init callback (`category`, the locale information): logged, failing as [`CALLBACK_FAILS`]
/// says.
fn category_init(e: &mut Engine, category: u32, a: &[u32]) -> Ret {
    let fails = e.mem.u32(CALLBACK_FAILS) >> category & 1;
    logs(e, 0x0ca1, &[category, a[0]], fails)
}

/// The world for this file: [`mb_world`], the page [`L2`], the exe's texts and table, the
/// stand-ins.
fn l2_world(e: &mut Engine, scenario: u32) {
    mb_world(e, scenario, 0);
    e.map(L2, 0x4000);
    for page in [0x010f_2000, 0x0106_3000, 0x0104_4000] {
        e.map(page, 0x1000);
    }
    let texts: [(u32, &[u8]); 12] = [
        (0x010f_21c8, b"_.,"),
        (0x010f_21cc, b"=;"),
        (0x0106_3d7c, b";"),
        (0x0106_3ec8, b"="),
        (0x0106_3a04, b"_"),
        (0x0104_4c28, b"."),
        (0x0106_3d10, b"C"),
        (0x0101_1584, b""),
        (C_NAME_STATIC, b"C"),
        (SHORT, b"xy"),
        (SHORT + 0x10, b"123"),
        (SHORT + 0x20, b"!"),
    ];
    for (at, text) in texts {
        write_text(e, at, text);
    }
    for c in 1..0x80u32 {
        e.mem.set_u8(0x010f_2147 + c, c as u8);
    }
    let labels: [&[u8]; 6] = [
        b"LC_ALL",
        b"LC_COLLATE",
        b"LC_CTYPE",
        b"LC_MONETARY",
        b"LC_NUMERIC",
        b"LC_TIME",
    ];
    for (c, label) in (0u32..).zip(labels) {
        write_text(e, LABELS + 0x10 * c, label);
        e.mem.set_u32(CATEGORY_TABLE + 0xc * c, LABELS + 0x10 * c);
        e.mem
            .set_u32(CATEGORY_TABLE + 0xc * c + 8, CALLBACK + 0x10 * c);
    }
    for (i, bytes) in (0u32..).zip(TEXTS) {
        write_text(e, text(i), bytes);
    }
    write_text(e, LONG_LANGUAGE, &[b'L'; 0x40]);
    write_text(e, LONG_NAME, &[b'N'; 0xf0]);
    for c in 1..0x80u32 {
        let kind = ((c * 3) ^ 0x409 ^ (1 << 12)) & 0x1ff;
        e.mem.set_u16(MATCH + 2 * (c - 1), kind as u16);
    }
    e.mem.set_u32(C_CTYPE_WORD, C_TABLE + 2);
    e.register(0x00ee_0ff8, qualified_locale);
    e.register(0x00ed_feae, |e, a| {
        let fails = u32::from(e.mem.u32(LC_TIME_FAILS) != 0);
        for i in 0..0x2du32 {
            e.mem.set_u32(a[1] + 4 * i, 0x0700_0000 + i);
        }
        logs(e, 0xfeae, &a[..1], fails)
    });
    e.register(0x00ec_7c30, |e, a| logs(e, 0x7c30, &a[..1], 0));
    e.register(0x00ec_7c56, |e, _| logs(e, 0x7c56, &[], 0));
    e.register(CALLBACK, |e, a| category_init(e, 0, a));
    e.register(CALLBACK + 0x10, |e, a| category_init(e, 1, a));
    e.register(CALLBACK + 0x20, |e, a| category_init(e, 2, a));
    e.register(CALLBACK + 0x30, |e, a| category_init(e, 3, a));
    e.register(CALLBACK + 0x40, |e, a| category_init(e, 4, a));
    e.register(CALLBACK + 0x50, |e, a| category_init(e, 5, a));
}

/// The text an input picks: [`TEXTS`]' index, or none for `u32::MAX`.
fn pick(i: u32) -> u32 {
    if i == u32::MAX {
        0
    } else {
        text(i)
    }
}

/// [`INFO_L2`] filled: code pages 1252, handles, `LC_ID`s, a time block and an `lconv`, and the
/// category names: all the static `"C"` (`names` 0), all text 0 (1), text 0 for `LC_CTYPE` only
/// (2), the long name for `LC_TIME` (3). Each record's counts start at `count`.
fn fill_info(e: &Engine, names: u32, count: u32) {
    e.mem.set_u32(INFO_L2, 1);
    e.mem.set_u32(INFO_L2 + 4, 1252);
    e.mem.set_u32(INFO_L2 + 8, 1252);
    for c in 0..6u32 {
        e.mem.set_u32(INFO_L2 + 0xc + 4 * c, 0x400 + c);
        e.mem.set_u16(INFO_L2 + 0x24 + 6 * c, 0x409);
        e.mem.set_u16(INFO_L2 + 0x26 + 6 * c, 0x409);
        e.mem.set_u16(INFO_L2 + 0x28 + 6 * c, 1252);
        let record = INFO_L2 + 0x48 + 0x10 * c;
        let name = match (names, c) {
            (1, _) | (2, 2) => text(0),
            (3, 5) => LONG_NAME,
            _ => C_NAME_STATIC,
        };
        e.mem.set_u32(record, name);
        e.mem.set_u32(record + 4, COUNTS + 0x80 + 0x10 * c);
        e.mem.set_u32(record + 8, COUNTS + 8 * c);
        e.mem.set_u32(record + 0xc, COUNTS + 8 * c + 4);
        e.mem.set_u32(COUNTS + 8 * c, count);
        e.mem.set_u32(COUNTS + 8 * c + 4, count);
    }
    for (offset, word) in [
        (0xa8, 1),
        (0xac, 0x0123_4567),
        (0xb0, 0),
        (0xb4, 0),
        (0xb8, 0),
        (0xbc, LCONV),
        (0xc0, 0),
        (0xc4, 0),
        (0xc8, C_TABLE),
        (0xcc, 0),
        (0xd0, 0),
        (0xd4, TIME_BLOCK),
    ] {
        e.mem.set_u32(INFO_L2 + offset, word);
    }
    e.mem.set_u32(TIME_BLOCK + 0xb4, count);
    for i in 0..0xcu32 {
        e.mem.set_u32(LCONV + 4 * i, 0x0600_0000 + i);
    }
}

/// The copy between [`INFO_L2`] and a second filled information at `OUT + 0x600` (its own count
/// and code page 932), either way, to itself, and from or to null. Both are real informations: the
/// copy's `__addlocaleref` reads the `lc_time` block without a null check.
#[test]
fn locale2_copytlocinfo_nolock() {
    Diff::new(entry!(0x00ec_f6de, locale2::copytlocinfo_nolock(u32, u32)))
        .by_address()
        .inputs(&[
            Input::Of(&[OUT + 0x600, 0, INFO_L2]),
            Input::Of(&[INFO_L2, 0, OUT + 0x600]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            l2_world(e, 0);
            fill_info(e, case.word(2), 1);
            let second = OUT + 0x600;
            for i in 0..0x36u32 {
                let word = e.mem.u32(INFO_L2 + 4 * i);
                e.mem.set_u32(second + 4 * i, word);
            }
            e.mem.set_u32(second, 5);
            e.mem.set_u32(second + 4, 932);
            e.mem.set_u32(second + 8, 932);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn locale2_sync_legacy_variables_lk() {
    Diff::new(entry!(0x00ec_f7b8, locale2::sync_legacy_variables_lk()))
        .by_address()
        .inputs(&[Input::Of(&[INFO_L2, INFO, INFO2])])
        .setup(|e, case| {
            l2_world(e, 0);
            fill_info(e, 1, 1);
            e.mem.set_u32(GLOBAL_LOCALE_INFO, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// `_free_locale`: none; the multibyte information none, released or freed (the initial one
/// kept); the locale information none, released, freed or the initial one.
#[test]
fn locale2_free_locale() {
    Diff::new(entry!(0x00ec_f80b, locale2::free_locale(u32)))
        .by_address()
        .inputs(&[
            Input::Of(&[PAIR, 0]),
            Input::Of(&[MBC_BLOCK, 0, INITIAL_MBC_INFO]),
            Input::Of(&[1, 2]),
            Input::Of(&[INFO_L2, 0, INITIAL_INFO]),
            Input::Of(&[1, 2]),
        ])
        .setup(|e, case| {
            l2_world(e, 0);
            fill_info(e, 1, case.word(4));
            e.mem.set_u32(INFO_L2, case.word(4));
            e.mem.set_u32(INITIAL_INFO, case.word(4));
            e.mem.set_u32(INITIAL_INFO + 0xd4, C_LC_TIME);
            for at in [MBC_BLOCK, INITIAL_MBC_INFO] {
                e.mem.set_u32(at, case.word(2));
            }
            e.mem.set_u32(PAIR, case.word(3));
            e.mem.set_u32(PAIR + 4, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn locale2_free_locale_finally_mbc() {
    Diff::new(entry!(0x00ec_f8b8, locale2::free_locale_finally_mbc()))
        .by_address()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            l2_world(e, 0);
            e.mem.set_u32(CFG + 0x120, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn locale2_free_locale_finally_info() {
    Diff::new(entry!(0x00ec_f8c4, locale2::free_locale_finally_info()))
        .by_address()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            l2_world(e, 0);
            e.mem.set_u32(CFG + 0x100, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// `__strcats` with two, three, one and no texts (a count of 0 or below), into room, too little and
/// none.
#[test]
fn locale2_strcats() {
    Diff::new((0x00ec_f8cd, locale2::strcats_entry as AbiFn))
        .by_address()
        .inputs(&[
            Input::Of(&[0x40, 6, 0]),
            Input::Of(&[2, 3, 1, 0, u32::MAX]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            l2_world(e, 0);
            let start: &[u8] = if case.word(2) == 0 { b"" } else { b"ab" };
            write_text(e, OUT + 0x400, start);
            vec![
                OUT + 0x400,
                case.word(0),
                case.word(1),
                SHORT,
                SHORT + 0x10,
                SHORT + 0x20,
            ]
        })
        .run()
        .assert_same();
}

/// `___lc_strtolc` over empty text, a code page alone (and a bare `.`), each piece's length and
/// end rules broken and kept, and a `,` ending early.
#[test]
fn locale2_lc_strtolc() {
    Diff::new(entry!(0x00ec_f90d, locale2::lc_strtolc(u32, u32) -> i32))
        .by_address()
        .inputs(&[Input::Of(&[
            0,
            6,
            3,
            16,
            17,
            18,
            19,
            20,
            21,
            22,
            23,
            5,
            7,
            2,
            u32::MAX - 1,
        ])])
        .setup(|e, case| {
            l2_world(e, 0);
            for i in 0..0x90 {
                e.mem.set_u8(OUT + 0x400 + i, 0x55);
            }
            let at = if case.word(0) == u32::MAX - 1 {
                LONG_LANGUAGE
            } else {
                text(case.word(0))
            };
            vec![OUT + 0x400, at]
        })
        .run()
        .assert_same();
}

/// `___lc_lctostr` with and without a language, a country and a code page, into room, too little
/// and none.
#[test]
fn locale2_lc_lctostr() {
    Diff::new(entry!(0x00ec_fa36, locale2::lc_lctostr(u32, u32, u32)))
        .by_address()
        .inputs(&[
            Input::Of(&[0x83, 8, 3, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            l2_world(e, 0);
            let names = OUT + 0x400;
            for i in 0..0x90 {
                e.mem.set_u8(names + i, 0);
            }
            if case.word(1) != 0 {
                write_text(e, names, b"English");
            }
            if case.word(2) != 0 {
                write_text(e, names + 0x40, b"United States");
            }
            if case.word(3) != 0 {
                write_text(e, names + 0x80, b"1252");
            }
            vec![OUT + 0x600, case.word(0), names]
        })
        .run()
        .assert_same();
}

/// `__setlocale_get_all`: the names all agreeing or not, one too long for the room, the old
/// `LC_ALL` counts at 1, 2 or none, and the block not allocated.
#[test]
fn locale2_setlocale_get_all() {
    Diff::new(entry!(0x00ec_faa3, locale2::setlocale_get_all(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 2, 0]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            l2_world(e, 0);
            fill_info(e, case.word(0), case.word(1).max(1));
            e.mem.set_u32(INFO_L2 + 0x48, text(0));
            if case.word(1) == 0 {
                e.mem.set_u32(INFO_L2 + 0x50, 0);
                e.mem.set_u32(INFO_L2 + 0x54, 0);
            }
            e.mem.set_u32(MALLOC_CRT_FAILS, case.word(2));
            vec![INFO_L2]
        })
        .run()
        .assert_same();
}

/// The thread's `__expandlocale` cache: empty, holding text 0 (its text and expansion) or holding
/// `"Japanese"` as an expansion only.
fn expand_cache(e: &Engine, state: u32) {
    let cache = PTD + 0x9c;
    match state {
        1 => {
            write_text(e, cache + 0x2c, TEXTS[0]);
            write_text(e, cache + 0xaf, TEXTS[0]);
            e.mem.set_u16(cache + 0x20, 0x409);
            e.mem.set_u16(cache + 0x22, 0x409);
            e.mem.set_u16(cache + 0x24, 1252);
            e.mem.set_u32(cache + 0x28, 1252);
        }
        2 => {
            write_text(e, cache + 0xaf, TEXTS[2]);
            e.mem.set_u16(cache + 0x20, 0x411);
            e.mem.set_u32(cache + 0x28, 932);
        }
        _ => {}
    }
}

/// `__expandlocale`: no text, target or size; `"C"`; texts cached by expansion or text, split and
/// qualified (either failing), empty or too long to remember; outs or none; a target too small;
/// with the sixth word its callers push or without it.
#[test]
fn locale2_expandlocale() {
    Diff::new(entry!(
        0x00ec_fc20,
        locale2::expandlocale(u32, u32, u32, u32, u32, Unread) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, u32::MAX]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[6, 5]),
    ])
    .setup(|e, case| {
        l2_world(e, 0);
        expand_cache(e, case.word(3));
        for i in 0..8 {
            e.mem.set_u8(OUT + 0x700 + i, 0x77);
        }
        let (target, size) = [
            (OUT + 0x600, 0x83),
            (OUT + 0x600, 4),
            (0, 0x83),
            (OUT + 0x600, 0),
        ][case.word(1) as usize];
        let (id, code_page) = if case.word(2) != 0 {
            (OUT + 0x700, OUT + 0x710)
        } else {
            (0, 0)
        };
        let words = [pick(case.word(0)), target, size, id, code_page, 0x1234];
        words[..case.word(4) as usize].to_vec()
    })
    .run()
    .assert_same();
}

/// The thread's `LC_CTYPE` code-page cache: empty, 1252 second, 1252 first, five others.
fn ctype_cache(e: &Engine, state: u32) {
    let pairs: [(u32, u32); 5] = match state {
        1 => [(932, 0), (1252, 1), (437, 0), (0, 0), (0, 0)],
        2 => [(1252, 0), (932, 1), (0, 0), (0, 0), (0, 0)],
        3 => [(1, 0), (2, 1), (3, 0), (4, 1), (5, 0)],
        _ => [(0, 0); 5],
    };
    for (i, (page, flag)) in (0u32..).zip(pairs) {
        e.mem.set_u32(PTD + 0x1d0 + 8 * i, page);
        e.mem.set_u32(PTD + 0x1d4 + 8 * i, flag);
    }
}

/// `__setlocale_set_cat` for each category: the text failing to expand, the name unchanged, the
/// block not allocated, the callback failing; the old name the static `"C"` or counted (freed at
/// 0); `LC_CTYPE`'s cache hit at the front, further on or missed, the types the C locale's or not
/// or not to be had.
#[test]
fn locale2_setlocale_set_cat() {
    Diff::new(entry!(
        0x00ec_fe51,
        locale2::setlocale_set_cat(u32, u32, u32) -> u32
    ))
    .by_address()
    .max_calls(40_000)
    .inputs(&[
        Input::Of(&[0, 1, 2, 4, 5, 3]),
        Input::Of(&[2, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
        Input::Of(&[0, 0x3e]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[MATCH, C_TABLE + 2]),
        Input::Of(&[2, 1, 2 | STA_FAIL]),
    ])
    .setup(|e, case| {
        l2_world(e, case.word(8));
        fill_info(e, case.word(2), case.word(3));
        e.mem.set_u32(CALLBACK_FAILS, case.word(4));
        e.mem.set_u32(MALLOC_CRT_FAILS, case.word(5));
        ctype_cache(e, case.word(6));
        e.mem.set_u32(C_CTYPE_WORD, case.word(7));
        vec![INFO_L2, text(case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `__setlocale_nolock`: one category set or asked, all asked, a text for all (each category set,
/// unchanged or failing), `"LC_..."` texts (known and unknown names, empty values, a missing
/// separator, a `;` first) and a text that fails to expand.
#[test]
fn locale2_setlocale_nolock() {
    Diff::new(entry!(
        0x00ed_0153,
        locale2::setlocale_nolock(u32, u32, u32) -> u32
    ))
    .by_address()
    .max_calls(40_000)
    .inputs(&[
        Input::Of(&[0, 1, 8, 9, 10, 11, 12, 13, 14, 15, 4, 2, u32::MAX]),
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x3e, 0x04]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        l2_world(e, 2);
        fill_info(e, case.word(2), 1);
        e.mem.set_u32(CALLBACK_FAILS, case.word(3));
        e.mem.set_u32(MALLOC_CRT_FAILS, case.word(4));
        expand_cache(e, case.word(5));
        vec![INFO_L2, pick(case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `___init_time`: with a `LC_TIME` handle (the block not allocated, not filled, filled) or
/// without; the old block the C locale's or counted.
#[test]
fn locale2_init_time() {
    Diff::new(entry!(0x00ee_045e, locale2::init_time(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0x409, 0]),
            Input::Of(&[TIME_BLOCK, C_LC_TIME]),
            Input::Of(&[0, CALLOC_FAIL]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            l2_world(e, case.word(2));
            fill_info(e, 1, 2);
            e.mem.set_u32(INFO_L2 + 0x20, case.word(0));
            e.mem.set_u32(INFO_L2 + 0xd4, case.word(1));
            e.mem.set_u32(LC_TIME_FAILS, case.word(3));
            vec![INFO_L2]
        })
        .run()
        .assert_same();
}

/// `___init_numeric`: no handles (the C `lconv`), a monetary handle only, a numeric one (its
/// fields read, a grouping with a letter, the read failing); the copy or either count not
/// allocated; the old counts none, released or freed at 0.
#[test]
fn locale2_init_numeric() {
    Diff::new(entry!(0x00ee_051c, locale2::init_numeric(u32) -> u32))
        .by_address()
        .max_calls(40_000)
        .inputs(&[
            Input::Of(&[0x409, 0]),
            Input::Of(&[0x409, 0]),
            Input::Of(&[0x409, 0x411, 0xbad]),
            Input::Of(&[0, CALLOC_FAIL]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            l2_world(e, case.word(3));
            fill_info(e, 1, 1);
            e.mem.set_u32(INFO_L2 + 0x18, case.word(0));
            e.mem.set_u32(INFO_L2 + 0x1c, case.word(1));
            e.mem.set_u16(INFO_L2 + 0x3e, case.word(2) as u16);
            e.mem.set_u32(MALLOC_CRT_FAILS, case.word(4));
            let numeric = if case.word(5) != 0 { COUNTS + 0x40 } else { 0 };
            e.mem.set_u32(COUNTS + 0x40, 1);
            e.mem.set_u32(INFO_L2 + 0xb4, numeric);
            let count = if case.word(6) != 0 { COUNTS + 0x44 } else { 0 };
            e.mem.set_u32(COUNTS + 0x44, case.word(6));
            e.mem.set_u32(INFO_L2 + 0xb0, count);
            for i in 0..0xcu32 {
                e.mem.set_u32(C_LCONV + 4 * i, 0x0500_0000 + i);
            }
            vec![INFO_L2]
        })
        .run()
        .assert_same();
}
