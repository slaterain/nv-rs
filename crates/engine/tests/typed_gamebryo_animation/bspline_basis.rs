//! Differential tests of `NiBSplineBasisData` (`engine_typed::animation::bspline_basis`): the
//! factory, the clone, the equality, the deleting destructor, the binary load and save and the
//! viewer strings, each against its translation at the same exe address.
//!
//! The world: the object's vtable and default parameter (the float at `01012054`), and a stand-in
//! for each callee the translation reaches by address (the allocator and sized delete, the
//! `NiObject` constructor, destructor body, member copy, `LoadBinary`, `IsEqual` and base
//! `SaveBinary`, the stream's reader and writer functions, the parent `GetViewerStrings`,
//! `NiGetViewerString` and the viewer-string array's append). Every comparison runs under both x87
//! control words; nothing here does float arithmetic (the parameter is only moved through the
//! x87), so the two are expected to agree bit for bit.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{bspline_basis, ANIMATION};

/// The vtable, the initial parameter and the `NiObject` pieces the setups share.
fn basis_world(e: &mut Engine) {
    // The vtable and the initial parameter (a float): one page of the exe's data.
    e.map(0x0101_2000, 0x1000);
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.register(0x00a5_d3a0, |_, _| Ret::default());
    e.register(0x00a5_d3d0, |_, _| Ret::default());
    e.register(0x00a5_d450, |_, _| Ret::default());
    e.register(0x00a5_d610, |_, _| Ret::default());
    e.register(0x00a5_d470, |_, _| Ret::default());
    e.register(0x00a8_9af0, |_, _| Ret::default());
    e.register(0x00aa_1460, |_, _| Ret::default());
}

#[test]
fn factory_builds_a_basis_with_its_defaults() {
    // The allocation succeeds or not; the initial parameter from every operand class (its x87
    // move quiets a signalling NaN).
    Diff::new(entry!(0x00a5_2b60, bspline_basis::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::F32])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            basis_world(e);
            e.mem.set_u32(0x0101_2054, case.f32(1).to_bits());
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x28);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a5_d3a0, |e, a| {
                e.mem.set_u32(a[0] + 0x1c, 0xdead_beef);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn a_clone_copies_the_eight_words() {
    // The allocation succeeds or not (a null clone is written through, which stops); the initial
    // parameter; the cloning flag.
    Diff::new(entry!(0x00a5_2b00, bspline_basis::create_clone(Ptr, u32) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 0xffff_ffff])])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .expect_stops(|case| case.word(0) == 0)
        .setup(|e, case| {
            basis_world(e);
            e.mem.set_u32(0x0101_2054, case.f32(1).to_bits());
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            let this = e.mem.alloc(0x28);
            for i in 0..10u32 {
                e.mem.set_u32(this + 4 * i, 0x1000_0000 + i);
            }
            vec![this, case.word(2)]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn is_equal_compares_the_control_point_count() {
    // The base answer; the two control point counts.
    Diff::new(entry!(0x00a5_2bb0, bspline_basis::is_equal(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 0x8000_0000]),
            Input::Of(&[0, 1, 0xffff_ffff]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            basis_world(e);
            let answer = case.word(0);
            e.register_double(0x00a5_d470, move |_, _| answer.into_ret());
            let this = e.mem.alloc(0x28);
            let other = e.mem.alloc(0x28);
            e.mem.set_u32(this + 8, case.word(1));
            e.mem.set_u32(other + 8, case.word(2));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn the_deleting_destructor_deletes_only_on_bit_0() {
    // The flags: only bit 0 asks for the delete.
    Diff::new(entry!(
        0x00a5_2be0,
        bspline_basis::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        basis_world(e);
        let this = e.mem.alloc(0x28);
        e.mem.set_u32(this, 0xdead_beef);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn loading_reads_one_word_through_the_reader() {
    // The reader's byte count (wrapping) and the read's answer.
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(0x00a5_2c10, bspline_basis::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 0x10, 0xffff_fff0]),
            Input::Of(&[0, 4, 0xffff_ffff]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            basis_world(e);
            let reader = e.mem.alloc(0x10);
            e.mem.set_u32(reader + 4, case.word(0));
            e.mem.set_u32(reader + 8, READ);
            let stream = e.mem.alloc(0x250);
            e.mem.set_u32(stream + 0x24c, reader);
            let this = e.mem.alloc(0x28);
            for i in 0..10u32 {
                e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
            }
            let answer = case.word(1);
            e.register_double(READ, move |e, a| {
                assert_eq!((a[0], a[1], a[2], a[4]), (reader, this + 8, 4, 1));
                assert_eq!(e.mem.u32(a[3]), 4);
                e.mem.set_u32(a[1], 0x7777_0000u32.wrapping_add(answer));
                answer.into_ret()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn saving_writes_one_word_through_the_writer() {
    // The writer's byte count (wrapping) and the write's answer.
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(0x00a5_2c50, bspline_basis::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 0x10, 0xffff_fff0]),
            Input::Of(&[0, 4, 0xffff_ffff]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            basis_world(e);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer + 4, case.word(0));
            e.mem.set_u32(writer + 0xc, WRITE);
            let stream = e.mem.alloc(0x254);
            e.mem.set_u32(stream + 0x250, writer);
            let this = e.mem.alloc(0x28);
            for i in 0..10u32 {
                e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
            }
            let answer = case.word(1);
            e.register_double(WRITE, move |e, a| {
                assert_eq!((a[0], a[1], a[2], a[4]), (writer, this + 8, 4, 1));
                assert_eq!(e.mem.u32(a[3]), 4);
                answer.into_ret()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn viewer_strings_append_the_class_name() {
    // The array's capacity, size and growth step: room left, then full.
    const PARENT: u32 = 0x00a5_d6e0;
    const NAME: u32 = 0x00a7_d330;
    const GROW: u32 = 0x0096_ad30;
    const SET_AT: u32 = 0x0096_ae90;
    Diff::new(entry!(
        0x00a5_2c90,
        bspline_basis::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        basis_world(e);
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_403c, 0x5151_0001);
        e.register(PARENT, |_, _| Ret::default());
        e.register(NAME, |_, _| 0x7777_0001u32.into_ret());
        e.register(GROW, |_, _| Ret::default());
        e.register(SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
