//! The differential tests of `engine_typed::archives::finder` against its translations: the file
//! finder's lookups and file lists, `GetFile`, the file-name hash and its path splitters, the
//! extension index and print, the reference holder and the word array constructors.
//!
//! What stands in: the CRT string functions (working on guest memory), `_access` (a path exists
//! when it holds `ok`), the archive manager, the finder's two tests, the memory manager, `BSFile`
//! and the lists' callees. Their answers come from a page of words the setup fills per case, and
//! the string stand-ins count their calls there, so the memory compare checks loop counts too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::archives::{self, finder};

/// The stand-ins' answers and counters.
const CFG: u32 = 0x0310_0000;
const ARCHIVE_ANSWER: u32 = CFG;
const LOOSE_TEST_ANSWER: u32 = CFG + 4;
const SEARCH_TEST_ANSWER: u32 = CFG + 8;
const ALLOCATION_WORKS: u32 = CFG + 0xc;
const LOOSE_EXISTS_ANSWER: u32 = CFG + 0x10;
const ADDED_WORD: u32 = CFG + 0x14;
const STRLEN_CALLS: u32 = CFG + 0x20;
const TOLOWER_CALLS: u32 = CFG + 0x24;
const ACCESS_CALLS: u32 = CFG + 0x28;

const ARCHIVE_CONTAINS: u32 = 0x00af_6320;
const LOOKS_IN_LOOSE_FILES: u32 = 0x00b0_1bc0;
const LOOKS_IN_SEARCH_PATHS: u32 = 0x00b0_1be0;
const ACCESS: u32 = 0x00ec_bf05;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRCAT_S: u32 = 0x00ec_6bd2;
const STRNICMP: u32 = 0x00ec_7ec0;
const STRSTR: u32 = 0x00ec_7750;
const STRRCHR: u32 = 0x00ec_6e30;
const MEMCPY: u32 = 0x00ec_44d0;
const TOLOWER: u32 = 0x00ec_67aa;
const SPLITPATH: u32 = 0x00ec_7f1e;
const SEARCH_PATHS_ENABLED: u32 = 0x011a_cdf8;
const SEARCH_PATHS_DISABLED: u32 = 0x011a_cdf9;
const FILE_FINDER: u32 = 0x011f_81dc;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// `BSFile`'s vtable (`010a4764`, what the real constructor stores) and its `Open` slot, which
/// the test points at [`OPEN`].
const BSFILE_OPEN_SLOT: u32 = 0x010a_4764 + 0x20;
const BSFILE_SIZE: u32 = 0x158;
const NI_FILE_CONSTRUCT: u32 = 0x00aa_14b0;
const BSFILE_OPEN: u32 = 0x00af_f300;
const LIST_SIZE: u32 = 8;
const ARCHIVE_GET_FILE: u32 = 0x00af_5fa0;
const PATTERN_STAR: u32 = 0x010a_46bc;
const PATTERN_QUESTION: u32 = 0x010a_46c0;
const ADD_LOOSE_FILES: u32 = 0x00b0_1930;
const ARCHIVE_ADD_TO_FILE_LIST: u32 = 0x00af_6ba0;
const LIST_DESTRUCTOR: u32 = 0x0047_0470;
const LOOSE_FILE_EXISTS: u32 = 0x00b0_1af0;
const LIST_ADD_NAME: u32 = 0x005a_e3d0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const EXTENSION_TABLE: u32 = 0x011a_cfbc;
const PRINT_TO_BUFFER: u32 = 0x0040_6d00;
/// Past `.text`: `BSFile::Open` and the array's allocate.
const OPEN: u32 = 0x00ff_2000;
const ARRAY_ALLOCATE: u32 = 0x00ff_2010;
const FILL: u8 = 0x6b;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn bump(e: &mut Engine, counter: u32) {
    let n = e.mem.u32(counter);
    e.mem.set_u32(counter, n + 1);
}

fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let at = e.mem.alloc(0x200);
    e.mem.write(at, &[FILL; 0x200]);
    e.mem.set_cstr(at, s);
    at
}

fn filled(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![FILL; size as usize]);
    at
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// The data pages and every stand-in.
fn stand_ins(e: &mut Engine) {
    e.map(CFG, 0x1000);
    e.map(0x011a_c000, 0x1000);
    e.map(0x011f_6000, 0x3000);
    e.map(0x010a_4000, 0x1000);
    e.map(0x011c_1000, 0x1000);
    e.mem.set_cstr(PATTERN_STAR, b"*");
    e.mem.set_cstr(PATTERN_QUESTION, b"?");
    e.mem.set_u32(BSFILE_OPEN_SLOT, OPEN);
    for (i, x) in [&b""[..], b".nif", b".kf", b".dds", b".wav", b".adp"]
        .iter()
        .enumerate()
    {
        e.mem.write(EXTENSION_TABLE + 10 * i as u32, &[0; 10]);
        e.mem.set_cstr(EXTENSION_TABLE + 10 * i as u32, x);
    }
    e.register(ARCHIVE_CONTAINS, |e, _| ret(e.mem.u32(ARCHIVE_ANSWER)));
    e.register(LOOKS_IN_LOOSE_FILES, |e, _| {
        ret(e.mem.u32(LOOSE_TEST_ANSWER))
    });
    e.register(LOOKS_IN_SEARCH_PATHS, |e, _| {
        ret(e.mem.u32(SEARCH_TEST_ANSWER))
    });
    e.register(LOOSE_FILE_EXISTS, |e, _| {
        ret(e.mem.u32(LOOSE_EXISTS_ANSWER))
    });
    e.register(ACCESS, |e, a| {
        bump(e, ACCESS_CALLS);
        ret(if contains(&e.mem.cstr(a[0]), b"ok") {
            0
        } else {
            u32::MAX
        })
    });
    e.register(STRLEN, |e, a| {
        bump(e, STRLEN_CALLS);
        ret(e.mem.cstr(a[0]).len() as u32)
    });
    e.register(STRCPY_S, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        ret(0)
    });
    e.register(STRCAT_S, |e, a| {
        let mut s = e.mem.cstr(a[0]);
        s.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &s);
        ret(0)
    });
    e.register(STRNICMP, |e, a| {
        let n = a[2] as usize;
        let low =
            |s: Vec<u8>| -> Vec<u8> { s.iter().take(n).map(u8::to_ascii_lowercase).collect() };
        ret(u32::from(low(e.mem.cstr(a[0])) != low(e.mem.cstr(a[1]))))
    });
    e.register(STRSTR, |e, a| {
        let wanted = e.mem.u8(a[1]);
        let s = e.mem.cstr(a[0]);
        ret(s
            .iter()
            .position(|&c| c == wanted)
            .map_or(0, |i| a[0] + i as u32))
    });
    e.register(STRRCHR, |e, a| {
        let s = e.mem.cstr(a[0]);
        ret(s
            .iter()
            .rposition(|&c| u32::from(c) == a[1])
            .map_or(0, |i| a[0] + i as u32))
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(TOLOWER, |e, a| {
        bump(e, TOLOWER_CALLS);
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    e.register(ALLOCATE, |e, a| {
        if (a[1] == LIST_SIZE || a[1] == BSFILE_SIZE) && e.mem.u32(ALLOCATION_WORKS) == 0 {
            return ret(0);
        }
        let block = e.mem.alloc(a[1].max(16));
        e.mem.write(block, &vec![FILL; a[1].max(16) as usize]);
        ret(block)
    });
    e.register(DEALLOCATE, |_, _| ret(0));
    e.register(LIST_DESTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], 0x0d0d_0d0d);
        ret(0)
    });
    // The constructor's callees: `NiFile`'s constructor and `BSFile::Open`, which mode 1's
    // constructor calls for a short name.
    e.register(NI_FILE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x0c00_0000 + a[0]);
        ret(a[0])
    });
    e.register(BSFILE_OPEN, |e, a| {
        e.mem.set_u32(a[0] + 0x24, 0x0f00_0000 + (a[1] << 8) + a[2]);
        e.mem.set_u8(a[0] + 0x30, a[2] as u8 ^ 0x5a);
        ret(1)
    });
    e.register(OPEN, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0x0e00_0000 + a[1] + a[2]);
        ret(1)
    });
    e.register(ARCHIVE_GET_FILE, |e, a| {
        ret(0x0abc_0000 + a[1] + (a[2] << 4) + e.mem.u8(a[0]) as u32)
    });
    e.register(ADD_LOOSE_FILES, |e, a| {
        if a[2] != 0 {
            e.mem.set_u32(a[2] + 4, e.mem.u32(ADDED_WORD) >> 1);
        }
        ret(0)
    });
    e.register(ARCHIVE_ADD_TO_FILE_LIST, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0], e.mem.u32(ADDED_WORD));
        }
        ret(0)
    });
    e.register(LIST_ADD_NAME, |e, a| {
        let name = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], name);
        ret(0)
    });
    e.register(INTERLOCKED_INCREMENT, |_, _| ret(1));
    e.register(SPLITPATH, |e, a| {
        let path = e.mem.cstr(a[0]);
        let (drive, rest) = if path.get(1) == Some(&b':') {
            (path[..2].to_vec(), path[2..].to_vec())
        } else {
            (Vec::new(), path.clone())
        };
        let (dir, file) = match rest.iter().rposition(|&c| c == b'\\') {
            Some(i) => (rest[..=i].to_vec(), rest[i + 1..].to_vec()),
            None => (Vec::new(), rest),
        };
        let (name, ext) = match file.iter().rposition(|&c| c == b'.') {
            Some(i) => (file[..i].to_vec(), file[i..].to_vec()),
            None => (file, Vec::new()),
        };
        e.mem.set_cstr(a[1], &drive);
        e.mem.set_cstr(a[3], &dir);
        e.mem.set_cstr(a[5], &name);
        e.mem.set_cstr(a[7], &ext);
        ret(0)
    });
    e.register(PRINT_TO_BUFFER, |e, a| {
        e.mem.set_u32(a[0], a[3] ^ a[7]);
        ret(0)
    });
    e.register(ARRAY_ALLOCATE, |_, a| {
        ret(0x0b00_0000u32.wrapping_add(a[1] << 4))
    });
}

/// The search-path bytes: 0 off, 1 on, 2 on but disabled.
fn search_paths(e: &mut Engine, mode: u32) {
    e.mem.set_u8(SEARCH_PATHS_ENABLED, u8::from(mode != 0));
    e.mem.set_u8(SEARCH_PATHS_DISABLED, u8::from(mode == 2));
}

/// A finder whose first `count` search paths are: null, `data\`, `DATA\x\`, `ok\`.
fn finder_object(e: &mut Engine, count: u32) -> u32 {
    let this = filled(e, 0x10);
    let table = filled(e, 16);
    e.mem.set_u32(table, 0);
    for (i, p) in [&b"data\\"[..], b"DATA\\x\\", b"ok\\"].iter().enumerate() {
        let s = text(e, p);
        e.mem.set_u32(table + 4 * (i as u32 + 1), s);
    }
    e.mem.set_u32(this + 4, table);
    e.mem.set_u32(this + 8, count);
    this
}

const LOOKUP_PATHS: &[&[u8]] = &[b"a.nif", b"data\\ok", b"okfile", b"none"];

/// `00afe220`: every flag, answer and search-path state, paths found directly, under the last
/// prefix, under a later prefix after one the path already starts with, or not at all.
#[test]
fn look_up() {
    Diff::new(entry!(0x00af_e220, finder::look_up(Ptr, Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 6]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 2, 4]),
        ])
        .max_cases(1500)
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(ARCHIVE_ANSWER, case.word(1));
            e.mem.set_u32(LOOSE_TEST_ANSWER, case.word(2) | 0x100);
            e.mem.set_u32(SEARCH_TEST_ANSWER, case.word(3));
            search_paths(e, case.word(4));
            let this = finder_object(e, case.word(6));
            let path = text(e, LOOKUP_PATHS[case.word(5) as usize]);
            vec![this, path, case.word(0), 0x30 + case.word(0)]
        })
        .goes_by_address(&[
            0x00ec_6130,
            0x00ec_7ec0,
            0x00ec_65a6,
            0x00ec_6bd2,
            0x00ec_bf05,
        ])
        .run()
        .assert_same();
}

/// `00afe1f0` over the same answers.
#[test]
fn look_up_any() {
    Diff::new(entry!(0x00af_e1f0, finder::look_up_any(Ptr, Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(ARCHIVE_ANSWER, case.word(1));
            e.mem.set_u32(LOOSE_TEST_ANSWER, 1);
            e.mem.set_u32(SEARCH_TEST_ANSWER, 1);
            search_paths(e, 1);
            let this = finder_object(e, 4);
            let path = text(e, LOOKUP_PATHS[case.word(2) as usize]);
            vec![this, path, case.word(0)]
        })
        .goes_by_address(&[
            0x00ec_bf05,
            0x00ec_6130,
            0x00ec_7ec0,
            0x00ec_65a6,
            0x00ec_6bd2,
        ])
        .run()
        .assert_same();
}

const FIND_PATHS: &[&[u8]] = &[
    b"c:\\ok", b".\\ok", b"\\ok", b"x", b".x", b"\\none", b".\\\\ok",
];

/// `00afe0d0`: drive, `.\` and `\` paths, a null and a real output, -1 and other types.
#[test]
fn find() {
    Diff::new(entry!(0x00af_e0d0, finder::find(Ptr, Ptr, Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Flag,
            Input::Of(&[0, 2]),
            Input::Of(&[u32::MAX, 3]),
            Input::Flag,
        ])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(ARCHIVE_ANSWER, case.word(4));
            e.mem.set_u32(LOOSE_TEST_ANSWER, 1);
            search_paths(e, 1);
            let this = finder_object(e, 4);
            let path = text(e, FIND_PATHS[case.word(0) as usize]);
            let out = if case.word(1) == 1 {
                filled(e, 0x104)
            } else {
                0
            };
            vec![this, path, out, case.word(2), case.word(3)]
        })
        .goes_by_address(&[0x00ec_65a6, 0x00ec_bf05])
        .run()
        .assert_same();
}

/// `GetFile`'s world: the finder (or none), the answers, a path; whether the case stops (a loose
/// file whose allocation fails: the exe opens through a null file too).
fn get_file_world(e: &mut Engine, case: &Case) -> u32 {
    stand_ins(e);
    if case.word(0) == 1 {
        let this = finder_object(e, 0);
        e.mem.set_u32(FILE_FINDER, this);
    }
    e.mem.set_u32(ARCHIVE_ANSWER, case.word(2));
    e.mem.set_u32(LOOSE_TEST_ANSWER, 1);
    e.mem.set_u32(ALLOCATION_WORKS, case.word(3));
    search_paths(e, 1);
    text(e, if case.word(4) == 1 { b"ok.x" } else { b"no.x" })
}

fn get_file_stops(case: &Case) -> bool {
    case.word(0) == 1
        && case.word(1) != 1
        && case.word(2) == 0
        && case.word(3) == 0
        && case.word(4) == 1
}

const GET_FILE_INPUTS: &[Input] = &[
    Input::Flag,
    Input::Of(&[0, 1, 3]),
    Input::Flag,
    Input::Flag,
    Input::Flag,
];

/// `00afdf20`: no finder, mode 1 (its `BSFile` made and opened by the constructor), archived,
/// loose, missing, a failed allocation.
#[test]
fn get_file_ov2() {
    Diff::new(entry!(0x00af_df20, finder::get_file_ov2(Ptr, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(GET_FILE_INPUTS)
        .expect_stops(get_file_stops)
        .setup(|e, case| {
            let path = get_file_world(e, case);
            vec![path, case.word(1), 0x500 + case.word(4), 7 + case.word(2)]
        })
        .goes_by_address(&[0x00ec_65a6, 0x00ec_bf05, 0x00ec_6130])
        .run()
        .assert_same();
}

/// `00afdf00` over the same world.
#[test]
fn get_file() {
    Diff::new(entry!(0x00af_df00, finder::get_file(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(GET_FILE_INPUTS)
        .expect_stops(get_file_stops)
        .setup(|e, case| {
            let path = get_file_world(e, case);
            vec![path, case.word(1), 0x600 + case.word(3)]
        })
        .goes_by_address(&[0x00ec_65a6, 0x00ec_bf05, 0x00ec_6130])
        .run()
        .assert_same();
}

const PATTERNS: &[&[u8]] = &[b"", b"a\\*.x", b"a?", b"a\\b.x", b"b.x"];

/// The file lists' world; the pattern word (0 for null) and whether the list ends null with no
/// list made, which the exe then reads (a stop).
fn list_world(e: &mut Engine, case: &Case) -> (u32, u32, u32) {
    stand_ins(e);
    let p = case.word(0) as usize;
    let pattern = if p == 0 { 0 } else { text(e, PATTERNS[p]) };
    let second = if case.word(1) == 1 {
        text(e, b"dd\\e\\f.y")
    } else if case.word(1) == 2 {
        text(e, b"f")
    } else {
        0
    };
    let list = if case.word(2) == 1 {
        let l = filled(e, 8);
        e.mem.set_u32(l, 0);
        e.mem.set_u32(l + 4, 0);
        l
    } else {
        0
    };
    e.mem.set_u32(ALLOCATION_WORKS, case.word(3));
    e.mem.set_u32(ADDED_WORD, case.word(4) * 0x4444);
    search_paths(e, case.word(5));
    e.mem.set_u32(LOOSE_EXISTS_ANSWER, case.word(6) & 1);
    e.mem.set_u32(ARCHIVE_ANSWER, case.word(6) >> 1);
    (pattern, second, list)
}

const LIST_INPUTS: &[Input] = &[
    Input::Of(&[0, 1, 2, 3, 4]),
    Input::Of(&[0, 1, 2]),
    Input::Flag,
    Input::Flag,
    Input::Flag,
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1, 2, 3]),
];

fn list_stops(case: &Case, plain_only: bool) -> bool {
    let reached = plain_only || (case.word(0) != 0 && case.word(1) != 0);
    reached && case.word(2) == 0 && case.word(3) == 0
}

/// `00afe420`: null pattern or second, wildcards and plain names, a given or made list, a failed
/// allocation, the search paths, lists left empty or filled.
#[test]
fn build_file_list() {
    Diff::new(entry!(0x00af_e420, finder::build_file_list(Ptr, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(LIST_INPUTS)
        .max_cases(1500)
        .expect_stops(|case| list_stops(case, false))
        .setup(|e, case| {
            let (pattern, second, list) = list_world(e, case);
            vec![pattern, second, 0x21 + case.word(4), list]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_44d0, 0x00ec_6bd2])
        .run()
        .assert_same();
}

/// `00afe400` over the same world, its list always made.
#[test]
fn build_new_file_list() {
    Diff::new(entry!(0x00af_e400, finder::build_new_file_list(Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(LIST_INPUTS)
        .max_cases(1500)
        .expect_stops(|case| case.word(0) != 0 && case.word(1) != 0 && case.word(3) == 0)
        .setup(|e, case| {
            let (pattern, second, _) = list_world(e, case);
            vec![pattern, second]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_44d0, 0x00ec_6bd2])
        .run()
        .assert_same();
}

/// `00afe5b0`: found loose or in an archive or not, `\` in both names or not.
#[test]
fn plain_file_list() {
    Diff::new(entry!(0x00af_e5b0, finder::plain_file_list(u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[3, 4]),
            Input::Of(&[1, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .expect_stops(|case| list_stops(case, true))
        .setup(|e, case| {
            let (pattern, second, list) = list_world(e, case);
            vec![pattern, second, 0x77, list]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_44d0, 0x00ec_6bd2])
        .run()
        .assert_same();
}

/// `00afcde0`: capacity below, at and above the count, zeros; the count's loop.
#[test]
fn array_construct() {
    Diff::new(entry!(0x00af_cde0, finder::array_construct(Ptr, u32, u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 3, 5, u32::MAX]), Input::Of(&[0, 1, 3, 7])])
        .setup(|e, case| {
            stand_ins(e);
            let this = filled(e, 0x10);
            let vtable = filled(e, 8);
            e.mem.set_u32(vtable + 4, ARRAY_ALLOCATE);
            e.mem.set_u32(this, vtable);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// `00afcfe0`: each of the four bytes at 0, 0x7f, 0x80 and 0xff.
#[test]
fn extension_index() {
    const BYTES: &[u32] = &[0, 0x7f, 0x80, 0xff];
    Diff::new(entry!(0x00af_cfe0, finder::extension_index(Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(BYTES),
            Input::Of(BYTES),
            Input::Of(BYTES),
            Input::Of(BYTES),
        ])
        .setup(|e, case| {
            let this = filled(e, 8);
            for i in 0..4 {
                e.mem.set_u8(this + i as u32, case.word(i) as u8);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// `00afd230`: the held word null or not before.
#[test]
fn holder_construct() {
    Diff::new(entry!(0x00af_d230, finder::holder_construct(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 0x1234, 0x6b6b_6b6b])])
        .setup(|e, case| {
            stand_ins(e);
            let this = filled(e, 4);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

const NAMES: &[&[u8]] = &[b"", b"A", b"aB", b"abc", b"aBcDe", b"Q\0zz"];
const EXTENSIONS: &[&[u8]] = &[b".NIF", b".kf", b".dds", b".wav", b".adp", b".txt", b".WAV"];

/// `00afd4e0`: empty, one, two, three, five and 300-character names (the length byte wraps), no
/// extension and each of the table's and one outside it.
#[test]
fn hash_name() {
    Diff::new(entry!(0x00af_d4e0, finder::hash_name(Ptr, Ptr, Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let n = case.word(0) as usize;
            let long: Vec<u8> = (0..300).map(|i| b'A' + (i % 26) as u8).collect();
            let name = text(e, if n == 6 { &long } else { NAMES[n] });
            let x = case.word(1) as usize;
            let extension = if x == 0 {
                0
            } else {
                text(e, EXTENSIONS[x - 1])
            };
            let out = filled(e, 8);
            vec![name, extension, out]
        })
        .goes_by_address(&[0x00ec_67aa])
        .run()
        .assert_same();
}

const PATHS: &[&[u8]] = &[
    b"meshes\\clutter\\cup.nif",
    b"cup.NIF",
    b"c:\\x\\",
    b"\\a.dds",
    b"c:y.kf",
];

/// `00afd270` over paths with and without a directory or a drive.
#[test]
fn hash_path() {
    Diff::new(entry!(0x00af_d270, finder::hash_path(Ptr, Ptr, Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            stand_ins(e);
            let path = text(e, PATHS[case.word(0) as usize]);
            vec![path, filled(e, 8), filled(e, 8)]
        })
        .goes_by_address(&[0x00ec_67aa, 0x00ec_65a6, 0x00ec_6bd2, 0x00ec_6130])
        .run()
        .assert_same();
}

/// `00afd390`: every path under modes 0, 1, 2 and another.
#[test]
fn hash_path_by_mode() {
    Diff::new(entry!(0x00af_d390, finder::hash_path_by_mode(Ptr, Ptr, u32) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 7])])
        .setup(|e, case| {
            stand_ins(e);
            let path = text(e, PATHS[case.word(0) as usize]);
            vec![filled(e, 8), path, case.word(1)]
        })
        .goes_by_address(&[0x00ec_67aa, 0x00ec_65a6, 0x00ec_6bd2, 0x00ec_6130])
        .run()
        .assert_same();
}

/// `00afd860`: a null and a real buffer, varied hashes.
#[test]
fn print_hash() {
    Diff::new(entry!(0x00af_d860, finder::print_hash(Ptr, u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Flag, Input::Of(&[0x0403_0201, 0x80ff_7f00])])
        .setup(|e, case| {
            stand_ins(e);
            let this = filled(e, 8);
            e.mem.set_u32(this, case.word(1));
            e.mem.set_u32(this + 4, !case.word(1));
            let out = if case.word(0) == 1 {
                filled(e, 0x20)
            } else {
                0
            };
            vec![this, out]
        })
        .run()
        .assert_same();
}

/// The search-path loop's call counts: three non-null prefixes measured, the loose test and the
/// three candidates checked, the last (`ok\\none`) found.
#[test]
fn look_up_asks_every_search_path() {
    let mut e = Engine::new();
    stand_ins(&mut e);
    e.mem.set_u32(LOOSE_TEST_ANSWER, 1);
    e.mem.set_u32(SEARCH_TEST_ANSWER, 1);
    search_paths(&mut e, 1);
    let this = finder_object(&mut e, 4);
    let path = text(&mut e, b"none");
    assert_eq!(
        finder::look_up(&mut e, Ptr::new(this), Ptr::new(path), 0, 0xffff),
        1
    );
    assert_eq!(e.mem.u32(STRLEN_CALLS), 3);
    assert_eq!(e.mem.u32(ACCESS_CALLS), 4);
}

/// The hash's loops: one `tolower` for the first, two in the middle, two at the end, four for the
/// extension.
#[test]
fn hash_name_lowers_each_character_once() {
    let mut e = Engine::new();
    stand_ins(&mut e);
    let name = text(&mut e, b"aBcDe");
    let extension = text(&mut e, b".nif");
    let out = filled(&mut e, 8);
    finder::hash_name(&mut e, Ptr::new(name), Ptr::new(extension), Ptr::new(out));
    assert_eq!(e.mem.u32(TOLOWER_CALLS), 9);
    assert_eq!(e.mem.u8(out + 2), 5);
}
