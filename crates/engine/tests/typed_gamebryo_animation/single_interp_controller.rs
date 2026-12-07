//! Differential tests for `NiSingleInterpController` (`single_interp_controller`): the
//! interpolator accessors and their inlined `NiPointer` assignment, the process-clone and
//! binary-load overrides, the interpolator-index-by-name answer, the target-type test, the time
//! range hand-out and reset, the stream registration and save, equality and the viewer strings.
//!
//! Each test runs the translation and the typed version on the same memory and inputs, under both
//! threads' x87 control words (the family runs on both), and compares the return value, the
//! memory, the calls and the control word.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::single_interp_controller;

/// The 16-bit "invalid index" word the exe keeps at `01096320`, and the class's `NiRTTI` record.
const INVALID_INDEX: u32 = 0x0109_6320;
const RTTI: u32 = 0x011f_3714;
/// The import slots of the reference count.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The base functions and the stream interpolator link.
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const INTERP_CONTROLLER_RESET_TIME_EXTREMA: u32 = 0x00a2_f8f0;
const INTERP_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a2_f8b0;
const INTERP_CONTROLLER_SAVE_BINARY: u32 = 0x00c2_7120;
const INTERP_CONTROLLER_IS_EQUAL: u32 = 0x00c2_83f0;
const INTERP_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a2_f980;
/// `NiGetViewerString` and the viewer-string array's growth and store.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The controller's interpolator word.
const INTERPOLATOR: u32 = 0x34;

/// An object of `size` bytes whose vtable sends every slot to `VT_FN + slot`; a test registers the
/// few slots its function calls.
const VT_FN: u32 = 0x0300_0000;

fn object(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size.max(4));
    let vtable = e.mem.alloc(0x100);
    for slot in (0..0x100).step_by(4) {
        e.mem.set_u32(vtable + slot, VT_FN + slot);
    }
    e.mem.set_u32(object, vtable);
    object
}

/// The reference count's increment and decrement (acting on the count word) and the `DeleteThis`
/// slot they may reach.
fn ref_count_doubles(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VT_FN + 0x04, |_, _| Ret::default());
}

#[test]
fn get_interpolator_reads_the_member() {
    // The member's word; the index it does not read.
    Diff::new(entry!(
        0x00a3_8e30,
        single_interp_controller::get_interpolator(Ptr, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 0x1234, 0xffff_ffff, 0x0109_6000]),
        Input::Word,
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + INTERPOLATOR, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_interpolator_assigns_and_counts_the_member() {
    // The old member (none, a count-1 object, a count-2 object); the new one (none, the first,
    // the second, a fresh one); the index it does not read.
    Diff::new(entry!(
        0x00a3_8e40,
        single_interp_controller::set_interpolator(Ptr, Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3]), Input::Word])
    .setup(|e, case| {
        ref_count_doubles(e);
        let this = e.mem.alloc(0x38);
        let first = object(e, 8);
        let second = object(e, 8);
        let fresh = object(e, 8);
        e.mem.set_u32(first + 4, 1);
        e.mem.set_u32(second + 4, 2);
        let old = [0, first, second][case.word(0) as usize];
        let new = [0, first, second, fresh][case.word(1) as usize];
        e.mem.set_u32(this + INTERPOLATOR, old);
        vec![this, new, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_passes_the_process_along() {
    // Whether there is an interpolator; the process.
    Diff::new(entry!(
        0x00a3_8f50,
        single_interp_controller::process_clone(Ptr, Ptr)
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_PROCESS_CLONE, |_, _| Ret::default());
        e.register(VT_FN + 0x68, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(0) != 0 {
            let interpolator = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_resolves_the_link_for_new_files() {
    // The file version (before 10.1.0.104, at it, after); the old member (none, the linked one,
    // another with a count).
    Diff::new(entry!(
        0x00a3_8f80,
        single_interp_controller::load_binary(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        ref_count_doubles(e);
        e.register(INTERP_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        let linked = object(e, 8);
        let other = object(e, 8);
        e.mem.set_u32(other + 4, 1);
        e.register_double(STREAM_RESOLVE_LINK_ID, move |_, _| linked.into_ret());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(
            this + INTERPOLATOR,
            [0, linked, other][case.word(1) as usize],
        );
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(
            stream + 0xd8,
            [0x0a01_0067, 0x0a01_0068, 0x0a02_0000][case.word(0) as usize],
        );
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn interpolator_index_fx_compares_the_target_name() {
    // The name word; whether the target's name handle is it.
    Diff::new(entry!(
        0x00a3_9080,
        single_interp_controller::get_interpolator_index_fx(Ptr, Ptr) -> u16
    ))
    .inputs(&[Input::Of(&[0, 0x4444, 0xffff_ffff]), Input::Flag])
    .setup(|e, case| {
        e.map(INVALID_INDEX & !0xfff, 0x1000);
        e.mem.set_u16(INVALID_INDEX, 0xffff);
        let this = e.mem.alloc(0x38);
        let target = e.mem.alloc(0x10);
        let target_name = if case.word(1) != 0 {
            case.word(0)
        } else {
            case.word(0) ^ 0x10
        };
        e.mem.set_u32(target + 8, target_name);
        e.mem.set_u32(this + 0x2c, target);
        let name = e.mem.alloc(4);
        e.mem.set_u32(name, case.word(0));
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn target_is_required_type_asks_the_controller_slot() {
    // The target word (none, an object, junk).
    Diff::new(entry!(
        0x00a3_8df0,
        single_interp_controller::target_is_required_type(Ptr) -> u32
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(VT_FN + 0xe8, |_, a| (a[1] ^ 0x55).into_ret());
        let this = object(e, 0x38);
        e.mem.set_u32(this + 0x2c, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn guarantee_time_range_passes_quieted_times() {
    // Whether there is an interpolator; the start and end times.
    Diff::new(entry!(
        0x00a3_8e90,
        single_interp_controller::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Flag, Input::F32, Input::F32])
    .max_cases(512)
    .setup(|e, case| {
        e.register(VT_FN + 0xc4, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(0) != 0 {
            let interpolator = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
        }
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_time_extrema_skips_with_flag_bit_5() {
    // The flags byte; whether there is an interpolator.
    Diff::new(entry!(
        0x00a3_8ec0,
        single_interp_controller::reset_time_extrema(Ptr)
    ))
    .inputs(&[Input::Of(&[0x20, 0x00, 0xdf, 0xff]), Input::Flag])
    .setup(|e, case| {
        e.register(INTERP_CONTROLLER_RESET_TIME_EXTREMA, |_, _| Ret::default());
        e.register(VT_FN + 0xc0, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        e.mem.set_u8(this + 8, case.word(0) as u8);
        if case.word(1) != 0 {
            let interpolator = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_follows_the_base() {
    // The base's answer; whether there is an interpolator; the stream.
    Diff::new(entry!(
        0x00a3_8fe0,
        single_interp_controller::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, case| {
        let answer = case.word(0) != 0;
        e.register_double(INTERP_CONTROLLER_REGISTER_STREAMABLES, move |_, _| {
            answer.into_ret()
        });
        e.register(VT_FN + 0x54, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(1) != 0 {
            let interpolator = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
        }
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_saves_the_interpolator_link() {
    // The interpolator word.
    Diff::new(entry!(
        0x00a3_9010,
        single_interp_controller::save_binary(Ptr, Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(INTERP_CONTROLLER_SAVE_BINARY, |_, _| Ret::default());
        e.register(VT_FN + 0x30, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + INTERPOLATOR, case.word(0));
        let stream = object(e, 0x300);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_the_interpolators() {
    // The base's answer; this one's interpolator; the other's; the interpolators' answer.
    Diff::new(entry!(
        0x00a3_9030,
        single_interp_controller::is_equal(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let base = case.word(0) != 0;
        e.register_double(INTERP_CONTROLLER_IS_EQUAL, move |_, _| base.into_ret());
        let answer = case.word(3) != 0;
        e.register_double(VT_FN + 0x5c, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x38);
        let other = e.mem.alloc(0x38);
        if case.word(1) != 0 {
            let own = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, own);
        }
        if case.word(2) != 0 {
            let theirs = object(e, 8);
            e.mem.set_u32(other + INTERPOLATOR, theirs);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The array's capacity and size (one word); the class name's string; the grow step; whether
    // there is an interpolator.
    Diff::new(entry!(
        0x00a3_90a0,
        single_interp_controller::get_viewer_strings(Ptr, Ptr)
    ))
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
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
        Input::Flag,
    ])
    .setup(|e, case| {
        e.map(RTTI & !0xfff, 0x1000);
        e.mem.set_u32(RTTI, 0x5151_0001);
        e.register(INTERP_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let text = case.word(1);
        e.register_double(GET_VIEWER_STRING, move |_, _| text.into_ret());
        e.register(VIEWER_STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        e.register(VIEWER_STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(a[2]));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        e.register(VT_FN + 0x60, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        if case.word(3) != 0 {
            let interpolator = object(e, 8);
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
        }
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, (case.word(0) >> 16) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
