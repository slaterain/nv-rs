//! Differential tests of the compact B-spline float interpolator
//! (`engine_typed::animation::bspline_comp_float`) against its translations: the deleting
//! destructor, the equality, `Update`, the factory, the clone, the binary load and save and the
//! viewer strings, each at its exe address.
//!
//! The world: the class's vtable, default scalar and RTTI record in the exe's data pages, and a
//! stand-in for each callee the translation reaches by address (the allocator and sized delete,
//! the `NiBSplineInterpolator` destructor body, the `NiBSplineFloatInterpolator` constructor,
//! member copy, `LoadBinary`, `IsEqual`, `SaveBinary` and `GetViewerStrings`, the compacted curve
//! value, `NiGetViewerString` and the viewer-string array's grow and store). Every comparison runs
//! under both x87 control words: `Update` normalizes its time through the x87.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::bspline_comp_float;

const DEFAULT_SCALAR: u32 = 0x0109_9b24;
const RTTI: u32 = 0x011f_401c;
const ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const DESTRUCTOR_BODY: u32 = 0x00a5_7f80;
const CONSTRUCTOR: u32 = 0x00a5_09f0;
const COPY_MEMBERS: u32 = 0x00a5_0aa0;
const LOAD_BINARY: u32 = 0x00a5_0cd0;
const IS_EQUAL: u32 = 0x00a5_0b30;
const SAVE_BINARY: u32 = 0x00a5_0c70;
const GET_VIEWER_STRINGS: u32 = 0x00a5_0d30;
const GET_COMPACTED: u32 = 0x00a5_26b0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const COMP_OFFSET: u32 = 0x24;
const COMP_HALF_RANGE: u32 = 0x28;

/// The exe's data pages and the stand-ins every test shares.
fn world(e: &mut Engine) {
    e.map(0x0109_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(DEFAULT_SCALAR, 0x3f80_0000);
    e.mem.set_u32(RTTI, 0x5151_0001);
    for addr in [
        DESTRUCTOR_BODY,
        CONSTRUCTOR,
        COPY_MEMBERS,
        LOAD_BINARY,
        IS_EQUAL,
        SAVE_BINARY,
        GET_VIEWER_STRINGS,
        SIZED_DELETE,
        STRINGS_GROW,
        STRINGS_SET_AT,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_GET_VIEWER_STRING, |_, _| 0x7777_0001u32.into_ret());
}

#[test]
fn bspline_comp_float_scalar_deleting_destructor() {
    // The flags: only bit 0 asks for the delete.
    Diff::new(entry!(
        0x00a5_06f0,
        bspline_comp_float::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x2c);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_is_equal() {
    // The base answer; which scalar differs (none, the first, the second, both, as NaNs); the
    // shared scalar word.
    Diff::new(entry!(
        0x00a5_14e0,
        bspline_comp_float::is_equal(Ptr, Ptr) -> bool
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 0x3f80_0000, 0x7f80_0001, 0x8000_0000]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(IS_EQUAL, move |_, _| answer.into_ret());
        let value = case.word(2);
        let mut ours = [value, value];
        let mut theirs = ours;
        match case.word(1) {
            1 => theirs[0] ^= 1,
            2 => theirs[1] ^= 1,
            3 => theirs = [0x7fc0_0000, 0x7f80_0001],
            4 => ours = [0x7f80_0001, 0xffc0_1234],
            _ => {}
        }
        let this = e.mem.alloc(0x2c);
        let other = e.mem.alloc(0x2c);
        e.mem.set_u32(this + COMP_OFFSET, ours[0]);
        e.mem.set_u32(this + COMP_HALF_RANGE, ours[1]);
        e.mem.set_u32(other + COMP_OFFSET, theirs[0]);
        e.mem.set_u32(other + COMP_HALF_RANGE, theirs[1]);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_update() {
    // The time; whether the last time equals it; the handle; the start and end times; the two
    // scalars; the float value (a NaN too, which the copy out quiets).
    Diff::new(entry!(
        0x00a5_1530,
        bspline_comp_float::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .inputs(&[
        Input::F32,
        Input::Flag,
        Input::Of(&[0, 1, 0xffff]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::Of(&[0x3fc0_0000, 0x7f80_0001, 0xffc0_1234]),
    ])
    .max_cases(600)
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        e.register(GET_COMPACTED, |e, a| {
            e.mem.set_f32(a[2], 6.5);
            Ret::default()
        });
        let time = case.f32(0);
        let this = e.mem.alloc(0x2c);
        let value = e.mem.alloc(4);
        e.mem.set_u32(
            this + 8,
            if case.word(1) == 1 {
                time.to_bits()
            } else {
                0x1234_5678
            },
        );
        e.mem.set_u32(this + 0xc, case.f32(3).to_bits());
        e.mem.set_u32(this + 0x10, case.f32(4).to_bits());
        e.mem.set_u32(this + 0x14, 0x4000);
        e.mem.set_u32(this + 0x18, 0x5000);
        e.mem.set_u32(this + 0x1c, case.word(7));
        e.mem.set_u32(this + 0x20, case.word(2));
        e.mem.set_u32(this + COMP_OFFSET, case.f32(5).to_bits());
        e.mem.set_u32(this + COMP_HALF_RANGE, case.f32(6).to_bits());
        vec![this, time.to_bits(), 0x1234, value]
    })
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_create_clone() {
    // Whether the allocation succeeds; the two scalars; the cloning process.
    Diff::new(entry!(
        0x00a5_15c0,
        bspline_comp_float::create_clone(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[
        Input::Flag,
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 0 {
            e.register(ALLOCATE, |_, _| Ret::default());
        }
        // A null clone is still written through.
        e.map(0, 0x1000);
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + COMP_OFFSET, case.f32(1).to_bits());
        e.mem.set_u32(this + COMP_HALF_RANGE, case.f32(2).to_bits());
        vec![this, case.word(3)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_create_object() {
    // Whether the allocation succeeds; the default scalar (a NaN too, read through the x87).
    Diff::new(entry!(
        0x00a5_1620,
        bspline_comp_float::create_object() -> Ptr
    ))
    .inputs(&[Input::Flag, Input::F32])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(DEFAULT_SCALAR, case.f32(1).to_bits());
        if case.word(0) == 0 {
            e.register(ALLOCATE, |_, _| Ret::default());
        }
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_load_binary() {
    // The reader's byte count (wrapping) and the read's answer.
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a5_1660,
        bspline_comp_float::load_binary(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        let reader = e.mem.alloc(0x10);
        e.mem.set_u32(reader + 4, case.word(0));
        e.mem.set_u32(reader + 8, READ);
        let stream = e.mem.alloc(0x250);
        e.mem.set_u32(stream + 0x24c, reader);
        let this = e.mem.alloc(0x2c);
        for i in 0..11u32 {
            e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
        }
        let answer = case.word(1);
        e.register_double(READ, move |e, a| {
            assert_eq!((a[0], a[1], a[2], a[4]), (reader, this + COMP_OFFSET, 8, 1));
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
fn bspline_comp_float_save_binary() {
    // The writer's byte count (wrapping) and the write's answer.
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(
        0x00a5_16a0,
        bspline_comp_float::save_binary(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer + 4, case.word(0));
        e.mem.set_u32(writer + 0xc, WRITE);
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x250, writer);
        let this = e.mem.alloc(0x2c);
        for i in 0..11u32 {
            e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
        }
        let answer = case.word(1);
        e.register_double(WRITE, move |e, a| {
            assert_eq!((a[0], a[1], a[2], a[4]), (writer, this + COMP_OFFSET, 8, 1));
            assert_eq!(e.mem.u32(a[3]), 4);
            answer.into_ret()
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn bspline_comp_float_get_viewer_strings() {
    // The array's capacity, size and growth step: room left, then full.
    Diff::new(entry!(
        0x00a5_16e0,
        bspline_comp_float::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        world(e);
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
