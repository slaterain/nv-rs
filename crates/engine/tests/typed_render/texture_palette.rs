//! The texture palette (`00a614d0` to `00a61fb0`) against its translations.
//!
//! The world of a seed: the seven `BSTexMap`s and the `BSEntryMap` built in memory from a list of
//! textures (two keys that share a bucket in one map, one key in two classes, two file entries that
//! share an entry bucket, an item in class 6), which of them are in the palette, their reference
//! counts (1 to 3, so the purge's count of 2 is met by some), the purge limit and the lock's
//! recursion count. `BSTexMap::Remove` (`00a61890`) runs as its translation on both sides.
//!
//! What stands in: the memory manager (blocks of `0x6b` handed out from a page of the test's own, a
//! seed's allocation failing; a freed block marked), `tolower` (the C locale's, on the whole
//! sign-extended word), `memset`, `FindTexturePathOffset` (past the last backslash), the spin
//! lock's entry, the vector constructor (a mark), the texture's file entry (a word of the texture)
//! and the texture's virtual slots (`DeleteThis` marks the texture, the sides and the name holder
//! from its words).

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::render::{self, texture_palette};

const TEX_MAP_ARRAY: u32 = 0x011f_4464;
const ENTRY_MAP: u32 = 0x011f_4468;
const ADD_CRIT: u32 = 0x011f_4480;
const PARTIALLY_PURGED: u32 = 0x011f_4461;
const MAX_TEXTURES_TO_PURGE: u32 = 0x011a_95fc;

const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const TOLOWER: u32 = 0x00ec_67aa;
const MEMSET: u32 = 0x00ec_61c0;
const FIND_TEXTURE_PATH_OFFSET: u32 = 0x00af_4170;
const SPIN_LOCK_ENTER: u32 = 0x0040_fbf0;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const FILE_ENTRY_OF_TEXTURE: u32 = 0x00c5_d560;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The texture's stand-in slots, at `SLOT_FN + slot`.
const SLOT_FN: u32 = 0x00ff_6000;
const SLOTS: [u32; 4] = [4, 0x94, 0x98, 0x9c];
/// The allocator's page: the next block at +0, the allocation number at +4, the number that fails
/// at +8 (0: none).
const HEAP_PAGE: u32 = 0x0310_0000;
const HEAP_PAGE_SIZE: u32 = 0x1_0000;
const HEAP_START: u32 = HEAP_PAGE + 0x100;
const FREED: u32 = 0xf3ee_f3ee;
const PATTERN: u32 = 0x6b6b_6b6b;

const MAP_COUNT: u32 = 7;
const MAP_SIZE: u32 = 0xb28;
const MAP_BUCKETS: u32 = 0x2c9;
const ENTRY_BUCKETS: u32 = 0x3e9;
const ENTRY_COUNT: u32 = 0xfa4;
const MAP_COUNT_FIELD: u32 = 0xb24;

/// A texture: name pointer at +0x10, width +0x14, height +0x18, the file entry `00c5d560` answers
/// at +0x1c, its deletions counted at +0x20.
const TEXTURE_SIZE: u32 = 0x24;

/// (name, width, height, file entry, class the item is in).
const TEXTURES: &[(&str, u32, u32, u32, u32)] = &[
    ("textures\\aa.dds", 64, 64, 0x100, 0),
    ("textures\\b@.dds", 32, 100, 0x108, 0),
    ("cc.dds", 300, 20, 0, 2),
    ("dd.ddx", 600, 600, 0x5550, 3),
    ("AA.dds", 2048, 8, 0x200, 4),
    ("zz", 128, 128, 0x3f10, 1),
    ("q.tga", 64, 64, 0x80, 6),
    // Never in the palette.
    ("notin.dds", 64, 64, 0x700, 0),
];
const STRANGER: u32 = 7;

/// The native callees that stand in here (`tolower`, `memset`, the spin lock's entry, the vector
/// constructor): their own families' tests run them.
const NATIVE_STAND_INS: &[u32] = &[TOLOWER, MEMSET, SPIN_LOCK_ENTER, VECTOR_CONSTRUCTOR];

const SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5];
/// The seed with no palette.
const NO_PALETTE: u32 = 5;
const TEXTURE_INDEXES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, PATTERN);
    }
    at
}

fn string(e: &mut Engine, text: &str) -> u32 {
    bytes(e, text.as_bytes())
}

/// A C string of raw bytes (high bytes as they are, not UTF-8).
fn bytes(e: &mut Engine, text: &[u8]) -> u32 {
    let at = patterned(e, text.len() as u32 + 8);
    e.mem.set_cstr(at, text);
    at
}

/// The exe's hash of a key, done here to file the world's items.
fn hash(key: &str) -> u32 {
    let bytes = key.as_bytes();
    let mut h = 0u32;
    for (i, c) in bytes.iter().enumerate() {
        let lower = u32::from(c.to_ascii_lowercase());
        if lower == 0x2e && bytes.len() == i + 4 {
            break;
        }
        h = h.wrapping_mul(33).wrapping_add(lower);
    }
    h % MAP_BUCKETS
}

fn key_of(name: &str) -> &str {
    name.rfind('\\').map_or(name, |i| &name[i + 1..])
}

fn present(seed: u32, i: u32) -> bool {
    i != STRANGER && (seed == 0 || (i + seed) % 5 != 0)
}

fn stand_ins(e: &mut Engine, seed: u32) {
    for (addr, len) in [(0x011a_9000, 0x1000), (0x011f_4000, 0x1000)] {
        e.map(addr, len);
    }
    e.map(HEAP_PAGE, HEAP_PAGE_SIZE);
    for i in (HEAP_START..HEAP_PAGE + HEAP_PAGE_SIZE).step_by(4) {
        e.mem.set_u32(i, PATTERN);
    }
    e.mem.set_u32(HEAP_PAGE, HEAP_START);
    e.mem.set_u32(HEAP_PAGE + 4, 0);
    e.register(ALLOCATE, |e, a| {
        let n = e.mem.u32(HEAP_PAGE + 4) + 1;
        e.mem.set_u32(HEAP_PAGE + 4, n);
        if n == e.mem.u32(HEAP_PAGE + 8) {
            return ret(0);
        }
        let block = e.mem.u32(HEAP_PAGE);
        e.mem.set_u32(HEAP_PAGE, block + a[1].div_ceil(8) * 8);
        ret(block)
    });
    e.register(DEALLOCATE, |e, a| {
        e.mem.set_u32(a[1], FREED);
        ret(0)
    });
    // The C locale's `tolower` on the whole word it is handed, as the exe's does: `A` to `Z` get
    // 0x20 added, anything else (a sign-extended high byte, EOF) comes back unchanged.
    e.register(TOLOWER, |_, a| {
        ret(if a[0].wrapping_sub(0x41) <= 0x19 {
            a[0] + 0x20
        } else {
            a[0]
        })
    });
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        ret(a[0])
    });
    e.register(FIND_TEXTURE_PATH_OFFSET, |e, a| {
        let text = e.mem.cstr(a[0]);
        ret(text
            .iter()
            .rposition(|c| *c == b'\\')
            .map_or(0, |i| i as u32 + 1))
    });
    e.register(SPIN_LOCK_ENTER, |e, a| {
        e.mem.set_u32(a[0], 0x1234);
        let count = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, count + 1);
        ret(0)
    });
    e.register(VECTOR_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], a[1] ^ a[2] ^ a[3]);
        ret(0)
    });
    e.register(FILE_ENTRY_OF_TEXTURE, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(SLOT_FN + 4, |e, a| {
        let n = e.mem.u32(a[0] + 0x20);
        e.mem.set_u32(a[0] + 0x20, n + 1);
        ret(0)
    });
    e.register(SLOT_FN + 0x94, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register(SLOT_FN + 0x98, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(SLOT_FN + 0x9c, |_, a| ret(a[0] + 0x10));
    e.mem
        .set_u32(MAX_TEXTURES_TO_PURGE, [10, 1, 2, 0, 3, 10][seed as usize]);
    e.mem.set_u32(ADD_CRIT, 0);
    e.mem.set_u32(ADD_CRIT + 4, (seed % 2) * 2);
    e.mem.set_u8(PARTIALLY_PURGED, 1 + seed as u8);
}

/// The world's palette.
struct World {
    textures: Vec<u32>,
    items: Vec<u32>,
    maps: u32,
    entry_map: u32,
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e, seed);
    let vtable = patterned(e, 0x100);
    for slot in SLOTS {
        e.mem.set_u32(vtable + slot, SLOT_FN + slot);
    }
    let block = e.mem.alloc(4 + MAP_COUNT * MAP_SIZE);
    e.mem.set_u32(block, MAP_COUNT);
    let maps = block + 4;
    let entry_map = e.mem.alloc(ENTRY_COUNT + 4);
    let mut textures = Vec::new();
    let mut items = Vec::new();
    for (i, (name, width, height, file_entry, class)) in TEXTURES.iter().enumerate() {
        let i = i as u32;
        let texture = patterned(e, TEXTURE_SIZE);
        let name_at = string(e, name);
        e.mem.set_u32(texture, vtable);
        e.mem.set_u32(texture + 4, 1 + (i + seed) % 3);
        e.mem.set_u32(texture + 0x10, name_at);
        e.mem.set_u32(texture + 0x14, *width);
        e.mem.set_u32(texture + 0x18, *height);
        let answer = if seed % 2 == 0 { 0x900 + i * 0x10 } else { 0 };
        e.mem.set_u32(texture + 0x1c, answer);
        e.mem.set_u32(texture + 0x20, 0);
        textures.push(texture);
        if !present(seed, i) {
            items.push(0);
            continue;
        }
        let map = maps + class * MAP_SIZE;
        let bucket = map + hash(key_of(name)) * 4;
        let item = patterned(e, 0x10);
        e.mem.set_u32(item, texture);
        e.mem.set_u32(item + 4, *file_entry);
        e.mem.set_u32(item + 8, e.mem.u32(bucket));
        e.mem.set_u16(item + 0xc, *class as u16);
        e.mem
            .set_u16(item + 0xe, (name.len() - key_of(name).len()) as u16);
        e.mem.set_u32(bucket, item);
        let count = e.mem.u32(map + MAP_COUNT_FIELD);
        e.mem.set_u32(map + MAP_COUNT_FIELD, count + 1);
        if *file_entry != 0 {
            let at = entry_map + (file_entry >> 4) % ENTRY_BUCKETS * 4;
            let node = patterned(e, 8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, e.mem.u32(at));
            e.mem.set_u32(at, node);
            let count = e.mem.u32(entry_map + ENTRY_COUNT);
            e.mem.set_u32(entry_map + ENTRY_COUNT, count + 1);
        }
        items.push(item);
    }
    e.mem.set_u32(TEX_MAP_ARRAY, maps);
    e.mem
        .set_u32(ENTRY_MAP, if seed == NO_PALETTE { 0 } else { entry_map });
    World {
        textures,
        items,
        maps,
        entry_map,
    }
}

/// A `NiPointer` holding nothing, a texture of the world or a texture of its own.
fn holder(e: &mut Engine, w: &World, which: u32) -> u32 {
    let out = patterned(e, 4);
    let held = match which {
        0 => 0,
        1 => w.textures[0],
        _ => {
            let own = patterned(e, TEXTURE_SIZE);
            e.mem.set_u32(own, e.mem.u32(w.textures[0]));
            e.mem.set_u32(own + 4, 1);
            e.mem.set_u32(own + 0x20, 0);
            own
        }
    };
    e.mem.set_u32(out, held);
    out
}

#[test]
fn the_world_has_chains_shared_keys_and_shared_entry_buckets() {
    let mut e = Engine::new();
    let w = world(&mut e, 0);
    assert_eq!(hash("aa.dds"), hash("b@.dds"), "two keys share a bucket");
    let bucket = w.maps + hash("aa.dds") * 4;
    assert_eq!(e.mem.u32(e.mem.u32(bucket) + 8), w.items[0]);
    assert_eq!((0x100 >> 4) % ENTRY_BUCKETS, (0x108 >> 4) % ENTRY_BUCKETS);
    assert_eq!((0x3f10 >> 4) % ENTRY_BUCKETS, (0x80 >> 4) % ENTRY_BUCKETS);
    assert_eq!(e.mem.u32(w.entry_map + ENTRY_COUNT), 6);
}

/// Key pairs; the last ones have high bytes (Latin-1 names), which the exe hands `tolower`
/// sign-extended and the C locale does not fold.
const KEY_PAIRS: &[(&[u8], &[u8])] = &[
    (b"", b"wall.dds"),
    (b"Wall.DDS", b"wall.dds"),
    (b"wall.dds", b"wall.ddx"),
    (b"wall.dds", b"wallxdds"),
    (b"a.bc", b"a.bc"),
    (b"a.bcde", b"a.bcdf"),
    (b"wa", b"wall.dds"),
    (b"wall", b"wa"),
    (b"wbll", b"wall"),
    (b"CAF\xc9.DDS", b"caf\xc9.dds"),
    (b"caf\xc9.dds", b"caf\xe9.dds"),
    (b"\xff\x80x", b"\xff\x80X"),
];

#[test]
fn keys_match() {
    Diff::new(entry!(0x00a6_14d0, texture_palette::keys_match(u32, u32) -> bool))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(|e, case| {
            stand_ins(e, 0);
            let (a, b) = KEY_PAIRS[case.word(0) as usize];
            vec![bytes(e, a), bytes(e, b)]
        })
        .run()
        .assert_same();
}

#[test]
fn key_to_hash_index() {
    // The last keys have high bytes: the hash adds the whole sign-extended word `tolower` answers
    // for them (0xff is EOF to it), so a zero-extended character files them in another bucket.
    const KEYS: &[&[u8]] = &[
        b"",
        b"aa.dds",
        b"B@",
        b"wall.ddsx",
        b"w.a",
        b"a.b.cde",
        b"ZZtop.tga",
        b"caf\xc9.dds",
        b"\xff\x80Xa",
    ];
    Diff::new(entry!(0x00a6_1530, texture_palette::key_to_hash_index(u32) -> u32))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case| {
            stand_ins(e, 0);
            vec![bytes(e, KEYS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn tex_map_new() {
    Diff::new(entry!(0x00a6_1590, texture_palette::tex_map_new(Ptr) -> Ptr))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e, 0);
            vec![patterned(e, MAP_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_map_clear() {
    Diff::new(entry!(
        0x00a6_15c0,
        texture_palette::entry_map_clear(Ptr<_>)
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.entry_map]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_map_add() {
    // File entries: a new bucket, one with a chain; allocation numbers that fail: none, the first.
    Diff::new(entry!(
        0x00a6_1610,
        texture_palette::entry_map_add(Ptr<_>, u32, u32)
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0x100, 0x4440, 0xffff_fff0]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(HEAP_PAGE + 8, case.word(2));
        vec![w.entry_map, case.word(1), patterned(e, 0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_map_remove() {
    // The tail of a chain (0x100), its head (0x108), a lone entry, an entry not there, and one
    // whose bucket is someone else's.
    Diff::new(entry!(
        0x00a6_1670,
        texture_palette::entry_map_remove(Ptr<_>, u32) -> u32
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0x100, 0x108, 0x5550, 0x80, 0x3f10, 0x104, 0x9990]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.entry_map, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn iterator_begin() {
    // Which classes are emptied first: none, the top ones, all.
    Diff::new(entry!(
        0x00a6_16e0,
        texture_palette::iterator_begin(Ptr<_>) -> bool
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[7, 6, 4, 0])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        for class in case.word(1)..MAP_COUNT {
            e.mem
                .set_u32(w.maps + class * MAP_SIZE + MAP_COUNT_FIELD, 0);
        }
        vec![patterned(e, 0xc)]
    })
    .run()
    .assert_same();
}

#[test]
fn size_class() {
    const SIDES: &[u32] = &[
        0,
        0x7f,
        0x80,
        0xff,
        0x100,
        0x1ff,
        0x200,
        0x3ff,
        0x400,
        0x8000_0000,
    ];
    Diff::new(entry!(0x00a6_1750, texture_palette::size_class(u32) -> u32))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(SIDES), Input::Of(SIDES)])
        .setup(|e, case| {
            let w = world(e, 0);
            let texture = w.textures[0];
            e.mem.set_u32(texture + 0x14, case.word(0));
            e.mem.set_u32(texture + 0x18, case.word(1));
            vec![texture]
        })
        .run()
        .assert_same();
}

#[test]
fn find_or_add() {
    // A texture whose item is there (also behind another in its bucket), one whose key another
    // class holds, and the stranger; the new item's allocation failing writes through 0.
    Diff::new(entry!(
        0x00a6_17c0,
        texture_palette::find_or_add(Ptr<_>, u32) -> u32
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(TEXTURE_INDEXES),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.mem.set_u32(HEAP_PAGE + 8, case.word(3));
        let map = w.maps + case.word(2) * MAP_SIZE;
        vec![map, w.textures[case.word(1) as usize]]
    })
    .expect_stops(|case| {
        let (seed, i, class) = (case.word(0), case.word(1), case.word(2));
        let filed = present(seed, i) && TEXTURES[i as usize].4 == class;
        // The twin keys: "aa.dds" in class 0 is found for "AA.dds" too.
        let twin = class == 0 && i == 4 && present(seed, 0);
        case.word(3) == 1 && !filed && !twin
    })
    .run()
    .assert_same();
}

#[test]
fn bucket_find() {
    // Keys in their own bucket, a twin's, another bucket; the holder empty, holding the found
    // texture, or holding its own last reference.
    Diff::new(entry!(
        0x00a6_1920,
        texture_palette::bucket_find(Ptr<_>, u32, u32, u32) -> bool
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1, 2, 7]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let name = key_of(TEXTURES[case.word(1) as usize].0);
        let key = string(e, &name.to_ascii_uppercase());
        let bucket = hash(name) + case.word(2);
        let out = holder(e, &w, case.word(3));
        vec![w.maps, bucket, key, out]
    })
    .run()
    .assert_same();
}

/// A destructor stand-in that replaces the item's texture and moves the iterator to another item,
/// as a texture's destructor changing the palette could.
fn moving_delete(e: &mut Engine, a: &[u32]) -> Ret {
    let iterator = e.mem.u32(HEAP_PAGE + 0xc);
    let item = e.mem.u32(iterator);
    e.mem.set_u32(item, e.mem.u32(HEAP_PAGE + 0x10));
    e.mem.set_u32(iterator, e.mem.u32(HEAP_PAGE + 0x14));
    let n = e.mem.u32(a[0] + 0x20);
    e.mem.set_u32(a[0] + 0x20, n + 1);
    ret(0)
}

#[test]
fn iterator_next() {
    // The iterator on: an item with a next, the last of its bucket with later buckets filled, the
    // last of the map, nothing; the holder as in `bucket_find`, with a destructor that moves the
    // item's texture on some seeds.
    Diff::new(entry!(
        0x00a6_19b0,
        texture_palette::iterator_next(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let seed = case.word(0);
        let w = world(e, 0);
        let map = w.maps;
        let first = e.mem.u32(map + hash("aa.dds") * 4);
        let iterator = patterned(e, 0xc);
        let (item, index) = match case.word(1) {
            0 => (first, hash("aa.dds")),
            1 => (e.mem.u32(first + 8), hash("aa.dds")),
            2 => (w.items[0], MAP_BUCKETS - 1),
            _ => (0, 5),
        };
        if case.word(1) == 1 && seed % 2 == 1 {
            // A later bucket filled: the walk stops there.
            let filler = patterned(e, 0x10);
            e.mem.set_u32(filler, w.textures[2]);
            e.mem.set_u32(filler + 8, 0);
            e.mem.set_u32(map + (MAP_BUCKETS - 2) * 4, filler);
        }
        e.mem.set_u32(iterator, item);
        e.mem.set_u32(iterator + 4, index);
        e.mem.set_u32(iterator + 8, seed);
        let out = holder(e, &w, case.word(2));
        if seed >= 3 {
            e.mem.set_u32(HEAP_PAGE + 0xc, iterator);
            e.mem.set_u32(HEAP_PAGE + 0x10, w.textures[seed as usize]);
            // The item the iterator is moved to: its next is the first item of class 0.
            let moved = patterned(e, 0x10);
            e.mem.set_u32(moved + 8, first);
            e.mem.set_u32(HEAP_PAGE + 0x14, moved);
            e.register(SLOT_FN + 4, moving_delete);
        }
        vec![map, iterator, out]
    })
    .run()
    .assert_same();
}

#[test]
fn create() {
    // The allocation that fails: none, the entry map's, the maps' block.
    Diff::new(entry!(0x00a6_1ad0, texture_palette::create()))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x77])])
        .setup(|e, case| {
            stand_ins(e, 0);
            e.mem.set_u32(HEAP_PAGE + 8, case.word(0));
            e.mem.set_u32(TEX_MAP_ARRAY, PATTERN);
            e.mem.set_u32(ENTRY_MAP, PATTERN);
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn get_texture_by_path() {
    Diff::new(entry!(
        0x00a6_1b90,
        texture_palette::get_texture_by_path(u32, u32) -> bool
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(TEXTURE_INDEXES),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let path = string(e, &format!("data\\{}", TEXTURES[case.word(1) as usize].0));
        let out = holder(e, &w, case.word(2));
        vec![path, out]
    })
    .run()
    .assert_same();
}

#[test]
fn set_texture() {
    // Textures with an item (with and without a file entry) and without; the file entry given or
    // 0 (then `00c5d560`'s, which odd seeds answer 0).
    Diff::new(entry!(0x00a6_1c50, texture_palette::set_texture(u32, u32)))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(TEXTURE_INDEXES),
            Input::Of(&[0, 0x4440]),
        ])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            vec![w.textures[case.word(1) as usize], case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn purge_unused_textures() {
    // Each seed: its textures' counts, its purge limit (0 to 10) and its lock count; then with
    // classes emptied.
    Diff::new(entry!(
        0x00a6_1cd0,
        texture_palette::purge_unused_textures()
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[7, 3, 0])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        for class in case.word(1)..MAP_COUNT {
            e.mem
                .set_u32(w.maps + class * MAP_SIZE + MAP_COUNT_FIELD, 0);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn purge_removes_textures_on_the_seeds() {
    // The purge's removal branch and its limit run: seed 0 removes several, seed 3 (limit 0) one.
    for (seed, removed) in [(0u32, true), (3, true)] {
        let mut e = Engine::new();
        let w = world(&mut e, seed);
        let before = e.mem.u32(w.entry_map + ENTRY_COUNT);
        texture_palette::purge_unused_textures(&mut e);
        let deleted: u32 = w.textures.iter().map(|t| e.mem.u32(t + 0x20)).sum();
        assert_eq!(deleted > 0, removed, "seed {seed}");
        assert!(e.mem.u32(w.entry_map + ENTRY_COUNT) < before, "seed {seed}");
    }
}

#[test]
fn get_item_for() {
    Diff::new(entry!(0x00a6_1e60, texture_palette::get_item_for(u32) -> u32))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(SEEDS), Input::Of(TEXTURE_INDEXES)])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            vec![w.textures[case.word(1) as usize]]
        })
        .run()
        .assert_same();
}

#[test]
fn tex_map_clear() {
    Diff::new(entry!(0x00a6_1ec0, texture_palette::tex_map_clear(Ptr<_>)))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 2, 6])])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            vec![w.maps + case.word(1) * MAP_SIZE]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_texture() {
    Diff::new(entry!(0x00a6_1f30, texture_palette::remove_texture(u32) -> bool))
        .family(&render::RENDER)
        .goes_by_address(NATIVE_STAND_INS)
        .inputs(&[Input::Of(SEEDS), Input::Of(TEXTURE_INDEXES)])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            vec![w.textures[case.word(1) as usize]]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_texture_by_path() {
    Diff::new(entry!(
        0x00a6_1fb0,
        texture_palette::remove_texture_by_path(u32) -> bool
    ))
    .family(&render::RENDER)
    .goes_by_address(NATIVE_STAND_INS)
    .inputs(&[Input::Of(SEEDS), Input::Of(TEXTURE_INDEXES)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![string(e, TEXTURES[case.word(1) as usize].0)]
    })
    .run()
    .assert_same();
}
