//! Differential tests of `NiBSplinePoint3Interpolator`
//! (`engine_typed::animation::bspline_point3`): the control handle's getter and setter, the member
//! copy, `Update`, the factory and the clone, the binary load and save, the equality and the viewer
//! strings, each against its translation at the same exe address.
//!
//! The world: the base `NiBSplineInterpolator` and `NiInterpolator` methods run for real (they are
//! family members), with stand-ins for what they reach by address (the `NiObject` methods, the
//! key-based member copy, the allocator, the stream's reader and writer, the linked ids and the
//! viewer-string helpers), the classes' `NiRTTI` records and the exe's constants. For `Update` a
//! real spline and basis let the degree-3 value run native on both sides, with the exe's basis
//! constants and `_ftol2_sse` by address.
//!
//! The animation family runs on main and on the AI threads, so every comparison runs under both
//! x87 control words ([`MAIN_THREAD`], [`OTHER_THREADS`]).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{bspline_point3, ANIMATION};

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
/// A quiet NaN.
const NAN: u32 = 0x7fc0_0000;
/// `NiObject`'s constructor (`00a5d3a0`), the key-based member copy's jump target (`00a5d450`),
/// the interpolator's binary load's (`00a5d610`), its viewer strings' (`00a5d6e0`) and the base
/// equality (`00ba87d0`).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const KEY_BASED_COPY_MEMBERS: u32 = 0x00a5_d450;
const NI_INTERPOLATOR_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
/// The allocator, the base save, the color load and save, the stream's link id and the point
/// comparison.
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const BASE_SAVE_BINARY: u32 = 0x00a7_24d0;
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
const COLOR_SAVE_BINARY: u32 = 0x00a6_9780;
const STREAM_LINK_ID: u32 = 0x0300_0001;
const POINT3_NOT_EQUAL: u32 = 0x0043_9090;
/// The viewer-string helpers and the stream's reader and writer.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const READ: u32 = 0x0300_0002;
const WRITE: u32 = 0x0300_0003;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// The `NiInterpolator` constructor's world: the float at `01015f5c` and the class's vtable write
/// (its `NiObject` constructor is a stand-in).
fn interpolator_world(e: &mut Engine) {
    e.map(0x0101_5000, 0x1000);
    e.map(0x0109_a000, 0x1000);
    e.mem.set_u32(0x0101_5f5c, HALF);
    e.mem.set_u32(0x0109_ae80, ONE);
    e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
}

#[test]
fn get_control_handle_is_for_channel_zero() {
    // The channel (16-bit compare); the handle stored.
    Diff::new(entry!(
        0x00a5_0640,
        bspline_point3::get_control_handle(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 0x1_0000, 0xffff, 0xffff_0000]),
        Input::Of(&[0, 0xffff, 0x1234_0007]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let this = block(e, 0x2c, &[0x1111_1111; 11]);
        e.mem.set_u32(this + 0x28, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_control_handle_stores_the_whole_word_for_channel_zero() {
    // The handle; the channel (16-bit compare).
    Diff::new(entry!(
        0x00a5_0660,
        bspline_point3::set_control_handle(Ptr, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 7, 0x1234_0007, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x1_0000, 0xffff_0000]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let this = block(e, 0x2c, &[0x1111_1111; 11]);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_value_and_handle() {
    // The cloning word; three words for the times and the value+handle copied.
    Diff::new(entry!(
        0x00a5_0680,
        bspline_point3::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x1234_5678]),
        Input::Of(&[0x7f80_0001, 0x8000_0000, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(KEY_BASED_COPY_MEMBERS, |_, _| Ret::default());
        let this = block(e, 0x2c, &[0; 11]);
        e.mem.set_u32(this + 0xc, c.word(1));
        e.mem.set_u32(this + 0x10, c.word(1));
        for i in 0..4u32 {
            e.mem.set_u32(this + 0x1c + 4 * i, c.word(1) ^ i);
        }
        let dest = block(e, 0x2c, &[0; 11]);
        vec![this, dest, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The exe's basis constants (the float 0.5 and 1/3, the doubles 1.0, 0.5, 2.0, 3.0 and 1/3) and
/// `__sse2_available` for `_ftol2_sse`.
fn spline_world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0106_c000,
        0x0109_9000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0127_0a6c, 1);
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u32(0x0106_c2e0, THIRD);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem
        .set_u64(0x0109_9ee0, f64::from(f32::from_bits(THIRD)).to_bits());
}

/// A spline data (0x18 bytes) whose 80 control-point floats are in [1, 2) from `seed`.
fn spline_data(e: &mut Engine, seed: u32) -> u32 {
    let points = e.mem.alloc(4 * 80);
    let mut state = seed | 1;
    for k in 0..80u32 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        e.mem.set_u32(points + 4 * k, ONE | (state & 0x007f_ffff));
    }
    block(e, 0x18, &[0x0109_9e54, 1, points, 0, 80, 0])
}

/// A basis data (0x28 bytes) of `quantity` control points, never computed.
fn basis_data(e: &mut Engine, quantity: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    let b = block(
        e,
        0x20,
        &[
            quantity,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            0x7777_7777,
            1,
            4,
        ],
    );
    for k in 0..8 {
        let w = e.mem.u32(b + 4 * k);
        e.mem.set_u32(d + 8 + 4 * k, w);
    }
    d
}

#[test]
fn update_evaluates_the_spline_at_the_normalized_time() {
    // The time; the last time; the start and end times; the handle; the control point count; the
    // control points' seed.
    const FTOL: u32 = 0x00ec_62c0;
    Diff::new(entry!(
        0x00a5_0710,
        bspline_point3::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .goes_by_address(&[FTOL])
    .ignore_calls(&[0x00a6_2660])
    .allow_nan_payloads()
    .inputs(&[
        Input::Of(&[HALF, ONE, 0, NAN]),
        Input::Of(&[HALF, ONE]),
        Input::Of(&[0, HALF]),
        Input::Of(&[ONE, 0x4000_0000]),
        Input::Of(&[0xffff, 0]),
        Input::Of(&[4, 5, 6, 7]),
        Input::Of(&[1, 0x1234_5678]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        spline_world(e);
        let data = spline_data(e, c.word(6));
        let basis = basis_data(e, c.word(5));
        let this = block(e, 0x2c, &[0; 11]);
        e.mem.set_u32(this + 8, c.word(1));
        e.mem.set_u32(this + 0xc, c.word(2));
        e.mem.set_u32(this + 0x10, c.word(3));
        e.mem.set_u32(this + 0x14, data);
        e.mem.set_u32(this + 0x18, basis);
        e.mem.set_u32(this + 0x1c, 0x1111_1111);
        e.mem.set_u32(this + 0x20, 0x2222_2222);
        e.mem.set_u32(this + 0x24, 0x3333_3333);
        e.mem.set_u32(this + 0x28, c.word(4));
        let point = block(e, 0xc, &[0x6666_6666; 3]);
        vec![this, c.word(0), 0x1234, point]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_and_copies() {
    // Whether the allocation succeeds; the cloning word; the four words at +0x1c.
    Diff::new(entry!(
        0x00a5_07e0,
        bspline_point3::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Word,
        Input::Of(&[0x7f80_0001, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        interpolator_world(e);
        e.register(KEY_BASED_COPY_MEMBERS, |_, _| Ret::default());
        let allocate = c.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if allocate {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        // A failed allocation copies into address 0, as the exe does.
        e.map(0, 0x1000);
        let this = block(e, 0x2c, &[0; 11]);
        for i in 0..4u32 {
            e.mem.set_u32(this + 0x1c + 4 * i, c.word(2) ^ i);
        }
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_a_point3_interpolator() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a5_0840, bspline_point3::create_object() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[1, 0])])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, c| {
            interpolator_world(e);
            let allocate = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if allocate {
                    ret(e.mem.alloc(a[0]))
                } else {
                    ret(0)
                }
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_the_value_and_the_handle() {
    // The writer's answer; its position; the point value and the handle.
    Diff::new(entry!(0x00a5_0880, bspline_point3::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 4, 0xffff_ffff]),
            Input::Of(&[0, 8]),
            Input::Of(&[0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, c| {
            e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
            e.register(COLOR_SAVE_BINARY, |_, _| Ret::default());
            e.register(STREAM_LINK_ID, |_, _| Ret::default());
            let answer = c.word(0);
            e.register_double(WRITE, move |_, _| ret(answer));
            let vt = block(e, 0x34, &[0; 13]);
            e.mem.set_u32(vt + 0x30, STREAM_LINK_ID);
            let writer = block(e, 0x10, &[0, c.word(1), 0, WRITE]);
            let stream = block(e, 0x254, &[0; 0x95]);
            e.mem.set_u32(stream, vt);
            e.mem.set_u32(stream + 0x250, writer);
            let this = block(e, 0x2c, &[0; 11]);
            for i in 0..4u32 {
                e.mem.set_u32(this + 0x1c + 4 * i, c.word(2) ^ i);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn is_equal_compares_the_base_the_value_and_the_handle() {
    // The base's answer; whether the points differ; this start and end; other start and end; both
    // handles.
    Diff::new(entry!(
        0x00a5_08d0,
        bspline_point3::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[ONE, NAN]),
        Input::Of(&[ONE, HALF]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 5]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let base = c.word(0) != 0;
        let differs = c.word(1) != 0;
        e.register_double(BASE_IS_EQUAL, move |_, _| ret(u32::from(base)));
        e.register_double(POINT3_NOT_EQUAL, move |_, _| ret(u32::from(differs)));
        let this = block(e, 0x2c, &[0; 11]);
        let other = block(e, 0x2c, &[0; 11]);
        e.mem.set_u32(this + 0xc, c.word(2));
        e.mem.set_u32(this + 0x10, c.word(3));
        e.mem.set_u32(other + 0xc, c.word(3));
        e.mem.set_u32(other + 0x10, c.word(3));
        for i in 0..3u32 {
            e.mem.set_u32(this + 0x1c + 4 * i, c.word(2) ^ i);
            e.mem.set_u32(other + 0x1c + 4 * i, c.word(3) ^ i);
        }
        e.mem.set_u32(this + 0x28, c.word(4));
        e.mem.set_u32(other + 0x28, c.word(5));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_loads_the_point_and_the_handle() {
    // The reader's answer; the word it fills; its position.
    Diff::new(entry!(0x00a5_0910, bspline_point3::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 4, 0xffff_ffff]),
            Input::Of(&[0x3f80_0000, 0x8000_0000]),
            Input::Of(&[0, 8]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, c| {
            e.register(NI_INTERPOLATOR_LOAD_BINARY, |_, _| Ret::default());
            e.register(COLOR_LOAD_BINARY, |_, _| Ret::default());
            e.register(0x00a6_4620, |_, _| ret(0));
            let (answer, fill) = (c.word(0), c.word(1));
            e.register_double(READ, move |e, a| {
                e.mem.set_u32(a[1], fill ^ a[1]);
                ret(answer)
            });
            let reader = block(e, 0xc, &[0, c.word(2), READ]);
            let stream = block(e, 0x250, &[0; 0x94]);
            e.mem.set_u32(stream + 0x24c, reader);
            let this = block(e, 0x2c, &[0; 11]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn viewer_strings_append_the_name_and_the_handle() {
    // The array's capacity, size and growth step; the handle; the class name; the two answers.
    Diff::new(entry!(
        0x00a5_0960,
        bspline_point3::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 5, 0xffff]),
        Input::Of(&[0x0109_7777, 0]),
        Input::Of(&[0x31, 0]),
        Input::Of(&[0x32, 0]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.map(0x011f_3000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_3ff4, c.word(4));
        e.mem.set_u32(0x011f_4240, c.word(4) ^ 0x1111_1111);
        e.register(NI_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let (name, float, unsigned) = (c.word(5), c.word(6), c.word(6) ^ 1);
        e.register_double(NI_GET_VIEWER_STRING, move |_, _| ret(name));
        e.register_double(NI_GET_VIEWER_STRING_FLOAT, move |_, _| ret(float));
        e.register_double(NI_GET_VIEWER_STRING_UNSIGNED, move |_, _| ret(unsigned));
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            Ret::default()
        });
        let this = block(e, 0x2c, &[0; 11]);
        e.mem.set_u32(this + 0xc, c.word(3));
        e.mem.set_u32(this + 0x10, c.word(3));
        e.mem.set_u32(this + 0x28, c.word(3));
        let strings = block(e, 0x10, &[0; 4]);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
