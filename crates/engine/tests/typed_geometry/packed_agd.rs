//! `BSPackedAdditionalGeometryData` and its data blocks (`00a7f560` to `00a7f780`) against their
//! translations.
//!
//! The world: objects, blocks and streams filled with `0x6b6b6b6b`, the renderer's global pointing
//! at an object whose slots 0x12c to 0x138 stand in (answering a word from a seed), and the class
//! name's global set. What stands in: the renderer's slots, `NiAdditionalGeometryData`'s members
//! (answers from a seed; the constructor its mark over the vtable word), the allocates (patterned
//! blocks, none on seed 3), the binary stream's read and write (doing their work, answering a count
//! from the seed), the viewer strings, `SetSize` and `SetAt`.

use super::{geometry, ret};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::layout::{PackedAdditionalGeometryData, PackedDataBlock};
use engine_typed::geometry::packed_agd;
use engine_typed::shader::layout::NiTArray;

const RENDERER: u32 = 0x011f_4748;
const CLASS_NAME: u32 = 0x011f_4aac;
const GLOBALS_PAGE: u32 = 0x011f_4000;
const SLOT_FN: u32 = 0x00ff_6000;
const SLOTS: [u32; 4] = [0x12c, 0x130, 0x134, 0x138];
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const AGD_IS_EQUAL: u32 = 0x00a7_27f0;
const AGD_SAVE_BINARY: u32 = 0x00a7_3370;
const AGD_LOAD_BINARY: u32 = 0x00a7_3160;
const AGD_GET_VIEWER_STRINGS: u32 = 0x00a7_3e40;
const AGD_CONSTRUCT: u32 = 0x00a7_34c0;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const READ: u32 = 0x00ff_7100;
const WRITE: u32 = 0x00ff_7110;
const SEED_WORD: u32 = 0x0305_0000;
const DATA_SIZE: u32 = 0x34;
const BLOCK_SIZE: u32 = 0x10;

const SEEDS: &[u32] = &[0, 1, 2, 3];
const ANSWERS: &[u32] = &[0, 1, 0x100, 0x101];

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, 0x6b6b_6b6b);
    }
    at
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn slot_answer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(0x0e00_0000 + e.mem.u32(SEED_WORD) * 0x10 + a.len() as u32)
}

/// The seed's word, the globals and the renderer.
fn world(e: &mut Engine, seed: u32) {
    e.map(SEED_WORD, 0x1000);
    e.mem.set_u32(SEED_WORD, seed);
    e.map(GLOBALS_PAGE, 0x1000);
    let vtable = patterned(e, 0x140);
    for slot in SLOTS {
        e.mem.set_u32(vtable + slot, SLOT_FN + slot);
        e.register(SLOT_FN + slot, slot_answer);
    }
    let renderer = patterned(e, 0x10);
    e.mem.set_u32(renderer, vtable);
    e.mem.set_u32(RENDERER, renderer);
    let class = patterned(e, 8);
    e.mem.set_u32(CLASS_NAME, class);
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        if e.mem.u32(SEED_WORD) == 3 {
            ret(0)
        } else {
            ret(patterned(e, a[1]))
        }
    });
    e.register(OPERATOR_NEW, |e, a| {
        if e.mem.u32(SEED_WORD) == 3 {
            ret(0)
        } else {
            ret(patterned(e, a[0]))
        }
    });
}

/// A data block: owning its data or not (`own`, any non-zero byte), on the BS heap or not.
fn block(e: &mut Engine, own: u32, bs_heap: u32, seed: u32) -> u32 {
    let block = patterned(e, BLOCK_SIZE);
    e.mem.set_u32(block + 4, 0x40 + seed);
    e.mem.set_u32(block + 8, 0x0f00_0000 + seed * 0x100);
    e.mem.set_u8(block + 0xc, own as u8);
    e.mem.set_u8(block + 0xd, bs_heap as u8);
    block
}

/// An object with a declaration index and a stride from `seed`.
fn object(e: &mut Engine, seed: u32) -> u32 {
    let this = patterned(e, DATA_SIZE);
    e.mem.set_u32(this + 0x2c, 3 + seed);
    e.mem.set_u32(this + 0x30, 0x20 + 4 * seed);
    this
}

#[test]
fn packed_allocate_buffer() {
    Diff::new(entry!(
        0x00a7_f560,
        packed_agd::allocate_buffer(Ptr<PackedDataBlock>, u32) -> u32
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 0x80, 0x1234_5678])])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![block(e, 1, 0, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The protect, unprotect and free's inputs: seed, buffer (none or one), own byte, BS heap byte.
const GUARD_INPUTS: &[Input] = &[
    Input::Of(SEEDS),
    Input::Of(&[0, 0x0a00_0010]),
    Input::Of(&[0, 1, 0x80]),
    Input::Of(&[0, 1, 2]),
];

#[test]
fn packed_protect_buffer() {
    Diff::new(entry!(
        0x00a7_f570,
        packed_agd::protect_buffer(Ptr<PackedDataBlock>, u32, u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(GUARD_INPUTS)
    .setup(|e, case| {
        world(e, case.word(0));
        let block = block(e, case.word(2), case.word(3), case.word(0));
        vec![block, case.word(1), 0x90 + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_unprotect_buffer() {
    Diff::new(entry!(
        0x00a7_f5b0,
        packed_agd::unprotect_buffer(Ptr<PackedDataBlock>, u32, u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(GUARD_INPUTS)
    .setup(|e, case| {
        world(e, case.word(0));
        let block = block(e, case.word(2), case.word(3), case.word(0));
        vec![block, case.word(1), 0x90 + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_free_buffer() {
    Diff::new(entry!(
        0x00a7_f5f0,
        packed_agd::free_buffer(Ptr<PackedDataBlock>, u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(GUARD_INPUTS)
    .setup(|e, case| {
        world(e, case.word(0));
        let block = block(e, case.word(2), case.word(3), case.word(0));
        vec![block, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_is_equal() {
    // Differences: none, the declaration index, the stride, both.
    Diff::new(entry!(
        0x00a7_f620,
        packed_agd::is_equal(
            Ptr<PackedAdditionalGeometryData>,
            Ptr<PackedAdditionalGeometryData>,
        ) -> bool
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(ANSWERS), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e, case.word(0));
        e.register(AGD_IS_EQUAL, |e, _| ret(e.mem.u32(SEED_WORD)));
        let this = object(e, 1);
        let other = object(e, 1);
        if case.word(1) & 1 != 0 {
            e.mem.set_u32(other + 0x2c, 9);
        }
        if case.word(1) & 2 != 0 {
            e.mem.set_u32(other + 0x30, 0x40);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_create_agd_data_block() {
    Diff::new(entry!(
        0x00a7_f650,
        packed_agd::create_agd_data_block() -> Ptr<PackedDataBlock>
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_create_object() {
    Diff::new(entry!(
        0x00a7_f740,
        packed_agd::create_object() -> Ptr<PackedAdditionalGeometryData>
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        e.register(AGD_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], AGD_CONSTRUCT);
            e.mem.set_u32(a[0] + 0x2c, 0x2c2c);
            ret(a[0])
        });
        vec![]
    })
    .run()
    .assert_same();
}

/// A stream whose read fills each word from the seed and whose write copies it out; both answer
/// a count from the seed.
fn stream(e: &mut Engine) -> u32 {
    let stream = patterned(e, 0x260);
    for (field, offset) in [(0x24c, 0x100), (0x250, 0x200)] {
        let binary = patterned(e, 0x10);
        e.mem.set_u32(binary + 4, offset);
        e.mem.set_u32(binary + 8, READ);
        e.mem.set_u32(binary + 0xc, WRITE);
        e.mem.set_u32(stream + field, binary);
    }
    e.register(READ, |e, a| {
        let seed = e.mem.u32(SEED_WORD);
        e.mem.set_u32(a[1], 0x0d00_0000 + a[1] % 0x100 + seed);
        ret(a[2] + seed)
    });
    e.register(WRITE, |e, a| {
        let copy = e.mem.alloc(4);
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(copy, word);
        ret(a[2] + 2 * e.mem.u32(SEED_WORD))
    });
    stream
}

#[test]
fn packed_save_binary() {
    Diff::new(entry!(
        0x00a7_f680,
        packed_agd::save_binary(Ptr<PackedAdditionalGeometryData>, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        e.register(AGD_SAVE_BINARY, nothing);
        let stream = stream(e);
        vec![object(e, case.word(0)), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_load_binary() {
    Diff::new(entry!(
        0x00a7_f6e0,
        packed_agd::load_binary(Ptr<PackedAdditionalGeometryData>, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        e.register(AGD_LOAD_BINARY, nothing);
        let stream = stream(e);
        vec![object(e, case.word(0)), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_get_viewer_strings() {
    // The array: room for both strings, full, room for one.
    Diff::new(entry!(
        0x00a7_f780,
        packed_agd::get_viewer_strings(Ptr<PackedAdditionalGeometryData>, Ptr<NiTArray>)
    ))
    .family(&geometry::GEOMETRY)
    .goes_by_address(&[0x0096_ae90])
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e, case.word(0));
        e.register(AGD_GET_VIEWER_STRINGS, nothing);
        e.register(VIEWER_STRING_NAME, |_, a| ret(a[0] + 1));
        e.register(VIEWER_STRING_UNSIGNED, |_, a| ret(a[0] ^ a[1]));
        e.register(STRING_ARRAY_SET_SIZE, |e, a| {
            let base = patterned(e, 4 * a[1]);
            let old = e.mem.u32(a[0] + 4);
            let size = u32::from(e.mem.u16(a[0] + 0xa));
            for i in 0..size.min(a[1]) {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(base + 4 * i, word);
            }
            e.mem.set_u32(a[0] + 4, base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(STRING_ARRAY_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let (size, max): (u32, u32) = match case.word(1) {
            0 => (1, 16),
            1 => (2, 2),
            _ => (3, 4),
        };
        let strings = patterned(e, 0x10);
        let base = patterned(e, 4 * max);
        e.mem.set_u32(strings + 4, base);
        e.mem.set_u16(strings + 8, max as u16);
        e.mem.set_u16(strings + 0xa, size as u16);
        e.mem.set_u16(strings + 0xe, 1 + case.word(0) as u16);
        vec![object(e, case.word(0)), strings]
    })
    .run()
    .assert_same();
}
