//! The differential test of every typed function of the animation keys family
//! (`engine_typed::anim_keys`) against its translation: here because the translations live in the part
//! crates, and this crate registers them all. Quaternions and key arrays are filled from the case's
//! floats; the exe's constants these functions read are written at their addresses.
//!
//! What stands in: a key type's interpolation function the family does not know (a stand-in past
//! `.text` in a table slot; it writes what it was handed, so the call shows). The tables otherwise hold
//! the exe's functions, and everything runs translated on one side and native on the other.
//!
//! The maths is native at the running thread's precision (`f32` on main, `f64` on the AI threads), so
//! every comparison is bit for bit, NaN payloads aside, under both control words: under the other
//! threads' (53-bit precision) on every input; under the main thread's (24-bit precision, where the
//! exe keeps the x87 exponent range and `f32` does not) on the values these functions get in play
//! ([`in_play`]: a magnitude far from overflow and underflow).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, Value};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::anim_keys::{self, quaternion, rot_keys, run_00a2bde0};

/// The interpolation function's stand-in (past `.text`) and the table of the key types' functions.
const INTERPOLATE: u32 = 0x00ff_3000;
const INTERPOLATIONS: u32 = 0x011f_3cc0;
const FLOAT_SWEEP: usize = 64;

/// Eight floats, each swept.
const FLOATS8: [Input; 8] = [Input::F32; 8];

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// The exe's constants: 0.0 and -1.0 (the rotation keys' sign test and clamp), 0.5 (`Slerp`'s
/// mirror), 2.0 and 3.0 (doubles: the Hermite value's), the correction's two factors (doubles),
/// `-FLT_MAX` as a double (the lowest time), `FastNormalize`'s constants.
fn constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0102_4000,
        0x0109_9000,
        0x0109_c000,
        0x011f_3000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    // `FastNormalize`'s centre and limits (doubles holding floats, and a float), and the slope and base
    // the static initialiser works out (here those of 1 / sqrt around the centre).
    let center = f64::from_bits(0x3fee_b0ab_2000_0000);
    e.mem.set_u64(0x0109_9680, center.to_bits());
    e.mem.set_u64(0x0109_9690, 0x3fed_496a_a000_0000);
    e.mem.set_u32(0x0109_9688, 0x3f26_f151);
    e.mem
        .set_u32(0x011f_3fec, ((-0.5 * center.powf(-1.5)) as f32).to_bits());
    e.mem
        .set_u32(0x011f_3ff0, ((1.0 / center.sqrt()) as f32).to_bits());
    e.mem.set_u32(0x0101_1d78, 0.0f32.to_bits());
    e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_u64(0x0109_c9d8, 0x3fea_545a_2000_0000);
    e.mem.set_u64(0x0109_c9d0, 0x3fe2_bc5a_2000_0000);
}

/// The stand-in interpolation function, in the rotation table for key types 1 and 4.
fn stand_ins(e: &mut Engine) {
    e.register(INTERPOLATE, |e, a| {
        for (i, w) in [a[0], a[1], a[2], 1.0f32.to_bits()].into_iter().enumerate() {
            e.mem.set_u32(a[3] + 4 * i as u32, w);
        }
        Ret::default()
    });
    for key_type in [1u32, 4] {
        e.mem.set_u32(INTERPOLATIONS + 4 * key_type, INTERPOLATE);
    }
}

/// A quaternion of the case's floats `first..first + 4`.
fn quaternion_of(e: &mut Engine, case: &Case, first: usize) -> u32 {
    let q = e.mem.alloc(0x10);
    for i in 0..4 {
        e.mem
            .set_u32(q + 4 * i as u32, case.f32(first + i).to_bits());
    }
    q
}

/// `count` rotation keys of `size` bytes (room for 12): key `k`'s time `0.25 + k (1 + k spread)`
/// (`k + 0.25` with no spread; with a spread the spans differ and are no powers of two, so the
/// ratio's division rounds), its quaternion from the case's eight floats at `first` (in turn, so
/// neighbours differ), every third key's negated (so neighbours fall in both hemispheres), and the
/// rest of a key's bytes a pattern of its own (so a copy of them shows).
fn rot_keys_of(e: &mut Engine, case: &Case, first: usize, size: u32, spread: f32) -> u32 {
    let keys = e.mem.alloc(size * 12);
    for k in 0..12u32 {
        let key = keys + k * size;
        let time = 0.25 + k as f32 * (1.0 + k as f32 * spread);
        e.mem.set_u32(key, time.to_bits());
        for j in 0..4u32 {
            let float = case.f32(first + ((k * 4 + j) % 8) as usize).to_bits();
            let sign = if k % 3 == 2 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(key + 4 + 4 * j, float ^ sign);
        }
        for offset in (0x14..size).step_by(4) {
            e.mem.set_u32(key + offset, 0x5a00_0000 | (k << 8) | offset);
        }
    }
    keys
}

/// What every test adds to its comparison: the family and the float sweep.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&anim_keys::ANIM_KEYS).float_sweep(FLOAT_SWEEP)
    }
}

/// The case's floats as these functions get them in play: a quaternion's components, a parameter
/// and a cosine from 2^-8 to 1 in magnitude (the float's sign and mantissa kept, its exponent
/// folded into that range); zeros, infinities and NaNs as they come.
fn in_play(case: &Case) -> Case {
    let fold = |bits: u32| {
        let exponent = (bits >> 23) & 0xff;
        if exponent == 0xff || bits & 0x7fff_ffff == 0 {
            return bits;
        }
        (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
    };
    Case(
        case.0
            .iter()
            .map(|v| match *v {
                Value::F32(b) => Value::F32(fold(b)),
                other => other,
            })
            .collect(),
    )
}

/// The case as a setup reads it: its floats [`in_play`] or as they came.
fn case_of(case: &Case, play: bool) -> Case {
    if play {
        in_play(case)
    } else {
        case.clone()
    }
}

// ---- The quaternion ----

#[test]
fn anim_keys_from_floats() {
    // The four floats.
    Diff::new(entry!(
        0x00a6_db50,
        quaternion::from_floats(Ptr<_>, f32, f32, f32, f32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        let q = e.mem.alloc(0x10);
        let mut words = vec![q];
        words.extend((0..4).map(|i| case.f32(i).to_bits()));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn anim_keys_negate() {
    // The quaternion's floats; the result apart from it or over it.
    Diff::new(entry!(
        0x00a6_dbd0,
        quaternion::negate(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&inputs(&[&FLOATS8[..4], &[Input::Of(&[0, 1])]]))
    .setup(|e, case| {
        let q = quaternion_of(e, case, 0);
        let result = if case.word(4) == 1 {
            q
        } else {
            e.mem.alloc(0x10)
        };
        vec![q, result]
    })
    .run()
    .assert_same();
}

/// The correction's words: the parameter and the cosine, as they came or [`in_play`].
fn counter_warp_words(e: &mut Engine, case: &Case, play: bool) -> Vec<u32> {
    let case = case_of(case, play);
    constants(e);
    vec![case.f32(0).to_bits(), case.f32(1).to_bits()]
}

#[test]
fn anim_keys_counter_warp() {
    // The parameter; the cosine. Under the other threads' control word on every input, under the
    // main thread's in play; bit for bit on both.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a6_dc30,
            quaternion::counter_warp(f32, f32) -> f64
        ))
        .common()
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&[Input::F32, Input::F32])
        .setup(move |e, case| counter_warp_words(e, case, play))
        .run()
        .assert_same();
    }
}

/// `Slerp`'s inputs: the parameter; the result apart, over p or over q; p's and q's floats.
fn slerp_inputs() -> Vec<Input> {
    inputs(&[&[Input::F32, Input::Of(&[0, 1, 2])], &FLOATS8])
}

/// `Slerp`'s words, its floats as they came or [`in_play`].
fn slerp_words(e: &mut Engine, case: &Case, play: bool) -> Vec<u32> {
    let case = &case_of(case, play);
    constants(e);
    stand_ins(e);
    let p = quaternion_of(e, case, 2);
    let q = quaternion_of(e, case, 6);
    let result = match case.word(1) {
        1 => p,
        2 => q,
        _ => e.mem.alloc(0x10),
    };
    vec![result, case.f32(0).to_bits(), p, q]
}

#[test]
fn anim_keys_slerp() {
    // Under the other threads' control word on every input, under the main thread's in play; bit
    // for bit on both. The typed version does the parameter correction and `FastNormalize` in place.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a6_e330,
            quaternion::slerp(Ptr<_>, f32, Ptr<_>, Ptr<_>)
        ))
        .common()
        .ignore_calls(&[0x00a6_dc30, 0x00a4_ff00])
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&slerp_inputs())
        .setup(move |e, case| slerp_words(e, case, play))
        .run()
        .assert_same();
    }
}

// ---- The rotation keys ----

#[test]
fn anim_keys_prepare() {
    // The count; the key size (only its low byte counts); the keys' floats.
    Diff::new(entry!(0x00a2_8ab0, rot_keys::prepare(Ptr, u32, u8)))
        .common()
        .inputs(&inputs(&[
            &[
                Input::Of(&[5, 1, 2, 3, 4, 8, 9]),
                Input::Of(&[0x14, 0x24, 0x0001_0014]),
            ],
            &FLOATS8,
        ]))
        .setup(|e, case| {
            constants(e);
            let keys = rot_keys_of(e, case, 2, case.word(1) & 0xff, 0.0);
            vec![keys, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The times `GenInterp` is tried at, as float bits, around the keys (key `k` at `k + 0.25`): between
/// two keys (6.0 and 7.0: from the last index 3 the unrolled search finds them at its third and
/// fourth step), on a key (3.25, 4.25: the restart's and the search's compares at equality), before
/// the second key and before the first (1.0, -1.0), past key 8 (8.5, 20.0: with 9 keys the search
/// runs off the end) and NaN.
const KEY_TIMES: &[u32] = &[
    0x40c0_0000, // 6.0
    0x40e0_0000, // 7.0
    0x4050_0000, // 3.25
    0x4088_0000, // 4.25
    0x3f80_0000, // 1.0
    0x4108_0000, // 8.5
    0x41a0_0000, // 20.0
    0xbf80_0000, // -1.0
    0x7fc0_0000, // NaN
];

/// `GenInterp`'s inputs: the time ([`KEY_TIMES`], or `swept`, a swept float); at -FLT_MAX instead or
/// not; the key type (1, or 4: the whole array); the count (9 first: the last index 3 then finds
/// 6.0 in the unrolled search; 2 with the last index 3 loads no later key, so the ratio's next time
/// is the 0.0 the exe leaves); the last index (3, a cached one, first; 0 restarts nothing, 8 past
/// 6.0 restarts at key 0); the key size; the keys' floats.
fn gen_interp_inputs(swept: bool) -> Vec<Input> {
    let time = if swept {
        Input::F32
    } else {
        Input::Of(KEY_TIMES)
    };
    inputs(&[
        &[
            time,
            Input::Of(&[0, 1]),
            Input::Of(&[1, 4]),
            Input::Of(&[9, 1, 2, 5, 6]),
            Input::Of(&[3, 0, 1, 5, 8]),
            Input::Of(&[0x14, 0x24]),
        ],
        &FLOATS8,
    ])
}

/// `GenInterp`'s words: with the keys at `k + 0.25`, or (`swept`) spread apart, so that the ratio's
/// division rounds.
fn gen_interp_words(e: &mut Engine, case: &Case, swept: bool) -> Vec<u32> {
    constants(e);
    stand_ins(e);
    let size = case.word(5);
    let spread = if swept { 0.125 } else { 0.0 };
    let keys = rot_keys_of(e, case, 6, size, spread);
    let last = e.mem.alloc(4);
    e.mem.set_u32(last, case.word(4));
    let result = e.mem.alloc(0x10);
    let time = if case.word(1) == 1 {
        f32::MIN
    } else if swept {
        case.f32(0)
    } else {
        f32::from_bits(case.word(0))
    };
    vec![
        result,
        time.to_bits(),
        keys,
        case.word(2),
        case.word(3),
        last,
        size,
    ]
}

#[test]
fn anim_keys_gen_interp() {
    // Every edge of the key search, bit for bit under both control words (the keys' floats are only
    // copied, the ratio is the stand-in's to hand on).
    Diff::new(entry!(
        0x00a2_8740,
        rot_keys::gen_interp(Ptr<_>, f32, Ptr, u32, u32, Ptr, u8) -> Ptr<_>
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&gen_interp_inputs(false))
    .setup(|e, case| gen_interp_words(e, case, false))
    .run()
    .assert_same();
}

#[test]
fn anim_keys_gen_interp_ratio() {
    // The ratio, at swept times with the keys spread apart, bit for bit under both control words:
    // on the main thread the exe rounds the time's and the span's differences to 24 bits before it
    // divides, as the native `f32` arithmetic does.
    Diff::new(entry!(
        0x00a2_8740,
        rot_keys::gen_interp(Ptr<_>, f32, Ptr, u32, u32, Ptr, u8) -> Ptr<_>
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&gen_interp_inputs(true))
    .setup(|e, case| gen_interp_words(e, case, true))
    .run()
    .assert_same();
}

// ---- The float and position keys, the key types' functions, Squad and FastNormalize ----

/// The stand-ins a table slot holds where the family knows no function: one writes a word of what it
/// was handed into the float result, one three words into the point.
const FLOAT_STAND_IN: u32 = 0x00ff_3100;
const POINT_STAND_IN: u32 = 0x00ff_3200;
/// The tables of the key types' functions: float, position, rotation.
const FLOAT_TABLE: u32 = 0x011f_3c90;
const POINT_TABLE: u32 = 0x011f_3ca8;
const ROTATION_TABLE: u32 = 0x011f_3cc0;
/// What the family does in place where a translation calls by address: the float keys' functions
/// (with the empty one, the blend and the Hermite value they call), the position keys', the rotation
/// keys' (with the constructor, `Slerp`, its correction, `FastNormalize` and the quadrangle
/// interpolation).
const FLOAT_IN_PLACE: [u32; 7] = [
    0x00a2_9680,
    0x00a2_a560,
    0x00a4_2050,
    0x00a2_6fe0,
    0x00a4_2070,
    0x00a2_c610,
    0x00a2_d200,
];
const POINT_IN_PLACE: [u32; 4] = [0x00a2_7470, 0x00a2_a7f0, 0x00a2_7c80, 0x00a2_af70];
const ROTATION_IN_PLACE: [u32; 10] = [
    0x00a2_86e0,
    0x00a6_db50,
    0x00a2_ab90,
    0x00a6_e330,
    0x00a6_dc30,
    0x00a4_ff00,
    0x00a2_8d90,
    0x00a2_bc60,
    0x00a6_e430,
    0x00a2_cf20,
];
/// What the rotation keys' Bezier and TCB functions do in place (the linear one the last three).
const SQUAD_IN_PLACE: [u32; 4] = [0x00a6_e430, 0x00a6_e330, 0x00a6_dc30, 0x00a4_ff00];
/// The key sizes per key type: what each type's function reads (float: value +4, Bezier tangents +8
/// and +0xc, TCB tangents +0x14 and +0x18; position: point +4, Bezier tangent and coefficients +0x1c,
/// +0x28, +0x34, TCB +0x28, +0x34, +0x40; rotation: quaternion +4, Bezier intermediate +0x14, TCB
/// tangents +0x20 and +0x30).
const FLOAT_SIZES: [u32; 6] = [8, 8, 0x10, 0x1c, 8, 8];
const POINT_SIZES: [u32; 6] = [0x10, 0x10, 0x40, 0x4c, 0x10, 0x10];
const ROTATION_SIZES: [u32; 6] = [0x14, 0x14, 0x24, 0x40, 0x14, 0x14];
/// Times against keys at `0.25 + k (1 + k / 8)` (0.25, 1.375, 2.75, ... 26.375 for key 11): between
/// keys, before the first, on the first, on key 2, on the last, past the end, NaN, -FLT_MAX, negative.
const SPREAD_TIMES: &[u32] = &[
    0x3f80_0000, // 1.0
    0x0000_0000, // 0.0
    0x3e80_0000, // 0.25, key 0
    0x4030_0000, // 2.75, key 2
    0x40a0_0000, // 5.0
    0x4110_0000, // 9.0
    0x41d3_0000, // 26.375, key 11
    0x41f0_0000, // 30.0
    0x7fc0_0000, // NaN
    0xff7f_ffff, // -FLT_MAX
    0xbf80_0000, // -1.0
];
/// Ratios a key type's function is handed: inside, at the ends, past them, NaN.
const RATIOS: &[u32] = &[
    0x3f00_0000, // 0.5
    0x0000_0000, // 0
    0x3f80_0000, // 1.0
    0x3eaa_aaab, // 1/3
    0x3f7f_ffff, // just below 1
    0x3fc0_0000, // 1.5
    0xbe80_0000, // -0.25
    0x7fc0_0000, // NaN
];
/// Eight floats each swept along by the float sweep, plain in the ordinary cases (distinct values
/// with low bits, so every product rounds).
const SWEPT8: [Input; 8] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(0x3eaa_aaab),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
    Input::F32Swept(0x40a0_0000),
    Input::F32Swept(0xbfb3_3333),
];

/// The case's float `i`, [`in_play`] or as it came.
fn float_of(case: &Case, i: usize, play: bool) -> u32 {
    case_of(case, play).f32(i).to_bits()
}

/// The exe's functions in the three tables, the stand-ins in the float and position rows' slot 4 (and
/// the position row's 5), the rotation row's 4 (the Euler keys) the rotation stand-in; the zero point
/// the empty position interpolation copies (distinct words, so the copy shows).
fn tables(e: &mut Engine) {
    constants(e);
    stand_ins(e);
    e.register(FLOAT_STAND_IN, |e, a| {
        e.mem.set_u32(a[3], a[0] ^ a[1]);
        Ret::default()
    });
    e.register(POINT_STAND_IN, |e, a| {
        for (i, w) in [a[0], a[1], a[2]].into_iter().enumerate() {
            e.mem.set_u32(a[3] + 4 * i as u32, w);
        }
        Ret::default()
    });
    let rows: [(u32, [u32; 6]); 3] = [
        (
            FLOAT_TABLE,
            [
                0x00a2_9680,
                0x00a2_a560,
                0x00a2_6fe0,
                0x00a2_c610,
                FLOAT_STAND_IN,
                0x00a2_d200,
            ],
        ),
        (
            POINT_TABLE,
            [
                0x00a2_7470,
                0x00a2_a7f0,
                0x00a2_7c80,
                0x00a2_af70,
                POINT_STAND_IN,
                POINT_STAND_IN,
            ],
        ),
        (
            ROTATION_TABLE,
            [
                0x00a2_86e0,
                0x00a2_ab90,
                0x00a2_8d90,
                0x00a2_bc60,
                INTERPOLATE,
                0x00a2_cf20,
            ],
        ),
    ];
    for (row, words) in rows {
        for (i, w) in (0u32..).zip(words) {
            e.mem.set_u32(row + 4 * i, w);
        }
    }
    for (i, w) in (0u32..).zip([0x3f00_0000u32, 0xbf80_0000, 0x4000_0000]) {
        e.mem.set_u32(0x011f_426c + 4 * i, w);
    }
}

/// 14 keys of `size` bytes (room past the 12 a search may reach): key `k`'s time `0.25 + k (1 + k /
/// 8)`, every word after it one of the case's eight floats from `first` in turn ([`in_play`] or as they
/// came).
fn spread_keys(e: &mut Engine, case: &Case, first: usize, size: u32, play: bool) -> u32 {
    let keys = e.mem.alloc(size * 14);
    let mut n = 0usize;
    for k in 0..14u32 {
        let key = keys + k * size;
        let time = 0.25 + k as f32 * (1.0 + k as f32 / 8.0);
        e.mem.set_u32(key, time.to_bits());
        for offset in (4..size).step_by(4) {
            e.mem
                .set_u32(key + offset, float_of(case, first + n % 8, play));
            n += 3;
        }
    }
    keys
}

/// A `GenInterp`'s inputs: the time, the key type (from `types`), the count, the last index, the
/// eight floats.
fn gen_inputs(types: &'static [u32]) -> Vec<Input> {
    inputs(&[
        &[
            Input::Of(SPREAD_TIMES),
            Input::Of(types),
            Input::Of(&[12, 1, 2, 5]),
            Input::Of(&[0, 4, 11]),
        ],
        &SWEPT8,
    ])
}

/// A `GenInterp`'s words after the result (if any): time, keys, type, count, last index, key size.
fn gen_words(e: &mut Engine, case: &Case, sizes: &[u32; 6], play: bool) -> Vec<u32> {
    tables(e);
    let key_type = case.word(1);
    let size = sizes[key_type as usize];
    let keys = spread_keys(e, case, 4, size, play);
    let last = e.mem.alloc(4);
    e.mem.set_u32(last, case.word(3));
    vec![case.word(0), keys, key_type, case.word(2), last, size]
}

#[test]
fn anim_keys_float_gen_interp() {
    // Every edge of the search with each key type the table has (1 linear, 2 Bezier, 3 TCB, 5 step,
    // 0 none, 4 a function the family does not know), bit for bit: under the other threads' control
    // word on every input, under the main thread's in play.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a2_6b40,
            anim_keys::float_keys::gen_interp(f32, Ptr, u32, u32, Ptr, u8) -> f64
        ))
        .common()
        .ignore_calls(&FLOAT_IN_PLACE)
        .control_words(&[word])
        .allow_nan_payloads()
        .max_cases(800)
        .inputs(&gen_inputs(&[1, 2, 3, 5, 0, 4]))
        .setup(move |e, case| gen_words(e, case, &FLOAT_SIZES, play))
        .run()
        .assert_same();
    }
}

#[test]
fn anim_keys_pos_gen_interp() {
    // As the float keys: 1 linear, 2 Bezier, 3 TCB, 0 none, 4 a function the family does not know.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a2_7490,
            anim_keys::pos_keys::gen_interp(Ptr, f32, Ptr, u32, u32, Ptr, u8) -> Ptr
        ))
        .common()
        .ignore_calls(&POINT_IN_PLACE)
        .control_words(&[word])
        .allow_nan_payloads()
        .max_cases(800)
        .inputs(&gen_inputs(&[1, 2, 3, 0, 4]))
        .setup(move |e, case| {
            let mut words = gen_words(e, case, &POINT_SIZES, play);
            words.insert(0, e.mem.alloc(0xc));
            words
        })
        .run()
        .assert_same();
    }
}

#[test]
fn anim_keys_rot_gen_interp_in_place() {
    // The rotation keys with the exe's functions in the table (1 linear, 2 Bezier, 3 TCB, 5 step, 0
    // the identity; 4 the Euler keys, the stand-in), which the typed version does in place.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a2_8740,
            rot_keys::gen_interp(Ptr<_>, f32, Ptr, u32, u32, Ptr, u8) -> Ptr<_>
        ))
        .common()
        .ignore_calls(&ROTATION_IN_PLACE)
        .control_words(&[word])
        .allow_nan_payloads()
        .max_cases(800)
        .inputs(&gen_inputs(&[1, 2, 3, 5, 0, 4]))
        .setup(move |e, case| {
            let mut words = gen_words(e, case, &ROTATION_SIZES, play);
            words.insert(0, e.mem.alloc(0x10));
            words
        })
        .run()
        .assert_same();
    }
}

/// A key type's function's inputs: the ratio; which of the result's places (fresh, or over the second
/// key's first words); the eight floats.
fn function_inputs() -> Vec<Input> {
    inputs(&[&[Input::Of(RATIOS), Input::Of(&[0, 1])], &SWEPT8])
}

/// A key type's function's words: the ratio, two keys of `size` bytes from the case's floats
/// ([`in_play`] for the main thread), the result (fresh, or the second key's +4).
fn function_words(e: &mut Engine, case: &Case, size: u32, play: bool) -> Vec<u32> {
    tables(e);
    let keys = spread_keys(e, case, 2, size, play);
    let result = if case.word(1) == 1 {
        keys + size + 4
    } else {
        e.mem.alloc(0x10)
    };
    vec![case.word(0), keys, keys + size, result]
}

/// The two control words each key type's function runs under, the main thread's with the floats in
/// play.
const BOTH: [(u16, bool); 2] = [(OTHER_THREADS, false), (MAIN_THREAD, true)];

/// What one key type's function's comparison adds: its keys of `size` bytes, the callees it does in
/// place, the control word `word` with the floats in play when `play`.
trait KeyFunction {
    fn key_function(self, size: u32, in_place: &'static [u32], word: u16, play: bool) -> Diff;
}

impl KeyFunction for Diff {
    fn key_function(self, size: u32, in_place: &'static [u32], word: u16, play: bool) -> Diff {
        self.common()
            .ignore_calls(in_place)
            .control_words(&[word])
            .allow_nan_payloads()
            .inputs(&function_inputs())
            .setup(move |e, case| function_words(e, case, size, play))
    }
}

#[test]
fn anim_keys_float_functions() {
    use anim_keys::float_keys;
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_a560, float_keys::linear(f32, Ptr, Ptr, Ptr)))
            .key_function(8, &[0x00a4_2050], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_6fe0, float_keys::bezier(f32, Ptr, Ptr, Ptr)))
            .key_function(0x10, &[0x00a4_2070], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_c610, float_keys::tcb(f32, Ptr, Ptr, Ptr)))
            .key_function(0x1c, &[0x00a4_2070], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_d200, float_keys::step(f32, Ptr, Ptr, Ptr)))
            .key_function(8, &[], word, play)
            .run()
            .assert_same();
    }
}

#[test]
fn anim_keys_pos_functions() {
    use anim_keys::pos_keys;
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_7470, pos_keys::none(f32, Ptr, Ptr, Ptr)))
            .key_function(0x10, &[], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_a7f0, pos_keys::linear(f32, Ptr, Ptr, Ptr)))
            .key_function(0x10, &[], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_7c80, pos_keys::bezier(f32, Ptr, Ptr, Ptr)))
            .key_function(0x40, &[], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_af70, pos_keys::tcb(f32, Ptr, Ptr, Ptr)))
            .key_function(0x4c, &[], word, play)
            .run()
            .assert_same();
    }
}

#[test]
fn anim_keys_rot_functions() {
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_86e0, rot_keys::identity(f32, Ptr, Ptr, Ptr)))
            .key_function(0x14, &[0x00a6_db50], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_ab90, rot_keys::linear(f32, Ptr, Ptr, Ptr) -> u32))
            .key_function(0x14, &SQUAD_IN_PLACE[1..], word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_8d90, rot_keys::bezier(f32, Ptr, Ptr, Ptr)))
            .key_function(0x24, &SQUAD_IN_PLACE, word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_bc60, rot_keys::tcb(f32, Ptr, Ptr, Ptr) -> u32))
            .key_function(0x40, &SQUAD_IN_PLACE, word, play)
            .run()
            .assert_same();
    }
    for (word, play) in BOTH {
        Diff::new(entry!(0x00a2_cf20, rot_keys::step(f32, Ptr, Ptr, Ptr)))
            .key_function(0x14, &[], word, play)
            .run()
            .assert_same();
    }
}

#[test]
fn anim_keys_lerp_and_hermite() {
    // The floats as they come under the other threads' word, in play under the main thread's.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a4_2050,
            anim_keys::float_keys::lerp(f32, f32, f32) -> f64
        ))
        .common()
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&[Input::F32, Input::F32, Input::F32])
        .setup(move |e, case| {
            constants(e);
            (0..3).map(|i| float_of(case, i, play)).collect()
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00a4_2070,
            anim_keys::float_keys::hermite(f32, f32, f32, f32, f32) -> f64
        ))
        .common()
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&[Input::F32; 5])
        .setup(move |e, case| {
            constants(e);
            (0..5).map(|i| float_of(case, i, play)).collect()
        })
        .run()
        .assert_same();
    }
}

#[test]
fn anim_keys_fast_normalize() {
    // The four floats, each varied and all swept: a unit quaternion's length takes two Newton steps,
    // a longer one one, past the second limit none.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(0x00a4_ff00, quaternion::fast_normalize(Ptr)))
            .common()
            .control_words(&[word])
            .allow_nan_payloads()
            .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
            .setup(move |e, case| {
                constants(e);
                let q = e.mem.alloc(0x10);
                for i in 0..4u32 {
                    e.mem.set_u32(q + 4 * i, float_of(case, i as usize, play));
                }
                vec![q]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn anim_keys_squad() {
    // The parameter; the result fresh or over p; the four quaternions' sixteen floats from the case's
    // eight (in turn).
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a6_e430,
            quaternion::squad(Ptr<_>, f32, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .common()
        .ignore_calls(&SQUAD_IN_PLACE[1..])
        .control_words(&[word])
        .allow_nan_payloads()
        .inputs(&inputs(&[&[Input::F32, Input::Of(&[0, 1])], &SWEPT8]))
        .setup(move |e, case| {
            constants(e);
            let quads: Vec<u32> = (0..4usize)
                .map(|k| {
                    let q = e.mem.alloc(0x10);
                    for j in 0..4usize {
                        let float = float_of(case, 2 + (k * 5 + j) % 8, play);
                        e.mem.set_u32(q + 4 * j as u32, float);
                    }
                    q
                })
                .collect();
            let result = if case.word(1) == 1 {
                quads[0]
            } else {
                e.mem.alloc(0x10)
            };
            let t = float_of(case, 0, play);
            vec![result, t, quads[0], quads[1], quads[2], quads[3]]
        })
        .run()
        .assert_same();
    }
}

// ---- The animation unit at 00a2bde0: the key tables, the TCB keys, start-up and exit ----

/// The memory manager's `Allocate` (an engine heap allocator that fails a 4-byte request, so the
/// zero-element arrays' failure branch runs) and `Deallocate`, the array constructor iterator,
/// the insert position search and `_memcpy`: stand-ins for the key array plumbing's callees.
fn bd_allocator(e: &mut Engine) {
    e.register(0x00aa_3e40, |e, a| {
        if a[1] == 4 {
            0u32.into_ret()
        } else {
            e.mem.alloc(a[1]).into_ret()
        }
    });
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x0040_1050, |_, _| Ret::default());
}

/// An input stream: its read function copies the words 1, 2, 3, ... into each destination and
/// answers 4 bytes, the stream's position advancing by it.
fn bd_input_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x300);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(input + 8, 0x0099_1000);
    let counter = e.mem.alloc(4);
    e.register_double(0x0099_1000, move |e, a| {
        let next = e.mem.u32(counter).wrapping_add(1);
        e.mem.set_u32(counter, next);
        e.mem.set_u32(a[1], next);
        4u32.into_ret()
    });
    stream
}

/// An output stream: its write function answers the size, the stream's position advancing by it.
fn bd_output_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x300);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x250, output);
    e.mem.set_u32(output + 0xc, 0x0341_0000);
    e.register_double(0x0341_0000, |_, a| a[2].into_ret());
    stream
}

/// `count` keys of `size` bytes: key `k`'s time is `k` as a float, the words after it from
/// `pattern` (cycled, xored with `k` so keys differ).
fn bd_keys(e: &mut Engine, count: u32, size: u32, pattern: &[u32]) -> u32 {
    let keys = e.mem.alloc((count * size).max(4));
    for k in 0..count {
        let key = keys + k * size;
        e.mem.set_u32(key, (k as f32).to_bits());
        for (i, word) in pattern
            .iter()
            .cycle()
            .take(((size - 4) / 4) as usize)
            .enumerate()
        {
            e.mem.set_u32(key + 4 + 4 * i as u32, word ^ (k << 8));
        }
    }
    keys
}

/// The exe's constants of the tangent maths: 0.5 and 2.0 as doubles, 0.5 as a float.
fn bd_constants(e: &mut Engine) {
    constants(e);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
}

/// The doubles of the quaternion helpers the rotation tangents call that are not this family's:
/// the logarithm, the exponential, the sum and the difference. Each answers its result buffer
/// (the family's own inverse, product and scaling run for real on both sides).
fn bd_quaternion_doubles(e: &mut Engine) {
    for address in [0x00a6_dc90, 0x00a8_8970] {
        e.register(address, |_, a| a[0].into_ret());
    }
    e.register(0x00a6_db70, |_, a| a[1].into_ret());
    e.register(0x00a6_dba0, |_, a| a[1].into_ret());
}

/// A reference-counted object with count `count`, its deleting function (vtable +4) a double.
fn bd_counted(e: &mut Engine, count: i32) -> u32 {
    let object = e.mem.alloc(8);
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(vtable + 4, 0x0342_0000);
    e.mem.set_i32(object + 4, count);
    object
}

/// A fixed string's data with count `count` 8 bytes before it.
fn bd_name(e: &mut Engine, count: i32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_i32(block, count);
    block + 8
}

/// The world of the animation node release: the empty fixed string at its address, the deleting
/// function and `InterlockedDecrement` (both doubles). Answers the empty string.
fn bd_node_world(e: &mut Engine) -> u32 {
    e.map(0x0109_b000, 0x1000);
    let empty = bd_name(e, 5);
    e.mem.set_u32(0x0109_b220, empty);
    e.register(0x0342_0000, |_, _| Ret::default());
    e.register(0x00fd_f1c4, |e, a| {
        let count = e.mem.i32(a[0]).wrapping_sub(1);
        e.mem.set_i32(a[0], count);
        (count as u32).into_ret()
    });
    empty
}

/// A registration test: the guard byte clear or set (the flag), the tables' page mapped.
trait BdRegistration {
    fn bd_registration(self, guard: u32) -> Diff;
}

impl BdRegistration for Diff {
    fn bd_registration(self, guard: u32) -> Diff {
        self.common().inputs(&[Input::Flag]).setup(move |e, case| {
            e.map(0x011f_3000, 0x1000);
            if case.word(0) == 1 {
                e.mem.set_u8(guard, 1);
            }
            vec![]
        })
    }
}

/// A key array's create test: the allocator and the key loader, a stream, the count.
fn bd_read_setup(loader: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        bd_allocator(e);
        e.register(loader, |_, _| Ret::default());
        let stream = bd_input_stream(e);
        vec![stream, case.word(0)]
    }
}

/// An array function's test: the allocator, the count.
fn bd_array_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    bd_allocator(e);
    vec![case.word(0)]
}

/// The array save functions' test: the single-key save, an output stream, `count` keys.
fn bd_save_setup(size: u32, save: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        e.register(save, |_, _| Ret::default());
        let stream = bd_output_stream(e);
        let count = case.word(0);
        let keys = bd_keys(e, count, size, &[0x1111_2222]);
        vec![stream, keys, count]
    }
}

/// A jump thunk's test: the callee answers the xor of its two words.
fn bd_thunk_setup(callee: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        e.register_double(callee, |_, a| (a[0] ^ a[1]).into_ret());
        vec![case.word(0), case.word(1)]
    }
}

#[test]
fn bd_key_table_registrations() {
    Diff::new(entry!(0x00a2_c4c0, run_00a2bde0::register_tcb_rotation_key_tables() -> u32))
        .bd_registration(0x011f_3696)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_cb80, run_00a2bde0::register_tcb_float_key_tables() -> u32))
        .bd_registration(0x011f_3697)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_ce20, run_00a2bde0::register_small_key_tables() -> u32))
        .bd_registration(0x011f_3698)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d140, run_00a2bde0::register_colour_key_tables() -> u32))
        .bd_registration(0x011f_3699)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d360, run_00a2bde0::register_float_key_tables() -> u32))
        .bd_registration(0x011f_369a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d610, run_00a2bde0::register_position_key_tables() -> u32))
        .bd_registration(0x011f_369b)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d810, run_00a2bde0::register_rotation_key_tables() -> u32))
        .bd_registration(0x011f_369c)
        .run()
        .assert_same();
}

#[test]
fn bd_key_table_entries() {
    // Each table entry for one (row, column), the whole 6 by 6 table reached by the sweep.
    Diff::new(entry!(0x00a2_d5b0, run_00a2bde0::table_entry(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Of(&[0, 1, 2, 5])])
        .setup(|e, case| {
            e.map(0x011f_3000, 0x1000);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_key_array_create_and_load() {
    // The TCB rotation key's constructor: the quaternion at +4 zeroed (`00a6db50` runs for real).
    Diff::new(entry!(
        0x00a2_bdb0,
        run_00a2bde0::tcb_rot_key_construct(u32) -> u32
    ))
    .common()
    .setup(|e, _| {
        let key = e.mem.alloc(0x40);
        e.mem.write(key, &[0xee; 0x40]);
        vec![key]
    })
    .run()
    .assert_same();

    // The rotation key's load: the base part, then three words from the stream.
    Diff::new(entry!(0x00a2_c300, run_00a2bde0::rot_key_load(u32, u32)))
        .common()
        .setup(|e, _| {
            e.register(0x00a2_9640, |_, _| Ret::default());
            let stream = bd_input_stream(e);
            let key = e.mem.alloc(0x40);
            vec![key, stream]
        })
        .run()
        .assert_same();

    // The float key's load.
    Diff::new(entry!(0x00a2_c9d0, run_00a2bde0::float_key_load(u32, u32)))
        .common()
        .setup(|e, _| {
            e.register(0x00a2_6eb0, |_, _| Ret::default());
            let stream = bd_input_stream(e);
            let key = e.mem.alloc(0x1c);
            vec![key, stream]
        })
        .run()
        .assert_same();

    // The rotation keys' create: a counted array built and each key loaded.
    Diff::new(entry!(
        0x00a2_c420,
        run_00a2bde0::rot_keys_create(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_read_setup(0x00a2_9640))
    .run()
    .assert_same();

    // The TCB float keys' create.
    Diff::new(entry!(
        0x00a2_caf0,
        run_00a2bde0::tcb_float_keys_create(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_read_setup(0x00a2_6eb0))
    .run()
    .assert_same();

    // The 8-byte keys' create.
    Diff::new(entry!(
        0x00a2_cdc0,
        run_00a2bde0::small_keys_create(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_read_setup(0x00a2_9580))
    .run()
    .assert_same();

    // The arrays with no loader: the count word written before the keys, the constructor called
    // when there is one, nothing for a failed allocation.
    Diff::new(entry!(0x00a2_be60, run_00a2bde0::tcb_rot_keys_array(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(bd_array_setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a2_c660,
        run_00a2bde0::tcb_float_keys_array(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_array_setup)
    .run()
    .assert_same();
    Diff::new(entry!(0x00a2_cc90, run_00a2bde0::small_keys_array(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(bd_array_setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a2_ced0,
        run_00a2bde0::colour_keys_array(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_array_setup)
    .run()
    .assert_same();

    // The colour keys' create: built then each read by `00a29640`.
    Diff::new(entry!(
        0x00a2_cf60,
        run_00a2bde0::colour_keys_create(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_9640, |_, _| Ret::default());
        vec![0x60, case.word(0)]
    })
    .run()
    .assert_same();

    // The colour key's constructor: the four floats at +4 zeroed, the time kept.
    Diff::new(entry!(
        0x00a2_ceb0,
        run_00a2bde0::colour_key_construct(u32) -> u32
    ))
    .common()
    .setup(|e, _| {
        let key = e.mem.alloc(0x14);
        e.mem.write(key, &[0xee; 0x14]);
        vec![key]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_key_saves() {
    // A single TCB rotation key: the base save, then tension, continuity and bias written.
    Diff::new(entry!(
        0x00a2_c390,
        run_00a2bde0::tcb_rot_key_save(u32, u32)
    ))
    .common()
    .setup(|e, _| {
        e.register(0x00a2_8720, |_, _| Ret::default());
        let stream = bd_output_stream(e);
        let key = bd_keys(e, 1, 0x40, &[0x1111_2222, 0x3333_4444]);
        vec![stream, key]
    })
    .run()
    .assert_same();

    // A single TCB float key.
    Diff::new(entry!(
        0x00a2_ca60,
        run_00a2bde0::tcb_float_key_save(u32, u32)
    ))
    .common()
    .setup(|e, _| {
        e.register(0x00a2_6ef0, |_, _| Ret::default());
        let stream = bd_output_stream(e);
        let key = bd_keys(e, 1, 0x1c, &[0x1111_2222]);
        vec![stream, key]
    })
    .run()
    .assert_same();

    // The array saves: none, one and two keys.
    Diff::new(entry!(
        0x00a2_c490,
        run_00a2bde0::tcb_rot_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(0x40, 0x00a2_8720))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_cb50,
        run_00a2bde0::tcb_float_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(0x1c, 0x00a2_6ef0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_cc60,
        run_00a2bde0::byte_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(8, 0x00a2_95f0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_cfd0,
        run_00a2bde0::colour_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(0x14, 0x00a2_9660))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d230,
        run_00a2bde0::float_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(8, 0x00a2_6ef0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d470,
        run_00a2bde0::position_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(0x10, 0x00a2_7450))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d690,
        run_00a2bde0::rotation_keys_save(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(bd_save_setup(0x14, 0x00a2_8720))
    .run()
    .assert_same();
}

#[test]
fn bd_key_equal_and_copy() {
    // The TCB rotation keys' equal: the base answer (its low byte the test), the TCB floats, the
    // two derived quaternions.
    Diff::new(entry!(
        0x00a2_bde0,
        run_00a2bde0::tcb_rot_key_equal(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x200]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let equal = case.word(0);
        e.register_double(0x00a2_8a80, move |_, _| equal.into_ret());
        let four = case.word(2);
        e.register_double(0x00a9_2660, move |_, _| four.into_ret());
        let first = e.mem.alloc(0x40);
        let second = e.mem.alloc(0x40);
        if case.word(1) == 1 {
            e.mem.set_u32(first + 0x14, 0x3f80_0000);
            e.mem.set_u32(second + 0x14, 0x4000_0000);
        }
        vec![first, second]
    })
    .run()
    .assert_same();

    // The TCB float keys' equal: a NaN field never equals itself.
    Diff::new(entry!(
        0x00a2_c550,
        run_00a2bde0::tcb_float_key_equal(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x300]), Input::Flag])
    .setup(|e, case| {
        let equal = case.word(0);
        e.register_double(0x00a2_6b00, move |_, _| equal.into_ret());
        let first = e.mem.alloc(0x1c);
        let second = e.mem.alloc(0x1c);
        if case.word(1) == 1 {
            e.mem.set_u32(first + 0x18, 0x7fc0_0000);
        }
        vec![first, second]
    })
    .run()
    .assert_same();

    // The TCB float keys' copy: every word through the x87 stack.
    Diff::new(entry!(
        0x00a2_c5d0,
        run_00a2bde0::tcb_float_key_copy(u32, u32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let bits = case.f32(0).to_bits();
        let source = e.mem.alloc(0x1c);
        let dest = e.mem.alloc(0x1c);
        for i in 0..7u32 {
            e.mem.set_u32(source + 4 * i, bits ^ i);
        }
        e.mem.write(dest, &[0xaa; 0x1c]);
        vec![dest, source]
    })
    .run()
    .assert_same();

    // The one-byte keys' copy: the time through the x87 stack, the byte moved.
    Diff::new(entry!(0x00a2_cc10, run_00a2bde0::byte_key_copy(u32, u32)))
        .common()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let source = e.mem.alloc(8);
            let dest = e.mem.alloc(8);
            e.mem.set_u32(source, case.f32(0).to_bits());
            e.mem.set_u32(source + 4, 0x1234_5601);
            e.mem.write(dest, &[0xaa; 8]);
            vec![dest, source]
        })
        .run()
        .assert_same();

    // The 8-byte float keys' copy.
    Diff::new(entry!(0x00a2_d1e0, run_00a2bde0::float_key_copy(u32, u32)))
        .common()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let source = e.mem.alloc(8);
            let dest = e.mem.alloc(8);
            e.mem.set_u32(source, case.f32(0).to_bits());
            e.mem
                .set_u32(source + 4, case.f32(0).to_bits() ^ 0x8000_0000);
            e.mem.write(dest, &[0xaa; 8]);
            vec![dest, source]
        })
        .run()
        .assert_same();

    // The position keys' difference: the three values computed before any is written, so a
    // result overlapping the first key reads it as the exe does.
    Diff::new(entry!(
        0x00a2_d420,
        run_00a2bde0::position_difference(u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, case| {
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        for i in 0..3usize {
            e.mem
                .set_u32(first + 4 + 4 * i as u32, case.f32(i).to_bits());
            e.mem
                .set_u32(second + 4 + 4 * i as u32, case.f32((i + 1) % 3).to_bits());
        }
        let result = if case.word(3) == 1 {
            first + 4
        } else {
            e.mem.alloc(0x10)
        };
        vec![0, first, second, result]
    })
    .run()
    .assert_same();

    // The step rotation key's interpolation: the three words of the chosen key, the first while
    // the time is below 1.0 (a NaN takes the second).
    Diff::new(entry!(
        0x00a2_d3f0,
        run_00a2bde0::step_rotation_keys(u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let first = e.mem.alloc(0x14);
        let second = e.mem.alloc(0x14);
        for i in 0..3u32 {
            e.mem.set_u32(first + 4 + 4 * i, 0x10 + i);
            e.mem.set_u32(second + 4 + 4 * i, 0x20 + i);
        }
        let result = e.mem.alloc(0x10);
        e.mem.write(result, &[0xee; 0x10]);
        vec![case.f32(0).to_bits(), first, second, result]
    })
    .run()
    .assert_same();

    // The jump thunks: each hands its two words to its target and answers what it answers.
    Diff::new(entry!(0x00a2_cc30, run_00a2bde0::byte_key_equal(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(bd_thunk_setup(0x00a2_91a0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d1d0, run_00a2bde0::float_key_equal(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(bd_thunk_setup(0x00a2_6b00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_d680, run_00a2bde0::rot_key_equal(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(bd_thunk_setup(0x00a2_8a80))
        .run()
        .assert_same();

    // The preparation thunk: one key (the preparation's clamp only), four (the clamp's group of
    // four) and five (a group then the rest).
    Diff::new(entry!(
        0x00a2_d670,
        run_00a2bde0::keys_prepare(u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[1, 4, 5]), Input::F32])
    .setup(|e, case| {
        constants(e);
        let count = case.word(0);
        let keys = e.mem.alloc(0x40 * 6);
        for k in 0..6u32 {
            for j in 0..4u32 {
                e.mem
                    .set_u32(keys + k * 0x40 + 4 * j, case.f32(1).to_bits() ^ (k + j));
            }
        }
        vec![keys, count, 0x40]
    })
    .run()
    .assert_same();
}

/// Ordinary finite floats, no NaN or infinity: the rotation tangent maths runs the family's own
/// quaternion helpers, whose NaN results differ from the x87 code's by design (a finding
/// reported with the batch), so these keep the comparison on the values in play.
const BD_FINITE: &[u32] = &[
    0x3f80_0000, // 1.0
    0xbfc0_0000, // -1.5
    0x3f00_0000, // 0.5
    0x3eaa_aaab, // 1/3
    0x0000_0000, // 0
    0x4000_0000, // 2.0
];
const BD_FLOATS8: [Input; 8] = [Input::Of(BD_FINITE); 8];

/// Exact binary values (powers of two, their negatives and sums of them): every intermediate is
/// exact at 24 bits, so the main thread's comparison does not meet the one place the exe's
/// extended exponent range and `f32` round differently (a result cancelling into the subnormal
/// range, the family's documented limit).
const BD_EXACT: &[u32] = &[
    0x3f80_0000, // 1.0
    0xbf80_0000, // -1.0
    0x3f00_0000, // 0.5
    0x4000_0000, // 2.0
    0x3e80_0000, // 0.25
    0xc000_0000, // -2.0
];

/// The case's float word folded into play magnitudes (its exponent into 2^-8..2^0), where the
/// main thread's 24-bit x87 keeps the extended exponent range and `f32` does not; zeros, NaNs and
/// infinities as they come.
fn bd_fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

#[test]
fn bd_float_key_tangents() {
    // The key's value, tension, continuity and bias; the previous and next values; the two
    // intervals. Each x87 step is a helper call in the exe's order.
    Diff::new(entry!(
        0x00a2_c6a0,
        run_00a2bde0::float_key_tangents(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&FLOATS8)
    .setup(|e, case| {
        bd_constants(e);
        let key = e.mem.alloc(0x1c);
        e.mem.set_u32(key + 4, case.f32(0).to_bits());
        for i in 0..3u32 {
            e.mem
                .set_u32(key + 8 + 4 * i, case.f32(1 + i as usize).to_bits());
        }
        vec![
            key,
            case.f32(4).to_bits(),
            case.f32(5).to_bits(),
            case.f32(6).to_bits(),
            case.f32(7).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_float_keys_fill() {
    // The tangents of every key of an array of none, one, two or three keys.
    Diff::new(entry!(
        0x00a2_c7a0,
        run_00a2bde0::tcb_float_keys_fill(u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        bd_constants(e);
        let count = case.word(0);
        let keys = e.mem.alloc(0x1c * 5);
        for k in 0..5u32 {
            e.mem.set_u32(keys + k * 0x1c, (k as f32).to_bits());
            for j in 0..4u32 {
                e.mem.set_u32(
                    keys + k * 0x1c + 4 + 4 * j,
                    case.f32(1 + j as usize).to_bits(),
                );
            }
        }
        vec![keys, count]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_rotation_key_derive() {
    // A key between two neighbours: the two logarithms, the factors, the two combined
    // quaternions, every stack buffer at the exe's offset.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a2_beb0,
            run_00a2bde0::tcb_rot_key_derive(u32, u32, u32)
        ))
        .common()
        .control_words(&[word])
        .inputs(&BD_FLOATS8)
        .setup(move |e, case| {
            let f = move |i: usize| {
                let bits = case.word(i);
                if play {
                    bd_fold(bits)
                } else {
                    bits
                }
            };
            bd_constants(e);
            bd_quaternion_doubles(e);
            let keys = e.mem.alloc(0xc0);
            for k in 0..3u32 {
                let key = keys + k * 0x40;
                e.mem.set_u32(key, (k as f32).to_bits());
                for j in 0..5u32 {
                    e.mem.set_u32(key + 0x14 + 4 * j, f(j as usize));
                }
                for j in 0..4u32 {
                    e.mem.set_u32(key + 4 + 4 * j, f(((k + j) % 8) as usize));
                }
            }
            vec![keys + 0x40, keys, keys + 0x80]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bd_rotation_keys_fill() {
    // The prepared key array's derived quaternions: one key (nothing), two and three.
    for (word, play) in [(OTHER_THREADS, false), (MAIN_THREAD, true)] {
        Diff::new(entry!(
            0x00a2_c130,
            run_00a2bde0::tcb_rot_keys_fill(u32, u32, u32)
        ))
        .common()
        .control_words(&[word])
        .inputs(&[
            Input::Of(&[1, 2, 3]),
            Input::Of(BD_EXACT),
            Input::Of(BD_EXACT),
            Input::Of(BD_EXACT),
            Input::Of(BD_EXACT),
        ])
        .setup(move |e, case| {
            let f = move |i: usize| {
                let bits = case.word(i);
                if play {
                    bd_fold(bits)
                } else {
                    bits
                }
            };
            bd_constants(e);
            bd_quaternion_doubles(e);
            let count = case.word(0);
            let keys = e.mem.alloc(0x40 * 4);
            for k in 0..4u32 {
                let key = keys + k * 0x40;
                e.mem.set_u32(key, (k as f32).to_bits());
                for j in 0..3u32 {
                    e.mem
                        .set_u32(key + 0x14 + 4 * j, f(1 + ((j + k) % 4) as usize));
                }
                for j in 0..4u32 {
                    e.mem.set_u32(key + 4 + 4 * j, f(1 + j as usize) ^ k);
                }
            }
            vec![keys, count, 0x40]
        })
        .run()
        .assert_same();
    }
}

/// The insert functions' times, from before every key, between them, on one and past them all.
const BD_INSERT_TIMES: &[u32] = &[
    0xbf80_0000, // -1.0
    0x3f00_0000, // 0.5
    0x3f80_0000, // 1.0, key 1's time
    0x4120_0000, // 10.0
];

/// An insert function's test: the allocator, the constants, the value function (the float key's
/// in ST0, the byte key's in AL, the rotation and position keys' into the buffer they are handed
/// first; the colour keys' own runs for real), `count` old keys and the new key's time.
fn bd_insert_setup(size: u32, value: u32, words: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        bd_allocator(e);
        bd_constants(e);
        bd_quaternion_doubles(e);
        e.mem.set_u32(0x011f_3680, 0x1111_2222);
        e.mem.set_u32(0x011f_3684, 0x3333_4444);
        e.mem.set_u32(0x011f_3688, 0x5555_6666);
        e.mem.set_u32(0x011f_368c, 0x7777_8888);
        match value {
            0x00a2_6d70 => e.register_double(value, |_, _| Ret {
                st0: 4.0,
                ..Ret::default()
            }),
            0x00a2_9470 => e.register_double(value, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            }),
            0 => {}
            _ => e.register_double(value, move |e, a| {
                if a[0] != 0 {
                    for i in 0..words {
                        e.mem.set_u32(a[0] + 4 * i, 0x3f00_0000 + i);
                    }
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            }),
        }
        let count = case.word(0);
        let keys = bd_keys(e, count, size, &[0x3f80_0000, 0x4000_0000, 0]);
        let count_at = e.mem.alloc(4);
        e.mem.set_u32(count_at, count);
        let keys_at = e.mem.alloc(4);
        e.mem.set_u32(keys_at, keys);
        vec![case.word(1), keys_at, count_at]
    }
}

#[test]
fn bd_key_inserts() {
    // Each insert into none, one and two old keys: the new array, the copies around the new key,
    // the value's buffer, the old block given back and the fill the TCB ones run after.
    Diff::new(entry!(
        0x00a2_c1b0,
        run_00a2bde0::tcb_rot_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x40, 0x00a2_89b0, 7))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_c890,
        run_00a2bde0::tcb_float_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x1c, 0x00a2_6d70, 4))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_ccd0,
        run_00a2bde0::byte_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(8, 0x00a2_9470, 1))
    .run()
    .assert_same();
    // The colour keys' value is the family's own: with at most one old key it only copies.
    Diff::new(entry!(
        0x00a2_d000,
        run_00a2bde0::colour_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x14, 0, 0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d260,
        run_00a2bde0::float_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(8, 0x00a2_6d70, 4))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d4a0,
        run_00a2bde0::position_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x10, 0x00a2_76a0, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_d6c0,
        run_00a2bde0::rot_key_insert(f32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x14, 0x00a2_89b0, 4))
    .run()
    .assert_same();
}

#[test]
fn bd_sequence_morph() {
    // Six words handed on to the sequence morph; the three floats through the x87 stack.
    Diff::new(entry!(
        0x00a2_e1b0,
        run_00a2bde0::sequence_morph(u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::F32, Input::Word, Input::F32, Input::F32])
    .setup(|e, case| {
        e.register_double(0x00a3_51d0, |_, a| (a[0] ^ a[1] ^ a[3]).into_ret());
        vec![
            0x11,
            0x22,
            0x33,
            case.f32(0).to_bits(),
            case.word(1),
            case.f32(2).to_bits(),
            case.f32(3).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_animation_start_up() {
    // The counter's first call registers the two functions, later ones only count.
    Diff::new(entry!(
        0x00a2_e180,
        run_00a2bde0::animation_start_up(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0x1234, 0]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.register(0x00aa_2080, |_, _| Ret::default());
        if case.word(1) == 1 {
            e.mem.set_u32(0x011f_36a0, 7);
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_animation_loaders() {
    // Registering the 71 loaders once, then the post-process function and the next step.
    Diff::new(entry!(
        0x00a2_d8a0,
        run_00a2bde0::animation_loaders_register()
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        for address in [0x00a6_4900, 0x00a6_4920, 0x00a4_21c0] {
            e.register(address, |_, _| Ret::default());
        }
        if case.word(0) == 1 {
            e.mem.set_u8(0x011f_369d, 1);
        }
        vec![]
    })
    .run()
    .assert_same();

    // Unregistering them in the same order, then the list, the two exit steps.
    Diff::new(entry!(
        0x00a2_de70,
        run_00a2bde0::animation_loaders_unregister()
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        for address in [0x00a6_3520, 0x00a6_3540, 0x00a4_2230, 0x00a5_6df0] {
            e.register(address, |_, _| Ret::default());
        }
        if case.word(0) == 1 {
            e.mem.set_u8(0x011f_369d, 1);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_animation_list_destroy() {
    // An empty list, and one whose single node is an empty array.
    Diff::new(entry!(0x00a2_de40, run_00a2bde0::animation_list_destroy()))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x011f_3000, 0x1000);
            bd_allocator(e);
            if case.word(0) == 1 {
                let block = e.mem.alloc(4 + 0x1c);
                e.mem.set_u32(block, 0);
                let node = block + 4;
                e.mem.set_u32(node, 0);
                e.mem.set_u32(0x011f_3e7c, node);
                e.mem.set_u32(0x011f_3e80, 1);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_node_release_and_deleting_destructor() {
    // The release of a pointer and a fixed string at +0xc and +0x10: the last reference calls the
    // deleting function, a name is counted down, the empty string is not.
    Diff::new(entry!(0x00a2_dd10, run_00a2bde0::node_release(u32)))
        .common()
        .setup(|e, _| {
            bd_node_world(e);
            let node = e.mem.alloc(0x1c);
            let object = bd_counted(e, 1);
            let name = bd_name(e, 3);
            e.mem.set_u32(node + 0xc, object);
            e.mem.set_u32(node + 0x10, name);
            vec![node]
        })
        .run()
        .assert_same();

    // The deleting destructor: a single node with flags 0 and 1, an array of two with 2 and 3.
    Diff::new(entry!(
        0x00a2_dd70,
        run_00a2bde0::node_deleting_destructor(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        let flags = case.word(0);
        let empty = bd_node_world(e);
        if flags & 2 == 0 {
            let node = e.mem.alloc(0x1c);
            let object = bd_counted(e, 1);
            let name = bd_name(e, 2);
            e.mem.set_u32(node + 0x14, object);
            e.mem.set_u32(node + 0x18, name);
            vec![node, flags]
        } else {
            let block = e.mem.alloc(4 + 0x1c * 2);
            e.mem.set_u32(block, 2);
            let nodes = block + 4;
            let shared = bd_counted(e, 2);
            let text = bd_name(e, 3);
            e.mem.set_u32(nodes + 0x14, shared);
            e.mem.set_u32(nodes + 0x1c + 0x14, shared);
            e.mem.set_u32(nodes + 0x18, empty);
            e.mem.set_u32(nodes + 0x1c + 0x18, text);
            vec![nodes, flags]
        }
    })
    .run()
    .assert_same();
}

// ---- The key tables' registrations, the colour keys and the key maths ----

#[test]
fn anim_key_table_registrations() {
    use anim_keys::key_tables;
    // Each one-shot registration: its guard byte clear (the tables written) and set (0 answered).
    Diff::new(entry!(
        0x00a2_99f0,
        key_tables::register_colour_key_tables() -> u32
    ))
    .bd_registration(0x011f_367f)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_a110,
        key_tables::register_euler_key_tables() -> u32
    ))
    .bd_registration(0x011f_3690)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_a4d0,
        key_tables::register_20_byte_key_tables() -> u32
    ))
    .bd_registration(0x011f_3691)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_a720,
        key_tables::register_float_key_tables() -> u32
    ))
    .bd_registration(0x011f_3692)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_aab0,
        key_tables::register_position_key_tables() -> u32
    ))
    .bd_registration(0x011f_3693)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_ad80,
        key_tables::register_rotation_key_tables() -> u32
    ))
    .bd_registration(0x011f_3694)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_bb90,
        key_tables::register_tcb_position_key_tables() -> u32
    ))
    .bd_registration(0x011f_3695)
    .run()
    .assert_same();
}

#[test]
fn anim_key_table_rows() {
    use anim_keys::key_tables;
    // Every table's entry for one (row, column), the whole 6 by 6 table reached by the sweep and
    // the offset arithmetic wrapping at u32::MAX.
    Diff::new(entry!(
        0x00a2_aa50,
        key_tables::store_position_key_row(u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 5, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 5, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_baa0,
        key_tables::store_tcb_position_key_row(u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 5, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 5, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `count` keys of `size` bytes: key `k`'s time `k + 1` as a float, the words after it
/// `pattern + k + i` (so neighbouring keys differ and a copy of them shows).
fn key_array(e: &mut Engine, count: u32, size: u32, pattern: u32) -> u32 {
    let keys = e.mem.alloc((count * size).max(4));
    for k in 0..count {
        let key = keys + k * size;
        e.mem.set_u32(key, (k as f32 + 1.0).to_bits());
        for i in 1..size / 4 {
            e.mem
                .set_u32(key + 4 * i, pattern.wrapping_add(k).wrapping_add(i));
        }
    }
    keys
}

#[test]
fn anim_colour_key_value() {
    // The time; the count (none, one, two, three); the key size (its low byte counts). The default
    // colour, the first and last keys' copies and the interpolation.
    Diff::new(entry!(
        0x00a2_98f0,
        anim_keys::colour_keys::colour_value(Ptr, f32, Ptr, u32, u32, u32) -> Ptr
    ))
    .common()
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x14, 0x10, 0x1000_0014]),
    ])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        for i in 0..4u32 {
            e.mem.set_u32(0x011f_3680 + 4 * i, 0x1111_0000 + i);
        }
        e.register(0x00a2_96c0, |e, a| {
            e.mem.set_u32(a[0], 0xdead_0000);
            Ret::default()
        });
        let count = case.word(1);
        let keys = key_array(e, count.max(1), case.word(2) & 0xff, 0x2222_0000);
        let result = e.mem.alloc(0x10);
        e.mem.write(result, &[0xaa; 0x10]);
        vec![result, case.f32(0).to_bits(), keys, 1, count, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The two 20-byte keys and the doubles of the callees of the 20-byte equal functions.
fn colour_equal_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    let same_time = case.word(0);
    e.register_double(0x00a3_d520, move |_, _| same_time.into_ret());
    let four = case.word(1);
    e.register_double(0x004a_4cc0, move |_, _| four.into_ret());
    let first = e.mem.alloc(0x14);
    let second = e.mem.alloc(0x14);
    e.mem.set_u32(first + 4, 0x1111_1111);
    e.mem.set_u32(second + 4, 0x2222_2222);
    vec![first, second]
}

#[test]
fn anim_colour_keys_equal() {
    // The time comparison's answer (its low byte decides) and the four-float comparison's.
    Diff::new(entry!(
        0x00a2_99c0,
        anim_keys::colour_keys::equal_20(Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 0x100, 0xff]),
        Input::Of(&[0x1234_5678, 0, 0xff, 0xffff_ffff]),
    ])
    .setup(colour_equal_setup)
    .run()
    .assert_same();
    // The jump to it.
    Diff::new(entry!(
        0x00a2_a1a0,
        anim_keys::colour_keys::equal_20_jump(Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 0x100, 0xff]),
        Input::Of(&[0x1234_5678, 0, 0xff, 0xffff_ffff]),
    ])
    .setup(colour_equal_setup)
    .run()
    .assert_same();
}

#[test]
fn anim_colour_key_arrays() {
    // The array: none, one and more keys built by the constructor.
    Diff::new(entry!(
        0x00a2_a1b0,
        anim_keys::colour_keys::array(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_array_setup)
    .run()
    .assert_same();
    // The create: each key read by 00a29640.
    Diff::new(entry!(
        0x00a2_a320,
        anim_keys::colour_keys::create(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_9640, |_, _| Ret::default());
        vec![0x60, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_colour_key_insert() {
    // Into none, one and two old keys; a time that exists fails; the value function runs for real.
    let setup = bd_insert_setup(0x14, 0, 0);
    Diff::new(entry!(
        0x00a2_a390,
        anim_keys::colour_keys::insert(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(BD_INSERT_TIMES),
        Input::Flag,
    ])
    .setup(move |e, case| {
        let words = setup(e, case);
        e.register(0x00a2_96c0, |_, _| Ret::default());
        // No old array: the deallocate is skipped.
        if case.word(2) == 1 && case.word(0) == 0 {
            e.mem.set_u32(words[1], 0);
        }
        words
    })
    .run()
    .assert_same();
}

#[test]
fn anim_key_math_quat_lerp() {
    // The parameter; where the result goes (fresh, or the first quaternion); the two quaternions.
    Diff::new(entry!(
        0x00a2_a200,
        anim_keys::key_math::quat_lerp(f32, Ptr, Ptr, Ptr)
    ))
    .common()
    .inputs(&inputs(&[&[Input::F32, Input::Of(&[0, 1])], &SWEPT8]))
    .setup(|e, case| {
        let first = quaternion_of(e, case, 2);
        let second = quaternion_of(e, case, 6);
        let result = if case.word(1) == 1 {
            first
        } else {
            e.mem.alloc(0x10)
        };
        vec![case.f32(0).to_bits(), first, second, result]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_key_math_position_derivative() {
    // The time (not read); where the result goes; the two positions' three values.
    Diff::new(entry!(
        0x00a2_a890,
        anim_keys::key_math::position_derivative(u32, Ptr, Ptr, Ptr)
    ))
    .common()
    .inputs(&inputs(&[&[Input::Word, Input::Of(&[0, 1])], &SWEPT8]))
    .setup(|e, case| {
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        for i in 0..3u32 {
            e.mem
                .set_u32(first + 4 + 4 * i, case.f32(2 + i as usize).to_bits());
            e.mem
                .set_u32(second + 4 + 4 * i, case.f32(5 + i as usize).to_bits());
        }
        let result = if case.word(1) == 1 {
            first + 4
        } else {
            e.mem.alloc(0x10)
        };
        vec![case.word(0), first, second, result]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_key_math_scaled_quaternion() {
    // The scalar; where the result goes; the quaternion's floats.
    Diff::new(entry!(
        0x00a2_bc90,
        anim_keys::key_math::scaled_quaternion(Ptr, f32, Ptr) -> Ptr
    ))
    .common()
    .inputs(&inputs(&[&[Input::F32, Input::Of(&[0, 1])], &SWEPT8]))
    .setup(|e, case| {
        let q = quaternion_of(e, case, 2);
        let result = if case.word(1) == 1 {
            q
        } else {
            e.mem.alloc(0x10)
        };
        vec![result, case.f32(0).to_bits(), q]
    })
    .run()
    .assert_same();
}

// ---- The key arrays' shared operations ----

#[test]
fn anim_key_ops_arrays_and_create() {
    // The float keys' create: each 8-byte key read by 00a26eb0.
    Diff::new(entry!(
        0x00a2_a5a0,
        anim_keys::key_ops::create_float_keys(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_6eb0, |_, _| Ret::default());
        vec![0x60, case.word(0)]
    })
    .run()
    .assert_same();
    // The shared delete: a block, and null (nothing).
    Diff::new(entry!(0x00a2_a600, anim_keys::key_ops::delete_keys(u32)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            bd_allocator(e);
            let block = e.mem.alloc(12);
            vec![if case.word(0) == 1 { block + 4 } else { 0 }]
        })
        .run()
        .assert_same();
    // The position keys' create: each 16-byte key read by 00a27430.
    Diff::new(entry!(
        0x00a2_a8e0,
        anim_keys::key_ops::create_position_keys(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_7430, |_, _| Ret::default());
        vec![0x60, case.word(0)]
    })
    .run()
    .assert_same();
    // The 20-byte rotation keys' array.
    Diff::new(entry!(
        0x00a2_ab40,
        anim_keys::key_ops::array_rotation_keys(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_array_setup)
    .run()
    .assert_same();
    // The 20-byte rotation keys' create: each key read by 00a29640.
    Diff::new(entry!(
        0x00a2_abc0,
        anim_keys::key_ops::create_rotation_keys(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_9640, |_, _| Ret::default());
        vec![0x60, case.word(0)]
    })
    .run()
    .assert_same();
    // The TCB position keys' array.
    Diff::new(entry!(
        0x00a2_af30,
        anim_keys::key_ops::array_tcb_position_keys(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_array_setup)
    .run()
    .assert_same();
    // The TCB position keys' create: each key read by 00a2b980 (the family's load).
    Diff::new(entry!(
        0x00a2_bb00,
        anim_keys::key_ops::create_tcb_position_keys(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        bd_allocator(e);
        e.register(0x00a2_7430, |_, _| Ret::default());
        let stream = bd_input_stream(e);
        vec![stream, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_key_ops_inserts() {
    // Into none, one and two old keys, each value function doubled; the TCB rotation insert also
    // prepares the new keys.
    Diff::new(entry!(
        0x00a2_a620,
        anim_keys::key_ops::insert_float_key(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(8, 0x00a2_6d70, 4))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_a940,
        anim_keys::key_ops::insert_position_key(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x10, 0x00a2_76a0, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_ac30,
        anim_keys::key_ops::insert_rotation_key(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x14, 0x00a2_89b0, 4))
    .run()
    .assert_same();
}

#[test]
fn anim_key_ops_copy_and_equal() {
    // The position key's copy: the time through the x87 stack, the point moved.
    Diff::new(entry!(
        0x00a2_a7b0,
        anim_keys::key_ops::copy_position_key(Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let source = e.mem.alloc(0x10);
        let dest = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(source + 4 * i, case.f32(0).to_bits() ^ i);
        }
        e.mem.write(dest, &[0xaa; 0x10]);
        vec![dest, source]
    })
    .run()
    .assert_same();
    // The position keys' equal: a jump to 00a27760, whose answer it hands on.
    Diff::new(entry!(
        0x00a2_a7e0,
        anim_keys::key_ops::equal_position_keys(Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xff, 0x1234_5678])])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(0x00a2_7760, move |_, _| answer.into_ret());
        vec![0x10, 0x20]
    })
    .run()
    .assert_same();
    // The 20-byte keys' copy.
    Diff::new(entry!(
        0x00a2_ab10,
        anim_keys::key_ops::copy_key20(Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let source = e.mem.alloc(0x14);
        let dest = e.mem.alloc(0x14);
        for i in 0..5u32 {
            e.mem.set_u32(source + 4 * i, case.f32(0).to_bits() ^ i);
        }
        e.mem.write(dest, &[0xaa; 0x14]);
        vec![dest, source]
    })
    .run()
    .assert_same();
    // The TCB position keys' copy: four floats through the x87 stack.
    Diff::new(entry!(
        0x00a2_ae10,
        anim_keys::key_ops::copy_tcb_position_key(Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let source = e.mem.alloc(0x4c);
        let dest = e.mem.alloc(0x4c);
        for i in 0..19u32 {
            e.mem.set_u32(source + 4 * i, case.f32(0).to_bits() ^ i);
        }
        e.mem.write(dest, &[0xaa; 0x4c]);
        vec![dest, source]
    })
    .run()
    .assert_same();
    // The TCB rotation keys' copy: four floats through the x87 stack.
    Diff::new(entry!(
        0x00a2_bbf0,
        anim_keys::key_ops::copy_tcb_rotation_key(Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let source = e.mem.alloc(0x40);
        let dest = e.mem.alloc(0x40);
        for i in 0..16u32 {
            e.mem.set_u32(source + 4 * i, case.f32(0).to_bits() ^ i);
        }
        e.mem.write(dest, &[0xaa; 0x40]);
        vec![dest, source]
    })
    .run()
    .assert_same();
    // The TCB position keys' equal: the base answer, the TCB floats and the four triples.
    Diff::new(entry!(
        0x00a2_ae90,
        anim_keys::key_ops::equal_tcb_position_keys(Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a2_7760, move |_, _| base.into_ret());
        let three = case.word(2);
        e.register_double(0x0043_90c0, move |_, _| three.into_ret());
        let first = e.mem.alloc(0x4c);
        let second = e.mem.alloc(0x4c);
        if case.word(1) == 1 {
            e.mem.set_u32(first + 0x10, 0x3f80_0000);
            e.mem.set_u32(second + 0x10, 0x4000_0000);
        }
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_key_ops_tcb_load_and_save() {
    // The load: the base position read, then three 4-byte stream reads.
    Diff::new(entry!(
        0x00a2_b980,
        anim_keys::key_ops::load_tcb_position_key(Ptr, Ptr)
    ))
    .common()
    .setup(|e, _| {
        e.register(0x00a2_7430, |_, _| Ret::default());
        let stream = bd_input_stream(e);
        let key = e.mem.alloc(0x4c);
        vec![key, stream]
    })
    .run()
    .assert_same();
    // The save: the base position save, then three 4-byte stream writes.
    Diff::new(entry!(
        0x00a2_ba10,
        anim_keys::key_ops::save_tcb_position_key(Ptr, Ptr)
    ))
    .common()
    .setup(|e, _| {
        e.register(0x00a2_7450, |_, _| Ret::default());
        let stream = bd_output_stream(e);
        let key = bd_keys(e, 1, 0x4c, &[0x1111_2222]);
        vec![stream, key]
    })
    .run()
    .assert_same();
    // The array save: none, one and two keys.
    Diff::new(entry!(
        0x00a2_bb60,
        anim_keys::key_ops::save_tcb_position_keys(Ptr, Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00a2_7450, |_, _| Ret::default());
        let stream = bd_output_stream(e);
        let count = case.word(0);
        let keys = bd_keys(e, count.max(1), 0x4c, &[0x1111_2222]);
        vec![stream, keys, count]
    })
    .run()
    .assert_same();
}

// ---- The TCB position keys' maths ----

#[test]
fn anim_tcb_keys_tangents() {
    // The key's value, tension, continuity and bias; the previous and next keys' values; the two
    // spans. Exact binary values, so the main thread's comparison does not meet its documented
    // subnormal limit.
    Diff::new(entry!(
        0x00a2_b1d0,
        anim_keys::tcb_keys::tangents(Ptr, Ptr, Ptr, f32, f32)
    ))
    .common()
    .inputs(&[Input::Of(BD_EXACT); 14])
    .setup(|e, case| {
        bd_constants(e);
        let key = e.mem.alloc(0x1c);
        let previous = e.mem.alloc(0xc);
        let next = e.mem.alloc(0xc);
        for i in 0..3u32 {
            e.mem.set_u32(key + 4 + 4 * i, case.word(i as usize));
            e.mem.set_u32(previous + 4 * i, case.word(6 + i as usize));
            e.mem.set_u32(next + 4 * i, case.word(9 + i as usize));
        }
        for i in 0..3u32 {
            e.mem.set_u32(key + 0x10 + 4 * i, case.word(3 + i as usize));
        }
        vec![key, previous, next, case.word(12), case.word(13)]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_tcb_keys_fill() {
    // One, two, three and four keys: the first and last reflection passes, the middle keys and the
    // cubic coefficients.
    Diff::new(entry!(
        0x00a2_b410,
        anim_keys::tcb_keys::fill(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 2, 3, 4]),
        Input::Of(BD_EXACT),
        Input::Of(BD_EXACT),
    ])
    .setup(|e, case| {
        bd_constants(e);
        let count = case.word(0);
        let keys = e.mem.alloc(0x4c * 5);
        for k in 0..5u32 {
            e.mem.set_u32(keys + k * 0x4c, (k as f32).to_bits());
            for j in 0..12u32 {
                let value = case.word(1 + (j as usize % 2));
                e.mem.set_u32(keys + k * 0x4c + 4 + 4 * j, value);
            }
        }
        vec![keys, count, 0x4c]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_tcb_keys_derivatives() {
    // The time and the nine key words the two derivatives read (outgoing, A and B).
    Diff::new(entry!(
        0x00a2_b050,
        anim_keys::tcb_keys::first_derivative(f32, Ptr, u32, Ptr)
    ))
    .common()
    .inputs(&inputs(&[&[Input::F32], &[Input::Of(BD_EXACT); 9]]))
    .setup(|e, case| {
        bd_constants(e);
        e.map(0x0103_4000, 0x1000);
        e.mem.set_f64(0x0102_1928, 3.0);
        e.mem.set_f64(0x0103_4208, 6.0);
        let key = e.mem.alloc(0x4c);
        for i in 0..9u32 {
            e.mem.set_u32(key + 0x28 + 4 * i, case.word(1 + i as usize));
        }
        let result = e.mem.alloc(0xc);
        e.mem.write(result, &[0xaa; 0xc]);
        vec![case.f32(0).to_bits(), key, 0, result]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_b130,
        anim_keys::tcb_keys::second_derivative(f32, Ptr, u32, Ptr)
    ))
    .common()
    .inputs(&inputs(&[&[Input::F32], &[Input::Of(BD_EXACT); 9]]))
    .setup(|e, case| {
        bd_constants(e);
        e.map(0x0103_4000, 0x1000);
        e.mem.set_f64(0x0102_1928, 3.0);
        e.mem.set_f64(0x0103_4208, 6.0);
        let key = e.mem.alloc(0x4c);
        for i in 0..9u32 {
            e.mem.set_u32(key + 0x28 + 4 * i, case.word(1 + i as usize));
        }
        let result = e.mem.alloc(0xc);
        e.mem.write(result, &[0xaa; 0xc]);
        vec![case.f32(0).to_bits(), key, 0, result]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_tcb_keys_curve_measure() {
    // One, two and three keys; two steps per span or none (a negative count); the square root
    // doubled.
    Diff::new(entry!(
        0x00a2_b6d0,
        anim_keys::tcb_keys::curve_measure(Ptr, u32) -> f32
    ))
    .common()
    .inputs(&[Input::Of(&[1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        bd_constants(e);
        e.map(0x011a_7000, 0x1000);
        e.map(0x0103_4000, 0x1000);
        e.mem.set_f64(0x0103_4208, 6.0);
        let steps = if case.word(1) == 1 { 2 } else { u32::MAX };
        e.mem.set_u32(0x011a_7ed4, steps);
        e.mem.set_u32(0x011f_3658, 0.25f32.to_bits());
        e.register_double(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits((a[0] as u64) | ((a[1] as u64) << 32)).sqrt(),
            ..Ret::default()
        });
        let count = case.word(0);
        let keys = e.mem.alloc(0x4c * 4);
        for k in 0..4u32 {
            for j in 0..10u32 {
                e.mem.set_u32(keys + k * 0x4c + 4 * j, 0x3f80_0000 + k + j);
            }
        }
        vec![keys, count]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_tcb_keys_insert() {
    // Into none, one and two old keys, then the fill of the new array.
    Diff::new(entry!(
        0x00a2_b850,
        anim_keys::tcb_keys::insert(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(BD_INSERT_TIMES)])
    .setup(bd_insert_setup(0x4c, 0x00a2_76a0, 3))
    .run()
    .assert_same();
}

// ---- The Euler rotation keys ----

/// The Euler key tables' function doubles: the delete, fill, insert, create, array, copy, save and
/// equal entries.
const EULER_DELETE: u32 = 0x00ff_4000;
const EULER_FILL: u32 = 0x00ff_4004;
const EULER_INSERT: u32 = 0x00ff_4008;
const EULER_CREATE: u32 = 0x00ff_400c;
const EULER_ARRAY: u32 = 0x00ff_4010;
const EULER_COPY: u32 = 0x00ff_4014;
const EULER_SAVE: u32 = 0x00ff_4018;
const EULER_EQUAL: u32 = 0x00ff_401c;

/// The Euler key object's fields.
const EULER_COUNTS: u32 = 0x14;
const EULER_TYPES: u32 = 0x20;
const EULER_SIZES: u32 = 0x2c;
const EULER_KEYS: u32 = 0x30;
const EULER_LAST: u32 = 0x3c;

/// The tables at 011f3xxx with a double in every type's slot, the float key size 8: the Euler
/// functions call through them.
fn euler_world(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.register(EULER_DELETE, |_, _| Ret::default());
    e.register(EULER_FILL, |_, _| Ret::default());
    e.register(EULER_INSERT, |e, a| {
        let count = e.mem.u32(a[2]).wrapping_add(1);
        e.mem.set_u32(a[2], count);
        1u32.into_ret()
    });
    e.register(EULER_CREATE, |e, a| {
        e.mem.alloc((a[1] * 8).max(4)).into_ret()
    });
    e.register(EULER_ARRAY, |e, a| {
        e.mem.alloc((a[0] * 8).max(4)).into_ret()
    });
    e.register(EULER_COPY, |e, a| {
        for i in 0..2u32 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        Ret::default()
    });
    e.register(EULER_SAVE, |_, _| Ret::default());
    e.register_double(EULER_EQUAL, |e, a| {
        u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
    });
    for kind in 0..8u32 {
        e.mem.set_u32(0x011f_38a0 + 4 * kind, EULER_DELETE);
        e.mem.set_u32(0x011f_3780 + 4 * kind, EULER_FILL);
        e.mem.set_u32(0x011f_3810 + 4 * kind, EULER_INSERT);
        e.mem.set_u32(0x011f_3db0 + 4 * kind, EULER_CREATE);
        e.mem.set_u32(0x011f_3930 + 4 * kind, EULER_ARRAY);
        e.mem.set_u32(0x011f_39c0 + 4 * kind, EULER_COPY);
        e.mem.set_u32(0x011f_3a50 + 4 * kind, EULER_SAVE);
        e.mem.set_u32(0x011f_3ae0 + 4 * kind, EULER_EQUAL);
        e.mem.set_u8(0x011f_3758 + kind, 8);
    }
}

/// An Euler key of 0x48 bytes: per axis `count` keys of `size` bytes at `kind`, the key arrays
/// holding `1, 2, ...` (so an equal of two of them sees the same words), the last indices `last`.
fn euler_key(e: &mut Engine, count: u32, kind: u32, size: u32, last: u32) -> u32 {
    let key = e.mem.alloc(0x48);
    e.mem.write(key, &[0xee; 0x48]);
    for axis in 0..3u32 {
        let keys = e.mem.alloc((count * size).max(4));
        for i in 0..count {
            e.mem.set_u32(keys + i * size, i + 1);
        }
        e.mem.set_u32(key + EULER_COUNTS + 4 * axis, count);
        e.mem.set_u32(key + EULER_TYPES + 4 * axis, kind);
        e.mem.set_u8(key + EULER_SIZES + axis, size as u8);
        e.mem.set_u32(key + EULER_KEYS + 4 * axis, keys);
        e.mem.set_u32(key + EULER_LAST + 4 * axis, last);
    }
    key
}

#[test]
fn anim_euler_construct() {
    // The quaternion at +4 from four zeros, the three axis lists cleared.
    Diff::new(entry!(
        0x00a2_9a70,
        anim_keys::euler_keys::construct(Ptr) -> Ptr
    ))
    .common()
    .setup(|e, _| {
        let key = e.mem.alloc(0x48);
        e.mem.write(key, &[0xee; 0x48]);
        vec![key]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_euler_release() {
    // Keys in two axes (deleted), none in the other; the keys, counts and types cleared.
    Diff::new(entry!(0x00a2_9ad0, anim_keys::euler_keys::release(Ptr)))
        .common()
        .setup(|e, _| {
            euler_world(e);
            let key = euler_key(e, 2, 1, 8, 0);
            e.mem.set_u32(key + EULER_KEYS + 4, 0);
            vec![key]
        })
        .run()
        .assert_same();
}

#[test]
fn anim_euler_keys_equal() {
    // The count, type and size of axis 0 (the other axes 1), and whether the second key's second
    // key word differs: every early answer, a mismatch in the loop and the equal answer.
    Diff::new(entry!(
        0x00a2_9c20,
        anim_keys::euler_keys::keys_equal(Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        euler_world(e);
        let count = case.word(0);
        let first = euler_key(e, count, 1, 8, 0);
        let second = euler_key(e, count, 1, 8, 0);
        if case.word(1) == 1 {
            e.mem.set_u32(second + EULER_COUNTS, count + 1);
        }
        if case.word(2) == 1 {
            e.mem.set_u32(second + EULER_TYPES, 2);
        }
        if case.word(3) == 1 {
            e.mem.set_u8(second + EULER_SIZES, 12);
        }
        if case.word(4) == 1 && count > 1 {
            let keys = e.mem.u32(second + EULER_KEYS);
            e.mem.set_u32(keys + 8, 0x99);
        }
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_euler_copy() {
    // The source's axis lists with keys (an array made and each key copied) and without.
    Diff::new(entry!(0x00a2_9cf0, anim_keys::euler_keys::copy(Ptr, Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            euler_world(e);
            let count = case.word(0);
            let source = euler_key(e, count, 1, 8, 3);
            let dest = e.mem.alloc(0x48);
            e.mem.write(dest, &[0xaa; 0x48]);
            vec![dest, source]
        })
        .run()
        .assert_same();
}

#[test]
fn anim_euler_array_and_fill() {
    // The array: none, one and more keys built by 00a29a70.
    Diff::new(entry!(
        0x00a2_9db0,
        anim_keys::euler_keys::array(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(bd_array_setup)
    .run()
    .assert_same();
    // The fill: one axis with keys, one without, the count 0 and not.
    Diff::new(entry!(0x00a2_9e00, anim_keys::euler_keys::fill(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            euler_world(e);
            let key = euler_key(e, case.word(0), 1, 8, 0);
            let keys = e.mem.u32(key + EULER_KEYS + 4);
            e.mem.set_u32(
                key + EULER_KEYS + 4,
                if case.word(0) == 2 { 0 } else { keys },
            );
            vec![key]
        })
        .run()
        .assert_same();
}

#[test]
fn anim_euler_insert() {
    // No keys at all (the array made, or the allocation failing) and an existing array; each axis's
    // insert answered.
    Diff::new(entry!(
        0x00a2_9e40,
        anim_keys::euler_keys::insert(f32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
    ])
    .expect_stops(|case| case.word(0) == 0 && case.word(3) == 1)
    .setup(|e, case| {
        euler_world(e);
        // The allocator fails the 0x4c-byte request when the case says so (a word the double
        // reads, since a registered function may not capture).
        e.mem.set_u32(0x011f_3500, case.word(3));
        e.register(0x00aa_3e40, |e, a| {
            if a[1] == 0x4c && e.mem.u32(0x011f_3500) == 1 {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[1]).into_ret()
            }
        });
        e.register(0x00aa_4060, |_, _| Ret::default());
        e.register(0x0040_1050, |_, _| Ret::default());
        let start_count = case.word(0);
        let axis_count = case.word(1);
        let key = euler_key(e, axis_count, 1, 8, 0);
        let keys_at = e.mem.alloc(4);
        e.mem.set_u32(keys_at, key);
        let count_at = e.mem.alloc(4);
        e.mem.set_u32(count_at, start_count);
        vec![0x3f80_0000, keys_at, count_at]
    })
    .run()
    .assert_same();
}

/// A stream whose read function writes the next word of `script` into each destination (a word
/// past the end reads 0), answering 4 bytes.
fn bd_scripted_stream(e: &mut Engine, script: &[u32]) -> u32 {
    let stream = e.mem.alloc(0x300);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(input + 8, 0x0099_2000);
    let script = script.to_vec();
    let position = e.mem.alloc(4);
    e.register_double(0x0099_2000, move |e, a| {
        let i = e.mem.u32(position) as usize;
        let word = script.get(i).copied().unwrap_or(0);
        e.mem.set_u32(position, i as u32 + 1);
        e.mem.set_u32(a[1], word);
        4u32.into_ret()
    });
    stream
}

/// The load's world: the tables, an old or a new file version, and a stream whose words are
/// `script`. Answers the stream.
fn euler_load_world(e: &mut Engine, old_version: bool, script: &[u32]) -> u32 {
    euler_world(e);
    let stream = bd_scripted_stream(e, script);
    e.mem.set_u32(
        stream + 0xd8,
        if old_version {
            0x0a01_0000
        } else {
            0x0a01_0070
        },
    );
    stream
}

#[test]
fn anim_euler_load() {
    // The file version (older: a word read and dropped first), the axes' counts (7, 0 and 5: the
    // middle one reads no type) and types.
    Diff::new(entry!(0x00a2_9f00, anim_keys::euler_keys::load(Ptr, Ptr)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let script = if case.word(0) == 1 {
                [0x1234_5678, 7, 1, 0, 5, 2]
            } else {
                [7, 1, 0, 5, 2, 0]
            };
            let stream = euler_load_world(e, case.word(0) == 1, &script);
            let key = e.mem.alloc(0x48);
            e.mem.write(key, &[0xee; 0x48]);
            vec![key, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn anim_euler_save() {
    // The single key save: an axis with keys written through the save table, one without.
    Diff::new(entry!(
        0x00a2_9fe0,
        anim_keys::euler_keys::save_key(Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        euler_world(e);
        let stream = bd_output_stream(e);
        let key = euler_key(e, case.word(0), 1, 8, 0);
        vec![stream, key]
    })
    .run()
    .assert_same();
    // The array save: none, one and two keys.
    Diff::new(entry!(
        0x00a2_a0e0,
        anim_keys::euler_keys::save_keys(Ptr, Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        euler_world(e);
        let stream = bd_output_stream(e);
        let count = case.word(0);
        let keys = e.mem.alloc(0x48 * (count + 1));
        for k in 0..count + 1 {
            let key = keys + 0x48 * k;
            e.mem.write(key, &[0; 0x48]);
            e.mem.set_u32(key + EULER_COUNTS, 1);
            e.mem.set_u32(key + EULER_TYPES, 1);
            let axis_keys = e.mem.alloc(8);
            e.mem.set_u32(key + EULER_KEYS, axis_keys);
        }
        vec![stream, keys, count]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_euler_create() {
    // None, one and two keys, each read by 00a29f00 from the stream.
    Diff::new(entry!(
        0x00a2_a070,
        anim_keys::euler_keys::create(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00aa_4060, |_, _| Ret::default());
        e.register(0x0040_1050, |_, _| Ret::default());
        let script = [7u32, 1, 0, 5, 2, 0, 0, 0, 0, 0, 0, 0];
        let stream = euler_load_world(e, false, &script);
        vec![stream, case.word(0)]
    })
    .run()
    .assert_same();
}
