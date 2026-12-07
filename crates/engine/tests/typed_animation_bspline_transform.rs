//! Differential tests of `NiBSplineTransformInterpolator`
//! (`engine_typed::animation::bspline_transform`): every converted function against its
//! translation at the same exe address, the channel getters and setters, the member copy, the
//! constructor and deleting destructor, the channel-posed test, the factory and clone, the
//! equality, the transform `Update`, the binary load and save and the viewer strings.
//!
//! The world: the exe's constants these read (the invalid transform parts, the class's RTTI
//! record and labels, `FastNormalize`'s centre, limits, slope and base), stand-in callees at the
//! functions the translations reach by address (the base `NiBSplineInterpolator` pieces, the
//! `NiQuatTransform` pieces, the allocator, the stream's reader and writer, the viewer-string
//! helpers and the quaternion equality), and a spline data and basis data for `Update`.
//!
//! `Update` does float maths, so its comparison runs under both x87 control words ([`on_both`]):
//! the other threads' with the floats as they come, the main thread's with them in play
//! ([`fold`]: magnitudes far from overflow and underflow, where the exe keeps the x87 exponent
//! range and `f32` does not). Every other function only moves floats through the x87 or compares
//! them, which is exact under both words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::anim_keys::ANIM_KEYS;
use engine_typed::animation::{bspline_transform, ANIMATION};
use std::cell::Cell;

const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 20_000;
const FLOAT_SWEEP: usize = 16;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const QUARTER: u32 = 0x3e80_0000;
const THIRD: u32 = 0x3eaa_aaab;
/// `-FLT_MAX`, the unset marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;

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

/// The exe's data these functions read.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0102_4000,
        0x0106_c000,
        0x0109_6000,
        0x0109_9000,
        0x011a_8000,
        0x011f_3000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    // The float 0.5 and 1/3 the basis weights read, and the doubles 1, 2, 3, 0.5 and 1/3 it widens.
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem.set_u32(0x0106_c2e0, THIRD);
    e.mem
        .set_u64(0x0109_9ee0, f64::from(f32::from_bits(THIRD)).to_bits());
    // `SSE2_AVAILABLE`, for the `_ftol2_sse` the basis reaches.
    e.mem.set_u32(0x0127_0a6c, 1);
    // The `double` `-FLT_MAX` the transform parts are compared with.
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    // The invalid scale, the invalid translation and rotation, and the class's RTTI record.
    e.mem.set_u32(0x0109_6b8c, LOWEST);
    words(e, 0x011a_8400, &[0x1111_0001, 0x1111_0002, 0x1111_0003]);
    words(
        e,
        0x011f_3704,
        &[0x2222_0001, 0x2222_0002, 0x2222_0003, 0x2222_0004],
    );
    words(e, 0x011f_3fe4, &[0x5151_0001]);
    // The three handle labels.
    words(e, 0x0109_96bc, &[0x7171_00bc]);
    words(e, 0x0109_96ac, &[0x7171_00ac]);
    words(e, 0x0109_9698, &[0x7171_0098]);
    // `FastNormalize`'s centre, limits, slope and base.
    let center = f64::from_bits(0x3fee_b0ab_2000_0000);
    e.mem.set_u64(0x0109_9680, center.to_bits());
    e.mem.set_u64(0x0109_9690, 0x3fed_496a_a000_0000);
    e.mem.set_u32(0x0109_9688, 0x3f26_f151);
    e.mem
        .set_u32(0x011f_3fec, ((-0.5 * center.powf(-1.5)) as f32).to_bits());
    e.mem
        .set_u32(0x011f_3ff0, ((1.0 / center.sqrt()) as f32).to_bits());
}

// ---- The channel getters and setters ----

#[test]
fn dimension_by_channel() {
    Diff::new(entry!(
        0x00a4_fde0,
        bspline_transform::get_dimension(Ptr, u16) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x1000]),
        Input::Of(&[0, 1, 2, 3, 4, 0x1_0000, 0xffff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn degree_by_channel() {
    Diff::new(entry!(
        0x00a4_fe20,
        bspline_transform::get_degree(Ptr, u16) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x1000]),
        Input::Of(&[0, 1, 2, 3, 4, 0x1_0000, 0xffff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn control_handle_by_channel() {
    Diff::new(entry!(
        0x00a4_fe50,
        bspline_transform::get_control_handle(Ptr, u16) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 0x1_0000, 0xffff])])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x48);
        words(e, this + 0x3c, &[7, 8, 9]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_control_handle_by_channel() {
    Diff::new(entry!(
        0x00a4_fe80,
        bspline_transform::set_control_handle(Ptr, u32, u16)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 7, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3, 4, 0x1_0000, 0xffff]),
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x4c);
        words(e, this, &[0x5555_5555; 19]);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The member copy, constructor and deleting destructor ----

#[test]
fn copy_members_copies_the_transform_and_handles() {
    Diff::new(entry!(
        0x00a4_fec0,
        bspline_transform::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_7fd0, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        for i in 0..18u32 {
            e.mem.set_u32(this + 4 * i, 0x7f80_0000 + i);
        }
        let clone = e.mem.alloc(0x48);
        words(e, clone, &[0x6666_6666; 18]);
        vec![this, clone, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_sets_the_vtable_transform_and_handles() {
    Diff::new(entry!(
        0x00a4_fff0,
        bspline_transform::constructor(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 0x11]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 0x22]),
        Input::Of(&[LOWEST, SNAN, NAN, ONE, 0]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_7f20, |_, _| Ret::default());
        e.mem.set_u32(0x0109_6b8c, case.word(5));
        let this = e.mem.alloc(0x48);
        words(e, this, &[0x5555_5555; 18]);
        vec![
            this,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructor_deletes_only_on_bit_0() {
    Diff::new(entry!(
        0x00a5_0070,
        bspline_transform::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_7f80, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The channel-posed test ----

#[test]
fn channel_posed_needs_no_control_points_and_a_set_part() {
    const CONTROL_POINTS: u32 = 0x0350_0000;
    Diff::new(entry!(
        0x00a5_0090,
        bspline_transform::get_channel_posed(Ptr, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0x1_0000]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .max_cases(400)
    .setup(|e, case| {
        world(e);
        e.register(CONTROL_POINTS, |e, a| e.mem.u32(a[0] + 0x48).into_ret());
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0xe0, CONTROL_POINTS);
        let this = e.mem.alloc(0x4c);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x48, case.word(1));
        let mask = case.word(2);
        for (i, part) in [0x1c, 0x2c, 0x38].iter().enumerate() {
            let word = if mask >> i & 1 != 0 {
                case.f32(3 + i).to_bits()
            } else {
                LOWEST
            };
            e.mem.set_u32(this + part, word);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The factory and clone ----

#[test]
fn clone_copies_the_transform_and_handles() {
    Diff::new(entry!(
        0x00a5_0110,
        bspline_transform::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_fff0])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.map(0, 0x100);
        e.register(0x00a5_7f20, |_, _| Ret::default());
        e.register(0x00a5_7fd0, |_, _| Ret::default());
        if case.word(0) == 1 {
            e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x48);
        for i in 0..18u32 {
            e.mem.set_u32(this + 4 * i, 0x1000_0000 + i);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn factory_constructs_an_empty_interpolator() {
    Diff::new(entry!(
        0x00a5_0180,
        bspline_transform::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_fff0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_7f20, |_, _| Ret::default());
        if case.word(0) == 1 {
            e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        }
        vec![]
    })
    .run()
    .assert_same();
}

// ---- The equality ----

/// `NiQuaternion`'s equality: the four words at the two pointers equal.
fn quaternion_equal(e: &mut Engine, a: &[u32]) -> Ret {
    let equal = (0..4).all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i));
    u32::from(equal).into_ret()
}

#[test]
fn equality_needs_base_transform_and_handles() {
    Diff::new(entry!(
        0x00a5_01b0,
        bspline_transform::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0xffff_ffff, 0, 4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c]),
        Input::Of(&[0xffff_ffff, 0x3c, 0x40, 0x44]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(0x00a5_7e90, move |_, _| answer.into_ret());
        e.register(0x00a9_2660, quaternion_equal);
        let this = e.mem.alloc(0x48);
        let other = e.mem.alloc(0x48);
        for i in 0..18u32 {
            let w = 0x1000_0000 + i;
            e.mem.set_u32(this + 4 * i, w);
            e.mem.set_u32(other + 4 * i, w);
        }
        let differ = case.word(1);
        if differ != 0xffff_ffff {
            let at = other + 0x1c + differ;
            let w = e.mem.u32(at) ^ 0x8000_0000;
            e.mem.set_u32(at, w);
        }
        let handle = case.word(2);
        if handle != 0xffff_ffff {
            e.mem.set_u32(other + handle, 0xdead_beef);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---- The transform Update ----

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
    for (word, play) in [
        (engine_core::typed::OTHER_THREADS, false),
        (engine_core::typed::MAIN_THREAD, true),
    ] {
        PLAY.with(|p| p.set(play));
        test(word);
        PLAY.with(|p| p.set(false));
    }
}

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// Floats a test sweeps.
const SWEPT6: [Input; 6] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(THIRD),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
];

/// A spline's data (`NiBSplineData`, 0x18 bytes): float control points (from the case's floats
/// at `f`) and compact ones (a pseudo-random run of `i16`s), 80 of each.
fn spline_data(e: &mut Engine, case: &Case, f: usize) -> u32 {
    let points = e.mem.alloc(4 * 80);
    let compact = e.mem.alloc(2 * 80);
    let mut seed = 0x9e37_79b9u32 ^ case.word(0);
    for k in 0..80u32 {
        e.mem
            .set_u32(points + 4 * k, bits(case, f + (k as usize) % 6));
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        e.mem.set_u16(compact + 2 * k, (seed >> 16) as u16);
    }
    block(e, 0x18, &[0x0109_9e54, 1, points, compact, 80, 80])
}

/// A basis (`NiBSplineBasis<float,3>`, 0x20 bytes) of `quantity` control points whose last time
/// is `last`.
fn basis(e: &mut Engine, quantity: u32, last: u32) -> u32 {
    block(
        e,
        0x20,
        &[
            quantity,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            last,
            1,
            4,
        ],
    )
}

/// A basis data (`NiBSplineBasisData`, 0x28 bytes) holding [`basis`], never computed.
fn basis_data(e: &mut Engine, quantity: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    let b = basis(e, quantity, 0x7777_7777);
    for k in 0..8 {
        let w = e.mem.u32(b + 4 * k);
        e.mem.set_u32(d + 8 + 4 * k, w);
    }
    d
}

#[test]
fn update_evaluates_the_channels_and_keeps_the_time() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_0200,
            bspline_transform::update(Ptr, f32, u32, Ptr) -> bool
        ))
        .family(&ANIMATION)
        .family(&ANIM_KEYS)
        .goes_by_address(&[0x00ec_62c0])
        .ignore_calls(&[0x00a6_2660, 0x00a8_9650])
        .allow_nan_payloads()
        .max_calls(MAX_CALLS)
        .float_sweep(FLOAT_SWEEP)
        .inputs(&inputs(&[
            &[
                Input::Of(&[ONE, QUARTER, 0x3fa0_0000, NAN, 0x4000_0000]),
                Input::Of(&[ONE, HALF, 0, 0xbf80_0000]),
                Input::Of(&[0, 1, 2, 4, 7]),
                Input::Of(&[0, 1]),
                Input::Of(&[7, 10, 6, 5, 4]),
            ],
            &SWEPT6,
        ]))
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let data = spline_data(e, c, 5);
            let bd = basis_data(e, c.word(4));
            let o = e.mem.alloc(0x48);
            words(e, o, &[0x5555_0000; 18]);
            e.mem.set_u32(o + 8, c.word(1));
            e.mem.set_u32(o + 0xc, 0);
            e.mem.set_u32(o + 0x10, 0x4000_0000);
            e.mem.set_u32(o + 0x14, data);
            e.mem.set_u32(o + 0x18, bd);
            let transform: [u32; 8] = if c.word(3) == 1 {
                [LOWEST; 8]
            } else {
                core::array::from_fn(|i| bits(c, 5 + i % 6))
            };
            words(e, o + 0x1c, &transform);
            let handle = |bit: u32, h: u32| if c.word(2) & bit != 0 { 0xffff } else { h };
            words(e, o + 0x3c, &[handle(1, 0), handle(2, 3), handle(4, 7)]);
            let out = block(e, 0x20, &[0x6666_6666; 8]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The binary load and save ----

#[test]
fn save_binary_writes_the_transform_and_handles() {
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(
        0x00a5_03e0,
        bspline_transform::save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 4]),
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_8160, |_, _| Ret::default());
        e.register(0x00a3_8b60, |_, _| Ret::default());
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer + 4, case.word(1));
        e.mem.set_u32(writer + 0xc, WRITE);
        let answer = case.word(0);
        e.register_double(WRITE, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            answer.into_ret()
        });
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x250, writer);
        let this = e.mem.alloc(0x48);
        for i in 0..18u32 {
            e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_transform_and_three_handles() {
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a5_0470,
        bspline_transform::load_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 4]),
        Input::Of(&[0, 0x10, 0xffff_fff0]),
        Input::Of(&[0, 4, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_8080, |_, _| Ret::default());
        e.register(0x00a3_8bb0, |_, _| Ret::default());
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 4, case.word(1));
        e.mem.set_u32(input + 8, READ);
        let answer = case.word(0);
        let fill = case.word(2);
        e.register_double(READ, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            e.mem.set_u32(a[1], fill ^ a[1]);
            answer.into_ret()
        });
        let stream = e.mem.alloc(0x250);
        e.mem.set_u32(stream + 0x24c, input);
        let this = e.mem.alloc(0x48);
        for i in 0..18u32 {
            e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

// ---- The viewer strings ----

#[test]
fn viewer_strings_add_name_transform_and_handles() {
    const PARENT: u32 = 0x00a5_8200;
    const QUAT: u32 = 0x00a3_8cb0;
    const NAME: u32 = 0x00a7_d330;
    const VALUE: u32 = 0x00a7_d510;
    const GROW: u32 = 0x0096_ad30;
    const SET_AT: u32 = 0x0096_ae90;
    Diff::new(entry!(
        0x00a5_0500,
        bspline_transform::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(PARENT, |_, _| Ret::default());
        e.register(QUAT, |_, _| Ret::default());
        e.register(NAME, |_, _| 0x7777_0001u32.into_ret());
        e.register(VALUE, |_, a| (0x7200_0000 + a[1]).into_ret());
        e.register(GROW, |_, _| Ret::default());
        e.register(SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa) + 1;
            e.mem.set_u16(a[0] + 0xa, size);
            e.mem.u32(a[2]).into_ret()
        });
        let this = e.mem.alloc(0x48);
        for i in 0..18u32 {
            e.mem.set_u32(this + 4 * i, 0x5555_0000 + i);
        }
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, case.word(1) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
