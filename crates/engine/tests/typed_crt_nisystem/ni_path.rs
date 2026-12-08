//! `NiPath`, `NiSearchPath`, `NiFilename` and `_splitpath_s` (`engine_typed::crt::ni_path`)
//! against their translations.
//!
//! Each case picks a path from [`PATHS`] (network shares, roots, drives, a letter outside `A`..`Z`
//! before a colon, `\.\` and `\..` parts, a lead byte, a name that starts with a dot, empty) and
//! writes it into a mapped area whose other bytes are `0x6b`; the exe's texts (`"\\"`, `"\"`,
//! `""`) and the default search path are written where the exe has them. What stands in: the
//! memory manager's deallocate, logging its words, and the thread's data block
//! `__getptd_noexit` finds (through `TlsGetValue`), whose multibyte table makes 0x81 a lead byte.
//! The runtime's string routines, `NiStrnicmp` and `NiFilename`'s join run as the family's.
//! Members stand in where a test names no family: `_getcwd` (it answers the buffer or 0) for its
//! caller, and `_errno` (a word in the area) and `_invalid_parameter` for `_splitpath_s`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{ni_path, CRT};

const AREA: u32 = 0x0512_0000;
const PATH: u32 = AREA + 0x10;
const OTHER: u32 = AREA + 0x110;
const OUT: u32 = AREA + 0x210;
const OBJECT: u32 = AREA + 0x400;
const LOG: u32 = AREA + 0xc00;
/// The thread's data block, its multibyte info (0x81 a lead byte) and locale info.
const PTD: u32 = 0x0513_0000;
const MBC: u32 = PTD + 0x800;
const LOCALE_INFO: u32 = PTD + 0xa00;
/// The FLS getter `TlsGetValue` hands back (it answers [`PTD`]).
const FLS_GETTER: u32 = 0x0e7f_0000;
/// `GetLastError`, `SetLastError` and `TlsGetValue`'s import slots.
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
/// The global multibyte and locale info pointers, and `__mbctype`'s lead bit for 0x81.
const GLOBAL_MBC: u32 = 0x011c_2218;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const LEAD_0X81: u32 = MBC + 0x1d + 0x81;
const LEAD_BIT: u8 = 4;
/// The runtime's data pages: the TLS index, the globals above.
const RUNTIME_DATA: u32 = 0x011c_1000;

const GETCWD: u32 = 0x00ec_cbdc;
const ERRNO: u32 = 0x00ec_85e3;
const INVALID_PARAMETER: u32 = 0x00ec_7c30;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const DOUBLE_BACKSLASH_TEXT: u32 = 0x010a_2564;
const BACKSLASH_TEXT: u32 = 0x0101_3444;
const EMPTY_TEXT: u32 = 0x0101_1584;
const DEFAULT_PATH: u32 = 0x011f_6120;
/// `NiSearchPath`'s `m_uiNextPath`, file path and reference path.
const NEXT_PATH: u32 = 4;
const FILE_PATH: u32 = 8;
const REFERENCE_PATH: u32 = 0x10c;

const PATHS: &[&[u8]] = &[
    b"",
    b"a",
    b"meshes\\a.nif",
    b"meshes/x//y\\\\z.b.nif",
    b"\\\\srv\\\\share\\a\\..\\b",
    b"//srv/share",
    b"\\dir\\x",
    b"/dir",
    b"c:\\data\\x\\..\\y\\.\\z",
    b"Z:d\\..\\e",
    b"1:dir",
    b"@:dir",
    b"..\\x\\y\\..\\z",
    b".\\a\\.\\b\\.\\c",
    b"a\\..\\c",
    b"dir.d/name",
    b"a\x81\\b.c",
    b"C:dir/name.ext",
    b"dir\\.hidden",
];

fn log(e: &mut Engine, words: &[u32]) {
    let n = e.mem.u32(LOG);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(LOG + 4 + 4 * (n + i as u32), *w);
    }
    e.mem.set_u32(LOG, n + words.len() as u32);
}

fn put(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, b) in text.iter().enumerate() {
        e.mem.set_u8(at + i as u32, *b);
    }
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// The area filled with `0x6b`, the exe's texts, the default path (empty or not) and the stand-ins.
fn world(e: &mut Engine, seed: u32) {
    e.map(AREA, 0x1000);
    for i in 0..0xc00 {
        e.mem.set_u8(AREA + i, 0x6b);
    }
    for page in [
        DOUBLE_BACKSLASH_TEXT,
        BACKSLASH_TEXT,
        EMPTY_TEXT,
        DEFAULT_PATH,
    ] {
        e.map(page & !0xfff, 0x1000);
    }
    put(e, DOUBLE_BACKSLASH_TEXT, b"\\\\");
    put(e, BACKSLASH_TEXT, b"\\");
    put(e, EMPTY_TEXT, b"");
    put(e, DEFAULT_PATH, if seed & 1 != 0 { b"def/p" } else { b"" });
    e.map(PTD, 0x1000);
    e.map(RUNTIME_DATA, 0x2000);
    e.mem.set_u32(PTD + 0x68, MBC);
    e.mem.set_u32(PTD + 0x6c, LOCALE_INFO);
    e.mem.set_u32(GLOBAL_MBC, MBC);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, LOCALE_INFO);
    e.mem.set_u8(LEAD_0X81, LEAD_BIT);
    e.register(GET_LAST_ERROR, |_, _| 0u32.into_ret());
    e.register(SET_LAST_ERROR, |_, _| Ret::default());
    e.register(TLS_GET_VALUE, |_, _| FLS_GETTER.into_ret());
    e.register(FLS_GETTER, |_, _| PTD.into_ret());
    e.register(MEMORY_DEALLOCATE, |e, a| {
        log(e, a);
        Ret::default()
    });
}

/// Every path, by index.
fn every_path() -> Input {
    const INDEXES: [u32; 19] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ];
    Input::Of(&INDEXES)
}

/// The case's path written at [`PATH`].
fn path(e: &mut Engine, case: &Case) -> u32 {
    world(e, case.word(0));
    put(e, PATH, PATHS[case.word(0) as usize]);
    PATH
}

#[test]
fn standardize() {
    Diff::new(entry!(0x00aa_2a00, ni_path::standardize(Ptr) -> bool))
        .family(&CRT)
        .inputs(&[every_path(), Input::Flag])
        .setup(|e, case| {
            let p = path(e, case);
            vec![if case.word(1) != 0 { p } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn removes_and_tests() {
    Diff::new(entry!(0x00aa_2a70, ni_path::remove_slash_dot_slash(Ptr)))
        .family(&CRT)
        .inputs(&[every_path()])
        .setup(|e, case| vec![path(e, case)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_2ac0, ni_path::remove_dot_dots(Ptr)))
        .family(&CRT)
        .inputs(&[every_path()])
        .setup(|e, case| vec![path(e, case)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_2c50, ni_path::strip_absolute_base(Ptr) -> Ptr))
        .family(&CRT)
        .inputs(&[every_path()])
        .setup(|e, case| vec![path(e, case)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_2cc0, ni_path::is_relative(Ptr) -> bool))
        .family(&CRT)
        .inputs(&[every_path()])
        .setup(|e, case| vec![path(e, case)])
        .run()
        .assert_same();
}

/// Bases with and without a trailing `\`, and sizes of 0, one short of the result, just enough
/// and ample.
#[test]
fn convert_to_absolute() {
    Diff::new(entry!(0x00aa_2ba0, ni_path::convert_to_absolute(Ptr, u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[2, 3, 12, 14]),
            Input::Of(&[8, 9]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            world(e, 0);
            let relative = PATHS[case.word(0) as usize];
            put(e, PATH, relative);
            let base: &[u8] = if case.word(1) == 8 {
                b"c:\\data"
            } else {
                b"c:\\data\\"
            };
            put(e, OTHER, base);
            let needed = (relative.len() + base.len() + 1) as u32 + u32::from(case.word(1) == 8);
            let size = [0, needed - 1, needed, 0x100][case.word(2) as usize];
            vec![OUT, size, PATH, OTHER]
        })
        .run()
        .assert_same();
}

#[test]
fn get_current_working_directory() {
    Diff::new(entry!(0x00aa_2d10, ni_path::get_current_working_directory(Ptr, u32) -> u32))
        .goes_by_address(&[GETCWD])
        .inputs(&[Input::Flag, Input::Of(&[0x40, 0x104])])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(LOG - 4, case.word(0));
            e.register(GETCWD, |e, a| {
                log(e, a);
                if e.mem.u32(LOG - 4) != 0 {
                    a[0].into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![OUT, case.word(1)]
        })
        .run()
        .assert_same();
}

/// A search path (`0x6b`-filled) with a file path, a reference path and a next path index.
fn search_path(e: &mut Engine, case: &Case) {
    world(e, case.word(1));
    put(e, OBJECT + FILE_PATH, PATHS[case.word(0) as usize]);
    put(e, OBJECT + REFERENCE_PATH, b"ref\\dir\\");
    e.mem.set_u32(OBJECT + NEXT_PATH, case.word(2));
}

#[test]
fn search_path_members() {
    Diff::new(entry!(0x00aa_2500, ni_path::search_path_reset(Ptr)))
        .family(&CRT)
        .inputs(&[Input::Of(&[3])])
        .setup(|e, _| {
            world(e, 0);
            e.mem.set_u32(OBJECT + NEXT_PATH, 3);
            vec![OBJECT]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00aa_2510, ni_path::search_path_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e, 0);
        vec![OBJECT, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00aa_2540,
        ni_path::search_path_set_file_path(Ptr, Ptr)
    ))
    .family(&CRT)
    .inputs(&[every_path(), Input::Flag])
    .setup(|e, case| {
        let p = path(e, case);
        vec![OBJECT, if case.word(1) != 0 { p } else { 0 }]
    })
    .run()
    .assert_same();
}

/// Every index from 0 to 5, with the default path empty and not.
#[test]
fn search_path_get_next_search_path() {
    Diff::new(
        entry!(0x00aa_2580, ni_path::search_path_get_next_search_path(Ptr, Ptr, u32) -> bool),
    )
    .family(&CRT)
    .inputs(&[
        Input::Of(&[2, 8, 15]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, case| {
        search_path(e, case);
        vec![OBJECT, OUT, 0x104]
    })
    .run()
    .assert_same();
}

#[test]
fn filename_construct() {
    Diff::new(entry!(0x00aa_27d0, ni_path::filename_construct(Ptr, Ptr) -> Ptr))
        .family(&CRT)
        .inputs(&[every_path()])
        .setup(|e, case| vec![OBJECT, path(e, case)])
        .run()
        .assert_same();
}

/// The invalid-argument report would go on into Watson's, so `_splitpath_s` names no family.
/// Each part's buffer and size: absent, a null buffer with a size, a buffer of size 0 (both
/// invalid), one that is too small for most parts, and one that is ample.
#[test]
fn splitpath_s() {
    const MODES: [u32; 5] = [0, 1, 2, 3, 4];
    Diff::new(entry!(
        0x00ec_7f1e,
        ni_path::splitpath_s(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32
    ))
    .goes_by_address(&[0x00ed_5c8d, ERRNO, INVALID_PARAMETER, 0x00ec_8d5f])
    .inputs(&[
        every_path(),
        Input::Flag,
        Input::Of(&MODES),
        Input::Of(&MODES),
        Input::Of(&MODES),
        Input::Of(&MODES),
    ])
    .max_cases(2048)
    .setup(|e, case| {
        let p = path(e, case);
        e.register(ERRNO, |e, _| {
            log(e, &[ERRNO]);
            (LOG - 4).into_ret()
        });
        e.register(INVALID_PARAMETER, |e, a| {
            log(e, a);
            Ret::default()
        });
        let mut words = vec![if case.word(1) != 0 { p } else { 0 }];
        for part in 0..4u32 {
            let buffer = OBJECT + 0x100 * part;
            let small = [2, 4, 4, 4][part as usize];
            let (b, s) = match case.word(2 + part as usize) {
                0 => (0, 0),
                1 => (0, 3),
                2 => (buffer, 0),
                3 => (buffer, small),
                _ => (buffer, 0x100),
            };
            words.push(b);
            words.push(s);
        }
        words
    })
    .run()
    .assert_same();
}
