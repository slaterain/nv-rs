//! The differential tests of the archives family's file questions, file lists, extension types
//! and `Archive` constructor (`engine_typed::archives::{file_queries, file_list, extension,
//! archive_object}`) against their translations. Each test builds the archive list in guest
//! memory (archives filled with 0x6b6b6b6b, then their reference counts, type bits, flags and
//! directory tables) and stands in for what does work outside the family: the memory manager (a
//! bump allocator logging each size), the imports (each logging its word), the CRT string calls
//! and `_splitpath_s`, the overridable `00afac20` and `00afb2a0`, the list's add, `BSRandom`, and
//! under `BSFile`'s constructor and buffer size (run natively) `NiFile`'s constructor, seek and
//! flush, `_access`, the overridable `BSFile::Open` and the file's read. The trim and the hashes
//! run natively too: the archives' file entries are the hashes of their names and their
//! directories are keyed around the hash of the directory a case asks for, both made in the
//! setup by the hash's translation. `seed` varies the stand-ins' answers.

#![allow(clippy::cast_possible_truncation)]

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::archives::{self, archive_object, extension, file_list, file_queries};

/// The CRT functions the typed code calls with `typed_call!` (the CRT family is not named here,
/// so they go by address to their translations or the stand-ins).
const CRT_BY_ADDRESS: &[u32] = &[
    0x00ec_6130,
    0x00ec_65a6,
    0x00ec_68e4,
    0x00ec_6bd2,
    0x00ec_923c,
    0x00ec_67aa,
    0x00ec_8a19,
    0x00ec_bf05,
];
const LOG: u32 = 0x0300_0000;
const HEAP: u32 = 0x0310_0000;
const DISK: u32 = 0x0320_0000;
const STRINGS: u32 = 0x0330_0000;
const LIST: u32 = 0x011f_8160;
const ROWS: u32 = 0x011f_8190;
const TABLE: u32 = 0x011a_ce08;
const GLOBALS: [u32; 6] = [
    0x011f_8000,
    0x011a_c000,
    0x011c_4000,
    0x011f_4000,
    0x010a_4000,
    0x010a_2000,
];
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRCAT_S: u32 = 0x00ec_6bd2;
const STRRCHR: u32 = 0x00ec_6e30;
const STRICMP: u32 = 0x00ec_68e4;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const DELETE_THIS: u32 = 0x00ff_1000;
const READ: u32 = 0x00ff_1010;
const GET_SIZE: u32 = 0x00ff_1020;
const TOLOWER: u32 = 0x00ec_67aa;
const SPLITPATH: u32 = 0x00ec_7f1e;
const ACCESS: u32 = 0x00ec_bf05;
/// The `"Data\"` and `"data\"` the trim drops.
const DATA_PREFIX_UPPER: u32 = 0x010a_4820;
const DATA_PREFIX_LOWER: u32 = 0x010a_4828;
/// The name hash's constructor (`00afd390`), which the setup runs translated to make the
/// fixture's hashes.
const HASH: u32 = 0x00af_d390;
const COMPARE: u32 = 0x00af_cf00;
const ASSIGN: u32 = 0x00af_c770;
const HEADER: u32 = 0x00af_d8b0;
const KEEPS_NAMES: u32 = 0x00af_d020;
const PER_FILE: u32 = 0x00af_ac20;
const VALID: u32 = 0x00af_b2a0;
const LIST_ADD: u32 = 0x005a_e3d0;
const RANDOM_NEW: u32 = 0x00aa_5140;
const RANDOM_UINT: u32 = 0x00aa_5230;
/// Under `BSFile`'s constructor and buffer size: `NiFile`'s constructor, seek and flush, and the
/// overridable `BSFile::Open`; the `Archive` vtable's `ReadF` slot, which the plain read
/// (`00aff9d0`) calls.
const NI_FILE_CONSTRUCT: u32 = 0x00aa_14b0;
const NI_FILE_SEEK: u32 = 0x00aa_16d0;
const NI_FILE_FLUSH: u32 = 0x00aa_15a0;
const BSFILE_OPEN: u32 = 0x00af_f300;
const ARCHIVE_READ_SLOT: u32 = 0x010a_45ac + 0x44;
const INVALIDATE: u32 = 0x00af_ad00;
const STAT: u32 = 0x00ec_923c;
/// The directory the tests that pass hashes ask for, high word first: the last directory of
/// the archive that finds it. The tests that hash a path use its directory's hash instead.
const TARGET: (u32, u32) = (0x0011_2233, 0x4455_6677);
const TARGET_KEY: u64 = ((TARGET.1 as u64) << 32) | TARGET.0 as u64;
/// The names of each directory's files, in hash order (each name's middle character adds to
/// the hash's high word); their extension is the table's `abx`.
const FILE_NAMES: [&[u8]; 8] = [
    b"f0ab.abx",
    b"f1ab.abx",
    b"f2ab.abx",
    b"f3ab.abx",
    b"f4ab.abx",
    b"f5ab.abx",
    b"f6ab.abx",
    b"f7ab.abx",
];
const NAME_SLOT: u32 = 9;
/// Where the stand-ins read the seed.
const SEED: u32 = STRINGS + 0x1ffc;

fn seed_of(e: &Engine) -> u32 {
    e.mem.u32(SEED)
}

/// A stand-in logging its first `words` words under `tag` and answering `answer`.
macro_rules! logger {
    ($tag:expr, $words:expr, $answer:expr) => {
        |e: &mut Engine, a: &[u32]| {
            for &w in &a[..$words] {
                log(e, $tag, w);
            }
            ret($answer)
        }
    };
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn logged(e: &Engine, tag: u32) -> u32 {
    (0..e.mem.u32(LOG))
        .filter(|n| e.mem.u32(LOG + 4 + 8 * n) == tag)
        .count() as u32
}

fn cstr(e: &Engine, mut at: u32) -> Vec<u8> {
    let mut v = Vec::new();
    if at == 0 {
        return v;
    }
    while e.mem.u8(at) != 0 {
        v.push(e.mem.u8(at));
        at += 1;
    }
    v
}

fn put(e: &mut Engine, at: u32, s: &[u8]) {
    for (i, b) in s.iter().enumerate() {
        e.mem.set_u8(at + i as u32, *b);
    }
    e.mem.set_u8(at + s.len() as u32, 0);
}

/// A string in the strings page, at its `n`th 64-byte slot.
fn string(e: &mut Engine, n: u32, s: &[u8]) -> u32 {
    put(e, STRINGS + 64 * n, s);
    STRINGS + 64 * n
}

/// The stand-ins; `seed` varies their answers.
fn stand_ins(e: &mut Engine, seed: u32) {
    for (at, size) in [
        (LOG, 0x1_0000),
        (HEAP, 0x1_0000),
        (DISK, 0x1000),
        (STRINGS, 0x2000),
    ] {
        e.map(at, size);
    }
    for page in GLOBALS {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(SEED, seed);
    e.mem.set_u32(0x010a_45ac + 0x28, GET_SIZE);
    e.mem.set_u32(HEAP + 0xfff0, HEAP);
    e.register(ALLOCATE, |e, a| {
        log(e, 1, a[1]);
        let top = e.mem.u32(HEAP + 0xfff0) + 0x10;
        let size = a[1].min(0x400);
        e.mem.set_u32(HEAP + 0xfff0, top + ((size + 15) & !15));
        for i in 0..size.div_ceil(4) {
            e.mem.set_u32(top + 4 * i, 0x6b6b_6b6b);
        }
        ret(top)
    });
    e.register(DEALLOCATE, |e, a| {
        log(e, 2, a[1]);
        ret(0)
    });
    e.register(0x00fd_f05c, logger!(20, 1, 20));
    e.register(0x00fd_f100, logger!(21, 1, 21));
    e.register(0x00fd_f054, logger!(22, 1, 22));
    e.register(0x00fd_f060, logger!(23, 0, 23));
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 24, a[0]);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        log(e, 25, a[0]);
        ret(n)
    });
    e.register(DELETE_THIS, |e, a| {
        log(e, 5, a[0]);
        ret(0)
    });
    e.register(STRLEN, |e, a| ret(cstr(e, a[0]).len() as u32));
    e.register(STRCPY_S, |e, a| {
        let s = cstr(e, a[2]);
        put(e, a[0], &s);
        log(e, 3, a[1]);
        ret(0)
    });
    e.register(STRCAT_S, |e, a| {
        let mut s = cstr(e, a[0]);
        s.extend(cstr(e, a[2]));
        put(e, a[0], &s);
        log(e, 4, a[1]);
        ret(0)
    });
    e.register(STRRCHR, |e, a| {
        let s = cstr(e, a[0]);
        ret(s
            .iter()
            .rposition(|&b| u32::from(b) == a[1])
            .map_or(0, |i| a[0] + i as u32))
    });
    e.register(STRICMP, |e, a| {
        let x = cstr(e, a[0]).to_ascii_lowercase();
        let y = cstr(e, a[1]).to_ascii_lowercase();
        ret(x.cmp(&y) as i32 as u32)
    });
    put(e, DATA_PREFIX_UPPER, b"Data\\");
    put(e, DATA_PREFIX_LOWER, b"data\\");
    e.register(TOLOWER, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    // `_splitpath_s`: drive, directory (through the last `\`), name and extension.
    e.register(SPLITPATH, |e, a| {
        let path = cstr(e, a[0]);
        let (drive, rest) = if path.get(1) == Some(&b':') {
            (path[..2].to_vec(), path[2..].to_vec())
        } else {
            (Vec::new(), path.clone())
        };
        let (directory, file) = match rest.iter().rposition(|&c| c == b'\\') {
            Some(i) => (rest[..=i].to_vec(), rest[i + 1..].to_vec()),
            None => (Vec::new(), rest),
        };
        let (name, extension) = match file.iter().rposition(|&c| c == b'.') {
            Some(i) => (file[..i].to_vec(), file[i..].to_vec()),
            None => (file, Vec::new()),
        };
        put(e, a[1], &drive);
        put(e, a[3], &directory);
        put(e, a[5], &name);
        put(e, a[7], &extension);
        ret(0)
    });
    e.register(VALID, |e, a| {
        let seed = seed_of(e);
        log(e, 8, a[1]);
        ret(u32::from((a[1] >> 4) % 5 != seed % 5))
    });
    // `005ae3d0`: the name into the head, the head's old one into a new node after it.
    e.register(LIST_ADD, |e, a| {
        log(e, 9, a[0]);
        let held = e.mem.u32(a[1]);
        log(e, 9, held);
        if held != 0 {
            let item = e.mem.u32(a[0]);
            if item != 0 {
                let added = e.mem.alloc(8);
                e.mem.set_u32(added, item);
                e.mem.set_u32(added + 4, e.mem.u32(a[0] + 4));
                e.mem.set_u32(a[0] + 4, added);
            }
            e.mem.set_u32(a[0], held);
        }
        ret(0)
    });
    e.register(RANDOM_NEW, |e, a| {
        log(e, 11, a[0]);
        ret(a[0])
    });
    e.register(RANDOM_UINT, |e, a| {
        let seed = seed_of(e);
        log(e, 12, a[1]);
        ret((seed + 1) % a[1].max(1))
    });
    e.register(PER_FILE, |e, a| {
        for &w in &a[..4] {
            log(e, 13, w);
        }
        ret(0)
    });
    // The extension table: 27 sorted rows `a?x`, typed by row.
    for i in 0..27u32 {
        let row = TABLE + 8 * i;
        e.mem.set_u8(row, b'a' + (i / 5) as u8);
        e.mem.set_u8(row + 1, b'a' + (i % 5) as u8);
        e.mem.set_u8(row + 2, b'x');
        e.mem.set_u8(row + 3, 0);
        e.mem.set_u32(row + 4, 0x1000 + i * 3);
    }
}

/// An 8-byte hash at `at` as one number, its high word first (the order the archives' searches
/// compare in).
fn hash_key(e: &Engine, at: u32) -> u64 {
    (u64::from(e.mem.u32(at + 4)) << 32) | u64::from(e.mem.u32(at))
}

/// Writes the hash `key` at `at`.
fn set_hash(e: &mut Engine, at: u32, key: u64) {
    e.mem.set_u32(at, key as u32);
    e.mem.set_u32(at + 4, (key >> 32) as u32);
}

/// The name hash `00afd390` makes of `text` (run translated, as the setup runs it): of its name
/// and extension (mode 0) or of its directory (mode 1).
fn hash_of(e: &mut Engine, text: &[u8], mode: u32) -> u64 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    put(e, at, text);
    let hash = e.mem.alloc(8);
    e.call(HASH, &args![hash, at, mode]);
    hash_key(e, hash)
}

/// The hashes of [`FILE_NAMES`], which rise.
fn file_keys(e: &mut Engine) -> [u64; 8] {
    let keys = FILE_NAMES.map(|name| hash_of(e, name, 0));
    assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
    keys
}

/// One archive, filled with 0x6b6b6b6b: its type bits, count and flags; its directories'
/// file counts, sorted directory hashes (the last one `target` when it `finds`, all past it
/// otherwise), file N's entry the hash of [`FILE_NAMES`]` N` (from `files`) with its size, and
/// those names kept in a table.
#[allow(clippy::too_many_arguments)]
fn archive(
    e: &mut Engine,
    types: u16,
    refs: u32,
    flags: u8,
    finds: bool,
    counts: &[u32],
    target: u64,
    files: &[u64; 8],
) -> u32 {
    let a = e.mem.alloc(0x1d0);
    for i in 0..0x1d0 / 4 {
        e.mem.set_u32(a + 4 * i, 0x6b6b_6b6b);
    }
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable + 4, DELETE_THIS);
    e.mem.set_u32(a + 0x158, vtable);
    e.mem.set_u32(a + 0x15c, refs);
    e.mem.set_u32(a + 0x16c, 0);
    e.mem.set_u32(a + 0x170, counts.len() as u32);
    e.mem.set_u16(a + 0x180, types);
    e.mem.set_u8(a + 0x1b4, flags);
    let names = e.mem.alloc(NAME_SLOT * 8);
    for (f, name) in FILE_NAMES.iter().enumerate() {
        put(e, names + NAME_SLOT * f as u32, name);
    }
    let rows = e.mem.alloc(4 * counts.len().max(1) as u32);
    e.mem.set_u32(a + 0x1c0, names);
    e.mem.set_u32(a + 0x1c4, rows);
    let table = e.mem.alloc(16 * counts.len().max(1) as u32);
    e.mem.set_u32(a + 0x184, table);
    let n = counts.len() as u64;
    for (d, &count) in counts.iter().enumerate() {
        let files_at = e.mem.alloc(16 * count.max(1));
        let row = e.mem.alloc(4 * count.max(1));
        e.mem.set_u32(rows + 4 * d as u32, row);
        let dir = table + 16 * d as u32;
        let key = if finds {
            target.wrapping_sub(n - 1).wrapping_add(d as u64)
        } else {
            target.wrapping_add(1 + d as u64)
        };
        set_hash(e, dir, key);
        e.mem.set_u32(dir + 8, count);
        e.mem.set_u32(dir + 0xc, files_at);
        for f in 0..count {
            let entry = files_at + 16 * f;
            e.mem.set_u32(row + 4 * f, NAME_SLOT * f);
            set_hash(e, entry, files[f as usize]);
            e.mem
                .set_u32(entry + 8, 0xc000_0000 | ((0x50 - 7 * f) % 0x31));
            e.mem.set_u32(entry + 0xc, f << 31);
        }
    }
    a
}

/// The list of `archives`, in order (a null archive where one is 0).
fn list(e: &mut Engine, archives: &[u32]) {
    let mut next = 0;
    for &a in archives.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, a);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    e.mem.set_u32(LIST, next);
}

/// Four archives and a null node over the stand-ins: types 1, 2, 1|4 (count 0: deleted when
/// released) and 0, the one `seed % 4` names finding the directory `target`.
fn archives(e: &mut Engine, seed: u32, target: u64) -> Vec<u32> {
    let files = file_keys(e);
    let finder = seed % 4;
    let a = archive(e, 1, 1, 0, finder == 0, &[3, 2], target, &files);
    let b = archive(e, 2, 2, 0, finder == 1, &[0], target, &files);
    let c = archive(e, 5, 0, 0x20, finder == 2, &[1, 4, 6], target, &files);
    let d = archive(e, 0, 1, 0x20, finder == 3, &[2], target, &files);
    list(e, &[a, 0, b, c, d]);
    vec![a, b, c, d]
}

/// The stand-ins and [`archives`] finding [`TARGET`].
fn world(e: &mut Engine, seed: u32) -> Vec<u32> {
    stand_ins(e, seed);
    archives(e, seed, TARGET_KEY)
}

/// The stand-ins and [`archives`] finding the directory of `path`, as the hash makes it.
fn world_for(e: &mut Engine, seed: u32, path: &[u8]) -> Vec<u32> {
    stand_ins(e, seed);
    let target = hash_of(e, path, 1);
    archives(e, seed, target)
}

const SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
const TYPES: &[u32] = &[1, 2, 4, 6, 0, 0xffff, 0x1_0001];

/// `00af6690` over the list under every mask, the directory in the archive `seed % 4` names and
/// the file found there or not.
#[test]
fn first_file_entry() {
    Diff::new(entry!(0x00af_6690, file_queries::first_file_entry(u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[0x00af_ce90])
        .inputs(&[Input::Of(SEEDS), Input::Of(TYPES)])
        .setup(|e, case| {
            world(e, case.word(0));
            let files = file_keys(e);
            let hashes = e.mem.alloc(16);
            set_hash(e, hashes, TARGET_KEY);
            set_hash(e, hashes + 8, files[(2 * (case.word(0) % 3) + 1) as usize]);
            vec![case.word(1), hashes, hashes + 8, 0]
        })
        .run()
        .assert_same();
}

/// `00af67d0` for each row and slot, empty slots, and entries in the archive (the second row's for
/// file 1) or in none.
#[test]
fn entry_name() {
    Diff::new(entry!(0x00af_67d0, file_queries::entry_name(u32, u32, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2, 8]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let archives = world(e, case.word(0));
            for (i, &a) in archives.iter().enumerate() {
                e.mem.set_u32(ROWS + 4 * i as u32, a);
                e.mem.set_u32(ROWS + 0x24 + 4 * (i as u32 + 1), a);
            }
            let index = case.word(1).min(3) as usize;
            let table = e.mem.u32(archives[index] + 0x184);
            let entry = match case.word(2) {
                2 => {
                    let stray = e.mem.alloc(16);
                    e.mem.set_u32(stray + 0xc, 0x8000_0000);
                    stray
                }
                f => e.mem.u32(table + 0xc) + 16 * f,
            };
            let out = e.mem.alloc(0x104);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            vec![case.word(1), entry, out]
        })
        .run()
        .assert_same();
}

/// The paths `00af7400` and `00af7800` are asked: a file in a directory, a directory ending in
/// `\`, one with no `\`, and extensions in the table and not.
const PATHS: [&[u8]; 4] = [b"dir\\sub\\x.acx", b"dir\\sub\\", b"abx", b"meshes\\a.zzz"];

fn pick_setup(e: &mut Engine, case: &engine_core::typed::diff::Case) -> Vec<u32> {
    let path = PATHS[case.word(1) as usize];
    world_for(e, case.word(0), path);
    e.mem.set_u32(0x011c_4b4c, case.word(0) & 1);
    let path = string(e, 0, path);
    let out = e.mem.alloc(0x104);
    e.mem.set_u32(out, 0x6b6b_6b6b);
    vec![path, out, case.word(2)]
}

/// `00af7400` for every path, mask and seed (which archive finds the directory).
#[test]
fn random_file_in_directory() {
    Diff::new(entry!(0x00af_7400, file_queries::random_file_in_directory(u32, u32, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[ASSIGN])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0xffff, 1, 2, 4, 7]),
        ])
        .setup(pick_setup)
        .run()
        .assert_same();
}

/// `00af7800` likewise, the smallest file found over each directory's files.
#[test]
fn smallest_file_in_directory() {
    Diff::new(entry!(0x00af_7800, file_queries::smallest_file_in_directory(u32, u32, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[ASSIGN])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0xffff, 1, 2, 4, 7]),
        ])
        .setup(pick_setup)
        .run()
        .assert_same();
}

/// The pick reads every file: of the 6 files of archive `c`'s last directory, the fifth (`f4ab`)
/// is the smallest.
#[test]
fn smallest_file_reads_every_file() {
    let mut e = Engine::new_untyped_for_test();
    world_for(&mut e, 2, PATHS[0]);
    let path = string(&mut e, 0, PATHS[0]);
    let out = e.mem.alloc(0x104);
    assert!(file_queries::smallest_file_in_directory(
        &mut e, path, out, 4
    ));
    assert_eq!(cstr(&e, out), b"dir\\sub\\f4ab.abx".to_vec());
}

/// `00af7c40` over the list, with an empty node ending it early in some seeds (a null archive
/// elsewhere has its type bits read at address 0x180, as the exe does, so none is listed).
#[test]
fn each_archive_per_file() {
    Diff::new(entry!(
        0x00af_7c40,
        file_queries::each_archive_per_file(u32, u32, u32)
    ))
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .inputs(&[Input::Of(SEEDS), Input::Of(TYPES)])
    .setup(|e, case| {
        let seed = case.word(0);
        let archives = world(e, seed);
        if seed & 1 != 0 {
            list(e, &[archives[0], archives[1], 0]);
        } else {
            list(e, &archives);
        }
        if seed == 6 {
            e.mem.set_u32(LIST, 0);
        }
        vec![0x1234, 0x5678, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `00af7c40` calls `00afac20` once per matching archive.
#[test]
fn each_archive_per_file_counts() {
    let mut e = Engine::new_untyped_for_test();
    let archives = world(&mut e, 0);
    list(&mut e, &archives);
    file_queries::each_archive_per_file(&mut e, 1, 2, 1);
    assert_eq!(logged(&e, 13), 2 * 4);
}

/// `00af7d80` and `00af7db0` on every table row, names before, between and past them, with and
/// without a dot.
const EXTENSIONS: [&[u8]; 12] = [
    b"aax", b"abx", b"fbx", b"ccx", b"ACX", b".bdx", b"q.ebx", b"aaa", b"zzz", b"", b"cc",
    b"x.y.fbx",
];

#[test]
fn type_of_extension() {
    Diff::new(entry!(0x00af_7db0, extension::type_of_extension(Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Input::Of(&[0, 27]),
        ])
        .setup(|e, case| {
            stand_ins(e, 0);
            let n = case.word(1);
            let s = if n == 27 {
                let i = case.word(0) * 2;
                vec![b'a' + (i / 5) as u8, b'a' + (i % 5) as u8, b'x']
            } else {
                EXTENSIONS[case.word(0) as usize].to_vec()
            };
            vec![string(e, 0, &s)]
        })
        .run()
        .assert_same();
}

#[test]
fn type_of_name() {
    Diff::new(entry!(0x00af_7d80, extension::type_of_name(Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 11])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let mut s = b"meshes\\x.".to_vec();
            s.extend_from_slice(EXTENSIONS[case.word(0) as usize]);
            vec![string(e, 0, &s)]
        })
        .run()
        .assert_same();
}

/// `00af7e80` with hashes that are the name's, differ in the extension index (bit 7 of byte 0),
/// the high word or the length byte, and wildcards (byte 3 `*`) with the same index or another.
#[test]
fn name_has_hash() {
    Diff::new(entry!(0x00af_7e80, file_queries::name_has_hash(u32, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[COMPARE])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let name = string(e, 0, b"abcdefgh");
            let key = hash_of(e, b"abcdefgh", 0);
            let hash = e.mem.alloc(8);
            let (low, high) = (key as u32, (key >> 32) as u32);
            let (low, high) = match case.word(0) {
                0 => (low, high),
                1 => (low ^ 0x80, high),
                2 => (low, high + 1),
                3 => (low ^ 0x0001_0000, high),
                4 => ((low & 0x00ff_ffff) | 0x2a00_0000, high + 5),
                _ => ((low & 0x00ff_ffff) | 0xaa00_0000, high),
            };
            e.mem.set_u32(hash, low);
            e.mem.set_u32(hash + 4, high);
            vec![name, hash]
        })
        .run()
        .assert_same();
}

/// The hashes `00af6e50` sorts: (low, high) pairs with ties in each word.
const HASHES: [(u32, u32); 8] = [
    (5, 2),
    (1, 9),
    (7, 2),
    (5, 2),
    (0, 0xffff_ffff),
    (0xffff_ffff, 0),
    (3, 9),
    (2, 2),
];

/// `00af6e50` over every range of the hashes, rotated by seed.
#[test]
fn sort_hashes() {
    Diff::new(entry!(0x00af_6e50, file_list::sort_hashes(Ptr, i32, i32)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 5, 7]),
        ])
        .setup(|e, case| {
            stand_ins(e, 0);
            let array = e.mem.alloc(4 * 8);
            for i in 0..8u32 {
                let (low, high) = HASHES[((i + case.word(0)) % 8) as usize];
                let h = e.mem.alloc(8);
                e.mem.set_u32(h, low);
                e.mem.set_u32(h + 4, high);
                e.mem.set_u32(array + 4 * i, h);
            }
            vec![array, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// A list of `n` names and a null one after them (nodes `(name, next)`): the first `n` of
/// [`FILE_NAMES`], so their hashes are the archives' first `n` files'.
fn names_list(e: &mut Engine, n: u32) -> u32 {
    let mut next = 0;
    for i in (0..=n).rev() {
        let node = e.mem.alloc(8);
        let name = if i == n {
            0
        } else {
            string(e, 10 + i, FILE_NAMES[i as usize])
        };
        e.mem.set_u32(node, name);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// The pattern hash `00af7060` is asked with: file `2 * (word - 0x100) + (seed & 1)`'s for words
/// 0x100 to 0x102 (past the files of shorter directories), one before every file for other
/// words; in seed 6 with another extension index (bit 7 of byte 0).
fn pattern_key(files: &[u64; 8], seed: u32, word: u32) -> u64 {
    let key = match word.checked_sub(0x100) {
        Some(k) if k < 3 => files[(2 * k + (seed & 1)) as usize],
        _ => files[0] - (1 << 32),
    };
    if seed == 6 {
        key ^ 0x80
    } else {
        key
    }
}

/// `00af7060` on each archive, with names to hash or given, and pattern hashes before, in and
/// past the files.
#[test]
fn add_archive_files() {
    Diff::new(
        entry!(0x00af_7060, file_list::add_archive_files(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .translation_calls_plainly(&[COMPARE])
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Of(&[0x100, 0x101, 0x102, 0x50]),
    ])
    .setup(|e, case| {
        let seed = case.word(0);
        let archives = world(e, seed);
        let archive = archives[(seed % 4) as usize];
        let count = case.word(1);
        let names = names_list(e, count);
        let files = file_keys(e);
        let given = if seed == 7 && count != 0 {
            let array = e.mem.alloc(4 * count);
            for i in 0..count {
                let h = e.mem.alloc(8);
                set_hash(e, h, files[i as usize]);
                e.mem.set_u32(array + 4 * i, h);
            }
            array
        } else {
            0
        };
        let hashes = e.mem.alloc(16);
        e.mem.set_u32(hashes, TARGET.0);
        // Seed 3 asks for a directory no archive has.
        e.mem
            .set_u32(hashes + 4, if seed == 3 { 0 } else { TARGET.1 });
        set_hash(e, hashes + 8, pattern_key(&files, seed, case.word(2)));
        let prefix = string(e, 1, b"meshes\\");
        vec![archive, count, given, hashes, hashes + 8, names, prefix]
    })
    .run()
    .assert_same();
}

/// The pattern `00af6ba0` is asked with: the name of file `2 * (seed & 3) + (seed & 1)`, with no
/// directory (so `.`, the directory the world's archives are keyed around); past the files of
/// shorter directories, and past all of them for seeds 3 and 7.
fn pattern_name(seed: u32) -> &'static [u8] {
    FILE_NAMES[(2 * (seed & 3) + (seed & 1)) as usize]
}

/// `00af6ba0` with and without a list, every mask, patterns whose hash falls in and past the
/// files.
#[test]
fn add_to_file_list() {
    Diff::new(entry!(
        0x00af_6ba0,
        file_list::add_to_file_list(u32, Ptr, Ptr, u32)
    ))
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .translation_calls_plainly(&[COMPARE])
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0xffff, 1, 5, 0]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, case| {
        let seed = case.word(0);
        world_for(e, seed, pattern_name(seed));
        if seed == 5 {
            e.mem.set_u32(LIST, 0);
        }
        let names = names_list(e, case.word(1) & 3 | case.word(2));
        let pattern = string(e, 2, pattern_name(seed));
        let path = string(
            e,
            3,
            if seed & 2 == 0 {
                b"data\\meshes\\a.nif"
            } else {
                b"noslash"
            },
        );
        vec![names, pattern, path, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `00af6ba0` asks each file of the directory it finds (archive `a`'s last, of two files, for
/// seed 0) up to the first past the pattern (`f0ab.abx`, the first): both, none listed.
#[test]
fn add_to_file_list_counts() {
    let mut e = Engine::new_untyped_for_test();
    world_for(&mut e, 0, pattern_name(0));
    let pattern = string(&mut e, 2, pattern_name(0));
    let list = e.mem.alloc(8);
    file_list::add_to_file_list(&mut e, list, Ptr::new(pattern), Ptr::new(pattern), 1);
    assert_eq!(logged(&e, 8), 2);
}

/// The disk `00af7eb0` reads: a header (tag, version, flags varied), two directories (names
/// stored when `oFlags` bit 0) of 2 and 3 files, then the file names.
fn disk(e: &mut Engine, seed: u32) {
    let mut d = Vec::new();
    let word = |d: &mut Vec<u8>, w: u32| d.extend_from_slice(&w.to_le_bytes());
    let tag = if seed == 4 { 0x0041_5343 } else { 0x0041_5342 };
    let version = [0x68, 0x67, 0x68, 0x68, 0x68, 0x69, 0x68, 0x67][seed as usize];
    let flags = [3, 0x103, 1, 2, 3, 3, 0, 0x183][seed as usize];
    for w in [tag, version, 0x24, flags, 2, 5, 8, 30] {
        word(&mut d, w);
    }
    word(&mut d, u32::from(0x0601u16) | 0x6b6b_0000);
    for (i, count) in [2u32, 3].into_iter().enumerate() {
        for w in [0x1000 + i as u32, 0x2000, count, 0x6b6b_6b6b] {
            word(&mut d, w);
        }
    }
    for (count, name) in [(2u32, b"ab\0"), (3, b"cd\0")] {
        if flags & 1 != 0 {
            d.push(3);
            d.extend_from_slice(name);
        }
        for f in 0..count {
            for w in [0x10 + f, 0x20, 0x30 + f, 0x40 * f] {
                word(&mut d, w);
            }
        }
    }
    d.extend_from_slice(b"a.nif\0bb.dds\0c.kf\0d.wav\0e.lip\0");
    for (i, b) in d.iter().enumerate() {
        e.mem.set_u8(DISK + i as u32, *b);
    }
    e.mem.set_u32(DISK + 0xffc, 0);
}

/// What the base parts and the platform calls of `00af7eb0` stand on; `seed` makes the file not
/// open (6), its position word vary (bit 1), and the invalidation and the name tables' switches
/// vary.
fn constructor_world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e, seed);
    disk(e, seed);
    e.mem.set_u8(0x011a_cdf9, u8::from(seed & 1 != 0));
    e.mem.set_u8(0x011f_8154, u8::from(seed == 2));
    e.mem.set_u32(0x011f_81d8, 0x40 + seed);
    e.mem.set_u32(ARCHIVE_READ_SLOT, READ);
    // The `Archive`'s `ReadF` (thiscall: buffer, size): copies from the disk.
    e.register(READ, |e, a| {
        log(e, 30, a[2]);
        let cursor = e.mem.u32(DISK + 0xffc);
        if a[1] != 0 {
            for i in 0..a[2].min(0x200) {
                let b = e.mem.u8(DISK + ((cursor + i) & 0x7ff));
                e.mem.set_u8(a[1] + i, b);
            }
        }
        e.mem.set_u32(DISK + 0xffc, (cursor + a[2]) & 0x7ff);
        ret(a[2] ^ 0x10)
    });
    e.register(NI_FILE_CONSTRUCT, |e, a| {
        log(e, 31, a[0]);
        ret(a[0])
    });
    e.register(ACCESS, logger!(38, 2, 0));
    // `BSFile::Open`: a `FILE` and `m_bGood` unless seed 6, the position word (+0x38) left at
    // 0x99 with seed bit 1, and `iTrueFilePos` (+0x150).
    e.register(BSFILE_OPEN, |e, a| {
        let seed = seed_of(e);
        for &w in &a[..3] {
            log(e, 32, w);
        }
        let good = seed != 6;
        e.mem
            .set_u32(a[0] + 0x24, if good { 0x0f11_e000 } else { 0 });
        e.mem.set_u8(a[0] + 0x2c, u8::from(good));
        if seed & 2 != 0 {
            e.mem.set_u32(a[0] + 0x38, 0x99);
        }
        e.mem.set_u32(a[0] + 0x150, 0x77);
        ret(u32::from(good))
    });
    e.register(NI_FILE_SEEK, logger!(33, 3, 0));
    e.register(NI_FILE_FLUSH, logger!(34, 1, 1));
    e.register(INVALIDATE, logger!(35, 1, 0));
    e.register(GET_SIZE, logger!(36, 1, 0));
    e.register(STAT, |e, a| {
        log(e, 37, a[0]);
        e.mem.set_u32(a[1] + 0x20, 0x1234_5678);
        e.mem.set_u32(a[1] + 0x24, 0x9abc);
        ret(0)
    });
    let this = e.mem.alloc(0x1d0);
    for i in 0..0x1d0 / 4 {
        e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
    }
    this
}

/// `00af7eb0` for every seed, with and without headers only and the per-file step.
#[test]
fn construct() {
    Diff::new(entry!(0x00af_7eb0, archive_object::construct(Ptr, Ptr, u32, u8, u8) -> Ptr))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HEADER, KEEPS_NAMES])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = constructor_world(e, case.word(0));
            let name = string(e, 0, b"x.bsa");
            vec![this, name, 0x40000, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// With `per_file`, `00af7c40` runs once per file (2 + 3), each entering the list's lock.
#[test]
fn construct_runs_per_file_for_every_file() {
    let mut e = Engine::new_untyped_for_test();
    let this = constructor_world(&mut e, 0);
    let name = string(&mut e, 0, b"x.bsa");
    archive_object::construct(&mut e, Ptr::new(this), Ptr::new(name), 0x4000, 0, 1);
    assert_eq!(logged(&e, 20), 5);
    assert_eq!(e.mem.u32(this + 0x1c8), 0x40);
}
