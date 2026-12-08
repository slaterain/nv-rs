//! `BSDismemberSkinInstance`'s members (`00a6c670` to `00a6cac0`) against their translations.
//!
//! The world: instances, streams and arrays filled with `0x6b6b6b6b`, partitions with distinct bytes
//! and words from a seed. What stands in: `NiSkinInstance`'s members (answers from a seed; the
//! member copy writes its mark into the clone), `operator new`, the memory manager's and the `cdecl`
//! allocates (patterned blocks), the `NiObject` constructor (its mark over the vtable word), the
//! cloning process's lookup (finds keys by seed and parity, writing its result word), the binary
//! stream's read and write (doing their work, answering their byte count), the viewer strings,
//! `SetSize` (growing and moving the array), `SetAt` (storing and counting) and the bounded format
//! (writing a word into the buffer).

use super::{geometry, ret};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::dismember;
use engine_typed::geometry::layout::DismemberSkinInstance;
use engine_typed::shader::layout::NiTArray;
use std::sync::atomic::{AtomicU32, Ordering};

const SKIN_LINK_OBJECT: u32 = 0x00a8_6380;
const SKIN_REGISTER_STREAMABLES: u32 = 0x00a8_6460;
const SKIN_IS_EQUAL: u32 = 0x00a8_64d0;
const SKIN_COPY_MEMBERS: u32 = 0x00a8_6660;
const SKIN_LOAD_BINARY: u32 = 0x00a8_6340;
const SKIN_SAVE_BINARY: u32 = 0x00a8_67a0;
const SKIN_GET_VIEWER_STRINGS: u32 = 0x00a8_6920;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const ALLOCATE: u32 = 0x00aa_1070;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const FORMAT_BOUNDED: u32 = 0x0040_6d00;
/// The class name's global and the page it is on.
const CLASS_NAME: u32 = 0x011f_49d8;
const GLOBALS_PAGE: u32 = 0x011f_4000;
/// The stand-in read and write functions of the binary stream.
const READ: u32 = 0x00ff_7000;
const WRITE: u32 = 0x00ff_7010;
/// The stream's fields: input, output, the no-swap byte.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_NO_SWAP: u32 = 0x1e4;
const STREAM_SIZE: u32 = 0x260;
const SIZE: u32 = 0x40;
/// A page of the test's own: the seed's answers.
const SEED_WORD: u32 = 0x0304_0000;
/// How many times the loops' callees ran, over a test.
static LOOKUPS: AtomicU32 = AtomicU32::new(0);
static FORMATS: AtomicU32 = AtomicU32::new(0);

const SEEDS: &[u32] = &[0, 1, 2, 3];
const COUNTS: &[u32] = &[0, 1, 3];
/// Base answers: false, true, a high word with low byte 0, one with low byte 1.
const ANSWERS: &[u32] = &[0, 1, 0x100, 0x101];

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n.max(4));
    for i in (0..n.max(4)).step_by(4) {
        e.mem.set_u32(at + i, 0x6b6b_6b6b);
    }
    at
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The seed in a word stand-ins read.
fn seed_word(e: &mut Engine, seed: u32) {
    e.map(SEED_WORD, 0x1000);
    e.mem.set_u32(SEED_WORD, seed);
}

/// `count` partitions with bytes and words from `seed`.
fn partitions(e: &mut Engine, count: u32, seed: u32) -> u32 {
    let array = patterned(e, count * 4);
    for i in 0..count {
        let enabled = u8::from((i + seed) % 2 == 0) * (seed as u8 + 1);
        let change = u8::from((i + seed) % 3 == 0) * 0x40;
        e.mem.set_u8(array + 4 * i, enabled);
        e.mem.set_u8(array + 4 * i + 1, change);
        e.mem
            .set_u16(array + 4 * i + 2, 0x1200 + (seed * 0x31 + i * 0x17) as u16);
    }
    array
}

/// An instance of `count` partitions, visible byte and other fields from `seed`.
fn instance(e: &mut Engine, count: u32, seed: u32) -> u32 {
    let this = patterned(e, SIZE);
    e.mem.set_u32(this + 0x34, count);
    let array = partitions(e, count, seed);
    e.mem.set_u32(this + 0x38, array);
    e.mem.set_u8(this + 0x3c, 0x10 + seed as u8);
    this
}

/// The allocates: a patterned block of the size asked (`thiscall` or `cdecl`).
fn allocators(e: &mut Engine) {
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| ret(patterned(e, a[1])));
    e.register(ALLOCATE, |e, a| ret(patterned(e, a[0])));
}

/// A stream whose input reads `count` as the partition count, then partitions from `seed`, and
/// whose output takes what it is given; its no-swap byte `no_swap`.
fn stream(e: &mut Engine, count: u32, no_swap: u8) -> u32 {
    let stream = patterned(e, STREAM_SIZE);
    for (field, function) in [(STREAM_INPUT, READ), (STREAM_OUTPUT, WRITE)] {
        let binary = patterned(e, 0x10);
        e.mem.set_u32(binary + 4, 0x100 * count + 0x10);
        e.mem.set_u32(binary + 8, READ);
        e.mem.set_u32(binary + 0xc, function);
        e.mem.set_u32(stream + field, binary);
    }
    e.mem.set_u8(stream + STREAM_NO_SWAP, no_swap);
    e.mem.set_u32(SEED_WORD + 4, count);
    e.register(READ, |e, a| {
        let seed = e.mem.u32(SEED_WORD);
        if a[4] == 1 {
            let count = e.mem.u32(SEED_WORD + 4);
            e.mem.set_u32(a[1], count);
        } else {
            let source = partitions(e, a[2] / 4, seed);
            for i in (0..a[2]).step_by(4) {
                let word = e.mem.u32(source + i);
                e.mem.set_u32(a[1] + i, word);
            }
        }
        ret(a[2] + seed)
    });
    // The write leaves what it saw where the comparison of memory finds it.
    e.register(WRITE, |e, a| {
        let copy = e.mem.alloc(a[2].max(4));
        for i in (0..a[2]).step_by(4) {
            let word = e.mem.u32(a[1] + i);
            e.mem.set_u32(copy + i, word);
        }
        ret(a[2] + 2 * e.mem.u32(SEED_WORD))
    });
    stream
}

#[test]
fn dismember_link_object() {
    Diff::new(entry!(0x00a6_c670, dismember::link_object(Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            e.register(SKIN_LINK_OBJECT, nothing);
            vec![patterned(e, SIZE), 0x5000 + case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn dismember_register_streamables() {
    Diff::new(entry!(
        0x00a6_c680,
        dismember::register_streamables(Ptr<DismemberSkinInstance>, Ptr) -> bool
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(ANSWERS)])
    .setup(|e, case| {
        seed_word(e, case.word(0));
        e.register(SKIN_REGISTER_STREAMABLES, |e, _| ret(e.mem.u32(SEED_WORD)));
        vec![patterned(e, SIZE), patterned(e, STREAM_SIZE)]
    })
    .run()
    .assert_same();
}

#[test]
fn dismember_is_equal() {
    // Differences: none, the other's count one more, the enabled byte, the change byte, the word;
    // at the first or the last partition.
    Diff::new(entry!(
        0x00a6_c6a0,
        dismember::is_equal(Ptr<DismemberSkinInstance>, Ptr<DismemberSkinInstance>) -> bool
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[
        Input::Of(&[0, 1, 0x100]),
        Input::Of(COUNTS),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        seed_word(e, case.word(0));
        e.register(SKIN_IS_EQUAL, |e, _| ret(e.mem.u32(SEED_WORD)));
        let count = case.word(1);
        let this = instance(e, count, 1);
        let other = instance(e, count, 1);
        let at = if case.word(3) == 1 {
            count.saturating_sub(1)
        } else {
            0
        };
        let item = e.mem.u32(other + 0x38) + 4 * at;
        match case.word(2) {
            1 => e.mem.set_u32(other + 0x34, count + 1),
            2 if count > 0 => e.mem.set_u8(item, 0x77),
            3 if count > 0 => e.mem.set_u8(item + 1, 0x78),
            4 if count > 0 => e.mem.set_u16(item + 2, 0x7979),
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn dismember_copy_members() {
    Diff::new(entry!(
        0x00a6_c720,
        dismember::copy_members(Ptr<DismemberSkinInstance>, Ptr<DismemberSkinInstance>, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(COUNTS), Input::Of(SEEDS)])
    .setup(|e, case| {
        allocators(e);
        e.register(SKIN_COPY_MEMBERS, |e, a| {
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let this = instance(e, case.word(0), case.word(1));
        let clone = patterned(e, SIZE);
        vec![this, clone, 0x7000 + case.word(1)]
    })
    .run()
    .assert_same();
}

/// The clone's world: the lookup finds a key when its parity is the seed's, writing a word of its
/// own; `operator new` answers a block unless the seed is 3.
fn clone_world(e: &mut Engine, seed: u32) {
    seed_word(e, seed);
    allocators(e);
    e.register(SKIN_COPY_MEMBERS, nothing);
    e.register(OBJECT_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], 0x00a5_d3a0);
        Ret::default()
    });
    e.register(OPERATOR_NEW, |e, a| {
        if e.mem.u32(SEED_WORD) == 3 {
            ret(0)
        } else {
            ret(patterned(e, a[0]))
        }
    });
    e.register(CLONE_MAP_LOOKUP, |e, a| {
        LOOKUPS.fetch_add(1, Ordering::Relaxed);
        let seed = e.mem.u32(SEED_WORD);
        if (a[1] >> 4) % 2 == seed % 2 {
            e.mem.set_u32(a[2], a[1] ^ 0x00c1_0000);
            ret(0x101)
        } else {
            ret(0x100)
        }
    });
}

#[test]
fn dismember_create_clone() {
    LOOKUPS.store(0, Ordering::Relaxed);
    Diff::new(entry!(
        0x00a6_c7c0,
        dismember::create_clone(Ptr<DismemberSkinInstance>, Ptr) -> Ptr<DismemberSkinInstance>
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS), Input::Of(COUNTS)])
    // No block: the member copy writes through a null clone, on both sides.
    .expect_stops(|case| case.word(0) == 3)
    .setup(|e, case| {
        let seed = case.word(0);
        clone_world(e, seed);
        let bones = case.word(1);
        let this = instance(e, bones, seed);
        let skin_data = patterned(e, 0x48);
        e.mem.set_u32(skin_data + 0x44, bones);
        e.mem.set_u32(this + 8, skin_data);
        e.mem.set_u32(this + 0x10, 0x0900_0010 + seed * 0x10);
        let array = patterned(e, bones * 4);
        for i in 0..bones {
            e.mem
                .set_u32(array + 4 * i, 0x0a00_0000 + 0x10 * i + seed * 0x100);
        }
        e.mem.set_u32(this + 0x14, array);
        let cloning = patterned(e, 8);
        e.mem.set_u32(cloning, 0x0b00_0000 + seed);
        vec![this, cloning]
    })
    .run()
    .assert_same();
    assert!(LOOKUPS.load(Ordering::Relaxed) > 0);
}

#[test]
fn dismember_create_object() {
    Diff::new(entry!(
        0x00a6_c8a0,
        dismember::create_object() -> Ptr<DismemberSkinInstance>
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        clone_world(e, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn dismember_load_binary() {
    Diff::new(entry!(
        0x00a6_c900,
        dismember::load_binary(Ptr<DismemberSkinInstance>, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(COUNTS), Input::Of(SEEDS)])
    .setup(|e, case| {
        seed_word(e, case.word(1));
        allocators(e);
        e.register(SKIN_LOAD_BINARY, nothing);
        let stream = stream(e, case.word(0), 1);
        vec![patterned(e, SIZE), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn dismember_save_binary() {
    Diff::new(entry!(
        0x00a6_c9c0,
        dismember::save_binary(Ptr<DismemberSkinInstance>, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(COUNTS), Input::Of(&[0, 1, 2]), Input::Of(SEEDS)])
    .setup(|e, case| {
        seed_word(e, case.word(2));
        e.register(SKIN_SAVE_BINARY, nothing);
        let stream = stream(e, case.word(0), case.word(1) as u8);
        vec![instance(e, case.word(0), case.word(2)), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn dismember_get_viewer_strings() {
    FORMATS.store(0, Ordering::Relaxed);
    // The array's size and capacity: room for all, full from the start, room for one.
    Diff::new(entry!(
        0x00a6_cac0,
        dismember::get_viewer_strings(Ptr<DismemberSkinInstance>, Ptr<NiTArray>)
    ))
    .family(&geometry::GEOMETRY)
    .goes_by_address(&[0x0096_ae90])
    .inputs(&[Input::Of(COUNTS), Input::Of(SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let seed = case.word(1);
        seed_word(e, seed);
        e.map(GLOBALS_PAGE, 0x1000);
        let class = patterned(e, 8);
        e.mem.set_u32(CLASS_NAME, class);
        e.register(SKIN_GET_VIEWER_STRINGS, nothing);
        e.register(VIEWER_STRING_UNSIGNED, |_, a| ret(a[0] ^ a[1]));
        e.register(VIEWER_STRING_BOOL, |_, a| ret(a[0] + a[1]));
        // The copy answers the buffer's word: 0 for some partitions, so null strings are stored.
        e.register(VIEWER_STRING_NAME, |e, a| ret(e.mem.u32(a[0])));
        e.register(FORMAT_BOUNDED, |e, a| {
            FORMATS.fetch_add(1, Ordering::Relaxed);
            let seed = e.mem.u32(SEED_WORD);
            let word = if (a[3] + seed) % 2 == 0 {
                0
            } else {
                0x0c00_0000 + a[3] * 0x10 + a[4]
            };
            e.mem.set_u32(a[0], word);
            ret(0x20)
        });
        // SetSize grows the array, copying the elements, and with odd seeds also moves the size
        // past the slot asked for, so the inlined SetAt finds an element already there.
        e.register(STRING_ARRAY_SET_SIZE, |e, a| {
            let seed = e.mem.u32(SEED_WORD);
            let base = patterned(e, 4 * a[1]);
            let old = e.mem.u32(a[0] + 4);
            let size = u32::from(e.mem.u16(a[0] + 0xa));
            for i in 0..size.min(a[1]) {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(base + 4 * i, word);
            }
            for i in size..a[1] {
                e.mem.set_u32(
                    base + 4 * i,
                    if (i + seed) % 2 == 0 {
                        0
                    } else {
                        0x0d00_0000 + i
                    },
                );
            }
            e.mem.set_u32(a[0] + 4, base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            if seed % 2 == 1 {
                e.mem.set_u16(a[0] + 0xa, (size + 2).min(a[1]) as u16);
            }
            Ret::default()
        });
        e.register(STRING_ARRAY_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], value);
            let size = e.mem.u16(a[0] + 0xa).max(a[1] as u16 + 1);
            e.mem.set_u16(a[0] + 0xa, size);
            let used = e.mem.u16(a[0] + 0xc) + 1;
            e.mem.set_u16(a[0] + 0xc, used);
            Ret::default()
        });
        let strings = patterned(e, 0x10);
        let (size, max): (u32, u32) = match case.word(2) {
            0 => (1, 16),
            1 => (2, 2),
            _ => (3, 4),
        };
        let base = patterned(e, 4 * max);
        e.mem.set_u32(strings + 4, base);
        e.mem.set_u16(strings + 8, max as u16);
        e.mem.set_u16(strings + 0xa, size as u16);
        e.mem.set_u16(strings + 0xc, size as u16);
        e.mem.set_u16(strings + 0xe, 1 + seed as u16);
        vec![instance(e, case.word(0), seed), strings]
    })
    .run()
    .assert_same();
    assert!(FORMATS.load(Ordering::Relaxed) > 0);
}
