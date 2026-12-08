//! Differential tests of `NiBSplineFloatInterpolator`
//! (`engine_typed::animation::bspline_float`): the channel getters and setter, the equality, the
//! deleting destructor, the `Update`, the clone, the binary load and save and the viewer strings,
//! each against its translation at the same exe address.
//!
//! The world: stand-ins for the callees the translations reach by address (the base
//! `NiBSplineInterpolator` functions where a test doubles them, the allocator, the sized delete,
//! the stream's reader and writer, the viewer-string helpers and `_ftol2_sse`), the exe's
//! constants the degree-3 basis reads, and a spline data and basis data for `Update`.
//!
//! `Update` does float maths, so it runs under both x87 control words, as the animation family
//! says (the other threads' and the main thread's): the translation's x87 steps and the typed
//! version's native steps must round alike under each. Every other function only copies and
//! compares floats, which is exact under both.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{bspline_float, ANIMATION};
use std::cell::Cell;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
/// `-FLT_MAX`, the unset marker; a quiet and a signalling NaN; minus zero.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
const MINUS_ZERO: u32 = 0x8000_0000;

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

// ---- The channel getters and setter ----

#[test]
fn dimension_is_one_for_channel_zero_only() {
    Diff::new(entry!(
        0x00a50a20,
        bspline_float::get_dimension(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2, 0x1_0000, 0xffff, 0xffff_0000]),
    ])
    .run()
    .assert_same();
}

#[test]
fn control_handle_is_the_stored_one_for_channel_zero() {
    Diff::new(entry!(
        0x00a50a60,
        bspline_float::get_control_handle(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 0x1_0000, 0xffff])])
    .setup(|e, c| {
        let this = block(e, 0x24, &[0x1111_1111; 9]);
        e.mem.set_u32(this + 0x20, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_control_handle_stores_for_channel_zero_only() {
    Diff::new(entry!(
        0x00a50a80,
        bspline_float::set_control_handle(Ptr, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 0x1234, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x1_0000, 0xffff]),
    ])
    .setup(|e, c| {
        let this = block(e, 0x24, &[0x1111_1111; 9]);
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

// ---- The equality ----

#[test]
fn equality_needs_the_base_value_and_handle() {
    const BASE: u32 = 0x00ba_87d0;
    Diff::new(entry!(
        0x00a50b30,
        bspline_float::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[ONE, NAN, SNAN, HALF, MINUS_ZERO]),
        Input::Of(&[ONE, NAN, SNAN, HALF, MINUS_ZERO]),
        Input::Of(&[ONE, TWO, NAN]),
        Input::Of(&[ONE, TWO, NAN]),
        Input::Of(&[0, 1, 0xffff]),
        Input::Of(&[0, 1, 0xffff]),
    ])
    .setup(|e, c| {
        let base = c.word(0);
        e.register_double(BASE, move |_, _| ret(base));
        let this = block(e, 0x24, &[0x1111_1111; 9]);
        let other = block(e, 0x24, &[0x2222_2222; 9]);
        for object in [this, other] {
            e.mem.set_u32(object + 0xc, c.word(3));
            e.mem.set_u32(object + 0x10, c.word(4));
            e.mem.set_u32(object + 0x14, 0);
            e.mem.set_u32(object + 0x18, 0);
        }
        e.mem.set_u32(this + 0x1c, c.word(1));
        e.mem.set_u32(other + 0x1c, c.word(2));
        e.mem.set_u32(this + 0x20, c.word(5));
        e.mem.set_u32(other + 0x20, c.word(6));
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---- The deleting destructor ----

#[test]
fn deleting_destructor_deletes_only_on_bit_0() {
    Diff::new(entry!(
        0x00a50b80,
        bspline_float::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .setup(|e, c| {
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = block(e, 0x24, &[0x5555_5555; 9]);
        e.mem.set_u32(this + 0x14, 0);
        e.mem.set_u32(this + 0x18, 0);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

// ---- The update ----

/// `_ftol2_sse` (`00ec62c0`), which the basis reaches by address: the value truncated, its low
/// word what the basis keeps.
const FTOL: u32 = 0x00ec_62c0;

thread_local! {
    /// Whether the comparison running on this thread takes the case's floats in play ([`fold`]).
    static PLAY: Cell<bool> = const { Cell::new(false) };
}

/// A float in play: its sign and mantissa kept, its exponent folded into 2^-8 .. 1 (times and
/// control values stay far from overflow and underflow, where the exe keeps the x87 exponent
/// range and `f32` does not); zeros, infinities and NaNs as they come.
fn fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

/// A float's bits, in play when the running comparison says so.
fn in_play(bits: u32) -> u32 {
    if PLAY.with(Cell::get) {
        fold(bits)
    } else {
        bits
    }
}

/// Runs `test` (a comparison under the control word it is handed) under the other threads' word
/// with the case's floats as they come, then under the main thread's with them in play.
fn on_both(test: impl Fn(u16)) {
    for (word, play) in [
        (engine_core::typed::OTHER_THREADS, false),
        (engine_core::typed::MAIN_THREAD, true),
    ] {
        PLAY.with(|p| p.set(play));
        test(word);
        PLAY.with(|p| p.set(false));
    }
}

/// The exe's constants the translated degree-3 basis reads: 0.5 and 1/3 as floats, 0.5, 2 and 3
/// as doubles, and 1/3 as the float widened.
fn basis_constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0106_c000,
        0x0109_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u32(0x0106_c2e0, THIRD);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem
        .set_u64(0x0109_9ee0, f64::from(f32::from_bits(THIRD)).to_bits());
}

/// A spline data (`NiBSplineData`, 0x18 bytes) whose float control points (80) cycle through
/// `pool`.
fn spline_data(e: &mut Engine, pool: [u32; 4]) -> u32 {
    let points = e.mem.alloc(4 * 80);
    for k in 0..80u32 {
        e.mem
            .set_u32(points + 4 * k, pool[(k as usize) % pool.len()]);
    }
    block(e, 0x18, &[0x0109_9e54, 1, points, 0, 80, 0])
}

/// A basis data (`NiBSplineBasisData`, 0x28 bytes) whose `NiBSplineBasis<float,3>` at +8 has
/// `quantity` control points and a last time never equal to the one passed.
fn basis_data(e: &mut Engine, quantity: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    e.mem.set_u32(d + 8, quantity);
    e.mem.set_u32(d + 8 + 0x14, 0x7777_7777);
    d
}

#[test]
fn update_evaluates_the_curve_and_keeps_the_time() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a50ba0,
            bspline_float::update(Ptr, f32, u32, Ptr) -> bool
        ))
        .family(&ANIMATION)
        .goes_by_address(&[FTOL])
        .ignore_calls(&[0x00a6_2660])
        .allow_nan_payloads()
        .float_sweep(16)
        .inputs(&[
            Input::F32,                                              // the time
            Input::Of(&[0, ONE, MINUS_ZERO, 0x4040_0000]),           // start
            Input::Of(&[TWO, 0x4040_0000, ONE, 0]),                  // end
            Input::Of(&[ONE, 0, NAN, HALF]),                         // last time
            Input::Of(&[3, 0xffff, 0]),                              // handle
            Input::Of(&[NAN, ONE, MINUS_ZERO, 0x7f80_0000, LOWEST]), // value
            Input::Of(&[7, 6, 5, 4, 3]),                             // quantity
        ])
        .setup(|e, c| {
            basis_constants(e);
            e.register_double(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                let integer = engine_core::x87::fistp_chop(value);
                ret(u32::from_ne_bytes(integer.to_ne_bytes()))
            });
            let (time, start, end) = (
                in_play(c.f32(0).to_bits()),
                in_play(c.word(1)),
                in_play(c.word(2)),
            );
            let last = in_play(c.word(3));
            let value = in_play(c.word(5));
            let data = spline_data(e, [time, start, end, value]);
            let bd = basis_data(e, c.word(6));
            let object = e.mem.alloc(0x24);
            words(e, object, &[0x5555_0000; 9]);
            e.mem.set_u32(object + 8, last);
            e.mem.set_u32(object + 0xc, start);
            e.mem.set_u32(object + 0x10, end);
            e.mem.set_u32(object + 0x14, data);
            e.mem.set_u32(object + 0x18, bd);
            e.mem.set_u32(object + 0x1c, value);
            e.mem.set_u32(object + 0x20, c.word(4));
            let out = block(e, 4, &[0x6666_6666]);
            vec![object, time, 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The clone ----

#[test]
fn clone_copies_the_value_and_handle() {
    Diff::new(entry!(
        0x00a50c20,
        bspline_float::create_clone(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_7f20, 0x00a5_7fd0])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        e.map(0, 0x100);
        e.register(0x00a5_7f20, |_, _| Ret::default());
        e.register(0x00a5_7fd0, |_, _| Ret::default());
        if c.word(0) == 1 {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        }
        let this = block(e, 0x24, &[0x5555_0000; 9]);
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

// ---- The binary load and save ----

#[test]
fn save_binary_writes_the_value_and_handle() {
    const BASE_SAVE: u32 = 0x00a5_8160;
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(0x00a50c70, bspline_float::save_binary(Ptr, Ptr)))
        .goes_by_address(&[BASE_SAVE])
        .inputs(&[
            Input::Of(&[0, 4, 0xffff_ffff]), // the writer's position and answer
            Input::Of(&[NAN, ONE]),          // the value
            Input::Of(&[SNAN, 2]),           // the handle
        ])
        .setup(|e, c| {
            e.register(BASE_SAVE, |_, _| Ret::default());
            let writer = block(e, 0x10, &[0, c.word(0), 0, WRITE]);
            let stream = block(e, 0x254, &[0; 0x95]);
            e.mem.set_u32(stream + 0x250, writer);
            let this = block(e, 0x24, &[0x5555_0000; 9]);
            e.mem.set_u32(this + 0x1c, c.word(1));
            e.mem.set_u32(this + 0x20, c.word(2));
            e.register_double(WRITE, |e, a| {
                assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
                e.mem.u32(a[1]).into_ret()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn load_binary_reads_the_value_and_handle() {
    const BASE_LOAD: u32 = 0x00a5_8080;
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(0x00a50cd0, bspline_float::load_binary(Ptr, Ptr)))
        .goes_by_address(&[BASE_LOAD])
        .inputs(&[
            Input::Of(&[0, 4, 0xffff_ffff]),           // the reader's answer
            Input::Of(&[0, 0x3f80_0000, 0x8000_0000]), // what a read fills
        ])
        .setup(|e, c| {
            e.register(BASE_LOAD, |_, _| Ret::default());
            let input = block(e, 0x10, &[0, 0, READ, 0]);
            let stream = block(e, 0x250, &[0; 0x94]);
            e.mem.set_u32(stream + 0x24c, input);
            let this = block(e, 0x24, &[0x5555_0000; 9]);
            let (answer, fill) = (c.word(0), c.word(1));
            e.register_double(READ, move |e, a| {
                assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
                e.mem.set_u32(a[1], fill ^ a[1]);
                ret(answer)
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

// ---- The viewer strings ----

#[test]
fn viewer_strings_add_name_value_and_handle() {
    const BASE: u32 = 0x00a5_8200;
    const NAME: u32 = 0x00a7_d330;
    const VALUE: u32 = 0x00a7_d550;
    const HANDLE: u32 = 0x00a7_d510;
    const GROW: u32 = 0x0096_ad30;
    const SET_AT: u32 = 0x0096_ae90;
    Diff::new(entry!(
        0x00a50d30,
        bspline_float::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[BASE])
    .inputs(&[
        Input::Of(&[4, 3, 0]),  // the array's capacity, size and growth step
        Input::Of(&[NAN, ONE]), // the value
        Input::Of(&[SNAN, 2]),  // the handle
    ])
    .setup(|e, c| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(0x011f_3ffc, 0x5151_0001);
        e.register(BASE, |_, _| Ret::default());
        e.register(NAME, |_, a| ret(a[0] ^ 0x1111_1111));
        e.register(VALUE, |_, a| ret(a[1]));
        e.register(HANDLE, |_, a| ret(a[1]));
        e.register(GROW, |_, _| Ret::default());
        e.register(SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            Ret::default()
        });
        let this = block(e, 0x24, &[0x5555_0000; 9]);
        e.mem.set_u32(this + 0x1c, c.word(1));
        e.mem.set_u32(this + 0x20, c.word(2));
        let strings = block(e, 0x10, &[0; 4]);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
