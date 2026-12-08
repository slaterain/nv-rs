//! Differential tests of `NiBSplineCompTransformInterpolator`
//! (`engine_typed::animation::bspline_comp_transform`): every converted function against its
//! translation at the same exe address: the equality, the deleting destructor, the factory and
//! clone, the binary load and save and the viewer strings.
//!
//! The world: the class's vtable and default scalar, its RTTI record, and a stand-in for each
//! callee the translation reaches by address (the transform interpolator's methods, the
//! interpolator destructor body, the allocator and sized delete, the stream's reader and writer,
//! `NiGetViewerString` and the viewer-string array). Every callee is in the animation family but
//! no family is named: the stand-ins run on both sides, so each function's own words and memory
//! writes are what compares.
//!
//! Every comparison runs under both x87 control words (the animation family is `Threads::Both`):
//! these functions do no float arithmetic, only x87 copies and compares, which are exact under
//! both.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bspline_comp_transform;

/// The class's vtable and the float its six compact scalars start as.
const VTABLE: u32 = 0x0109_991c;
const SCALAR_DEFAULT: u32 = 0x0109_9908;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_4004;
const CLASS_NAME: u32 = 0x5151_0001;
/// The callees the translations reach by address.
const TRANSFORM_IS_EQUAL: u32 = 0x00a5_01b0;
const B_SPLINE_DESTRUCTOR: u32 = 0x00a5_7f80;
const TRANSFORM_CONSTRUCTOR: u32 = 0x00a4_fff0;
const TRANSFORM_COPY_MEMBERS: u32 = 0x00a4_fec0;
const TRANSFORM_LOAD_BINARY: u32 = 0x00a5_0470;
const TRANSFORM_SAVE_BINARY: u32 = 0x00a5_03e0;
const TRANSFORM_GET_VIEWER_STRINGS: u32 = 0x00a5_0500;
const ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data these read: the vtable's page (with the default scalar) and the RTTI record.
fn world(e: &mut Engine) {
    e.map(0x0109_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(VTABLE, 0x0109_99ff);
    e.mem.set_u32(SCALAR_DEFAULT, 0x3f80_0001);
    e.mem.set_u32(RTTI, CLASS_NAME);
}

#[test]
fn is_equal_compares_the_base_and_the_six_scalars() {
    // The base's answer; the scalar that differs (6: none).
    Diff::new(entry!(
        0x00a5_0e00,
        bspline_comp_transform::is_equal(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[TRANSFORM_IS_EQUAL])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        world(e);
        let base = case.word(0);
        e.register_double(TRANSFORM_IS_EQUAL, move |_, _| ret(base));
        let this = e.mem.alloc(0x60);
        let other = e.mem.alloc(0x60);
        for i in 0..6u32 {
            let value = (i as f32 + 0.5).to_bits();
            e.mem.set_u32(this + 0x48 + 4 * i, value);
            e.mem.set_u32(other + 0x48 + 4 * i, value);
        }
        let differ = case.word(1);
        if differ < 6 {
            let at = other + 0x48 + 4 * differ;
            let word = e.mem.u32(at) ^ 0x8000_0000;
            e.mem.set_u32(at, word);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructor_deletes_only_on_bit_0() {
    // The flags: only bit 0 asks for the delete.
    Diff::new(entry!(
        0x00a5_0e50,
        bspline_comp_transform::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[B_SPLINE_DESTRUCTOR])
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(B_SPLINE_DESTRUCTOR, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(SIZED_DELETE, |e, a| {
            assert_eq!(a[1], 0x60);
            e.mem.set_u32(a[0], 0xdead_0000);
            Ret::default()
        });
        let this = e.mem.alloc(0x60);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_clone_constructs_copies_and_keeps_the_scalars() {
    // The allocation succeeds or not; the cloning word.
    Diff::new(entry!(
        0x00a5_0e70,
        bspline_comp_transform::create_clone(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[TRANSFORM_CONSTRUCTOR, TRANSFORM_COPY_MEMBERS])
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        world(e);
        // A failed allocation writes through the null clone, as the exe does.
        e.map(0, 0x1000);
        let success = case.word(0) != 0;
        e.register_double(ALLOCATE, move |e, a| {
            assert_eq!(a[0], 0x60);
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(TRANSFORM_CONSTRUCTOR, |e, a| {
            for i in 0..0x18u32 {
                e.mem.set_u32(a[0] + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        e.register(TRANSFORM_COPY_MEMBERS, |e, a| {
            for i in 0..6u32 {
                e.mem.set_u32(a[1] + 0x48 + 4 * i, 0xdead_0000 + i);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x60);
        for i in 0..6u32 {
            e.mem
                .set_u32(this + 0x48 + 4 * i, (i as f32 + 0.25).to_bits());
        }
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_constructs_an_interpolator() {
    // The allocation succeeds or not.
    Diff::new(entry!(
        0x00a5_0f00,
        bspline_comp_transform::create_object() -> Ptr
    ))
    .goes_by_address(&[TRANSFORM_CONSTRUCTOR])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let success = case.word(0) != 0;
        e.register_double(ALLOCATE, move |e, a| {
            assert_eq!(a[0], 0x60);
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(TRANSFORM_CONSTRUCTOR, |e, a| {
            for i in 0..0x18u32 {
                e.mem.set_u32(a[0] + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_six_scalars_at_once() {
    // The reader's byte count (wrapping); the read's answer.
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a5_1140,
        bspline_comp_transform::load_binary(Ptr, Ptr)
    ))
    .goes_by_address(&[TRANSFORM_LOAD_BINARY])
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(TRANSFORM_LOAD_BINARY, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        let reader = e.mem.alloc(0x10);
        e.mem.set_u32(reader + 4, case.word(0));
        e.mem.set_u32(reader + 8, READ);
        let stream = e.mem.alloc(0x250);
        e.mem.set_u32(stream + 0x24c, reader);
        let this = e.mem.alloc(0x60);
        let answer = case.word(1);
        e.register_double(READ, move |e, a| {
            assert_eq!((a[0], a[2], a[4]), (reader, 0x18, 1));
            assert_eq!(e.mem.u32(a[3]), 4);
            e.mem.set_u32(a[1], 0x7777_0000 ^ answer);
            ret(answer)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_six_scalars_at_once() {
    // The writer's byte count (wrapping); the write's answer.
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(
        0x00a5_1180,
        bspline_comp_transform::save_binary(Ptr, Ptr)
    ))
    .goes_by_address(&[TRANSFORM_SAVE_BINARY])
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(TRANSFORM_SAVE_BINARY, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer + 4, case.word(0));
        e.mem.set_u32(writer + 0xc, WRITE);
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x250, writer);
        let this = e.mem.alloc(0x60);
        for i in 0..6u32 {
            e.mem.set_u32(this + 0x48 + 4 * i, 0x5555_0000 + i);
        }
        let answer = case.word(1);
        e.register_double(WRITE, move |e, a| {
            assert_eq!((a[0], a[1], a[2], a[4]), (writer, this + 0x48, 0x18, 1));
            assert_eq!(e.mem.u32(a[3]), 4);
            ret(answer)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn viewer_strings_add_the_class_name() {
    // The array's capacity (+8), size (+0xa) and step (+0xe): full (grows) or not.
    Diff::new(entry!(
        0x00a5_11c0,
        bspline_comp_transform::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[TRANSFORM_GET_VIEWER_STRINGS])
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(TRANSFORM_GET_VIEWER_STRINGS, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(NI_GET_VIEWER_STRING, |_, a| {
            assert_eq!(a[0], CLASS_NAME);
            ret(0x51)
        });
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            assert_eq!(e.mem.u32(a[2]), 0x51);
            Ret::default()
        });
        let this = e.mem.alloc(0x60);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
