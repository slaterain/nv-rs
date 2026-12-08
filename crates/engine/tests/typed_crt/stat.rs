//! The locale's case and multibyte routines, `_stat64i32` with what it calls, `atol` and `atof`,
//! `strcpy_s`, `strnlen`, `strtok` and the lower-casing behind `_strlwr_s`
//! (`engine_typed::crt::{stat, str2, string_b}`), each against its translation.
//!
//! The locales sit in a page of their own ([`L`]) with the texts in the next, whose next page is
//! unmapped: a single-byte locale info and a two-byte one (Shift-JIS-like lead bytes, `mb_cur_max`
//! 2), one with an `LC_CTYPE` handle, their multibyte infos, and the objects that hold them. A case
//! gives one of the objects, or none with the thread's locale (multibyte, or single-byte with the
//! thread's `_ownlocale` bit 1 already set). What stands in, each logging its words:
//! `__crtLCMapStringA_stat` (an ASCII case map, failing or answering more than it wrote as the case
//! says), `_mbsicmp`, `_atof_l`, `__fullpath_helper`, `__loctotime64_t`, `__calloc_crt`, `malloc`
//! (a block of the size asked for), `free` and the kernel's functions. `__crtLCMapStringA_stat`
//! ([`map_stand_in`]), `_atof_l`, `__fullpath_helper` and `__loctotime64_t` are the family's, so
//! the tests that stand them in go by address.

use super::*;
use engine_typed::crt::{stat, str2, string_b};

/// The locales' page and the texts' page after it.
const L: u32 = 0x050c_0000;
const INFO: u32 = L;
const INFO_MB: u32 = L + 0x100;
const INFO_LC: u32 = L + 0x200;
const MBC: u32 = L + 0x300;
const MBC_MB: u32 = L + 0x600;
const CTYPE: u32 = L + 0x900;
const CTYPE_MB: u32 = L + 0xb00;
const LOWER: u32 = L + 0xd00;
const UPPER: u32 = L + 0xe00;
/// The locale objects: single-byte, two-byte, single-byte with an `LC_CTYPE` handle.
const OBJECT: u32 = L + 0xf00;
const OBJECT_MB: u32 = L + 0xf08;
const OBJECT_LC: u32 = L + 0xf10;
/// The stand-ins' control words: the case map's mode, `__calloc_crt`'s, the current directory's,
/// the find's, the time conversion that fails, the full path's, the drive type, a call count.
const MAP_MODE: u32 = L + 0xf40;
const CALLOC_MODE: u32 = L + 0xf44;
const DIRECTORY_MODE: u32 = L + 0xf48;
const FIND_MODE: u32 = L + 0xf4c;
const TIME_FAILS: u32 = L + 0xf50;
const FULL_MODE: u32 = L + 0xf54;
const DRIVE_TYPE: u32 = L + 0xf58;
const TIME_CALLS: u32 = L + 0xf5c;
/// The texts, one per 0x40 bytes; the last ends on the page's last byte.
const TEXTS_AT: u32 = L + 0x1000;
const TEXTS: &[&[u8]] = &[
    b"",
    b"Hello.World",
    b"\x81\x41bc\x82\xa0.EXE",
    b"a\x81",
    b"path\\to\\file.Bat",
    b"x,y;;z",
    b"\x81\x2e\x2e",
    b"C:\\x\\run.com",
    b"\\\\srv\\share",
    b"MiXeD \xc4\xe4 Text",
];

/// `__crtLCMapStringA_stat`, `_mbsicmp`, `_atof_l`, `__fullpath_helper`, `__loctotime64_t`,
/// `__calloc_crt`, and `free` and `malloc` (overridable).
const LC_MAP_STAT: u32 = 0x00ed_04de;
const MBSICMP: u32 = 0x00ec_858a;
const ATOF_L: u32 = 0x00ec_a4c8;
const FULLPATH_HELPER: u32 = 0x00ec_91dc;
const LOCTOTIME64: u32 = 0x00ed_7242;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const FREE: u32 = 0x00ec_d291;
const MALLOC: u32 = 0x00ec_d1c7;

/// The address of text `i`; the last one ends on the page's last byte.
fn text(i: u32) -> u32 {
    if i == 0xff {
        TEXTS_AT + 0x1000 - 4
    } else {
        TEXTS_AT + 0x40 * i
    }
}

/// Every text and the one at the page's end.
const TEXT_INDEXES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xff];

/// How the locale is given: the single-byte object, the two-byte one, the one with an `LC_CTYPE`
/// handle, none with the thread's (two-byte) locale and `_ownlocale` bit 1 clear, none with the
/// thread's single-byte locale and the bit set.
const KINDS: &[u32] = &[0, 1, 2, 3, 4];

/// The ctype entry of `c` in the single-byte table: ASCII and Latin-1 letters, digits, blanks.
fn ctype(c: u32) -> u16 {
    if c.wrapping_sub(0x41) <= 0x19 || ((0xc0..=0xde).contains(&c) && c != 0xd7) {
        0x101
    } else if c.wrapping_sub(0x61) <= 0x19 || ((0xe0..=0xfe).contains(&c) && c != 0xf7) {
        0x102
    } else if (0x30..=0x39).contains(&c) {
        0x84
    } else if c == 0x20 || (9..=0xd).contains(&c) {
        0x48
    } else {
        0
    }
}

/// Whether `c` is a lead byte of the two-byte locale.
fn lead(c: u32) -> bool {
    (0x81..=0x9f).contains(&c) || (0xe0..=0xfc).contains(&c)
}

/// [`world`], the thread's locale ([`c_locale`]), the locales, the texts, the exe's texts and the
/// stand-ins; the locale word for `kind` ([`KINDS`]).
fn locales(e: &mut Engine, kind: u32) -> u32 {
    world(e);
    c_locale(e);
    e.map(L, 0x2000);
    e.map(0x010f_3000, 0x1000);
    for (info, table, handle, most, page) in [
        (INFO, CTYPE, 0, 1, 0x4e4),
        (INFO_MB, CTYPE_MB, 0x411, 2, 0x3a4),
        (INFO_LC, CTYPE, 0x409, 1, 0x4e4),
    ] {
        e.mem.set_u32(info + 4, page);
        e.mem.set_u32(info + 0x14, handle);
        e.mem.set_u32(info + 0xac, most);
        e.mem.set_u32(info + 0xc8, table);
        e.mem.set_u32(info + 0xcc, LOWER);
        e.mem.set_u32(info + 0xd0, UPPER);
    }
    for (mbc, multibyte, page, name) in [(MBC, 0, 0x4e4, 0x409), (MBC_MB, 1, 0x3a4, 0x411)] {
        e.mem.set_u32(mbc + 4, page);
        e.mem.set_u32(mbc + 8, multibyte);
        e.mem.set_u32(mbc + 0xc, name);
    }
    for c in 0..=0xffu32 {
        let kind = ctype(c);
        let upper = kind == 0x101;
        let lower = kind == 0x102;
        e.mem.set_u16(CTYPE + 2 * c, kind);
        let ascii = if c < 0x80 { kind } else { 0 };
        e.mem
            .set_u16(CTYPE_MB + 2 * c, ascii | if lead(c) { 0x8000 } else { 0 });
        e.mem
            .set_u8(LOWER + c, (if upper { c + 0x20 } else { c }) as u8);
        e.mem
            .set_u8(UPPER + c, (if lower { c - 0x20 } else { c }) as u8);
        let case = if upper { 0x10 } else { 0 };
        e.mem.set_u8(MBC + 0x1d + c, case);
        e.mem
            .set_u8(MBC + 0x11d + c, (if upper { c + 0x20 } else { c }) as u8);
        let ascii_case = if upper && c < 0x80 { 0x10 } else { 0 };
        e.mem
            .set_u8(MBC_MB + 0x1d + c, ascii_case | if lead(c) { 4 } else { 0 });
        e.mem.set_u8(
            MBC_MB + 0x11d + c,
            (if ascii_case != 0 { c + 0x20 } else { c }) as u8,
        );
    }
    for (object, info, mbc) in [
        (OBJECT, INFO, MBC),
        (OBJECT_MB, INFO_MB, MBC_MB),
        (OBJECT_LC, INFO_LC, MBC),
    ] {
        e.mem.set_u32(object, info);
        e.mem.set_u32(object + 4, mbc);
    }
    for (i, t) in (0u32..).zip(TEXTS) {
        e.mem.write(text(i), t);
        e.mem.set_u8(text(i) + t.len() as u32, 0);
    }
    e.mem.write(text(0xff), b"EN\x81\0");
    for (at, t) in [
        (0x010f_1fe8, &b"?*\0"[..]),
        (0x010f_1fe4, b"./\\\0"),
        (0x010f_3428, b".exe\0"),
        (0x010f_3420, b".cmd\0"),
        (0x010f_3418, b".bat\0"),
        (0x010f_3410, b".com\0"),
    ] {
        e.mem.write(at, t);
    }
    let (info, mbc) = if kind == 3 {
        (INFO_MB, MBC_MB)
    } else {
        (INFO, MBC)
    };
    e.mem.set_u32(PTD + 0x68, mbc);
    e.mem.set_u32(PTD + 0x6c, info);
    e.mem.set_u32(PTD + 0x70, if kind == 4 { 2 } else { 0 });
    e.mem.set_u32(0x011c_2218, mbc);
    e.mem.set_u32(0x011c_23f8, info);
    e.mem.set_u32(MAP_MODE, 1);
    stand_ins(e);
    match kind {
        0 => OBJECT,
        1 => OBJECT_MB,
        2 => OBJECT_LC,
        _ => 0,
    }
}

/// The stand-ins every case has.
fn stand_ins(e: &mut Engine) {
    // `_mbsicmp`: 0 when the two texts are the same but for ASCII case, else 1.
    e.register(MBSICMP, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        log(e, 0x858a, first.len() as u32);
        ret(u32::from(!first.eq_ignore_ascii_case(&second)))
    });
    // `__calloc_crt`: a block, or none when the case says so.
    e.register(CALLOC_CRT, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d24, a[1]);
        if e.mem.u32(CALLOC_MODE) != 0 {
            return ret(0);
        }
        let block = e.mem.alloc(a[0].wrapping_mul(a[1]).max(4));
        ret(block)
    });
    // `malloc`: a block of the size asked for.
    e.register(MALLOC, |e, a| {
        log(e, 0xd1c7, a[0]);
        ret(e.mem.alloc(a[0]))
    });
    e.register(FREE, |e, _| {
        log(e, 0xd291, 0);
        ret(0)
    });
}

/// `__crtLCMapStringA_stat`: the source (to its zero for a length of -1) with ASCII letters
/// lowered (0x100) or raised (0x200). Mode 0 fails; with no target it answers the size, which
/// mode 2 makes 0x10 more and mode 3 0x500 more; with one it writes what fits and answers that.
/// It is the family's, so the tests that reach it stand it in and go by address.
fn map_stand_in(e: &mut Engine) {
    e.register(LC_MAP_STAT, |e, a| {
        for w in [a[1], a[2], a[4], a[6], a[7], a[8]] {
            log(e, 0x04de, w);
        }
        let mode = e.mem.u32(MAP_MODE);
        if mode == 0 {
            return ret(0);
        }
        let mut bytes: Vec<u8> = if a[4] == u32::MAX {
            let mut t = e.mem.cstr(a[3]);
            t.push(0);
            t
        } else {
            (0..a[4].min(0x40)).map(|i| e.mem.u8(a[3] + i)).collect()
        };
        for b in &mut bytes {
            if a[2] == 0x100 && b.is_ascii_uppercase() {
                *b += 0x20;
            } else if a[2] == 0x200 && b.is_ascii_lowercase() {
                *b -= 0x20;
            }
        }
        let length = bytes.len() as u32;
        if a[5] == 0 {
            return ret(match mode {
                2 => length + 0x10,
                3 => length + 0x500,
                _ => length,
            });
        }
        let n = length.min(a[6]);
        e.mem.write(a[5], &bytes[..n as usize]);
        ret(n)
    });
}

/// The case map's mode: as it is, failing, answering 0x10 more, answering 0x500 more.
const MAP_MODES: &[u32] = &[1, 0, 2, 3];

/// Characters: ASCII and Latin-1 letters of both cases, a digit, two-byte ones with a lead byte and
/// without, and words beyond.
const CHARACTERS: &[u32] = &[
    0x41,
    0x5a,
    0x61,
    0x7a,
    0x31,
    0xc4,
    0xe4,
    0xff,
    0x100,
    0x8141,
    0x8261,
    0x4161,
    0xe0a1,
    0xffff_ff41,
];

#[test]
fn tolower_l() {
    Diff::new(entry!(0x00ec_6695, stat::tolower_l(u32, u32) -> u32))
        .by_address()
        .max_cases(300)
        .inputs(&[
            Input::Of(CHARACTERS),
            Input::Of(KINDS),
            Input::Of(&[1, 0, 2]),
        ])
        .setup(|e, case| {
            let locale = locales(e, case.word(1));
            map_stand_in(e);
            e.mem.set_u32(MAP_MODE, case.word(2));
            vec![case.word(0), locale]
        })
        .run()
        .assert_same();
}

#[test]
fn toupper_l() {
    Diff::new(entry!(0x00ec_a6de, str2::toupper_l(u32, u32) -> u32))
        .by_address()
        .max_cases(300)
        .inputs(&[
            Input::Of(CHARACTERS),
            Input::Of(KINDS),
            Input::Of(&[1, 0, 2]),
        ])
        .setup(|e, case| {
            let locale = locales(e, case.word(1));
            map_stand_in(e);
            e.mem.set_u32(MAP_MODE, case.word(2));
            vec![case.word(0), locale]
        })
        .run()
        .assert_same();
}

/// Texts and a null, compared in each locale (the one with a handle lowers through `__tolower_l`).
#[test]
fn stricmp_l() {
    Diff::new(entry!(
        0x00ec_680f,
        stat::stricmp_l(Ptr, Ptr, u32) -> i32
    ))
    .by_address()
    .max_cases(400)
    .inputs(&[
        Input::Of(&[1, 9, 4, 0, 0xff, 0x100]),
        Input::Of(&[1, 9, 2, 0, 0x100]),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        map_stand_in(e);
        e.mem.write(OUT, b"hello.world\0");
        let at = |w: u32| match w {
            0x100 => 0,
            1 => OUT,
            _ => text(w),
        };
        vec![at(case.word(0)), at(case.word(1)), locale]
    })
    .run()
    .assert_same();
}

/// Sizes: none, one, the text's length, one more, room, more than a stack block holds.
const SIZES: &[u32] = &[0, 1, 0xb, 0xc, 0x40, 0x600];

/// `__strlwr_s_l` of a text (a null too) in each locale: C, two-byte with a handle and with one,
/// the case map failing, too big for the size, and big enough for `malloc`.
#[test]
fn strlwr_s_l() {
    Diff::new(entry!(
        0x00ec_8fb7,
        stat::strlwr_s_l(Ptr, u32, u32) -> u32
    ))
    .by_address()
    .max_cases(500)
    .inputs(&[
        Input::Of(&[1, 9, 0, 0xff, 0x100]),
        Input::Of(SIZES),
        Input::Of(KINDS),
        Input::Of(MAP_MODES),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        map_stand_in(e);
        e.mem.set_u32(MAP_MODE, case.word(3));
        let string = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        vec![string, case.word(1), locale]
    })
    .run()
    .assert_same();
}

#[test]
fn strlwr_s() {
    Diff::new(entry!(0x00ec_8feb, stat::strlwr_s(Ptr, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[1, 9, 0x100]),
            Input::Of(SIZES),
            Input::Of(&[3, 4]),
            Input::Of(&[1, 0, 3]),
        ])
        .setup(|e, case| {
            locales(e, case.word(2));
            map_stand_in(e);
            e.mem.set_u32(MAP_MODE, case.word(3));
            let string = if case.word(0) == 0x100 {
                0
            } else {
                text(case.word(0))
            };
            vec![string, case.word(1)]
        })
        .run()
        .assert_same();
}

/// `_strlwr_s_l_stat` straight, with the update object a locale object.
#[test]
fn strlwr_s_l_stat() {
    Diff::new(entry!(
        0x00ec_8e34,
        string_b::strlwr_s_l_stat(Ptr, u32, u32) -> i32
    ))
    .by_address()
    .max_cases(300)
    .inputs(&[
        Input::Of(&[1, 9, 2, 0x100]),
        Input::Of(SIZES),
        Input::Of(&[0, 1, 2]),
        Input::Of(MAP_MODES),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        map_stand_in(e);
        e.mem.set_u32(MAP_MODE, case.word(3));
        let string = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        vec![string, case.word(1), locale]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_lc_map_string_a() {
    Diff::new(entry!(
        0x00ed_0883,
        stat::crt_lc_map_string_a(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(KINDS),
        Input::Of(&[0x100, 0x200]),
        Input::Of(&[u32::MAX, 3]),
        Input::Of(&[0, 0x20]),
        Input::Of(&[1, 0, 2]),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(0));
        map_stand_in(e);
        e.mem.set_u32(MAP_MODE, case.word(4));
        let target = if case.word(3) == 0 { 0 } else { OUT + 0x80 };
        vec![
            locale,
            0x409,
            case.word(1),
            text(9),
            case.word(2),
            target,
            case.word(3),
            0x4e4,
            1,
        ]
    })
    .run()
    .assert_same();
}

/// Bytes for the type tests: letters, a digit, lead bytes, a trail byte, high words.
const BYTES: &[u32] = &[
    0x41, 0x61, 0x31, 0x20, 0x81, 0x9f, 0xe0, 0xfd, 0x40, 0x181, 0x8041,
];

#[test]
fn ismbbtype_l() {
    Diff::new(entry!(
        0x00ed_5c21,
        stat::ismbbtype_l(u32, u32, u32, u32) -> u32
    ))
    .common()
    .max_cases(400)
    .inputs(&[
        Input::Of(KINDS),
        Input::Of(BYTES),
        Input::Of(&[0, 1, 0x104, 0x8000]),
        Input::Of(&[0, 4, 0x10, 0x14]),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(0));
        vec![locale, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn ismbblead_l() {
    Diff::new(entry!(0x00ed_5c74, stat::ismbblead_l(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(BYTES), Input::Of(KINDS)])
        .setup(|e, case| {
            let locale = locales(e, case.word(1));
            vec![case.word(0), locale]
        })
        .run()
        .assert_same();
}

#[test]
fn ismbblead() {
    Diff::new(entry!(0x00ed_5c8d, stat::ismbblead(u32) -> u32))
        .common()
        .inputs(&[Input::Of(BYTES), Input::Of(&[3, 4])])
        .setup(|e, case| {
            locales(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn mbctolower_l() {
    Diff::new(entry!(0x00ed_7576, stat::mbctolower_l(u32, u32) -> u32))
        .by_address()
        .max_cases(300)
        .inputs(&[Input::Of(CHARACTERS), Input::Of(KINDS), Input::Of(&[1, 0])])
        .setup(|e, case| {
            let locale = locales(e, case.word(1));
            map_stand_in(e);
            e.mem.set_u32(MAP_MODE, case.word(2));
            vec![case.word(0), locale]
        })
        .run()
        .assert_same();
}

#[test]
fn mbctolower() {
    Diff::new(entry!(0x00ed_761c, stat::mbctolower(u32) -> u32))
        .by_address()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[3, 4])])
        .setup(|e, case| {
            locales(e, case.word(1));
            map_stand_in(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Positions in text 2 (lead bytes, a trail byte that is a letter) and text 6: at the start, after
/// a lead byte, after a trail byte, at the end; a null start or position.
#[test]
fn mbsdec_l() {
    Diff::new(entry!(
        0x00ed_5ca5,
        stat::mbsdec_l(Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .max_cases(300)
    .inputs(&[
        Input::Of(&[2, 6, 0x100]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0x100]),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        let start = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        let position = if case.word(1) == 0x100 {
            0
        } else {
            text(case.word(0) & 0xff) + case.word(1)
        };
        vec![start, position, locale]
    })
    .run()
    .assert_same();
}

#[test]
fn mbsdec() {
    Diff::new(entry!(0x00ed_5d3e, stat::mbsdec(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Of(&[3, 4])])
        .setup(|e, case| {
            locales(e, case.word(1));
            vec![text(2), text(2) + case.word(0)]
        })
        .run()
        .assert_same();
}

/// Controls: the extension marks, wildcards, a lead byte pair, a lead byte at the end, empty.
const CONTROLS: &[u32] = &[0x010f_1fe4, 0x010f_1fe8, OUT + 0x40, OUT + 0x48, OUT + 0x50];

/// The controls' texts at [`OUT`] + 0x40 on.
fn controls(e: &mut Engine) {
    e.mem.write(OUT + 0x40, b"\x82\xa0\0");
    e.mem.write(OUT + 0x48, b"z\x81\0");
    e.mem.set_u8(OUT + 0x50, 0);
}

#[test]
fn mbspbrk_l() {
    Diff::new(entry!(
        0x00ed_762f,
        stat::mbspbrk_l(Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .max_cases(400)
    .inputs(&[
        Input::Of(&[1, 2, 3, 4, 6, 0, 0xff]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        controls(e);
        vec![text(case.word(0)), CONTROLS[case.word(1) as usize], locale]
    })
    .run()
    .assert_same();
}

/// A null string or control in a two-byte locale (a single-byte one hands them to `strpbrk`).
#[test]
fn mbspbrk_l_null() {
    Diff::new(entry!(
        0x00ed_762f,
        stat::mbspbrk_l(Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 3])])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        controls(e);
        let string = if case.word(0) != 0 { text(1) } else { 0 };
        let control = if case.word(1) != 0 { CONTROLS[0] } else { 0 };
        vec![string, control, locale]
    })
    .run()
    .assert_same();
}

#[test]
fn mbspbrk() {
    Diff::new(entry!(0x00ed_76fc, stat::mbspbrk(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[
            Input::Of(&[1, 2, 3, 8]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[3, 4]),
        ])
        .setup(|e, case| {
            locales(e, case.word(2));
            controls(e);
            vec![text(case.word(0)), CONTROLS[case.word(1) as usize]]
        })
        .run()
        .assert_same();
}

/// Characters to find: `.`, a letter, a trail byte alone, a two-byte one, the zero, a word beyond.
const SOUGHT: &[u32] = &[0x2e, 0x62, 0x41, 0x8141, 0x82a0, 0, 0x812e, 0x1_002e];

#[test]
fn mbsrchr_l() {
    Diff::new(entry!(
        0x00ee_23d0,
        stat::mbsrchr_l(Ptr, u32, u32) -> Ptr
    ))
    .common()
    .max_cases(400)
    .inputs(&[
        Input::Of(&[1, 2, 3, 6, 0, 0xff, 0x100]),
        Input::Of(SOUGHT),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        let string = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        vec![string, case.word(1), locale]
    })
    .run()
    .assert_same();
}

#[test]
fn mbsrchr() {
    Diff::new(entry!(0x00ee_248c, stat::mbsrchr(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[2, 3, 6]), Input::Of(SOUGHT), Input::Of(&[3, 4])])
        .setup(|e, case| {
            locales(e, case.word(2));
            vec![text(case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// Delimiters: punctuation, a two-byte pair, a lead byte at the end, none.
const DELIMITERS: &[u32] = &[OUT + 0x58, OUT + 0x40, OUT + 0x48, OUT + 0x50];

/// `_mbstok_s_l` from a text or from the context (left where a first call left it, or null), with
/// each delimiter set, a null delimiter set or context, in each locale.
#[test]
fn mbstok_s_l() {
    Diff::new(entry!(
        0x00ed_fa19,
        stat::mbstok_s_l(Ptr, Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .max_cases(500)
    .inputs(&[
        Input::Of(&[5, 2, 6, 3, 0, 0x100]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(3));
        controls(e);
        e.mem.write(OUT + 0x58, b",;.\\\0");
        let context = OUT + 0x60;
        e.mem.set_u32(
            context,
            match case.word(2) {
                1 => text(5) + 2,
                _ => 0,
            },
        );
        let string = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        let delimiters = DELIMITERS.get(case.word(1) as usize).copied().unwrap_or(0);
        let context = if case.word(2) == 2 { 0 } else { context };
        vec![string, delimiters, context, locale]
    })
    .run()
    .assert_same();
}

/// `_mbstok_l` and `_mbstok`: a first call with a text and the next ones from the thread's token
/// position (`_getptd()` + 0x20), left by a first call or not.
#[test]
fn mbstok_l() {
    Diff::new(entry!(
        0x00ec_e21d,
        stat::mbstok_l(Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[
        Input::Of(&[5, 2, 0x100]),
        Input::Of(&[0, 1]),
        Input::Of(KINDS),
    ])
    .setup(|e, case| {
        let locale = locales(e, case.word(2));
        controls(e);
        e.mem.write(OUT + 0x58, b",;.\\\0");
        e.mem.set_u32(PTD + 0x20, text(5) + 1);
        let string = if case.word(0) == 0x100 {
            0
        } else {
            text(case.word(0))
        };
        vec![string, DELIMITERS[case.word(1) as usize], locale]
    })
    .run()
    .assert_same();
}

#[test]
fn mbstok() {
    Diff::new(entry!(0x00ec_e23e, stat::mbstok(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[5, 2, 0x100]), Input::Of(&[3, 4])])
        .setup(|e, case| {
            locales(e, case.word(1));
            e.mem.write(OUT + 0x58, b",;.\\\0");
            e.mem.set_u32(PTD + 0x20, text(5) + 3);
            let string = if case.word(0) == 0x100 {
                0
            } else {
                text(case.word(0))
            };
            vec![string, OUT + 0x58]
        })
        .run()
        .assert_same();
}

/// Paths for `__dtoxmode`: a program of each kind (any case), a plain file, a root with and
/// without a drive, a drive and a directory, empty, a dot in a directory's name.
const MODE_PATHS: &[&[u8]] = &[
    b"C:\\x\\run.com",
    b"tool.EXE",
    b"go.cmd",
    b"go.Bat",
    b"file.txt",
    b"\\",
    b"D:/",
    b"D:dir",
    b"",
    b"a.exe\\b",
    b"\x81.exe",
];

/// Attribute words: none, read-only, a directory, both, more bits above the byte.
const ATTRIBUTES: &[u32] = &[0, 1, 0x10, 0x11, 0x80, 0x2021];

#[test]
fn dtoxmode() {
    let paths: Vec<u32> = (0..MODE_PATHS.len() as u32).collect();
    let paths: &'static [u32] = paths.leak();
    Diff::new(entry!(0x00ed_7185, stat::dtoxmode(u32, Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(ATTRIBUTES), Input::Of(paths), Input::Of(&[4, 3])])
        .setup(|e, case| {
            locales(e, case.word(2));
            let path = MODE_PATHS[case.word(1) as usize];
            e.mem.write(OUT + 0x100, path);
            e.mem.set_u8(OUT + 0x100 + path.len() as u32, 0);
            vec![case.word(0), OUT + 0x100]
        })
        .run()
        .assert_same();
}

/// UNC names: a root, with a separator after the share, a path below it, too short, one leading
/// separator, three, no share, an empty share.
const UNC_PATHS: &[&[u8]] = &[
    b"\\\\srv\\share",
    b"//srv/share/",
    b"\\\\srv\\share\\dir",
    b"\\\\a\\",
    b"\\srv\\share",
    b"\\\\\\srv\\share",
    b"\\\\server",
    b"\\\\srv\\\\",
    b"C:\\",
];

#[test]
fn is_root_unc_name() {
    let paths: Vec<u32> = (0..UNC_PATHS.len() as u32).collect();
    let paths: &'static [u32] = paths.leak();
    Diff::new(entry!(0x00ec_9162, stat::is_root_unc_name(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(paths)])
        .setup(|e, case| {
            locales(e, 4);
            let path = UNC_PATHS[case.word(0) as usize];
            e.mem.write(OUT + 0x100, path);
            e.mem.set_u8(OUT + 0x100 + path.len() as u32, 0);
            vec![OUT + 0x100]
        })
        .run()
        .assert_same();
}

/// `GetCurrentDirectoryA` (`00fdf0c0`) by the directory mode: a drive's directory, a lower-case
/// drive, a UNC path, none, one too long for the stack buffer (read again into `__calloc_crt`'s
/// block), and too long and gone on the second read.
fn current_directory(e: &mut Engine) {
    e.register(0x00fd_f0c0, |e, a| {
        log(e, 0xf0c0, a[0]);
        let long = |e: &mut Engine, at: u32| {
            e.mem.write(at, b"E:\\");
            for i in 3..0x11f {
                e.mem.set_u8(at + i, b'a');
            }
            e.mem.set_u8(at + 0x11f, 0);
            0x11f
        };
        let mode = e.mem.u32(DIRECTORY_MODE);
        let answer = match mode {
            0 => {
                e.mem.write(a[1], b"C:\\Games\0");
                8
            }
            1 => {
                e.mem.write(a[1], b"d:\\x\0");
                4
            }
            2 => {
                e.mem.write(a[1], b"\\\\srv\\share\0");
                11
            }
            3 => 0,
            _ if a[0] < 0x120 => 0x120,
            4 => long(e, a[1]),
            _ => 0,
        };
        ret(answer)
    });
}

#[test]
fn getdrive() {
    Diff::new(entry!(0x00ed_74ad, stat::getdrive() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, case| {
            locales(e, 4);
            current_directory(e);
            e.mem.set_u32(DIRECTORY_MODE, case.word(0));
            e.mem.set_u32(CALLOC_MODE, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

/// The kernel's functions and the runtime's callees `_stat64i32` reaches. `FindFirstFileA`: found
/// (the find mode's attributes, three times with the last-write one or the creation and access
/// ones zero, a size) or not (-1). The time conversions each count a call, and the one the case
/// names fails. `__fullpath_helper`: by its mode, a drive's root, a UNC root, a directory, a root
/// with a block to free, or nothing. `GetDriveTypeA` answers the case's type.
fn stat_stand_ins(e: &mut Engine) {
    current_directory(e);
    e.register(0x00fd_f070, |e, a| {
        log(e, 0xf070, 0);
        let mode = e.mem.u32(FIND_MODE);
        if mode == 0 {
            return ret(u32::MAX);
        }
        let data = a[1];
        e.mem
            .set_u32(data, [0x20, 0x10, 0x21, 0x2080][(mode & 3) as usize]);
        for (offset, low) in [(4, 0x1111), (0xc, 0x2222), (0x14, 0x3333)] {
            let zero = match mode >> 2 {
                1 => offset != 0x14,
                2 => offset == 0x14,
                _ => false,
            };
            e.mem.set_u32(data + offset, if zero { 0 } else { low });
            e.mem
                .set_u32(data + offset + 4, if zero { 0 } else { 0x01d0_0000 });
        }
        e.mem.set_u32(data + 0x1c, 1);
        e.mem.set_u32(data + 0x20, 0x1234);
        ret(0x44)
    });
    e.register(0x00fd_f064, |e, a| {
        log(e, 0xf064, a[0]);
        ret(1)
    });
    e.register(0x00fd_f09c, |e, a| {
        if time_fails(e) {
            return ret(0);
        }
        let low = e.mem.u32(a[0]);
        let high = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[1], low.wrapping_add(7));
        e.mem.set_u32(a[1] + 4, high);
        ret(1)
    });
    e.register(0x00fd_f098, |e, a| {
        if time_fails(e) {
            return ret(0);
        }
        let low = e.mem.u32(a[0]);
        for (i, word) in [1990 + (low & 0xf), 1 + ((low >> 4) & 7), 0, 3, 4, 5, 6, 7]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u16(a[1] + 2 * i as u32, word as u16);
        }
        ret(1)
    });
    e.register(LOCTOTIME64, |e, a| {
        for w in &a[..7] {
            log(e, 0x7242, *w);
        }
        Ret {
            eax: a[0].wrapping_mul(0x1000).wrapping_add(a[1] + a[2] + a[3]),
            edx: a[6],
            ..Ret::default()
        }
    });
    e.register(FULLPATH_HELPER, |e, a| {
        log(e, 0x91dc, a[2]);
        let full = a[0];
        match e.mem.u32(FULL_MODE) {
            0 => e.mem.write(full, b"C:\\\0"),
            1 => e.mem.write(full, b"\\\\srv\\share\0"),
            2 => e.mem.write(full, b"C:\\dir\0"),
            3 => {
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(a[3], block);
                e.mem.write(full, b"D:\\\0");
            }
            _ => return ret(0),
        }
        ret(full)
    });
    e.register(0x00fd_f0e8, |e, _| ret(e.mem.u32(DRIVE_TYPE)));
}

/// A time conversion's call counted: whether it is the one the case makes fail.
fn time_fails(e: &mut Engine) -> bool {
    let calls = e.mem.u32(TIME_CALLS) + 1;
    e.mem.set_u32(TIME_CALLS, calls);
    calls == e.mem.u32(TIME_FAILS)
}

/// Paths for `_stat64i32`: none, a drive alone, a wildcard, a program on a drive, a plain name, a
/// root, a UNC root, `..`, a name without marks, a lower-case drive.
const STAT_PATHS: &[&[u8]] = &[
    b"C:",
    b"a?b",
    b"C:\\x\\file.exe",
    b"file.txt",
    b"C:\\",
    b"\\\\srv\\share",
    b"..",
    b"noext",
    b"d:\\x",
];

/// A file found (each attribute word and missing time), its times failing to convert at each step;
/// a file not found that is a root or not; a null path or result.
#[test]
fn stat64i32() {
    let paths: Vec<u32> = (0..=STAT_PATHS.len() as u32).collect();
    let paths: &'static [u32] = paths.leak();
    Diff::new(entry!(0x00ec_923c, stat::stat64i32(Ptr, Ptr) -> i32))
        .by_address()
        .max_cases(600)
        .inputs(&[
            Input::Of(paths),
            Input::Of(&[1, 2, 3, 4, 5, 9, 0]),
            Input::Of(&[0, 1, 2, 3, 4, 6]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[3, 1]),
            Input::Flag,
        ])
        .setup(|e, case| {
            locales(e, 4);
            stat_stand_ins(e);
            e.mem.set_u32(FIND_MODE, case.word(1));
            e.mem.set_u32(TIME_FAILS, case.word(2));
            e.mem.set_u32(FULL_MODE, case.word(3));
            e.mem.set_u32(DRIVE_TYPE, case.word(4));
            let path = match STAT_PATHS.get(case.word(0) as usize) {
                Some(path) => {
                    e.mem.write(OUT + 0x100, path);
                    e.mem.set_u8(OUT + 0x100 + path.len() as u32, 0);
                    OUT + 0x100
                }
                None => 0,
            };
            let out = if case.word(5) != 0 { OUT } else { 0 };
            vec![path, out]
        })
        .run()
        .assert_same();
}

/// `atof`: `_atof_l(text, NULL)` stands in, answering a double from the text's length.
#[test]
fn atof() {
    Diff::new(entry!(0x00ec_a573, str2::atof(Ptr) -> f64))
        .by_address()
        .inputs(&[Input::Of(&[1, 0, 9])])
        .setup(|e, case| {
            locales(e, 4);
            e.register(ATOF_L, |e, a| {
                log(e, 0xa4c8, a[1]);
                let length = e.mem.cstr(a[0]).len();
                Ret {
                    st0: length as f64 * 1.5,
                    ..Ret::default()
                }
            });
            vec![text(case.word(0))]
        })
        .run()
        .assert_same();
}

/// Numbers for `atol`: plain, signed, with blanks, too big each way, none.
const NUMBERS: &[&[u8]] = &[
    b"42",
    b"  -17x",
    b"+8",
    b"99999999999",
    b"-99999999999",
    b"abc",
    b"",
    b"\t0012",
];

#[test]
fn atol_body() {
    let numbers: Vec<u32> = (0..NUMBERS.len() as u32).collect();
    let numbers: &'static [u32] = numbers.leak();
    Diff::new(entry!(0x00ec_a6bd, str2::atol_body(Ptr) -> i32))
        .common()
        .inputs(&[Input::Of(numbers), Input::Of(&[0, 0x10])])
        .setup(|e, case| {
            locales(e, 4);
            e.mem.set_u32(0x011c_2400, INFO);
            e.mem.set_u32(0x011c_2404, MBC);
            e.mem.set_u32(0x0126_fdf4, case.word(1));
            let number = NUMBERS[case.word(0) as usize];
            e.mem.write(OUT + 0x100, number);
            e.mem.set_u8(OUT + 0x100 + number.len() as u32, 0);
            vec![OUT + 0x100]
        })
        .run()
        .assert_same();
}

#[test]
fn atol() {
    Diff::new(entry!(0x00ec_a6d3, str2::atol(Ptr) -> i32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            locales(e, 4);
            e.mem.set_u32(0x011c_2400, INFO);
            e.mem.set_u32(0x011c_2404, MBC);
            let number = NUMBERS[case.word(0) as usize];
            e.mem.write(OUT + 0x100, number);
            e.mem.set_u8(OUT + 0x100 + number.len() as u32, 0);
            vec![OUT + 0x100]
        })
        .run()
        .assert_same();
}

/// `strcpy_s`: a null destination, a size of 0, a null source; a source that fits, fits exactly,
/// is one too long; the one that ends the page.
#[test]
fn strcpy_s() {
    Diff::new(entry!(
        0x00ec_65a6,
        string_b::strcpy_s(Ptr, u32, Ptr) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 0xb, 0xc, 0x40]),
        Input::Of(&[1, 0, 0xff, 0x100]),
    ])
    .setup(|e, case| {
        locales(e, 4);
        let destination = if case.word(0) != 0 { OUT + 0x100 } else { 0 };
        let source = if case.word(2) == 0x100 {
            0
        } else {
            text(case.word(2))
        };
        vec![destination, case.word(1), source]
    })
    .run()
    .assert_same();
}

#[test]
fn strnlen() {
    Diff::new(entry!(0x00ed_5d55, string_b::strnlen(Ptr, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(TEXT_INDEXES),
            Input::Of(&[0, 1, 3, 4, 0x40, u32::MAX]),
        ])
        .setup(|e, case| {
            locales(e, 4);
            vec![text(case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// `strtok`: a text or the thread's `_token` (left by a first call, or the end of a text), each
/// delimiter set.
#[test]
fn strtok() {
    Diff::new(entry!(0x00ec_c6e6, string_b::strtok(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[
            Input::Of(&[5, 4, 1, 0, 0x100]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            locales(e, 4);
            controls(e);
            e.mem.write(OUT + 0x58, b",;.\\\0");
            let token = if case.word(2) == 0 {
                text(5) + 2
            } else {
                text(1) + 0xb
            };
            e.mem.set_u32(PTD + 0x18, token);
            let string = if case.word(0) == 0x100 {
                0
            } else {
                text(case.word(0))
            };
            vec![string, DELIMITERS[case.word(1) as usize]]
        })
        .run()
        .assert_same();
}
