//! The differential tests of the archives family's path helpers, settings and archive opening
//! (`engine_typed::archives::{paths, settings, opening}`) against their translations. Each test
//! lays out the exe's strings, globals and an archive list in guest memory, filled with 0x6b where
//! the code writes.
//!
//! What stands in: the memory manager, the Gamebryo allocation, the `Archive` constructor and
//! destructors, the list's insertions, the `NiPointer` assignment, `sprintf_s`, the warning,
//! `GetTickCount`, the interlocked imports and the file reads of `Plugins.txt` (`fopen_s`, `feof`,
//! `fgets`, `_access`); in the two opening tests, which name no family, also `SetBufferSize`, the
//! file finder and the path redirector. Each logs its words. The string functions run translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::archives::{self, opening, paths, settings};

/// The log the stand-ins write: a count, then `(tag, word)` pairs.
const LOG: u32 = 0x0300_0000;
/// The stand-ins' answers, set per case.
const CTRL: u32 = 0x0301_0000;
/// Strings a case names.
const TEXTS: u32 = 0x0302_0000;
/// The CRT functions the typed code calls with `typed_call!` (the CRT family is not named here,
/// so they go by address to their translations or the stand-ins).
const CRT_BY_ADDRESS: &[u32] = &[
    0x00ec_6130,
    0x00ec_65a6,
    0x00ec_6bd2,
    0x00ec_7ec0,
    0x00ec_68e4,
    0x00ec_8feb,
    0x00ec_c5f8,
    0x00ec_dacc,
    0x00ec_c104,
    0x00ec_bf05,
    0x00ec_9a5e,
];
const ARCHIVES_ON: u32 = 0x011a_cdf8;
const LIST: u32 = 0x011f_8160;
const INVALIDATION_FILE: u32 = 0x011f_8158;
const MASTER_LIST: u32 = 0x011f_815c;
const FINDER: u32 = 0x011f_81dc;
const TYPE_TABLE: u32 = 0x011a_ce08;
const TYPE_BUFFER_SIZES: u32 = 0x011a_ced8;
const ARCHIVE_OF_TYPE: u32 = 0x011f_8190;
/// Where the stand-ins' vtables point (past `.text`).
const DELETE_THIS: u32 = 0x00ff_1000;
const DESTROY: u32 = 0x00ff_1010;
const REDIRECT: u32 = 0x00ff_1020;

/// The `.rdata` strings the code reads.
const STRINGS: &[(u32, &[u8])] = &[
    (0x010a_4334, b"data\\"),
    (0x010a_433a, b""),
    (0x010a_433b, b""),
    (0x010a_433c, b"textures\\"),
    (0x010a_4348, b"spt"),
    (0x010a_434c, b"Trees"),
    (0x010a_4354, b"meshes\\"),
    (0x010a_435c, b"meshes\\"),
    (0x010a_4364, b"data\\"),
    (0x010a_436c, b"%sPlugins.txt"),
    (0x010a_437c, b"r"),
    (0x010a_4380, b".esp"),
    (0x010a_4388, b".esm"),
    (0x010a_4390, b".bsa"),
    (0x010a_4398, b"Data\\"),
    (0x010a_43a0, b", "),
    (0x010a_43a4, b","),
    (0x010a_43a8, b","),
    (0x010a_43ac, b"Fallo"),
    (0x010a_43b4, b"DeadM"),
    (0x010a_43bc, b"Hones"),
    (0x010a_43c4, b"Lones"),
    (0x010a_43cc, b"OldWo"),
    (0x010a_43d4, b"Updat"),
    (0x010a_43dc, b"Loading a user created or misnamed BSA"),
    (0x010a_4404, b"Loading a user created or misnamed BSA"),
    (0x010a_442c, b"Fallo"),
    (0x010a_4434, b"DeadM"),
    (0x010a_443c, b"Hones"),
    (0x010a_4444, b"Lones"),
    (0x010a_444c, b"OldWo"),
    (0x010a_4454, b"Updat"),
];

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

fn fill(e: &mut Engine, addr: u32, len: u32) {
    e.mem.write(addr, &vec![0x6b; len as usize]);
}

/// A block of `len` bytes filled with 0x6b.
fn block(e: &mut Engine, len: u32) -> u32 {
    let b = e.mem.alloc(len.max(4));
    fill(e, b, len.max(4));
    b
}

fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let b = block(e, s.len() as u32 + 8);
    e.mem.set_cstr(b, s);
    b
}

fn contains(e: &Engine, at: u32, part: &[u8]) -> bool {
    e.mem.cstr(at).windows(part.len()).any(|w| w == part)
}

/// The exe's pages, strings and every stand-in.
fn world(e: &mut Engine) {
    for (addr, len) in [
        (LOG, 0x10000),
        (CTRL, 0x1000),
        (TEXTS, 0x1000),
        (0x010a_4000, 0x1000),
        (0x011a_c000, 0x1000),
        (0x011f_6000, 0x1000),
        (0x011f_8000, 0x1000),
        (0x0126_f000, 0x1000),
    ] {
        e.map(addr, len);
    }
    for (addr, s) in STRINGS {
        e.mem.set_cstr(*addr, s);
    }
    e.register(0x00aa_3e40, |e, a| {
        log(e, 0x10, a[1]);
        if a[1] == 8 && e.mem.u32(CTRL + 0x10) != 0 {
            return ret(0);
        }
        ret(block(e, a[1] + 1))
    });
    e.register(0x00aa_4060, |e, a| {
        log(e, 0x11, a[1]);
        ret(0)
    });
    e.register(0x0040_6d00, |e, a| {
        log(e, 0x12, a[1]);
        log(e, 0x12, a[2]);
        e.mem.set_cstr(a[0], b"Plugins.txt");
        ret(11)
    });
    e.register(0x005b_5e40, |e, a| {
        log(e, 0x13, a[0]);
        ret(0)
    });
    e.register(0x00fd_f060, |e, _| {
        log(e, 0x14, 0);
        ret(1000 + e.mem.u32(LOG))
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 3, a[0]);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        log(e, 4, a[0]);
        ret(n)
    });
    e.register(DELETE_THIS, |e, a| {
        log(e, 5, a[0]);
        ret(0)
    });
    e.register(DESTROY, |e, a| {
        log(e, 6, a[0]);
        log(e, 6, a[1]);
        ret(0)
    });
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x24, a[0]);
        if e.mem.u32(CTRL + 4) != 0 {
            return ret(0);
        }
        ret(block(e, a[0]))
    });
    e.register(0x00af_c880, |e, a| insertion(e, 0x30, a));
    e.register(0x00af_cc10, |e, a| insertion(e, 0x31, a));
    e.register(0x00af_d1b0, |e, a| {
        log(e, 0x32, a[0]);
        log(e, 0x32, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // Plugins.txt: opened when the case says, its lines from `CTRL + 0x40` on.
    e.register(0x00ec_9a5e, |e, a| {
        log(e, 0x40, a[1]);
        let file = e.mem.u32(CTRL + 0x14);
        e.mem.set_u32(a[0], file);
        ret(if file == 0 { 2 } else { 0 })
    });
    e.register(0x00ec_dacc, |e, a| {
        log(e, 0x41, a[0]);
        let at = e.mem.u32(CTRL + 0x18);
        ret(u32::from(e.mem.u32(CTRL + 0x40 + 4 * at) == 0))
    });
    e.register(0x00ec_c104, |e, a| {
        log(e, 0x42, a[1]);
        let at = e.mem.u32(CTRL + 0x18);
        e.mem.set_u32(CTRL + 0x18, at + 1);
        let line = e.mem.cstr(e.mem.u32(CTRL + 0x40 + 4 * at));
        e.mem.set_cstr(a[0], &line);
        ret(a[0])
    });
    e.register(0x00ec_bf05, |e, a| {
        log(e, 0x43, a[1]);
        ret(if contains(e, a[0], b"Missing") {
            u32::MAX
        } else {
            0
        })
    });
}

/// The list's insertions: the node, the `NiPointer` and the archive it holds.
fn insertion(e: &mut Engine, tag: u32, a: &[u32]) -> Ret {
    log(e, tag, a[0]);
    log(e, tag, a[1]);
    let held = e.mem.u32(a[1]);
    log(e, tag, held);
    // A null node (its allocation failed) would fault in the exe; nothing is inserted.
    if held == 0 || a[0] == 0 {
        return ret(0);
    }
    // `00afc880` puts the archive at the head, `00afcc10` at the tail: a filled node gets a new
    // node after it (`00afc926`/`00afc92f`, `00afccc2`), an empty one the archive itself.
    let mut node = a[0];
    if tag == 0x31 {
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
    }
    let item = e.mem.u32(node);
    if item == 0 {
        e.mem.set_u32(node, held);
        return ret(0);
    }
    let added = e.mem.alloc(8);
    if tag == 0x31 {
        e.mem.set_u32(added, held);
        e.mem.set_u32(added + 4, 0);
    } else {
        e.mem.set_u32(added, item);
        e.mem.set_u32(added + 4, e.mem.u32(node + 4));
        e.mem.set_u32(node, held);
    }
    e.mem.set_u32(node + 4, added);
    ret(0)
}

/// Paths of every prefix: a drive, a `\`, `data\` in any case, `textures\`, a `.spt` name,
/// `meshes\`, short ones and empty.
const PATHS: &[&[u8]] = &[
    b"C:\\data\\textures\\Rock.DDS",
    b"\\DATA\\Textures\\a.dds",
    b"data\\meshes\\x.nif",
    b"textures\\b.dds",
    b"Meshes\\Tree.SPT",
    b"oak.spt",
    b"spt",
    b"C:x",
    b"D:\\Datafoo",
    b"",
    b"ab:data\\x",
    b"C:\\textures\\c.dds",
];

fn path_case(e: &mut Engine, which: u32) -> u32 {
    world(e);
    text(e, PATHS[which as usize])
}

const WHICH_PATH: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

#[test]
fn texture_path_offset() {
    Diff::new(entry!(0x00af_4170, paths::texture_path_offset(Ptr, bool) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(WHICH_PATH), Input::Flag])
        .setup(|e, case| vec![path_case(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

/// The three copies, into a 0x6b-filled buffer of 0x104 or 0x40 bytes.
fn copy_case(e: &mut Engine, case: &engine_core::typed::diff::Case) -> Vec<u32> {
    let path = path_case(e, case.word(0));
    let out = block(e, 0x104);
    vec![path, out, case.word(1)]
}

/// `_strlwr_s` stands in (its translation reaches the locale's imports): ASCII lower-case, logged.
#[test]
fn data_relative_path() {
    Diff::new(entry!(0x00af_4200, paths::data_relative_path(Ptr, Ptr, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(WHICH_PATH), Input::Of(&[0x104, 0x40])])
        .setup(|e, case| {
            let words = copy_case(e, case);
            e.register(0x00ec_8feb, |e, a| {
                log(e, 0x15, a[1]);
                let lower = e.mem.cstr(a[0]).to_ascii_lowercase();
                e.mem.set_cstr(a[0], &lower);
                ret(0)
            });
            words
        })
        .run()
        .assert_same();
}

#[test]
fn model_path() {
    Diff::new(entry!(0x00af_4250, paths::model_path(Ptr, Ptr, u32)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(WHICH_PATH), Input::Of(&[0x104, 0x40])])
        .setup(copy_case)
        .run()
        .assert_same();
}

#[test]
fn without_data() {
    Diff::new(entry!(0x00af_4310, paths::without_data(Ptr, Ptr, u32)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(WHICH_PATH), Input::Of(&[0x104, 0x40])])
        .setup(copy_case)
        .run()
        .assert_same();
}

#[test]
fn profiling() {
    Diff::new(entry!(0x00af_4390, settings::profiling() -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The settings' globals filled with 0x6b before each setter.
fn settings_world(e: &mut Engine) {
    world(e);
    fill(e, 0x011a_cdf8, 0x10);
    fill(e, 0x011f_8050, 0x118);
}

#[test]
fn set_archive_settings() {
    Diff::new(entry!(
        0x00af_43a0,
        settings::set_archive_settings(u8, Ptr, Ptr, u32)
    ))
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .inputs(&[
        Input::Of(&[0, 1, 0x80]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x20_0000, 0, 0x1234_5678]),
    ])
    .setup(|e, case| {
        settings_world(e);
        let pick = |e: &mut Engine, w: u32, s: &[u8]| match w {
            0 => 0,
            1 => text(e, s),
            _ => text(e, b""),
        };
        let path = pick(e, case.word(1), b"C:\\Games\\Data\\");
        let list = pick(e, case.word(2), b"Fallout - Meshes.bsa, Update.bsa");
        vec![case.word(0), path, list, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_collision_checks() {
    Diff::new(entry!(0x00af_4460, settings::set_collision_checks(u8)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 0xfe])])
        .setup(|e, case| {
            settings_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_three_words() {
    Diff::new(entry!(
        0x00af_4470,
        settings::set_three_words(u32, u32, u32)
    ))
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .inputs(&[
        Input::Of(&[0, 0x1111_2222]),
        Input::Of(&[0x3333_4444, 7]),
        Input::Of(&[0x5555_6666, u32::MAX]),
    ])
    .setup(|e, case| {
        settings_world(e);
        case.words()
    })
    .run()
    .assert_same();
}

#[test]
fn set_invalidation() {
    Diff::new(entry!(0x00af_4490, settings::set_invalidation(u8, Ptr)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            settings_world(e);
            let file = match case.word(1) {
                0 => 0,
                1 => text(e, b"ArchiveInvalidation.txt"),
                _ => text(e, b""),
            };
            vec![case.word(0), file]
        })
        .run()
        .assert_same();
}

#[test]
fn free_strings() {
    Diff::new(entry!(0x00af_44f0, settings::free_strings()))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 0x0400_1000]), Input::Of(&[0, 0x0400_2000])])
        .setup(|e, case| {
            settings_world(e);
            e.mem.set_u32(INVALIDATION_FILE, case.word(0));
            e.mem.set_u32(MASTER_LIST, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn default_buffer_size() {
    Diff::new(entry!(0x00af_4540, settings::default_buffer_size()))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .setup(|e, _| {
            settings_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// Names `00af4be0` ranks: one per rank, an unranked one, an empty one, one the finder misses.
const NAMES: &[&[u8]] = &[
    b"Fallout - Meshes.bsa",
    b"DeadMoney - Main.bsa",
    b"HonestHearts - Main.bsa",
    b"LonesomeRoad - Main.bsa",
    b"OldWorldBlues - Main.bsa",
    b"Update.bsa",
    b"Mine.bsa",
    b"",
    b"Gone.bsa",
];

/// A listed archive named `name`, with a count of 1.
fn listed(e: &mut Engine, name: &[u8]) -> u32 {
    let a = block(e, 0x1d0);
    let refs = block(e, 8);
    e.mem.set_u32(refs + 4, DELETE_THIS);
    e.mem.set_u32(a + 0x158, refs);
    e.mem.set_u32(a + 0x15c, 1);
    e.mem.set_cstr(a + 0x44, name);
    a
}

/// The archive list: none, or one of two orders of named archives, ending in a node without an
/// archive or in no node.
fn archive_list(e: &mut Engine, which: u32) {
    let names: &[&[u8]] = match which {
        0 => {
            e.mem.set_u32(LIST, 0);
            return;
        }
        1 => &[
            b"Fallout - A.bsa",
            b"Honest Hearts.bsa",
            b"",
            b"Custom.bsa",
            b"Updat.bsa",
        ],
        2 => &[
            b"Mine.bsa",
            b"LonesomeRoad.bsa",
            b"OldWorld.bsa",
            b"DeadMoney.bsa",
        ],
        _ => &[b"Updat.bsa", b"OldWo.bsa", b"Hones.bsa"],
    };
    let mut archives: Vec<u32> = names.iter().map(|n| listed(e, n)).collect();
    if which == 1 {
        archives.push(0);
    }
    let mut next = 0;
    for &a in archives.iter().rev() {
        let node = block(e, 8);
        e.mem.set_u32(node, a);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    e.mem.set_u32(LIST, next);
}

/// The constructor: an archive named by its path, whose type bits and buffer size come from the
/// name's length; or null, not good, or invalid as the case says.
fn constructor(e: &mut Engine) {
    e.register(0x00af_7eb0, |e, a| {
        for w in &a[..5] {
            log(e, 0x25, *w);
        }
        let mode = e.mem.u32(CTRL);
        if mode == 1 {
            return ret(0);
        }
        let this = a[0];
        let vtable = block(e, 8);
        e.mem.set_u32(vtable, DESTROY);
        e.mem.set_u32(this, vtable);
        let refs = block(e, 8);
        e.mem.set_u32(refs + 4, DELETE_THIS);
        e.mem.set_u32(this + 0x158, refs);
        e.mem.set_u32(this + 0x15c, 0);
        let length = e.mem.cstr(a[1]).len() as u32;
        e.mem
            .set_u16(this + 0x180, ((length * 0x35) & 0x1ff) as u16);
        e.mem.set_u32(this + 0x10, length * 0x1000);
        e.mem.set_u8(this + 0x2c, u8::from(mode != 2));
        e.mem
            .set_u8(this + 0x1b4, if mode == 3 { 0x6b } else { 0x6a });
        let name = e.mem.cstr(a[1]);
        e.mem.set_cstr(this + 0x44, &name);
        ret(this)
    });
}

/// The file finder's lookup, the path redirector and `SetBufferSize`, which the opening reaches
/// through `typed_call!` into the family. Only the two opening tests have them: they name no family,
/// so those calls go by address to these.
fn finder_and_buffer(e: &mut Engine) {
    // The finder: none, one that finds every name but those holding "Gone", or one that finds none.
    e.register(0x00af_e0d0, |e, a| {
        for w in &a[..5] {
            log(e, 0x20, *w);
        }
        let found = match e.mem.u32(CTRL + 8) {
            1 => !contains(e, a[1], b"Gone"),
            _ => false,
        };
        ret(found as u32)
    });
    e.register(0x00af_f100, |e, _| {
        log(e, 0x21, 0);
        ret(e.mem.u32(CTRL + 0x20))
    });
    e.register(0x00b0_11b0, |e, a| {
        log(e, 0x22, a[0]);
        log(e, 0x22, a[1]);
        ret(e.mem.u32(CTRL + 0xc))
    });
    e.register(REDIRECT, |e, a| {
        log(e, 0x23, a[0]);
        log(e, 0x23, a[1]);
        e.mem.set_cstr(a[2], b"Redirected\\Fallout - R.bsa");
        ret(0)
    });
    e.register(0x00af_fd80, |e, a| {
        log(e, 0x33, a[0]);
        log(e, 0x33, a[1]);
        ret(0)
    });
}

/// The family's functions the opening reaches with `typed_call!` that these two tests stand in for.
const OPENING_BY_ADDRESS: &[u32] = &[0x00af_e0d0, 0x00af_f100, 0x00af_fd80];

/// What can go wrong opening: nothing, a null constructor, an archive not good, an invalid one,
/// a failed allocation, no finder, a finder that finds nothing, a failed list node.
fn open_scenario(e: &mut Engine, scenario: u32) {
    constructor(e);
    finder_and_buffer(e);
    let (ctor, alloc, finder, node) = match scenario {
        0 => (0, 0, 1, 0),
        1 => (1, 0, 1, 0),
        2 => (2, 0, 1, 0),
        3 => (3, 0, 1, 0),
        4 => (0, 1, 1, 0),
        5 => (0, 0, 0, 0),
        6 => (0, 0, 2, 0),
        _ => (0, 0, 1, 1),
    };
    e.mem.set_u32(CTRL, ctor);
    e.mem.set_u32(CTRL + 4, alloc);
    e.mem.set_u32(CTRL + 8, finder);
    e.mem.set_u32(CTRL + 0x10, node);
    e.mem
        .set_u32(FINDER, if finder == 0 { 0 } else { 0x0040_7777 });
    let redirector = block(e, 8);
    let vtable = block(e, 0x20);
    e.mem.set_u32(vtable + 0x18, REDIRECT);
    e.mem.set_u32(redirector, vtable);
    e.mem.set_u32(CTRL + 0x20, redirector);
}

#[test]
fn open_archive() {
    Diff::new(entry!(0x00af_4be0, opening::open_archive(Ptr, u16, u8) -> u32))
        .goes_by_address(CRT_BY_ADDRESS)
        .goes_by_address(&[0x00af_7eb0, 0x00af_4be0, 0x00af_5ab0])
        .goes_by_address(OPENING_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 0x0022]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            archive_list(e, case.word(1));
            open_scenario(e, case.word(2));
            e.mem.set_u32(CTRL + 0xc, case.word(4));
            e.mem.set_u8(ARCHIVES_ON, case.word(5) as u8);
            // No null name: the exe's first `strcpy_s` of it goes to the invalid-parameter handler.
            let name = text(e, NAMES[case.word(0) as usize]);
            vec![name, case.word(3), case.word(4) * 0x41]
        })
        .run()
        .assert_same();
}

/// Master lists: plain, with spaces, tabs and newlines and a `\n` two from its end, one with an
/// archive the finder misses, and an empty one.
const MASTERS: &[&[u8]] = &[
    b"Fallout - Meshes.bsa, Update.bsa",
    b"Fallout - Textures.bsa, \t\nDeadMoney - Main.bsa,Mine.bsa\n ",
    b"Fallout - A.bsa, Gone.bsa, HonestHearts.bsa",
    b"",
];
/// Plugins.txt's lines: comments, empty lines, plugins whose archive is there or missing, and a
/// line with no plugin.
const LINES: &[&[u8]] = &[
    b"# a comment\n",
    b"",
    b"\n",
    b"FalloutNV.esm\n",
    b"Mod.esp\n",
    b"Readme.txt\n",
    b"Missing.esp\n",
    b"OldWorldBlues.esm",
];

/// The type table in an order the sort has to change, with distinct types.
fn type_table(e: &mut Engine) {
    const EXTENSIONS: [&[u8]; 26] = [
        b"nif",
        b"dds",
        b"KF",
        b"wav",
        b"Ogg",
        b"lip",
        b"spt",
        b"egm",
        b"tri",
        b"xml",
        b"psa",
        b"bto",
        b"btr",
        b"txt",
        b"dlodsettings",
        b"fuz",
        b"mp3",
        b"egt",
        b"bsa",
        b"ctl",
        b"Dat",
        b"lst",
        b"swf",
        b"fnt",
        b"tex",
        b"aaa",
    ];
    for (i, ext) in EXTENSIONS.iter().enumerate() {
        let at = TYPE_TABLE + 8 * i as u32;
        let mut name = [0u8; 4];
        let n = ext.len().min(3);
        name[..n].copy_from_slice(&ext[..n]);
        e.mem.write(at, &name);
        e.mem.set_u32(at + 4, 0x100 + 7 * i as u32);
    }
}

#[test]
fn open_master_archives() {
    Diff::new(entry!(0x00af_4550, opening::open_master_archives() -> bool))
        .goes_by_address(CRT_BY_ADDRESS)
        .goes_by_address(&[0x00af_7eb0, 0x00af_4be0, 0x00af_5ab0])
        .goes_by_address(OPENING_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1, 3]),
        ])
        .max_calls(1_000_000)
        .setup(|e, case| {
            world(e);
            type_table(e);
            open_scenario(e, case.word(4));
            e.mem.set_u8(ARCHIVES_ON, case.word(3) as u8);
            e.mem.set_u32(LIST, 0);
            e.mem.set_u32(INVALIDATION_FILE, 0);
            let master = text(e, MASTERS[case.word(0) as usize]);
            e.mem.set_u32(MASTER_LIST, master);
            // No file, every line, or the plugin lines only.
            let lines: Vec<&[u8]> = match case.word(1) {
                0 => vec![],
                1 => LINES.to_vec(),
                _ => LINES[3..5].to_vec(),
            };
            e.mem
                .set_u32(CTRL + 0x14, if case.word(1) == 0 { 0 } else { 0x0050_0000 });
            for (i, line) in lines.iter().enumerate() {
                let at = text(e, line);
                e.mem.set_u32(CTRL + 0x40 + 4 * i as u32, at);
            }
            // The archive of each type: none, some taken already, or every one.
            for kind in 0..9u32 {
                let taken = match case.word(2) {
                    0 => false,
                    1 => kind % 3 == 1,
                    _ => true,
                };
                e.mem.set_u32(
                    ARCHIVE_OF_TYPE + 4 * kind,
                    if taken { 0x0400_0000 + kind } else { 0 },
                );
                e.mem
                    .set_u32(TYPE_BUFFER_SIZES + 4 * kind, 0x8000 + 0x3000 * kind);
            }
            vec![]
        })
        .run()
        .assert_same();
}
