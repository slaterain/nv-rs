//! The differential tests of the archive manager's list functions, path and entry lookups and
//! invalidation reading (`engine_typed::archives::{registry, find_file, invalidation}`) against
//! their translations. Each test builds the archive list in guest memory (the head node at
//! `011f8160`, `(archive, next)` nodes, archives filled with 0x6b6b6b6b around their reference
//! counts, type bits, names and the answers their stand-ins give), the two rows of archive
//! pointers at `011f8190` and the hash arrays at `011f8168` / `011f816c`.
//!
//! What stands in: the synchronisation imports and `DeleteThis` (as in `typed_archives.rs`), the
//! CRT string functions the walks compare and copy with, the list and `NiPointer` methods, the
//! memory manager, the path trim and hash, each archive's lookups (answering from words of the
//! archive the test sets) and the invalidation file. Each logs its words; the answers vary with
//! the case. `00af6910` runs as itself (a member of the family) over real directory tables.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::archives::{self, find_file, invalidation, registry};

/// The archive manager's data page and the words on it.
/// The CRT functions the typed code calls with `typed_call!` (the CRT family is not named here,
/// so they go by address to their translations or the stand-ins).
const CRT_BY_ADDRESS: &[u32] = &[0x00ec_65a6, 0x00ec_68e4];
const DATA_PAGE: u32 = 0x011f_8000;
const LIST: u32 = 0x011f_8160;
const FILE_HASHES: u32 = 0x011f_8168;
const DIRECTORY_HASHES: u32 = 0x011f_816c;
const POINTER_SINGLE: u32 = 0x011f_8188;
const POINTER_ROWS: u32 = 0x011f_8190;
const POINTER_ROW_SIZE: u32 = 0x24;
const FILE_FINDER: u32 = 0x011f_81dc;
/// The imports' slots.
const ENTER: u32 = 0x00fd_f05c;
const LEAVE: u32 = 0x00fd_f100;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
/// The callees by address.
const STRICMP: u32 = 0x00ec_68e4;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRSTR: u32 = 0x00ec_7750;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const LIST_ADD_TAIL: u32 = 0x00af_cc10;
const LIST_REMOVE: u32 = 0x00af_c960;
const LIST_REMOVE_ALL: u32 = 0x00af_caf0;
const LIST_DESTRUCTOR: u32 = 0x00af_c7f0;
const POINTER_ASSIGN: u32 = 0x00af_d1b0;
const FINDER_LOOKUP: u32 = 0x00af_e0d0;
const FINDER_GET_FILE: u32 = 0x00af_df00;
const STATE_OWNER: u32 = 0x00af_f100;
const STRLEN: u32 = 0x00ec_6130;
/// `00afce90`, the 8-byte hash compare the translated searches call as plain Rust.
const HASH_COMPARE: u32 = 0x00af_ce90;
/// The `"\\"` `00af5ab0` looks for.
const TEXT_BACKSLASH: u32 = 0x010a_445c;
const VALID_FILE: u32 = 0x00af_b2a0;
const ON_DISK: u32 = 0x00af_b190;
const HASH_ARRAY_CONSTRUCTOR: u32 = 0x00af_cce0;
const HASH_CONSTRUCTOR: u32 = 0x00af_d390;
const ARRAY_ADD: u32 = 0x00a1_1d20;
const TRIM: u32 = 0x00b0_14b0;
const HASH_PATH: u32 = 0x00af_d270;
const FILE_BY_ENTRY: u32 = 0x00af_a750;
const INVALIDATE: u32 = 0x00af_ac20;
/// The vtable targets, past `.text`.
const DELETE_THIS: u32 = 0x00ff_1000;
const ARCHIVE_NAME: u32 = 0x00ff_1004;
const DELETING_DESTRUCTOR: u32 = 0x00ff_1008;
const FILE_OPEN: u32 = 0x00ff_100c;
const FILE_GET_LINE: u32 = 0x00ff_1010;
const FILE_READ: u32 = 0x00ff_1014;
/// The log the stand-ins write (a count, then `(tag, word, word)` triples), the knobs the case
/// sets for the stand-ins, and the state object `00aff100` answers.
const LOG: u32 = 0x0300_0000;
const KNOBS: u32 = 0x0301_0000;
const STATE_OBJECT: u32 = 0x0301_0800;
/// Knobs: 0 the stand-ins' answer seed, 1 whether the list methods null the temporary, 2 the
/// allocation that fails (1-based, 0 none), 3 allocations so far, 4 `00afcaf0` clears the list.
const SEED: u32 = 0;
const NULL_TEMPORARY: u32 = 1;
const FAILING_ALLOCATION: u32 = 2;
const ALLOCATIONS: u32 = 3;
const EMPTY_CLEARS_LIST: u32 = 4;
/// The extension table `00af7db0` searches (`011ace08`, 0x1a rows of `char[4]` and a type).
const TYPE_TABLE: u32 = 0x011a_ce08;
const TYPE_ROWS: u32 = 0x1a;
/// Archive words the stand-ins read (past `m_iRuntimeID`): its name and `00afac20`'s answer.
const ARCHIVE_SIZE: u32 = 0x1d0;
const NAME: u32 = 0x1c8;
const ANSWER: u32 = 0x1cc;
/// The hashes `00afd270` gives every path: the directory's and the file's.
const DIRECTORY_HASH: [u32; 2] = [0xd1, 0xd2];
const FILE_HASH: [u32; 2] = [0xf1, 0xf2];
const FILL: u32 = 0x6b6b_6b6b;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, first: u32, second: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 12 * n, tag);
    e.mem.set_u32(LOG + 8 + 12 * n, first);
    e.mem.set_u32(LOG + 12 + 12 * n, second);
    e.mem.set_u32(LOG, n + 1);
}

/// How many log entries have `tag`.
fn logged(e: &Engine, tag: u32) -> u32 {
    (0..e.mem.u32(LOG))
        .filter(|n| e.mem.u32(LOG + 4 + 12 * n) == tag)
        .count() as u32
}

fn knob(e: &Engine, which: u32) -> u32 {
    e.mem.u32(KNOBS + 4 * which)
}

fn set_knob(e: &mut Engine, which: u32, value: u32) {
    e.mem.set_u32(KNOBS + 4 * which, value);
}

fn c_string(e: &Engine, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut p = at;
    while e.mem.u8(p) != 0 {
        out.push(e.mem.u8(p));
        p += 1;
    }
    out
}

fn put_string(e: &mut Engine, s: &str) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    for (i, b) in s.bytes().enumerate() {
        e.mem.set_u8(at + i as u32, b);
    }
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

/// The list's append (`00afcc10`, tag 12) or remove (`00afc960`): logs the archive in the
/// temporary, appends or removes it, and nulls the temporary when the knob says.
fn list_method(e: &mut Engine, tag: u32, a: &[u32]) -> Ret {
    let held = e.mem.u32(a[1]);
    log(e, tag, a[0], held);
    if held != 0 {
        if tag == 12 {
            append(e, a[0], held);
        } else {
            unlink(e, a[0], held);
        }
    }
    if knob(e, NULL_TEMPORARY) != 0 {
        e.mem.set_u32(a[1], 0);
    }
    ret(0)
}

/// `00afcc10`: the archive into the last node when it is empty (`00afccce`), else into a new node
/// after it (`00afccc2`).
fn append(e: &mut Engine, list: u32, held: u32) {
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    if e.mem.u32(node) == 0 {
        e.mem.set_u32(node, held);
        return;
    }
    let added = e.mem.alloc(8);
    e.mem.set_u32(added, held);
    e.mem.set_u32(added + 4, 0);
    e.mem.set_u32(node + 4, added);
}

/// `00afc960`: unlinks the first node holding the archive; the head takes its next node's archive
/// and link (`00afca1d`), or holds none when it is the only node.
fn unlink(e: &mut Engine, list: u32, held: u32) {
    let mut previous = list;
    let mut node = list;
    while node != 0 && e.mem.u32(node) != held {
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        return;
    }
    if node != list {
        e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
        return;
    }
    let next = e.mem.u32(list + 4);
    if next == 0 {
        e.mem.set_u32(list, 0);
    } else {
        e.mem.set_u32(list + 4, e.mem.u32(next + 4));
        e.mem.set_u32(list, e.mem.u32(next));
    }
}

/// The extension table's rows, in `_stricmp` order.
const EXTENSIONS: [&str; TYPE_ROWS as usize] = [
    "bto", "btr", "dds", "dlo", "egm", "egt", "fnt", "fuz", "hdr", "kf", "lip", "lod", "lst",
    "mp3", "nif", "ogg", "psa", "spt", "tai", "tex", "tga", "tri", "txt", "wav", "xml", "xwm",
];

/// Every stand-in, each logging under its own tag.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x10000);
    e.map(KNOBS, 0x1000);
    e.map(DATA_PAGE, 0x1000);
    e.map(TYPE_TABLE & !0xfff, 0x1000);
    e.map(TEXT_BACKSLASH & !0xfff, 0x1000);
    e.mem.set_u8(TEXT_BACKSLASH, b'\\');
    e.mem.set_u8(TEXT_BACKSLASH + 1, 0);
    for (i, extension) in EXTENSIONS.iter().enumerate() {
        let row = TYPE_TABLE + 8 * i as u32;
        for (j, b) in extension.bytes().enumerate() {
            e.mem.set_u8(row + j as u32, b);
        }
        let types = match *extension {
            "nif" => 1,
            "dds" => 2,
            "wav" => 0x10,
            "kf" => 3,
            _ => 0x40,
        };
        e.mem.set_u32(row + 4, types);
    }
    e.register(ENTER, |e, a| {
        log(e, 1, a[0], 0);
        ret(0)
    });
    e.register(LEAVE, |e, a| {
        log(e, 2, a[0], 0);
        ret(0)
    });
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 3, a[0], n);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        log(e, 4, a[0], n);
        ret(n)
    });
    e.register(DELETE_THIS, |e, a| {
        log(e, 5, a[0], 0);
        ret(0)
    });
    e.register(ARCHIVE_NAME, |e, a| {
        log(e, 6, a[0], 0);
        ret(e.mem.u32(a[0] + NAME))
    });
    e.register(STRICMP, |e, a| {
        let (x, y) = (c_string(e, a[0]), c_string(e, a[1]));
        log(e, 7, a[0], a[1]);
        let order = x.to_ascii_lowercase().cmp(&y.to_ascii_lowercase());
        ret(order as i32 as u32)
    });
    e.register(STRCPY_S, |e, a| {
        log(e, 8, a[0], a[1]);
        let s = c_string(e, a[2]);
        for (i, b) in s.iter().enumerate() {
            e.mem.set_u8(a[0] + i as u32, *b);
        }
        e.mem.set_u8(a[0] + s.len() as u32, 0);
        ret(0)
    });
    e.register(STRSTR, |e, a| {
        let (s, n) = (c_string(e, a[0]), c_string(e, a[1]));
        log(e, 9, a[0], a[1]);
        let at = s.windows(n.len()).position(|w| w == n.as_slice());
        ret(at.map_or(0, |i| a[0] + i as u32))
    });
    e.register(ALLOCATE, |e, a| {
        let n = knob(e, ALLOCATIONS) + 1;
        set_knob(e, ALLOCATIONS, n);
        // The file objects `00afa550` makes are not built here: their allocation fails.
        let block = if knob(e, FAILING_ALLOCATION) == n || a[1] == 0x160 || a[1] == 0x178 {
            0
        } else {
            e.mem.alloc(a[1])
        };
        if block != 0 {
            for i in 0..a[1] / 4 {
                e.mem.set_u32(block + 4 * i, FILL);
            }
        }
        log(e, 10, a[1], block);
        ret(block)
    });
    e.register(DEALLOCATE, |e, a| {
        log(e, 11, a[0], a[1]);
        ret(0)
    });
    e.register(LIST_ADD_TAIL, |e, a| list_method(e, 12, a));
    e.register(LIST_REMOVE, |e, a| list_method(e, 13, a));
    e.register(LIST_REMOVE_ALL, |e, a| {
        log(e, 14, a[0], 0);
        if knob(e, EMPTY_CLEARS_LIST) != 0 {
            e.mem.set_u32(LIST, 0);
        }
        ret(0)
    });
    e.register(LIST_DESTRUCTOR, |e, a| {
        log(e, 15, a[0], 0);
        ret(0)
    });
    e.register(POINTER_ASSIGN, |e, a| {
        log(e, 16, a[0], a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(DELETING_DESTRUCTOR, |e, a| {
        log(e, 17, a[0], a[1]);
        ret(a[0])
    });
    e.register(FINDER_LOOKUP, |e, a| {
        log(e, 18, a[1], a[2]);
        // The finder answers the name as found on disk: in capitals.
        let s = c_string(e, a[2]).to_ascii_uppercase();
        for (i, b) in s.iter().enumerate() {
            e.mem.set_u8(a[2] + i as u32, *b);
        }
        ret(knob(e, SEED) & 1)
    });
    e.register(STATE_OWNER, |e, _| {
        log(e, 19, 0, 0);
        ret(STATE_OBJECT)
    });
    e.register(STRLEN, |e, a| {
        log(e, 20, a[0], 0);
        ret(c_string(e, a[0]).len() as u32)
    });
    e.register(VALID_FILE, |e, a| {
        log(e, 24, a[1], a[2]);
        ret(u32::from(knob(e, SEED) & 8 == 0 || a[2] != 0))
    });
    e.register(ON_DISK, |e, a| {
        log(e, 25, a[1], a[2]);
        ret((knob(e, SEED) >> 4) & 1)
    });
    e.register(HASH_PATH, |e, a| {
        log(e, 23, a[0], a[1] ^ a[2]);
        for i in 0..2 {
            e.mem.set_u32(a[1] + 4 * i, DIRECTORY_HASH[i as usize]);
            e.mem.set_u32(a[2] + 4 * i, FILE_HASH[i as usize]);
        }
        ret(0)
    });
    e.register(TRIM, |e, a| {
        log(e, 21, a[0], 0);
        ret(a[0] + 1)
    });
    e.register(FILE_BY_ENTRY, |e, a| {
        log(e, 26, a[0], a[1] ^ a[2].rotate_left(16) ^ a[3]);
        ret(0xf11e_1000 ^ a[2])
    });
    e.register(INVALIDATE, |e, a| {
        log(e, 28, a[0], e.mem.u32(a[1]) ^ e.mem.u32(a[2]) ^ a[3]);
        ret(e.mem.u32(a[0] + ANSWER))
    });
}

/// What an archive's tables hold of the path every lookup hashes: not its directory, the
/// directory but not the file, both, or both behind bit 0 of `cArchiveFlags` (searches off).
const MISSING: u32 = 0;
const DIRECTORY_ONLY: u32 = 1;
const HAS_FILE: u32 = 2;
const SEARCHES_OFF: u32 = 3;

/// The archive's `BSArchive` tables: three directories in hash order, the middle one the path's
/// (unless `MISSING`) with three files, the middle one the path's (with `HAS_FILE` or
/// `SEARCHES_OFF`). Its last directory and file indices are the middle ones with seed bits 0 and
/// 1, else out of range, so the searches run.
fn tables(e: &mut Engine, a: u32, has: u32, seed: u32) {
    let directories = e.mem.alloc(0x30);
    let files = e.mem.alloc(0x30);
    let low = if has == MISSING {
        0xd3
    } else {
        DIRECTORY_HASH[0]
    };
    for (i, hash) in [0x10, low, 0xff].into_iter().enumerate() {
        let d = directories + 16 * i as u32;
        e.mem.set_u32(d, hash);
        e.mem.set_u32(d + 4, DIRECTORY_HASH[1]);
        e.mem.set_u32(d + 8, 3);
        e.mem.set_u32(d + 0xc, files);
    }
    let low = if has == DIRECTORY_ONLY {
        0xf4
    } else {
        FILE_HASH[0]
    };
    for (i, hash) in [0xf0, low, 0xf5].into_iter().enumerate() {
        let f = files + 16 * i as u32;
        e.mem.set_u32(f, hash);
        e.mem.set_u32(f + 4, FILE_HASH[1]);
        e.mem.set_u32(f + 8, 0x100 * (i as u32 + 1));
        e.mem.set_u32(f + 0xc, 0x1000 * (i as u32 + 1));
    }
    e.mem.set_u32(a + 0x16c, 0);
    e.mem.set_u32(a + 0x170, 3);
    e.mem.set_u32(a + 0x174, 3);
    e.mem.set_u32(a + 0x184, directories);
    e.mem
        .set_u32(a + 0x194, if seed & 1 != 0 { 1 } else { FILL });
    e.mem
        .set_u32(a + 0x198, if seed & 2 != 0 { 1 } else { u32::MAX });
    e.mem.set_u8(a + 0x1b4, u8::from(has == SEARCHES_OFF));
}

/// One archive filled with 0x6b6b6b6b: its type bits, reference count, file name and the answer
/// its lookups give.
fn archive(e: &mut Engine, types: u16, refs: u32, name: &str, answer: u32) -> u32 {
    let a = e.mem.alloc(ARCHIVE_SIZE);
    for i in 0..ARCHIVE_SIZE / 4 {
        e.mem.set_u32(a + 4 * i, FILL);
    }
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x18, ARCHIVE_NAME);
    let ref_vtable = e.mem.alloc(8);
    e.mem.set_u32(ref_vtable + 4, DELETE_THIS);
    e.mem.set_u32(a, vtable);
    e.mem.set_u32(a + 0x158, ref_vtable);
    e.mem.set_u32(a + 0x15c, refs);
    e.mem.set_u16(a + 0x180, types);
    let name = put_string(e, name);
    e.mem.set_u32(a + NAME, name);
    e.mem.set_u32(a + ANSWER, answer);
    a
}

/// The list of `archives`, in order (a null archive where one is 0).
fn list(e: &mut Engine, archives: &[u32]) -> u32 {
    let mut next = 0;
    for &a in archives.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, a);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    e.mem.set_u32(LIST, next);
    next
}

/// The test world: five archives and a null node. Meshes (`00afac20` answers 0), textures
/// (answers 7), a second meshes one whose count is 0 (asking it deletes it; answers 2), sounds
/// (answers 0x100: true only in a whole word) and one with no type bits (answers 9). With seed
/// bit 2 the first two's answers and tables swap, so the walks stop at another archive.
fn world(e: &mut Engine, seed: u32) -> Vec<u32> {
    stand_ins(e);
    set_knob(e, SEED, seed);
    let swap = seed & 4 != 0;
    let meshes = archive(e, 1, 1, "Fallout - Meshes.bsa", if swap { 7 } else { 0 });
    let textures = archive(e, 2, 3, "Fallout - Textures.bsa", if swap { 0 } else { 7 });
    let dying = archive(e, 1, 0, "Update.bsa", 2);
    let sounds = archive(e, 0x10, 1, "Fallout - Sound.bsa", 0x100);
    let untyped = archive(e, 0, 1, "Misc.bsa", 9);
    list(e, &[meshes, 0, textures, dying, sounds, untyped]);
    let world = vec![meshes, textures, dying, sounds, untyped];
    let has = if swap {
        [DIRECTORY_ONLY, HAS_FILE, HAS_FILE, MISSING, HAS_FILE]
    } else {
        [HAS_FILE, DIRECTORY_ONLY, HAS_FILE, SEARCHES_OFF, HAS_FILE]
    };
    for (&a, has) in world.iter().zip(has) {
        tables(e, a, has, seed);
    }
    world
}

/// The archive pointer rows: slot `i` of row 0 holds `world[i % 5]` when bit `i` of `mask`, row 1
/// holds `world[(i + 2) % 5]` when bit `i + 9`; `011f8188` holds `world[0]` with bit 18.
fn pointer_rows(e: &mut Engine, world: &[u32], mask: u32) {
    for i in 0..9 {
        if mask & (1 << i) != 0 {
            e.mem
                .set_u32(POINTER_ROWS + 4 * i, world[i as usize % world.len()]);
        }
        if mask & (1 << (i + 9)) != 0 {
            e.mem.set_u32(
                POINTER_ROWS + POINTER_ROW_SIZE + 4 * i,
                world[(i as usize + 2) % world.len()],
            );
        }
    }
    if mask & (1 << 18) != 0 {
        e.mem.set_u32(POINTER_SINGLE, world[0]);
    }
}

/// A hash array object with `count` blocks (its vtable's slot 0 the deleting destructor).
fn hash_array(e: &mut Engine, count: u32) -> u32 {
    let array = e.mem.alloc(0x10);
    let vtable = e.mem.alloc(4);
    e.mem.set_u32(vtable, DELETING_DESTRUCTOR);
    let buffer = e.mem.alloc((4 * count).max(4));
    for i in 0..count {
        e.mem.set_u32(buffer + 4 * i, 0xb10c_0000 + i);
    }
    e.mem.set_u32(array, vtable);
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, count);
    e.mem.set_u32(array + 0xc, count);
    array
}

/// Answers the archive `which` picks: 0..5 from the world, 5 null.
fn pick(world: &[u32], which: u32) -> u32 {
    world.get(which as usize).copied().unwrap_or(0)
}

/// Seeds: bit 0 the finder's answer and the last directory tried first, bit 1 the last file tried
/// first, bit 2 the first two archives swapped, bit 3 `00afb2a0` failing without `any`, bit 4
/// `00afb190` finding the file on disk.
const SEEDS: &[u32] = &[0, 1, 2, 4, 7, 8, 0x13, 0x1c];

/// `00af5320` for each archive's name in another case, a name no archive has, with no list.
#[test]
fn find_by_name() {
    const NAMES: &[&str] = &[
        "fallout - meshes.BSA",
        "FALLOUT - TEXTURES.BSA",
        "update.bsa",
        "Misc.bsa",
        "None.bsa",
    ];
    Diff::new(entry!(0x00af_5320, registry::find_by_name(Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
        .setup(|e, case| {
            world(e, 0);
            if case.word(1) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            vec![put_string(e, NAMES[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// `00af5480` with each archive, the dying one and null, with and without a list, the list's
/// method nulling its temporary or not.
#[test]
fn add() {
    Diff::new(entry!(0x00af_5480, registry::add(u32)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            let world = world(e, 0);
            if case.word(1) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            set_knob(e, NULL_TEMPORARY, case.word(2));
            vec![pick(&world, case.word(0))]
        })
        .run()
        .assert_same();
}

/// The pointer-row masks: none, every slot of both rows and `011f8188`, alternating, the last
/// slots only.
const ROW_MASKS: &[u32] = &[0, 0x7_ffff, 0x5_5555, 0x2_aaaa, (1 << 8) | (1 << 17)];

/// `00af5550` and `00af56d0` with each archive and null, with and without a list, over the
/// pointer-row masks.
#[test]
fn remove() {
    Diff::new(entry!(0x00af_5550, registry::remove(u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 2, 4, 5]),
            Input::Flag,
            Input::Of(ROW_MASKS),
            Input::Flag,
        ])
        .setup(|e, case| {
            let world = world(e, 0);
            pointer_rows(e, &world, case.word(2));
            if case.word(1) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            set_knob(e, NULL_TEMPORARY, case.word(3));
            vec![pick(&world, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_56d0, registry::remove_if_listed(u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 2, 4, 5]),
            Input::Flag,
            Input::Of(ROW_MASKS),
            Input::Flag,
        ])
        .setup(|e, case| {
            let world = world(e, 0);
            pointer_rows(e, &world, case.word(2));
            if case.word(1) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            set_knob(e, NULL_TEMPORARY, case.word(3));
            vec![pick(&world, case.word(0))]
        })
        .run()
        .assert_same();
}

/// `00af5700` for each name, with and without a list or a finder, the finder answering by seed.
#[test]
fn remove_by_name() {
    const NAMES: &[&str] = &[
        "fallout - meshes.bsa",
        "Fallout - Sound.bsa",
        "misc.BSA",
        "None.bsa",
    ];
    Diff::new(entry!(0x00af_5700, registry::remove_by_name(u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let world = world(e, case.word(3));
            pointer_rows(e, &world, 0x7_ffff);
            if case.word(1) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            if case.word(2) != 0 {
                e.mem.set_u32(FILE_FINDER, 0xf1d0_0000);
            }
            vec![put_string(e, NAMES[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// The hash-array counts: none (no array), an empty array, one block, three.
const ARRAY_COUNTS: &[u32] = &[u32::MAX, 0, 1, 3];

/// `00af5820` with and without a list (its emptying clearing the head or not), each hash array
/// absent, empty or holding blocks, and the pointer rows set or not.
#[test]
fn shut_down() {
    Diff::new(entry!(0x00af_5820, registry::shut_down()))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(ARRAY_COUNTS),
            Input::Of(ARRAY_COUNTS),
            Input::Of(&[0, 0x5_5555]),
        ])
        .setup(|e, case| {
            let world = world(e, 0);
            pointer_rows(e, &world, case.word(4));
            if case.word(0) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            set_knob(e, EMPTY_CLEARS_LIST, case.word(1));
            for (holder, count) in [
                (FILE_HASHES, case.word(2)),
                (DIRECTORY_HASHES, case.word(3)),
            ] {
                if count != u32::MAX {
                    let array = hash_array(e, count);
                    e.mem.set_u32(holder, array);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// `00af59e0`: nothing.
#[test]
fn cleanup_strings_after_startup() {
    Diff::new(entry!(
        0x00af_59e0,
        registry::cleanup_strings_after_startup()
    ))
    .family(&archives::ARCHIVES)
    .goes_by_address(CRT_BY_ADDRESS)
    .setup(|e, _| {
        world(e, 0);
        vec![]
    })
    .run()
    .assert_same();
}

/// `00af59f0` with and without a list, from each state 0 to 4, the build moving the state or not.
#[test]
fn build_name_tables() {
    Diff::new(entry!(0x00af_59f0, registry::build_name_tables()))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            // No null node: the exe hands each node's archive to `00af8f10` unchecked.
            let world = world(e, case.word(2));
            list(e, &world);
            if case.word(0) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            e.mem.set_u32(STATE_OBJECT + 0x5c, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

/// The invalidation file's lines: a directory with a leading `\`, a directory without, two
/// files, a directory that is only `\`.
const LINES: &[&str] = &["\\textures\\a", "meshes\\b", "c.nif", "D.DDS", "\\"];

/// An invalidation file object: its vtable (deleting destructor, `Open`, `GetLine`), its
/// position word (+4), its read function (+8), its next line's index (+0xc) and its line count
/// (+0x10).
fn invalidation_file(e: &mut Engine, lines: u32, opens: u32) -> u32 {
    let file = e.mem.alloc(0x20);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable, DELETING_DESTRUCTOR);
    e.mem.set_u32(vtable + 0x20, FILE_OPEN);
    e.mem.set_u32(vtable + 0x34, FILE_GET_LINE);
    e.mem.set_u32(file, vtable);
    e.mem.set_u32(file + 4, 0x40);
    e.mem.set_u32(file + 8, FILE_READ);
    e.mem.set_u32(file + 0xc, 0);
    e.mem.set_u32(file + 0x10, lines);
    e.mem.set_u32(file + 0x14, opens);
    e.register(FILE_OPEN, |e, a| {
        log(e, 30, a[0], a[1] ^ a[2]);
        ret(e.mem.u32(a[0] + 0x14))
    });
    e.register(FILE_GET_LINE, |e, a| {
        log(e, 31, a[1], a[2] ^ a[3]);
        let next = e.mem.u32(a[0] + 0xc);
        if next >= e.mem.u32(a[0] + 0x10) {
            return ret(0);
        }
        e.mem.set_u32(a[0] + 0xc, next + 1);
        let line = LINES[next as usize % LINES.len()];
        for (i, b) in line.bytes().enumerate() {
            e.mem.set_u8(a[1] + i as u32, b);
        }
        e.mem.set_u8(a[1] + line.len() as u32, 0);
        ret(line.len() as u32 + 1)
    });
    e.register(FILE_READ, |e, a| {
        log(e, 32, a[1] ^ a[3], a[2] ^ (a[4] << 8) ^ e.mem.u32(a[3]));
        e.mem.set_u8(a[1], b'\n');
        ret(knob(e, SEED) & 1)
    });
    e.register(FINDER_GET_FILE, |e, a| {
        log(e, 33, a[0], a[1] ^ a[2]);
        ret(e.mem.u32(KNOBS + 0x40))
    });
    e.register(HASH_ARRAY_CONSTRUCTOR, |e, a| {
        log(e, 34, a[0], 0);
        for i in 1..4 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        ret(a[0])
    });
    e.register(HASH_CONSTRUCTOR, |e, a| {
        log(e, 35, a[1], a[2]);
        ret(a[0] ^ 0x80)
    });
    // `00a11d20`: grows a full array (to 4, doubling up to 0x400, then by 0x400) and stores the
    // element at the end.
    e.register(ARRAY_ADD, |e, a| {
        log(e, 36, a[0], e.mem.u32(a[1]));
        // A null array (its allocation failed) would fault in the exe; nothing is added.
        if a[0] == 0 {
            return ret(0);
        }
        let size = e.mem.u32(a[0] + 8);
        let capacity = e.mem.u32(a[0] + 0xc);
        if size == capacity {
            let grown = match capacity {
                0 => 4,
                c if c > 0x400 => c + 0x400,
                c => 2 * c,
            };
            let buffer = e.mem.alloc(4 * grown);
            let old = e.mem.u32(a[0] + 4);
            for i in 0..size {
                e.mem.set_u32(buffer + 4 * i, e.mem.u32(old + 4 * i));
            }
            e.mem.set_u32(a[0] + 4, buffer);
            e.mem.set_u32(a[0] + 0xc, grown);
        }
        let buffer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(buffer + 4 * size, e.mem.u32(a[1]));
        e.mem.set_u32(a[0] + 8, size + 1);
        ret(size)
    });
    file
}

/// `00af5ab0`: a null path, a missing file, a failed open (an answer true only in a whole word),
/// and files of 0 to 5 lines with the arrays made already or not and each allocation failing.
#[test]
fn read_invalidation_file() {
    Diff::new(entry!(0x00af_5ab0, invalidation::read_file(Ptr)))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 5]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 6]),
        ])
        .setup(|e, case| {
            world(e, case.word(1));
            let opens = if case.word(0) == 2 { 0x100 } else { 1 };
            let file = invalidation_file(e, case.word(1), opens);
            if case.word(0) != 1 {
                e.mem.set_u32(KNOBS + 0x40, file);
            }
            if case.word(2) != 0 {
                let files = hash_array(e, 1);
                let directories = hash_array(e, 2);
                e.mem.set_u32(FILE_HASHES, files);
                e.mem.set_u32(DIRECTORY_HASHES, directories);
            }
            set_knob(e, FAILING_ALLOCATION, case.word(3));
            let path = if case.word(0) == 0 {
                0
            } else {
                put_string(e, "ArchiveInvalidation.txt")
            };
            vec![path]
        })
        .run()
        .assert_same();
}

/// `00af5e40` with and without a list, the archives' answers swapped by seed so a different
/// archive (or none, the sound archive's 0x100 being false in a byte) invalidates.
#[test]
fn invalidate_file() {
    Diff::new(entry!(0x00af_5e40, invalidation::invalidate_file(u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .inputs(&[Input::Flag, Input::Of(SEEDS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let world = world(e, case.word(1));
            if case.word(0) == 0 {
                e.mem.set_u32(LIST, 0);
            }
            // Which archives answer: all as built, none but the sound one, only the dying one.
            match case.word(2) {
                1 => {
                    for &a in &world[..3] {
                        e.mem.set_u32(a + ANSWER, 0);
                    }
                    e.mem.set_u32(world[4] + ANSWER, 0);
                }
                2 => {
                    for &a in &[world[0], world[1], world[4]] {
                        e.mem.set_u32(a + ANSWER, 0);
                    }
                }
                _ => {}
            }
            vec![put_string(e, "\\textures\\a.dds")]
        })
        .run()
        .assert_same();
}

/// The type masks: the path's extension's (with each answer the seed picks), each type, none, two
/// types and one with bits past 16.
const TYPES: &[u32] = &[0xffff, 1, 2, 0x10, 0, 3, 0x1_0002];

/// The paths the lookups ask for, one per seed in turn: each archive type's extension, one in
/// no row of the table (type 0x100) and a two-letter one.
const PATHS: &[&str] = &[
    "\\meshes\\a.nif",
    "\\textures\\b.DDS",
    "\\sound\\c.wav",
    "\\x\\d.zzz",
    "\\e.kf",
];

/// The path lookups' world: the tables of the first `hide` archives miss the path, so the walks
/// go further down the list.
fn lookup_world(e: &mut Engine, seed: u32, list_present: u32, hide: u32) -> u32 {
    let world = world(e, seed);
    for &a in world.iter().take(hide as usize) {
        tables(e, a, MISSING, seed);
    }
    if list_present == 0 {
        e.mem.set_u32(LIST, 0);
    }
    put_string(e, PATHS[seed as usize % PATHS.len()])
}

/// The hash records `00af6430` and `00af6540` pass on: the path's directory hash, and its file
/// hash or (with `other_file`) one no archive has.
fn hash_words(e: &mut Engine, other_file: u32) -> Vec<u32> {
    let directory = e.mem.alloc(8);
    let file = e.mem.alloc(8);
    e.mem.set_u32(directory, DIRECTORY_HASH[0]);
    e.mem.set_u32(directory + 4, DIRECTORY_HASH[1]);
    e.mem
        .set_u32(file, if other_file != 0 { 0xf3 } else { FILE_HASH[0] });
    e.mem.set_u32(file + 4, FILE_HASH[1]);
    vec![directory, file, put_string(e, "a.nif")]
}

/// `00af6160` and `00af6320` under each mask, seed, list or none, and depth.
#[test]
fn archive_of_path() {
    Diff::new(entry!(0x00af_6160, find_file::archive_of(Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(TYPES),
            Input::Of(SEEDS),
            Input::Flag,
            Input::Of(&[0, 2, 5]),
        ])
        .setup(|e, case| {
            let path = lookup_world(e, case.word(1), case.word(2), case.word(3));
            vec![path, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_6320, find_file::has_file(Ptr, u32) -> bool))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(TYPES),
            Input::Of(SEEDS),
            Input::Flag,
            Input::Of(&[0, 2, 5]),
        ])
        .setup(|e, case| {
            let path = lookup_world(e, case.word(1), case.word(2), case.word(3));
            vec![path, case.word(0)]
        })
        .run()
        .assert_same();
}

/// `00af5fa0` under each mask, seed, list or none, depth and passed word.
#[test]
fn get_file() {
    Diff::new(entry!(0x00af_5fa0, find_file::get_file(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(TYPES),
            Input::Of(SEEDS),
            Input::Flag,
            Input::Of(&[0, 2, 5]),
            Input::Of(&[0, 0x1234_5678]),
        ])
        .setup(|e, case| {
            let path = lookup_world(e, case.word(1), case.word(2), case.word(3));
            vec![path, case.word(4), case.word(0)]
        })
        .run()
        .assert_same();
}

/// An archive's real `BSArchive` directory table (`iDirectories` at +0x170, `pDirectories` at
/// +0x184), one directory of `count` entries at `entries`.
fn directories(e: &mut Engine, archive: u32, entries: u32, count: u32) {
    let table = e.mem.alloc(16);
    e.mem.set_u32(table, 0x1000);
    e.mem.set_u32(table + 4, FILL);
    e.mem.set_u32(table + 8, count);
    e.mem.set_u32(table + 0xc, entries);
    e.mem.set_u32(archive + 0x170, 1);
    e.mem.set_u32(archive + 0x184, table);
}

/// `00af6340` for an entry of each archive (the dying one included), one in none, with each
/// passed word and path; `00af6910` runs as itself.
#[test]
fn file_of_entry() {
    Diff::new(entry!(0x00af_6340, find_file::file_of_entry(u32, Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 7]),
            Input::Of(&[0, 0x40]),
        ])
        .setup(|e, case| {
            let world = world(e, 0);
            let entries = e.mem.alloc(0x400);
            for i in 0..0x100 {
                e.mem
                    .set_u32(entries + 4 * i, 0x8000_0000 ^ (i * 0x0101_0101));
            }
            for (i, &a) in world.iter().enumerate() {
                directories(e, a, entries + 0x40 * i as u32, 4);
            }
            let entry = entries + 0x40 * case.word(0) + 0x10;
            vec![FILL, entry, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// `00af6430` for each slot (and one past the rows) over the pointer-row masks.
#[test]
fn entry_in_slot() {
    Diff::new(entry!(0x00af_6430, find_file::entry_in_slot(u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 8]),
            Input::Of(ROW_MASKS),
            Input::Of(SEEDS),
            Input::Flag,
        ])
        .setup(|e, case| {
            let world = world(e, case.word(2));
            pointer_rows(e, &world, case.word(1));
            let mut words = vec![case.word(0)];
            words.extend(hash_words(e, case.word(3)));
            words
        })
        .run()
        .assert_same();
}

/// `00af6540` for type bits 0, 1, 4 and 15, bits past the type word, a shift that wraps (36 is
/// bit 4) and a byte past 255's low byte, each seed and depth, no list, and a file hash no archive has.
#[test]
fn entry_of_type() {
    Diff::new(entry!(0x00af_6540, find_file::entry_of_type(u8, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .goes_by_address(CRT_BY_ADDRESS)
        .translation_calls_plainly(&[HASH_COMPARE])
        .inputs(&[
            Input::Of(&[0, 1, 4, 15, 16, 36, 0x100]),
            Input::Of(SEEDS),
            Input::Of(&[0, 2, 5]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            lookup_world(e, case.word(1), case.word(3), case.word(2));
            let mut words = vec![case.word(0)];
            words.extend(hash_words(e, case.word(4)));
            words
        })
        .run()
        .assert_same();
}

/// A plain engine with the stand-ins, for the loop counts.
fn counted() -> Engine {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    e
}

/// The loops run as often as their bounds say: `00af5820` frees each block of both arrays and
/// clears all 18 row pointers; `00af5550` clears each pointer to the archive; `00af59f0` builds
/// each listed archive's tables; `00af5ab0` reads each line; `00af6540` asks each archive of the
/// type.
#[test]
fn loop_counts() {
    let mut e = counted();
    world(&mut e, 0);
    let files = hash_array(&mut e, 3);
    let directories = hash_array(&mut e, 2);
    e.mem.set_u32(FILE_HASHES, files);
    e.mem.set_u32(DIRECTORY_HASHES, directories);
    registry::shut_down(&mut e);
    assert_eq!(logged(&e, 11), 3 + 2 + 1, "blocks and the list node freed");
    assert_eq!(logged(&e, 16), 18, "row pointers cleared");

    let mut e = counted();
    let world_b = world(&mut e, 0);
    pointer_rows(&mut e, &world_b, 0x7_ffff);
    assert!(registry::remove(&mut e, world_b[0]));
    // Row 0 holds world[0] at slots 0 and 5, row 1 at slot 3 and 8, and 011f8188.
    assert_eq!(logged(&e, 16), 5, "pointers to the archive cleared");

    let mut e = counted();
    let world_d = world(&mut e, 0);
    list(&mut e, &world_d);
    e.mem.set_u32(STATE_OBJECT + 0x5c, 1);
    registry::build_name_tables(&mut e);
    assert_eq!(e.mem.u32(STATE_OBJECT + 0x5c), 1);

    let mut e = counted();
    world(&mut e, 0);
    let file = invalidation_file(&mut e, 5, 1);
    e.mem.set_u32(KNOBS + 0x40, file);
    let path = put_string(&mut e, "ArchiveInvalidation.txt");
    invalidation::read_file(&mut e, Ptr::new(path));
    assert_eq!(logged(&e, 32), 5, "a byte read after each line");
    assert_eq!(logged(&e, 36), 5, "each line's hash added");
    assert_eq!(logged(&e, 34), 2, "each array made once");

    let mut e = counted();
    let world_c = world(&mut e, 0);
    for &a in &world_c {
        tables(&mut e, a, MISSING, 0);
    }
    let words = hash_words(&mut e, 0);
    assert_eq!(
        find_file::entry_of_type(&mut e, 0, words[0], words[1], words[2]),
        0
    );
    assert_eq!(logged(&e, 3), 5, "every listed archive held once");
    assert_eq!(logged(&e, 4), 5, "and released once");
}
