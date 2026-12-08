//! The differential tests of the animation family's batch 8 (`engine_typed::animation`'s `accum`,
//! `transform`, `bone`, `sequence_update` and the queued update's helpers, and the keys family's
//! quaternion product, unit inverse and scaling) against their translations.
//!
//! The world: `NiQuatTransform`s from the case's floats with their parts unset (`-FLT_MAX`) by a
//! pattern; an accumulation blend interpolator with three items, each with a stand-in interpolator
//! (its transform `Update`, slot +0x8c, writes the transform its vtable holds and answers it; its
//! active range, slot +0xc0, writes the range its vtable holds), its weights and update times, and
//! its accumulation item (last time, last value, delta, reference frame) from the case; controller
//! sequences with their items, tags, notes, owner (active set and note listener) and partner; the
//! exe's constants. What stands in (on both sides): the C runtime's square root and `_CIfmod` (by
//! address), `fabs`'s NaN and exception paths (`00ed5837`, `00ed588c`), `InterlockedIncrement` and
//! `InterlockedDecrement`, `FindCorrespondingMorphFrame`, `NiTSet::Realloc`, a sequence's
//! `Deactivate`, the listener's handlers. Everything else runs: translated on one side, native on
//! the other.
//!
//! The maths is native at the running thread's precision (`f32` on main, `f64` on the AI threads),
//! so each comparison runs twice ([`on_both`]): under the other threads' control word with the
//! case's floats as they come, under the main thread's with them in play ([`fold`]: magnitudes far
//! from overflow and underflow, where the exe keeps the x87 exponent range and `f32` does not).
//! Floats compare bit for bit, NaN payloads aside.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::anim_keys::{self, quaternion};
use engine_typed::animation::{self, accum, bone, controllers, queued, sequence_update, transform};
use engine_typed::{dispatch, pathing};
use std::cell::Cell;

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 20_000;
const FLOAT_SWEEP: usize = 32;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
const QUARTER: u32 = 0x3e80_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const SIGN: u32 = 0x8000_0000;
/// `-FLT_MAX`, the unset marker (a finite float).
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;

/// `_CIsqrt` (the C runtime family's, left out here: a stand-in on both sides).
const SQRT: u32 = 0x00ec_6040;
/// `_CIfmod` (the C runtime family's): a stand-in on both sides, `fmod` of its two doubles.
const FMOD: u32 = 0x00ec_913a;
/// The stand-ins: `NiTSet::Realloc`, `Deactivate` (a sequence's slot +0x8c) and a note handler's
/// slot +4. `FindCorrespondingMorphFrame` (`00a32010`) is the animation family's, so it runs on both
/// sides.
const REALLOC: u32 = 0x00a3_11e0;
const DEACTIVATE: u32 = 0x00ff_2400;
const HANDLE_NOTE: u32 = 0x00ff_2404;
/// `NiStricmp` and `NiStrnicmp` (`cdecl`, stand-ins), which `FindCorrespondingMorphFrame` compares
/// the sequences' key texts with, and the morph tag's text and length (`011a8244`, `011a8248`).
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_STRNICMP: u32 = 0x00aa_1370;
const MORPH_TAG: u32 = 0x011a_8244;
/// `NiQuaternion`'s constructor from four floats (the keys family's), which the blend does in place
/// for its sum, and the negation and the scaling it does in place for each rotation.
const QUATERNION_SET: u32 = 0x00a6_db50;
const QUATERNION_NEGATE: u32 = 0x00a6_dbd0;
const QUATERNION_SCALE: u32 = 0x00a3_9120;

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

/// A float in play: its sign and mantissa kept, its exponent folded into 2^-8 .. 1 (so nothing
/// overflows where the exe keeps the x87 exponent range and `f32` does not); an infinity becomes 2
/// with its sign; zeros and NaNs as they come. (The unset marker folds too: the tests write it
/// where it is a marker.)
fn fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff && bits & 0x007f_ffff == 0 {
        return (bits & SIGN) | TWO;
    }
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

fn in_play(b: u32) -> u32 {
    if PLAY.with(Cell::get) {
        fold(b)
    } else {
        b
    }
}

/// The case's float `i`, in play when the running comparison says so; every NaN the one quiet NaN
/// (x87 and SSE pick between two NaNs differently, which the game can't see, and the bytes behind a
/// stack word compare exactly).
fn bits(case: &Case, i: usize) -> u32 {
    let b = case.f32(i).to_bits();
    in_play(if f32::from_bits(b).is_nan() { NAN } else { b })
}

/// Runs `test` under the other threads' word with the floats as they come, then under the main
/// thread's with them in play.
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

/// Any slot: logs `this` and its words, answers the vtable's answer word.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    log(e, 0xffff, this);
    for w in a.iter().skip(1) {
        log(e, 0xfffe, *w);
    }
    let vt = e.mem.u32(this);
    ret(e.mem.u32(vt + VT_SLOTS))
}

/// An interpolator's transform `Update` (slot +0x8c, `thiscall(this, time, object, transform)`):
/// logs its words, writes the vtable's eight transform words into the transform and answers the
/// vtable's answer word.
fn transform_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x8c, a[0]);
    for w in &a[1..] {
        log(e, 0x1_008c, *w);
    }
    let vt = e.mem.u32(a[0]);
    for k in 0..8 {
        let w = e.mem.u32(vt + VT_SLOTS + 4 + 4 * k);
        e.mem.set_u32(a[3] + 4 * k, w);
    }
    ret(e.mem.u32(vt + VT_SLOTS))
}

/// An interpolator's `GetActiveTimeRange` (slot +0xc0, `thiscall(this, &begin, &end)`): logs its
/// words, writes the vtable's two range words.
fn range_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xc0, a[0]);
    let vt = e.mem.u32(a[0]);
    let (begin, end) = (
        e.mem.u32(vt + VT_SLOTS + 0x24),
        e.mem.u32(vt + VT_SLOTS + 0x28),
    );
    e.mem.set_u32(a[1], begin);
    e.mem.set_u32(a[2], end);
    ret(0)
}

/// A vtable of stand-in slots whose answer word (after the slots) is `answer`, with the words
/// `data` after it.
fn vtable(e: &mut Engine, answer: u32, data: &[u32]) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS + 0x40);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    e.mem.set_u32(vt + VT_SLOTS, answer);
    words(e, vt + VT_SLOTS + 4, data);
    vt
}

/// An object of `size` bytes with its own [`vtable`].
fn object(e: &mut Engine, size: u32, answer: u32, data: &[u32]) -> u32 {
    let vt = vtable(e, answer, data);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// The exe's data the functions read and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_5000,
        0x0101_d000,
        0x0102_4000,
        0x0107_1000,
        0x0109_6000,
        0x0109_b000,
        0x011a_8000,
        0x011a_9000,
        0x011f_3000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    // The 2.0 `NiQuaternion::ToRotation` doubles with (`01011590`, a double): without it every
    // rotation's matrix is the identity.
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u32(0x0101_1d78, 0);
    e.mem.set_u32(0x0101_5f5c, LOWEST);
    e.mem.set_u32(0x0101_d890, 0x7f7f_ffff);
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(0x0107_18c0, 1e-5f32.to_bits());
    e.mem.set_u32(0x0109_696c, LOWEST);
    e.mem.set_u32(0x0109_6b8c, LOWEST);
    // The empty fixed string's handle.
    e.mem.set_u32(0x0109_b220, 0x0300_3f00);
    words(e, 0x011a_8400, &[LOWEST; 3]);
    words(e, 0x011f_3704, &[LOWEST; 4]);
    words(e, 0x011a_9448, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    words(e, 0x011a_9ea4, &[ONE, 0, 0, 0]);
    words(e, 0x011f_426c, &[0; 3]);
    e.register(SQRT, |e, a| {
        log(e, 0x6040, a[1]);
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.sqrt())
    });
    // The C runtime's NaN and exception paths of `fabs` (`_handle_qnan1`, `_except1`): they set
    // `errno` through the thread's data, which no Diff engine has. Each puts back the saved control
    // word (its last word, through `_ctrlfp`) and answers its value, as they do.
    e.register(0x00ed_5837, |e, a| {
        log(e, 0x5837, a[0]);
        leaf::ctrlfp(e, a[3], 0xffff);
        ret_f(f64::from_bits(u64::from(a[1]) | u64::from(a[2]) << 32))
    });
    e.register(0x00ed_588c, |e, a| {
        log(e, 0x588c, a[1]);
        leaf::ctrlfp(e, a[6], 0xffff);
        ret_f(f64::from_bits(u64::from(a[4]) | u64::from(a[5]) << 32))
    });
    // `InterlockedIncrement` and `InterlockedDecrement` (no import runs in a Diff).
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(FMOD, |e, a| {
        log(e, 0x913a, a[1]);
        let double = |i: usize| f64::from_bits(u64::from(a[i]) | (u64::from(a[i + 1]) << 32));
        ret_f(double(0) % double(2))
    });
    // The morph tag, and the two compares ignoring case (a prefix of the length given, the whole
    // text), each logging its first text.
    let tag = text(e, "morph:");
    words(e, MORPH_TAG, &[tag, 6]);
    e.register(NI_STRNICMP, |e, a| {
        log(e, 0x1370, a[0]);
        let n = a[2] as usize;
        let same = lower(e, a[0]).get(..n) == lower(e, a[1]).get(..n);
        ret(u32::from(!same))
    });
    e.register(NI_STRICMP, |e, a| {
        log(e, 0x1360, a[0]);
        ret(u32::from(lower(e, a[0]) != lower(e, a[1])))
    });
    e.register(REALLOC, |e, a| {
        log(e, 0x11e0, a[1]);
        let (set, size) = (a[0], a[1].min(0x40));
        let used = e.mem.u32(set + 8).min(size);
        let new = e.mem.alloc(4 * size.max(1));
        for i in 0..used {
            let w = e.mem.u32(e.mem.u32(set) + 4 * i);
            e.mem.set_u32(new + 4 * i, w);
        }
        words(e, set, &[new, size]);
        ret(0)
    });
    e.register(DEACTIVATE, |e, a| {
        log(e, 0x8c8c, a[0]);
        log(e, 0x1_8c8c, a[1]);
        log(e, 0x2_8c8c, a[2]);
        e.mem.set_u32(a[0] + 0x44, 0);
        ret(0)
    });
    e.register(HANDLE_NOTE, |e, a| {
        log(e, 0x4040, a[0]);
        log(e, 0x1_4040, a[1]);
        ret(0)
    });
    for s in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
    e.register(VT_FN + 0x8c, transform_slot);
    e.register(VT_FN + 0xc0, range_slot);
}

/// The case's eight floats, after the words of each test.
const FLOATS: [Input; 8] = [
    Input::F32,
    Input::F32Swept(HALF),
    Input::F32Swept(THIRD),
    Input::F32Swept(MINUS_ONE),
    Input::F32,
    Input::F32Swept(TWO),
    Input::F32Swept(QUARTER),
    Input::F32Swept(0x3f40_0000),
];

fn inputs(w: &[Input]) -> Vec<Input> {
    w.iter().chain(FLOATS.iter()).copied().collect()
}

/// The case's float number `k` of the eight at `f` (in turn), each round after the first negated
/// or halved, so neighbours differ. A NaN becomes 1.5: the tests put the one NaN where they want it
/// (x87 and SSE choose differently between two NaNs, a choice the game can't see but the bytes behind
/// a stack word show).
fn float(case: &Case, f: usize, k: usize) -> u32 {
    let b = bits(case, f + k % 8);
    let b = if f32::from_bits(b).is_nan() {
        0x3fc0_0000
    } else {
        b
    };
    match (k / 8) % 3 {
        0 => b,
        1 => b ^ SIGN,
        _ => in_play((f32::from_bits(b) * 0.5).to_bits()),
    }
}

/// A transform's eight words from the floats at `f` (starting at float `k`), each part unset
/// (`-FLT_MAX` in its tested float) by the bits of `unset`: 1 the translation, 2 the rotation, 4
/// the scale; 8, 16 and 32 a NaN in the rotation's, the translation's and the scale's tested float
/// instead (a NaN counts as set: each compare is unordered).
fn transform_words(case: &Case, f: usize, k: usize, unset: u32) -> [u32; 8] {
    let mut t: [u32; 8] = std::array::from_fn(|i| float(case, f, k + i));
    if unset & 1 != 0 {
        t[0] = LOWEST;
    }
    if unset & 2 != 0 {
        t[4] = LOWEST;
    }
    if unset & 4 != 0 {
        t[7] = LOWEST;
    }
    if unset & 8 != 0 {
        t[4] = NAN;
    }
    if unset & 16 != 0 {
        t[0] = NAN;
    }
    if unset & 32 != 0 {
        t[7] = NAN;
    }
    t
}

/// A transform (0x20 bytes) of [`transform_words`].
fn transform_at(e: &mut Engine, case: &Case, f: usize, k: usize, unset: u32) -> u32 {
    let t = transform_words(case, f, k, unset);
    block(e, 0x20, &t)
}

/// A result transform (0x20 bytes) filled with a pattern, so what is not written shows.
fn result_at(e: &mut Engine) -> u32 {
    block(e, 0x20, &[0x5a5a_5a5a; 8])
}

/// What every test adds: the families, the root and `fabs` as they go, NaN payloads, the call
/// budget, the float sweep.
trait Common {
    fn common(self) -> Diff;
    /// [`Common::common`] without the dispatch family, for what turns a point by a rotation's
    /// matrix: `NiMatrix3` times a point (`004b4500`, the dispatch family's) is native in `f64` on
    /// every thread, a few ulps from the exe's on main (its own test allows them), so here its
    /// translation runs on both sides and these comparisons stay bit for bit.
    fn turning(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        shared(self).family(&dispatch::DISPATCH)
    }

    fn turning(self) -> Diff {
        shared(self).goes_by_address(&[0x004b_4500])
    }
}

/// What [`Common::common`] and [`Common::turning`] share.
fn shared(d: Diff) -> Diff {
    d.family(&animation::ANIMATION)
        .family(&anim_keys::ANIM_KEYS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[SQRT, FMOD])
        .allow_nan_payloads()
        .max_calls(MAX_CALLS)
        .float_sweep(FLOAT_SWEEP)
}

// ---- The bone's setters and the matrix's column ----

#[test]
fn anim8_set_column() {
    on_both(|word| {
        Diff::new(entry!(
            0x004b_4660,
            bone::set_column(Ptr<_>, u32, f32, f32, f32)
        ))
        .common()
        .inputs(&inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32]))
        .setup(|e, case| {
            world(e);
            let m = block(e, 0x30, &[0x1111_1111; 12]);
            vec![m, case.word(0), bits(case, 1), bits(case, 2), bits(case, 3)]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_set_translate() {
    on_both(|word| {
        Diff::new(entry!(0x0044_0460, bone::set_translate(Ptr<_>, Ptr<_>)))
            .common()
            .inputs(&inputs(&[]))
            .setup(|e, case| {
                world(e);
                let bone = block(e, 0x70, &[0x3333_3333; 28]);
                let point = block(e, 0xc, &[bits(case, 0), bits(case, 1), bits(case, 4)]);
                vec![bone, point]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_abs_of() {
    on_both(|word| {
        Diff::new(entry!(0x0040_8820, bone::abs_of(f32) -> f32))
            .common()
            .inputs(&inputs(&[]))
            .setup(|e, case| {
                world(e);
                vec![bits(case, 0)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_set_scale() {
    on_both(|word| {
        Diff::new(entry!(0x0044_0490, bone::set_scale(Ptr<_>, f32)))
            .common()
            .inputs(&inputs(&[]))
            .setup(|e, case| {
                world(e);
                let bone = block(e, 0x70, &[0x3333_3333; 28]);
                vec![bone, bits(case, 0) ^ (bits(case, 3) & SIGN)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

// ---- NiQuatTransform ----

#[test]
fn anim8_transform_construct() {
    Diff::new(entry!(0x0049_4260, transform::construct(Ptr<_>) -> Ptr<_>))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 1 {
                // A signalling NaN as the fresh scale: stored quiet.
                e.mem.set_u32(0x0109_6b8c, 0x7f80_0001);
            }
            vec![result_at(e)]
        })
        .run()
        .assert_same();
}

/// The transform getters and tests on a transform of the case's floats with its parts unset by
/// the first word.
const UNSET: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 32, 48, 0x3a]);

#[test]
fn anim8_transform_translate_valid() {
    on_both(|word| {
        Diff::new(entry!(
            0x0049_42c0,
            transform::translate_valid(Ptr<_>) -> bool
        ))
        .common()
        .inputs(&inputs(&[UNSET]))
        .setup(|e, case| {
            world(e);
            vec![transform_at(e, case, 1, 0, case.word(0))]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_transform_rotate_of() {
    Diff::new(entry!(0x0048_d150, transform::rotate_of(Ptr<_>) -> Ptr<_>))
        .common()
        .inputs(&[Input::Of(&[0x0400_0000, 0xffff_fff8])])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn anim8_transform_scale_of() {
    on_both(|word| {
        Diff::new(entry!(0x0049_5460, transform::scale_of(Ptr<_>) -> f32))
            .common()
            .inputs(&inputs(&[UNSET]))
            .setup(|e, case| {
                world(e);
                vec![transform_at(e, case, 1, 0, case.word(0))]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_transform_all_unset() {
    on_both(|word| {
        Diff::new(entry!(0x00a3_9180, transform::all_unset(Ptr<_>) -> bool))
            .common()
            .inputs(&inputs(&[UNSET]))
            .setup(|e, case| {
                world(e);
                vec![transform_at(e, case, 1, 0, case.word(0))]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_transform_inverse() {
    on_both(|word| {
        Diff::new(entry!(0x00a3_85d0, transform::inverse(Ptr<_>, Ptr<_>)))
            .common()
            .inputs(&inputs(&[UNSET]))
            .setup(|e, case| {
                world(e);
                vec![transform_at(e, case, 1, 0, case.word(0)), result_at(e)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_transform_hier_invert() {
    on_both(|word| {
        Diff::new(entry!(0x00a3_86a0, transform::hier_invert(Ptr<_>, Ptr<_>)))
            .common()
            .inputs(&inputs(&[UNSET]))
            .setup(|e, case| {
                world(e);
                vec![transform_at(e, case, 1, 0, case.word(0)), result_at(e)]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

/// `HierInvert`'s rows in the exe's order of sums, on exact values: the rotation
/// (1/2, -1/2, -1/2, 0) inverts to a matrix whose middle row is (1/2, 1/2, -1/2), and the
/// translation (-2, -2^-23, 2^-23) makes that row's products 1, 2^-24 and 2^-24. At 24 bits
/// `(1 + 2^-24) + 2^-24` is 1 and `1 + (2^-24 + 2^-24)` is 1 + 2^-23. Written as they are (no
/// folding), under main's word.
#[test]
fn anim8_transform_hier_invert_order() {
    Diff::new(entry!(0x00a3_86a0, transform::hier_invert(Ptr<_>, Ptr<_>)))
        .common()
        .float_sweep(0)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let words = [
                0xc000_0000,
                0xb400_0000,
                0x3400_0000,
                HALF,
                HALF | SIGN,
                HALF | SIGN,
                0,
                ONE,
            ];
            vec![block(e, 0x20, &words), result_at(e)]
        })
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
}

/// The two transforms of `HierApply` and the product: each part unset by its own pattern.
fn two_transforms(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let this = transform_at(e, case, 2, 0, case.word(0));
    let other = transform_at(e, case, 2, 3, case.word(1));
    vec![this, result_at(e), other]
}

#[test]
fn anim8_transform_hier_apply() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_8830,
            transform::hier_apply(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .turning()
        .inputs(&inputs(&[UNSET, UNSET]))
        .setup(two_transforms)
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_transform_product() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_8a00,
            transform::product(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .inputs(&inputs(&[UNSET, UNSET]))
        .setup(two_transforms)
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The quaternions (the keys family's) ----

#[test]
fn anim8_quaternion_unit_inverse() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a6_dc00,
            quaternion::unit_inverse(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .inputs(&inputs(&[Input::Flag]))
        .setup(|e, case| {
            world(e);
            let q = transform_at(e, case, 1, 0, 0);
            // In place (the result the quaternion itself) or apart.
            let result = if case.word(0) == 1 { q } else { result_at(e) };
            vec![result, q]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_quaternion_product() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a2_bcf0,
            quaternion::product(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .common()
        .inputs(&inputs(&[Input::Of(&[0, 1, 2])]))
        .setup(|e, case| {
            world(e);
            let a = transform_at(e, case, 1, 0, 0);
            let b = transform_at(e, case, 1, 4, 0);
            // The result apart, over the left one or over the right one.
            let result = [result_at(e), a, b][case.word(0) as usize];
            vec![a, result, b]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_quaternion_scaled() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_9120,
            quaternion::scaled(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
        ))
        .common()
        .inputs(&inputs(&[Input::Flag]))
        .setup(|e, case| {
            world(e);
            let q = transform_at(e, case, 1, 1, 0);
            let result = if case.word(0) == 1 { q } else { result_at(e) };
            vec![q, result, bits(case, 1)]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The accumulation root's blend ----

/// A stand-in interpolator (0x10 bytes) whose `Update` answers `gave` with the transform `t` and
/// whose active range is `begin .. end`.
fn child(e: &mut Engine, gave: u32, t: [u32; 8], begin: u32, end: u32) -> u32 {
    let mut data = t.to_vec();
    data.extend_from_slice(&[begin, end]);
    object(e, 0x10, gave, &data)
}

/// The shape of an accumulation interpolator: the interpolator count, the flags (bit 0: manager
/// controlled), the reset mark, which items have no interpolator (bit `i`), the single index, the
/// accumulated transform's unset parts, the items' last values' and deltas' unset parts (four bits
/// an item; then from bit 12 two bits an item: a NaN translation, a NaN scale; bit 18: every
/// item's rotation a fixed one, each orthogonal to the sum of those before it), how the items'
/// last times stand to the time (0 equal, 1 before, 2 after), which children give nothing (bit
/// `i`), the weights' pattern.
struct Shape {
    count: u32,
    flags: u32,
    reset: u32,
    empty: u32,
    single: u32,
    accumulated: u32,
    parts: u32,
    last_time: u32,
    silent: u32,
    weights: u32,
}

/// The weights of the items by pattern: plain; one at 0; one equal to 1e-5 (the float at
/// `010718c0`: a tie, so it does not count); a NaN; all equal; inexact normalized weights (0.3,
/// 0.45, 0.25, and 1/3, 2/3, 0), where a weighted part rounded before its sum shows.
const WEIGHTS: [[u32; 3]; 7] = [
    [HALF, QUARTER, 0x3f40_0000],
    [HALF, 0, QUARTER],
    [0x3727_c5ac, HALF, QUARTER],
    [HALF, NAN, QUARTER],
    [THIRD, THIRD, THIRD],
    [0x3e99_999a, 0x3ee6_6666, QUARTER],
    [THIRD, 0x3f2a_aaab, 0],
];

/// The fixed rotations of the orthogonal shape (`w x y z`): each orthogonal to the sum of those
/// before it, the third with negative zeros, so the blend's dot products are +0 and -0.
const ORTHOGONAL: [[u32; 4]; 3] = [
    [ONE, 0, 0, 0],
    [0, ONE, 0, 0],
    [SIGN, SIGN, MINUS_ONE, SIGN],
];

/// An accumulation blend interpolator (0x58 bytes) of `shape`, its floats from the case at `f`; the
/// time is the case's float `f` (the time each item's update time and last time are set against).
fn accum_interpolator(e: &mut Engine, case: &Case, f: usize, s: &Shape) -> u32 {
    let time = bits(case, f);
    let a = object(e, 0x58, 0, &[]);
    words(e, a + 4, &[0; 0x15]);
    let vt = e.mem.u32(a);
    e.mem.set_u32(vt + 0x8c, 0x00a3_a580);
    e.mem.set_u32(a + 8, 0x5555_5555);
    e.mem.set_u8(a + 0xc, s.flags as u8);
    e.mem.set_u8(a + 0xd, 3);
    e.mem.set_u8(a + 0xe, s.count as u8);
    e.mem.set_u8(a + 0xf, s.single as u8);
    e.mem
        .set_u32(a + 0x20, [time, LOWEST, HALF][s.flags as usize % 3]);
    let accumulated = transform_words(case, f, 9, s.accumulated);
    words(e, a + 0x30, &accumulated);
    e.mem.set_u8(a + 0x54, s.reset as u8);
    let items = e.mem.alloc(3 * 0x18);
    let accums = e.mem.alloc(3 * 0x68);
    for i in 0..3u32 {
        let item = items + 0x18 * i;
        let k = 3 * i as usize;
        let unset_last = (s.parts >> (4 * i)) & 0xf;
        let nans = ((s.parts >> (12 + 2 * i)) & 3) << 4;
        let orthogonal = |mut t: [u32; 8]| {
            if s.parts & 0x4_0000 != 0 {
                t[3..7].copy_from_slice(&ORTHOGONAL[i as usize]);
            }
            t
        };
        let gave = u32::from(s.silent >> i & 1 == 0);
        // Each child's transforms: the case's floats with its own parts unset; its range around
        // the time.
        let t = transform_words(case, f, k + 1, (unset_last >> 1) | nans);
        let begin = in_play((f32::from_bits(time) - 1.0).to_bits());
        let end = in_play((f32::from_bits(time) + 1.0).to_bits());
        // The single item always has an interpolator (the exe's single store calls it).
        let c = if (s.empty & !(1 << s.single)) >> i & 1 != 0 {
            0
        } else {
            child(e, gave, t, begin, end)
        };
        let weight = WEIGHTS[s.weights as usize % 7][i as usize];
        words(
            e,
            item,
            &[c, weight, weight, i, float(case, f, k + 2), time],
        );
        let accum = accums + 0x68 * i;
        let last = match s.last_time {
            0 => time,
            1 => in_play((f32::from_bits(time) - 0.5).to_bits()),
            _ => in_play((f32::from_bits(time) + 0.5).to_bits()),
        };
        e.mem.set_u32(accum, last);
        let value = orthogonal(transform_words(case, f, k + 3, unset_last | nans));
        words(e, accum + 4, &value);
        let delta = orthogonal(transform_words(case, f, k + 5, (unset_last >> 2) | nans));
        words(e, accum + 0x24, &delta);
        let frame: [u32; 9] = std::array::from_fn(|j| float(case, f, k + 7 + j));
        words(e, accum + 0x44, &frame);
    }
    e.mem.set_u32(a + 0x14, items);
    e.mem.set_u32(a + 0x50, accums);
    a
}

/// The accumulation tests' words: the count, the flags, the reset mark, the empty items, the
/// single index, the accumulated transform's unset parts, the items' unset parts, the last times,
/// the silent children, the weights.
const ACCUM_WORDS: [Input; 10] = [
    Input::Of(&[2, 1, 3, 0]),
    Input::Of(&[0, 1, 2]),
    Input::Flag,
    Input::Of(&[0, 2, 1, 7]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 7, 2, 1, 4]),
    Input::Of(&[0, 0x777, 0x123, 0x757, 0x244, 0x1_9000, 0x2_6244, 0x4_0000]),
    Input::Of(&[1, 0, 2]),
    Input::Of(&[0, 1, 6]),
    Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
];

fn shape(case: &Case) -> Shape {
    Shape {
        count: case.word(0),
        flags: case.word(1),
        reset: case.word(2),
        empty: case.word(3),
        single: case.word(4),
        accumulated: case.word(5),
        parts: case.word(6),
        last_time: case.word(7),
        silent: case.word(8),
        weights: case.word(9),
    }
}

/// An accumulation interpolator of the case's shape, the time, the object word and an output
/// transform.
fn accum_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let a = accum_interpolator(e, case, ACCUM_WORDS.len(), &shape(case));
    let time = bits(case, ACCUM_WORDS.len());
    vec![a, time, 0x0abc_0de0, result_at(e)]
}

/// What the accumulation tests use: [`Common::turning`] (the items' translations are turned by
/// `NiMatrix3` times a point), the blend's in-place quaternion steps, many cases.
trait Accum {
    fn accum(self) -> Diff;
}

impl Accum for Diff {
    fn accum(self) -> Diff {
        self.turning()
            .ignore_calls(&[QUATERNION_SET, QUATERNION_NEGATE, QUATERNION_SCALE])
            .inputs(&inputs(&ACCUM_WORDS))
            .max_cases(768)
            .setup(accum_case)
    }
}

#[test]
fn anim8_accum_update() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_a580,
            accum::update(Ptr<_>, f32, Ptr<_>, Ptr<_>) -> bool
        ))
        .accum()
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_accum_store_single_value() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_97b0,
            accum::store_single_value(Ptr<_>, f32, Ptr<_>, Ptr<_>) -> bool
        ))
        .accum()
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_accum_single_step() {
    on_both(|word| {
        Diff::new(entry!(0x00a3_9530, accum::single_step(Ptr<_>, f32, Ptr<_>)))
            .accum()
            .setup(|e, case| {
                let w = accum_case(e, case);
                vec![w[0], w[1], w[2]]
            })
            .control_words(&[word])
            .run()
            .assert_same();
    });
}

#[test]
fn anim8_accum_item_step() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_9f60,
            accum::item_step(Ptr<_>, u32, f32, Ptr<_>)
        ))
        .accum()
        .setup(|e, case| {
            let w = accum_case(e, case);
            // The index word: the single index in its low byte, the rest of the word the
            // interpolator's upper bytes (as `Update` hands it) or a pattern.
            let index = case.word(4) | (w[0] & 0xffff_ff00) ^ (case.word(1) << 12);
            vec![w[0], index, w[1], w[2]]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// A float with its exponent set to 1..2 (sign and mantissa kept); zeros, NaNs, infinities and
/// the unset marker as they come.
fn one_range(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if bits == LOWEST || exponent == 0xff || bits & 0x7fff_ffff == 0 {
        bits
    } else {
        (bits & 0x807f_ffff) | (127 << 23)
    }
}

/// The blend of several with the items' last values and deltas in one exponent range (on both
/// control words), so their weighted parts meet in the sums: a part rounded before its sum, or
/// not, shows in the sum's float.
#[test]
fn anim8_accum_blend() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_9960,
            accum::blend(Ptr<_>, u32, u32, Ptr<_>) -> bool
        ))
        .accum()
        .setup(|e, case| {
            let w = accum_case(e, case);
            let accums = e.mem.u32(w[0] + 0x50);
            for i in 0..3u32 {
                for k in 0..16u32 {
                    let at = accums + 0x68 * i + 4 + 4 * k;
                    let b = e.mem.u32(at);
                    e.mem.set_u32(at, one_range(b));
                }
            }
            w
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

/// The transform controller's update with the accumulation blend in its interpolator's slot: the
/// slot answered directly (`bspline::transform_slot`).
#[test]
fn anim8_transform_controller_accum_slot() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_6680,
            controllers::transform_controller_update(Ptr<_>, Ptr<_>)
        ))
        .accum()
        .setup(|e, case| {
            let w = accum_case(e, case);
            // Disabled (flag 0x20): its scaled time the disabled time; the target a bone, the
            // interpolator the accumulation blend.
            let c = object(e, 0x60, 0, &[]);
            words(e, c + 4, &[0; 0x17]);
            e.mem.set_u8(c + 8, 0x20);
            let bone = block(e, 0x70, &[0x3333_3333; 28]);
            words(e, c + 0x28, &[w[1], bone, 0, w[0]]);
            e.mem.set_u32(0x0109_6324, w[1]);
            let data = block(e, 0x10, &[w[1], 0, 0, 0]);
            vec![c, data]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

// ---- The queued update's helpers and the manager's count ----

#[test]
fn anim8_flag_set() {
    Diff::new(entry!(0x0049_3880, queued::flag_set(Ptr<_>, u8, u8)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 0x100, 0xff02]),
            Input::Of(&[2, 0x81, 0xff, 0x302]),
            Input::Of(&[0, 0x5a, 0xff]),
        ])
        .setup(|e, case| {
            world(e);
            let a = block(e, 4, &[case.word(2) | 0x1234_0000]);
            vec![a, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn anim8_pending_set() {
    Diff::new(entry!(0x0049_39b0, queued::pending_set(Ptr<_>, u8)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x200]), Input::Of(&[0, 2, 0xff])])
        .setup(|e, case| {
            world(e);
            let a = block(e, 4, &[case.word(1)]);
            vec![a, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn anim8_pointer_init() {
    Diff::new(entry!(
        0x0063_3c90,
        queued::pointer_init(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let slot = block(e, 4, &[0x7777_7777]);
        let object = match case.word(0) {
            0 => 0,
            n => block(e, 8, &[0x0400_0000, n]),
        };
        vec![slot, object]
    })
    .run()
    .assert_same();
}

#[test]
fn anim8_sequence_count() {
    Diff::new(entry!(
        0x0049_5d00,
        controllers::sequence_count(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 3, 0xffff])])
    .setup(|e, case| {
        world(e);
        let m = block(e, 0x60, &[0x6666_6666; 24]);
        e.mem.set_u16(m + 0x34 + 0xa, case.word(0) as u16);
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn anim8_transform_controller_rtti() {
    Diff::new(entry!(0x00a3_6580, controllers::transform_controller_rtti() -> Ptr<_>))
        .common()
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The controller sequence ----

/// A tag's controller type handle by pattern: a name with `T` at 2 and `f` at 7 (`NiTransf...`),
/// one with only the `T`, the empty string's handle, none.
fn handle(e: &mut Engine, kind: u32) -> u32 {
    match kind {
        0 => {
            let h = block(e, 0x10, &[0; 4]);
            for (i, b) in b"NiTransformController".iter().take(12).enumerate() {
                e.mem.set_u8(h + i as u32, *b);
            }
            h
        }
        1 => {
            let h = block(e, 0x10, &[0; 4]);
            for (i, b) in b"NiTexture".iter().enumerate() {
                e.mem.set_u8(h + i as u32, *b);
            }
            h
        }
        2 => 0x0300_3f00,
        _ => 0,
    }
}

/// A zero-ended text.
fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 1);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(a + i, b);
    }
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

/// The text at `a` in lower case.
fn lower(e: &Engine, a: u32) -> String {
    (0u32..0x100)
        .map(|i| e.mem.u8(a + i))
        .take_while(|&b| b != 0)
        .map(|b| char::from(b).to_ascii_lowercase())
        .collect()
}

/// A sequence's text keys (`+0x20`, `NiTextKeyExtraData`: the count at `+0xc`, the keys at
/// `+0x10`, each a time and a text).
fn text_keys(e: &mut Engine, keys: &[(f32, &str)]) -> u32 {
    let array = e.mem.alloc(8 * keys.len() as u32);
    for (i, (time, s)) in (0u32..).zip(keys) {
        let t = text(e, s);
        words(e, array + 8 * i, &[time.to_bits(), t]);
    }
    block(e, 0x14, &[0, 0, 0, keys.len() as u32, array])
}

/// The partner's and the sequence's keys: two morph keys each (by the same names, in other
/// cases), and a key of another kind.
const PARTNER_KEYS: [(f32, &str); 3] = [(0.5, "Morph:Open"), (1.0, "start"), (1.5, "morph:close")];
const OWN_KEYS: [(f32, &str); 3] = [(0.25, "morph:open"), (1.25, "end"), (1.75, "MORPH:CLOSE")];

/// A controller sequence (0x80 bytes, its own vtable, `Deactivate` the stand-in): its state,
/// offset, ease start and end, destination frame and partner from `words` (the floats from the
/// case at `f`), three items (+0x14; each with an interpolator controller or none) and their tags
/// (+0x18, their handles by `tags`), its notes (+0x6c, count +0x70) with their times around the
/// time, its owner (+0x40) with its active set (+0x44) and note listener (+0x64).
fn sequence(e: &mut Engine, case: &Case, f: usize, w: [u32; 4], tags: u32, partner: u32) -> u32 {
    let [state, starts, notes, index] = w;
    let time = bits(case, f);
    let s = object(e, 0x80, 0, &[]);
    let vt = e.mem.u32(s);
    e.mem.set_u32(vt + 0x8c, DEACTIVATE);
    words(e, s + 4, &[0; 0x1f]);
    let items = e.mem.alloc(3 * 0x10);
    let ids = e.mem.alloc(3 * 0x14);
    for i in 0..3u32 {
        let controller = if tags >> (8 * i) & 0x80 != 0 {
            0
        } else {
            block(e, 0x20, &[0x4444_4444; 8])
        };
        words(e, items + 0x10 * i, &[0x1010_1010, controller, 0, 0]);
        let h = handle(e, tags >> (8 * i) & 3);
        words(e, ids + 0x14 * i, &[0x2020_2020, 0x2121_2121, h, 0, 0]);
    }
    words(e, s + 0xc, &[3, 0, items, ids]);
    e.mem.set_u32(s + 0x1c, float(case, f, 1));
    // The frequency, begin and end keys, last time, weighted last time, last scaled time.
    let last_scaled = float(case, f, 2);
    words(e, s + 0x28, &[ONE, 0, TWO, LOWEST, 0, last_scaled]);
    // The offset, the ease start and end, the destination frame, the partner.
    let near = |d: f32| in_play((f32::from_bits(time) + d).to_bits());
    let (offset, start, end, destination) = match starts {
        0 => (float(case, f, 3), near(-0.5), near(0.5), LOWEST),
        1 => (LOWEST, LOWEST, near(0.25), LOWEST),
        2 => (float(case, f, 3), near(0.25), near(-0.25), near(0.75)),
        3 => (float(case, f, 3), near(-0.5), near(-0.25), LOWEST),
        4 => (float(case, f, 3), time, time, LOWEST),
        // Both after the time: the ease holds the time at its start.
        _ => (float(case, f, 3), near(0.25), near(0.75), LOWEST),
    };
    words(
        e,
        s + 0x44,
        &[state, offset, start, end, destination, partner],
    );
    // The owner: the active set (+0x44: base, capacity, used) and the note listener.
    let owner = e.mem.alloc(0x70);
    let base = block(e, 8, &[0x0abc_0000, s]);
    words(e, owner + 0x44, &[base, 2, u32::from(index != 0)]);
    let handler = object(e, 0x10, 0, &[]);
    let hvt = e.mem.u32(handler);
    e.mem.set_u32(hvt + 4, HANDLE_NOTE);
    let entries = block(e, 8, &[0, 0]);
    let first = block(e, 8, &[0x7e7e, handler]);
    let second = block(e, 8, &[0x5e5e, handler]);
    words(e, entries, &[first, second]);
    let listener = block(e, 0x10, &[0, entries, 0x0002_0000]);
    e.mem.set_u32(owner + 0x64, listener);
    e.mem.set_u32(s + 0x40, owner);
    // The notes: their times around the time; the current index.
    let list = e.mem.alloc(4 * 4);
    for i in 0..4u32 {
        let t = near(-0.75 + 0.5 * i as f32);
        let key = if i % 2 == 0 { 0x7e7e } else { 0x5e5e };
        // With four notes the first's time is a NaN: the pass compares the frame's time with it and
        // stops there, as the exe's does (its compare is false for a NaN).
        let t = if notes == 4 && i == 0 { NAN } else { t };
        let note = block(e, 0x10, &[0, 0, key, t]);
        e.mem.set_u32(list + 4 * i, note);
    }
    if notes != 0 {
        e.mem.set_u32(s + 0x6c, list);
        e.mem.set_u16(s + 0x70, notes as u16);
    }
    e.mem
        .set_u16(s + 0x68, [0xffff, 0, 2, 3][index as usize % 4]);
    s
}

/// The sequence tests' words: the state, the ease's shape, the notes' count, the current note
/// index, the tags, the partner (none, in step, behind), the update flag.
const SEQUENCE_WORDS: [Input; 7] = [
    Input::Of(&[3, 0, 1, 2, 4, 5, 6, 7]),
    Input::Of(&[0, 1, 2, 3, 4, 5]),
    Input::Of(&[3, 0, 1, 4]),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[0x0001_0200, 0x0000_8003, 0x0080_0102, 0x0202_0202]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[1, 0, 0x100]),
];

/// A sequence of the case's words (with a partner, a second sequence of state 1, in step or
/// behind), the time and the update flag.
fn sequence_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let f = SEQUENCE_WORDS.len();
    // A morph's source (state 6) always has its partner.
    let partner_word = if case.word(0) == 6 {
        case.word(5).max(1)
    } else {
        case.word(5)
    };
    let partner = match partner_word {
        0 => 0,
        n => {
            let p = sequence(e, case, f, [1, 0, 0, 0], 0x8080_8080, 0);
            // In step: its last time is its offset plus the time; behind: not.
            let offset = e.mem.u32(p + 0x48);
            let last = f32::from_bits(offset) + f32::from_bits(bits(case, f));
            let last = if n == 1 { last } else { last - 1.0 };
            e.mem.set_u32(p + 0x34, in_play(last.to_bits()));
            e.mem.set_u32(p + 0x60, float(case, f, 4));
            let keys = text_keys(e, &PARTNER_KEYS);
            e.mem.set_u32(p + 0x20, keys);
            p
        }
    };
    let w = [case.word(0), case.word(1), case.word(2), case.word(3)];
    let s = sequence(e, case, f, w, case.word(4), partner);
    e.mem.set_u32(s + 0x60, float(case, f, 5));
    // The morph keys `FindCorrespondingMorphFrame` (the animation family's) reads on both sides.
    let keys = text_keys(e, &OWN_KEYS);
    e.mem.set_u32(s + 0x20, keys);
    vec![s, bits(case, f), case.word(6)]
}

trait Sequence {
    fn sequence(self) -> Diff;
}

impl Sequence for Diff {
    fn sequence(self) -> Diff {
        self.common()
            .inputs(&inputs(&SEQUENCE_WORDS))
            .max_cases(768)
            .setup(sequence_case)
    }
}

#[test]
fn anim8_sequence_update() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_4ba0,
            sequence_update::controller_sequence_update(Ptr<_>, f32, u8)
        ))
        .sequence()
        .control_words(&[word])
        .goes_by_address(&[0x00aa_1360, 0x00aa_1370])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_sequence_set_phase() {
    on_both(|word| {
        Diff::new(entry!(
            0x00a3_28b0,
            sequence_update::set_phase(Ptr<_>, f32, u8)
        ))
        .sequence()
        .setup(|e, case| {
            let w = sequence_case(e, case);
            // The phase, and whether the controllers get it.
            vec![w[0], bits(case, SEQUENCE_WORDS.len() + 1), case.word(6)]
        })
        .control_words(&[word])
        .run()
        .assert_same();
    });
}

#[test]
fn anim8_sequence_notify() {
    Diff::new(entry!(0x00a4_1410, sequence_update::notify(Ptr<_>, Ptr<_>)))
        .sequence()
        .setup(|e, case| {
            let w = sequence_case(e, case);
            let owner = e.mem.u32(w[0] + 0x40);
            let listener = e.mem.u32(owner + 0x64);
            // The handlers' count: none, one, both.
            e.mem.set_u16(listener + 0xa, (case.word(2) % 3) as u16);
            let key = [0x7e7e, 0x5e5e, 0x1234][case.word(3) as usize % 3];
            let note = block(e, 0x10, &[0, 0, key, 0]);
            vec![listener, note]
        })
        .run()
        .assert_same();
}

#[test]
fn anim8_sequence_add_unique() {
    Diff::new(entry!(
        0x00e7_ec00,
        sequence_update::add_unique(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        // The set's used count against its capacity (0: empty with none), the element
        // (in the set or not).
        let (capacity, used) = [(0, 0), (2, 1), (2, 2), (4, 3)][case.word(0) as usize];
        let base = block(e, 0x10, &[0x0a0a_0001, 0x0a0a_0002, 0x0a0a_0003, 0]);
        let set = block(e, 0xc, &[base, capacity, used]);
        let element = [0x0a0a_0001, 0x0a0a_0003, 0x0b0b_0b0b][case.word(1) as usize];
        let local = block(e, 4, &[element]);
        vec![set, local]
    })
    .run()
    .assert_same();
}
