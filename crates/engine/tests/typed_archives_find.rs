//! The differential tests of the archives family's name tables (`engine_typed::archives::tables`)
//! and finds (`engine_typed::archives::find`) against their translations. Each test builds one
//! `Archive` in guest memory (filled with 0x6b6b6b6b, then its header, directory entries, file
//! entries and name tables) and stands in for what does work outside the family: the memory
//! manager (a bump allocator logging each block), the stream's seek and read (reading from a
//! name table in guest memory), the CRT string calls, the warning, the overridable `00afb2a0`
//! and `00afb190` and the file constructors.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::archives::{self, find, tables};

/// The CRT functions the typed code calls with `typed_call!` (the CRT family is not named here,
/// so they go by address to their translations or the stand-ins).
const CRT_BY_ADDRESS: &[u32] = &[
    0x00ec_6130,
    0x00ec_65a6,
    0x00ec_68e4,
    0x00ec_bc5b,
    0x00ec_c5f8,
];
const LOG: u32 = 0x0300_0000;
const HEAP: u32 = 0x0310_0000;
const DISK: u32 = 0x0320_0000;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRUPR_S: u32 = 0x00ec_bc5b;
const STRICMP: u32 = 0x00ec_68e4;
const STRTOK_S: u32 = 0x00ec_c5f8;
const SPLITPATH_S: u32 = 0x00ec_7f1e;
const WARNING: u32 = 0x005b_5e40;
const HAS_DATA: u32 = 0x00af_b2a0;
const ON_DISK: u32 = 0x00af_b190;
/// `00afb170`, run translated: the translation calls it plainly.
const SINGLY: u32 = 0x00af_b170;
const COMPARE: u32 = 0x00af_ce90;
const CONSTRUCT: u32 = 0x00af_b300;
const CONSTRUCT_COMPRESSED: u32 = 0x00af_c430;
const DELETE_SECTION: u32 = 0x00fd_f058;
const DECREMENT: u32 = 0x00fd_f1c4;
const BSFILE_DESTRUCTOR: u32 = 0x00af_f240;
/// Past `.text`: the stand-ins' seek and read.
const SEEK: u32 = 0x00ff_1000;
const READ: u32 = 0x00ff_1010;
/// The data page of the globals (`010a2480`, `011ace04`, `011f4400`, `011f8154`).
const GLOBALS: [u32; 4] = [0x010a_2000, 0x011a_c000, 0x011f_4000, 0x011f_8000];
const COLLISIONS: u32 = 0x011f_8154;
const MODE: u32 = 0x011a_ce04;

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

fn cstr(e: &Engine, mut at: u32) -> Vec<u8> {
    let mut v = Vec::new();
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

/// The stand-ins. `seed` varies the world: its low bits are the word `011ace04` that `00afb170`
/// (run translated) reads, `seed >> 4` the allocation that fails (0: none).
fn stand_ins(e: &mut Engine, seed: u32) {
    e.map(LOG, 0x1_0000);
    e.map(HEAP, 0x1_0000);
    e.map(DISK, 0x1000);
    for page in GLOBALS {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x010a_2480, 0x11);
    e.mem.set_u32(0x010a_2484, 0x22);
    e.mem.set_u32(MODE, seed & 3);
    e.mem.set_u32(HEAP + 0xfff0, HEAP);
    e.mem.set_u32(HEAP + 0xfff4, seed);
    e.register(ALLOCATE, |e, a| {
        let seed = e.mem.u32(HEAP + 0xfff4) >> 4;
        log(e, 1, a[1]);
        let calls = e.mem.u32(HEAP + 0xfff8) + 1;
        e.mem.set_u32(HEAP + 0xfff8, calls);
        if seed != 0 && calls == seed {
            return ret(0);
        }
        let top = e.mem.u32(HEAP + 0xfff0) + 0x10;
        let size = a[1].min(0x400);
        e.mem.set_u32(HEAP + 0xfff0, top + ((size + 15) & !15));
        ret(top)
    });
    e.register(DEALLOCATE, |e, a| {
        log(e, 2, a[1]);
        ret(0)
    });
    e.register(STRLEN, |e, a| ret(cstr(e, a[0]).len() as u32));
    e.register(STRCPY_S, |e, a| {
        let s = cstr(e, a[2]);
        put(e, a[0], &s);
        log(e, 3, a[1]);
        ret(0)
    });
    e.register(STRUPR_S, |e, a| {
        let s = cstr(e, a[0]).to_ascii_uppercase();
        put(e, a[0], &s);
        ret(0)
    });
    e.register(STRICMP, |e, a| {
        let same = cstr(e, a[0]).eq_ignore_ascii_case(&cstr(e, a[1]));
        ret(u32::from(!same))
    });
    e.register(STRTOK_S, |e, a| {
        let s = cstr(e, a[0]);
        if let Some(dot) = s.iter().position(|&b| b == b'.') {
            e.mem.set_u8(a[0] + dot as u32, 0);
        }
        e.mem.set_u32(a[2], a[0]);
        ret(a[0])
    });
    e.register(SPLITPATH_S, |e, a| {
        let s = cstr(e, a[0]);
        let slash = s.iter().rposition(|&b| b == b'\\').map_or(0, |i| i + 1);
        if a[3] != 0 {
            put(e, a[3], &s[..slash]);
        }
        if a[5] != 0 {
            put(e, a[5], &s[slash..]);
        }
        ret(0)
    });
    e.register(WARNING, |e, a| {
        log(e, 4, a[0]);
        log(e, 4, a[1]);
        ret(0)
    });
    e.register(HAS_DATA, |e, a| {
        log(e, 5, a[1]);
        ret(u32::from(e.mem.u32(a[1] + 0xc) & 0x7fff_ffff != 0))
    });
    e.register(ON_DISK, |e, a| {
        log(e, 6, a[1]);
        ret(u32::from(e.mem.u32(a[1] + 8) & 0x8000_0000 != 0))
    });
    // Each logs its own address as the tag.
    fn construct(e: &mut Engine, a: &[u32], tag: u32) -> Ret {
        for &w in &a[..6] {
            log(e, tag, w);
        }
        ret(a[0])
    }
    e.register(CONSTRUCT, |e, a| construct(e, a, CONSTRUCT));
    e.register(CONSTRUCT_COMPRESSED, |e, a| {
        construct(e, a, CONSTRUCT_COMPRESSED)
    });
    e.register(DELETE_SECTION, |e, a| {
        log(e, DELETE_SECTION, a[0]);
        ret(0)
    });
    e.register(DECREMENT, |e, a| {
        log(e, DECREMENT, a[0]);
        ret(0)
    });
    e.register(BSFILE_DESTRUCTOR, |e, a| {
        log(e, BSFILE_DESTRUCTOR, a[0]);
        ret(0)
    });
    // The stream: a seek logs its words and moves the disk cursor; a read copies from DISK.
    e.register(SEEK, |e, a| {
        log(e, 13, a[1]);
        log(e, 13, a[2]);
        let cursor = if a[2] == 0x22 {
            e.mem.u32(DISK + 0xffc)
        } else {
            0
        };
        e.mem
            .set_u32(DISK + 0xffc, cursor.wrapping_add(a[1]) & 0x7ff);
        ret(0)
    });
    e.register(READ, |e, a| {
        log(e, 14, a[2]);
        let cursor = e.mem.u32(DISK + 0xffc);
        for i in 0..a[2].min(0x200) {
            let b = e.mem.u8(DISK + ((cursor + i) & 0x7ff));
            e.mem.set_u8(a[1] + i, b);
        }
        e.mem.set_u32(DISK + 0xffc, (cursor + a[2]) & 0x7ff);
        ret(a[2] ^ 0x100)
    });
}

/// The names of the archive's files, directory by directory: three directories of 2, 0 and 3.
const COUNTS: [u32; 3] = [2, 0, 3];
const NAMES: [&[u8]; 5] = [b"a.nif", b"bb.dds", b"c.kf", b"dddd.wav", b"e.lip"];
const DIRECTORY_NAMES: [&[u8]; 3] = [b"meshes\\", b"textures\\", b"sound\\"];

/// One archive (0x1d0 bytes of 0x6b): its vtable (seek), `m_pfnRead`, header, sorted directory
/// hashes `(0x100 * i + 1, i)`, sorted file hashes `(j + 1, 0x10 * d)`, and on "disk" the name
/// table at 0x400 and the directory names after 0x24 + 16 * 3. `flags` is `cArchiveFlags`,
/// `header` `oFlags`; with `kept` the name tables are built.
fn archive(e: &mut Engine, flags: u8, header: u32, kept: bool) -> u32 {
    let a = e.mem.alloc(0x1d0);
    for i in 0..0x1d0 / 4 {
        e.mem.set_u32(a + 4 * i, 0x6b6b_6b6b);
    }
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x14, SEEK);
    e.mem.set_u32(a, vtable);
    e.mem.set_u32(a + 4, 0x1000);
    e.mem.set_u32(a + 8, READ);
    e.mem.set_u32(a + 0x16c, header);
    e.mem.set_u32(a + 0x170, 3);
    e.mem.set_u32(a + 0x174, 5);
    let length: u32 = NAMES.iter().map(|n| n.len() as u32 + 1).sum();
    e.mem.set_u32(a + 0x17c, length);
    e.mem.set_u32(a + 0x190, 0x400);
    e.mem.set_u32(a + 0x194, 7);
    e.mem.set_u32(a + 0x198, 9);
    e.mem.set_u8(a + 0x1b4, flags);
    let table = e.mem.alloc(16 * 3);
    e.mem.set_u32(a + 0x184, table);
    let mut at = 0x400;
    let mut dir_at = 0x24 + 16 * 3;
    let strings = e.mem.alloc(0x40);
    let directory_offsets = e.mem.alloc(12);
    let offsets = e.mem.alloc(12);
    let mut file = 0usize;
    for (d, &count) in COUNTS.iter().enumerate() {
        let record = table + 16 * d as u32;
        e.mem.set_u32(record, 0x100 * d as u32 + 1);
        e.mem.set_u32(record + 4, d as u32);
        e.mem.set_u32(record + 8, count);
        let files = e.mem.alloc(16 * count.max(1));
        e.mem.set_u32(record + 0xc, files);
        let name = DIRECTORY_NAMES[d];
        e.mem.set_u8(DISK + dir_at, name.len() as u8 + 1);
        put(e, DISK + dir_at + 1, name);
        e.mem
            .set_u32(directory_offsets + 4 * d as u32, 8 * d as u32);
        put(e, strings + 8 * d as u32, &name[..name.len().min(7)]);
        dir_at += 1 + name.len() as u32 + 1 + 16 * count;
        let row = e.mem.alloc(4 * count.max(1));
        e.mem.set_u32(offsets + 4 * d as u32, row);
        for j in 0..count {
            let entry = files + 16 * j;
            e.mem.set_u32(entry, j + 1);
            e.mem.set_u32(entry + 4, 0x10 * d as u32);
            e.mem.set_u32(entry + 8, 0x40 + j);
            e.mem.set_u32(entry + 0xc, 0x800 + 0x100 * j);
            e.mem.set_u32(row + 4 * j, at - 0x400);
            put(e, DISK + at, NAMES[file]);
            at += NAMES[file].len() as u32 + 1;
            file += 1;
        }
    }
    let names = e.mem.alloc(0x40);
    for i in 0..length {
        e.mem.set_u8(names + i, e.mem.u8(DISK + 0x400 + i));
    }
    let kept = u32::from(kept);
    e.mem.set_u32(a + 0x1b8, strings * kept);
    e.mem.set_u32(a + 0x1bc, directory_offsets * kept);
    e.mem.set_u32(a + 0x1c0, names * kept);
    e.mem.set_u32(a + 0x1c4, offsets * kept);
    a
}

/// `cArchiveFlags`: none, borrowed tables, names kept, lookups off, all.
const FLAGS: &[u32] = &[0, 0x4, 0x30, 0x1, 0xff, 0x8];
/// `oFlags`: none, both names, file names, directory names and the table bit, compressed.
const HEADERS: &[u32] = &[0, 3, 2, 0x21, 0x7];

fn setup_archive(e: &mut Engine, case: &Case, seed: u32, kept: bool) -> u32 {
    stand_ins(e, seed);
    archive(e, case.word(0) as u8, case.word(1), kept)
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00af_8e60, tables::destroy(Ptr)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1])])
        .setup(|e, case| vec![setup_archive(e, case, 0, case.word(1) != 0)])
        .run()
        .assert_same();
}

#[test]
fn build_file_names() {
    Diff::new(entry!(0x00af_8f10, tables::build_file_names(Ptr)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(FLAGS),
            Input::Of(HEADERS),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            let a = setup_archive(e, case, 0, true);
            match case.word(2) {
                1 => e.mem.set_u32(a + 0x1c0, 0),
                2 => e.mem.set_u32(a + 0x1c4, 0),
                3 => e.mem.set_u32(a + 0x174, 0),
                _ => {}
            }
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn free_names_and_directories() {
    for (addr, f) in [
        entry!(0x00af_9230, tables::free_directory_names(Ptr)),
        entry!(0x00af_9410, tables::free_directories(Ptr)),
    ] {
        Diff::new((addr, f))
            .family(&archives::ARCHIVES)
            .goes_by_address(CRT_BY_ADDRESS)
            .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                let a = setup_archive(e, case, 0, true);
                match case.word(1) {
                    1 => e.mem.set_u32(a + 0x1b8, 0),
                    2 => {
                        e.mem.set_u32(a + 0x1bc, 0);
                        e.mem.set_u32(a + 0x184, 0);
                    }
                    3 => e.mem.set_u32(a + 0x170, 0),
                    _ => {}
                }
                vec![a]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn free_file_names() {
    Diff::new(entry!(0x00af_92f0, tables::free_file_names(Ptr, bool)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let a = setup_archive(e, case, 0, true);
            match case.word(2) {
                1 => e.mem.set_u32(a + 0x1c0, 0),
                2 => e.mem.set_u32(a + 0x1c4, 0),
                _ => {}
            }
            vec![a, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn directory_name() {
    Diff::new(entry!(0x00af_94c0, tables::directory_name(Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 0x10, 0x4]),
            Input::Of(HEADERS),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let a = setup_archive(e, case, 0, true);
            vec![a, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn file_name() {
    // (directory, file): each file, and two past the table's end.
    const AT: &[u32] = &[0, 1, 2, 3, 4, 5, 6];
    Diff::new(entry!(0x00af_96d0, tables::file_name(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[SINGLY])
        .inputs(&[
            Input::Of(&[0, 0x20]),
            Input::Of(HEADERS),
            Input::Of(AT),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            stand_ins(e, case.word(3));
            let a = archive(e, case.word(0) as u8, case.word(1), true);
            // (3, 0) walks off the table in the directories' loop; it has no offset row, so the
            // kept tables and the byte-by-byte read ask (2, 2) again.
            let which = case.word(2) as usize;
            let walks = case.word(0) == 0 && case.word(3) != 2;
            let which = if !walks && which == 6 { 4 } else { which };
            let (d, f) = [(0, 0), (0, 1), (2, 0), (2, 1), (2, 2), (2, 3), (3, 0)][which];
            vec![a, d, f]
        })
        .run()
        .assert_same();
}

/// An entry address for `directory_of`/`name_of`: each directory's start and end, before, past.
fn entry_at(e: &Engine, a: u32, which: u32) -> u32 {
    let table = e.mem.u32(a + 0x184);
    let files = |d: u32| e.mem.u32(table + 16 * d + 0xc);
    match which {
        0 => files(0),
        1 => files(0) + 16 + 15,
        2 => files(0) + 32,
        3 => files(2) + 32,
        4 => files(2).wrapping_sub(1),
        5 => files(1),
        _ => 0,
    }
}

#[test]
fn directory_and_file_of() {
    Diff::new(entry!(0x00af_9ad0, find::directory_of(Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let a = archive(e, 0, 3, true);
            vec![a, entry_at(e, a, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_9b60, find::file_of(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 4, 6])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let a = archive(e, 0, 3, true);
            vec![a, case.word(0), entry_at(e, a, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn name_of() {
    Diff::new(entry!(0x00af_9ba0, find::name_of(Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[SINGLY])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 6]), Input::Of(&[0x20, 0])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let a = archive(e, case.word(1) as u8, 3, true);
            vec![a, entry_at(e, a, case.word(0))]
        })
        .run()
        .assert_same();
}

/// The hashes asked: each directory's and file's, below the first, between two, above the last.
fn hash(e: &mut Engine, low: u32, high: u32) -> u32 {
    let h = e.mem.alloc(8);
    e.mem.set_u32(h, low);
    e.mem.set_u32(h + 4, high);
    h
}

const DIRECTORY_HASHES: &[(u32, u32)] = &[(1, 0), (0x101, 1), (0x201, 2), (0, 0), (5, 1), (0, 3)];
/// Paths whose split parts match or miss the archive's names.
const PATHS: [&[u8]; 3] = [b"meshes\\a.nif", b"sound\\dddd.wav", b"other\\x.y"];

fn find_setup(e: &mut Engine, case: &Case) -> (u32, u32) {
    stand_ins(e, 0);
    let a = archive(e, case.word(0) as u8, case.word(1), true);
    e.mem.set_u8(COLLISIONS, case.word(2) as u8);
    let path = match case.word(3) {
        3 => 0,
        i => {
            let p = e.mem.alloc(0x20);
            put(e, p, PATHS[i as usize]);
            p
        }
    };
    (a, path)
}

#[test]
fn find_directory() {
    Diff::new(entry!(0x00af_9c50, find::find_directory(Ptr, Ptr, Ptr, Ptr) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[COMPARE, SINGLY])
        .max_cases(2048)
        .inputs(&[
            Input::Of(&[0, 1, 0x10]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 2, 3]),
        ])
        .setup(|e, case| {
            let (a, path) = find_setup(e, case);
            e.mem.set_u32(a + 0x194, case.word(5));
            let (low, high) = DIRECTORY_HASHES[case.word(4) as usize];
            let h = hash(e, low, high);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            vec![a, h, out, path]
        })
        .run()
        .assert_same();
}

#[test]
fn find_file() {
    // (directory, low hash): hits, misses, an empty directory, one on disk, one without data.
    const ASKED: &[(u32, u32)] = &[
        (0, 1),
        (0, 2),
        (2, 1),
        (2, 3),
        (2, 0),
        (2, 4),
        (1, 1),
        (0, 9),
    ];
    Diff::new(entry!(0x00af_a120, find::find_file(Ptr, u32, Ptr, Ptr, Ptr, bool) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[COMPARE, SINGLY])
        .max_cases(4096)
        .inputs(&[
            Input::Of(&[0, 1, 0x20]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 9]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            let (a, path) = find_setup(e, case);
            e.mem.set_u32(a + 0x198, case.word(5));
            let table = e.mem.u32(a + 0x184);
            let files = e.mem.u32(table + 0x20 + 0xc);
            match case.word(6) {
                1 => e.mem.set_u32(files + 0x10 + 8, 0x8000_0041),
                2 => e.mem.set_u32(files + 0x10 + 0xc, 0x8000_0000),
                3 => e.mem.set_u32(files + 0xc, 0),
                _ => {}
            }
            let (d, low) = ASKED[case.word(4) as usize];
            let h = hash(e, low, 0x10 * d);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            vec![a, d, h, out, path, case.word(6) & 1]
        })
        .run()
        .assert_same();
}

#[test]
fn find_and_find_entry() {
    const ASKED: &[(u32, u32, u32)] =
        &[(0, 1, 0), (1, 2, 0x20), (2, 2, 0x20), (3, 1, 0), (0, 5, 0)];
    let setup = |e: &mut Engine, case: &Case| {
        let (a, path) = find_setup(e, case);
        let (d, f, high) = ASKED[case.word(4) as usize];
        let (low, dir_high) = DIRECTORY_HASHES[d as usize];
        let dh = hash(e, low, dir_high);
        let fh = hash(e, f, high);
        (a, dh, fh, path)
    };
    let inputs = [
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ];
    Diff::new(entry!(0x00af_9bf0, find::find(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[COMPARE, SINGLY])
        .inputs(&inputs)
        .setup(move |e, case| {
            let (a, dh, fh, path) = setup(e, case);
            let out = e.mem.alloc(8);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            e.mem.set_u32(out + 4, 0x6b6b_6b6b);
            vec![a, dh, fh, out, out + 4, path]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_a6e0, find::find_entry(Ptr, Ptr, Ptr, Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[COMPARE, SINGLY])
        .inputs(&inputs)
        .setup(move |e, case| {
            let (a, dh, fh, path) = setup(e, case);
            vec![a, dh, fh, path]
        })
        .run()
        .assert_same();
}

#[test]
fn open_file() {
    Diff::new(entry!(0x00af_a550, find::open_file(Ptr, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 4]),
            Input::Of(&[0, (2 << 8) | 1, (2 << 8) | 2, (1 << 8) | 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            stand_ins(e, case.word(3) << 4);
            let a = archive(e, 0, case.word(0), true);
            let table = e.mem.u32(a + 0x184);
            let files = e.mem.u32(table + 0x20 + 0xc);
            match case.word(2) {
                1 => e.mem.set_u32(files + 0x10 + 8, 0x4000_0123),
                2 => e.mem.set_u32(files + 0x10 + 0xc, 0x8000_0000),
                3 => e.mem.set_u32(files + 0x10 + 0xc, 0xffff_ffff),
                _ => {}
            }
            if case.word(3) == 2 {
                e.mem.set_u32(table + 0x10 + 0xc, 0xffff_fff0);
            }
            let at = case.word(1);
            vec![a, at >> 8, at & 0xff, 0x5a5a_0001, 0x5a5a_0002]
        })
        .run()
        .assert_same();
}
