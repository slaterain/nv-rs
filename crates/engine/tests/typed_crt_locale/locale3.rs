//! The code page and locale-information routines (`engine_typed::crt::locale3`) against their
//! translations: `CPtoLCID`, `setSBCS`, `setSBUpLow`, `getSystemCP`, `__setmbcp_nolock`,
//! `__setmbcp`, `__getlocaleinfo`, `__crtGetLocaleInfoW`, `__crtGetLocaleInfoA`, the `lc_time` and
//! `lconv` frees and `__towlower_l`.
//!
//! On the parent's world, the family goes by address ([`super::ByAddress`]): the string-type and
//! case-map routines these reach run as translations on both sides, over the parent's stand-ins and
//! [`super::lcmap::lc_map_stand_ins`]. Standing in here, each logging its words: `GetCPInfo` (lead
//! byte ranges for the East Asian code pages), `IsValidCodePage`, `GetOEMCP`, `GetACP`,
//! `GetLocaleInfoW`, `GetLastError`, `free`, `_malloc_crt`, `isdigit`, `__invoke_watson`, the
//! `__crtGetLocaleInfoA` worker, `_iswctype_l` and `__crtLCMapStringW`.

use super::lcmap::{count, lc_map_stand_ins, LC_MAP_MODE};
use super::*;
use engine_core::abi::Unread;
use engine_typed::crt::locale3;

/// A page for a multibyte information to fill, a lower-case map, a C locale object and blocks.
const MB: u32 = 0x050b_0000;
const MB_INFO: u32 = MB;
const LOWER_MAP: u32 = MB + 0x300;
const BLOCK: u32 = MB + 0x500;
const NAME: u32 = MB + 0x800;
/// `GetLastError`'s answer here.
pub(super) const LAST_ERROR: u32 = CFG + 0x300;
/// The calls of `_malloc_crt` that fail (bit n: call n), and their counter.
pub(super) const MALLOC_CRT_FAILS: u32 = CFG + 0x310;
const MALLOC_CRT_CALLS: u32 = CFG + 0x314;
/// The calls of `__calloc_crt` that fail for `__getlocaleinfo` (bit n: call n), and their counter.
const CALLOC_CRT_FAILS: u32 = CFG + 0x318;
const CALLOC_CRT_CALLS: u32 = CFG + 0x31c;

/// The code page table (`__rgcpinfo`), its type bits, the initial multibyte information,
/// `fSystemSet` and the C locale's `lconv`.
const CP_TABLE: u32 = 0x011c_2220;
const CP_TYPE_FLAGS: u32 = 0x011c_221c;
const SYSTEM_SET: u32 = 0x0127_0468;
const C_LCONV: u32 = 0x011c_19d4;

/// Each word logged with its tag (from `CFG + 0x404`, as far as the page goes), then `answer`.
pub(super) fn logs(e: &mut Engine, tag: u32, a: &[u32], answer: u32) -> Ret {
    for w in a {
        let n = e.mem.u32(CFG + 0x400);
        if n < 0x17f {
            e.mem.set_u32(CFG + 0x404 + 8 * n, tag);
            e.mem.set_u32(CFG + 0x408 + 8 * n, *w);
            e.mem.set_u32(CFG + 0x400, n + 1);
        }
    }
    ret(answer)
}

/// `GetCPInfo(code page, info)`: two bytes for 932 (three ranges, one empty), 20932 (one range),
/// 20936 (none) and 20949 (a range with no end); others one byte.
fn cp_info(e: &mut Engine, a: &[u32]) -> Ret {
    if config(e) & CP_FAIL0 != 0 {
        return ret(0);
    }
    let (max, ranges): (u32, &[u8]) = match a[0] {
        932 => (2, &[0x81, 0x9f, 0xe0, 0xfc, 0xf0, 0xe0]),
        20932 => (2, &[0x81, 0xfe]),
        20936 => (2, &[]),
        20949 => (2, &[0x81, 0]),
        _ => (1, &[]),
    };
    e.mem.set_u32(a[1], max);
    e.mem.set_u16(a[1] + 4, 0x3f);
    for i in 0..12 {
        e.mem.set_u8(a[1] + 6 + i, 0);
    }
    e.mem.write(a[1] + 6, ranges);
    ret(1)
}

/// The text `__crtGetLocaleInfoA`'s worker gives a field of a locale: the decimal point, the
/// thousands separator, a grouping (0x411's with a letter), a name past the 0x80-byte local, or
/// none (0x77, or the locale 0xBAD: failing with error 5; 0x78: the long name failing the unsized
/// call; 0x79: the long name failing, with error 5, a sized call its buffer fits).
fn field_text(lcid: u32, field: u32) -> Option<Vec<u8>> {
    match field {
        _ if lcid == 0xbad => None,
        0xe => Some(b".".to_vec()),
        0xf => Some(b",".to_vec()),
        0x10 if lcid == 0x411 => Some(b"3x;4".to_vec()),
        0x10 => Some(b"3;2;0".to_vec()),
        0x99 | 0x78 | 0x79 => Some((0..0x90u8).map(|i| b'a' + i % 26).collect()),
        _ => None,
    }
}

/// The worker (`00ee1e2b`: update, lcid, field, buffer, size, code page): the field's text with its
/// zero; a buffer too small fails with `ERROR_INSUFFICIENT_BUFFER`. The buffer, maybe a local, is
/// not logged.
fn locale_info_worker(e: &mut Engine, a: &[u32]) -> Ret {
    let _ = logs(e, 0x1e2b, &[a[1], a[2], a[4], a[5]], 0);
    let Some(mut text) = field_text(a[1], a[2]) else {
        e.mem.set_u32(LAST_ERROR, 5);
        return ret(0);
    };
    text.push(0);
    let n = text.len() as u32;
    if a[3] == 0 {
        return ret(if a[2] == 0x78 { 0 } else { n });
    }
    if a[4] < n {
        e.mem.set_u32(LAST_ERROR, 0x7a);
        return ret(0);
    }
    if a[2] == 0x79 {
        e.mem.set_u32(LAST_ERROR, 5);
        return ret(0);
    }
    e.mem.write(a[3], &text);
    ret(n)
}

/// A code page table entry: the code page, its `mbulinfo` words and its four range lists.
type CpEntry = (u32, [u16; 6], [&'static [u8]; 4]);

/// The world, the page [`MB`], the code page table and the stand-ins; `_malloc_crt` stands in too,
/// failing with [`MALLOC_FAIL`] or as [`MALLOC_CRT_FAILS`] says.
pub(super) fn mb_world(e: &mut Engine, scenario: u32, thread: u32) {
    world(e, scenario, thread);
    e.map(MB, 0x1000);
    lc_map_stand_ins(e);
    e.mem.set_u32(LC_MAP_MODE, 1);
    for i in 0..0x220u32 {
        e.mem.set_u8(MB_INFO + i, 0x5a ^ i as u8);
    }
    for i in 0x1c..0x220u32 {
        e.mem.set_u8(INITIAL_MBC_INFO + i, (i * 7) as u8);
    }
    for c in 0..0x100u32 {
        let lower = if (0x41..=0x5a).contains(&c) || (0xc0..=0xde).contains(&c) {
            c + 0x20
        } else {
            c
        };
        e.mem.set_u8(LOWER_MAP + c, lower as u8);
    }
    for info in [INFO, INFO2] {
        e.mem.set_u32(info + 0xcc, LOWER_MAP);
    }
    e.mem.write(CP_TYPE_FLAGS, &[4, 1, 2, 8]);
    let table: [CpEntry; 5] = [
        (
            932,
            [0x8281, 0x829a, 0xffdf, 0, 0, 0],
            [&[0x81, 0x9f, 0xe0, 0xfc], &[0xa1, 0xdf], &[], &[0x40, 0x7e]],
        ),
        (
            936,
            [0xa3e1, 0xa3fa, 0xffe0, 0, 0, 0],
            [&[0x81, 0xfe], &[0x40, 0xfe], &[], &[]],
        ),
        (949, [0, 0, 0, 0, 0, 0], [&[0x81, 0xfe], &[], &[], &[]]),
        (
            950,
            [1, 2, 3, 4, 5, 6],
            [&[0x81, 0xfe], &[0x40, 0x7e], &[0xa1, 0xfe], &[]],
        ),
        (
            1361,
            [0, 0, 0, 0, 0, 0],
            [&[0x84, 0xd3, 0xd8, 0xde], &[], &[], &[]],
        ),
    ];
    for (i, (page, words, lists)) in (0u32..).zip(table) {
        let at = CP_TABLE + 0x30 * i;
        for j in 0..0x30 {
            e.mem.set_u8(at + j, 0);
        }
        e.mem.set_u32(at, page);
        for (k, w) in (0u32..).zip(words) {
            e.mem.set_u16(at + 4 + 2 * k, w);
        }
        for (k, list) in (0u32..).zip(lists) {
            e.mem.write(at + 0x10 + 8 * k, list);
        }
    }
    e.register(0x00fd_f1d8, cp_info);
    e.register(0x00fd_f1f0, |e, a| {
        logs(e, 0xf1f0, a, u32::from(a[0] != 1250))
    });
    e.register(0x00fd_f1e8, |e, _| logs(e, 0xf1e8, &[], 437));
    e.register(0x00fd_f1e4, |e, _| logs(e, 0xf1e4, &[], 1252));
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00ec_d291, |e, a| logs(e, 0xd291, &a[..1], 0));
    e.register(0x00ed_0cdf, |e, a| {
        let call = count(e, MALLOC_CRT_CALLS);
        if config(e) & MALLOC_FAIL != 0 || e.mem.u32(MALLOC_CRT_FAILS) >> call.min(31) & 1 != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0]))
    });
    e.register(0x00ec_7b08, |e, _| logs(e, 0x7b08, &[], 0));
    e.register(0x00ec_8860, |e, a| {
        logs(
            e,
            0x8860,
            &a[..1],
            u32::from((0x30..=0x39).contains(&a[0])) * 4,
        )
    });
    e.register(0x00ee_1e2b, locale_info_worker);
    // `GetLocaleInfoW(lcid, field, buffer, size)`: an integer field's digits as wide characters.
    e.register(0x00fd_f22c, |e, a| {
        let _ = logs(e, 0xf22c, a, 0);
        let text: &[u8] = match a[1] {
            0x14 => b"12x",
            0x15 => b"2550",
            0x16 => b"7",
            _ => return ret(0),
        };
        for (i, c) in (0u32..).zip(text) {
            if i < a[3] {
                e.mem.set_u16(a[2] + 2 * i, u16::from(*c));
            }
        }
        ret(text.len() as u32)
    });
    // `_iswctype_l(c, mask, update)`: the upper-case letters of the map.
    e.register(0x00ee_2332, |e, a| {
        let upper = (0x41..=0x5a).contains(&a[0]) || (0xc0..=0xde).contains(&a[0]);
        logs(e, 0x2332, &a[..2], u32::from(upper))
    });
    // `__crtLCMapStringW(update, lcid, flags, text, count, out, size, code page)`: Greek capitals
    // lowered, anything else failing. The locals are not logged.
    e.register(0x00ee_4774, |e, a| {
        let _ = logs(e, 0x4774, &[a[1], a[2], a[4], a[6], a[7]], 0);
        let c = e.mem.u16(a[3]);
        if (0x391..=0x3a9).contains(&c) {
            e.mem.set_u16(a[5], c + 0x20);
            return ret(1);
        }
        ret(0)
    });
}

#[test]
fn locale3_cp_to_lcid() {
    Diff::new(entry!(0x00ed_3ab9, locale3::cp_to_lcid(u32) -> u32))
        .by_address()
        .inputs(&[Input::Of(&[
            932,
            936,
            949,
            950,
            1252,
            0,
            0x3a4,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            mb_world(e, 0, 0);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn locale3_set_sbcs() {
    Diff::new(entry!(0x00ed_3ae8, locale3::set_sbcs(u32)))
        .by_address()
        .inputs(&[Input::Of(&[MB_INFO, MB_INFO + 0x40])])
        .setup(|e, case| {
            mb_world(e, 0, 0);
            case.words()
        })
        .run()
        .assert_same();
}

/// `setSBUpLow` with and without a `CPINFO`, single- and double-byte code pages, the wide and ANSI
/// string-type and case-map paths, each failing. The string-type and case-map translations reach
/// `memset` plainly, so the family goes by address.
#[test]
fn locale3_set_sb_up_low() {
    Diff::new(entry!(0x00ed_3b4c, locale3::set_sb_up_low(u32)))
        .by_address()
        .inputs(&[
            Input::Of(&[1252, 932, 20949, 20936]),
            Input::Of(&[0x409, 0x411, 0]),
            Input::Of(&[1, 2, CP_FAIL0, 1 | STW_FAIL, 2 | STA_FAIL, 2 | GLI_FAIL]),
            Input::Of(&[1, 2]),
        ])
        .setup(|e, case| {
            mb_world(e, case.word(2), 0);
            e.mem.set_u32(LC_MAP_MODE, case.word(3));
            e.mem.set_u32(MB_INFO + 4, case.word(0));
            e.mem.set_u32(MB_INFO + 0xc, case.word(1));
            vec![MB_INFO]
        })
        .run()
        .assert_same();
}

/// The system code pages (OEM, ANSI, the locale's) and any other, over the thread's states.
const SYSTEM_PAGES: &[u32] = &[0xffff_fffe, 0xffff_fffd, 0xffff_fffc, 932, 0];

#[test]
fn locale3_get_system_cp() {
    Diff::new(entry!(0x00ed_3d83, locale3::get_system_cp(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(SYSTEM_PAGES),
            Input::Of(THREADS),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            mb_world(e, 0, case.word(1));
            e.mem.set_u32(SYSTEM_SET, case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The code pages `__setmbcp_nolock` tells apart: none, the table's, UTF-7 and UTF-8, a valid one
/// and an invalid one, and the system ones; `GetCPInfo` working or not.
const SETMBCP_PAGES: &[u32] = &[
    932,
    0,
    936,
    949,
    950,
    1361,
    65000,
    65001,
    1252,
    1250,
    20932,
    20936,
    20949,
    0xffff_fffd,
    0xffff_fffe,
    0xffff_fffc,
];

#[test]
fn locale3_setmbcp_nolock() {
    Diff::new(entry!(0x00ed_3dff, locale3::setmbcp_nolock(u32, u32) -> i32))
        .by_address()
        .inputs(&[Input::Of(SETMBCP_PAGES), Input::Of(&[1, 1 | CP_FAIL0, 2])])
        .setup(|e, case| {
            mb_world(e, case.word(1), 0);
            vec![case.word(0), MB_INFO]
        })
        .run()
        .assert_same();
}

/// `__setmbcp`: the current code page, a new one taken by the thread and the globals or the thread
/// alone, failing (UTF-8, an invalid code page) and the copy not allocated.
#[test]
fn locale3_setmbcp() {
    Diff::new(entry!(0x00ed_3fe4, locale3::setmbcp(u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(&[932, 0, 65001, 1250, 1252]),
            Input::Of(&[0, 1, 4]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 1 | MALLOC_FAIL]),
        ])
        .setup(|e, case| {
            mb_world(e, case.word(3), case.word(1));
            e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `__getlocaleinfo`: an integer field (digits, a non-digit, failing), a string field (fitting the
/// local, past it, failing at each of the three reads) and another type, with `__calloc_crt`
/// working, failing its first call (the read block, or the copy of a text that fit) or its second
/// (the copy, after a read block that is then freed).
#[test]
fn locale3_getlocaleinfo() {
    Diff::new(entry!(
        0x00ed_2af0,
        locale3::getlocaleinfo(u32, u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[LOCALE, 0]),
        Input::Of(&[1, 0, 2]),
        Input::Of(&[0x409, 0x411]),
        Input::Of(&[0xe, 0x14, 0x15, 0x16, 0x10, 0x99, 0x77, 0x78, 0x79]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        mb_world(e, 0, 0);
        e.mem.set_u32(CALLOC_CRT_FAILS, case.word(4));
        e.register(0x00ed_0d24, |e, a| {
            let call = count(e, CALLOC_CRT_CALLS);
            if e.mem.u32(CALLOC_CRT_FAILS) >> call.min(31) & 1 != 0 {
                return ret(0);
            }
            ret(e.mem.alloc(a[0] * a[1]))
        });
        e.mem.set_u32(OUT + 0x200, 0x1234_5678);
        vec![
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            OUT + 0x200,
        ]
    })
    .run()
    .assert_same();
}

/// With the sixth word its caller pushes or without it.
#[test]
fn locale3_crt_get_locale_info_w() {
    Diff::new(entry!(
        0x00ee_1df7,
        locale3::crt_get_locale_info_w(u32, u32, u32, u32, u32, Unread) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[LOCALE, 0]),
        Input::Of(&[0x14, 0x15, 0x77]),
        Input::Of(&[4, 1]),
        Input::Of(THREADS),
        Input::Of(&[6, 5]),
    ])
    .setup(|e, case| {
        mb_world(e, 0, case.word(3));
        let words = [
            case.word(0),
            0x409,
            case.word(1),
            OUT + 0x200,
            case.word(2),
            0,
        ];
        words[..case.word(4) as usize].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn locale3_crt_get_locale_info_a() {
    Diff::new(entry!(
        0x00ee_1f6a,
        locale3::crt_get_locale_info_a(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[LOCALE2, 0]),
        Input::Of(&[0xe, 0x99, 0x77]),
        Input::Of(&[0x80, 0x100, 0]),
        Input::Of(THREADS),
    ])
    .setup(|e, case| {
        mb_world(e, 0, case.word(3));
        let buffer = if case.word(2) == 0 { 0 } else { OUT + 0x200 };
        vec![case.word(0), 0x411, case.word(1), buffer, case.word(2), 932]
    })
    .run()
    .assert_same();
}

#[test]
fn locale3_free_lc_time() {
    Diff::new(entry!(0x00ee_02c9, locale3::free_lc_time(u32)))
        .by_address()
        .inputs(&[Input::Of(&[BLOCK, 0])])
        .setup(|e, case| {
            mb_world(e, 0, 0);
            for i in 0..0x2e {
                e.mem.set_u32(BLOCK + 4 * i, 0x0700_0000 + i);
            }
            case.words()
        })
        .run()
        .assert_same();
}

/// An `lconv` whose fields are the C locale's where `same` has their bit, others a string each.
fn lconv(e: &Engine, same: u32) {
    for i in 0..10 {
        e.mem.set_u32(C_LCONV + 4 * i, NAME + 0x10 * i);
        let word = if same >> i & 1 != 0 {
            NAME + 0x10 * i
        } else {
            0x0700_0000 + i
        };
        e.mem.set_u32(BLOCK + 4 * i, word);
    }
}

#[test]
fn locale3_free_lconv_num() {
    Diff::new(entry!(0x00ee_04d7, locale3::free_lconv_num(u32)))
        .by_address()
        .inputs(&[Input::Of(&[BLOCK, 0]), Input::Of(&[0, 0x3ff, 0x2a5, 0x15a])])
        .setup(|e, case| {
            mb_world(e, 0, 0);
            lconv(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn locale3_free_lconv_mon() {
    Diff::new(entry!(0x00ee_06e6, locale3::free_lconv_mon(u32)))
        .by_address()
        .inputs(&[Input::Of(&[BLOCK, 0]), Input::Of(&[0, 0x3ff, 0x2a5, 0x15a])])
        .setup(|e, case| {
            mb_world(e, 0, 0);
            lconv(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `__towlower_l`: `WEOF`, the C locale's ASCII rule, a single byte through the map (upper or not),
/// a wide character through `__crtLCMapStringW` (mapped or not), with the upper half of the word
/// set, over the thread's states.
#[test]
fn locale3_towlower_l() {
    Diff::new(entry!(0x00ed_d3f0, locale3::towlower_l(u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[
                0x41,
                0xffff,
                0x5a,
                0x61,
                0xc0,
                0xff,
                0x3a3,
                0x20ac,
                0x1_0041,
                0xffff_ffff,
            ]),
            Input::Of(&[LOCALE, INITIAL_LOCALE, 0]),
            Input::Of(THREADS),
        ])
        .setup(|e, case| {
            mb_world(e, 0, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}
