//! Differential tests for `NiInterpController` (`interp_controller`): the time extrema reset, the
//! binary load's middle-version flag byte, the viewer strings and the link object.
//!
//! Each test runs the translation and the typed version on the same memory and inputs, under both
//! threads' x87 control words (the family runs on both), and compares the return value, the
//! memory, the calls and the control word.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{interp_controller, ANIMATION};

/// The class's `NiRTTI` record and the `"IsManagerControlled"` label.
const RTTI: u32 = 0x011f_36b4;
const TEXT_IS_MANAGER_CONTROLLED: u32 = 0x0109_6414;
/// `NiStream`'s file version and input stream, and `NiBinaryStream`'s position and read function.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const INPUT_POSITION: u32 = 0x4;
const INPUT_READ: u32 = 0x8;
/// The functions the controller calls by address.
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The input stream's stand-in read function.
const READ: u32 = 0x0300_0000;

#[test]
fn reset_time_extrema_clears_the_key_times_unless_managed() {
    // The flags byte; the low and high key times.
    Diff::new(entry!(
        0x00a2_f8f0,
        interp_controller::reset_time_extrema(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x20, 0x00, 0xdf, 0xff, 0x08]),
        Input::Of(&[0, 0x3f80_0000, 0x8000_0000, 0x7fc0_0001]),
        Input::Of(&[0, 0x4000_0000, 0xff7f_ffff, 0x7f80_0000]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 8, case.word(0) as u8);
        e.mem.set_u32(this + 0x14, case.word(1));
        e.mem.set_u32(this + 0x18, case.word(2));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_flag_byte_of_middle_versions() {
    // The file version; the flags word; the byte read; the read's answer; the position before.
    Diff::new(entry!(
        0x00a2_f910,
        interp_controller::load_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[
            0x0a01_0067,
            0x0a01_0068,
            0x0a01_006c,
            0x0a01_006d,
            0x0a02_0000,
        ]),
        Input::Of(&[0x0101, 0x0000, 0x0120, 0xffff]),
        Input::Flag,
        Input::Of(&[0, 1, 4, 0x7fff_ffff]),
        Input::Of(&[0, 1, 0x1234_5678, 0xffff_ffff]),
    ])
    .max_cases(640)
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        let stream = e.mem.alloc(0x5c4);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + STREAM_FILE_VERSION, case.word(0));
        e.mem.set_u32(stream + STREAM_INPUT, input);
        let byte = case.word(2) as u8;
        let done = case.word(3);
        e.register_double(READ, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (1, 1, 1));
            e.mem.set_u8(a[1], byte);
            done.into_ret()
        });
        e.mem.set_u32(input + INPUT_READ, READ);
        e.mem.set_u32(input + INPUT_POSITION, case.word(4));
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 8, case.word(1) as u16);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_name_and_the_manager_flag() {
    // The array's capacity and size (a word each in the first input); the grow step; the flags
    // byte; the class-name string; the bool's text.
    Diff::new(entry!(
        0x00a2_f980,
        interp_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .local_at(VIEWER_STRINGS_SET_AT, 2, 4)
    .inputs(&[
        Input::Of(&[
            0x0002_0004,
            0x0003_0003,
            0x0004_0000,
            0x0000_0005,
            0xffff_0000,
            0x0001_ffff,
        ]),
        Input::Of(&[0, 5, 0xffff]),
        Input::Of(&[0x20, 0x00, 0xdf, 0xff]),
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
    ])
    .max_cases(648)
    .setup(|e, case| {
        e.map(RTTI & !0xfff, 0x1000);
        e.mem.set_u32(RTTI, 0x5151_0001);
        e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let text = case.word(3);
        e.register_double(GET_VIEWER_STRING, move |_, _| text.into_ret());
        let bool_text = case.word(4);
        e.register_double(GET_VIEWER_STRING_BOOL, move |_, a| {
            assert_eq!(a[0], TEXT_IS_MANAGER_CONTROLLED);
            (a[1] ^ bool_text).into_ret()
        });
        e.register(VIEWER_STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        e.register(VIEWER_STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(a[2]));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x38);
        e.mem.set_u8(this + 8, case.word(2) as u8);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, (case.word(0) >> 16) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(1) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn link_object_passes_this_and_the_stream() {
    // The object and the stream.
    Diff::new(entry!(
        0x00c9_a6b0,
        interp_controller::link_object(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_LINK_OBJECT, |_, _| Ret::default());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}
