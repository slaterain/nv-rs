//! The differential tests of the animation family's value interpolators and controllers (the compact
//! B-spline interpolator and its basis, the point, color, alpha, bool and visibility interpolators and
//! controllers, the path interpolator (its update, segment searches, point and arc length), the
//! ragdoll's relative rotation, the scene's direct controller updates) and the animation keys
//! family's Euler, Bezier derivative and bool keys, against their translations.
//!
//! The world: the exe's constants these read, the key types' tables holding the exe's functions, and
//! stand-in objects whose vtable slots log their words and answer from the object (a stand-in
//! interpolator at `o` answers the word at `o + 4` and writes the words from `o + 8` as its value;
//! its +0xd4 slot answers the word at `o + 0x20`). Real objects put the real function in a slot.
//!
//! The maths is native at the running thread's precision, so each comparison runs under both control
//! words ([`on_both`]): the other threads' with the floats as they come, the main thread's with them
//! in play ([`fold`]: magnitudes far from overflow and underflow, where the exe keeps the x87 exponent
//! range and `f32` does not).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::anim_keys::{self, bool_keys, pos_keys, rot_keys};
use engine_typed::animation::{self, bhk_blend, bools, bspline, colors, path};
use engine_typed::scene::{self, passes};
use std::cell::Cell;

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 5_000;
const FLOAT_SWEEP: usize = 24;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const QUARTER: u32 = 0x3e80_0000;
const THIRD: u32 = 0x3eaa_aaab;
/// `-FLT_MAX`, the unset marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;

/// `_ftol2_sse` and `_CIsqrt`: the C runtime family's, which these tests leave out (by address, the
/// translations on both sides).
const FTOL: u32 = 0x00ec_62c0;
const SQRT: u32 = 0x00ec_6040;
/// What the B-spline value functions do in place: `GetDegree3Basis` and the expansion.
const SPLINE_IN_PLACE: [u32; 2] = [0x00a6_2660, 0x00a8_9650];
/// What the animation keys family's float, position and bool `GenInterp`s do in place (the key
/// types' functions, the blend and the Hermite value).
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
const BOOL_STEP: u32 = 0x00a2_cc40;
/// A bool key function the family does not know (a stand-in in the table's type 1).
const BOOL_STAND_IN: u32 = 0x00ff_3100;
/// The invalid point (`011a9424`) and the bool key table (`011f3d08`).
const NO_POINT: u32 = 0x011a_9424;
const BOOL_TABLE: u32 = 0x011f_3d08;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
/// The path interpolator's callees by address: the allocator's table allocation and free and
/// `_CIfmod` (the C runtime family's, by address on both sides). `CalcRefFrame` (`00a3de50`) is the
/// animation family's, so it runs on both sides, and the position keys' frame function it calls
/// (`00a277c0`, a translation no family holds) stands in.
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const CI_FMOD: u32 = 0x00ec_913a;
const POS_KEY_FRAME: u32 = 0x00a2_77c0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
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

/// Any slot of a stand-in: logs `this` and its words, answers the word at `this + 4`.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    log(e, 0xffff, this);
    for w in a.iter().skip(1) {
        log(e, 0xfffe, *w);
    }
    ret(e.mem.u32(this + 4))
}

/// A stand-in's value update writing `n` words from `this + 8` to its fourth word (the value's
/// address) and answering the word at `this + 4`.
fn value_slot<const N: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x1000 + N, a[0]);
    for w in &a[1..] {
        log(e, 0x1100 + N, *w);
    }
    for k in 0..N {
        let w = e.mem.u32(a[0] + 8 + 4 * k);
        e.mem.set_u32(a[3] + 4 * k, w);
    }
    ret(e.mem.u32(a[0] + 4))
}

/// A stand-in's bool update: the byte at `this + 8` to the value's address.
fn bool_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x10a0, a[0]);
    for w in &a[1..] {
        log(e, 0x11a0, *w);
    }
    let b = e.mem.u8(a[0] + 8);
    e.mem.set_u8(a[3], b);
    ret(e.mem.u32(a[0] + 4))
}

/// A stand-in's "update at an unchanged time" test (+0xd4): the word at `this + 0x20`.
fn always_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x10d4, a[0]);
    ret(e.mem.u32(a[0] + 0x20))
}

/// A vtable of stand-in slots with `real` slots holding the given functions.
fn vtable(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + slot, *f);
    }
    vt
}

/// An object of `size` bytes with its own [`vtable`] and its words from +4.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)], w: &[u32]) -> u32 {
    let vt = vtable(e, real);
    let o = e.mem.alloc(size.max(4 + 4 * w.len() as u32));
    e.mem.set_u32(o, vt);
    words(e, o + 4, w);
    o
}

/// The exe's data these read, the key types' tables and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0102_1000,
        0x0102_3000,
        0x0102_4000,
        0x0102_9000,
        0x0103_0000,
        0x0103_2000,
        0x0103_4000,
        0x0106_c000,
        0x0109_6000,
        0x0109_9000,
        0x0109_a000,
        0x0109_c000,
        0x011a_8000,
        0x011a_9000,
        0x011f_3000,
        0x011f_4000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u32(0x0101_5f5c, LOWEST);
    e.mem.set_u32(0x0101_6248, HALF);
    // The length a point must be above to be normalised (the exe's double, 1e-6 as a float), and
    // for `CalcRefFrame` the matrix its frame starts as (the identity) and the up axis it crosses
    // the tangent with.
    words(e, 0x0101_7cf8, &[0xa000_0000, 0x3eb0_c6f7]);
    words(e, 0x011a_9448, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    words(e, 0x011a_9484, &[0, 0, ONE]);
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
    e.mem.set_u32(0x0102_3900, 0x7f7f_ffff);
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_u64(0x0103_0f28, 0.0001f64.to_bits());
    e.mem.set_u64(0x0103_4208, 6.0f64.to_bits());
    e.mem.set_u32(0x0106_c2e0, THIRD);
    e.mem.set_u32(0x0109_6324, LOWEST);
    e.mem.set_u32(0x0109_696c, LOWEST);
    e.mem.set_u32(0x0109_6b8c, LOWEST);
    e.mem
        .set_u64(0x0109_9ee0, f64::from(f32::from_bits(THIRD)).to_bits());
    e.mem.set_u32(0x0109_a914, 2);
    e.mem.set_u32(0x0109_a918, LOWEST);
    // `FastNormalize`'s centre, limits, slope and base, and the parameter correction's factors.
    e.mem.set_u64(0x0109_c9d8, 0x3fea_545a_2000_0000);
    e.mem.set_u64(0x0109_c9d0, 0x3fe2_bc5a_2000_0000);
    let center = f64::from_bits(0x3fee_b0ab_2000_0000);
    e.mem.set_u64(0x0109_9680, center.to_bits());
    e.mem.set_u64(0x0109_9690, 0x3fed_496a_a000_0000);
    e.mem.set_u32(0x0109_9688, 0x3f26_f151);
    e.mem
        .set_u32(0x011f_3fec, ((-0.5 * center.powf(-1.5)) as f32).to_bits());
    e.mem
        .set_u32(0x011f_3ff0, ((1.0 / center.sqrt()) as f32).to_bits());
    // The invalid point and transform parts, the zero point and quaternion.
    words(e, NO_POINT, &[LOWEST; 3]);
    words(e, 0x011a_8400, &[LOWEST; 3]);
    words(e, 0x011f_3704, &[LOWEST; 4]);
    words(e, 0x011f_426c, &[0; 3]);
    words(e, 0x011f_49ec, &[0; 4]);
    // The path's quadrature (the exe's abscissas and weights).
    words(
        e,
        0x011a_854c,
        &[
            0x3d40_24c8,
            0x3e6c_4dc0,
            0x3f00_0000,
            0x3f44_ec90,
            0x3f73_fdb3,
        ],
    );
    words(
        e,
        0x011a_8538,
        &[
            0x3df2_9cf6,
            0x3e75_0ed1,
            0x3e91_a2b4,
            0x3e75_0ed1,
            0x3df2_9cf6,
        ],
    );
    // The key types' tables: float, position, rotation, bool, and the position derivatives.
    words(
        e,
        0x011f_3c90,
        &[
            0x00a2_9680,
            0x00a2_a560,
            0x00a2_6fe0,
            0x00a2_c610,
            0,
            0x00a2_d200,
        ],
    );
    words(
        e,
        0x011f_3ca8,
        &[0x00a2_7470, 0x00a2_a7f0, 0x00a2_7c80, 0x00a2_af70, 0, 0],
    );
    words(
        e,
        0x011f_3cc0,
        &[
            0x00a2_86e0,
            0x00a2_ab90,
            0x00a2_8d90,
            0x00a2_bc60,
            0x00a2_9b10,
            0x00a2_cf20,
        ],
    );
    words(e, BOOL_TABLE, &[0, BOOL_STAND_IN, 0, 0, 0, BOOL_STEP]);
    words(e, 0x011f_3c18, &[0, VT_FN + 0x400, 0x00a2_7d60, 0, 0, 0]);
    // The path searches' tolerance; a position interpolation the family does not know (key type 4).
    e.mem.set_u64(0x0103_2980, f64::from(0.0001f32).to_bits());
    e.mem.set_u32(0x011f_3cb8, VT_FN + 0x400);
    // The allocator's table allocation (a fresh block, logged) and free (logged), `_CIfmod` (the
    // dividend and divisor as doubles, the remainder in ST0) and `CalcRefFrame` (logs, writes a
    // quarter turn about z).
    e.register(TABLE_ALLOCATE, |e, a| {
        log(e, 0x1070, a[0]);
        ret(e.mem.alloc(a[0].clamp(4, 0x100)))
    });
    e.register(TABLE_FREE, |e, a| {
        log(e, 0x10f0, a[0]);
        ret(0)
    });
    e.register(CI_FMOD, |e, a| {
        log(e, 0x913a, a[1]);
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        let y = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
        ret_f(x % y)
    });
    // The frame function (cdecl: ratio, key, next key, key type, tangent, second vector, third
    // vector, curvature): logs the ratio and the type; the tangent is the key's point, the second
    // vector the next key's, the third their sum, the curvature the ratio.
    e.register(POS_KEY_FRAME, |e, a| {
        log(e, 0x77c0, a[0]);
        log(e, 0x1_77c0, a[3]);
        for k in 0..3 {
            let p = e.mem.u32(a[1] + 4 + 4 * k);
            let q = e.mem.u32(a[2] + 4 + 4 * k);
            let sum = f32::from_bits(p) + f32::from_bits(q);
            e.mem.set_u32(a[4] + 4 * k, p);
            e.mem.set_u32(a[5] + 4 * k, q);
            e.mem.set_u32(a[6] + 4 * k, sum.to_bits());
        }
        e.mem.set_u32(a[7], a[0]);
        ret(0)
    });
    // A bool key function the family does not know: the next key's byte, logged.
    e.register(BOOL_STAND_IN, |e, a| {
        log(e, 0x3100, a[0]);
        let b = e.mem.u8(a[2] + 4);
        e.mem.set_u8(a[3], b ^ 1);
        ret(0)
    });
    // A position derivative the family does not know: logs, writes its key's first three floats.
    e.register(VT_FN + 0x400, |e, a| {
        log(e, 0x0400, a[0]);
        for k in 0..3 {
            let w = e.mem.u32(a[1] + 4 + 4 * k);
            e.mem.set_u32(a[3] + 4 * k, w);
        }
        ret(0)
    });
    // The square root (its double argument in two words, the result in ST0), by address on both
    // sides ([`Vals::vals`]): the C runtime's own reaches `GetLastError` on a NaN or a negative.
    e.register(SQRT, |e, a| {
        log(e, 0x6040, a[1]);
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.sqrt())
    });
    for s in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
    e.register(VT_FN + 0x94, value_slot::<3>);
    e.register(VT_FN + 0x9c, value_slot::<1>);
    e.register(VT_FN + 0x8c, value_slot::<8>);
    e.register(VT_FN + 0xa0, bool_slot);
    e.register(VT_FN + 0xd4, always_slot);
}

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// What every test adds: the animation and animation keys families, the C runtime's by address,
/// NaN payloads, the call budget and the float sweep. Floats compare bit for bit.
trait Vals {
    fn vals(self) -> Diff;
}

impl Vals for Diff {
    fn vals(self) -> Diff {
        self.family(&animation::ANIMATION)
            .family(&anim_keys::ANIM_KEYS)
            .goes_by_address(&[FTOL, SQRT])
            .allow_nan_payloads()
            .max_calls(MAX_CALLS)
            .float_sweep(FLOAT_SWEEP)
    }
}

/// Floats a test sweeps (in play on main).
const SWEPT6: [Input; 6] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(THIRD),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
];

// ---- The compact B-spline interpolator and its basis ----

/// Times against a basis: 0, a quarter, a half, just below 1, 1, past it, a NaN, negative.
const BASIS_TIMES: &[u32] = &[
    0,
    QUARTER,
    HALF,
    0x3f40_0000,
    0x3f7f_ffff,
    ONE,
    0x3fc0_0000,
    NAN,
    0xbf00_0000,
    0x3dcc_cccd,
];

/// A basis (`NiBSplineBasis<float,3>`, 0x20 bytes) of `quantity` control points whose last time is
/// `last` (the cached range 1..4).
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

#[test]
fn values_degree3_basis() {
    Diff::new(entry!(0x00a6_2660, bspline::degree3_basis(Ptr) -> Ptr))
        .vals()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn values_basis_compute() {
    // The count (the general case, six, five, four, fewer, a negative one, a huge one); the time;
    // the cache hit or not.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_1e80,
            bspline::basis_compute(Ptr, f32, Ptr, Ptr)
        ))
        .vals()
        .inputs(&[
            Input::Of(&[7, 9, 12, 6, 5, 4, 3, 0xffff_fff0, 0x7fff_fff0]),
            Input::Of(BASIS_TIMES),
            Input::Of(&[0, 1]),
        ])
        .max_cases(400)
        .setup(|e, c| {
            world(e);
            let time = c.word(1);
            let last = if c.word(2) == 1 { time } else { 0x7777_7777 };
            let b = basis(e, c.word(0), last);
            let outs = block(e, 8, &[0x6666_6666; 2]);
            vec![b, time, outs, outs + 4]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_expand_compact() {
    // The count; pairs of compacted values (the extremes, zero, halves); the offset and range.
    on_both(|word| {
        Diff::new(entry!(
            0x00a8_9650,
            bspline::expand_compact(Ptr, u32, f32, f32, Ptr, u32)
        ))
        .vals()
        .inputs(&[
            Input::Of(&[0, 1, 4, 7]),
            Input::Of(&[0x7fff_8001, 0x0000_ffff, 0x4000_c000, 0x1234_8000]),
            Input::F32,
            Input::F32,
        ])
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let pair = c.word(1);
            let source = block(
                e,
                16,
                &[pair, pair.rotate_left(16), !pair, pair ^ 0x0101_0101],
            );
            let dest = block(e, 32, &[0x6666_6666; 8]);
            vec![source, 0x1234, bits(c, 2), bits(c, 3), dest, c.word(0)]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A spline's data (`NiBSplineData`, 0x18 bytes): float control points (from the case's floats at
/// `f`) and compact ones (a pseudo-random run of `i16`s), 80 of each.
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

/// A basis data (`NiBSplineBasisData`, 0x28 bytes) of `quantity` control points, never computed.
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
fn values_compacted_value_degree3() {
    // The dimension; the count; the handle; the time; the offset and range.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_26b0,
            bspline::compacted_value_degree3(Ptr, f32, Ptr, u32, Ptr, u32, f32, f32)
        ))
        .vals()
        .ignore_calls(&SPLINE_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[3, 4, 1, 0]),
                Input::Of(&[7, 10, 6, 5, 4]),
                Input::Of(&[0, 1, 2]),
                Input::Of(BASIS_TIMES),
                Input::F32,
                Input::F32,
            ],
            &SWEPT6,
        ]))
        .max_cases(700)
        .setup(|e, c| {
            world(e);
            let data = spline_data(e, c, 6);
            let bd = basis_data(e, c.word(1));
            let out = block(e, 16, &[0x6666_6666; 4]);
            vec![
                data,
                c.word(3),
                out,
                c.word(0),
                bd,
                c.word(2),
                bits(c, 4),
                bits(c, 5),
            ]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_value_degree3() {
    // The dimension; the count; the handle; the time; the control points' floats.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_2550,
            bspline::value_degree3(Ptr, f32, Ptr, u32, Ptr, u32)
        ))
        .vals()
        .ignore_calls(&SPLINE_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[3, 4, 1]),
                Input::Of(&[7, 10, 6, 5, 4]),
                Input::Of(&[0, 1, 2]),
                Input::Of(BASIS_TIMES),
            ],
            &SWEPT6,
        ]))
        .max_cases(600)
        .setup(|e, c| {
            world(e);
            let data = spline_data(e, c, 4);
            let bd = basis_data(e, c.word(1));
            let out = block(e, 16, &[0x6666_6666; 4]);
            vec![data, c.word(3), out, c.word(0), bd, c.word(2)]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A compact transform interpolator (0x60 bytes): its last time 1.0, start 0 and end 2, the spline
/// and basis data, the transform value (set, or every word unset), the curve handles (`none` bit 0
/// translation, 1 rotation, 2 scale: `0xffff`) and the offsets and half ranges from the case's
/// floats at `f`.
fn comp_interpolator(e: &mut Engine, case: &Case, none: u32, unset: bool, f: usize) -> u32 {
    let data = spline_data(e, case, f);
    let bd = basis_data(e, 7);
    let transform: [u32; 8] = if unset {
        [LOWEST; 8]
    } else {
        core::array::from_fn(|i| bits(case, f + i % 6))
    };
    let handle = |bit: u32, h: u32| if none & bit != 0 { 0xffff } else { h };
    let scalars: [u32; 6] = core::array::from_fn(|i| bits(case, f + (i + 2) % 6));
    let o = object(
        e,
        0x60,
        &[(0x8c, 0x00a5_0f60)],
        &[1, ONE, 0, 0x4000_0000, data, bd],
    );
    words(e, o + 0x1c, &transform);
    words(e, o + 0x3c, &[handle(1, 0), handle(2, 3), handle(4, 7)]);
    words(e, o + 0x48, &scalars);
    o
}

#[test]
fn values_comp_transform_update() {
    // The time (the last one, others, NaN); the curves there; the value set or unset.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_0f60,
            bspline::comp_transform_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&SPLINE_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[ONE, QUARTER, 0x3fa0_0000, NAN, 0x4000_0000]),
                Input::Of(&[0, 1, 2, 4, 7, 5]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT6,
        ]))
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let o = comp_interpolator(e, c, c.word(1), c.word(2) == 1, 3);
            let out = block(e, 0x20, &[0x6666_6666; 8]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_store_single_bspline() {
    // The blend's single interpolator a compact B-spline one (its update called directly): the
    // flags (manager controlled), the single time, the time, the curves there.
    on_both(|word| {
        Diff::new(entry!(
            0x00a4_0b30,
            animation::blend::store_single_value(Ptr<_>, f32, Ptr<_>, Ptr<_>) -> bool
        ))
        .vals()
        .ignore_calls(&SPLINE_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1]),
                Input::Of(&[HALF, LOWEST, ONE]),
                Input::Of(&[QUARTER, ONE, LOWEST]),
                Input::Of(&[0, 2]),
            ],
            &SWEPT6,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            world(e);
            let single = comp_interpolator(e, c, c.word(3), false, 4);
            let b = block(e, 0x30, &[0x5555_5555; 12]);
            e.mem.set_u8(b + 0xc, c.word(0) as u8);
            e.mem.set_u8(b + 0xe, 1);
            words(e, b + 0x18, &[single]);
            words(e, b + 0x20, &[c.word(1)]);
            let object = block(e, 0x40, &[0x7777_7777; 16]);
            let transform = block(e, 0x20, &[0x6666_6666; 8]);
            vec![b, c.word(2), object, transform]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The point interpolators and the material and alpha controllers ----

/// Times against keys at `0.25 + k / 2`: the interpolators' last time (1.0), before the first key, on
/// key 2, between keys, past the last, NaN, -FLT_MAX.
const KEY_TIMES: &[u32] = &[ONE, 0, 0x3fa0_0000, 0x3f9d_70a4, 0x4120_0000, NAN, LOWEST];

/// The key sizes per position key type (none, linear, Bezier, TCB).
const POINT_SIZES: [u32; 4] = [0x10, 0x10, 0x40, 0x4c];

/// The case's float `shift` places into the six at `f` (wrapping round within them).
fn six(case: &Case, f: usize, shift: usize) -> u32 {
    bits(case, f + shift % 6)
}

/// `count` keys of `size` bytes at times `0.25 + k / 2`, every other word from the case's floats at
/// `f`.
fn spread_keys(e: &mut Engine, case: &Case, f: usize, count: u32, size: u32) -> u32 {
    spread_keys_from(e, case, f, 0, count, size)
}

/// [`spread_keys`] from the float `shift` places into the six at `f`.
fn spread_keys_from(
    e: &mut Engine,
    case: &Case,
    f: usize,
    shift: usize,
    count: u32,
    size: u32,
) -> u32 {
    let keys = e.mem.alloc(size * count.max(1) + 0x50);
    for k in 0..count.max(1) + 1 {
        let key = keys + size * k;
        for w in (4..size).step_by(4) {
            e.mem
                .set_u32(key + w, six(case, f, shift + (k + w / 4) as usize));
        }
        e.mem.set_f32(key, 0.25 + k as f32 / 2.0);
    }
    keys
}

/// A point interpolator (0x20 bytes) at its last time 1.0 with its point (unset with `none`) and,
/// with `data`, position keys of `key_type` (`count` of them) from the case's floats `shift` places
/// into the six at `f`.
fn point_interpolator(e: &mut Engine, case: &Case, setup: [u32; 5], f: usize, shift: usize) -> u32 {
    let [data, key_type, count, last, none] = setup;
    let point = if none == 1 {
        [LOWEST; 3]
    } else {
        core::array::from_fn(|j| six(case, f, shift + j))
    };
    let d = if data == 1 {
        let size = POINT_SIZES[key_type as usize];
        let keys = spread_keys_from(e, case, f, shift, count, size);
        block(e, 0x18, &[0, 1, count, keys, key_type, size])
    } else {
        0
    };
    let o = object(e, 0x24, &[(0x94, 0x00a4_9870)], &[1, ONE]);
    words(e, o + 0xc, &point);
    words(e, o + 0x18, &[d, last]);
    o
}

#[test]
fn values_point3_update() {
    // The time; data or none; the key type; the count; the last index; the point set or unset.
    on_both(|word| {
        Diff::new(entry!(
            0x00a4_9870,
            colors::point3_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&POINT_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(KEY_TIMES),
                Input::Of(&[1, 0]),
                Input::Of(&[1, 0, 2, 3]),
                Input::Of(&[5, 1, 2]),
                Input::Of(&[0, 3]),
                Input::Of(&[0, 1]),
            ],
            &SWEPT6,
        ]))
        .max_cases(800)
        .setup(|e, c| {
            world(e);
            let setup = [c.word(1), c.word(2), c.word(3), c.word(4), c.word(5)];
            let o = point_interpolator(e, c, setup, 6, 0);
            let out = block(e, 0xc, &[0x6666_6666; 3]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A stand-in interpolator giving the point (or value) `value` (answer `gives`), its +0xd4 answer
/// `always`.
fn stand_in(e: &mut Engine, gives: u32, value: &[u32], always: u32) -> u32 {
    let o = object(e, 0x30, &[], &[gives]);
    words(e, o + 8, value);
    words(e, o + 0x20, &[always]);
    o
}

/// An interpolator of the kind `kind` for the point blends and the controllers: 0 none, 1 a stand-in
/// that gives the case's point, 2 one that gives nothing, 3 the real point interpolator at its last
/// time (it copies its point out), 4 the real one with linear keys; from the case's floats `shift`
/// places into the six at `f`.
fn point_source(e: &mut Engine, case: &Case, kind: u32, f: usize, shift: usize) -> u32 {
    let point: [u32; 3] = core::array::from_fn(|j| six(case, f, shift + j));
    match kind {
        0 => 0,
        1 => stand_in(e, 1, &point, 0),
        2 => stand_in(e, 0x100, &point, 1),
        3 => point_interpolator(e, case, [0, 1, 0, 0, 0], f, shift),
        _ => point_interpolator(e, case, [1, 1, 5, 0, 0], f, shift),
    }
}

/// A point blend interpolator (0x40 bytes): the flags, the array size, the count, the single
/// interpolator and time; items of `kinds` ([`point_source`]), each weight 0.5, 1/3, -0.25, NaN or 1
/// by `weights` (two bits each), each update time 0.5 or -FLT_MAX by `times` (a bit each).
fn point_blend(e: &mut Engine, case: &Case, setup: [u32; 6], f: usize) -> u32 {
    let [flags, size, count, kinds, weights, times] = setup;
    let b = block(e, 0x40, &[0x5555_5555; 16]);
    e.mem.set_u8(b + 0xc, flags as u8);
    e.mem.set_u8(b + 0xd, size as u8);
    e.mem.set_u8(b + 0xe, count as u8);
    let items = e.mem.alloc(4 * 0x18);
    for i in 0..4u32 {
        let item = items + 0x18 * i;
        let interpolator = point_source(e, case, (kinds >> (4 * i)) & 0xf, f, i as usize);
        let weight = [HALF, THIRD, 0xbe80_0000, NAN][((weights >> (2 * i)) & 3) as usize];
        let time = if (times >> i) & 1 != 0 { LOWEST } else { HALF };
        words(e, item, &[interpolator, 0x7777_7777, weight, 0, 0, time]);
    }
    let single = point_source(e, case, kinds & 0xf, f, 0);
    words(e, b + 0x14, &[items, single, 0x5555_5555, HALF]);
    b
}

/// Item kinds (a nibble each), weights (two bits each) and update times (a bit each).
const KINDS: &[u32] = &[0x1111, 0x0213, 0x4120, 0x2222, 0x0001, 0x3331];
const WEIGHTS: &[u32] = &[0x00, 0x1b, 0xe4, 0x33, 0xc0];
const TIMES: &[u32] = &[0, 0b0100, 0b1111];

#[test]
fn values_blend_point3_store_single() {
    // The flags; the single interpolator's kind; its time; the time.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_5b90,
            colors::blend_point3_store_single(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&POINT_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1]),
                Input::Of(&[1, 2, 3, 4]),
                Input::Of(&[HALF, LOWEST]),
                Input::Of(&[ONE, HALF, LOWEST, NAN, SNAN]),
            ],
            &SWEPT6,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            world(e);
            let b = point_blend(e, c, [c.word(0), 4, 1, c.word(1), 0, 0], 4);
            words(e, b + 0x20, &[c.word(2)]);
            let out = block(e, 0xc, &[0x6666_6666; 3]);
            vec![b, c.word(3), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_blend_point3_blend_values() {
    // The items' kinds, weights and times; the flags; the array size; the time.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_5c30,
            colors::blend_point3_blend_values(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&POINT_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(KINDS),
                Input::Of(WEIGHTS),
                Input::Of(TIMES),
                Input::Of(&[0, 1]),
                Input::Of(&[4, 0, 2]),
                Input::Of(&[HALF, LOWEST, ONE]),
            ],
            &SWEPT6,
        ]))
        .max_cases(800)
        .setup(|e, c| {
            world(e);
            let setup = [c.word(3), c.word(4), 2, c.word(0), c.word(1), c.word(2)];
            let b = point_blend(e, c, setup, 6);
            let out = block(e, 0xc, &[0x6666_6666; 3]);
            vec![b, c.word(5), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_blend_point3_update() {
    // The count (none, one, several); the items; the time.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_5e00,
            colors::blend_point3_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&POINT_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0x1111, 0x0213]),
                Input::Of(&[HALF, SNAN, ONE]),
            ],
            &SWEPT6,
        ]))
        .max_cases(200)
        .setup(|e, c| {
            world(e);
            let b = point_blend(e, c, [0, 4, c.word(0), c.word(1), 0x1b, 0], 3);
            let out = block(e, 0xc, &[0x6666_6666; 3]);
            vec![b, c.word(2), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A time controller (0x40 bytes) for the material, alpha and visibility controllers: its flags
/// (`u16` +8), last time 1.5 (+0x20), scaled time 1.0 (+0x28), target, interpolator, and the
/// material color selector (+0x38).
fn time_controller(
    e: &mut Engine,
    flags: u32,
    target: u32,
    interpolator: u32,
    selector: u32,
) -> u32 {
    let c = object(e, 0x40, &[], &[0x5555_5555]);
    e.mem.set_u16(c + 8, flags as u16);
    words(e, c + 0x20, &[0x3fc0_0000, 0, ONE, target, 0, interpolator]);
    e.mem.set_u16(c + 0x38, selector as u16);
    c
}

/// An update data: its time (1.5, the controller's last time, or 2.0) and bytes after it.
fn update_data(e: &mut Engine, same: u32) -> u32 {
    let time = if same == 1 { 0x3fc0_0000 } else { 0x4000_0000 };
    block(e, 0x10, &[time, 0x0101_0000, 0x0303_0302])
}

/// The time controllers' flags (8 is the active flag: `DontDoUpdate` skips without it): active,
/// inactive, active and forced, forced, active with 0x80.
const CONTROLLER_FLAGS: &[u32] = &[8, 0, 0x28, 0x20, 0x88];

#[test]
fn values_material_color_update() {
    // The flags; the update's time the last one or not; the interpolator's kind; its +0xd4 answer; the
    // selector; the color (the floats' classes: NaN, -0, beyond 1).
    on_both(|word| {
        Diff::new(entry!(0x00a4_b580, colors::material_color_update(Ptr, Ptr)))
            .vals()
            .ignore_calls(&POINT_IN_PLACE)
            .inputs(&inputs(&[
                &[
                    Input::Of(CONTROLLER_FLAGS),
                    Input::Of(&[0, 1]),
                    Input::Of(&[1, 0, 2, 3, 4]),
                    Input::Of(&[0, 1]),
                    Input::Of(&[2, 3, 1, 0xa]),
                    Input::F32,
                    Input::F32,
                    Input::F32,
                ],
                &SWEPT6,
            ]))
            .max_cases(800)
            .setup(|e, c| {
                world(e);
                let source = point_source(e, c, c.word(2), 5, 0);
                if c.word(2) == 1 || c.word(2) == 2 {
                    words(e, source + 8, &[bits(c, 5), bits(c, 6), bits(c, 7)]);
                    words(e, source + 0x20, &[c.word(3)]);
                }
                let material = block(e, 0x50, &[0x4444_4444; 20]);
                let ctl = time_controller(e, c.word(0), material, source, c.word(4));
                let update = update_data(e, c.word(1));
                vec![ctl, update]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

/// A float interpolator for the alpha controller: 0 none, 1 a stand-in giving the case's float, 2
/// one giving nothing, 3 the real float interpolator at its last time (it copies its value out).
fn float_source(e: &mut Engine, case: &Case, kind: u32, always: u32, f: usize) -> u32 {
    match kind {
        0 => 0,
        1 => stand_in(e, 1, &[bits(case, f)], always),
        2 => stand_in(e, 0, &[bits(case, f)], always),
        _ => {
            let o = object(
                e,
                0x24,
                &[(0x9c, 0x00a3_c6d0)],
                &[1, ONE, bits(case, f), 0, 0],
            );
            words(e, o + 0x20, &[always]);
            o
        }
    }
}

#[test]
fn values_alpha_update() {
    // The flags; the update's time the last one or not; the interpolator's kind; its +0xd4 answer; the
    // value.
    on_both(|word| {
        Diff::new(entry!(0x00a5_6a00, colors::alpha_update(Ptr, Ptr)))
            .vals()
            .inputs(&inputs(&[
                &[
                    Input::Of(CONTROLLER_FLAGS),
                    Input::Of(&[0, 1]),
                    Input::Of(&[1, 0, 2, 3]),
                    Input::Of(&[0, 1]),
                    Input::F32,
                ],
                &SWEPT6,
            ]))
            .max_cases(400)
            .setup(|e, c| {
                world(e);
                let source = float_source(e, c, c.word(2), c.word(3), 4);
                let material = block(e, 0x50, &[0x4444_4444; 20]);
                let ctl = time_controller(e, c.word(0), material, source, 0);
                let update = update_data(e, c.word(1));
                vec![ctl, update]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

// ---- The bool keys, interpolators and the visibility controller ----

/// `count` bool keys (8 bytes: a time `0.25 + k / 2`, a value byte from bit `k` of `pattern`; key
/// `count` too, past the array).
fn bool_keys(e: &mut Engine, count: u32, pattern: u32) -> u32 {
    let keys = e.mem.alloc(8 * (count + 1));
    for k in 0..=count {
        e.mem.set_f32(keys + 8 * k, 0.25 + k as f32 / 2.0);
        words(e, keys + 8 * k + 4, &[(pattern >> (k % 32)) & 1 | 0x5500]);
    }
    keys
}

/// Key patterns: alternating, a run, all off, all on.
const PATTERNS: &[u32] = &[0x5555_5555, 0x0000_3c3c, 0, 0xffff_ffff];

#[test]
fn values_bool_gen_interp() {
    // The time; the key type (step, a function the family does not know); the count; the last index;
    // the pattern.
    on_both(|word| {
        Diff::new(entry!(
            0x00a2_9250,
            bool_keys::gen_interp(f32, Ptr, u32, u32, Ptr, u8) -> u8
        ))
        .vals()
        .ignore_calls(&[BOOL_STEP])
        .inputs(&[
            Input::Of(KEY_TIMES),
            Input::Of(&[5, 1]),
            Input::Of(&[12, 1, 2, 5]),
            Input::Of(&[0, 4, 11]),
            Input::Of(PATTERNS),
            Input::F32Swept(0x3f9d_70a4),
        ])
        .max_cases(800)
        .setup(|e, c| {
            world(e);
            let time = if c.word(0) == ONE {
                bits(c, 5)
            } else {
                c.word(0)
            };
            let keys = bool_keys(e, c.word(2), c.word(4));
            let last = block(e, 4, &[c.word(3)]);
            vec![time, keys, c.word(1), c.word(2), last, 8]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_bool_step() {
    // The ratio; the two keys' bytes.
    Diff::new(entry!(0x00a2_cc40, bool_keys::step(f32, Ptr, Ptr, Ptr)))
        .vals()
        .inputs(&[
            Input::Of(&[0, HALF, ONE, 0x3fc0_0000, NAN, 0xbf80_0000]),
            Input::Of(&[0x0100, 0x0001, 0x0302]),
        ])
        .setup(|e, c| {
            world(e);
            let key = block(e, 8, &[0, c.word(1) & 0xff]);
            let next = block(e, 8, &[0, c.word(1) >> 8]);
            let out = block(e, 4, &[0x6666_6666]);
            vec![c.word(0), key, next, out]
        })
        .run()
        .assert_same();
}

/// A bool interpolator (0x24 bytes; the timeline's adds the previous index and value): its last
/// time 1.0, value byte, data with `count` keys of `pattern` (or none), last index.
fn bool_interpolator(e: &mut Engine, real: u32, setup: [u32; 5]) -> u32 {
    let [data, count, pattern, value, last] = setup;
    let d = if data == 1 {
        let keys = bool_keys(e, count, pattern);
        block(e, 0x18, &[0, 1, count, keys, 5, 8])
    } else {
        0
    };
    let o = object(e, 0x24, &[(0xa0, real)], &[1, ONE, value | 0x7700, d, last]);
    words(e, o + 0x18, &[2, 1]);
    o
}

#[test]
fn values_bool_update() {
    // The time; data or none; the count; the value byte (off, on, unset); the last index.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_33c0,
            bools::bool_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&[BOOL_STEP])
        .inputs(&[
            Input::Of(&[ONE, HALF, 0x4040_0000, NAN, LOWEST]),
            Input::Of(&[1, 0]),
            Input::Of(&[5, 1, 0]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 3]),
            Input::Of(PATTERNS),
        ])
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let setup = [c.word(1), c.word(2), c.word(5), c.word(3), c.word(4)];
            let o = bool_interpolator(e, 0x00a5_33c0, setup);
            let out = block(e, 4, &[0x6666_6666]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_bool_channel_posed() {
    Diff::new(entry!(0x00a5_30a0, bools::bool_channel_posed(Ptr, u32) -> bool))
        .vals()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let o = bool_interpolator(e, 0x00a5_33c0, [c.word(0), 2, 1, c.word(1), 0]);
            vec![o, 7]
        })
        .run()
        .assert_same();
}

#[test]
fn values_timeline_keys() {
    Diff::new(entry!(
        0x00a5_2d20,
        bools::timeline_keys(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .vals()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let o = bool_interpolator(e, 0x00a5_2d80, [c.word(0), 3, 1, 0, 0]);
        let out = block(e, 12, &[0x6666_6666; 3]);
        vec![o, out, out + 4, out + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn values_timeline_update() {
    // The time; the count; the pattern; the last and previous indices; the previous value; data or
    // none; the value byte.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_2d80,
            bools::timeline_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&[BOOL_STEP])
        .inputs(&[
            Input::Of(&[ONE, HALF, 0x4040_0000, 0x3fa0_0000, NAN, LOWEST]),
            Input::Of(&[8, 3, 1]),
            Input::Of(PATTERNS),
            Input::Of(&[0, 2, 6]),
            Input::Of(&[0, 5, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 2]),
        ])
        .max_cases(900)
        .setup(|e, c| {
            world(e);
            let setup = [c.word(6), c.word(1), c.word(2), c.word(7), c.word(3)];
            let o = bool_interpolator(e, 0x00a5_2d80, setup);
            words(e, o + 0x18, &[c.word(4), c.word(5)]);
            let out = block(e, 4, &[0x6666_6666]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// Key patterns with one key apart from the rest: key 0, key 2 and key 7, each way round.
const LONE_PATTERNS: &[u32] = &[
    0x0000_0001,
    0xffff_fffe,
    0x0000_0004,
    0xffff_fffb,
    0x0000_0080,
    0xffff_ff7f,
];

#[test]
fn values_timeline_update_scans() {
    // Every combination (216) of the time (keys 0, 2 and 5), the count, a pattern with a lone
    // opposite key, the previous index (also the key search's last index) and the previous value:
    // pins where the two backward scans start and stop.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_2d80,
            bools::timeline_update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .ignore_calls(&[BOOL_STEP])
        .inputs(&[
            Input::Of(&[HALF, 0x3fa0_0000, 0x4040_0000]),
            Input::Of(&[8, 3]),
            Input::Of(LONE_PATTERNS),
            Input::Of(&[0, 2, 6]),
            Input::Of(&[0, 1]),
        ])
        .max_cases(216)
        .setup(|e, c| {
            world(e);
            let setup = [1, c.word(1), c.word(2), 0, c.word(3)];
            let o = bool_interpolator(e, 0x00a5_2d80, setup);
            words(e, o + 0x18, &[c.word(3), c.word(4)]);
            let out = block(e, 4, &[0x6666_6666]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}
#[test]
fn values_blend_bool_rtti() {
    Diff::new(entry!(0x00a5_6620, bools::blend_bool_rtti() -> Ptr))
        .vals()
        .run()
        .assert_same();
}

/// A bool interpolator for the bool blends and the visibility controller: 0 none, 1 a stand-in
/// giving the byte `value`, 2 one giving nothing, 3 the real bool interpolator at its last time.
fn bool_source(e: &mut Engine, kind: u32, value: u32, always: u32) -> u32 {
    match kind {
        0 => 0,
        1 => stand_in(e, 1, &[value], always),
        2 => stand_in(e, 0, &[value], always),
        _ => {
            let o = bool_interpolator(e, 0x00a5_33c0, [0, 0, 0, value, 0]);
            words(e, o + 0x20, &[always]);
            o
        }
    }
}

/// A bool blend interpolator (0x34 bytes): the flags, array size and count, items of `kinds` (a
/// nibble each) giving the bytes of `values`, weights by `weights` (two bits each: 0.5, 1/3,
/// -0.25, NaN) and update times by `times`; the single interpolator the first item's kind.
fn bool_blend(e: &mut Engine, setup: [u32; 7]) -> u32 {
    let [flags, size, count, kinds, values, weights, times] = setup;
    let b = block(e, 0x34, &[0x5555_5555; 13]);
    e.mem.set_u8(b + 0xc, flags as u8);
    e.mem.set_u8(b + 0xd, size as u8);
    e.mem.set_u8(b + 0xe, count as u8);
    let items = e.mem.alloc(4 * 0x18);
    for i in 0..4u32 {
        let item = items + 0x18 * i;
        let value = (values >> (8 * i)) & 0xff;
        let interpolator = bool_source(e, (kinds >> (4 * i)) & 0xf, value, 0);
        let weight = [HALF, THIRD, 0xbe80_0000, NAN][((weights >> (2 * i)) & 3) as usize];
        let time = if (times >> i) & 1 != 0 { LOWEST } else { HALF };
        words(e, item, &[interpolator, 0x7777_7777, weight, 0, 0, time]);
    }
    let single = bool_source(e, kinds & 0xf, values & 0xff, 0);
    words(e, b + 0x14, &[items, single, 0x5555_5555, HALF]);
    e.mem.set_u8(b + 0x30, 0x33);
    b
}

/// Item bytes: all on, mixed, all off, a 2.
const VALUES: &[u32] = &[0x0101_0101, 0x0001_0100, 0, 0x0102_0001];

#[test]
fn values_blend_bool_store_single() {
    // The flags; the single's kind and byte; its time; the time.
    Diff::new(entry!(
        0x00a5_66a0,
        bools::blend_bool_store_single(Ptr, f32, u32, Ptr) -> bool
    ))
    .vals()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2, 3]),
        Input::Of(VALUES),
        Input::Of(&[HALF, LOWEST]),
        Input::Of(&[ONE, HALF, LOWEST, NAN, SNAN]),
    ])
    .max_cases(300)
    .setup(|e, c| {
        world(e);
        let b = bool_blend(e, [c.word(0), 4, 1, c.word(1), c.word(2), 0, 0]);
        words(e, b + 0x20, &[c.word(3)]);
        let out = block(e, 4, &[0x6666_6666]);
        vec![b, c.word(4), 0x1234, out]
    })
    .run()
    .assert_same();
}

#[test]
fn values_blend_bool_blend_values() {
    // The items' kinds, bytes, weights and times; the flags; the array size; the time.
    on_both(|word| {
        Diff::new(entry!(
            0x00a5_6710,
            bools::blend_bool_blend_values(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        .inputs(&[
            Input::Of(&[0x1111, 0x0213, 0x3120, 0x2222, 0x0001]),
            Input::Of(VALUES),
            Input::Of(WEIGHTS),
            Input::Of(TIMES),
            Input::Of(&[0, 1]),
            Input::Of(&[4, 0, 2]),
            Input::Of(&[HALF, LOWEST, ONE]),
        ])
        .max_cases(900)
        .setup(|e, c| {
            world(e);
            let setup = [
                c.word(4),
                c.word(5),
                2,
                c.word(0),
                c.word(1),
                c.word(2),
                c.word(3),
            ];
            let b = bool_blend(e, setup);
            let out = block(e, 4, &[0x6666_6666]);
            vec![b, c.word(6), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_blend_bool_update() {
    // The count (none, one, several); the items; the time.
    Diff::new(entry!(
        0x00a5_6880,
        bools::blend_bool_update(Ptr, f32, u32, Ptr) -> bool
    ))
    .vals()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x1111, 0x0213]),
        Input::Of(&[HALF, SNAN, ONE]),
    ])
    .setup(|e, c| {
        world(e);
        let b = bool_blend(e, [0, 4, c.word(0), c.word(1), 0x0001_0100, 0x1b, 0]);
        let out = block(e, 4, &[0x6666_6666]);
        vec![b, c.word(2), 0x1234, out]
    })
    .run()
    .assert_same();
}

#[test]
fn values_vis_update() {
    // The flags; the update's time the last one or not; the interpolator's kind and byte; its +0xd4
    // answer; the target's hidden bit.
    Diff::new(entry!(0x00a4_4e10, bools::vis_update(Ptr, Ptr)))
        .vals()
        .inputs(&[
            Input::Of(CONTROLLER_FLAGS),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x10, 0x11]),
        ])
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let source = bool_source(e, c.word(2), c.word(3), c.word(4));
            let target = block(e, 0x40, &[0x4444_4444; 16]);
            words(e, target + 0x30, &[c.word(5)]);
            let ctl = time_controller(e, c.word(0), target, source, 0);
            let update = update_data(e, c.word(1));
            vec![ctl, update]
        })
        .run()
        .assert_same();
}

// ---- The Euler and Bezier keys, the path's arc length, the ragdoll and the scene ----

/// The float key sizes per key type (none, linear, Bezier, TCB).
const FLOAT_SIZES: [u32; 4] = [8, 8, 0x10, 0x1c];

/// An Euler rotation key (0x48 bytes): per axis `counts` (a nibble each) float keys of `types` (a
/// nibble each) from the case's floats at `f`, the last indices `last`.
fn euler_key(e: &mut Engine, case: &Case, counts: u32, types: u32, last: u32, f: usize) -> u32 {
    let key = block(e, 0x48, &[0x5555_5555; 18]);
    for axis in 0..3u32 {
        let count = (counts >> (4 * axis)) & 0xf;
        let key_type = (types >> (4 * axis)) & 0xf;
        let size = FLOAT_SIZES[key_type as usize];
        let keys = spread_keys_from(e, case, f, axis as usize, count, size);
        words(e, key + 0x14 + 4 * axis, &[count]);
        words(e, key + 0x20 + 4 * axis, &[key_type]);
        e.mem.set_u8(key + 0x2c + axis, size as u8);
        words(e, key + 0x30 + 4 * axis, &[keys]);
        words(e, key + 0x3c + 4 * axis, &[last]);
    }
    key
}

#[test]
fn values_euler() {
    // The time; each axis's key count and type; the last indices; the keys' floats.
    on_both(|word| {
        Diff::new(entry!(0x00a2_9b10, rot_keys::euler(f32, Ptr, u32, Ptr)))
            .vals()
            .ignore_calls(&[0x00a2_6b40])
            .inputs(&inputs(&[
                &[
                    Input::Of(KEY_TIMES),
                    Input::Of(&[0x555, 0x150, 0x002, 0x000, 0x511]),
                    Input::Of(&[0x111, 0x123, 0x302, 0x000]),
                    Input::Of(&[0, 3]),
                ],
                &SWEPT6,
            ]))
            .max_cases(600)
            .setup(|e, c| {
                world(e);
                let key = euler_key(e, c, c.word(1), c.word(2), c.word(3), 4);
                let out = block(e, 16, &[0x6666_6666; 4]);
                vec![c.word(0), key, 0x1234, out]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn values_rot_gen_interp_euler() {
    // `NiRotKey::GenInterp` of Euler keys (type 4, the real function in the table, done in place).
    on_both(|word| {
        Diff::new(entry!(
            0x00a2_8740,
            rot_keys::gen_interp(Ptr<_>, f32, Ptr, u32, u32, Ptr, u8) -> Ptr<_>
        ))
        .vals()
        .ignore_calls(&[0x00a2_9b10])
        .inputs(&inputs(&[
            &[
                Input::Of(KEY_TIMES),
                Input::Of(&[0x555, 0x021]),
                Input::Of(&[1, 3]),
            ],
            &SWEPT6,
        ]))
        .max_cases(200)
        .setup(|e, c| {
            world(e);
            let key = euler_key(e, c, c.word(1), 0x111, 0, 3);
            let result = block(e, 16, &[0x6666_6666; 4]);
            let last = block(e, 4, &[2]);
            vec![result, c.word(0), key, 4, c.word(2), last, 0x48]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_bezier_slope() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a2_7d60,
            pos_keys::bezier_slope(f32, Ptr, u32, Ptr)
        ))
        .vals()
        .inputs(&inputs(&[
            &[Input::Of(&[0, HALF, ONE, 0x3fc0_0000, NAN]), Input::F32],
            &SWEPT6,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            world(e);
            let key = spread_keys(e, c, 2, 1, 0x40);
            words(e, key + 0x34, &[bits(c, 1)]);
            let out = block(e, 12, &[0x6666_6666; 3]);
            vec![c.word(0), key, 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn values_bezier_curvature() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a2_7e40,
            pos_keys::bezier_curvature(f32, Ptr, u32, Ptr)
        ))
        .vals()
        .inputs(&inputs(&[
            &[Input::Of(&[0, HALF, ONE, 0x3fc0_0000, NAN]), Input::F32],
            &SWEPT6,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            world(e);
            let key = spread_keys(e, c, 2, 1, 0x40);
            words(e, key + 0x2c, &[bits(c, 1)]);
            let out = block(e, 12, &[0x6666_6666; 3]);
            vec![c.word(0), key, 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A path interpolator (0x60 bytes) whose path data holds four position keys of `key_type` (Bezier,
/// or 1: a derivative the family does not know) from the case's floats at `f`, or none.
fn path_interpolator(e: &mut Engine, case: &Case, key_type: u32, f: usize) -> u32 {
    let data = if key_type == 0 {
        0
    } else {
        let keys = spread_keys(e, case, f, 4, 0x40);
        block(e, 0x18, &[0, 1, 4, keys, key_type, 0x40])
    };
    let o = block(e, 0x60, &[0x5555_5555; 24]);
    words(e, o + 0x18, &[data]);
    o
}

#[test]
fn values_path_speed() {
    // The key type; the keys; the ratio.
    on_both(|word| {
        Diff::new(entry!(0x00a3_e5f0, path::speed(Ptr, u32, u32, f32) -> f32))
            .vals()
            .inputs(&inputs(&[
                &[
                    Input::Of(&[2, 1]),
                    Input::Of(&[0, 1, 2]),
                    Input::Of(&[0, HALF, ONE, 0x3e19_999a, NAN]),
                ],
                &SWEPT6,
            ]))
            .max_cases(300)
            .setup(|e, c| {
                world(e);
                let o = path_interpolator(e, c, c.word(0), 3);
                vec![o, c.word(1), c.word(1) + 1, c.word(2)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn values_path_length() {
    // The key type; the keys; the ratio.
    on_both(|word| {
        Diff::new(entry!(0x00a3_e680, path::length(Ptr, u32, u32, f32) -> f32))
            .vals()
            .inputs(&inputs(&[
                &[
                    Input::Of(&[2, 1]),
                    Input::Of(&[0, 2]),
                    Input::Of(&[0, HALF, ONE, 0x3e19_999a, NAN]),
                ],
                &SWEPT6,
            ]))
            .max_cases(200)
            .setup(|e, c| {
                world(e);
                let o = path_interpolator(e, c, c.word(0), 3);
                vec![o, c.word(1), c.word(1) + 1, c.word(2)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

/// Ratios between two path keys: 0, a half, 1, 0.15, a NaN.
const PATH_RATIOS: &[u32] = &[0, HALF, ONE, 0x3e19_999a, NAN];

#[test]
fn values_path_point() {
    // The key type (none, linear, Bezier, one the family does not know); the keys; the ratio.
    on_both(|word| {
        Diff::new(entry!(0x00a3_ddf0, path::point(Ptr, Ptr, u32, u32, f32) -> Ptr))
            .vals()
            .inputs(&inputs(&[
                &[
                    Input::Of(&[2, 1, 0, 4]),
                    Input::Of(&[0, 1, 2]),
                    Input::Of(PATH_RATIOS),
                ],
                &SWEPT6,
            ]))
            .max_cases(300)
            .setup(|e, c| {
                world(e);
                let o = path_interpolator(e, c, c.word(0), 3);
                let point = block(e, 0xc, &[0x6666_6666; 3]);
                vec![o, point, c.word(1), c.word(1) + 1, c.word(2)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

/// Partial length tables (four keys) and their totals: even steps, a zero-length segment, short
/// steps.
const PATH_TABLES: [([u32; 4], u32); 3] = [
    ([0, ONE, 0x4000_0000, 0x4040_0000], 0x4040_0000),
    ([0, HALF, HALF, 0x4000_0000], 0x4000_0000),
    ([0, 0x3e80_0000, 0x3f40_0000, ONE], ONE),
];

/// [`path_interpolator`] (its keys from the case's floats at `f`) with `count` keys, the flags, the
/// last path index and the partial lengths `table` of [`PATH_TABLES`] with its total (none for 3).
fn path_object(e: &mut Engine, c: &Case, key_type: u32, setup: [u32; 4], f: usize) -> u32 {
    let [count, flags, last, table] = setup;
    let o = path_interpolator(e, c, key_type, f);
    if key_type != 0 {
        let data = e.mem.u32(o + 0x18);
        e.mem.set_u32(data + 8, count);
    }
    e.mem.set_u16(o + 0xc, flags as u16);
    e.mem.set_u32(o + 0x10, last);
    if let Some((lengths, total)) = PATH_TABLES.get(table as usize) {
        let partial = block(e, 0x10, lengths);
        words(e, o + 0x20, &[partial, *total]);
    } else {
        words(e, o + 0x20, &[0, 0xbf80_0000]);
    }
    o
}

#[test]
fn values_path_total_length() {
    // The total (below 0 rebuilds the table); the key type; the count; an old table or none.
    on_both(|word| {
        Diff::new(entry!(0x00a3_e9a0, path::total_length(Ptr) -> f32))
            .vals()
            .inputs(&inputs(&[
                &[
                    Input::Of(&[0xbf80_0000, HALF, NAN, 0x8000_0000]),
                    Input::Of(&[2, 1]),
                    Input::Of(&[4, 1, 2]),
                    Input::Of(&[0, 3]),
                ],
                &SWEPT6,
            ]))
            .max_cases(200)
            .setup(|e, c| {
                world(e);
                let o = path_object(e, c, c.word(1), [c.word(2), 0, 0, c.word(3)], 4);
                e.mem.set_u32(o + 0x24, c.word(0));
                vec![o]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

/// Times along a path: 0, a half, 1, -0.25, 1.5, 0.9, a NaN, 2.5.
const PATH_TIMES: &[u32] = &[
    0,
    HALF,
    ONE,
    0xbe80_0000,
    0x3fc0_0000,
    0x3f66_6666,
    NAN,
    0x4020_0000,
];

#[test]
fn values_path_constant_speed_segment() {
    // The time; the partial lengths (3: one key, the first table); the key type.
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_ea60,
            path::constant_speed_segment(Ptr, f32, Ptr, Ptr, Ptr)
        ))
        .vals()
        .goes_by_address(&[CI_FMOD])
        .inputs(&inputs(&[
            &[
                Input::Of(PATH_TIMES),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[2, 1]),
            ],
            &SWEPT6,
        ]))
        .max_cases(300)
        .setup(|e, c| {
            world(e);
            let (count, table) = if c.word(1) == 3 {
                (1, 0)
            } else {
                (4, c.word(1))
            };
            let o = path_object(e, c, c.word(2), [count, 0x10, 0, table], 3);
            let outs: Vec<u32> = (0..3).map(|_| block(e, 4, &[0x6666_6666])).collect();
            vec![o, c.word(0), outs[0], outs[1], outs[2]]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// Times against the keys at 0.25, 0.75, 1.25 and 1.75: before, on the first, on a middle one,
/// between, on the last, past it, a NaN, a half.
const SEGMENT_TIMES: &[u32] = &[
    0,
    0x3e80_0000,
    0x3f40_0000,
    ONE,
    0x3fe0_0000,
    0x4000_0000,
    NAN,
    HALF,
];

#[test]
fn values_path_segment() {
    // The time; constant speed or by the key times; the last path index; the count.
    on_both(|word| {
        Diff::new(entry!(0x00a3_ec30, path::segment(Ptr, f32, Ptr, Ptr, Ptr)))
            .vals()
            .goes_by_address(&[CI_FMOD])
            .inputs(&inputs(&[
                &[
                    Input::Of(SEGMENT_TIMES),
                    Input::Of(&[0, 0x10]),
                    Input::Of(&[0, 1, 2, 3]),
                    Input::Of(&[4, 2]),
                ],
                &SWEPT6,
            ]))
            .max_cases(400)
            .setup(|e, c| {
                world(e);
                let o = path_object(e, c, 2, [c.word(3), c.word(1), c.word(2), 0], 4);
                let outs: Vec<u32> = (0..3).map(|_| block(e, 4, &[0x6666_6666])).collect();
                vec![o, c.word(0), outs[0], outs[1], outs[2]]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn values_path_update() {
    // The time (1.0: the interpolator's last time); the kept position invalid; the flags (follow,
    // constant speed); the percentage data (none, no keys, keys); the path data (keys, none, no keys).
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_f120,
            path::update(Ptr, f32, u32, Ptr) -> bool
        ))
        .vals()
        // `CalcRefFrame`'s point maths reaches leaves by address: the point constructor (`00416870`)
        // and, through the C runtime, its control word and status helpers.
        .goes_by_address(&[
            CI_FMOD,
            0x00a6_df40,
            0x0041_6870,
            0x00ed_2795,
            0x00ed_5abb,
            0x00ed_5ae4,
        ])
        .ignore_calls(&FLOAT_IN_PLACE)
        .inputs(&inputs(&[
            &[
                Input::Of(&[HALF, 0x3f40_0000, ONE, 0x3e80_0000]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 0x20, 0x10, 0x30]),
                Input::Of(&[2, 0, 1]),
                Input::Of(&[1, 0, 2]),
            ],
            &SWEPT6,
        ]))
        .max_cases(500)
        .setup(|e, c| {
            world(e);
            let o = path_object(e, c, 2, [4, c.word(2), 0, 0], 5);
            e.mem.set_u32(o + 8, ONE);
            match c.word(4) {
                0 => e.mem.set_u32(o + 0x18, 0),
                // Path data with no keys.
                2 => {
                    let data = e.mem.u32(o + 0x18);
                    e.mem.set_u32(data + 0xc, 0);
                }
                _ => {}
            }
            let percentage = match c.word(3) {
                0 => 0,
                k => {
                    let keys = if k == 2 {
                        block(e, 0x18, &[0, 0, HALF, QUARTER, ONE, ONE])
                    } else {
                        0
                    };
                    block(e, 0x18, &[0, 1, 3, keys, 1, 8])
                }
            };
            words(e, o + 0x14, &[0]);
            e.mem.set_u32(o + 0x1c, percentage);
            let rotation: Vec<u32> = (0..4).map(|j| six(c, 5, j)).collect();
            words(e, o + 0x3c, &rotation);
            let position: Vec<u32> = if c.word(1) == 1 {
                vec![LOWEST; 3]
            } else {
                (0..3).map(|j| six(c, 5, 2 + j)).collect()
            };
            words(e, o + 0x4c, &position);
            let out = block(e, 0x20, &[0x6666_6666; 8]);
            vec![o, c.word(0), 0x1234, out]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}
#[test]
fn values_relative_rotation() {
    // Two quaternions from every float class the harness has (SSE: the same on every thread).
    Diff::new(entry!(
        0x00c7_4ac0,
        bhk_blend::relative_rotation(Ptr, Ptr, Ptr)
    ))
    .vals()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32Swept(HALF),
        Input::F32Swept(THIRD),
        Input::F32Swept(0xbf40_0000),
        Input::F32Swept(0x3f35_04f3),
        Input::F32Swept(0x3e4c_cccd),
        Input::F32Swept(0xbf9d_70a4),
    ])
    .max_cases(600)
    .setup(|e, c| {
        world(e);
        let w = |i| c.f32(i).to_bits();
        let a = block(e, 16, &[w(0), w(2), w(4), w(6)]);
        let b = block(e, 16, &[w(1), w(3), w(5), w(7)]);
        let out = block(e, 16, &[0x6666_6666; 4]);
        vec![out, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn values_scene_controllers_direct() {
    // `NiProperty::Update` (the scene family) walking controllers whose `Update` slots hold the
    // animation family's (each idle: inactive, or with nothing to do) and a stand-in (any other update), in the order
    // `order` picks.
    Diff::new(entry!(0x00a5_d7c0, passes::property_update(Ptr, u32)))
        .vals()
        .family(&scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x28])])
        .setup(|e, c| {
            world(e);
            let updates = [
                0x00a3_6680,
                0x00a2_fbe0,
                0x00a2_e220,
                0x00c9_b090,
                0x00a4_b580,
                0x00a5_6a00,
                0x00a4_4e10,
                VT_FN + 0x90,
            ];
            let material = block(e, 0x50, &[0x4444_4444; 20]);
            let mut next = 0;
            for k in 0..updates.len() {
                let update = updates[(k + c.word(0) as usize) % updates.len()];
                let ctl = object(e, 0x60, &[(0x94, update)], &[0x5555_5555]);
                e.mem.set_u16(ctl + 8, c.word(1) as u16);
                words(e, ctl + 0x20, &[0x3fc0_0000, 0, ONE, 0, next, 0]);
                words(e, ctl + 0x38, &[0; 10]);
                if update == 0x00a4_b580 || update == 0x00a5_6a00 {
                    let source = stand_in(e, 1, &[HALF, HALF, HALF], 1);
                    words(e, ctl + 0x2c, &[material]);
                    words(e, ctl + 0x34, &[source]);
                    e.mem.set_u16(ctl + 0x38, 2);
                }
                next = ctl;
            }
            let property = block(e, 0x20, &[0x5555_5555; 8]);
            words(e, property + 0xc, &[next]);
            let update = update_data(e, 0);
            vec![property, update]
        })
        .run()
        .assert_same();
}
