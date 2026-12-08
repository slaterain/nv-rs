//! Differential tests of `NiBSplineCompColorInterpolator`
//! (`engine_typed::animation::bspline_comp_color`): the registration, the equality, the deleting
//! destructor, the update, the factory and clone, the binary load and save, and the viewer
//! strings, each against its translation at the same exe address.
//!
//! The world: the class's RTTI record, its default scalar, the compact B-spline data its update
//! reads, and a stand-in for each callee the translation reaches by address (the base-class
//! methods, the allocator and sized delete, the stream's reader and writer, `NiGetViewerString`
//! and the viewer-string array). Every comparison runs under both x87 control words (the
//! animation family is `Threads::Both`): the other threads' with the case's floats as they come,
//! the main thread's with them in play.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{bspline_comp_color, ANIMATION};
use std::cell::Cell;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
const NAN: u32 = 0x7fc0_0000;

/// The class's RTTI record (its first word the name), the base interpolator's, the name the
/// stand-ins answer, and the float both scalars start as.
const RTTI: u32 = 0x011f_4024;
const BASE_RTTI: u32 = 0x011f_4240;
const CLASS_NAME: u32 = 0x0109_bbbb;
const DEFAULT_SCALAR: u32 = 0x0109_9c2c;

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

thread_local! {
    /// Whether the comparison running on this thread takes the case's floats in play ([`fold`]).
    static PLAY: Cell<bool> = const { Cell::new(false) };
}

/// A float in play: its sign and mantissa kept, its exponent folded into 2^-8 .. 1; zeros,
/// infinities and NaNs as they come.
fn fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

/// A float's bits, in play when the running comparison says so.
fn in_play(b: u32) -> u32 {
    if PLAY.with(Cell::get) {
        fold(b)
    } else {
        b
    }
}

/// The case's float `i`, in play when the running comparison says so.
fn bits(case: &Case, i: usize) -> u32 {
    in_play(case.f32(i).to_bits())
}

/// Runs `test` under the other threads' word with the case's floats as they come, then under the
/// main thread's with them in play.
fn on_both(test: impl Fn(u16)) {
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        PLAY.with(|p| p.set(play));
        test(word);
        PLAY.with(|p| p.set(false));
    }
}

/// The exe's data these read: the RTTI records, the default scalar, `__sse2_available` (the
/// `_ftol2_sse` the basis reaches) and the compact B-spline's weights and scale.
fn world(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0102_9000,
        0x0106_c000,
        0x0109_9000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(RTTI, CLASS_NAME);
    e.mem.set_u32(BASE_RTTI, CLASS_NAME);
    e.mem.set_u32(0x011f_402c, CLASS_NAME);
    e.mem.set_u32(0x011f_4200, CLASS_NAME);
    e.mem.set_u32(DEFAULT_SCALAR, HALF);
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem.set_u32(0x0106_c2e0, THIRD);
    e.mem
        .set_u64(0x0109_9ee0, f64::from(f32::from_bits(THIRD)).to_bits());
    e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
    e.mem.set_u32(0x0127_0a6c, 1);
}

#[test]
fn register_streamables_answers_the_base() {
    // The stream; the base registration's answer.
    Diff::new(entry!(
        0x00a5_1210,
        bspline_comp_color::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let answer = c.word(1);
        e.register_double(0x00a8_1fe0, move |_, _| ret(answer));
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_both_scalars() {
    // The base's answer; the color inequality's answer; the start and end times of both; both
    // objects' two scalars.
    Diff::new(entry!(
        0x00a5_1730,
        bspline_comp_color::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, ONE, NAN]),
        Input::Of(&[0, ONE, NAN]),
        Input::Of(&[0, ONE]),
        Input::Of(&[0, ONE]),
        Input::Of(&[0, HALF, NAN]),
        Input::Of(&[0, HALF, NAN]),
        Input::Of(&[0, HALF, NAN]),
        Input::Of(&[0, HALF, NAN]),
    ])
    .setup(|e, c| {
        world(e);
        let base = c.word(0);
        let color = c.word(1);
        e.register_double(0x00ba_87d0, move |_, _| ret(base));
        e.register_double(0x004a_4c90, move |_, _| ret(color));
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        let other = block(e, 0x3c, &[0x6666_6666; 15]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(other + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        e.mem.set_u32(other + 0x18, 0);
        e.mem.set_u32(this + 0xc, c.word(2));
        e.mem.set_u32(other + 0xc, c.word(3));
        e.mem.set_u32(this + 0x10, c.word(4));
        e.mem.set_u32(other + 0x10, c.word(5));
        e.mem.set_u32(this + 0x34, c.word(6));
        e.mem.set_u32(this + 0x38, c.word(7));
        e.mem.set_u32(other + 0x34, c.word(8));
        e.mem.set_u32(other + 0x38, c.word(9));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn the_deleting_destructor_deletes_only_on_bit_0() {
    // The flags: only bit 0 asks for the delete.
    const INTERPOLATOR_DESTRUCTOR: u32 = 0x00a5_7010;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    Diff::new(entry!(
        0x00a5_1780,
        bspline_comp_color::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    // The destructor is typed in this family: its own module's test runs it direct.
    .goes_by_address(&[0x00a5_7f80])
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(INTERPOLATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        // No data or basis data: the destructor only stores its vtable and calls the base.
        let this = block(e, 0x3c, &[0; 15]);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

/// Times, end times, last times, basis counts and a color seed for the update.
const TIMES: &[u32] = &[0, HALF, ONE, 0x4000_0000, 0x40a0_0000, NAN];
const ENDS: &[u32] = &[0x4080_0000, 0x3f80_0000, 0];
const LASTS: &[u32] = &[ONE, 0, HALF];
const QUANTITIES: &[u32] = &[7, 9, 12];
const COLOR: &[u32] = &[0x3f80_0000, 0xbf80_0000, 0x7fc0_0000, 0x1234_5678];

/// A spline data (`NiBSplineData`, 0x18 bytes) whose compact control points are a pseudo-random
/// run of `i16`s (the compact color interpolator reads only those).
fn spline_data(e: &mut Engine, seed: u32) -> u32 {
    let compact = e.mem.alloc(2 * 80);
    let mut x = 0x9e37_79b9u32 ^ seed;
    for k in 0..80u32 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        e.mem.set_u16(compact + 2 * k, (x >> 16) as u16);
    }
    block(e, 0x18, &[0x0109_9e54, 1, 0, compact, 0, 80])
}

/// A basis data (`NiBSplineBasisData`, 0x28 bytes): the basis at +8 with `quantity` points and a
/// last time no case has, so the basis is always computed.
fn basis_data(e: &mut Engine, quantity: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    words(e, d, &[0x0109_9e54, 1]);
    words(
        e,
        d + 8,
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
    d
}

#[test]
fn update_evaluates_the_compacted_curve() {
    // The time; the handle valid or not; the end time; the last time; the basis count; a color
    // seed; the offset and half range.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_17a0,
            bspline_comp_color::update(Ptr, f32, u32, Ptr) -> bool
        ))
        .family(&ANIMATION)
        .ignore_calls(&[0x00a6_2660, 0x00a8_9650])
        .goes_by_address(&[0x00ec_62c0])
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(TIMES),
            Input::Of(&[0, 1]),
            Input::Of(ENDS),
            Input::Of(LASTS),
            Input::Of(QUANTITIES),
            Input::Of(COLOR),
            Input::F32,
            Input::F32,
        ])
        .max_cases(400)
        .setup(|e, c| {
            world(e);
            let data = spline_data(e, c.word(5));
            let bd = basis_data(e, c.word(4));
            let this = block(e, 0x3c, &[0x5555_5555; 15]);
            e.mem.set_u32(this + 8, c.word(3));
            e.mem.set_u32(this + 0xc, 0);
            e.mem.set_u32(this + 0x10, c.word(2));
            e.mem.set_u32(this + 0x14, data);
            e.mem.set_u32(this + 0x18, bd);
            let seed = c.word(5);
            for i in 0..4 {
                e.mem
                    .set_u32(this + 0x1c + 4 * i, seed ^ i.wrapping_mul(0x0101_0101));
            }
            e.mem
                .set_u32(this + 0x2c, if c.word(1) == 0 { 0xffff } else { 2 });
            e.mem.set_u32(this + 0x34, bits(c, 6));
            e.mem.set_u32(this + 0x38, bits(c, 7));
            let color = block(e, 0x10, &[0x6666_6666; 4]);
            vec![this, c.word(0), 0x1234, color]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn create_clone_copies_the_scalars() {
    // The allocator's answer (a block, or null); the cloning word; the source scalars.
    Diff::new(entry!(
        0x00a5_1890,
        bspline_comp_color::create_clone(Ptr, u32) -> Ptr
    ))
    // Both base methods are typed in this family: their module's tests run them direct.
    .goes_by_address(&[0x00a5_1ab0, 0x00a5_1a60])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Word,
        Input::Of(&[0, HALF, ONE, NAN]),
        Input::Of(&[0, HALF, ONE, NAN]),
    ])
    .setup(|e, c| {
        world(e);
        // A failed allocation writes to the null page, as the exe does.
        e.map(0, 0x1000);
        let success = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7f20, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(0x00a5_7fd0, |e, a| {
            for i in 0..5 {
                e.mem.set_u32(a[1] + 0x1c + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        e.mem.set_u32(this + 0x34, c.word(2));
        e.mem.set_u32(this + 0x38, c.word(3));
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_a_new_interpolator() {
    // The allocator's answer: a block, or null.
    Diff::new(entry!(
        0x00a5_18f0,
        bspline_comp_color::create_object() -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1])])
    // The constructor is typed in this family: its module's test runs it direct.
    .goes_by_address(&[0x00a5_1ab0])
    .setup(|e, c| {
        world(e);
        let success = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7f20, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_scalars_through_the_reader() {
    // The reader's position (wrapping) and the read's answer.
    const COLOR_LOAD: u32 = 0x00a6_9800;
    const RESOLVE: u32 = 0x00a6_4620;
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a5_1930,
        bspline_comp_color::load_binary(Ptr, Ptr)
    ))
    // The base load is typed in this family: its module's test runs it direct.
    .goes_by_address(&[0x00a5_1d30])
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00a5_8080, |_, _| Ret::default());
        e.register(COLOR_LOAD, |_, _| Ret::default());
        e.register(RESOLVE, |_, _| ret(0));
        let reader = e.mem.alloc(0x10);
        e.mem.set_u32(reader + 4, c.word(0));
        e.mem.set_u32(reader + 8, READ);
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x24c, reader);
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        let answer = c.word(1);
        e.register_double(READ, move |e, a| {
            assert_eq!((a[0], a[4]), (reader, 1));
            assert!(a[2] == 4 || a[2] == 8);
            assert_eq!(e.mem.u32(a[3]), 4);
            e.mem.set_u32(a[1], 0x7777_0000u32.wrapping_add(answer));
            ret(answer)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_scalars_through_the_writer() {
    // The writer's position (wrapping) and the write's answer.
    const COLOR_SAVE: u32 = 0x00a6_98a0;
    const WRITE: u32 = 0x0300_0200;
    const LINK_ID: u32 = 0x0300_0001;
    const VT: u32 = 0x0200_0000;
    Diff::new(entry!(
        0x00a5_1970,
        bspline_comp_color::save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00a7_24d0, |_, _| Ret::default());
        e.register(COLOR_SAVE, |_, _| Ret::default());
        e.register(LINK_ID, |_, a| ret(a[1] ^ 0x5555_5555));
        let vt = e.mem.alloc(0x40);
        e.mem.set_u32(vt + 0x30, LINK_ID);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer + 4, c.word(0));
        e.mem.set_u32(writer + 0xc, WRITE);
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream, vt);
        e.mem.set_u32(stream + 0x250, writer);
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        let answer = c.word(1);
        e.register_double(WRITE, move |e, a| {
            assert_eq!((a[0], a[4]), (writer, 1));
            assert!(a[2] == 4 || a[2] == 8);
            assert_eq!(e.mem.u32(a[3]), 4);
            ret(answer)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The array's capacity, size and growth step.
    const INTERPOLATOR_STRINGS: u32 = 0x00a5_70b0;
    const NAME: u32 = 0x00a7_d330;
    const UNSIGNED: u32 = 0x00a7_d510;
    const VALUE: u32 = 0x00a7_d550;
    const GROW: u32 = 0x0096_ad30;
    const SET_AT: u32 = 0x0096_ae90;
    Diff::new(entry!(
        0x00a5_19b0,
        bspline_comp_color::get_viewer_strings(Ptr, Ptr)
    ))
    // The base strings are typed in this family: its module's test runs them direct.
    .goes_by_address(&[0x00a5_1d80])
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(INTERPOLATOR_STRINGS, |_, _| Ret::default());
        e.register(NAME, |_, a| {
            assert_eq!(a[0], CLASS_NAME);
            ret(0x51)
        });
        e.register(UNSIGNED, |_, _| ret(0x53));
        e.register(VALUE, |_, _| ret(0x52));
        e.register(GROW, |_, _| Ret::default());
        e.register(SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = block(e, 0x3c, &[0x5555_5555; 15]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
