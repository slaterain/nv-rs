//! The differential tests of the blend bool interpolator's remaining methods
//! (`engine_typed::animation::bool_blend`) against their translation: the constructor, the
//! interpolator type test, the factory, equality, the destructor, the clone, and the binary and
//! viewer-string methods.
//!
//! The world: the exe's constants the class reads (the vtable, the RTTI record, the unset bool and
//! the member name), and doubles of the base-class methods, the allocator, the stream's file
//! functions and the viewer-string array, which the class calls by address. The clone calls the
//! factory of its own file, which the family does not hold yet, so that call goes by address here
//! (`goes_by_address`) and the translation's plain call is left out of the comparison
//! (`translation_calls_plainly`).
//!
//! The class moves floats only through the x87 (a quieting copy of the constructor's threshold),
//! so every comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bool_blend;

/// The class's vtable, RTTI record, unset bool byte and the member name `"m_bBoolValue"`, which
/// the class reads.
const VTABLE: u32 = 0x0109_a67c;
const RTTI: u32 = 0x011f_407c;
const INVALID_BOOL: u32 = 0x0109_a914;
const NAME_BOOL_VALUE: u32 = 0x0109_a1bc;
/// A scratch word the doubles answer from (and the read and write functions' count), inside a
/// mapped page.
const SCRATCH: u32 = 0x0300_0000;
/// The stream's input and output words: the file pointer, its position and its read and write
/// functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const FILE_POSITION: u32 = 4;
const FILE_READ: u32 = 8;
const FILE_WRITE: u32 = 0xc;
/// The bool value byte (+0x30).
const BOOL_VALUE: u32 = 0x30;
/// The read and write functions of the stream's file doubles.
const READ: u32 = 0x00ff_3000;
const WRITE: u32 = 0x00ff_3100;

/// The exe's constants, and the scratch page the doubles read.
fn world(e: &mut Engine) {
    for page in [0x0109_a000, 0x011f_4000, SCRATCH] {
        e.map(page, 0x1000);
    }
    e.mem.set_u8(INVALID_BOOL, 2);
    e.mem.set_u32(VTABLE, 0x0109_a000);
    e.mem.set_u32(RTTI, 0x0109_a100);
    e.mem.set_u32(NAME_BOOL_VALUE, 0x0109_a200);
}

#[test]
fn bool_blend_construct() {
    // The manager-controlled flag; the weight threshold; the array size.
    Diff::new(entry!(
        0x00a5_6560,
        bool_blend::construct(Ptr, u32, f32, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::F32,
        Input::Of(&[0, 1, 4]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_70b0, |_, a| a[0].into_ret());
        let this = e.mem.alloc(0x34);
        vec![this, case.word(0), case.f32(1).to_bits(), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_blend_interpolator_is_correct_type() {
    // The object (not read); the interpolator's answer.
    Diff::new(entry!(
        0x00a5_65a0,
        bool_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 0x1234]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let supported = 0x00ff_3200;
        e.register(supported, |e, _| e.mem.u32(SCRATCH).into_ret());
        e.mem.set_u32(SCRATCH, case.word(1));
        let vtable = e.mem.alloc(0xa8);
        e.mem.set_u32(vtable + 0xa4, supported);
        let interpolator = e.mem.alloc(8);
        e.mem.set_u32(interpolator, vtable);
        vec![case.word(0), interpolator]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_blend_create_object() {
    // Whether the allocator gives a block.
    Diff::new(entry!(0x00a5_65c0, bool_blend::create_object() -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SCRATCH, case.word(0));
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    e.mem.alloc(a[0])
                } else {
                    0
                }
                .into_ret()
            });
            e.register(0x00a3_6890, |_, a| a[0].into_ret());
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn bool_blend_is_equal() {
    // The base's answer; the two bool value bytes.
    Diff::new(entry!(0x00a5_65f0, bool_blend::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SCRATCH, case.word(0));
            e.register(0x00a3_6fd0, |e, _| e.mem.u32(SCRATCH).into_ret());
            let this = e.mem.alloc(0x34);
            let other = e.mem.alloc(0x34);
            e.mem.set_u8(this + BOOL_VALUE, case.word(1) as u8);
            e.mem.set_u8(other + BOOL_VALUE, case.word(2) as u8);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_blend_scalar_deleting_destructor() {
    // The flags: bit 0 asks for the delete.
    Diff::new(entry!(
        0x00a5_6630,
        bool_blend::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00a3_7170, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn bool_blend_create_clone() {
    // The source's bool value byte; the cloning process.
    Diff::new(entry!(0x00a5_6650, bool_blend::create_clone(Ptr, Ptr) -> Ptr))
        .goes_by_address(&[0x00a5_65c0])
        .translation_calls_plainly(&[0x00a5_65c0])
        .inputs(&[Input::Of(&[0, 1, 2, 0xff]), Input::Of(&[0, 0x99])])
        .setup(|e, case| {
            world(e);
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x00a3_6890, |_, a| a[0].into_ret());
            e.register(0x00a3_7510, |_, _| Ret::default());
            let this = e.mem.alloc(0x34);
            e.mem.set_u8(this + BOOL_VALUE, case.word(0) as u8);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_blend_load_binary() {
    // The input's position and the bytes read; the value byte the read function writes is fixed.
    Diff::new(entry!(0x00a5_68e0, bool_blend::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 5, 0xffff_ffff]),
            Input::Of(&[0, 1, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_7980, |_, _| Ret::default());
            e.register(READ, |e, a| {
                e.mem.set_u8(a[1], 9);
                e.mem.u32(SCRATCH).into_ret()
            });
            e.mem.set_u32(SCRATCH, case.word(1));
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + FILE_POSITION, case.word(0));
            e.mem.set_u32(input + FILE_READ, READ);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + STREAM_INPUT, input);
            let this = e.mem.alloc(0x34);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_blend_save_binary() {
    // The bool value byte; the output's position and the bytes written.
    Diff::new(entry!(0x00a5_6920, bool_blend::save_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 0xff]),
            Input::Of(&[0, 1, 0xffff_ffff]),
            Input::Of(&[0, 1, 4]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_7ec0, |_, _| Ret::default());
            e.register(WRITE, |e, _| e.mem.u32(SCRATCH).into_ret());
            e.mem.set_u32(SCRATCH, case.word(2));
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + FILE_POSITION, case.word(1));
            e.mem.set_u32(output + FILE_WRITE, WRITE);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + STREAM_OUTPUT, output);
            let this = e.mem.alloc(0x34);
            e.mem.set_u8(this + BOOL_VALUE, case.word(0) as u8);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_blend_get_viewer_strings() {
    // The bool value byte; whether the strings array is full (the grow path).
    Diff::new(entry!(
        0x00a5_6960,
        bool_blend::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_8080, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| a[0].into_ret());
        e.register(0x00a7_d410, |_, a| a[1].into_ret());
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |_, _| Ret::default());
        let strings = e.mem.alloc(0x20);
        e.mem
            .set_u16(strings + 8, if case.word(1) != 0 { 1 } else { 8 });
        e.mem.set_u16(strings + 0xa, 1);
        e.mem.set_u16(strings + 0xe, 2);
        let this = e.mem.alloc(0x34);
        e.mem.set_u8(this + BOOL_VALUE, case.word(0) as u8);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
