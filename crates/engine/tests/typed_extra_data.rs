//! The differential tests of the extra data family's `AudioMarkerData` (`engine_typed::
//! extra_data::audio_marker`) against its translations.
//!
//! The world: a marker data of 0x34 bytes with its vtable (slots 0x8 and 0xC stand-ins that write a
//! base word and answer a word the case sets), a file whose chunk walk is a list of tags the case
//! scripts, and the chunk word's read. Everything else is the exe's code: translated on one side,
//! native on the other.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::extra_data;

const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
const LOAD_FULL_NAME: u32 = 0x0048_7050;

const CHUNK_MMRK: u32 = 0x4b52_4d4d;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_BNAM: u32 = 0x4d41_4e42;
const CHUNK_MNAM: u32 = 0x4d41_4e4d;
const CHUNK_NNAM: u32 = 0x4d41_4e4e;
const ALL: [u32; 6] = [
    CHUNK_MMRK, CHUNK_FULL, CHUNK_CNAM, CHUNK_BNAM, CHUNK_MNAM, CHUNK_NNAM,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

const VTABLE: u32 = 0x7000_0000;
const SLOT_COPY: u32 = 0x7100_0008;
const SLOT_COMPARE: u32 = 0x7100_000c;
/// The word the base comparison answers.
const BASE_ANSWER: u32 = 0x0300_0000;

#[test]
fn audio_marker_data_load() {
    Diff::new(entry!(
        0x0058_9600,
        extra_data::audio_marker::load(u32, u32) -> bool
    ))
    .family(&extra_data::EXTRA_DATA)
    .local_at(GET_CHUNK_WORD, 1, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
    .setup(|e, case| {
        let chunks: Vec<u32> = match case.word(0) {
            7 => ALL[..3].to_vec(),
            cut if cut < 6 => {
                let mut chunks = ALL.to_vec();
                chunks[cut as usize] = 0x1234;
                chunks
            }
            _ => ALL.to_vec(),
        };
        let position = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let list = std::rc::Rc::new(chunks);
        let at = position.clone();
        let chunks = list.clone();
        e.register_double(GET_TES_CHUNK, move |_, _| {
            ret(chunks.get(at.get()).copied().unwrap_or(0))
        });
        let next = position.clone();
        e.register_double(NEXT_CHUNK, move |_, _| {
            let moved = next.get() + 1;
            next.set(moved);
            ret(u32::from(moved < list.len()))
        });
        e.register_double(GET_CHUNK_WORD, move |e, a| {
            let value = 0x100 + position.get() as u32;
            e.mem.set_u32(a[1], value);
            Ret::default()
        });
        e.register(LOAD_FULL_NAME, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        let file = e.mem.alloc(0x10);
        vec![this, if case.word(1) != 0 { file } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_marker_data_copy() {
    Diff::new(entry!(
        0x0058_9770,
        extra_data::audio_marker::copy(u32, u32)
    ))
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[
        Input::Of(&[0, 0x7f80_0001, 0x3f80_0000, 0xffc0_0001]),
        Input::Of(&[0, 1, 0xff]),
    ])
    .setup(|e, case| {
        let mut slots = vec![0u32; 0x10 / 4];
        slots[0x8 / 4] = SLOT_COPY;
        e.put_vtable(VTABLE, &slots);
        e.register(SLOT_COPY, |e, a| {
            e.mem.set_u32(a[0] + 0x20, a[1] ^ 0x5555);
            Ret::default()
        });
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this, VTABLE);
        e.mem.set_u32(this + 0x24, 0xaaaa_aaaa);
        e.mem.set_u8(this + 0x28, 0xaa);
        e.mem.set_u32(this + 0xc, 0xbbbb_bbbb);
        e.mem.set_u32(this + 0x10, 0xcccc_cccc);
        let other = e.mem.alloc(0x34);
        e.mem.set_u32(other + 0x24, case.word(1));
        e.mem.set_u8(other + 0x28, case.word(1) as u8);
        e.mem.set_u32(other + 0xc, case.word(0));
        e.mem.set_u32(other + 0x10, case.word(0).rotate_left(8));
        vec![this, other]
    })
    .run()
    .assert_same();
}

/// The other marker's fields: controller, use byte, second and third layer bits.
const OTHER: &[(u32, u8, u32, u32)] = &[
    (0x11, 1, 0x3f80_0000, 0x4000_0000),
    (0x12, 1, 0x3f80_0000, 0x4000_0000),
    (0x11, 0, 0x3f80_0000, 0x4000_0000),
    (0x11, 1, 0x3f80_0001, 0x4000_0000),
    (0x11, 1, 0x3f80_0000, 0x7f80_0001),
    (0x11, 1, 0x7f80_0001, 0x7f80_0001),
];

#[test]
fn audio_marker_data_compare() {
    Diff::new(entry!(
        0x0058_97c0,
        extra_data::audio_marker::compare(u32, u32) -> bool
    ))
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, case| {
        let mut slots = vec![0u32; 0x10 / 4];
        slots[0xc / 4] = SLOT_COMPARE;
        e.put_vtable(VTABLE, &slots);
        e.register(SLOT_COMPARE, |e, _| ret(e.mem.u32(BASE_ANSWER)));
        e.map(BASE_ANSWER, 0x1000);
        e.mem.set_u32(BASE_ANSWER, case.word(1));
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this, VTABLE);
        e.mem.set_u32(this + 0x24, 0x11);
        e.mem.set_u8(this + 0x28, 1);
        e.mem.set_u32(this + 0xc, 0x3f80_0000);
        e.mem.set_u32(this + 0x10, 0x4000_0000);
        let other = e.mem.alloc(0x34);
        let (controller, use_controller, second, third) = OTHER[case.word(0) as usize];
        e.mem.set_u32(other + 0x24, controller);
        e.mem.set_u8(other + 0x28, use_controller);
        e.mem.set_u32(other + 0xc, second);
        e.mem.set_u32(other + 0x10, third);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_buoy_marker_data_load() {
    Diff::new(entry!(
        0x0058_9890,
        extra_data::audio_marker::buoy_load(u32, u32) -> bool
    ))
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[CHUNK_MMRK, CHUNK_FULL, 0]), Input::Flag])
    .setup(|e, case| {
        e.register(GET_TES_CHUNK, |e, a| ret(e.mem.u32(a[0])));
        let file = e.mem.alloc(4);
        e.mem.set_u32(file, case.word(0));
        vec![0x10, if case.word(1) != 0 { file } else { 0 }]
    })
    .run()
    .assert_same();
}
