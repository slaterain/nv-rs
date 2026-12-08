//! `Ni2DBuffer`'s members (`00a88a50`, `00a8f0a0` to `00a8f380`) against their translations.
//!
//! The world of a seed: a buffer filled with `0x6b6b6b6b` whose renderer data is none, one with a
//! count of 1 (its release deletes it) or one with more references; a destination buffer with or
//! without data; the renderer or none; RTTI chains that reach `NiDepthStencilBuffer`'s or end.
//! What stands in: `NiObject`'s constructor and destructor (each writes its own mark over the vtable
//! word, so the derived vtable's store shows its order), its `IsEqual` and `GetViewerStrings`, the
//! allocation (a patterned block, or 0), the sized delete, `NiPointer`'s assignment (it stores), the
//! viewer-string calls, the reference count imports and the virtual slots (answers from a seed).

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::render::{self, buffer_2d};

const RENDERER: u32 = 0x011f_4748;
const RTTI: u32 = 0x011f_5d00;
const DEPTH_STENCIL_BUFFER_RTTI: u32 = 0x011f_603c;

const NI_OBJECT_NEW: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NEW_OBJECT: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The stand-in slots, at `SLOT_FN + slot`; each answers the word at `ANSWERS + slot` of the page.
const SLOT_FN: u32 = 0x00ff_7000;
const SLOTS: [u32; 5] = [4, 8, 0x114, 0x118, 0x154];
const PAGE: u32 = 0x0311_0000;
const ANSWERS: u32 = PAGE;
/// What the allocation hands out (0 on a seed that fails it).
const NEW_BLOCK: u32 = PAGE + 0x800;
const PATTERN: u32 = 0x6b6b_6b6b;
const BUFFER_SIZE: u32 = 0x14;

const SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5];
/// Byte answers: 0, 1, a word whose low byte is 0, one whose low byte is 2.
const BYTE_ANSWERS: [u32; 6] = [0, 1, 0x100, 0x302, 1, 0x7f00];

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, PATTERN);
    }
    at
}

fn marks<const MARK: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], MARK);
    ret(a[0])
}

fn slot_answer<const S: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS + S))
}

/// The stand-ins and a vtable of them.
fn stand_ins(e: &mut Engine, seed: u32) -> u32 {
    for (addr, len) in [(0x011f_4000, 0x1000), (0x011f_5000, 0x2000)] {
        e.map(addr, len);
    }
    e.map(PAGE, 0x1000);
    for i in (0..0x1000).step_by(4) {
        e.mem.set_u32(PAGE + i, PATTERN);
    }
    e.mem.set_u32(RTTI, 0x5151_0000 + seed);
    for slot in SLOTS {
        e.mem
            .set_u32(ANSWERS + slot, BYTE_ANSWERS[seed as usize] ^ (slot << 8));
    }
    e.register(SLOT_FN + 4, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xdead);
        ret(0)
    });
    e.register(SLOT_FN + 8, slot_answer::<8>);
    e.register(SLOT_FN + 0x114, slot_answer::<0x114>);
    e.register(SLOT_FN + 0x118, slot_answer::<0x118>);
    e.register(SLOT_FN + 0x154, slot_answer::<0x154>);
    e.register(NI_OBJECT_NEW, marks::<0x00a5_d3a0>);
    e.register(NI_OBJECT_DESTRUCT, marks::<0x00a5_d3d0>);
    e.register(NI_OBJECT_IS_EQUAL, |_, a| ret(a[1] & 0x101));
    e.register(NI_OBJECT_VIEWER_STRINGS, |e, a| {
        e.mem.set_u32(a[1] + 0x10, a[0]);
        ret(0)
    });
    e.register(NI_GET_VIEWER_STRING, |_, a| ret(a[0] ^ 0x7777_0000));
    e.register(STRINGS_GROW, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        ret(0)
    });
    e.register(STRINGS_SET_AT, |e, a| {
        let text = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 0x14, text ^ a[1]);
        ret(0)
    });
    e.register(NEW_OBJECT, |e, _| ret(e.mem.u32(PAGE + 0x400)));
    e.register(SIZED_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(0)
    });
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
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
    let vtable = patterned(e, 0x200);
    for slot in SLOTS {
        e.mem.set_u32(vtable + slot, SLOT_FN + slot);
    }
    vtable
}

/// Renderer data: none (0), with one reference (1) or three (2).
fn data(e: &mut Engine, vtable: u32, which: u32) -> u32 {
    if which == 0 {
        return 0;
    }
    let data = patterned(e, 0x10);
    e.mem.set_u32(data, vtable);
    e.mem.set_u32(data + 4, if which == 1 { 1 } else { 3 });
    data
}

fn buffer(e: &mut Engine, vtable: u32, data_word: u32) -> u32 {
    let buffer = patterned(e, BUFFER_SIZE);
    e.mem.set_u32(buffer, vtable);
    e.mem.set_u32(buffer + 0x10, data_word);
    buffer
}

#[test]
fn is_equal() {
    Diff::new(entry!(
        0x00a8_8a50,
        buffer_2d::is_equal(Ptr<_>, Ptr) -> bool
    ))
    .family(&render::RENDER)
    .inputs(&[Input::Of(&[0x1000, 0x2001, 0x2100, 0x2101])])
    .setup(|e, case| {
        let vtable = stand_ins(e, 0);
        vec![buffer(e, vtable, 0), case.word(0)]
    })
    .run()
    .assert_same();
}

/// The copies' cases: this buffer's data, the renderer, the destination's data.
fn copy_case(e: &mut Engine, case: &engine_core::typed::diff::Case) -> Vec<u32> {
    let vtable = stand_ins(e, case.word(0));
    let renderer = if case.word(2) == 1 {
        patterned(e, 8)
    } else {
        0
    };
    if renderer != 0 {
        e.mem.set_u32(renderer, vtable);
    }
    e.mem.set_u32(RENDERER, renderer);
    let this = buffer(e, vtable, case.word(1) * 0x4444);
    let destination = buffer(e, vtable, case.word(3) * 0x5555);
    vec![this, destination, 7, 8 + case.word(0), 9]
}

#[test]
fn fast_copy() {
    Diff::new(entry!(
        0x00a8_f0a0,
        buffer_2d::fast_copy(Ptr<_>, Ptr<_>, u32, u32, u32) -> bool
    ))
    .family(&render::RENDER)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(copy_case)
    .run()
    .assert_same();
}

#[test]
fn copy() {
    Diff::new(entry!(
        0x00a8_f0f0,
        buffer_2d::copy(Ptr<_>, Ptr<_>, u32, u32, u32) -> bool
    ))
    .family(&render::RENDER)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(copy_case)
    .run()
    .assert_same();
}

#[test]
fn set_renderer_data() {
    // The old data and the new: none, one reference, three; the same one.
    Diff::new(entry!(
        0x00a8_f140,
        buffer_2d::set_renderer_data(Ptr<_>, Ptr)
    ))
    .family(&render::RENDER)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let vtable = stand_ins(e, 0);
        let old = data(e, vtable, case.word(0));
        let new = if case.word(1) == 3 {
            old
        } else {
            data(e, vtable, case.word(1))
        };
        vec![buffer(e, vtable, old), new]
    })
    .run()
    .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x00a8_f190, buffer_2d::construct(Ptr<_>) -> Ptr<_>))
        .family(&render::RENDER)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stand_ins(e, 0);
            vec![patterned(e, BUFFER_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn get_rtti() {
    Diff::new(entry!(0x00a8_f1b0, buffer_2d::get_rtti() -> Ptr))
        .family(&render::RENDER)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn destructor() {
    Diff::new(entry!(0x00a8_f1c0, buffer_2d::destructor(Ptr<_>)))
        .family(&render::RENDER)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let vtable = stand_ins(e, 0);
            let data = data(e, vtable, case.word(0));
            vec![buffer(e, vtable, data)]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a8_f330,
        buffer_2d::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&render::RENDER)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(|e, case| {
        let vtable = stand_ins(e, 0);
        let data = data(e, vtable, case.word(0));
        vec![buffer(e, vtable, data), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_renderer_data() {
    // Data already there; RTTI chains: none, ending without the depth/stencil buffer, reaching it
    // first or after a base; the renderer present or not; slot answers from the seed.
    Diff::new(entry!(
        0x00a8_f200,
        buffer_2d::create_renderer_data(Ptr<_>, u32, u32) -> bool
    ))
    .family(&render::RENDER)
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let vtable = stand_ins(e, case.word(0));
        let base = patterned(e, 8);
        e.mem.set_u32(base + 4, 0);
        let derived = patterned(e, 8);
        e.mem.set_u32(derived + 4, base);
        let rtti = match case.word(2) {
            0 => 0,
            1 => derived,
            2 => DEPTH_STENCIL_BUFFER_RTTI,
            _ => {
                e.mem.set_u32(base + 4, DEPTH_STENCIL_BUFFER_RTTI);
                derived
            }
        };
        e.mem.set_u32(ANSWERS + 8, rtti);
        let renderer = if case.word(3) == 1 {
            let r = patterned(e, 8);
            e.mem.set_u32(r, vtable);
            r
        } else {
            0
        };
        e.mem.set_u32(RENDERER, renderer);
        vec![
            buffer(e, vtable, case.word(1) * 0x4444),
            0x11,
            0x22 + case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00a8_f260, buffer_2d::create(u32, u32) -> Ptr<_>))
        .family(&render::RENDER)
        .inputs(&[
            Input::Of(&[640, 0xffff_ffff]),
            Input::Of(&[480, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            stand_ins(e, 0);
            let new = if case.word(2) == 0 { NEW_BLOCK } else { 0 };
            e.mem.set_u32(PAGE + 0x400, new);
            vec![case.word(0), case.word(1)]
        })
        // A failed allocation writes the sides through 0.
        .expect_stops(|case| case.word(2) == 1)
        .run()
        .assert_same();
}

#[test]
fn create_with_data() {
    // Data: none, its word +0xc clear, set; the allocation failing on the last (a write through
    // 0, a stop on both sides).
    Diff::new(entry!(
        0x00a8_f2c0,
        buffer_2d::create_with_data(u32, u32, Ptr) -> Ptr<_>
    ))
    .family(&render::RENDER)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let vtable = stand_ins(e, 0);
        let new = if case.word(1) == 0 { NEW_BLOCK } else { 0 };
        e.mem.set_u32(PAGE + 0x400, new);
        let data = data(e, vtable, case.word(0).min(1));
        if case.word(0) == 1 {
            e.mem.set_u32(data + 0xc, 0);
        }
        vec![32, 16, data]
    })
    .expect_stops(|case| case.word(0) == 2 && case.word(1) == 1)
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings() {
    // (capacity, size): room left, full, past full.
    Diff::new(entry!(0x00a8_f380, buffer_2d::get_viewer_strings(Ptr, Ptr)))
        .family(&render::RENDER)
        // The array store (`0096ae90`) is the process family's; its tests run it.
        .goes_by_address(&[STRINGS_SET_AT])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0x0004_0002, 0x0003_0003, 0x0002_0005]),
        ])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            let strings = patterned(e, 0x20);
            e.mem.set_u16(strings + 8, (case.word(1) >> 16) as u16);
            e.mem.set_u16(strings + 0xa, case.word(1) as u16);
            e.mem.set_u16(strings + 0xe, 5 + case.word(0) as u16);
            vec![patterned(e, 0x40), strings]
        })
        .run()
        .assert_same();
}
