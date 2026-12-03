//! The differential test of every typed function of the SpeedTree family's branch builder and indexed
//! geometry (`engine_typed::speedtree::{branch, indexedgeometry}`) against its translation.
//!
//! The world: the exe's constants these functions read (the doubles -1, 0, 0.5, 1, 90, the degrees
//! per radian, the near-zero length, the colour scale and the `rand` divisor; the floats of the bud,
//! leaf and child ranges), the `CIdvBranch` statics (a leaf info with leaf textures, the blossom and
//! other index vectors, the branch info list, the local leaves, the bud axis, the up vector, the
//! period and the ring offset, the marker level and the flags), and stand-ins for what lies outside
//! the family and has no state worth keeping: the C runtime's `cos`, `sin`, `acos`, `pow` and `fabs`
//! (plain `f64` maths), the splines' `Evaluate` and `ScaledVariance` (a line through two floats of
//! the spline object) and the random generator's `GetUniform` and `Reseed` (a fixed sequence from a
//! counter, reseeded by the seed), each answered as a float as the real ones answer, the frond
//! engine's guide (logging) and `_invalid_parameter_noinfo` (a counter). Everything else is the
//! game's own translation: the vectors' proxies, storage and inserts, the vector helpers of the
//! other units, the billboard leaves and the geometry's constructor.
//!
//! The crt family's `sqrt`, `_ftol2`, `rand` and `memcpy` are reached two ways. Most comparisons
//! call them by address (`sqrt` a stand-in, since its translation stops on a NaN at an import, and
//! `rand` a stand-in, since its translation needs the thread's C runtime data); the comparisons with
//! [`Tree::tree_crt`] name the crt family, so the native versions call its functions directly as
//! the game does (with `__getptd` standing in for the thread data `rand` reads).
//!
//! The family runs on main and on the loading threads ([`speedtree::SPEEDTREE`] is
//! `Threads::Both`), so every comparison runs under both control words, bit for bit: the x87 steps
//! are the exe's at each thread's precision on both sides. The float sweeps give every float
//! argument full mantissas at once, and the fixed rounding checks ([`ROUNDING_BY_THREAD`]) take
//! inputs where rounding every step to 24 bits (main) and rounding once at the store (the other
//! threads) give different floats, so a step done in the wrong precision fails under one of them.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{
    self, branch, frond_a, frond_b, frond_c, indexedgeometry, speedtreert_a, speedtreert_b,
    speedtreert_c, speedtreert_d, speedtreert_e, speedtreert_f, speedtreert_g, speedtreert_h,
    speedtreert_i, speedtreert_j, speedtreert_k,
};
use engine_typed::{crt, forms, scene};

// ---- The world ----

/// The stand-ins' log and counters.
const LOG: u32 = 0x0300_0000;
const LOG_SIZE: u32 = 0x1000;
/// The uniform sequence's counter and the invalid-parameter count.
const UNIFORM_COUNTER: u32 = LOG + 0xff0;
const INVALID_COUNT: u32 = LOG + 0xff4;
const RAND_STATE: u32 = LOG + 0xff8;
/// The thread data `_getptd` answers (the crt family's `rand` keeps its state at `+0x14`).
const THREAD_DATA: u32 = LOG + 0xe00;
/// Whether ParseString builds its string on the heap.
const HEAP_STRING: u32 = LOG + 0xfe0;

const OPERATOR_NEW: u32 = 0x0040_1000;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;
const ACOS: u32 = 0x00ec_a190;
const SQRT: u32 = 0x00ec_6054;
const RAND: u32 = 0x00ec_adb8;
/// `_getptd` and the C runtime's SSE2 switch (its page).
const GETPTD: u32 = 0x00ed_11de;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const SSE2_PAGE: u32 = 0x0127_0000;
const POW: u32 = 0x00ec_9ac0;
const ABSOLUTE_VALUE: u32 = 0x00ec_6cde;
const GET_UNIFORM: u32 = 0x00b3_f130;
const RESEED: u32 = 0x00b3_f160;
const SPLINE_EVALUATE: u32 = 0x00b3_7ad0;
const SCALED_VARIANCE: u32 = 0x00b3_7fa0;
const SPLINE_CONSTRUCT: u32 = 0x00b3_7660;
const PARSE_STRING: u32 = 0x00b3_ee40;
const FROND_BEGIN_GUIDE: u32 = 0x00b1_88d0;
const FROND_ADD_POINT: u32 = 0x00b1_8a60;
const FROND_END_GUIDE: u32 = 0x00b1_8b70;
/// The container proxy allocation (`cdecl`: a count, a hint), the children vector's constructor
/// and the 0x18-byte element vector's constructor (the flare vector's), the geometry's constructor
/// (`this`, the wind engine, the retain flag) and the levels setter.
const PROXY_ALLOCATE: u32 = 0x0044_d670;
const CHILDREN_CONSTRUCT: u32 = 0x00b1_e3e0;
const FLARES_CONSTRUCT: u32 = 0x00b3_1270;
const GEOMETRY_CONSTRUCT: u32 = 0x00b2_e810;
const SET_NUM_LOD_LEVELS: u32 = 0x00b2_fb30;

/// The statics.
const LEAF_INFO: u32 = 0x011f_8bf4;
const BRANCH_COUNTER: u32 = 0x011f_8bfc;
const FROND_ENGINE: u32 = 0x011f_8c00;
const WIND_BLEND_FLAG: u32 = 0x011f_8c04;
const UP_VECTOR: u32 = 0x011f_8c08;
const ANGLE_PERIOD: u32 = 0x011f_8c14;
const NON_BLOSSOM_INDICES: u32 = 0x011f_8c18;
const RING_ANGLE_OFFSET: u32 = 0x011f_8c30;
const BUD_AXIS: u32 = 0x011f_8c40;
const BRANCH_INFO_LIST: u32 = 0x011f_8c50;
const BLOSSOM_INDICES: u32 = 0x011f_8c68;
const LOCAL_LEAVES: u32 = 0x011f_8c80;
const WIND_MATRICES: u32 = 0x011f_8d88;
const EXPAND_LAST_FLAG: u32 = 0x011a_d148;
const LEVEL_MARKER: u32 = 0x011a_d14c;

/// Float bits.
const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const TWO: u32 = 0x4000_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const NAN: u32 = 0x7fc0_0000;
const TWO_PI: u32 = 0x40c9_0fdb;

/// The pages the world maps: the exe's constants and statics, and the log.
const PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_3000,
    0x0101_6000,
    0x0101_7000,
    0x0101_9000,
    0x0101_a000,
    0x0101_e000,
    0x0101_f000,
    0x0102_2000,
    0x0102_9000,
    0x0103_0000,
    0x0103_4000,
    0x0106_6000,
    0x0106_b000,
    0x0108_c000,
    0x010a_4000,
    0x010a_5000,
    0x011a_d000,
    0x011f_8000,
];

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

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn dbl(a: &[u32], at: usize) -> f64 {
    f64::from_bits(u64::from(a[at]) | (u64::from(a[at + 1]) << 32))
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x1f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

/// A fresh block (test memory) holding `w`.
fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32).max(4));
    words(e, a, w);
    a
}

/// A block from `operator new` (so the code may free it) holding `w`.
fn heap(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.call(OPERATOR_NEW, &args![size.max(4)]).u32();
    for offset in (0..size).step_by(4) {
        e.mem.set_u32(a + offset, 0);
    }
    words(e, a, w);
    a
}

/// A `std::vector` at `at` with a real proxy, `count` elements of `size` bytes from `elements` (each
/// element's words), room for `capacity`, its storage from `operator new` (none when the capacity is
/// zero).
fn vector(e: &mut Engine, at: u32, size: u32, elements: &[&[u32]], capacity: u32) -> u32 {
    let proxy = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let count = elements.len() as u32;
    let capacity = capacity.max(count);
    let data = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity, &[])
    };
    for (i, element) in (0u32..).zip(elements) {
        words(e, data + size * i, element);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + size * count);
    e.mem.set_u32(at + 0x14, data + size * capacity);
    data
}

/// An int vector of `values` at `at`, with room for `spare` more.
fn int_vector(e: &mut Engine, at: u32, values: &[u32], spare: u32) -> u32 {
    let elements: Vec<[u32; 1]> = values.iter().map(|v| [*v]).collect();
    let refs: Vec<&[u32]> = elements.iter().map(|v| v.as_slice()).collect();
    vector(e, at, 4, &refs, values.len() as u32 + spare)
}

/// `cos`, `sin`, `acos`, `pow` and `fabs`: plain `f64` maths of the double argument(s).
fn cos_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).cos())
}

fn sin_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).sin())
}

fn acos_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).acos())
}

fn sqrt_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).sqrt())
}

/// `rand`: the C runtime's linear congruence on a state in the log page.
fn rand_double(e: &mut Engine, _: &[u32]) -> Ret {
    let state = e
        .mem
        .u32(RAND_STATE)
        .wrapping_mul(0x343fd)
        .wrapping_add(0x26_9ec3);
    e.mem.set_u32(RAND_STATE, state);
    ret((state >> 16) & 0x7fff)
}

fn pow_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).powf(dbl(a, 2)))
}

fn fabs_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).abs())
}

/// A value the stand-ins answer in `ST0`, stored as a float and loaded again as the real ones end
/// (`Evaluate` at 00b37ca3, `ScaledVariance` at 00b380ba, `GetUniform` at 00b3f152).
fn ret_float(value: f64) -> Ret {
    ret_f(f64::from(value as f32))
}

/// A spline (`this`): the two floats at `this` and `this + 4`, `a + b * t`.
fn spline_evaluate(e: &mut Engine, a: &[u32]) -> Ret {
    let (base, slope) = (f(e.mem.u32(a[0])), f(e.mem.u32(a[0] + 4)));
    ret_float(f64::from(base) + f64::from(slope) * f64::from(f(a[1])))
}

/// A spline's scaled variance: the float at `this + 8` times `t + 1/3`.
fn scaled_variance(e: &mut Engine, a: &[u32]) -> Ret {
    let scale = f(e.mem.u32(a[0] + 8));
    ret_float(f64::from(scale) * (f64::from(f(a[1])) + 1.0 / 3.0))
}

/// The uniform sequence: `low + (high - low) * frac(k * golden)` for the counter `k`.
fn get_uniform(e: &mut Engine, a: &[u32]) -> Ret {
    let k = e.mem.u32(UNIFORM_COUNTER);
    e.mem.set_u32(UNIFORM_COUNTER, k.wrapping_add(1));
    let fraction = (f64::from(k) * 0.618_033_988_749_894_9).fract();
    let (low, high) = (f64::from(f(a[1])), f64::from(f(a[2])));
    ret_float(low + (high - low) * fraction)
}

fn reseed(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(UNIFORM_COUNTER, a[1]);
    ret(0)
}

fn invalid_parameter(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(INVALID_COUNT);
    e.mem.set_u32(INVALID_COUNT, n + 1);
    ret(0)
}

/// A stand-in that logs its words under its tag and answers zero.
fn logged(e: &mut Engine, a: &[u32], tag: u32) -> Ret {
    log(e, tag, a.len() as u32);
    for w in a {
        log(e, tag, *w);
    }
    ret(0)
}

fn frond_begin(e: &mut Engine, a: &[u32]) -> Ret {
    logged(e, a, 0x88d0)
}

fn frond_add(e: &mut Engine, a: &[u32]) -> Ret {
    logged(e, a, 0x8a60)
}

fn frond_end(e: &mut Engine, a: &[u32]) -> Ret {
    logged(e, a, 0x8b70)
}

/// `ParseString` builds a `std::string` in its argument (`"oak"` inline, or 20 characters on the
/// heap when [`HEAP_STRING`] is set) and answers it; the spline's constructor answers `this`.
fn parse_string(e: &mut Engine, a: &[u32]) -> Ret {
    logged(e, a, 0xee40);
    let text = a[1];
    if e.mem.u32(HEAP_STRING) != 0 {
        let chars = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
        for i in 0..20 {
            e.mem.set_u8(chars + i, b'a' + i as u8);
        }
        for i in 20..0x20 {
            e.mem.set_u8(chars + i, 0);
        }
        words(e, text + 4, &[chars]);
        words(e, text + 0x14, &[20, 0x1f]);
    } else {
        words(e, text + 4, &[0x006b_616f, 0, 0, 0]);
        words(e, text + 0x14, &[3, 0xf]);
    }
    ret(text)
}

fn spline_construct(e: &mut Engine, a: &[u32]) -> Ret {
    logged(e, a, 0x7660);
    ret(a[0])
}

/// The exe's constants and the statics, and the stand-ins.
fn world(e: &mut Engine) {
    world_with(e, false);
}

/// The world for the comparisons that name the crt family: no `sqrt` or `rand` stand-in (the crt
/// family's functions run), `__getptd` answering a thread data block and SSE2 present.
fn world_crt(e: &mut Engine) {
    world_with(e, true);
}

fn world_with(e: &mut Engine, crt_direct: bool) {
    e.map(LOG, LOG_SIZE);
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    for (at, value) in [
        (0x0101_a6b0, -1.0f64),
        (0x0101_2070, 1.0),
        (0x0101_2060, 0.0),
        (0x0101_1588, 0.5),
        (0x0106_6808, 90.0),
        (0x010a_4d90, f64::from_bits(0x404c_a5dc_2000_0000)),
        (0x0103_0f28, f64::from_bits(0x3f1a_36e2_eb1c_432d)),
        (0x0101_e568, 255.0),
        (0x0102_9790, 32767.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    for (at, bits) in [
        (0x0101_2054, MINUS_ONE),
        (0x010a_5494, 0x4049_0fdb),
        (0x010a_5498, 0x3c36_0b61),
        (0x010a_549c, 0x3f59_999a),
        (0x010a_54a0, 0xc334_0000),
        (0x0106_b158, 0x4334_0000),
        (0x0101_3ea4, 0x3c23_d70a),
        (0x0103_4294, 0x4270_0000),
        (0x0101_7130, 0x47c3_5000),
        (0x0108_cb00, 0x4974_2400),
        (0x0102_2958, 0x461c_4000),
        (0x0101_ffc0, 0x3f73_3333),
        (0x0101_9de0, 0x3f59_999a),
        (0x0101_6410, 0x42c8_0000),
    ] {
        e.mem.set_u32(at, bits);
    }
    e.mem.set_u32(ANGLE_PERIOD, TWO_PI);
    e.mem.set_u32(RING_ANGLE_OFFSET, 0x3fc9_0fdb);
    words(e, UP_VECTOR, &[0, 0, ONE]);
    words(e, BUD_AXIS, &[0, 0, ONE]);
    e.mem.set_u32(LEVEL_MARKER, 1);
    e.mem.set_u8(EXPAND_LAST_FLAG, 1);
    e.mem.set_u32(BRANCH_COUNTER, 5);
    for (addr, double) in [
        (COS, cos_double as fn(&mut Engine, &[u32]) -> Ret),
        (SIN, sin_double),
        (ACOS, acos_double),
        (POW, pow_double),
        (ABSOLUTE_VALUE, fabs_double),
        (SPLINE_EVALUATE, spline_evaluate),
        (SCALED_VARIANCE, scaled_variance),
        (GET_UNIFORM, get_uniform),
        (RESEED, reseed),
        (INVALID_PARAMETER, invalid_parameter),
        (FROND_BEGIN_GUIDE, frond_begin),
        (FROND_ADD_POINT, frond_add),
        (FROND_END_GUIDE, frond_end),
        (PARSE_STRING, parse_string),
        (SPLINE_CONSTRUCT, spline_construct),
    ] {
        e.register(addr, double);
    }
    if crt_direct {
        e.map(SSE2_PAGE, 0x1000);
        e.mem.set_u32(SSE2_AVAILABLE, 1);
        e.register(GETPTD, getptd);
    } else {
        e.register(SQRT, sqrt_double);
        e.register(RAND, rand_double);
    }
}

/// `_getptd`: the thread data block, in the log page (`rand`'s state at `+0x14`).
fn getptd(_: &mut Engine, _: &[u32]) -> Ret {
    ret(THREAD_DATA)
}

/// The crt family's functions these call (`sqrt`, `_ftol2`, `rand`, `memcpy`): by address in every
/// run of [`Tree::tree`] (`sqrt` and `rand` stand-ins, the others the translations).
const CRT_CALLS: [u32; 4] = [0x00ec_6054, 0x00ec_62c0, 0x00ec_adb8, 0x00ec_44d0];

/// What every comparison adds: the family, the core's leaf family (the translations these reach call
/// its leaves), the crt calls by address and the call budget.
trait Tree {
    fn tree(self) -> Diff;
    /// The family and the crt family by name (their calls direct, as the game runs them), with
    /// what the crt family's `sqrt` does in place left out of the translation's calls; for
    /// [`world_crt`].
    fn tree_crt(self) -> Diff;
    fn by(self, run: fn(Diff) -> Diff) -> Diff;
}

/// What the crt family's `sqrt` does in place: `__fload_withFB` and the shared body.
const CRT_IN_PLACE: [u32; 2] = [0x00ed_27c5, 0x00ec_605d];

impl Tree for Diff {
    fn tree(self) -> Diff {
        self.family(&speedtree::SPEEDTREE)
            .family(&leaf::LEAVES)
            .goes_by_address(&CRT_CALLS)
            .max_calls(20_000)
    }

    fn tree_crt(self) -> Diff {
        self.family(&speedtree::SPEEDTREE)
            .family(&leaf::LEAVES)
            .family(&crt::CRT)
            .ignore_calls(&CRT_IN_PLACE)
            .max_calls(20_000)
    }

    fn by(self, run: fn(Diff) -> Diff) -> Diff {
        run(self)
    }
}

/// The fixed rounding checks run each input under one control word at a time, bit for bit, without
/// the sweep: inputs where rounding each step to 24 bits (main) and rounding once (the others) give
/// different floats.
const ROUNDING_BY_THREAD: [fn(Diff) -> Diff; 2] = [other_threads, main_thread];

fn other_threads(d: Diff) -> Diff {
    d.control_words(&[OTHER_THREADS]).float_sweep(0)
}

fn main_thread(d: Diff) -> Diff {
    d.control_words(&[MAIN_THREAD]).float_sweep(0)
}

/// The case's float `i` as bits.
fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

/// The case's floats `from..from + n` as bits.
fn floats(case: &Case, from: usize, n: usize) -> Vec<u32> {
    (from..from + n).map(|i| bits(case, i)).collect()
}

/// Floats a test sweeps: ordinary values with full mantissas in the plain cases.
const SWEPT: [Input; 9] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(0x3eaa_aaab),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
    Input::F32Swept(0xc120_0000),
    Input::F32Swept(0x3dcc_cccd),
    Input::F32Swept(0x3f80_0001),
];

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// Where a result goes: a fresh block, or over the first or the second operand.
const OUT_FRESH: u32 = 0;
const OUT_FIRST: u32 = 1;
const OUT_SECOND: u32 = 2;
const OUTS: &[u32] = &[OUT_FRESH, OUT_FIRST, OUT_SECOND];

fn out_for(e: &mut Engine, which: u32, first: u32, second: u32, size: u32) -> u32 {
    match which {
        OUT_FIRST => first,
        OUT_SECOND => second,
        _ => block(e, size, &[0x5555_5555; 9]),
    }
}

// ---- CVec3 and CRotTransform ----

#[test]
fn speedtree_angle_between() {
    // The dot product of the vector and (1, 1, 1): below -1, above 1, in between, NaN.
    Diff::new(entry!(0x00b1_2720, branch::angle_between(Ptr, Ptr) -> f32))
        .tree()
        .inputs(&inputs(&[&[Input::F32], &SWEPT[..2]]))
        .float_sweep(24)
        .setup(|e, c| {
            world(e);
            let a = block(e, 12, &floats(c, 0, 3));
            let b = block(e, 12, &[ONE, ONE, ONE]);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_normalize() {
    Diff::new(entry!(0x00b1_2790, branch::normalize(Ptr)))
        .tree()
        .inputs(&inputs(&[&[Input::F32], &SWEPT[..2]]))
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            vec![block(e, 12, &floats(c, 0, 3))]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_cross() {
    Diff::new(entry!(0x00b1_2810, branch::cross(Ptr, Ptr, Ptr) -> Ptr))
        .tree()
        .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT[..5]]))
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            let this = block(e, 12, &floats(c, 1, 3));
            let other = block(e, 12, &floats(c, 4, 3));
            let out = out_for(e, c.word(0), this, other, 12);
            vec![this, out, other]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_vector_times_matrix() {
    Diff::new(entry!(
        0x00b1_2890,
        branch::vector_times_matrix(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[
        &[Input::Of(OUTS), Input::F32],
        &SWEPT,
        &SWEPT[..2],
    ]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 12, &floats(c, 1, 3));
        let matrix = block(e, 0x24, &floats(c, 3, 9));
        let out = out_for(e, c.word(0), this, matrix, 12);
        vec![this, out, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_matrix_times_vector() {
    Diff::new(entry!(
        0x00b1_2b50,
        branch::matrix_times_vector(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[
        &[Input::Of(OUTS), Input::F32],
        &SWEPT,
        &SWEPT[..2],
    ]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x24, &floats(c, 1, 9));
        let other = block(e, 12, &floats(c, 10, 3));
        let out = out_for(e, c.word(0), this, other, 12);
        vec![this, out, other]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_matrix_product() {
    Diff::new(entry!(
        0x00b1_2940,
        branch::matrix_product(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT, &SWEPT]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x24, &floats(c, 1, 9));
        let other = block(e, 0x24, &floats(c, 10, 9));
        let out = out_for(e, c.word(0), this, other, 0x24);
        vec![this, out, other]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_identity_and_vertex() {
    Diff::new(entry!(0x00b1_2af0, branch::identity(Ptr) -> Ptr))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x24, &[0x7777_7777; 9])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_30a0, branch::vertex_construct(Ptr) -> Ptr))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x48, &[0x7777_7777; 18])]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_rotate_yz() {
    Diff::new(entry!(0x00b1_2c00, branch::rotate_yz(Ptr, f32, f32)))
        .tree()
        .inputs(&inputs(&[
            &[Input::F32, Input::F32Swept(0x4234_0000)],
            &SWEPT,
        ]))
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x24, &floats(c, 2, 9));
            vec![this, bits(c, 0), bits(c, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_rotate_y() {
    Diff::new(entry!(0x00b1_34d0, branch::rotate_y(Ptr, f32)))
        .tree()
        .inputs(&inputs(&[&[Input::F32], &SWEPT]))
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x24, &floats(c, 1, 9));
            vec![this, bits(c, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_rotate_axis() {
    Diff::new(entry!(
        0x00b1_2d50,
        branch::rotate_axis(Ptr, f32, f32, f32, f32)
    ))
    .tree()
    .inputs(&inputs(&[&[Input::F32], &SWEPT[..3], &SWEPT]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x24, &floats(c, 4, 9));
        vec![this, bits(c, 0), bits(c, 1), bits(c, 2), bits(c, 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_rotate_axis_from_identity() {
    Diff::new(entry!(
        0x00b1_2ec0,
        branch::rotate_axis_from_identity(Ptr, f32, f32, f32, f32)
    ))
    .tree()
    .inputs(&inputs(&[
        &[Input::F32Swept(0x4234_0000), Input::F32],
        &SWEPT[..2],
    ]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x24, &[0x7777_7777; 9]);
        vec![this, bits(c, 0), bits(c, 1), bits(c, 2), bits(c, 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_interpolate_and_difference() {
    Diff::new(entry!(
        0x00b1_3000,
        branch::interpolate(Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT[..6]]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let a = block(e, 12, &floats(c, 2, 3));
        let b = block(e, 12, &floats(c, 5, 3));
        let out = out_for(e, c.word(0), a, b, 12);
        vec![out, a, b, bits(c, 1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_3040,
        branch::difference_of(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT[..5]]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 12, &floats(c, 1, 3));
        let other = block(e, 12, &floats(c, 4, 3));
        let out = out_for(e, c.word(0), this, other, 12);
        vec![this, out, other]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_fast_length() {
    Diff::new(entry!(0x00b1_4230, branch::fast_length(Ptr) -> f32))
        .tree()
        .inputs(&inputs(&[&[Input::F32], &SWEPT[..2]]))
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            vec![block(e, 12, &floats(c, 0, 3))]
        })
        .run()
        .assert_same();
}

// Fixed rounding checks of the vector and matrix maths (inputs found with a float emulation).

#[test]
fn rounding_normalize() {
    // The sum of squares, and with it the root and the scaled components, part between rounding
    // each step and rounding once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_2790, branch::normalize(Ptr)))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                vec![block(e, 12, &[0xc06c_2ffa, 0x406c_e497, 0xc005_ef7e])]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn rounding_matrix_product() {
    // The first element: 0xc0f3fb4c rounded each step, 0xc0f3fb4b once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_2940,
            branch::matrix_product(Ptr, Ptr, Ptr) -> Ptr
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let this = block(
                e,
                0x24,
                &[0xc021_4564, 0xc07a_ae5f, 0xc060_4c04, 0, ONE, 0, 0, 0, ONE],
            );
            let other = block(
                e,
                0x24,
                &[0xbf80_a054, 0, 0, 0x3fca_332a, ONE, 0, 0x3f90_f726, 0, ONE],
            );
            let out = block(e, 0x24, &[0; 9]);
            vec![this, out, other]
        })
        .run()
        .assert_same();
    }
}

/// `sin` and `cos` standing in with fixed answers, for the axis rotation's rounding check.
fn sin_fixed(_: &mut Engine, _: &[u32]) -> Ret {
    ret_f(f64::from(f(0xbf6b_d656)))
}

fn cos_fixed(_: &mut Engine, _: &[u32]) -> Ret {
    ret_f(f64::from(f(0x3f1b_05bf)))
}

#[test]
fn rounding_rotate_axis_from_identity() {
    // `m * ax * ay + s * az` with c = 0x3f1b05bf (m = 1 - c) and s = 0xbf6bd656: the second entry
    // 0xbea56946 rounded each step, 0xbea56945 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_2ec0,
            branch::rotate_axis_from_identity(Ptr, f32, f32, f32, f32)
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            e.register(SIN, sin_fixed);
            e.register(COS, cos_fixed);
            let this = block(e, 0x24, &[0; 9]);
            vec![this, ONE, 0x3f26_b9f7, 0x3f0f_9a1d, 0x3f01_d20a]
        })
        .run()
        .assert_same();
    }
}

// ---- CIdvBranch's construction, destruction and the vector code ----

/// A `CIdvBranch` (0x50 bytes from `operator new`) under `parent`, built as its constructor builds
/// one (the children vector by its constructor, the flare vector by its own), with `percent`.
fn branch(e: &mut Engine, parent: u32, percent: u32) -> u32 {
    let b = heap(e, 0x50, &[parent, percent]);
    e.call(CHILDREN_CONSTRUCT, &args![b + 8]);
    words(e, b + 0x20, &[0, u32::MAX, 0, u32::MAX, 0, 0]);
    e.call(FLARES_CONSTRUCT, &args![b + 0x38]);
    b
}

/// A child entry (`SIdvBranch`: the vertex index, the percent, the branch) appended to `parent`'s
/// children by the vector's own `push_back`.
fn add_child(e: &mut Engine, parent: u32, child: u32) {
    let entry = block(e, 12, &[1, HALF, child]);
    e.call(0x00b1_e4c0, &args![parent + 8, entry]);
}

/// Branch trees: none below; two children (the second with a child of its own); a null child
/// between two; the vertices of each given from `operator new`.
fn tree(e: &mut Engine, shape: u32) -> u32 {
    let root = branch(e, 0, 0x3e80_0000);
    let vertices = heap(e, 0x90, &[]);
    e.mem.set_u32(root + 0x20, vertices);
    match shape {
        1 => {
            let a = branch(e, root, 0x3f40_0000);
            let b = branch(e, root, 0x3dcc_cccd);
            let c = branch(e, b, 0x3f00_0000);
            let v = heap(e, 0x48, &[]);
            e.mem.set_u32(c + 0x20, v);
            add_child(e, root, a);
            add_child(e, root, b);
            add_child(e, b, c);
        }
        2 => {
            let a = branch(e, root, 0x3f40_0000);
            let b = branch(e, root, 0x3dcc_cccd);
            add_child(e, root, a);
            add_child(e, root, 0);
            add_child(e, root, b);
        }
        _ => {}
    }
    root
}

#[test]
fn speedtree_construct() {
    Diff::new(entry!(0x00b1_0dc0, branch::construct(Ptr, Ptr) -> Ptr))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = heap(e, 0x50, &[0x6666_6666; 20]);
            let parent = if c.word(0) == 1 { tree(e, 0) } else { 0 };
            vec![this, parent]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_destruct() {
    Diff::new(entry!(0x00b1_0e90, branch::destruct(Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![tree(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_collect_branches() {
    // The tree shapes (a null child stops the walk on its children's read, so shapes 0 and 1), and
    // the list with no room and with room.
    Diff::new(entry!(0x00b1_3820, branch::collect_branches(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 8])])
        .setup(|e, c| {
            world(e);
            let root = tree(e, c.word(0));
            let list = block(e, 0x18, &[]);
            int_vector(e, list, &[7], c.word(1));
            vec![root, list]
        })
        .run()
        .assert_same();
}

/// An int vector of branch pointers whose keys (`+0x34`) are `keys`.
fn keyed_list(e: &mut Engine, keys: &[u32]) -> u32 {
    let list = block(e, 0x18, &[]);
    let branches: Vec<u32> = keys
        .iter()
        .map(|k| {
            let b = block(e, 0x50, &[]);
            e.mem.set_u32(b + 0x34, *k);
            b
        })
        .collect();
    int_vector(e, list, &branches, 0);
    list
}

#[test]
fn speedtree_int_ranges() {
    // Empty, one, three and forty keyed elements (the sort's insertion and partition paths).
    Diff::new(entry!(0x00b1_38c0, branch::whole_int_range(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 3, 40])])
        .setup(|e, c| {
            world(e);
            let keys: Vec<u32> = (0..c.word(0))
                .map(|i| (i.wrapping_mul(2_654_435_761) % 1000) as f32)
                .map(f32::to_bits)
                .collect();
            vec![keyed_list(e, &keys)]
        })
        .run()
        .assert_same();
    // The two proxies alike, one of them zero, or different; the flag.
    Diff::new(entry!(
        0x00b1_6950,
        branch::int_range(u32, u32, u32, u32, u8) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let list = keyed_list(e, &[0x4040_0000, ONE, TWO]);
        let proxy = e.mem.u32(list);
        let (first, last) = (e.mem.u32(list + 0x0c), e.mem.u32(list + 0x10));
        let other = match c.word(0) {
            0 => proxy,
            1 => 0,
            _ => proxy + 8,
        };
        vec![proxy, first, other, last, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_byte_vector_at() {
    Diff::new(entry!(0x00b1_5170, branch::byte_vector_at(Ptr, u32) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 3, 4, 7, u32::MAX])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            vector(e, v, 1, &[&[0x11], &[0x22], &[0x33], &[0x44]], 8);
            vec![v, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_vector_destructors() {
    // The children vector's destructor (with elements, empty).
    Diff::new(entry!(0x00b1_51a0, branch::destroy_vector(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            if c.word(0) == 1 {
                vector(e, v, 12, &[&[1, ONE, 0], &[2, HALF, 0]], 4);
            } else {
                vector(e, v, 12, &[], 0);
            }
            vec![v]
        })
        .run()
        .assert_same();
    // The flare vector's destructor and emptying (with storage, without).
    Diff::new(entry!(0x00b1_5210, branch::destroy_flare_vector(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(flare_vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_5600, branch::clear_flares(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(flare_vector)
        .run()
        .assert_same();
}

/// A flare vector with two flares and room for a third, or empty with no storage.
fn flare_vector(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let v = block(e, 0x18, &[]);
    if c.word(0) == 1 {
        vector(e, v, 0x18, &[&[ONE; 6], &[HALF; 6]], 3);
    } else {
        vector(e, v, 0x18, &[], 0);
    }
    vec![v]
}

#[test]
fn speedtree_flare_vector_growth() {
    // `push_back` with room and without (an empty vector and a full one).
    Diff::new(entry!(0x00b1_5280, branch::push_flare(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => vector(e, v, 0x18, &[], 0),
                1 => vector(e, v, 0x18, &[&[ONE; 6]], 3),
                _ => vector(e, v, 0x18, &[&[ONE; 6], &[TWO; 6]], 2),
            };
            let value = block(e, 0x18, &[HALF, ONE, TWO, 0, NAN, MINUS_ONE]);
            vec![v, value]
        })
        .run()
        .assert_same();
    // The checked insert: into an empty vector, at the start, in the middle, at the end; and with a
    // proxy that is not the vector's.
    Diff::new(entry!(
        0x00b1_54d0,
        branch::insert_flare(Ptr, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        world(e);
        let v = block(e, 0x18, &[]);
        let which = c.word(0);
        let data = if which == 0 {
            vector(e, v, 0x18, &[], 0)
        } else {
            vector(e, v, 0x18, &[&[ONE; 6], &[TWO; 6], &[HALF; 6]], 3)
        };
        let proxy = e.mem.u32(v);
        let (position, proxy) = match which {
            0 => (data, proxy),
            1 => (data, proxy),
            2 => (data + 0x18, proxy),
            3 => (data + 0x48, proxy),
            _ => (data + 0x18, proxy + 4),
        };
        let out = block(e, 8, &[0x5555_5555, 0x5555_5555]);
        let value = block(e, 0x18, &[HALF, ONE, TWO, 0, NAN, MINUS_ONE]);
        vec![v, out, proxy, position, value]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_int_vector_code() {
    // `push_back` with room and without.
    Diff::new(entry!(0x00b1_5390, branch::push_int(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => int_vector(e, v, &[], 0),
                1 => int_vector(e, v, &[3, 4], 2),
                _ => int_vector(e, v, &[3, 4], 0),
            };
            let value = block(e, 4, &[0x1234_5678]);
            vec![v, value]
        })
        .run()
        .assert_same();
    // `clear`, of an empty vector and of a full one.
    Diff::new(entry!(0x00b3_2350, branch::clear_ints(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            let values: &[u32] = if c.word(0) == 1 { &[1, 2, 3] } else { &[] };
            int_vector(e, v, values, 1);
            vec![v]
        })
        .run()
        .assert_same();
}

/// The string's members the forms family's tidy does in place (`_Eos`, `char_traits::assign`,
/// `_Myptr`, `max_size`, `_Inside`), as its own tests list them.
const STRING_IN_PLACE: [u32; 5] = [
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
];

#[test]
fn speedtree_parse_branch_parameter() {
    // An allocation that fails (`operator new` answering null), and one that works with the parsed
    // string inline or on the heap (the forms family's tidy frees it).
    Diff::new(entry!(0x00b1_3970, branch::parse_branch_parameter(Ptr) -> Ptr))
        .tree()
        .family(&forms::FORMS)
        .ignore_calls(&STRING_IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            match c.word(0) {
                0 => e.register(OPERATOR_NEW, |_, _| ret(0)),
                2 => e.mem.set_u32(HEAP_STRING, 1),
                _ => {}
            }
            vec![block(e, 0x20, &[0x4444_4444])]
        })
        .run()
        .assert_same();
}

// ---- The leaves ----

/// A leaf texture (0x54 bytes): the blossom flag, the colour (`+4`..`+0xc`), the radius (`+0x10`),
/// the two sizes (`+0x48`, `+0x4c`).
fn texture(blossom: u32, size: [u32; 2], radius: u32) -> Vec<u32> {
    let mut t = vec![0u32; 0x15];
    t[0] = blossom;
    t[1] = 0x3f19_999a;
    t[2] = 0x3e99_999a;
    t[3] = 0x3dcc_cccd;
    t[4] = radius;
    t[0x12] = size[0];
    t[0x13] = size[1];
    t
}

/// The leaf info at `[m_pLeafInfo]` (0x44 bytes): the dim flag (`+0`), the dim strength (`+4`),
/// the shade strength (`+8`), the collision rule (`+0xc`), the textures (`+0x10`), the spacing
/// (`+0x28`), the blossom distance (`+0x2c`), weighting (`+0x30`) and level (`+0x34`), the texture
/// count (`+0x40`).
struct LeafInfo<'a> {
    dim: u32,
    rule: u32,
    textures: &'a [Vec<u32>],
    spacing: u32,
    blossom: [u32; 3],
    count: u32,
}

const PLAIN_LEAVES: LeafInfo<'static> = LeafInfo {
    dim: 1,
    rule: 0,
    textures: &[],
    spacing: 0x3fc0_0000,
    blossom: [0x3e80_0000, 0x3f40_0000, 0],
    count: 4,
};

fn leaf_info(e: &mut Engine, info: &LeafInfo) -> u32 {
    let at = heap(e, 0x44, &[info.dim, 0x3e4c_cccd, 0x3f19_999a, info.rule]);
    let refs: Vec<&[u32]> = info.textures.iter().map(|t| t.as_slice()).collect();
    vector(e, at + 0x10, 0x54, &refs, 0);
    words(
        e,
        at + 0x28,
        &[
            info.spacing,
            info.blossom[0],
            info.blossom[1],
            info.blossom[2],
        ],
    );
    e.mem.set_u32(at + 0x40, info.count);
    e.mem.set_u32(LEAF_INFO, at);
    at
}

/// Textures: a blossom, two plain ones, a blossom, with assorted sizes.
fn textures() -> Vec<Vec<u32>> {
    vec![
        texture(1, [ONE, 0x3fc0_0000], 0x3e4c_cccd),
        texture(0, [0x4000_0000, ONE], 0x3dcc_cccd),
        texture(0, [ONE, ONE], 0),
        texture(1, [NAN, HALF], 0x3e80_0000),
    ]
}

#[test]
fn speedtree_build_blossom_vectors() {
    // No textures, or the four; the index vectors empty or holding words already.
    Diff::new(entry!(0x00b1_3a40, branch::build_blossom_vectors(Ptr)))
        .tree()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            let t = textures();
            let list: &[Vec<u32>] = if c.word(0) == 1 { &t } else { &[] };
            leaf_info(
                e,
                &LeafInfo {
                    textures: list,
                    ..PLAIN_LEAVES
                },
            );
            let held: &[u32] = if c.word(1) == 1 { &[9, 8] } else { &[] };
            int_vector(e, BLOSSOM_INDICES, held, 1);
            int_vector(e, NON_BLOSSOM_INDICES, held, 0);
            vec![0x1234]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_is_blossom() {
    // The blossom level (0, 1 or 3); the node (none, a root, a branch two deep); the distance below
    // the percent or not (and NaN); the weighting against the draw.
    Diff::new(entry!(0x00b1_3b50, branch::is_blossom(Ptr, Ptr, f32) -> bool))
        .tree()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x3e80_0000, 0x3f60_0000, NAN, 0]),
            Input::Of(&[0, 0x3f00_0000, ONE, NAN]),
            Input::F32Swept(0x3f40_0000),
        ])
        .max_cases(300)
        .float_sweep(16)
        .setup(|e, c| {
            world(e);
            leaf_info(
                e,
                &LeafInfo {
                    blossom: [c.word(2), c.word(3), c.word(0)],
                    ..PLAIN_LEAVES
                },
            );
            e.mem.set_u32(UNIFORM_COUNTER, 3);
            let node = match c.word(1) {
                0 => 0,
                1 => branch(e, 0, 0x3f00_0000),
                _ => {
                    let root = branch(e, 0, 0x3e00_0000);
                    let mid = branch(e, root, 0x3f20_0000);
                    branch(e, mid, 0x3e80_0000)
                }
            };
            vec![0x1234, node, bits(c, 4)]
        })
        .run()
        .assert_same();
}

/// A leaf (0x4c bytes) at `position` (`+4`).
fn leaf_at(e: &mut Engine, position: [u32; 3]) -> u32 {
    let l = block(e, 0x4c, &[0x0101_0101]);
    words(e, l + 4, &position);
    l
}

#[test]
fn speedtree_leaf_is_clear() {
    // No textures; the texture (the larger size first, second or NaN); the point inside or outside
    // a leaf's box on each axis (and on its edge), with none, one or three leaves listed.
    Diff::new(entry!(
        0x00b1_4280,
        branch::leaf_is_clear(Ptr, Ptr, u32, Ptr) -> bool
    ))
    .tree()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 3]),
        Input::F32Swept(0x3f40_0000),
    ])
    .max_cases(400)
    .float_sweep(24)
    .setup(|e, c| {
        world(e);
        let t = textures();
        let list: &[Vec<u32>] = if c.word(0) == 0 { &[] } else { &t };
        leaf_info(
            e,
            &LeafInfo {
                textures: list,
                ..PLAIN_LEAVES
            },
        );
        let index = c.word(0).saturating_sub(1);
        // The texture's half width is 1.5 * 1.5 = 2.25 for the first: offsets inside, on the edge,
        // outside on x, y or z.
        let offset = [
            [ONE, 0, 0],
            [0x4010_0000, 0, 0],
            [0, 0x4040_0000, 0],
            [0, 0, 0xc040_0000],
            [bits(c, 3), bits(c, 3), bits(c, 3)],
        ][c.word(1) as usize];
        let point = block(e, 12, &[ONE, TWO, 0x4040_0000]);
        let leaves: Vec<u32> = (0..c.word(2))
            .map(|k| {
                let p = [ONE, TWO, 0x4040_0000].map(f);
                let o = offset.map(|w| f(w) * (k + 1) as f32);
                leaf_at(
                    e,
                    [
                        (p[0] + o[0]).to_bits(),
                        (p[1] + o[1]).to_bits(),
                        (p[2] + o[2]).to_bits(),
                    ],
                )
            })
            .collect();
        let list = block(e, 0x18, &[]);
        int_vector(e, list, &leaves, 0);
        vec![0x1234, point, index, list]
    })
    .run()
    .assert_same();
}

#[test]
fn rounding_leaf_is_clear() {
    // A half width of 2^-30 around a leaf at the point itself: `point < leaf + half` holds at 53
    // bits and fails at 24 (the sum rounds back to the leaf's own coordinate).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_4280,
            branch::leaf_is_clear(Ptr, Ptr, u32, Ptr) -> bool
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let t = vec![texture(0, [ONE, ONE], 0)];
            leaf_info(
                e,
                &LeafInfo {
                    textures: &t,
                    spacing: 0x3080_0000,
                    ..PLAIN_LEAVES
                },
            );
            let point = block(e, 12, &[ONE, ONE, ONE]);
            let l = leaf_at(e, [ONE, ONE, ONE]);
            let list = block(e, 0x18, &[]);
            int_vector(e, list, &[l], 0);
            vec![0x1234, point, 0, list]
        })
        .run()
        .assert_same();
    }
}

/// The leaf configurations of `MakeLeaf`'s tests: no textures; no blossoms and two other indices;
/// a blossom drawn from two (the leaf a blossom); one blossom index but the leaf no blossom and no
/// other index; a blossom drawn from three; one other index only.
const LEAF_CASES: &[u32] = &[0, 1, 2, 3, 4, 5];

/// Sets up the leaf info and index vectors of leaf configuration `which` (rule `rule`, dimmed or
/// not); answers whether a leaf is to be made at all.
fn leaf_world(e: &mut Engine, which: u32, rule: u32, dim: u32) {
    let t = textures();
    let list: &[Vec<u32>] = if which == 0 { &[] } else { &t };
    // A blossom distance of 0 below any percent and a weighting of 1 above any draw: a blossom;
    // a distance of 2: none.
    let blossom = match which {
        2 | 4 => [0, ONE, 0],
        _ => [TWO, ONE, 0],
    };
    leaf_info(
        e,
        &LeafInfo {
            dim,
            rule,
            textures: list,
            blossom,
            ..PLAIN_LEAVES
        },
    );
    let (blossoms, others): (&[u32], &[u32]) = match which {
        1 => (&[], &[2, 5]),
        2 => (&[0, 7], &[2]),
        3 => (&[6], &[]),
        4 => (&[0, 6, 7], &[3]),
        5 => (&[], &[4]),
        _ => (&[], &[]),
    };
    int_vector(e, BLOSSOM_INDICES, blossoms, 0);
    int_vector(e, NON_BLOSSOM_INDICES, others, 0);
}

#[test]
fn speedtree_make_leaf() {
    // The configurations; the collision rule (none, the local leaves, `leaves`) with the point
    // clear of the listed leaf or inside its box; dimmed or not; the start at the origin (its fast
    // length below 0.0001) or away.
    Diff::new(entry!(
        0x00b1_3c10,
        branch::make_leaf(Ptr, Ptr, f32, Ptr, Ptr, Ptr, f32, i32, Ptr)
    ))
    .tree()
    .inputs(&[
        Input::Of(LEAF_CASES),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::F32Swept(0x3f2a_aaab),
        Input::F32Swept(0x3f4c_cccd),
    ])
    .max_cases(90)
    .float_sweep(8)
    .setup(|e, c| {
        world(e);
        leaf_world(e, c.word(0), c.word(1), c.word(3));
        e.mem.set_u32(UNIFORM_COUNTER, 11);
        let position = block(e, 12, &[ONE, TWO, 0x4040_0000]);
        let blocking = if c.word(2) == 1 {
            leaf_at(e, [ONE, TWO, 0x4040_0000])
        } else {
            leaf_at(e, [0x4200_0000, TWO, 0x4040_0000])
        };
        int_vector(e, LOCAL_LEAVES, &[blocking], 2);
        let leaves = block(e, 0x18, &[]);
        int_vector(e, leaves, &[blocking], 0);
        let root = branch(e, 0, 0x3e80_0000);
        let node = branch(e, root, 0x3f40_0000);
        let start = if c.word(4) == 1 {
            block(e, 12, &[0, 0, 0])
        } else {
            block(e, 12, &[0x3f99_999a, 0xbf00_0000, 0x3e80_0000])
        };
        let direction = block(e, 12, &[0x3f13_cd3a, 0x3f13_cd3a, 0x3f13_cd3a]);
        vec![
            0x1234,
            position,
            bits(c, 5),
            node,
            start,
            direction,
            bits(c, 6),
            7,
            leaves,
        ]
    })
    .run()
    .assert_same();
}

/// A flare (`SIdvBranchFlare`): the angle, the radial influence, its exponent, the length
/// influence (`+0xc`), its exponent and the distance (`+0x14`).
fn flare(e: &mut Engine, w: [u32; 6]) -> u32 {
    block(e, 0x18, &w)
}

#[test]
fn speedtree_flare_influence() {
    // The flare's angle against the ring angle: near, or more than pi apart either way; the
    // radial influence above or below the distance; the length influence above or below the param.
    Diff::new(entry!(
        0x00b1_4980,
        branch::flare_influence(Ptr, f32, f32) -> f32
    ))
    .tree()
    .inputs(&[
        Input::Of(&[0x3f00_0000, 0x40a0_0000, 0x3dcc_cccd, NAN]),
        Input::Of(&[0x3f80_0000, 0x40c0_0000, 0x3e4c_cccd]),
        Input::Of(&[ONE, 0x3e80_0000]),
        Input::Of(&[0x3f40_0000, TWO, 0x3e80_0000]),
        Input::F32Swept(0x3f00_0000),
        Input::F32Swept(0x4000_0000),
    ])
    .max_cases(300)
    .float_sweep(24)
    .setup(|e, c| {
        world(e);
        let at = flare(
            e,
            [
                c.word(1),
                c.word(2),
                bits(c, 5),
                c.word(3),
                0x3fc0_0000,
                0x3f99_999a,
            ],
        );
        vec![at, c.word(0), bits(c, 4)]
    })
    .run()
    .assert_same();
}

#[test]
fn rounding_flare_influence() {
    // `1 - distance / radial`: 0x3cf5b740 rounded each step, 0x3cf5b743 once (the angles 0 and the
    // distance, the radial influence 0x3f091354); and `influence * pow * pow` with the powers of
    // exponent 1 and the influence chosen so the product parts too.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_4980,
            branch::flare_influence(Ptr, f32, f32) -> f32
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let at = flare(e, [0, 0x3f09_1354, ONE, 0x4059_a9e2, ONE, 0xbf4c_f3e1]);
            vec![at, 0x3f04_f6c7, 0]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn speedtree_wind_helpers() {
    // The marker level matched or not.
    Diff::new(entry!(
        0x00b1_4ae0,
        branch::wind_at_marker(Ptr, i32, f32, f32) -> f32
    ))
    .tree()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::F32Swept(0x3f4c_cccd),
    ])
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        vec![0x1234, c.word(0), bits(c, 1), bits(c, 2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b1_4b10, branch::wind_blend(Ptr, f32, f32) -> f32))
        .tree()
        .inputs(&[Input::F32, Input::F32Swept(0x3f4c_cccd)])
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            vec![0x1234, bits(c, 0), bits(c, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn rounding_wind_helpers() {
    // `1 - a * b`: 0x3f6b8f52 rounded each step, 0x3f6b8f51 once; `(0 - a) * b + a`: 0x3e2cc8c6
    // against 0x3e2cc8c5.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_4ae0,
            branch::wind_at_marker(Ptr, i32, f32, f32) -> f32
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            vec![0x1234, 1, 0x3e84_66b0, 0x3e9e_15f2]
        })
        .run()
        .assert_same();
        Diff::new(entry!(0x00b1_4b10, branch::wind_blend(Ptr, f32, f32) -> f32))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                vec![0x1234, 0x3edd_5a20, 0x3f1c_15c4]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn speedtree_random_between() {
    Diff::new(entry!(0x00b1_4e90, branch::random_between(f32, f32) -> f32))
        .tree()
        .inputs(&[
            Input::F32,
            Input::F32Swept(0x40a0_0000),
            Input::Of(&[1, 77]),
        ])
        .float_sweep(32)
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(RAND_STATE, c.word(2));
            vec![bits(c, 0), bits(c, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_blended_percent() {
    // No branch, a root, and chains of two and four.
    Diff::new(entry!(0x00b1_5110, branch::blended_percent(Ptr) -> f32))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::F32Swept(0x3f2a_aaab)])
        .float_sweep(24)
        .setup(|e, c| {
            world(e);
            let mut node = 0;
            for k in 0..c.word(0) {
                let percent = if k == 0 { 0x3e80_0000 } else { bits(c, 1) };
                node = branch(e, node, percent);
            }
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn rounding_blended_percent() {
    // `(1 - p) * q + p` at the second link: 0x3f7a741a rounded each step, 0x3f7a741b once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_5110, branch::blended_percent(Ptr) -> f32))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let root = branch(e, 0, 0);
                let mid = branch(e, root, 0x3f66_89a3);
                vec![branch(e, mid, 0x3f48_3c48)]
            })
            .run()
            .assert_same();
    }
}

/// A branch with `count` vertices (from `operator new`), each its index in floats: the position
/// `(i, 2i, -i)`, the radius `0.25 + i`, the running length from `lengths`.
fn branch_with_vertices(e: &mut Engine, count: u32, lengths: &[u32]) -> u32 {
    let b = branch(e, 0, 0);
    let vertices = if count == 0 {
        0
    } else {
        heap(e, 0x48 * count, &[])
    };
    for i in 0..count {
        let v = vertices + 0x48 * i;
        let x = i as f32;
        words(
            e,
            v + 0x0c,
            &[
                x.to_bits(),
                (2.0 * x).to_bits(),
                (-x).to_bits(),
                (0.25 + x).to_bits(),
            ],
        );
        let length = lengths
            .get(i as usize)
            .copied()
            .unwrap_or((x * 1.5).to_bits());
        e.mem.set_u32(v + 0x40, length);
    }
    e.mem.set_u32(b + 0x20, vertices);
    e.mem.set_u32(b + 0x24, count);
    b
}

#[test]
fn speedtree_compute_volume() {
    // No vertex array, and one, two and four vertices.
    Diff::new(entry!(0x00b1_4b40, branch::compute_volume(Ptr)))
        .tree()
        .family(&scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 4])])
        .setup(|e, c| {
            world(e);
            vec![branch_with_vertices(e, c.word(0), &[])]
        })
        .run()
        .assert_same();
}

#[test]
fn rounding_compute_volume() {
    // At z = 0xbfa1c149, the distance is 0x40298d2c at both precisions and the volume is
    // 0x412fe289 on main, 0x412fe288 off main. At z = 0xbfa1c142, the distance itself rounds
    // differently (0x40298d2a on main, 0x40298d29 off main).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_4b40, branch::compute_volume(Ptr)))
            .tree()
            .family(&scene::SCENE)
            .by(base)
            .inputs(&[Input::Of(&[0xbfa1_c149, 0xbfa1_c142])])
            .setup(|e, c| {
                world(e);
                let b = branch_with_vertices(e, 2, &[]);
                let v = e.mem.u32(b + 0x20);
                e.mem.set_u32(v + 0x18, 0x3f16_d94b);
                words(e, v + 0x48 + 0x14, &[c.word(0), 0x4063_d9b7]);
                vec![b]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn speedtree_fill_branch() {
    // No vertex array, one vertex, and four with the length before the first running length,
    // inside, on one, and past the last (none above it).
    Diff::new(entry!(0x00b1_4be0, branch::fill_branch(Ptr, Ptr, f32)))
        .tree()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4]),
            Input::Of(&[0xbf80_0000, 0x3fc0_0000, 0x4040_0000, 0x4120_0000, NAN]),
            Input::F32Swept(0x3f4c_cccd),
        ])
        .float_sweep(16)
        .setup(|e, c| {
            world(e);
            let b = branch_with_vertices(e, c.word(0), &[0, ONE, bits(c, 2) | 0x4000_0000]);
            let out = block(e, 8, &[0x5555_5555, 0x5555_5555]);
            vec![b, out, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn rounding_fill_branch() {
    // `(length - lower) / (upper - lower)`: 0xc0a12b32 rounded each step, 0xc0a12b33 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_4be0, branch::fill_branch(Ptr, Ptr, f32)))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let b = branch_with_vertices(e, 2, &[0x405e_2970, 0x407e_747c]);
                let out = block(e, 8, &[0, 0]);
                vec![b, out, 0x3f6e_110f]
            })
            .run()
            .assert_same();
    }
}

/// `rand` answering 7798, for the random float's rounding check.
fn rand_7798(_: &mut Engine, _: &[u32]) -> Ret {
    ret(7798)
}

#[test]
fn rounding_random_between() {
    // `unit * span + low` with `rand()` 7798, low 0x3f3dba85 and high 0xc03d3939: 0xbe0e3514 rounded
    // each step, 0xbe0e3512 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_4e90, branch::random_between(f32, f32) -> f32))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                e.register(RAND, rand_7798);
                vec![0x3f3d_ba85, 0xc03d_3939]
            })
            .run()
            .assert_same();
    }
}

// ---- The rings, normals, flares and strips ----

/// The second texture coordinate's flip flag (`00b0d7a0` answers it).
const FLIP_TEXTURE_V: u32 = 0x011f_8b79;

/// A geometry (0x190 bytes from `operator new`) made by its constructor with a wind engine (starting
/// matrix 2, span 3) and the retain flag, then given the weighting flag, the wind method and
/// `levels` detail levels (`SetNumLodLevels`, the translation).
fn geometry(e: &mut Engine, retain: u32, weighting: u32, method: u32, levels: u32) -> u32 {
    let wind = block(e, 0x44, &[]);
    words(e, wind + 0x28, &[2, 3]);
    let g = heap(e, 0x190, &[]);
    e.call(GEOMETRY_CONSTRUCT, &args![g, wind, retain]);
    e.mem.set_u8(g + 8, weighting as u8);
    e.mem.set_u32(g + 0x14, method);
    if levels > 0 {
        e.call(SET_NUM_LOD_LEVELS, &args![g, levels]);
    }
    // Room in the per-vertex vectors, so the pushes don't reallocate through the inserts.
    for (offset, size) in [
        (0x70, 4),
        (0x88, 4),
        (0xa0, 4),
        (0xb8, 4),
        (0xd0, 4),
        (0xe8, 4),
        (0x100, 4),
        (0x118, 4),
        (0x130, 1),
        (0x148, 4),
        (0x160, 4),
        (0x178, 1),
    ] {
        fill_vector(e, g + offset, size, 0, 0x400, |_| 0);
    }
    g
}

/// A vertex (0x48 bytes): direction, position, radius, transform rows, running length, weight.
fn vertex_block(e: &mut Engine, position: [u32; 3], radius: u32, rows: [[u32; 3]; 3]) -> u32 {
    let mut w = vec![0x3f13_cd3a, 0x3f13_cd3a, 0x3f13_cd3a];
    w.extend_from_slice(&position);
    w.push(radius);
    for row in rows {
        w.extend_from_slice(&row);
    }
    w.extend_from_slice(&[0x3fc0_0000, 0x3f40_0000]);
    block(e, 0x48, &w)
}

/// A transform with rows that are not unit.
const ROWS: [[u32; 3]; 3] = [
    [0x3f6a_0000, 0x3e00_0000, 0xbe80_0000],
    [0x3e4c_cccd, 0x3f75_c28f, 0x3e19_999a],
    [0xbe4c_cccd, 0x3dcc_cccd, 0x3f7a_e148],
];

/// The ring emitter with `segments` segments; the rest of the cases swept.
fn emit_ring_case(segments: &'static [u32]) {
    // The segments (0, 1, 3); no leaf info or one; the level squared or not; no flares, one, two;
    // the geometry weighting its vertices or not, retaining texture coordinates and flipping.
    Diff::new(entry!(
        0x00b1_4450,
        branch::emit_ring(Ptr, Ptr, f32, f32, i32, Ptr, Ptr, f32, u32, f32, i32)
    ))
    .tree()
    .inputs(&[
        Input::Of(segments),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::F32Swept(0x3f2a_aaab),
        Input::F32Swept(0x3e99_999a),
    ])
    .max_cases(16)
    .float_sweep(2)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        if c.word(1) == 1 {
            let t = textures();
            leaf_info(
                e,
                &LeafInfo {
                    textures: &t,
                    ..PLAIN_LEAVES
                },
            );
        }
        e.mem.set_u8(FLIP_TEXTURE_V, c.word(5) as u8);
        let b = branch(e, 0, 0);
        let flares: [&[u32]; 2] = [
            &[
                0x3f80_0000,
                0x3f99_999a,
                ONE,
                0x4000_0000,
                HALF,
                0x3e99_999a,
            ],
            &[0x4080_0000, 0x4000_0000, TWO, 0x3f00_0000, ONE, 0xbe4c_cccd],
        ];
        vector(e, b + 0x38, 0x18, &flares[..c.word(3) as usize], 2);
        let g = geometry(e, c.word(5), c.word(4), 1, 1);
        let v = vertex_block(e, [ONE, TWO, 0x4040_0000], 0x3e99_999a, ROWS);
        let profile = block(e, 12, &[0x3fc0_0000, 0x3f40_0000, 0x3e80_0000]);
        vec![
            b,
            v,
            bits(c, 6),
            bits(c, 7),
            c.word(0),
            g,
            profile,
            0x3f19_999a,
            0x1234_5607,
            0x3e80_0000,
            c.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_emit_ring_no_segments() {
    emit_ring_case(&[0]);
}

#[test]
fn speedtree_emit_ring_one_segment() {
    emit_ring_case(&[1]);
}

#[test]
fn speedtree_emit_ring_three_segments() {
    emit_ring_case(&[3]);
}

#[test]
fn rounding_emit_ring() {
    // At angle 0 the ring is the transform's second row: `ring * radius + position` for x is
    // 0x3fab3280 rounded each step and 0x3fab327e once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b1_4450,
            branch::emit_ring(Ptr, Ptr, f32, f32, i32, Ptr, Ptr, f32, u32, f32, i32)
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let b = branch(e, 0, 0);
            let g = geometry(e, 0, 0, 1, 1);
            let rows = [ROWS[0], [0x4015_f443, 0, 0], ROWS[2]];
            let v = vertex_block(e, [0xc059_0f0c, 0, 0], 0x4001_2c5e, rows);
            let profile = block(e, 12, &[ONE, ONE, ONE]);
            vec![b, v, HALF, HALF, 0, g, profile, ONE, 0, 0, 0]
        })
        .run()
        .assert_same();
    }
}

/// A geometry whose coordinate vector holds `count` triples starting two triples into its block
/// (so an index of -1 or -2 still reads the geometry's own memory).
fn geometry_with_coords(e: &mut Engine, count: u32) -> u32 {
    let g = geometry(e, 0, 0, 1, 0);
    let storage = heap(e, 12 * (count + 2), &[]);
    for i in 0..3 * (count + 2) {
        let value = (i as f32 * 0.37 - 2.0).to_bits();
        e.mem.set_u32(storage + 4 * i, value);
    }
    let first = storage + 24;
    words(
        e,
        g + 0x88 + 0x0c,
        &[first, first + 12 * count, first + 12 * count],
    );
    g
}

#[test]
fn speedtree_emit_normals() {
    // One to three rings of one to four points (ring length 0 to 3), starting at offset 0 or 2.
    Diff::new(entry!(0x00b1_4ed0, branch::emit_normals(Ptr, Ptr, u16)))
        .tree()
        .inputs(&[Input::Of(&[1, 3]), Input::Of(&[0, 3]), Input::Of(&[0, 2])])
        .max_calls(100_000)
        .setup(|e, c| {
            world(e);
            let b = branch(e, 0, 0);
            e.mem.set_u32(b + 0x24, c.word(0));
            e.mem.set_u32(b + 0x2c, c.word(2));
            let g = geometry_with_coords(e, 24);
            vec![b, g, c.word(1)]
        })
        .run()
        .assert_same();
}

/// A branch info (0x74 bytes): the cross-section segments, the segments, the first and last
/// branch, the frequency, the tiles and their flags, the twist, the packing exponent, the flares
/// and their parameters (`+0x28`..`+0x4c`), and the nine splines (`+0x50`..`+0x70`), each a
/// [`spline`] of `(a, b, scale)`.
struct Info {
    cross: u32,
    segments: u32,
    first: u32,
    last: u32,
    frequency: u32,
    flags: u32,
    flares: u32,
}

const INFO: Info = Info {
    cross: 3,
    segments: 2,
    first: 0x3e80_0000,
    last: 0x3f40_0000,
    frequency: 0x4000_0000,
    flags: 0,
    flares: 2,
};

/// A spline object for the stand-ins: `Evaluate` is `a + b * t`, `ScaledVariance` `scale * (t +
/// 1/3)`.
fn spline(e: &mut Engine, a: u32, b: u32, scale: u32) -> u32 {
    block(e, 12, &[a, b, scale])
}

fn info_block(e: &mut Engine, info: &Info) -> u32 {
    let at = block(e, 0x74, &[]);
    words(
        e,
        at,
        &[
            info.cross,
            info.segments,
            info.first,
            info.last,
            info.frequency,
            0x3f80_0000,
            0x4000_0000,
            info.flags,
            0x3e99_999a,
            0x3fc0_0000,
            info.flares,
            0x3f40_0000,
            0x3f19_999a,
            0x3dcc_cccd,
            0x4000_0000,
            0x3f00_0000,
            0x3e4c_cccd,
            0x3f00_0000,
            0x3e00_0000,
            0x3fc0_0000,
        ],
    );
    let splines = [
        spline(e, 0x3e4c_cccd, 0x3dcc_cccd, 0x4120_0000), // disturbance
        spline(e, 0x3e99_999a, 0xbe4c_cccd, 0),           // gravity
        spline(e, 0x3f00_0000, 0x3e4c_cccd, 0),           // flexibility
        spline(e, ONE, 0xbf00_0000, 0),                   // flexibility scale
        spline(e, 0x4120_0000, 0x40a0_0000, 0),           // length
        spline(e, 0x3e4c_cccd, 0x3dcc_cccd, 0),           // radius
        spline(e, ONE, 0xbf40_0000, 0),                   // radius scale
        spline(e, 0x41f0_0000, 0x4120_0000, 0),           // start angle
        spline(e, 0x3f00_0000, 0x3e80_0000, 0),           // angle profile
    ];
    words(e, at + 0x50, &splines);
    at
}

#[test]
fn speedtree_build_flares() {
    // No flares, one, three; the start drawn near the period (so later angles wrap) or near zero;
    // the flare vector with room or without.
    Diff::new(entry!(0x00b1_4ca0, branch::build_flares(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[1, 9]), Input::Flag])
        .max_calls(100_000)
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(RAND_STATE, c.word(1));
            let b = branch(e, 0, 0);
            if c.word(2) == 1 {
                vector(e, b + 0x38, 0x18, &[], 4);
            }
            let info = info_block(
                e,
                &Info {
                    flares: c.word(0),
                    ..INFO
                },
            );
            vec![b, info]
        })
        .run()
        .assert_same();
}

/// `rand` answering 128 every time, for the flare builder's rounding check.
fn rand_128(_: &mut Engine, _: &[u32]) -> Ret {
    ret(128)
}

#[test]
fn rounding_build_flares() {
    // A period of 10 and four flares, every draw `rand()` 128: the start 0x3d200140 and the factor
    // 0x3ff05001, so the fourth flare's angle `factor * 3 + start` is 0x40b57c04 rounded each step
    // and 0x40b57c03 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_4ca0, branch::build_flares(Ptr, Ptr)))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                e.register(RAND, rand_128);
                e.mem.set_u32(ANGLE_PERIOD, 0x4120_0000);
                let b = branch(e, 0, 0);
                let info = info_block(e, &Info { flares: 4, ..INFO });
                vec![b, info]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn speedtree_build_strips() {
    // Cross-section segments 0 to 3; one to three vertices; detail level 0 or 1; starting offsets.
    Diff::new(entry!(0x00b1_35a0, branch::build_strips(Ptr, u16, Ptr)))
        .tree()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 3]),
            Input::Flag,
            Input::Of(&[5]),
        ])
        .max_calls(100_000)
        .setup(|e, c| {
            world(e);
            let b = branch(e, 0, 0);
            e.mem.set_u16(b + 0x28, c.word(0) as u16);
            e.mem.set_u32(b + 0x24, c.word(1));
            e.mem.set_u32(b + 0x2c, c.word(3));
            let g = geometry(e, 0, 0, 1, 2);
            vec![b, c.word(2), g]
        })
        .run()
        .assert_same();
}

// ---- The buds and the branches ----

/// The branch info list (`m_vBranchInfo`): `infos`, with room for two more holding the last one
/// (so an index past the count reads an info after the invalid-parameter call).
fn branch_infos(e: &mut Engine, infos: &[u32]) {
    let last = infos.last().copied().unwrap_or(0);
    int_vector(e, BRANCH_INFO_LIST, infos, 2);
    let data = e.mem.u32(BRANCH_INFO_LIST + 0x0c);
    let n = infos.len() as u32;
    words(e, data + 4 * n, &[last, last]);
}

#[test]
fn speedtree_compute_bud() {
    // The parent (none, one without vertices, one with); the blossom level (0, 1, 3: the ancestor
    // walk ends on a branch or runs out); the info index in range or past it; a short length
    // (the minimum wins) or a long one.
    Diff::new(entry!(
        0x00b1_3100,
        branch::compute_bud(Ptr, Ptr, f32, u32, Ptr, f32, Ptr, Ptr, Ptr, f32, i32)
    ))
    .tree()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3]),
        Input::Flag,
        Input::Of(&[0x3c23_d70a, 0x4120_0000]),
        Input::F32Swept(0x3f2a_aaab),
        Input::F32Swept(0x3f4c_cccd),
    ])
    .max_cases(40)
    .float_sweep(4)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        leaf_world(e, 1, 0, 1);
        let leaf = e.mem.u32(LEAF_INFO);
        e.mem.set_u32(leaf + 0x34, c.word(1));
        let info = info_block(e, &INFO);
        e.mem.set_u32(e.mem.u32(info + 0x60), c.word(3));
        branch_infos(e, &[info]);
        let root = branch(e, 0, 0x3f00_0000);
        let mid = branch(e, root, 0x3e80_0000);
        let parent = match c.word(0) {
            0 => 0,
            1 => {
                e.mem.set_u32(mid + 0x24, 0);
                mid
            }
            _ => {
                let v = vertex_block(e, [0x4040_0000, ONE, TWO], ONE, ROWS);
                e.mem.set_u32(mid + 0x20, v);
                e.mem.set_u32(mid + 0x24, 1);
                let rv = vertex_block(e, [0xc000_0000, HALF, ONE], ONE, ROWS);
                e.mem.set_u32(root + 0x20, rv);
                e.mem.set_u32(root + 0x24, 1);
                mid
            }
        };
        let this = branch(e, parent, 0x3f00_0000);
        let position = block(e, 12, &[ONE, TWO, 0x4040_0000]);
        let matrix = block(e, 0x24, &ROWS.concat());
        let axis = block(e, 12, &[0x3f13_cd3a, 0, 0x3f50_0000]);
        let leaves = block(e, 0x18, &[]);
        int_vector(e, leaves, &[], 4);
        let index = if c.word(2) == 1 { 2 } else { 0 };
        vec![
            this,
            parent,
            0x40a0_0000,
            index,
            position,
            bits(c, 4),
            matrix,
            axis,
            leaves,
            bits(c, 5),
            3,
        ]
    })
    .run()
    .assert_same();
}

/// The frond engine at `[011f8c00]` (its flag at `+0x4c`, its level at `+0x48`).
fn frond_engine(e: &mut Engine, on: bool, level: u32) {
    let at = block(e, 0x50, &[]);
    e.mem.set_u32(at + 0x48, level);
    e.mem.set_u8(at + 0x4c, u8::from(on));
    e.mem.set_u32(FROND_ENGINE, at);
}

/// The branch computations' cases: the level (0, the marker 1, the last 2); the frond guide (off,
/// from level 1); the wind blend flag; the expand flag; the radius cap (none, one below the radius);
/// the tile and offset flags; one vertex only (no segments); the seed's parity.
struct Grow {
    level: u32,
    frond: bool,
    blend: bool,
    expand: bool,
    cap: u32,
    flags: u32,
    segments: u32,
    seed: u32,
}

fn grow_world(e: &mut Engine, g: &Grow) -> Vec<u32> {
    grow_world_with(e, g, false)
}

/// [`grow_world`] on [`world_crt`] when `crt_direct`.
fn grow_world_with(e: &mut Engine, g: &Grow, crt_direct: bool) -> Vec<u32> {
    world_with(e, crt_direct);
    leaf_world(e, 4, 2, 1);
    frond_engine(e, g.frond, 1);
    e.mem.set_u8(WIND_BLEND_FLAG, u8::from(g.blend));
    e.mem.set_u8(EXPAND_LAST_FLAG, u8::from(g.expand));
    int_vector(e, LOCAL_LEAVES, &[], 4);
    let infos: Vec<u32> = (0..3)
        .map(|k| {
            info_block(
                e,
                &Info {
                    segments: g.segments,
                    flags: g.flags,
                    // Two children of the trunk, one of each branch, two buds on each twig (the
                    // lengths are about 100).
                    frequency: if k == 1 { 0x3dcc_cccd } else { 0x3e4c_cccd },
                    ..INFO
                },
            )
        })
        .collect();
    branch_infos(e, &infos);
    let this = branch(e, 0, 0);
    if g.seed == 1 {
        add_child(e, this, 0);
    }
    let position = block(e, 12, &[ONE, TWO, 0x4040_0000]);
    let matrix = block(e, 0x24, &ROWS.concat());
    let direction = block(e, 12, &[0, 0, ONE]);
    let geometry = geometry(e, 1, 1, 1, 1);
    let leaves = block(e, 0x18, &[]);
    int_vector(e, leaves, &[], 8);
    vec![
        this,
        g.seed,
        0x4120_0000,
        g.level,
        position,
        0x3f00_0000,
        0x3e80_0000,
        matrix,
        direction,
        geometry,
        leaves,
        0x3f40_0000,
        9,
        g.cap,
    ]
}

const GROWS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

fn grow_case(k: u32) -> Grow {
    let plain = Grow {
        level: 0,
        frond: false,
        blend: false,
        expand: true,
        cap: 0,
        flags: 0,
        segments: 2,
        seed: 0,
    };
    match k {
        0 => plain,
        1 => Grow { level: 1, ..plain },
        2 => Grow { level: 2, ..plain },
        3 => Grow {
            level: 2,
            expand: false,
            ..plain
        },
        4 => Grow {
            frond: true,
            ..plain
        },
        5 => Grow {
            level: 1,
            frond: true,
            blend: true,
            ..plain
        },
        6 => Grow {
            blend: true,
            seed: 1,
            ..plain
        },
        7 => Grow {
            cap: 0x3c23_d70a,
            flags: 0x0001_0101,
            ..plain
        },
        8 => Grow {
            segments: 0,
            ..plain
        },
        _ => Grow {
            level: 1,
            cap: 0x4120_0000,
            flags: 0x0000_0100,
            seed: 1,
            ..plain
        },
    }
}

/// One of the branch computation's cases: a whole tree below it, so one test each (they run side
/// by side).
fn compute_case(k: usize) {
    Diff::new(entry!(
        0x00b1_1050,
        branch::compute(Ptr, i32, f32, i32, Ptr, f32, f32, Ptr, Ptr, Ptr, Ptr, f32, i32, f32)
    ))
    .tree()
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&GROWS[k..=k])])
    .max_calls(1_000_000)
    .setup(|e, c| grow_world(e, &grow_case(c.word(0))))
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_trunk() {
    Diff::new(entry!(
        0x00b1_1050,
        branch::compute(Ptr, i32, f32, i32, Ptr, f32, f32, Ptr, Ptr, Ptr, Ptr, f32, i32, f32)
    ))
    .tree()
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&GROWS[..1])])
    .max_calls(1_000_000)
    .setup(|e, c| grow_world(e, &grow_case(c.word(0))))
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_marker_level() {
    compute_case(1);
}

#[test]
fn speedtree_compute_last_level() {
    compute_case(2);
}

#[test]
fn speedtree_compute_last_level_unexpanded() {
    compute_case(3);
}

#[test]
fn speedtree_compute_frond_guide() {
    compute_case(4);
}

#[test]
fn speedtree_compute_frond_guide_below() {
    compute_case(5);
}

#[test]
fn speedtree_compute_wind_blend() {
    compute_case(6);
}

#[test]
fn speedtree_compute_radius_cap() {
    compute_case(7);
}

#[test]
fn speedtree_compute_no_segments() {
    compute_case(8);
}

#[test]
fn speedtree_compute_capped_branch() {
    compute_case(9);
}

// ---- The indexed geometry ----

/// Floats the geometry's arrays copy (through the x87 or as words): an ordinary one, a signalling
/// and a quiet NaN, -0 and the smallest denormal.
const COPY_FLOATS: &[u32] = &[ONE, 0x7f80_0001, NAN, 0x8000_0000, 1];

/// A colour channel whose product with 255 parts by precision (see [`rounding_pack_color`]).
const PACK_PARTS: u32 = 0x3f81_0101;
/// The wind blend's rotated coordinate, original coordinate and weight that part by precision.
const WIND_MOVED: u32 = 0x3f4b_f626;
const WIND_FROM: u32 = 0x406b_ca43;
const WIND_WEIGHT: u32 = 0xc048_080e;

/// Gives the vector at `at` (its proxy kept) `count` elements of `size` bytes, element `i` from
/// `word(i)` for each word, with `spare` elements of room more, its storage from `operator new`.
fn fill_vector(
    e: &mut Engine,
    at: u32,
    size: u32,
    count: u32,
    spare: u32,
    word: impl Fn(u32) -> u32,
) {
    let capacity = count + spare;
    let data = if capacity == 0 {
        0
    } else {
        heap(e, size * capacity, &[])
    };
    for i in 0..size * count / 4 {
        e.mem.set_u32(data + 4 * i, word(i));
    }
    words(
        e,
        at + 0x0c,
        &[data, data + size * count, data + size * capacity],
    );
}

/// A float with full mantissa bits for word `i` of a filled vector.
fn float_word(i: u32) -> u32 {
    ((i as f32) * 0.618_034 - 1.25).to_bits()
}

#[test]
fn speedtree_set_num_lod_levels() {
    // A fresh geometry or one with two levels already; zero, one or three levels.
    Diff::new(entry!(
        0x00b2_fb30,
        indexedgeometry::set_num_lod_levels(Ptr, u16)
    ))
    .tree()
    .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
    // The row vector the resizes insert from and tidy: the translation builds it in its own frame
    // and hands that area to the resize in place, the native builds it in a local and passes its
    // six words, which the resize's entry lays out in an area of its own. The two are other locals,
    // so the row's inserts and tidies are left out of the call comparison (the memory they leave
    // still compares) and a stack address stored in memory compares as one.
    .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
    .local_at(0x00b3_36a0, 0, 0x18)
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 3])])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, c.word(0));
        vec![g, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_transform_coords() {
    // No coordinates, one triple, three; weighting off or on, with no original coordinates or with
    // them.
    Diff::new(entry!(
        0x00b2_fc50,
        indexedgeometry::transform_coords(Ptr, Ptr)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        let g = geometry(e, 0, c.word(1), 1, 0);
        fill_vector(e, g + 0x88, 12, n, 0, float_word);
        let originals = if c.word(2) == 1 { n } else { 0 };
        fill_vector(e, g + 0xa0, 12, originals, 0, |i| float_word(i + 40));
        let matrix = block(
            e,
            0x40,
            &(0..16).map(|i| float_word(i + 7)).collect::<Vec<_>>(),
        );
        vec![g, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_add_strip() {
    // Level 0 or 1 of two; the strip counter at 0 or 2; a length of 2 or 300.
    Diff::new(entry!(
        0x00b2_fdc0,
        indexedgeometry::add_strip(Ptr, u16, u32, u16)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 2]), Input::Of(&[2, 300])])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 2);
        e.mem.set_u16(g + 0x26, c.word(1) as u16);
        vec![g, c.word(0), 0x00ab_cdef, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_colors() {
    // The packed colour of three channels (a NaN, the edges, ordinary values).
    Diff::new(entry!(
        0x00b3_0060,
        indexedgeometry::pack_color(Ptr, Ptr) -> u32
    ))
    .tree()
    .inputs(&inputs(&[&[Input::F32], &SWEPT[..2]]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        vec![0x1234, block(e, 12, &floats(c, 0, 3))]
    })
    .run()
    .assert_same();
    // Appended to the colours, with room and without.
    Diff::new(entry!(0x00b3_0020, indexedgeometry::add_color(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Flag, Input::F32Swept(0x3f2a_aaab)])
        .float_sweep(8)
        .setup(|e, c| {
            world(e);
            let g = geometry(e, 0, 0, 1, 0);
            fill_vector(e, g + 0x70, 4, 2, c.word(0) * 2, |i| i + 0x100);
            vec![g, block(e, 12, &[bits(c, 1), HALF, ONE])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_2210, indexedgeometry::push_color(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => int_vector(e, v, &[], 0),
                1 => int_vector(e, v, &[1, 2], 3),
                _ => int_vector(e, v, &[1, 2], 0),
            };
            vec![v, block(e, 4, &[0xff11_2233])]
        })
        .run()
        .assert_same();
}

#[test]
fn rounding_pack_color() {
    // `FLD c; FMUL qword 255` truncated: c = 0x3f810101 makes the product 257 - 2^-23, which 53 bits
    // keep (256) and 24 bits round to 257.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b3_0060,
            indexedgeometry::pack_color(Ptr, Ptr) -> u32
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            vec![0x1234, block(e, 12, &[PACK_PARTS, PACK_PARTS, PACK_PARTS])]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn speedtree_vertex_arrays() {
    // A position with weighting and wind method 1 or not.
    Diff::new(entry!(0x00b3_00c0, indexedgeometry::add_position(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Flag, Input::Of(&[1, 2]), Input::Of(COPY_FLOATS)])
        .setup(|e, c| {
            world(e);
            let g = geometry(e, 0, c.word(0), c.word(1), 0);
            vec![g, block(e, 12, &[c.word(2), HALF, ONE])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_0190, indexedgeometry::add_normal(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(COPY_FLOATS)])
        .setup(|e, c| {
            world(e);
            let g = geometry(e, 0, 0, 1, 0);
            vec![g, block(e, 12, &[c.word(0), HALF, ONE])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_05f0, indexedgeometry::add_tangent(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(COPY_FLOATS)])
        .setup(geometry_and_triple)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_0660, indexedgeometry::add_binormal(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(COPY_FLOATS)])
        .setup(geometry_and_triple)
        .run()
        .assert_same();
    // The second texture coordinates, flipped or not.
    Diff::new(entry!(
        0x00b3_04f0,
        indexedgeometry::add_tex_coord1(Ptr, Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(COPY_FLOATS)])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(FLIP_TEXTURE_V, c.word(0) as u8);
        let g = geometry(e, 0, 0, 1, 0);
        vec![g, block(e, 8, &[HALF, c.word(1)])]
    })
    .run()
    .assert_same();
    // The wind data: groups below, at and above the span.
    Diff::new(entry!(0x00b3_0560, indexedgeometry::add_wind(Ptr, f32, u8)))
        .tree()
        .inputs(&[Input::Of(COPY_FLOATS), Input::Of(&[0, 2, 3, 0xff])])
        .setup(|e, c| {
            world(e);
            let g = geometry(e, 0, 1, 1, 0);
            vec![g, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

/// A plain geometry and a triple whose first float is the case's.
fn geometry_and_triple(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let g = geometry(e, 0, 0, 1, 0);
    vec![g, block(e, 12, &[c.word(0), HALF, ONE])]
}

#[test]
fn speedtree_add_tex_coords() {
    // The vertex counter at half the coordinates (they grow) or below; the texture index -1, 0 or
    // 5 (only above -1 stored); retained or not; flipped or not.
    Diff::new(entry!(
        0x00b3_01f0,
        indexedgeometry::add_tex_coords(Ptr, Ptr, i16)
    ))
    .tree()
    .inputs(&[
        Input::Flag,
        Input::Of(&[u32::MAX, 0, 5]),
        Input::Flag,
        Input::Flag,
        Input::Of(COPY_FLOATS),
    ])
    .max_cases(40)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(FLIP_TEXTURE_V, c.word(3) as u8);
        let g = geometry(e, c.word(2), 0, 1, 0);
        // Two vertices' coordinates (and originals, indices) already there; the counter at 2 (they
        // grow) or at 1.
        fill_vector(e, g + 0x100, 8, 2, 0, float_word);
        fill_vector(e, g + 0x118, 8, 2, 0, |i| float_word(i + 9));
        fill_vector(e, g + 0x130, 1, 4, 0, |_| 0x0101_0101);
        e.mem.set_u16(g + 0x22, if c.word(0) == 1 { 2 } else { 1 });
        vec![g, block(e, 8, &[c.word(4), 0x3f2a_aaab]), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_levels_and_strips() {
    // The counter's level reset (level 0 or 1).
    Diff::new(entry!(
        0x00b3_06d0,
        indexedgeometry::reset_strip_counter(Ptr, u16)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 2);
        e.mem.set_u16(g + 0x26, 5);
        vec![g, c.word(0)]
    })
    .run()
    .assert_same();
    // A level's first strip: an empty row or one with strips.
    Diff::new(entry!(
        0x00b3_0730,
        indexedgeometry::first_strip(Ptr, u16) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 2);
        if c.word(0) == 1 {
            e.call(0x00b2_fdc0, &args![g, 1u32, 0x00ab_0000u32, 6u32]);
        }
        vec![g, 1]
    })
    .run()
    .assert_same();
    // A vertex's original coordinates: none (the invalid-parameter path) or some.
    Diff::new(entry!(
        0x00b3_1020,
        indexedgeometry::original_coords(Ptr, u32) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 2, 0x4000_0000])])
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 0);
        fill_vector(e, g + 0xa0, 12, 3 * c.word(0), 0, float_word);
        vec![g, c.word(1)]
    })
    .run()
    .assert_same();
}

/// A geometry for the wind effect: `vertices` coordinates and originals, their weights and matrix
/// indices, a level of two strips over them (one repeating a vertex), and the wind matrices.
/// The fixture's shape: already valid; the computed bytes there (zeroed) or to allocate; the
/// original coordinates there or an empty vector over their storage; the coordinates the same.
struct Wind {
    valid: bool,
    flags: bool,
    originals: bool,
    coords: bool,
}

fn wind_geometry(e: &mut Engine, vertices: u32, w: Wind) -> u32 {
    let Wind {
        valid,
        flags,
        originals,
        coords,
    } = w;
    let g = geometry(e, 0, 1, 1, 1);
    e.mem.set_u8(g + 0x12, u8::from(valid));
    fill_vector(e, g + 0x88, 12, vertices, 0, float_word);
    if !coords {
        // An empty vector over storage that holds the triples: the vertex count is then zero (no
        // bytes cleared), and the checked destination (00b30c1e) calls the invalid-parameter path
        // and writes the storage all the same.
        let first = e.mem.u32(g + 0x88 + 0x0c);
        e.mem.set_u32(g + 0x88 + 0x10, first);
    }
    fill_vector(e, g + 0xa0, 12, vertices, 0, |i| float_word(i + 30));
    if !originals {
        // An empty vector over storage that still holds the triples: the checked `[vertex]`
        // (00b30a69) calls the invalid-parameter path and reads them all the same.
        let first = e.mem.u32(g + 0xa0 + 0x0c);
        e.mem.set_u32(g + 0xa0 + 0x10, first);
    }
    fill_vector(e, g + 0x160, 4, vertices, 0, |i| float_word(i + 3));
    fill_vector(e, g + 0x178, 1, vertices.div_ceil(4) * 4, 0, |i| {
        0x0201_0003 + i
    });
    if flags {
        let bytes = heap(e, vertices.max(1), &[]);
        e.mem.set_u32(g + 0x0c, bytes);
    }
    let first = block(e, 8, &[0x0002_0000, 0x0003_0001]);
    let second = block(e, 4, &[0x0000_0003]);
    e.call(0x00b2_fdc0, &args![g, 0u32, first, 4u32]);
    e.mem.set_u16(g + 0x26, 1);
    e.call(0x00b2_fdc0, &args![g, 0u32, second, 2u32]);
    let table = block(
        e,
        0x40 * 8,
        &(0..0x80).map(|i| float_word(i + 11)).collect::<Vec<_>>(),
    );
    e.mem.set_u32(WIND_MATRICES, table);
    g
}

#[test]
fn speedtree_compute_wind_effect() {
    // Already valid; the computed bytes to allocate or there; four vertices; the original
    // coordinates there or an empty vector; the coordinates there or (with the bytes there) an
    // empty vector.
    Diff::new(entry!(
        0x00b3_0800,
        indexedgeometry::compute_wind_effect(Ptr, u16) -> bool
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let w = Wind {
            valid: c.word(0) == 1,
            flags: c.word(1) == 1 || c.word(3) == 1,
            originals: c.word(2) == 0,
            coords: c.word(3) == 0,
        };
        let g = wind_geometry(e, 4, w);
        vec![g, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn rounding_compute_wind_effect() {
    // `(rotated - original) * weight + original` with the product stood in: 0x414b5853 rounded
    // each step, 0x414b5852 once.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b3_0800,
            indexedgeometry::compute_wind_effect(Ptr, u16) -> bool
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .max_calls(100_000)
        .setup(|e, _| {
            world(e);
            let g = wind_geometry(
                e,
                4,
                Wind {
                    valid: false,
                    flags: false,
                    originals: true,
                    coords: true,
                },
            );
            // The wind effect's rotation is the vector-times-matrix product, now native and so
            // not standable in: give every wind matrix a zero linear part and the moved point as
            // its translation, so the product is the moved point exactly.
            let table = e.mem.u32(WIND_MATRICES);
            for index in 0..8u32 {
                let matrix = table + 0x40 * index;
                for word in 0..12u32 {
                    e.mem.set_u32(matrix + 4 * word, 0);
                }
                e.mem.set_u32(matrix + 0x30, WIND_MOVED);
                e.mem.set_u32(matrix + 0x34, WIND_MOVED);
                e.mem.set_u32(matrix + 0x38, WIND_MOVED);
            }
            let originals = e.mem.u32(g + 0xa0 + 0x0c);
            let weights = e.mem.u32(g + 0x160 + 0x0c);
            for v in 0..4 {
                words(e, originals + 12 * v, &[WIND_FROM, WIND_FROM, WIND_FROM]);
                e.mem.set_u32(weights + 4 * v, WIND_WEIGHT);
            }
            vec![g, 0]
        })
        .run()
        .assert_same();
    }
}

// ---- The NaN choice and the cross product's rounding ----

#[test]
fn speedtree_matrix_product_nan_choice() {
    // `FLD this[0]; FMUL other[0]`: a quiet NaN on the left, a signalling one on the right, all
    // else zero. The x87 answers the quiet one, 0x7fc00001, at either precision (loading both quiet
    // would answer 0x7fe00002, the larger significand).
    Diff::new(entry!(
        0x00b1_2940,
        branch::matrix_product(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let mut left = [0u32; 9];
        let mut right = [0u32; 9];
        left[0] = 0x7fc0_0001;
        right[0] = 0x7fa0_0002;
        let this = block(e, 0x24, &left);
        let other = block(e, 0x24, &right);
        let out = block(e, 0x24, &[0; 9]);
        vec![this, out, other]
    })
    .run()
    .assert_same();
}

#[test]
fn rounding_cross() {
    // `this.y = 0x3f000004`, `other.z = 0x00800001`, all else zero: `out.x` is 0x00400002 on main
    // (the product rounded to 24 bits, then to a denormal at the store) and 0x00400003 on the
    // other threads (rounded once, at the store).
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00b1_2810, branch::cross(Ptr, Ptr, Ptr) -> Ptr))
            .tree()
            .by(base)
            .inputs(&[Input::Flag])
            .setup(|e, _| {
                world(e);
                let this = block(e, 12, &[0, 0x3f00_0004, 0]);
                let other = block(e, 12, &[0, 0, 0x0080_0001]);
                let out = block(e, 12, &[0; 3]);
                vec![this, out, other]
            })
            .run()
            .assert_same();
    }
}

// ---- The crt family's functions called directly ----
//
// The game calls the crt family's `sqrt`, `_ftol2`, `rand` and `memcpy` directly from these
// functions; the comparisons above call them by address. These name the crt family, so the typed
// runs take the direct route: every function of the family that calls one of them directly
// (normalize, pack_color, random_between, build_strips, emit_ring, transform_coords,
// compute_wind_effect, make_leaf, compute), on ordinary inputs (a NaN reaching `sqrt`'s translation
// stops at an import).

#[test]
fn crt_direct_normalize() {
    Diff::new(entry!(0x00b1_2790, branch::normalize(Ptr)))
        .tree_crt()
        .inputs(&SWEPT[..3])
        .float_sweep(8)
        .setup(|e, c| {
            world_crt(e);
            vec![block(e, 12, &floats(c, 0, 3))]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_direct_pack_color() {
    // `_ftol2` of each channel times 255: ordinary channels, the parting one, a negative one.
    Diff::new(entry!(
        0x00b3_0060,
        indexedgeometry::pack_color(Ptr, Ptr) -> u32
    ))
    .tree_crt()
    .inputs(&[
        Input::Of(&[0x3f2a_aaab, PACK_PARTS, 0xbf00_0000, 0x4040_0000]),
        Input::F32Swept(0x3e99_999a),
    ])
    .float_sweep(4)
    .setup(|e, c| {
        world_crt(e);
        vec![0x1234, block(e, 12, &[c.word(0), bits(c, 1), ONE])]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_direct_random_between() {
    // `rand` through `_getptd`'s thread data, from three states.
    Diff::new(entry!(0x00b1_4e90, branch::random_between(f32, f32) -> f32))
        .tree_crt()
        .inputs(&[
            Input::Of(&[1, 77, 0x1234_5678]),
            Input::F32Swept(0xc0a0_0000),
        ])
        .float_sweep(4)
        .setup(|e, c| {
            world_crt(e);
            e.mem.set_u32(THREAD_DATA + 0x14, c.word(0));
            vec![bits(c, 1), 0x40a0_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_direct_build_strips() {
    // `_ftol2` of the running position.
    Diff::new(entry!(0x00b1_35a0, branch::build_strips(Ptr, u16, Ptr)))
        .tree_crt()
        .inputs(&[Input::Of(&[2, 3]), Input::Of(&[2, 3])])
        .max_calls(100_000)
        .setup(|e, c| {
            world_crt(e);
            let b = branch(e, 0, 0);
            e.mem.set_u16(b + 0x28, c.word(0) as u16);
            e.mem.set_u32(b + 0x24, c.word(1));
            e.mem.set_u32(b + 0x2c, 5);
            let g = geometry(e, 0, 0, 1, 1);
            vec![b, 0, g]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_direct_emit_ring() {
    // `memcpy` of the moved point and `sqrt` in the normalisation, with one and two flares.
    Diff::new(entry!(
        0x00b1_4450,
        branch::emit_ring(Ptr, Ptr, f32, f32, i32, Ptr, Ptr, f32, u32, f32, i32)
    ))
    .tree_crt()
    .inputs(&[Input::Of(&[1, 2])])
    .max_calls(100_000)
    .setup(|e, c| {
        world_crt(e);
        let b = branch(e, 0, 0);
        let flares: [&[u32]; 2] = [
            &[
                0x3f80_0000,
                0x3f99_999a,
                ONE,
                0x4000_0000,
                HALF,
                0x3e99_999a,
            ],
            &[0x4080_0000, 0x4000_0000, TWO, 0x3f00_0000, ONE, 0xbe4c_cccd],
        ];
        vector(e, b + 0x38, 0x18, &flares[..c.word(0) as usize], 2);
        let g = geometry(e, 0, 1, 1, 1);
        let v = vertex_block(e, [ONE, TWO, 0x4040_0000], 0x3e99_999a, ROWS);
        let profile = block(e, 12, &[0x3fc0_0000, 0x3f40_0000, 0x3e80_0000]);
        vec![
            b,
            v,
            0x3f2a_aaab,
            0x3e99_999a,
            1,
            g,
            profile,
            0x3f19_999a,
            0x1234_5607,
            0x3e80_0000,
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_direct_transform_coords() {
    // `memcpy` of each transformed triple: one triple, with weighting and the original triple.
    Diff::new(entry!(
        0x00b2_fc50,
        indexedgeometry::transform_coords(Ptr, Ptr)
    ))
    .tree_crt()
    .inputs(&[Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world_crt(e);
        let g = geometry(e, 0, c.word(0), 1, 0);
        fill_vector(e, g + 0x88, 12, 1, 0, float_word);
        fill_vector(e, g + 0xa0, 12, 1, 0, |i| float_word(i + 40));
        let matrix = block(
            e,
            0x40,
            &(0..16).map(|i| float_word(i + 7)).collect::<Vec<_>>(),
        );
        vec![g, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_direct_compute_wind_effect() {
    // `memcpy` of each blended triple: a geometry not yet valid with its strips, the bytes to
    // allocate or there.
    Diff::new(entry!(
        0x00b3_0800,
        indexedgeometry::compute_wind_effect(Ptr, u16) -> bool
    ))
    .tree_crt()
    .inputs(&[Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world_crt(e);
        let w = Wind {
            valid: false,
            flags: c.word(0) == 1,
            originals: true,
            coords: true,
        };
        vec![wind_geometry(e, 4, w), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_direct_make_leaf() {
    // `_ftol2` of the random texture draw and of the colour scale, dimmed and not.
    Diff::new(entry!(
        0x00b1_3c10,
        branch::make_leaf(Ptr, Ptr, f32, Ptr, Ptr, Ptr, f32, i32, Ptr)
    ))
    .tree_crt()
    .inputs(&[Input::Of(&[1, 4]), Input::Flag])
    .setup(|e, c| {
        world_crt(e);
        leaf_world(e, c.word(0), 0, c.word(1));
        int_vector(e, LOCAL_LEAVES, &[], 2);
        let position = block(e, 12, &[ONE, TWO, 0x4040_0000]);
        let leaves = block(e, 0x18, &[]);
        int_vector(e, leaves, &[], 2);
        let root = branch(e, 0, 0x3e80_0000);
        let node = branch(e, root, 0x3f40_0000);
        let start = block(e, 12, &[0x3f99_999a, 0xbf00_0000, 0x3e80_0000]);
        let direction = block(e, 12, &[0x3f13_cd3a, 0x3f13_cd3a, 0x3f13_cd3a]);
        vec![
            0x1234,
            position,
            0x3f2a_aaab,
            node,
            start,
            direction,
            0x3f4c_cccd,
            7,
            leaves,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn crt_direct_compute() {
    // `_ftol2` of the child count, and every crt call of the tree below it.
    Diff::new(entry!(
        0x00b1_1050,
        branch::compute(Ptr, i32, f32, i32, Ptr, f32, f32, Ptr, Ptr, Ptr, Ptr, f32, i32, f32)
    ))
    .tree_crt()
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&GROWS[..1])])
    .max_calls(1_000_000)
    .setup(|e, c| grow_world_with(e, &grow_case(c.word(0)), true))
    .run()
    .assert_same();
}

// ---- The tree object's accessors and the indexed geometry's fronts (speedtreert_c) ----

const STRLEN: u32 = 0x00ec_6130;
const STRING_ASSIGN_TEXT: u32 = 0x0044_a7f0;
const STRING_TIDY: u32 = 0x0044_a730;
const EXCEPTION_DESTRUCT: u32 = 0x00ec_79a1;
const EXCEPTION_COPY_CONSTRUCT: u32 = 0x00ac_a270;
const FROND_GEOMETRY_DESTRUCT: u32 = 0x00b2_e9c0;
const DEALLOCATE: u32 = 0x00aa_4060;
const COMPUTE_LEAF_STATIC_LIGHTING: u32 = 0x00b2_a210;
const DISCRETE_BRANCH_LOD: u32 = 0x00b0_8530;
const ATAN2: u32 = 0x00ec_9760;
const ANGLE_MATH_FUNCTION: u32 = 0x00ec_9610;
const LEAF_GEOMETRY_SETUP: u32 = 0x00b2_88f0;
const LEAF_GEOMETRY_LEVEL: u32 = 0x00b2_8e40;
const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;

/// A `CSpeedTreeRT` block (0xA0 bytes) with word `fields` (offset, word).
fn speedtree_tree(e: &mut Engine, fields: &[(u32, u32)]) -> u32 {
    let tree = block(e, 0xA0, &[0; 40]);
    for (offset, value) in fields {
        e.mem.set_u32(tree + offset, *value);
    }
    tree
}

/// The string assign `SetError` uses, answered without a real error string.
fn error_doubles(e: &mut Engine) {
    e.register_double(STRLEN, |_, _| ret(3));
    e.register_double(STRING_ASSIGN_TEXT, |_, _| ret(0));
}

#[test]
fn speedtree_get_bounding_box() {
    // A destination, or none (the SetError path).
    Diff::new(entry!(
        0x00b0_8c80,
        speedtreert_c::get_bounding_box(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        let sizes = block(e, 0x18, &[1, 2, 3, 4, 5, 6]);
        let tree = speedtree_tree(e, &[(0x40, sizes)]);
        let out = if c.word(0) == 1 {
            block(e, 0x18, &[0xdead_beef; 6])
        } else {
            0
        };
        vec![tree, out]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_leaf_static_lighting() {
    Diff::new(entry!(
        0x00b0_8cc0,
        speedtreert_c::compute_leaf_static_lighting(Ptr)
    ))
    .tree()
    .inputs(&[
        Input::F32Swept(0x3f9d_70a4),
        Input::F32Swept(0xbf40_0000),
        Input::F32Swept(0x3eaa_aaab),
        Input::F32Swept(0x4049_0fdb),
        Input::F32Swept(0xbe4c_cccd),
        Input::F32Swept(0x3f35_04f3),
    ])
    .float_sweep(16)
    .setup(|e, c| {
        world(e);
        e.register_double(COMPUTE_LEAF_STATIC_LIGHTING, |e, a| logged(e, a, 0xa210));
        let sizes = block(e, 0x18, &floats(c, 0, 6));
        let engine = block(e, 0x100, &[]);
        e.mem.set_u32(engine + 0xD8, 3);
        e.mem.set_u32(engine + 0xEC, 7);
        let lighting = block(e, 0x40, &[]);
        vec![speedtree_tree(
            e,
            &[(0x00, engine), (0x0C, lighting), (0x40, sizes)],
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn rounding_compute_leaf_static_lighting() {
    // `(max + min) * 0.5`: 1 + 2^-23 rounds to 1 at 24 bits, so the centre is 0.5 there and
    // 0x3f000001 once rounded at the store.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b0_8cc0,
            speedtreert_c::compute_leaf_static_lighting(Ptr)
        ))
        .tree()
        .by(base)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            e.register_double(COMPUTE_LEAF_STATIC_LIGHTING, |e, a| logged(e, a, 0xa210));
            let sizes = block(e, 0x18, &[0, 0, 0, 0x3f80_0001, 0, 0]);
            let engine = block(e, 0x100, &[]);
            e.mem.set_u32(engine + 0xD8, 3);
            e.mem.set_u32(engine + 0xEC, 7);
            let lighting = block(e, 0x40, &[]);
            vec![speedtree_tree(
                e,
                &[(0x00, engine), (0x0C, lighting), (0x40, sizes)],
            )]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn speedtree_construct_parse_error() {
    Diff::new(entry!(0x00b0_96a0, speedtreert_c::construct_parse_error(Ptr, Ptr) -> Ptr))
        .tree()
        .family(&forms::FORMS)
        .ignore_calls(&STRING_IN_PLACE)
        // assign_range reads the length and allocator limit directly.
        .ignore_calls(&[0x0082_5c00, 0x0065_f7f0])
        .inputs(&[Input::Of(&[0, 3, u32::MAX])])
        .setup(|e, c| {
            e.map(0x0101_73f0, 4);
            e.mem.set_u32(0x0101_73f0, c.word(0));
            let object = block(e, 0x28, &[0xdead_beef; 10]);
            let message = block(e, 0x1c, &[]);
            e.mem.set_cstr(message + 4, b"parse error");
            e.mem.set_u32(message + 0x14, 11);
            e.mem.set_u32(message + 0x18, 15);
            vec![object, message]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_parse_error_destruct() {
    Diff::new(entry!(
        0x00b0_9780,
        speedtreert_c::parse_error_destruct(Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register_double(STRING_TIDY, |e, a| logged(e, a, 0xa730));
        e.register_double(EXCEPTION_DESTRUCT, |e, a| logged(e, a, 0x79a1));
        vec![block(
            e,
            0x20,
            &[0x1111_2222, 0, 0, 0x3333_4444, 0, 0, c.word(0)],
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_error_copy_construct() {
    Diff::new(entry!(
        0x00b0_97b0,
        speedtreert_c::parse_error_copy_construct(Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register_double(EXCEPTION_COPY_CONSTRUCT, |e, a| logged(e, a, 0xa270));
        let this = block(e, 0x20, &[0; 8]);
        let other = block(e, 0x20, &[c.word(0), 0, 0, 0, 0x55, 0, 0, 0]);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_string_destruct() {
    Diff::new(entry!(0x00b0_9f70, speedtreert_c::string_destruct(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register_double(STRING_TIDY, |e, a| logged(e, a, 0xa730));
            vec![block(e, 0x1c, &[c.word(0), 0, 0, 0, 0x1234])]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_collision_object_count() {
    // No objects, or vectors of zero, one and three 0x1C-byte elements.
    Diff::new(entry!(
        0x00b0_a260,
        speedtreert_c::collision_object_count(Ptr) -> i32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let objects = if count == 0 {
            0
        } else {
            let vector = block(e, 0x40, &[]);
            fill_vector(e, vector, 0x1C, count, 0, |i| i + 0x100);
            vector
        };
        vec![speedtree_tree(e, &[(0x58, objects)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_get_collision_object() {
    // Missing and empty vectors, first and last shapes, out-of-range indices, and a type output
    // aliasing the vector's begin pointer. The formatter can return inline or heap text.
    Diff::new(entry!(
        0x00b0_a2a0,
        speedtreert_c::get_collision_object(Ptr, u32, u32, u32, u32)
    ))
    .tree_crt()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
    .setup(|e, c| {
        world_crt(e);
        let scenario = c.word(0);
        let heap_text = if c.word(1) != 0 {
            block(e, 4, &[0x4142])
        } else {
            0
        };
        e.register_double(0x00b1_8860, move |e, a| {
            put_string(e, a[0], heap_text);
            ret(0)
        });
        e.register_double(STRING_ASSIGN_TEXT, quiet);
        e.register_double(STRING_TIDY, quiet);
        let objects = block(e, 0x18, &[]);
        let data = block(e, 0x38, &[1, ONE, TWO, 3, 4, 5, 6, 2, 8, 9, 10, 11, 12, 13]);
        let count = if scenario == 1 { 0 } else { 2 };
        words(e, objects + 0xc, &[data, data + count * 0x1c, data + 0x38]);
        let out = block(e, 0x1c, &[0xdead_beef; 7]);
        let type_out = if scenario == 6 {
            // Writing the type advances the vector to the second shape before the copies.
            e.mem.set_u32(data, data + 0x1c);
            objects + 0xc
        } else {
            out
        };
        let index = match scenario {
            3 => 1,
            4 => 2,
            5 => u32::MAX,
            _ => 0,
        };
        let tree = speedtree_tree(e, &[(0x58, if scenario == 0 { 0 } else { objects })]);
        vec![tree, index, type_out, out + 4, out + 0x10]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_delete_frond_geometry() {
    // Computed or not; a geometry or not; instance data or not; a shared count of none, 1 or 2.
    Diff::new(entry!(
        0x00b0_a7a0,
        speedtreert_c::delete_frond_geometry(Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        e.register_double(FROND_GEOMETRY_DESTRUCT, |e, a| logged(e, a, 0xe9c0));
        e.register_double(DEALLOCATE, |e, a| logged(e, a, 0x4060));
        let geometry = if c.word(1) == 1 {
            block(e, 0x20, &[1, 2, 3])
        } else {
            0
        };
        let instance = if c.word(2) == 1 {
            block(e, 0x14, &[])
        } else {
            0
        };
        let count = match c.word(3) {
            1 => block(e, 4, &[1]),
            2 => block(e, 4, &[2]),
            _ => 0,
        };
        let tree = speedtree_tree(e, &[(0x34, instance), (0x60, geometry), (0x30, count)]);
        e.mem.set_u8(tree + 0x45, c.word(0) as u8);
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_strip_count_and_lengths() {
    // The strip count of a level: -1 (0), 0 and 1 (rows of 2 and 4 elements), 2 (past the rows).
    Diff::new(entry!(
        0x00b0_a9a0,
        speedtreert_c::strip_count(Ptr, i16) -> u16
    ))
    .tree()
    .inputs(&[Input::Of(&[0xffff_ffff, 0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 2);
        for level in 0..2u32 {
            let row = e.mem.u32(g + 0x58 + 0x0c) + level * 0x18;
            fill_vector(e, row, 4, (level + 1) * 2, 0, |i| i + 10);
        }
        vec![g, c.word(0)]
    })
    .run()
    .assert_same();
    // The first strip length of a level: -1 and 2 (out of range, 0), 0 (empty, 0), 1 (its first).
    Diff::new(entry!(
        0x00b0_aa20,
        speedtreert_c::first_strip_length(Ptr, i16) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0xffff_ffff, 0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let g = geometry(e, 0, 0, 1, 2);
        let row = e.mem.u32(g + 0x40 + 0x0c) + 0x18;
        fill_vector(e, row, 2, 3, 0, |i| i + 0x20);
        vec![g, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_geometry_fronts() {
    // Each front-of-vector getter: an empty vector (null) or two elements (the first).
    Diff::new(entry!(0x00b0_b4b0, speedtreert_c::first_color(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0x70))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b530, speedtreert_c::first_coord(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0x88))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b5b0, speedtreert_c::first_normal(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0xb8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b630, speedtreert_c::first_binormal(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0xd0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b6b0, speedtreert_c::first_tangent(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0xe8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_b730, speedtreert_c::first_tex_coord(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| geometry_front(e, c, 0x100))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_b7b0,
        speedtreert_c::first_tex_coord1(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| geometry_front(e, c, 0x148))
    .run()
    .assert_same();
}

/// A geometry whose vector at `offset` holds the case's count (0 or 2) of 4-byte elements.
fn geometry_front(e: &mut Engine, c: &Case, offset: u32) -> Vec<u32> {
    world(e);
    let g = geometry(e, 0, 0, 1, 0);
    let count = c.word(0);
    if count > 0 {
        fill_vector(e, g + offset, 4, count, 0, float_word);
    }
    vec![g]
}

/// A tree with a branch geometry whose record vectors, strips and strip lengths are filled, for
/// the geometry-record tests.
fn branch_geometry_tree(e: &mut Engine) -> (u32, u32) {
    let g = geometry(e, 0, 0, 1, 2);
    fill_vector(e, g + 0x88, 4, 9, 0, float_word);
    for offset in [0x70u32, 0xb8, 0xd0, 0xe8, 0x100, 0x148] {
        fill_vector(e, g + offset, 4, 2, 0, |i| float_word(i + 5));
    }
    for level in 0..2u32 {
        let row = e.mem.u32(g + 0x58 + 0x0c) + level * 0x18;
        fill_vector(e, row, 4, 2, 0, |i| 0x1000 + i);
        let row = e.mem.u32(g + 0x40 + 0x0c) + level * 0x18;
        fill_vector(e, row, 2, 3, 0, |i| i + 1);
    }
    let engine = block(e, 0x100, &[]);
    e.mem.set_u32(engine + 0x14, 0x3f00_0000);
    e.mem.set_u32(engine + 0x78, 2);
    e.mem.set_u32(engine + 0xD8, 2);
    let tree = speedtree_tree(
        e,
        &[
            (0x00, engine),
            (0x04, g),
            (0x1C, 0x3f80_0000),
            (0x20, 0x3f00_0000),
            (0x28, 0x3e80_0000),
            (0x44, 0xff),
        ],
    );
    let out = block(e, 0x40, &[]);
    (tree, out)
}

#[test]
fn speedtree_get_branch_geometry() {
    // No branch geometry (SetError); then a branch geometry, with the discrete flag off and on.
    Diff::new(entry!(
        0x00b0_b1d0,
        speedtreert_c::get_branch_geometry(Ptr, u32, i16)
    ))
    .tree()
    .translation_calls_plainly(&[DISCRETE_BRANCH_LOD])
    .inputs(&[Input::Of(&[0xffff_ffff, 0, 1]), Input::Flag, Input::Flag])
    .max_cases(12)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        e.map(0x0102_3000, 0x1000);
        e.mem.set_u32(0x0102_3cd8, 255.0f32.to_bits());
        e.mem.set_u32(0x0101_1590, 0x3f00_0000);
        let (tree, out) = branch_geometry_tree(e);
        if c.word(2) == 0 {
            e.mem.set_u32(tree + 0x04, 0);
        }
        e.mem.set_u8(DISCRETE_LEAF_LOD_FLAG, c.word(1) as u8);
        vec![tree, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_get_geometry() {
    // No flags; each of the four parts; the 360-degree billboard with and without its bit.
    Diff::new(entry!(
        0x00b0_ab20,
        speedtreert_c::get_geometry(Ptr, u32, u32, u16, u16, u16)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 0x18])])
    .max_cases(8)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        e.register_double(ATAN2, |_, _| ret_f(0.25));
        e.register_double(ANGLE_MATH_FUNCTION, |_, _| ret_f(0.5));
        e.register_double(LEAF_GEOMETRY_SETUP, |e, a| logged(e, a, 0x88f0));
        e.register_double(LEAF_GEOMETRY_LEVEL, |e, a| logged(e, a, 0x8e40));
        e.mem.set_u8(DISCRETE_LEAF_LOD_FLAG, 0);
        let (tree, out) = branch_geometry_tree(e);
        let leaf = block(e, 0x40, &[]);
        e.mem.set_u32(tree + 0x08, leaf);
        e.mem.set_u8(tree + 0x6C, 1);
        vec![tree, out, c.word(0), 0, 0, 0]
    })
    .run()
    .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_b) ----

/// `CSpeedTreeRT`'s fields (the Xbox PDB offsets, unchanged on the PC).
const TREE_ENGINE: u32 = 0x00;
const TREE_BRANCH_GEOMETRY: u32 = 0x04;
const TREE_LEAF_GEOMETRY: u32 = 0x08;
const TREE_WIND_ENGINE: u32 = 0x10;
const TREE_INSTANCE_REF_COUNT: u32 = 0x30;
const TREE_INSTANCE_DATA: u32 = 0x34;
const TREE_COMPUTED: u32 = 0x45;
const TREE_FROND_GEOMETRY: u32 = 0x60;
const TREE_FROND_LEVELS: u32 = 0x64;
/// The engine's branch geometry (`+0x5C`).
const ENGINE_BRANCH_GEOMETRY: u32 = 0x5c;
/// The wind matrices' static: the count word and the array pointer (`011f8d84`).
const WIND_MATRIX_SPAN: u32 = 0x011f_8d84;
/// The block the wind-matrix allocate stand-in answers.
const WIND_ARRAY: u32 = LOG + 0x800;

/// A zeroed `CSpeedTreeRT` (0xA0 bytes) with `fields` as words.
fn speedtreert_tree(e: &mut Engine, fields: &[(u32, u32)]) -> u32 {
    let tree = e.mem.alloc(0xA0);
    for (offset, value) in fields {
        e.mem.set_u32(tree + offset, *value);
    }
    tree
}

/// A stand-in that does nothing and answers zero.
fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn answer_zero(_: &mut Engine, _: &[u32]) -> Ret {
    ret(0)
}

/// `operator new` for the wind matrix array: a fixed mapped block.
fn allocate_wind(_: &mut Engine, _: &[u32]) -> Ret {
    ret(WIND_ARRAY)
}

/// `GetLodLevel`'s answer for the sentinel level cases.
fn lod_answer(_: &mut Engine, _: &[u32]) -> Ret {
    ret_f(0.25)
}

/// `_ftol2`: the truncation the C runtime does, the integer indefinite outside the range.
fn ftol_double(_: &mut Engine, a: &[u32]) -> Ret {
    let value = dbl(a, 0);
    let whole = if value.is_nan() || value >= 2147483648.0 || value <= -2147483649.0 {
        i32::MIN
    } else {
        value as i32
    };
    ret(whole as u32)
}

/// What the tree functions' `SetError` path calls: `strlen` and the string assign.
fn set_error_callees(e: &mut Engine) {
    e.register(0x00ec_6130, answer_zero);
    e.register(0x0044_a7f0, quiet);
}

#[test]
fn speedtreert_store_engine_cc() {
    Diff::new(entry!(
        0x00b0_7490,
        speedtreert_b::store_engine_cc(Ptr, f32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        world(e);
        let engine = if c.word(0) != 0 {
            e.mem.alloc(0x100)
        } else {
            0
        };
        let tree = speedtreert_tree(e, &[(TREE_ENGINE, engine)]);
        vec![tree, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_store_engine_d0() {
    Diff::new(entry!(
        0x00b0_74c0,
        speedtreert_b::store_engine_d0(Ptr, f32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        world(e);
        let engine = if c.word(0) != 0 {
            e.mem.alloc(0x100)
        } else {
            0
        };
        let tree = speedtreert_tree(e, &[(TREE_ENGINE, engine)]);
        vec![tree, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_leaf_wind_method() {
    Diff::new(entry!(
        0x00b0_74f0,
        speedtreert_b::leaf_wind_method(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let wind = e.mem.alloc(0x20);
        e.mem.set_u32(wind + 0x10, c.word(0));
        vec![speedtreert_tree(e, &[(TREE_WIND_ENGINE, wind)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_leaf_wind_method() {
    Diff::new(entry!(
        0x00b0_7510,
        speedtreert_b::set_leaf_wind_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        set_error_callees(e);
        let wind = e.mem.alloc(0x20);
        let leaf = e.mem.alloc(0x20);
        let tree = speedtreert_tree(e, &[(TREE_WIND_ENGINE, wind), (TREE_LEAF_GEOMETRY, leaf)]);
        e.mem.set_u8(tree + TREE_COMPUTED, u8::from(c.word(0) != 0));
        vec![tree, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_branch_wind_method() {
    Diff::new(entry!(
        0x00b0_76c0,
        speedtreert_b::branch_wind_method(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let wind = e.mem.alloc(0x20);
        e.mem.set_u32(wind + 8, c.word(0));
        vec![speedtreert_tree(e, &[(TREE_WIND_ENGINE, wind)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_branch_wind_method() {
    Diff::new(entry!(
        0x00b0_76e0,
        speedtreert_b::set_branch_wind_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        set_error_callees(e);
        e.register(0x0040_1000, answer_zero);
        let wind = e.mem.alloc(0x20);
        let geometry = e.mem.alloc(0x20);
        e.mem.set_u32(wind + 8, 0);
        e.mem.set_u8(geometry + 0x12, 0x77);
        let tree = speedtreert_tree(
            e,
            &[(TREE_WIND_ENGINE, wind), (TREE_BRANCH_GEOMETRY, geometry)],
        );
        e.mem.set_u8(tree + TREE_COMPUTED, u8::from(c.word(0) != 0));
        vec![tree, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_frond_wind_method() {
    Diff::new(entry!(
        0x00b0_78e0,
        speedtreert_b::frond_wind_method(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let wind = e.mem.alloc(0x20);
        e.mem.set_u32(wind + 0xc, c.word(0));
        vec![speedtreert_tree(e, &[(TREE_WIND_ENGINE, wind)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_frond_wind_method() {
    Diff::new(entry!(
        0x00b0_7900,
        speedtreert_b::set_frond_wind_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        set_error_callees(e);
        e.register(0x0040_1000, answer_zero);
        let wind = e.mem.alloc(0x20);
        let geometry = e.mem.alloc(0x20);
        e.mem.set_u32(wind + 0xc, 0);
        e.mem.set_u8(geometry + 0x12, 0x77);
        let tree = speedtreert_tree(
            e,
            &[(TREE_WIND_ENGINE, wind), (TREE_FROND_GEOMETRY, geometry)],
        );
        e.mem.set_u8(tree + TREE_COMPUTED, u8::from(c.word(0) != 0));
        vec![tree, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_num_wind_matrices() {
    // 2 is the count the world starts with: it takes the unchanged path; 0, 1 and 3 allocate.
    Diff::new(entry!(
        0x00b0_7db0,
        speedtreert_b::set_num_wind_matrices(u16)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        e.register(0x00aa_3e40, allocate_wind);
        e.register(0x00aa_4060, quiet);
        e.register(0x00b3_ccb0, quiet);
        e.register(0x00b3_ccd0, quiet);
        let old = e.mem.alloc(0x100);
        e.mem.set_u16(WIND_MATRIX_SPAN, 2);
        e.mem.set_u32(WIND_MATRIX_SPAN + 4, old);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_resize_wind_matrices() {
    // The real matrix constructor and reset run on non-identity input. A null allocation
    // skips construction and the first reset then stops on its write for any nonzero count.
    Diff::new(entry!(
        0x00b0_7f20,
        speedtreert_b::resize_wind_matrices(Ptr, u16)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .expect_stops(|c| c.word(0) != c.word(1) && c.word(1) != 0 && c.word(2) == 0)
    .setup(|e, c| {
        world(e);
        let old_count = c.word(0);
        let old = if old_count == 0 {
            0
        } else {
            block(e, 0x80, &[TWO; 32])
        };
        let table = block(e, 8, &[old_count, old]);
        let allocates = c.word(2) != 0;
        e.register_double(0x00aa_3e40, move |e, a| {
            ret(if allocates {
                e.mem.alloc(a[1].max(4))
            } else {
                0
            })
        });
        e.register(0x00aa_4060, quiet);
        vec![table, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_local_matrices() {
    Diff::new(entry!(
        0x00b0_8050,
        speedtreert_b::set_local_matrices(Ptr, u32, u32)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 5]), Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        set_error_callees(e);
        e.register(0x00b3_7570, quiet);
        e.mem.set_u16(WIND_MATRIX_SPAN, 4);
        let wind = e.mem.alloc(0x20);
        let tree = speedtreert_tree(e, &[(TREE_WIND_ENGINE, wind)]);
        e.mem.set_u8(tree + TREE_COMPUTED, u8::from(c.word(0) != 0));
        vec![tree, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_discrete_leaf_flag() {
    Diff::new(entry!(
        0x00b0_84f0,
        speedtreert_b::set_discrete_leaf_flag(u32)
    ))
    .tree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011f_8b78, 0x5a);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_two_engine_floats() {
    Diff::new(entry!(
        0x00b0_8500,
        speedtreert_b::set_two_engine_floats(Ptr, f32, f32)
    ))
    .tree()
    .inputs(&[Input::F32, Input::F32Swept(0x3f80_0000)])
    .float_sweep(24)
    .setup(|e, c| {
        world(e);
        e.register(0x00b2_bdc0, quiet);
        let engine = e.mem.alloc(0x100);
        let tree = speedtreert_tree(e, &[(TREE_ENGINE, engine)]);
        vec![tree, c.f32(0).to_bits(), c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_discrete_frond_lod_level() {
    // The first word selects the sentinel level (the tree's own) or the given float; the third is
    // the frond level count.
    Diff::new(entry!(
        0x00b0_85a0,
        speedtreert_b::discrete_frond_lod_level(Ptr, f32) -> u16
    ))
    .tree()
    .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 2, 3, 0xffff])])
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        e.register(0x00b0_8440, lod_answer);
        e.register(0x00ec_62c0, ftol_double);
        let tree = speedtreert_tree(e, &[]);
        e.mem.set_u16(tree + TREE_FROND_LEVELS, c.word(2) as u16);
        let level = if c.word(0) != 0 {
            0xbf80_0000
        } else {
            c.f32(1).to_bits()
        };
        vec![tree, level]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_frond_lod_levels() {
    Diff::new(entry!(
        0x00b0_8730,
        speedtreert_b::frond_lod_levels(Ptr) -> u16
    ))
    .tree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let tree = speedtreert_tree(e, &[]);
        e.mem.set_u16(tree + TREE_FROND_LEVELS, c.word(0) as u16);
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_clear_branch_colors() {
    Diff::new(entry!(0x00b0_8750, speedtreert_b::clear_branch_colors(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x00ac_2f70, quiet);
            let geometry = if c.word(0) != 0 {
                e.mem.alloc(0x200)
            } else {
                0
            };
            vec![speedtreert_tree(e, &[(TREE_BRANCH_GEOMETRY, geometry)])]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_clear_branch_wind() {
    Diff::new(entry!(0x00b0_8780, speedtreert_b::clear_branch_wind(Ptr)))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0044_a0a0, quiet);
            e.register(0x00b0_e510, quiet);
            let geometry = if c.word(0) != 0 {
                e.mem.alloc(0x200)
            } else {
                0
            };
            if geometry != 0 {
                let vector = geometry + 0x178;
                e.mem.set_u32(vector, 0x1234);
                e.mem.set_u32(vector + 0x0c, 0);
                e.mem.set_u32(vector + 0x10, 0);
                e.mem.set_u32(vector + 0x14, 0);
            }
            vec![speedtreert_tree(e, &[(TREE_BRANCH_GEOMETRY, geometry)])]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_update_leaf_geometry() {
    Diff::new(entry!(
        0x00b0_88b0,
        speedtreert_b::update_leaf_geometry(Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register(0x00b2_8ed0, quiet);
        let geometry = if c.word(0) != 0 {
            e.mem.alloc(0x200)
        } else {
            0
        };
        vec![speedtreert_tree(e, &[(TREE_LEAF_GEOMETRY, geometry)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_delete_branch_geometry() {
    // Computed, branch geometry present, no instance data, the shared count, and the engine.
    Diff::new(entry!(
        0x00b0_88d0,
        speedtreert_b::delete_branch_geometry(Ptr)
    ))
    .tree()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00b2_e9c0, quiet);
        e.register(0x00aa_4060, quiet);
        let geometry = if c.word(1) != 0 {
            e.mem.alloc(0x200)
        } else {
            0
        };
        let instance = if c.word(2) != 0 { e.mem.alloc(0x20) } else { 0 };
        let count = e.mem.alloc(0x10);
        e.mem.set_u32(count, c.word(3));
        let engine = if c.word(4) != 0 {
            e.mem.alloc(0x100)
        } else {
            0
        };
        if engine != 0 {
            e.mem.set_u32(engine + ENGINE_BRANCH_GEOMETRY, 0x99);
        }
        let tree = speedtreert_tree(
            e,
            &[
                (TREE_ENGINE, engine),
                (TREE_BRANCH_GEOMETRY, geometry),
                (TREE_INSTANCE_DATA, instance),
                (TREE_INSTANCE_REF_COUNT, count),
            ],
        );
        e.mem.set_u8(tree + TREE_COMPUTED, u8::from(c.word(0) != 0));
        vec![tree]
    })
    .run()
    .assert_same();
}

// ---- SpeedTreeRT (speedtreert_a) ----
//
// The tree object is a CSpeedTreeRT (0xA0 bytes) with its engine, geometries, lighting, wind and
// instance parts linked; the functions read them by the PC offsets the translation uses. The
// try-block functions report errors through SetError (0x00b09270), now native in the family: the
// string calls inside it are stand-ins.

/// The log page word that makes the instance allocation fail.
const MAKE_NULL: u32 = LOG + 0xfd0;

/// A CSpeedTreeRT with every part the converted functions read linked.
fn speed_tree(e: &mut Engine) -> u32 {
    let tree = block(e, 0xa0, &[0; 0x28]);
    let engine = block(e, 0x200, &[0; 0x80]);
    let branch = block(e, 0x200, &[0; 0x80]);
    let leaf = block(e, 0x80, &[0; 0x20]);
    let lighting = block(e, 0xb0, &[0; 0x2c]);
    let wind = block(e, 0x44, &[0; 0x11]);
    let frond_engine = block(e, 0x80, &[0; 0x20]);
    let frond_geometry = block(e, 0x200, &[0; 0x80]);
    let instance_data = block(e, 0x14, &[0; 5]);
    let instance_count = block(e, 4, &[0]);
    let instance_list = block(e, 0x10, &[0; 4]);
    for (offset, value) in [
        (0x00, engine),
        (0x04, branch),
        (0x08, leaf),
        (0x0c, lighting),
        (0x10, wind),
        (0x30, instance_count),
        (0x34, instance_data),
        (0x38, instance_list),
        (0x5c, frond_engine),
        (0x60, frond_geometry),
    ] {
        e.mem.set_u32(tree + offset, value);
    }
    tree
}

/// The string calls SetError makes: a zero length and an assign that does nothing.
/// `memcpy(destination, source, count)`.
fn memcpy_double(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[1], a[2]);
    e.mem.write(a[0], &bytes);
    Ret::default()
}

/// `operator new` of the game's manager: a zeroed test block, or zero when [`MAKE_NULL`] is set.
fn allocate_double(e: &mut Engine, a: &[u32]) -> Ret {
    if e.mem.u32(MAKE_NULL) != 0 {
        return ret(0);
    }
    let block = e.mem.alloc(a[1]);
    for offset in (0..a[1]).step_by(4) {
        e.mem.set_u32(block + offset, 0);
    }
    ret(block)
}

#[test]
fn speedtreert_vector_times_matrix() {
    // The vector and the 4x4 matrix, the result fresh or over either operand.
    Diff::new(entry!(
        0x00b0_5000,
        speedtreert_a::vector_times_matrix_4x4(Ptr, Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Of(OUTS)], &[Input::F32; 19]]))
    .float_sweep(32)
    .setup(|e, c| {
        world(e);
        let this = block(e, 12, &floats(c, 1, 3));
        let matrix = block(e, 0x40, &floats(c, 4, 16));
        let out = out_for(e, c.word(0), this, matrix, 12);
        vec![this, out, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_destroy_embedded_tex_coords() {
    Diff::new(entry!(
        0x00b0_50d0,
        speedtreert_a::destroy_embedded_tex_coords(Ptr)
    ))
    .tree()
    .setup(|e, _| vec![block(e, 0x54, &[0x7777_7777; 0x15])])
    .run()
    .assert_same();
}

#[test]
fn speedtreert_construct_embedded_tex_coords() {
    // The 0x54-byte record over known words: the six leading words, the empty string member and
    // the eight floats from +0x34 are written.
    Diff::new(entry!(
        0x00b0_5130,
        speedtreert_a::construct_embedded_tex_coords(Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        e.register(0x0044_a730, |_, _| Ret::default());
        vec![block(e, 0x54, &[0x7777_7777; 0x15])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_make_instance() {
    // The allocation fails (null answered) or succeeds, building the instance from the source.
    Diff::new(entry!(
        0x00b0_5210,
        speedtreert_a::make_instance(Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let source = speed_tree(e);
        let source_engine = block(e, 0x20, &[0, 0x3f80_0000, 0x4000_0000, 0x4040_0000]);
        e.mem.set_u32(source, source_engine);
        e.mem.set_u32(MAKE_NULL, u32::from(c.word(0) == 0));
        e.register(0x00aa_3e40, allocate_double);
        e.register(0x00b0_ddc0, |_, _| Ret::default());
        e.register(0x00ec_44d0, memcpy_double);
        e.register(0x00b0_8440, |_, _| ret_f(0.5));
        vec![source]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_parse_bool() {
    // The index inside the four-byte vector (a zero and a set byte) or past its end (the checked
    // read reports, then reads the byte after it).
    Diff::new(entry!(0x00b0_6180, speedtreert_a::parse_bool(Ptr) -> bool))
        .tree()
        .inputs(&[Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x18, &[0; 6]);
            let storage = heap(e, 8, &[]);
            for i in 0..8u32 {
                e.mem.set_u8(storage + i, u8::from(i % 3 == 0));
            }
            e.mem.set_u32(this, c.word(0));
            e.mem.set_u32(this + 4 + 0x0c, storage);
            e.mem.set_u32(this + 4 + 0x10, storage + 4);
            e.mem.set_u32(this + 4 + 0x14, storage + 8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_set_size_outputs() {
    // The two output addresses handed to the engine.
    Diff::new(entry!(
        0x00b0_6260,
        speedtreert_a::set_size_outputs(Ptr, u32, u32)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let tree = speed_tree(e);
        let size = block(e, 4, &[0]);
        let variance = block(e, 4, &[0]);
        e.register(0x00b2_bcf0, |e, a| {
            e.mem.set_u32(a[1], 0x3f80_0000);
            e.mem.set_u32(a[2], 0x4000_0000);
            Ret::default()
        });
        vec![tree, size, variance]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_tree_size() {
    // A size above zero, zero, negative or NaN, with the transient data intact or not.
    Diff::new(entry!(
        0x00b0_6280,
        speedtreert_a::set_tree_size(Ptr, f32, f32)
    ))
    .tree()
    .inputs(&[Input::F32, Input::F32Swept(0x3f00_0000), Input::Flag])
    .float_sweep(16)
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        e.mem
            .set_u8(e.mem.u32(tree) + 0x21, u8::from(c.word(2) == 1));
        e.register(0x00b2_bd20, |_, _| Ret::default());
        set_error_callees(e);
        vec![tree, bits(c, 0), bits(c, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_branch_wind_level() {
    // The engine's +0x48 word, with the transient data intact or not.
    Diff::new(entry!(
        0x00b0_6440,
        speedtreert_a::branch_wind_level(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        let engine = e.mem.u32(tree);
        e.mem.set_u8(engine + 0x21, u8::from(c.word(0) == 1));
        e.mem.set_u32(engine + 0x48, 0x1234_5678);
        set_error_callees(e);
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_branch_lighting_method() {
    // Methods 0, 1 and 2, before and after Compute.
    Diff::new(entry!(
        0x00b0_6660,
        speedtreert_a::set_branch_lighting_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        e.mem.set_u8(tree + 0x45, u8::from(c.word(1) == 1));
        set_error_callees(e);
        vec![tree, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_leaf_lighting_method() {
    Diff::new(entry!(
        0x00b0_6810,
        speedtreert_a::set_leaf_lighting_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        e.mem.set_u8(tree + 0x45, u8::from(c.word(1) == 1));
        set_error_callees(e);
        vec![tree, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_frond_lighting_method() {
    Diff::new(entry!(
        0x00b0_69c0,
        speedtreert_a::set_frond_lighting_method(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        e.mem.set_u8(tree + 0x45, u8::from(c.word(1) == 1));
        set_error_callees(e);
        vec![tree, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_get_camera() {
    // Both outputs, one null or both: the camera is copied, or SetError is told.
    Diff::new(entry!(0x00b0_6b70, speedtreert_a::get_camera(u32, u32)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            for i in 0..3u32 {
                e.mem.set_u32(0x011f_8e9c + 4 * i, 0x3f80_0000 + i);
                e.mem.set_u32(0x011f_8eac + 4 * i, 0x4000_0000 + i);
            }
            e.register(0x00ec_44d0, memcpy_double);
            set_error_callees(e);
            let position = if c.word(0) & 1 != 0 {
                block(e, 12, &[0; 3])
            } else {
                0
            };
            let direction = if c.word(0) & 2 != 0 {
                block(e, 12, &[0; 3])
            } else {
                0
            };
            vec![position, direction]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_set_time() {
    // The time stored, then the (empty) list of trees notified.
    Diff::new(entry!(0x00b0_7060, speedtreert_a::set_time(f32)))
        .tree()
        .inputs(&[Input::F32])
        .float_sweep(8)
        // The iterator locals are written 8 bytes at a time; the rest of the 0x18-byte frame is
        // not, so compare only what the doubles write.
        .stack_bytes(8)
        .setup(|e, c| {
            world(e);
            e.register(0x00b1_0430, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register(0x00b0_eca0, |_, _| ret(1));
            e.register(0x00fd_f05c, |_, _| Ret::default());
            e.register(0x00fd_f100, |_, _| Ret::default());
            vec![bits(c, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_set_rocking_leaves() {
    // The flag byte stored at the wind engine's +0x14.
    Diff::new(entry!(
        0x00b0_71c0,
        speedtreert_a::set_rocking_leaves(Ptr, u8)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, c| {
        world(e);
        vec![speed_tree(e), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_num_leaf_rocking_groups() {
    // A count of zero (stored as one), one and five, before and after Compute.
    Diff::new(entry!(
        0x00b0_71f0,
        speedtreert_a::set_num_leaf_rocking_groups(Ptr, u32)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        e.mem.set_u8(tree + 0x45, u8::from(c.word(1) == 1));
        set_error_callees(e);
        vec![tree, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_engine_float_9c() {
    // The float stored at +0x9C, with an engine and without.
    Diff::new(entry!(
        0x00b0_7390,
        speedtreert_a::set_engine_float_9c(Ptr, f32)
    ))
    .tree()
    .inputs(&[Input::F32, Input::Flag])
    .float_sweep(8)
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        if c.word(1) == 0 {
            e.mem.set_u32(tree, 0);
        }
        vec![tree, bits(c, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_engine_float_98() {
    // The float stored at +0x98, with an engine and without.
    Diff::new(entry!(
        0x00b0_73c0,
        speedtreert_a::set_engine_float_98(Ptr, f32)
    ))
    .tree()
    .inputs(&[Input::F32, Input::Flag])
    .float_sweep(8)
    .setup(|e, c| {
        world(e);
        let tree = speed_tree(e);
        if c.word(1) == 0 {
            e.mem.set_u32(tree, 0);
        }
        vec![tree, bits(c, 0)]
    })
    .run()
    .assert_same();
}

/// A tree for the trunk getters: the engine and its branch geometry present, or either null.
fn trunk_tree(e: &mut Engine, engine_null: bool, geometry_null: bool) -> u32 {
    let tree = speed_tree(e);
    let engine = e.mem.u32(tree);
    if engine_null {
        e.mem.set_u32(tree, 0);
    } else if geometry_null {
        e.mem.set_u32(engine + 0x5c, 0);
    } else {
        let geometry = block(e, 0x20, &[0; 8]);
        e.mem.set_u32(engine + 0x5c, geometry);
        e.mem.set_u32(geometry + 0x18, 0x3f80_0000);
        e.mem.set_u32(geometry + 0x1c, 0x4000_0000);
    }
    tree
}

#[test]
fn speedtreert_trunk_width() {
    // The geometry's +0x18 float, or zero without an engine or geometry.
    Diff::new(entry!(
        0x00b0_73f0,
        speedtreert_a::trunk_width(Ptr) -> f32
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| vec![trunk_tree(e, c.word(0) == 1, c.word(1) == 1)])
    .run()
    .assert_same();
}

#[test]
fn speedtreert_trunk_length() {
    // The geometry's +0x1C float, or zero without an engine or geometry.
    Diff::new(entry!(
        0x00b0_7440,
        speedtreert_a::trunk_length(Ptr) -> f32
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| vec![trunk_tree(e, c.word(0) == 1, c.word(1) == 1)])
    .run()
    .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_d) ----

/// `CSpeedTreeRT`'s fields these functions read.
const TREE_LEAF_FACTORS: u32 = 0x2c;
const TREE_SIZES: u32 = 0x40;
const TREE_EMBEDDED: u32 = 0x4c;
const TREE_SHADOW: u32 = 0x50;
const TREE_FROND_ENGINE: u32 = 0x5c;
const TREE_HORIZONTAL: u32 = 0x6d;

/// The callees these functions reach, as stand-ins: the memory manager's allocate, the leaf level
/// count, the vector erase, the element construct and insert, the projected shadow's compute, the
/// C runtime's `atan2` and `strlen`.
const SPEEDTREERT_ALLOCATE: u32 = 0x00aa_3e40;
const SPEEDTREERT_LEAF_LEVELS: u32 = 0x00b0_8710;
const SPEEDTREERT_VECTOR_ERASE: u32 = 0x00b0_e510;
const SPEEDTREERT_CONSTRUCT: u32 = 0x00b1_0990;
const SPEEDTREERT_INSERT: u32 = 0x00b0_e880;
const SPEEDTREERT_SHADOW: u32 = 0x00b3_ea10;

fn atan2_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(dbl(a, 0).atan2(dbl(a, 2)))
}

fn strlen_double(e: &mut Engine, a: &[u32]) -> Ret {
    let mut at = a[0];
    let mut length = 0u32;
    while e.mem.u8(at) != 0 {
        length += 1;
        at += 1;
    }
    ret(length)
}

/// The shared world plus the constants and stand-ins these functions reach.
fn speedtreert_world(e: &mut Engine) {
    world(e);
    // The centre factor [01016248], as a float.
    e.mem.set_u32(0x0101_6248, 0x3f00_0000);
    e.register(ATAN2, atan2_double);
    e.register(STRLEN, strlen_double);
    e.register_double(SPEEDTREERT_ALLOCATE, |e, a| ret(e.mem.alloc(a[1].max(4))));
}

/// A `std::string` at `at`: inline (reserve 0) when `heap_text` is 0, else a heap text pointer
/// with a reserve of 0x10.
fn put_string(e: &mut Engine, at: u32, heap_text: u32) {
    e.mem.set_u32(at + 4, heap_text);
    e.mem
        .set_u32(at + 0x18, if heap_text == 0 { 0 } else { 0x10 });
}

/// The `std::vector<SShape>` fields at `at` over `capacity` elements (none when the capacity is
/// zero), `count` of them used.
fn shape_vector(e: &mut Engine, at: u32, count: u32, capacity: u32) -> u32 {
    e.mem.set_u32(at, 0x1234_5678);
    if capacity == 0 {
        e.mem.set_u32(at + 0x0c, 0);
        e.mem.set_u32(at + 0x10, 0);
        e.mem.set_u32(at + 0x14, 0);
        return 0;
    }
    let storage = heap(e, 0x1c * capacity, &[]);
    e.mem.set_u32(at + 0x0c, storage);
    e.mem.set_u32(at + 0x10, storage + 0x1c * count);
    e.mem.set_u32(at + 0x14, storage + 0x1c * capacity);
    storage
}

/// A checked iterator at `position` of a vector whose end is `end`.
fn iterator_at(e: &mut Engine, position: u32, end: u32) -> u32 {
    let vector = block(e, 0x20, &[]);
    let proxy = block(e, 8, &[]);
    e.mem.set_u32(proxy, vector);
    e.mem.set_u32(vector + 0x10, end);
    let iterator = block(e, 8, &[]);
    e.mem.set_u32(iterator, proxy);
    e.mem.set_u32(iterator + 4, position);
    iterator
}

#[test]
fn speedtree_wind_weights_first_or_null() {
    // An empty vector, and one with three elements.
    Diff::new(entry!(0x00b0_b830, speedtreert_d::wind_weights(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            let count = c.word(0);
            let geometry = block(e, 0x180, &[]);
            let storage = heap(e, 16, &[1, 2, 3, 4]);
            let (first, last) = if count == 0 {
                (0, 0)
            } else {
                (storage, storage + 4 * count)
            };
            e.mem.set_u32(geometry + 0x160 + 0x0c, first);
            e.mem.set_u32(geometry + 0x160 + 0x10, last);
            e.mem.set_u32(geometry + 0x160 + 0x14, storage + 16);
            vec![geometry]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_azimuth() {
    // atan2 of a vector's y and x, scaled.
    Diff::new(entry!(0x00b0_c470, speedtreert_d::azimuth(Ptr) -> f32))
        .tree()
        .inputs(&inputs(&[&[Input::F32], &SWEPT[..2]]))
        .float_sweep(16)
        .setup(|e, c| {
            speedtreert_world(e);
            vec![block(e, 12, &floats(c, 0, 3))]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_billboard_vertices() {
    // The valid byte set or clear; two scales swept.
    Diff::new(entry!(
        0x00b0_c780,
        speedtreert_d::fill_billboard_vertices(Ptr, f32, f32) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Flag, Input::F32], &SWEPT[..2]]))
    .float_sweep(16)
    .setup(|e, c| {
        speedtreert_world(e);
        for i in 0..12u32 {
            e.mem.set_u32(0x011f_8d08 + 4 * i, float_word(i));
        }
        let billboard = block(e, 0x34, &[]);
        e.mem
            .set_u8(billboard + 0x30, if c.word(0) == 1 { 1 } else { 0 });
        vec![billboard, bits(c, 1), bits(c, 2)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_leaf_lod_size_factors() {
    // The table made for zero, one or four levels, or already there.
    Diff::new(entry!(
        0x00b0_cb10,
        speedtreert_d::leaf_lod_size_factors(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        speedtreert_world(e);
        let levels = c.word(0);
        e.register_double(SPEEDTREERT_LEAF_LEVELS, move |_, _| ret(levels));
        let tree = block(e, 0xa0, &[]);
        e.mem.set_u32(tree + 0x24, 0x3f40_0000);
        if c.word(1) == 1 {
            let table = heap(e, 16, &[0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444]);
            e.mem.set_u32(tree + TREE_LEAF_FACTORS, table);
        } else {
            e.mem.set_u32(tree + TREE_LEAF_FACTORS, 0);
        }
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_projected_shadow() {
    Diff::new(entry!(
        0x00b0_cd40,
        speedtreert_d::parse_projected_shadow(Ptr, Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let tree = speedtree_tree(e, &[(TREE_SHADOW, 0xdead_beef)]);
        let access = block(e, 8, &[]);
        let storage = if c.word(0) == 0 {
            0
        } else {
            block(e, 0x40, &[])
        };
        e.register_double(SPEEDTREERT_ALLOCATE, move |_, _| ret(storage));
        // A distinct return value makes a caller storing the raw block detectable.
        e.register_double(0x00b3_e6c0, |_, a| ret(a[0] + 4));
        e.register_double(0x00b3_e750, |e, a| {
            e.mem.set_u32(a[1], a[0]);
            ret(0)
        });
        vec![tree, access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_self_shadow_tex_coords() {
    // Branch, frond and shadow present or not, embedded coordinates or not.
    Diff::new(entry!(
        0x00b0_cdd0,
        speedtreert_d::compute_self_shadow_tex_coords(Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        speedtreert_world(e);
        e.register(SPEEDTREERT_SHADOW, |_, _| ret(0));
        let tree = block(e, 0xa0, &[]);
        let geometry = if c.word(0) == 1 {
            block(e, 0x10, &[])
        } else {
            0
        };
        e.mem.set_u32(tree + TREE_BRANCH_GEOMETRY, geometry);
        let geometry = if c.word(1) == 1 {
            block(e, 0x10, &[])
        } else {
            0
        };
        e.mem.set_u32(tree + TREE_FROND_GEOMETRY, geometry);
        let shadow = if c.word(2) == 1 {
            block(e, 0x40, &[])
        } else {
            0
        };
        e.mem.set_u32(tree + TREE_SHADOW, shadow);
        let embedded = if c.word(3) == 1 {
            block(e, 0x40, &[])
        } else {
            0
        };
        e.mem.set_u32(tree + TREE_EMBEDDED, embedded);
        let sizes = block(
            e,
            0x18,
            &[
                0x3f80_0000,
                0xc000_0000,
                0x4040_0000,
                0x4000_0000,
                0xbf80_0000,
                0x3f00_0000,
            ],
        );
        e.mem.set_u32(tree + TREE_SIZES, sizes);
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_vec3_add() {
    // The sum other + this into a fresh block or over an operand.
    Diff::new(entry!(0x00b0_cf90, speedtreert_d::vec3_add(Ptr, Ptr, Ptr) -> Ptr))
        .tree()
        .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT[..5]]))
        .float_sweep(24)
        .setup(|e, c| {
            world(e);
            let this = block(e, 12, &floats(c, 1, 3));
            let other = block(e, 12, &floats(c, 4, 3));
            let out = out_for(e, c.word(0), this, other, 12);
            vec![this, out, other]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_vec3_scale() {
    // this * scalar into a fresh block or over the vector.
    Diff::new(entry!(
        0x00b0_cff0,
        speedtreert_d::vec3_scale(Ptr, Ptr, f32) -> Ptr
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Of(OUTS), Input::F32], &SWEPT[..3]]))
    .float_sweep(24)
    .setup(|e, c| {
        world(e);
        let this = block(e, 12, &floats(c, 2, 3));
        let out = out_for(e, c.word(0), this, this, 12);
        vec![this, out, bits(c, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_texture_names() {
    // No leaf or frond textures, or some; shadow and embedded coordinates or not.
    Diff::new(entry!(0x00b0_d040, speedtreert_d::texture_names(Ptr, u32)))
        .tree()
        .inputs(&[
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Flag,
        ])
        .max_calls(100_000)
        .setup(|e, c| {
            speedtreert_world(e);
            let tree = block(e, 0xa0, &[]);
            let engine = block(e, 0x200, &[]);
            e.mem.set_u32(tree + TREE_ENGINE, engine);
            put_string(e, engine + 0x24, 0);
            let leaves = c.word(0);
            let leaf_storage = heap(e, 0x54 * leaves.max(1), &[]);
            let leaf_vector = engine + 0xa4;
            e.mem.set_u32(
                leaf_vector + 0x0c,
                if leaves == 0 { 0 } else { leaf_storage },
            );
            e.mem.set_u32(
                leaf_vector + 0x10,
                if leaves == 0 {
                    0
                } else {
                    leaf_storage + 0x54 * leaves
                },
            );
            e.mem.set_u32(
                leaf_vector + 0x14,
                if leaves == 0 {
                    0
                } else {
                    leaf_storage + 0x54 * leaves
                },
            );
            for i in 0..leaves {
                let entry = leaf_storage + 0x54 * i;
                let text = if i == 0 { 0 } else { heap(e, 8, &[]) };
                put_string(e, entry + 0x14, text);
            }
            let frond_engine = block(e, 0x80, &[]);
            e.mem.set_u32(tree + TREE_FROND_ENGINE, frond_engine);
            let fronds = c.word(1);
            let frond_storage = heap(e, 0x2c * fronds.max(1), &[]);
            let frond_vector = frond_engine + 0x50;
            e.mem.set_u32(
                frond_vector + 0x0c,
                if fronds == 0 { 0 } else { frond_storage },
            );
            e.mem.set_u32(
                frond_vector + 0x10,
                if fronds == 0 {
                    0
                } else {
                    frond_storage + 0x2c * fronds
                },
            );
            e.mem.set_u32(
                frond_vector + 0x14,
                if fronds == 0 {
                    0
                } else {
                    frond_storage + 0x2c * fronds
                },
            );
            for i in 0..fronds {
                let entry = frond_storage + 0x2c * i;
                let text = if i == 0 { 0 } else { heap(e, 8, &[]) };
                put_string(e, entry, text);
            }
            if c.word(2) == 1 {
                let shadow = block(e, 0x40, &[]);
                e.mem.set_u32(tree + TREE_SHADOW, shadow);
                put_string(e, shadow + 0x24, 0);
            } else {
                e.mem.set_u32(tree + TREE_SHADOW, 0);
            }
            if c.word(3) == 1 {
                let embedded = block(e, 0x40, &[]);
                e.mem.set_u32(tree + TREE_EMBEDDED, embedded);
                put_string(e, embedded + 0x18, 0);
            } else {
                e.mem.set_u32(tree + TREE_EMBEDDED, 0);
            }
            let out = block(e, 0x1c, &[0; 7]);
            vec![tree, out]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_frond_texture_name() {
    // Each entry of the vector, inline or on the heap.
    Diff::new(entry!(
        0x00b0_d490,
        speedtreert_d::frond_texture_name(Ptr, u32) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let frond = block(e, 0x80, &[]);
        let storage = heap(e, 0x2c * 3, &[]);
        e.mem.set_u32(frond + 0x50 + 0x0c, storage);
        e.mem.set_u32(frond + 0x50 + 0x10, storage + 0x2c * 3);
        e.mem.set_u32(frond + 0x50 + 0x14, storage + 0x2c * 3);
        for i in 0..3u32 {
            let text = if i == 1 { heap(e, 8, &[]) } else { 0 };
            put_string(e, storage + 0x2c * i, text);
        }
        vec![frond, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_horizontal_billboard_corners() {
    // No horizontal billboard, or one with swept tree sizes.
    Diff::new(entry!(
        0x00b0_d5f0,
        speedtreert_d::horizontal_billboard_corners(Ptr)
    ))
    .tree()
    .inputs(&inputs(&[&[Input::Flag], &SWEPT[..6]]))
    .float_sweep(16)
    .setup(|e, c| {
        world(e);
        let tree = block(e, 0xa0, &[]);
        e.mem
            .set_u8(tree + TREE_HORIZONTAL, if c.word(0) == 1 { 1 } else { 0 });
        let sizes = block(e, 0x18, &floats(c, 1, 6));
        e.mem.set_u32(tree + TREE_SIZES, sizes);
        vec![tree]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_user_data() {
    Diff::new(entry!(
        0x00b0_d500,
        speedtreert_d::parse_user_data(Ptr, Ptr)
    ))
    .tree()
    .family(&forms::FORMS)
    .ignore_calls(&STRING_IN_PLACE)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        speedtreert_world(e);
        let tags: &[u32] = match c.word(0) {
            0 => &[17, 19001],
            1 => &[19002, 19001],
            _ => &[19002, 42, 19002, 19001],
        };
        let bytes = 4 * tags.len() as u32;
        let storage = block(e, bytes, tags);
        let access = block(
            e,
            0x1c,
            &[0, 0, 0, 0, storage, storage + bytes, storage + bytes],
        );
        e.mem.set_u32(HEAP_STRING, c.word(1));
        vec![speedtreert_tree(e, &[(0x68, 0x1234)]), access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_copy_string() {
    // The empty string, and strings of 3 and 20 characters.
    Diff::new(entry!(0x00b0_d7c0, speedtreert_d::copy_string(u32) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 3, 20])])
        .setup(|e, c| {
            speedtreert_world(e);
            let length = c.word(0);
            let text = heap(e, length + 4, &[]);
            for i in 0..length {
                e.mem.set_u8(text + i, b'a' + (i % 26) as u8);
            }
            e.mem.set_u8(text + length, 0);
            vec![text]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_clear_vector() {
    // An empty vector or one with two elements.
    Diff::new(entry!(0x00b0_dc10, speedtreert_d::clear_vector(Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            let vector = block(e, 0x20, &[]);
            let count = c.word(0);
            let proxy = block(e, 8, &[]);
            e.mem.set_u32(vector, proxy);
            let storage = heap(e, 0x1c * count.max(1), &[]);
            e.mem.set_u32(vector + 0x0c, storage);
            e.mem.set_u32(vector + 0x10, storage + 0x1c * count);
            e.mem.set_u32(vector + 0x14, storage + 0x1c * count);
            e.register(SPEEDTREERT_VECTOR_ERASE, |e, a| logged(e, a, 0xe510));
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_construct_shape_vector() {
    Diff::new(entry!(
        0x00b0_dfb0,
        speedtreert_d::construct_shape_vector(Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let proxy = if c.word(0) == 0 {
            0
        } else {
            block(e, 8, &[0x1111_1111, 0x2222_2222])
        };
        e.register_double(PROXY_ALLOCATE, move |_, _| ret(proxy));
        // Seed all vector fields so the real zero-count initializer's writes are observable.
        vec![block(e, 0x18, &[0xdead_beef; 6])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_push_shape() {
    // With room (two extra slots) or none, from an empty vector too.
    Diff::new(entry!(0x00b0_e090, speedtreert_d::push_shape(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 2])])
        .max_calls(100_000)
        .setup(|e, c| {
            world(e);
            let vector = block(e, 0x20, &[]);
            let count = c.word(0);
            shape_vector(e, vector, count, count + c.word(1));
            e.register(SPEEDTREERT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], 0xaaaa_aaaa);
                ret(0)
            });
            e.register(SPEEDTREERT_INSERT, |e, a| logged(e, a, 0xe880));
            let value = block(e, 0x1c, &[7, 8, 9, 10, 11, 12, 13]);
            vec![vector, value]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_shape_iterator_next() {
    // Inside the vector, and at its end (the invalid-parameter path).
    Diff::new(entry!(
        0x00b0_eb30,
        speedtreert_d::shape_iterator_next(Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 0x1c, 0x38])])
    .setup(|e, c| {
        world(e);
        vec![iterator_at(e, c.word(0), 0x38)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_shape_iterator_deref() {
    // Inside the vector, and at its end (the invalid-parameter path).
    Diff::new(entry!(
        0x00b0_ebb0,
        speedtreert_d::shape_iterator_deref(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 0x1c, 0x38])])
    .setup(|e, c| {
        world(e);
        vec![iterator_at(e, c.word(0), 0x38)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_word_iterator_next() {
    // Inside the vector, and at its end (the invalid-parameter path).
    Diff::new(entry!(
        0x00b0_ec20,
        speedtreert_d::word_iterator_next(Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 4, 8])])
    .setup(|e, c| {
        world(e);
        vec![iterator_at(e, c.word(0), 8)]
    })
    .run()
    .assert_same();
}

// ---- SpeedTreeRT's transient data and SetError (speedtreert_g) ----

#[test]
fn speedtreert_free_transient_data() {
    // A projected shadow or not; branch and frond geometry or not.
    Diff::new(entry!(0x00b0_87d0, speedtreert_g::free_transient_data(Ptr)))
        .tree()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(STRING_TIDY, quiet);
            e.register(DEALLOCATE, quiet);
            e.register(0x0044_a0a0, quiet);
            let shadow = if c.word(0) == 1 {
                let shadow = block(e, 0x40, &[]);
                e.mem.set_u32(shadow + 0x24, 0xfeed_face);
                shadow
            } else {
                0
            };
            let branch = if c.word(1) == 1 {
                block(e, 0x200, &[])
            } else {
                0
            };
            let frond = if c.word(2) == 1 {
                block(e, 0x200, &[])
            } else {
                0
            };
            vec![speedtreert_tree(
                e,
                &[
                    (TREE_SHADOW, shadow),
                    (TREE_BRANCH_GEOMETRY, branch),
                    (TREE_FROND_GEOMETRY, frond),
                ],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtreert_set_error() {
    // The empty message, and messages of 3 and 20 characters.
    Diff::new(entry!(0x00b0_9270, speedtreert_g::set_error(u32)))
        .tree()
        .inputs(&[Input::Of(&[0, 3, 20])])
        .setup(|e, c| {
            world(e);
            e.register(STRLEN, strlen_double);
            e.register(STRING_ASSIGN_TEXT, quiet);
            let length = c.word(0);
            let message = heap(e, length + 4, &[]);
            for i in 0..length {
                e.mem.set_u8(message + i, b'a' + (i % 26) as u8);
            }
            e.mem.set_u8(message + length, 0);
            vec![message]
        })
        .run()
        .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_e) ----

#[test]
fn speedtree_parse_error_deleting_destruct() {
    // The delete flag's bit clear and set, with other bits around it.
    Diff::new(entry!(
        0x00b0_9730,
        speedtreert_e::parse_error_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        e.register_double(STRING_TIDY, |e, a| logged(e, a, 0xa730));
        e.register_double(EXCEPTION_DESTRUCT, |e, a| logged(e, a, 0x79a1));
        e.register_double(DEALLOCATE, |e, a| logged(e, a, 0x4060));
        vec![
            block(
                e,
                0x20,
                &[0x1111_2222, 0, 0, 0x3333_4444, 0, 0, 0x5555_6666],
            ),
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_transform_collision_shapes() {
    // An empty shape vector, then one of each shape type (0, 1, 2 and an unknown one), each
    // moved through the matrix and scaled by its diagonal.
    Diff::new(entry!(
        0x00b0_4db0,
        speedtreert_e::transform_collision_shapes(Ptr, Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        e.register_double(0x00b1_0430, |e, a| {
            let proxy = e.mem.u32(a[2]);
            e.mem.set_u32(a[0], proxy);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register_double(0x00b0_eca0, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 4) == e.mem.u32(a[1] + 4)))
        });
        let at = block(e, 0x20, &[]);
        if c.word(0) == 0 {
            vector(e, at, 0x1c, &[], 0);
        } else {
            let word = |value: f32| value.to_bits();
            let shapes: [[u32; 7]; 4] = [
                [
                    0,
                    word(1.0),
                    word(2.0),
                    word(3.0),
                    word(1.5),
                    word(2.5),
                    word(3.5),
                ],
                [
                    1,
                    word(-1.0),
                    word(0.5),
                    word(4.0),
                    word(2.0),
                    word(-2.0),
                    word(0.25),
                ],
                [
                    2,
                    word(0.25),
                    word(8.0),
                    word(-3.0),
                    word(4.0),
                    word(5.0),
                    word(-6.0),
                ],
                [
                    7,
                    word(9.0),
                    word(10.0),
                    word(11.0),
                    word(12.0),
                    word(13.0),
                    word(14.0),
                ],
            ];
            let refs: Vec<&[u32]> = shapes.iter().map(|shape| shape.as_slice()).collect();
            vector(e, at, 0x1c, &refs, 4);
        }
        let mut m = [0u32; 16];
        for (i, word) in m.iter_mut().enumerate() {
            *word = ((i as f32) * 0.5 - 1.0).to_bits();
        }
        m[0] = 1.25f32.to_bits();
        m[5] = 2.5f32.to_bits();
        m[10] = (-1.5f32).to_bits();
        let matrix = block(e, 0x40, &m);
        vec![at, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_wind_strength() {
    // A strength below zero (the error path) and one at or above it; the second and third values
    // as given or the sentinel; the wind methods 1 or not; rocking leaves; geometries or none.
    Diff::new(entry!(
        0x00b0_7b00,
        speedtreert_e::set_wind_strength(Ptr, f32, f32, f32) -> f32
    ))
    .tree()
    .inputs(&[Input::F32, Input::Of(&[0, 1, 2, 4, 8, 16, 0x1c, 0x1f])])
    .float_sweep(8)
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        e.register_double(0x00b3_7470, |_, _| ret_f(f64::from(1.5f32)));
        e.register_double(0x00b2_7820, quiet);
        let scenario = c.word(1);
        let wind = block(e, 0x20, &[]);
        e.mem.set_u32(wind, 2.0f32.to_bits());
        e.mem.set_u32(wind + 4, 3.0f32.to_bits());
        if scenario & 4 != 0 {
            e.mem.set_u32(wind + 8, 1);
            e.mem.set_u32(wind + 0xc, 1);
            e.mem.set_u32(wind + 0x10, 1);
        }
        e.mem.set_u8(wind + 0x14, u8::from(scenario & 8 != 0));
        let geometry = |e: &mut Engine| {
            let g = block(e, 0x20, &[]);
            e.mem.set_u8(g + 0x12, 1);
            g
        };
        let (branch, frond, leaf) = if scenario & 16 != 0 {
            (0, 0, 0)
        } else {
            (geometry(e), geometry(e), geometry(e))
        };
        let tree = speedtree_tree(
            e,
            &[(0x04, branch), (0x08, leaf), (0x10, wind), (0x60, frond)],
        );
        let sentinel = (-1.0f32).to_bits();
        let second = if scenario & 1 != 0 {
            sentinel
        } else {
            0.5f32.to_bits()
        };
        let third = if scenario & 2 != 0 {
            sentinel
        } else {
            4.0f32.to_bits()
        };
        vec![tree, bits(c, 0), second, third]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_set_camera() {
    // Both outputs (one or both null), and new values equal to the stored camera or differing in
    // one part; the maths gets a finite and a NaN direction component.
    Diff::new(entry!(0x00b0_6c10, speedtreert_e::set_camera(u32, u32)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            error_doubles(e);
            e.map(0x0102_3000, 0x1000);
            e.mem.set_u32(0x011a_d11c, 0.25f32.to_bits());
            e.mem.set_u32(0x011a_d120, 1.5f32.to_bits());
            e.mem.set_u32(0x0102_3cd8, 2.0f32.to_bits());
            e.mem.set_u32(0x010a_4d88, 0.75f32.to_bits());
            e.register_double(0x00b2_7080, quiet);
            e.register_double(0x00ec_9610, |_, _| ret_f(0.6));
            e.register_double(0x00fd_f05c, quiet);
            e.register_double(0x00fd_f100, quiet);
            e.register_double(0x00b1_0430, |e, a| {
                let proxy = e.mem.u32(a[2]);
                e.mem.set_u32(a[0], proxy);
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register_double(0x00b0_eca0, |e, a| {
                ret(u32::from(e.mem.u32(a[0] + 4) == e.mem.u32(a[1] + 4)))
            });
            let stored_position = [1.0f32, 2.0, 3.0];
            let stored_direction = [0.5f32, 0.25, 0.125];
            for i in 0..3u32 {
                e.mem
                    .set_u32(0x011f_8e9c + 4 * i, stored_position[i as usize].to_bits());
                e.mem
                    .set_u32(0x011f_8eac + 4 * i, stored_direction[i as usize].to_bits());
            }
            let mut position = stored_position;
            let mut direction = stored_direction;
            let differ = c.word(1);
            if differ & 1 != 0 {
                position[0] += 0.5;
            }
            if differ & 2 != 0 {
                direction[0] += 0.5;
            }
            if differ == 4 {
                direction[2] = f32::NAN;
            }
            let position_out = if c.word(0) & 1 != 0 {
                block(e, 12, &position.map(f32::to_bits))
            } else {
                0
            };
            let direction_out = if c.word(0) & 2 != 0 {
                block(e, 12, &direction.map(f32::to_bits))
            } else {
                0
            };
            vec![position_out, direction_out]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_get_frond_geometry() {
    // No frond geometry (SetError); then a frond geometry, with the discrete flag off and on.
    Diff::new(entry!(
        0x00b0_b920,
        speedtreert_e::get_frond_geometry(Ptr, u32, i16)
    ))
    .tree()
    .translation_calls_plainly(&[0x00b0_85a0])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Flag])
    .max_cases(12)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        e.map(0x0102_3000, 0x1000);
        e.mem.set_u32(0x0102_3cd8, 255.0f32.to_bits());
        e.mem.set_u32(0x0101_1590, 0x3f00_0000);
        let (tree, _) = branch_geometry_tree(e);
        let geometry = e.mem.u32(tree + 0x04);
        e.mem.set_u32(tree + 0x60, geometry);
        if c.word(2) == 0 {
            e.mem.set_u32(tree + 0x60, 0);
        }
        e.mem.set_u8(DISCRETE_LEAF_LOD_FLAG, c.word(1) as u8);
        let out = block(e, 0x80, &[]);
        vec![tree, out, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_h) ----

#[test]
fn speedtreert_instance_constructor() {
    // The instance block's allocation fails or succeeds; the copied floats include a signalling
    // NaN (quieted through the x87).
    Diff::new(entry!(
        0x00b0_36d0,
        speedtreert_h::instance_constructor(Ptr, Ptr) -> Ptr
    ))
    .tree()
    .local_at(0x00b0_ddc0, 1, 4)
    .inputs(&[Input::Flag])
    // A failed allocation leaves a null instance-data pointer, which the constructor stores
    // through: both sides stop on the unmapped write.
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, c| {
        world(e);
        e.register_double(0x00aa_3e40, allocate_double);
        e.register_double(0x00ec_44d0, memcpy_double);
        e.register_double(0x00b0_ddc0, quiet);
        e.register_double(0x00b0_8440, |_, _| ret_f(0.5));
        e.mem.set_u32(MAKE_NULL, u32::from(c.word(0) == 0));
        let engine = block(e, 0x20, &[0, ONE, TWO, 0x4040_0000]);
        let count = block(e, 4, &[7]);
        let list = block(e, 0x10, &[0; 4]);
        let source = block(e, 0xa0, &[0; 40]);
        for i in 0..40u32 {
            e.mem.set_u32(source + 4 * i, 0x1000_0000 + i);
        }
        e.mem.set_u32(source, engine);
        e.mem.set_u32(source + 0x1c, 0x7f80_0001);
        e.mem.set_u32(source + 0x30, count);
        e.mem.set_u32(source + 0x38, list);
        e.mem.set_u8(source + 0x44, 0x5a);
        e.mem.set_u8(source + 0x45, 0xa5);
        e.mem.set_u16(source + 0x54, 0x1234);
        e.mem.set_u16(source + 0x64, 0x5678);
        e.mem.set_u8(source + 0x6c, 0x11);
        e.mem.set_u8(source + 0x6d, 0x22);
        let this = block(e, 0xa0, &[0xdead_beef; 40]);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_leaf_geometry() {
    // The level given (the early return), or -1 by the leaf lod method: 1 with both blended
    // levels in range, with the second out, and with neither (no levels, the discrete flag
    // making one); 3; and the discrete level below the level count or past it. No levels also
    // makes the first loop run zero times.
    Diff::new(entry!(
        0x00b0_bc00,
        speedtreert_h::leaf_geometry(Ptr, u32, i16)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_cases(9)
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        let (levels, level, method, flag, discrete, radius) = match c.word(0) {
            0 => (2u32, 0u32, 0u32, 0u32, 0u32, ONE),
            1 => (2, 0xffff_ffff, 1, 0, 0, ONE),
            2 => (2, 0xffff_ffff, 1, 0, 0, MINUS_ONE),
            3 => (2, 0xffff_ffff, 1, 1, 0, ONE),
            4 => (2, 0xffff_ffff, 3, 0, 0, ONE),
            5 => (2, 0xffff_ffff, 0, 0, 0, ONE),
            6 => (2, 0xffff_ffff, 0, 0, 5, ONE),
            7 => (0, 0xffff_ffff, 0, 0, 0, ONE),
            _ => (0, 0xffff_ffff, 1, 1, 0, ONE),
        };
        e.register_double(0x00b0_8710, move |_, _| ret(levels));
        e.register_double(0x00b0_8440, |_, _| ret_f(0.5));
        e.register_double(0x00b2_88f0, |e, a| logged(e, a, 0x88f0));
        e.register_double(0x00b2_8e40, |e, a| logged(e, a, 0x8e40));
        e.register_double(0x00b0_8610, move |_, _| ret(discrete));
        e.register_double(ATAN2, |_, _| ret_f(0.25));
        e.register_double(ANGLE_MATH_FUNCTION, |_, _| ret_f(0.5));
        // The transition values run for real (the translation calls them plainly): their own
        // constants.
        e.map(0x0102_3000, 0x1000);
        e.mem.set_u64(0x0101_1590, 0.5f64.to_bits());
        e.mem.set_u32(0x0102_3cd8, 255.0f32.to_bits());
        for (i, value) in [0x3f80_0000u32, 0xbf80_0000, 0x4000_0000]
            .into_iter()
            .enumerate()
        {
            let offset = 4 * u32::try_from(i).unwrap();
            e.mem.set_u32(0x011f_8eac + offset, value);
        }
        e.mem.set_u8(DISCRETE_LEAF_LOD_FLAG, u8::from(flag != 0));
        let leaf = block(e, 0x40, &[]);
        let tree = block(e, 0xa0, &[0; 40]);
        e.mem.set_u32(tree + 0x08, leaf);
        e.mem.set_u32(tree + 0x18, method);
        e.mem.set_u32(tree + 0x1c, radius);
        e.mem.set_u32(tree + 0x20, 0x3f00_0000);
        e.mem.set_u32(tree + 0x24, 0x3e80_0000);
        e.mem.set_u32(tree + 0x28, 0x3f40_0000);
        e.mem.set_u8(tree + 0x44, 0x80);
        let out = block(e, 0xc0, &[0x5555_5555; 0x30]);
        vec![tree, out, level]
    })
    .run()
    .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_f) ----

/// `CSpeedTreeRT`'s fields this group reads beside the ones above.
const TREE_BILLBOARD: u32 = 0x14;
const TREE_360_COUNT: u32 = 0x54;
/// The static camera direction the leaf and billboard code reads.
const CAMERA_DIRECTION: u32 = 0x011f_8eac;

/// The callees this group reaches: the current level of detail, the discrete leaf level and the
/// leaf geometry's per-level function.
const SPEEDTREERT_LOD_LEVEL: u32 = 0x00b0_8440;
const SPEEDTREERT_DISCRETE_LEAF_LEVEL: u32 = 0x00b0_8610;

#[test]
fn speedtree_wind_matrix_indices_first_or_null() {
    // An empty byte vector, and one with three elements.
    Diff::new(entry!(
        0x00b0_b8b0,
        speedtreert_f::wind_matrix_indices(Ptr) -> u32
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let geometry = block(e, 0x180, &[]);
        let storage = heap(e, 16, &[1, 2, 3, 4]);
        let (first, last) = if count == 0 {
            (0, 0)
        } else {
            (storage, storage + count)
        };
        e.mem.set_u32(geometry + 0x178 + 0x0c, first);
        e.mem.set_u32(geometry + 0x178 + 0x10, last);
        e.mem.set_u32(geometry + 0x178 + 0x14, storage + 16);
        vec![geometry]
    })
    .run()
    .assert_same();
}

/// The shared world for this group's record tests: the constants the transitions read, and a tree
/// with the given discrete flag, leaf level count, level of detail, embedded coordinates and
/// horizontal billboard.
fn speedtreert_f_world(
    e: &mut Engine,
    discrete: bool,
    levels: u32,
    lod: f32,
    embedded: bool,
    horizontal: bool,
) -> u32 {
    world(e);
    e.map(0x0102_3000, 0x1000);
    e.map(0x0103_c000, 0x1000);
    e.mem.set_u32(0x0102_3cd8, 255.0f32.to_bits());
    e.mem.set_u32(0x0101_1590, 0x3f00_0000);
    e.mem.set_u32(0x011a_d124, 0x3f80_0000);
    e.register_double(SPEEDTREERT_LEAF_LEVELS, move |_, _| ret(levels));
    e.register_double(SPEEDTREERT_LOD_LEVEL, move |_, _| ret_f(f64::from(lod)));
    e.mem.set_u8(DISCRETE_LEAF_LOD_FLAG, u8::from(discrete));
    let sizes = block(
        e,
        0x18,
        &[
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
        ],
    );
    let billboard = block(e, 0x34, &[]);
    let embedded = if embedded {
        let embedded = block(e, 0x40, &[]);
        e.mem.set_u32(embedded + 8, 3);
        e.mem.set_u32(embedded + 0x0c, 0x0102_0000);
        embedded
    } else {
        0
    };
    let tree = speedtree_tree(
        e,
        &[
            (TREE_BILLBOARD, billboard),
            (0x1c, 0x3f80_0000),
            (0x20, 0x3f00_0000),
            (0x28, 0x3e80_0000),
            (TREE_SIZES, sizes),
            (TREE_EMBEDDED, embedded),
            (0x44, 0x40),
        ],
    );
    e.mem.set_u8(tree + TREE_HORIZONTAL, u8::from(horizontal));
    tree
}

#[test]
fn speedtree_get_transition_values() {
    // Every branch of the blend: the two-level path (with the caps at one), the single level
    // beyond the radius, and the ends of the range.
    Diff::new(entry!(
        0x00b0_c8d0,
        speedtreert_f::get_transition_values(f32, u32, f32, f32, f32, f32, u32, u32, u32, u32)
    ))
    .tree()
    .inputs(&inputs(&[
        &[Input::F32],
        &[Input::Of(&[0, 1, 2, 3, 4])],
        &SWEPT[..1],
        &SWEPT[1..2],
        &SWEPT[2..3],
        &SWEPT[3..4],
    ]))
    .float_sweep(16)
    .setup(|e, c| {
        world(e);
        e.map(0x0102_3000, 0x1000);
        e.mem.set_u32(0x0102_3cd8, 255.0f32.to_bits());
        e.mem.set_u32(0x0101_1590, 0x3f00_0000);
        let first_value = block(e, 4, &[0x1111_1111]);
        let second_value = block(e, 4, &[0x2222_2222]);
        let first_level = block(e, 4, &[0x3333_3333]);
        let second_level = block(e, 4, &[0x4444_4444]);
        vec![
            bits(c, 0),
            c.word(1),
            bits(c, 2),
            bits(c, 3),
            bits(c, 4),
            bits(c, 5),
            first_value,
            second_value,
            first_level,
            second_level,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_billboard_geometry() {
    // The discrete flag off (the valid bytes cleared); on with a level matching the top one, the
    // second one, neither, and the horizontal billboard with and without embedded coordinates.
    Diff::new(entry!(
        0x00b0_c4f0,
        speedtreert_f::billboard_geometry(Ptr, u32)
    ))
    .tree()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 3, 5, 0xffff]),
        Input::Of(&[
            0x0000_0000,
            0x3e80_0000,
            0x3f00_0000,
            0x3f66_6666,
            0x3f80_0000,
        ]),
    ])
    .max_calls(100_000)
    .setup(|e, c| {
        let tree = speedtreert_f_world(
            e,
            c.word(0) == 1,
            c.word(3),
            f32::from_bits(c.word(4)),
            c.word(2) == 1,
            c.word(1) == 1,
        );
        let out = block(e, 0x140, &[0xcccc_cccc; 0x50]);
        vec![tree, out]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_billboard_geometry_360() {
    // The plain part invalid (early return), no 360-degree billboards (early return), a negative
    // azimuth (wrapped), the nearer-image bit set or clear, and embedded coordinates or not.
    Diff::new(entry!(
        0x00b0_c050,
        speedtreert_f::billboard_geometry_360(Ptr, u32, u32)
    ))
    .tree()
    .inputs(&[
        Input::Of(&[0, 0x20]),
        Input::Of(&[3, 5, 0xffff]),
        Input::Of(&[0x0000_0000, 0x3e80_0000, 0x3f00_0000, 0x3f66_6666]),
        Input::Of(&[0, 4]),
        Input::Flag,
        Input::Of(&[0xbf00_0000, 0x3f00_0000]),
    ])
    .max_calls(100_000)
    .setup(|e, c| {
        let tree = speedtreert_f_world(e, true, c.word(1), f32::from_bits(c.word(2)), true, false);
        e.mem.set_u16(tree + TREE_360_COUNT, c.word(3) as u16);
        words(e, CAMERA_DIRECTION, &[0x3f80_0000, 0x3f80_0000, 0]);
        let angle = f32::from_bits(c.word(5));
        e.register_double(ATAN2, move |_, _| ret_f(f64::from(angle)));
        let out = block(e, 0x140, &[0xcccc_cccc; 0x50]);
        vec![tree, out, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_leaf_geometry_for_lod() {
    // The leaf lod method 1, 3 and the discrete one; the discrete flag off and on; a level below
    // zero (the early return); and leaf levels of none, one, two, four and 0xffff.
    Diff::new(entry!(
        0x00b0_ad00,
        speedtreert_f::leaf_geometry_for_lod(Ptr, u32, f32)
    ))
    .tree()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 4, 0xffff]),
        Input::F32,
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1]),
    ])
    .max_calls(100_000)
    .setup(|e, c| {
        let tree = speedtreert_f_world(e, c.word(0) == 1, c.word(1), c.f32(2), false, false);
        let discrete = c.word(4);
        e.register_double(SPEEDTREERT_DISCRETE_LEAF_LEVEL, move |_, _| ret(discrete));
        e.register_double(LEAF_GEOMETRY_LEVEL, |e, a| logged(e, a, 0x8e40));
        e.register_double(ATAN2, |_, _| ret_f(0.25));
        e.register_double(ANGLE_MATH_FUNCTION, |_, _| ret_f(0.5));
        words(e, CAMERA_DIRECTION, &[0x3f80_0000, 0x3f80_0000, 0]);
        let leaf = block(e, 0x40, &[]);
        e.mem.set_u32(tree + 0x08, leaf);
        e.mem.set_u32(tree + 0x18, c.word(3));
        let out = block(e, 0x140, &[0xcccc_cccc; 0x50]);
        vec![tree, out, bits(c, 2)]
    })
    .run()
    .assert_same();
}

// ---- The frond engine's getters and vector clears (frond_a) ----

#[test]
fn speedtree_frond_level() {
    // Every word value, all bits kept.
    Diff::new(entry!(0x00b1_8300, frond_a::level(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x84, &[]);
            e.mem.set_u32(this + 0x48, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_frond_enabled() {
    // The flag byte clear, set, and every bit set.
    Diff::new(entry!(0x00b1_8320, frond_a::enabled(Ptr) -> u8))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x84, &[]);
            e.mem.set_u8(this + 0x4c, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_clear_guide_vector() {
    // An empty vector, one with two elements, and a corrupt one (begin past end: the checked
    // iterators take the invalid-parameter path).
    Diff::new(entry!(0x00b1_de20, frond_a::clear_guide_vector(Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 2, 9])])
        .setup(|e, c| {
            world(e);
            e.register_double(0x00b1_ea20, |e, a| logged(e, a, 0xea20));
            let mode = c.word(0);
            let at = block(e, 0x18, &[]);
            let proxy = block(e, 8, &[]);
            e.mem.set_u32(proxy, at);
            e.mem.set_u32(at, proxy);
            let storage = heap(e, 0x38 * 2, &[]);
            let (first, last) = match mode {
                0 => (storage, storage),
                1 => (storage, storage + 0x70),
                _ => (storage + 0x38, storage),
            };
            e.mem.set_u32(at + 0x0c, first);
            e.mem.set_u32(at + 0x10, last);
            e.mem.set_u32(at + 0x14, storage + 0x70);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_clear_texture_vector() {
    // An empty vector, one with three elements, and a corrupt one (begin past end).
    Diff::new(entry!(0x00b1_e2f0, frond_a::clear_texture_vector(Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 3, 9])])
        .setup(|e, c| {
            world(e);
            e.register_double(0x00b1_f800, |e, a| logged(e, a, 0xf800));
            let mode = c.word(0);
            let at = block(e, 0x18, &[]);
            let proxy = block(e, 8, &[]);
            e.mem.set_u32(proxy, at);
            e.mem.set_u32(at, proxy);
            let storage = heap(e, 0x2c * 3, &[]);
            let (first, last) = match mode {
                0 => (storage, storage),
                1 => (storage, storage + 0x84),
                _ => (storage + 0x2c, storage),
            };
            e.mem.set_u32(at + 0x0c, first);
            e.mem.set_u32(at + 0x10, last);
            e.mem.set_u32(at + 0x14, storage + 0x84);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_frond_vec3_store() {
    // Three floats stored through the x87 stack (a signalling NaN is quieted).
    Diff::new(entry!(0x00b1_add0, frond_c::vec3_store(Ptr, f32, f32, f32)))
        .tree()
        .inputs(&[
            Input::F32,
            Input::F32Swept(0x3f9d_70a4),
            Input::F32Swept(0xbf40_0000),
        ])
        .float_sweep(24)
        .setup(|e, c| {
            world(e);
            vec![
                block(e, 12, &[0x5555_5555; 3]),
                c.f32(0).to_bits(),
                c.f32(1).to_bits(),
                c.f32(2).to_bits(),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_frond_texture_push_back() {
    // `push_back` of the 0x2C-byte texture vector: into an empty vector (the checked insert),
    // with spare room (the element construct), full (the insert), and a vector whose first
    // pointer is past its last (the checked iterator's invalid-parameter path).
    Diff::new(entry!(0x00b1_e1e0, frond_c::push_texture(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => {
                    vector(e, v, 0x2c, &[], 0);
                }
                1 => {
                    vector(e, v, 0x2c, &[&[ONE; 11]], 3);
                }
                2 => {
                    vector(e, v, 0x2c, &[&[ONE; 11], &[TWO; 11]], 2);
                }
                _ => {
                    vector(e, v, 0x2c, &[&[ONE; 11]], 2);
                    let first = e.mem.u32(v + 0x0c);
                    e.mem.set_u32(v + 0x10, first.wrapping_sub(0x2c));
                }
            }
            e.register(0x00b2_43a0, |e, a| {
                e.mem.set_u32(a[0], 0xaaaa_aaaa);
                ret(0)
            });
            e.register(0x00b1_f6d0, |e, a| logged(e, a, 0xf6d0));
            let value = block(e, 0x2c, &[HALF, ONE, TWO, 0, NAN, MINUS_ONE, 0, 0, 0, 0, 0]);
            vec![v, value]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_frond_float_vector_push_back() {
    // The same branches for the vector of 0x18-byte float vectors.
    Diff::new(entry!(0x00b1_e640, frond_c::push_float_vector(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => {
                    vector(e, v, 0x18, &[], 0);
                }
                1 => {
                    vector(e, v, 0x18, &[&[ONE; 6]], 3);
                }
                2 => {
                    vector(e, v, 0x18, &[&[ONE; 6], &[TWO; 6]], 2);
                }
                _ => {
                    vector(e, v, 0x18, &[&[ONE; 6]], 2);
                    let first = e.mem.u32(v + 0x0c);
                    e.mem.set_u32(v + 0x10, first.wrapping_sub(0x18));
                }
            }
            e.register(0x00b2_4580, |e, a| {
                e.mem.set_u32(a[0], 0xbbbb_bbbb);
                ret(0)
            });
            e.register(0x00b1_fd50, |e, a| logged(e, a, 0xfd50));
            let value = block(e, 0x18, &[HALF, ONE, TWO, 0, NAN, MINUS_ONE]);
            vec![v, value]
        })
        .run()
        .assert_same();
}

#[test]
fn frond_push_vertex() {
    // `push_back` with spare capacity, into an empty vector (the insert path) and into a full one.
    let element: &[u32] = &[
        HALF, ONE, TWO, 0, NAN, MINUS_ONE, ONE, HALF, TWO, 0, NAN, MINUS_ONE, ONE, HALF,
    ];
    Diff::new(entry!(0x00b1_d980, frond_b::push_vertex(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => vector(e, v, 0x38, &[], 0),
                1 => vector(e, v, 0x38, &[element], 3),
                _ => vector(e, v, 0x38, &[element, element], 2),
            };
            let value = block(e, 0x38, element);
            vec![v, value]
        })
        .run()
        .assert_same();
}

#[test]
fn frond_element_at() {
    // An index in range (the first and the second element) and one past the end (invalid).
    Diff::new(entry!(0x00b1_db00, frond_b::element_at(Ptr, u32) -> Ptr))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            vector(e, v, 0x38, &[&[ONE; 14], &[TWO; 14]], 4);
            vec![v, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn frond_push_guide() {
    // `push_back` with spare capacity, into an empty vector (the insert path) and into a full one.
    // The elements' vertex vectors are empty (a zero proxy and no storage), so a copy builds its
    // own proxy and the frees are of null.
    Diff::new(entry!(0x00b1_db40, frond_b::push_guide(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            match c.word(0) {
                0 => vector(e, v, 0x38, &[], 0),
                1 => vector(e, v, 0x38, &[&[0u32; 14]], 3),
                _ => vector(e, v, 0x38, &[&[0u32; 14], &[0u32; 14]], 2),
            };
            let value = block(e, 0x38, &[0u32; 14]);
            e.mem.set_u32(value + 0x18, ONE);
            e.mem.set_u32(value + 0x1c, HALF);
            e.mem.set_u8(value + 0x20, 2);
            e.mem.set_u32(value + 0x24, TWO);
            e.mem.set_u32(value + 0x28, NAN);
            e.mem.set_u32(value + 0x2c, MINUS_ONE);
            e.mem.set_u32(value + 0x30, 7);
            e.mem.set_u32(value + 0x34, 3);
            vec![v, value]
        })
        .run()
        .assert_same();
}

#[test]
fn frond_push_guide_lod() {
    // `push_back` of the guide-lod vector with spare capacity, into an empty vector (the insert
    // path) and into a full one; the elements are empty guide vectors.
    Diff::new(entry!(0x00b1_df80, frond_b::push_guide_lod(Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let v = block(e, 0x18, &[]);
            // An empty guide vector whose begin/end/capacity all point at a real block, so the
            // full-vector insert copies it without reading address 0.
            let empty = e.mem.alloc(4);
            let element = [empty, empty, empty, empty, empty, empty];
            match c.word(0) {
                0 => vector(e, v, 0x18, &[], 0),
                1 => vector(e, v, 0x18, &[&element], 3),
                _ => vector(e, v, 0x18, &[&element, &element], 2),
            };
            let value = block(e, 0x18, &[0u32; 6]);
            vec![v, value]
        })
        .run()
        .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_i) ----

#[test]
fn speedtreert_delete_transient_data() {
    // The transient data intact (the engine's release runs) or not (SetError is told).
    Diff::new(entry!(
        0x00b0_53e0,
        speedtreert_i::delete_transient_data(Ptr)
    ))
    .tree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        error_doubles(e);
        e.register_double(0x00b2_b940, quiet);
        let engine = block(e, 0x40, &[]);
        e.mem.set_u8(engine + 0x21, u8::from(c.word(0) == 1));
        vec![speedtreert_tree(e, &[(TREE_ENGINE, engine)])]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtreert_notify_all_trees_of_event() {
    // Three trees in the unique-trees list under each mode: 0 invalidates the wind geometries and
    // updates the leaves by method or rocking flag; 1 updates and clears the billboard; 2 does
    // nothing. Every element read and iterator step is the exe's.
    const UNIQUE_TREES: u32 = 0x011f_8bdc;
    Diff::new(entry!(
        0x00b0_8ec0,
        speedtreert_i::notify_all_trees_of_event(i32)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(100_000)
    .setup(|e, c| {
        world(e);
        e.register_double(0x00fd_f05c, quiet);
        e.register_double(0x00fd_f100, quiet);
        e.register_double(0x00b2_7820, quiet);
        e.register_double(0x00b1_0430, |e, a| {
            let proxy = e.mem.u32(a[2]);
            e.mem.set_u32(a[0], proxy);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register_double(0x00b0_eca0, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 4) == e.mem.u32(a[1] + 4)))
        });
        let make_tree =
            |e: &mut Engine, branch: u32, frond: u32, leaf_method: u32, rocking: u8| -> u32 {
                let wind = block(e, 0x20, &[]);
                e.mem.set_u32(wind + 8, branch);
                e.mem.set_u32(wind + 0xc, frond);
                e.mem.set_u32(wind + 0x10, leaf_method);
                e.mem.set_u8(wind + 0x14, rocking);
                let branch_geometry = block(e, 0x20, &[0xffff_ffff; 8]);
                let frond_geometry = block(e, 0x20, &[0xffff_ffff; 8]);
                let leaf_geometry = block(e, 0x20, &[]);
                let billboard = block(e, 0x40, &[0xffff_ffff; 0x10]);
                speedtreert_tree(
                    e,
                    &[
                        (TREE_WIND_ENGINE, wind),
                        (TREE_BRANCH_GEOMETRY, branch_geometry),
                        (TREE_FROND_GEOMETRY, frond_geometry),
                        (TREE_LEAF_GEOMETRY, leaf_geometry),
                        (0x14, billboard),
                    ],
                )
            };
        let first = make_tree(e, 1, 1, 1, 0);
        let second = make_tree(e, 0, 0, 0, 1);
        let third = make_tree(e, 0, 0, 0, 0);
        let storage = block(e, 0x20, &[first, second, third]);
        e.mem.set_u32(UNIQUE_TREES, UNIQUE_TREES);
        e.mem.set_u32(UNIQUE_TREES + 0x0c, storage);
        e.mem.set_u32(UNIQUE_TREES + 0x10, storage + 12);
        e.mem.set_u32(UNIQUE_TREES + 0x14, storage + 12);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

/// A file object as `LoadTree` uses it: the vtable's deleting destructor (`+0`) and size
/// (`+0x28`), and the stream's own read word at `+8` of the object (filling the buffer with 7s
/// and returning `read`).
fn speedtreert_i_file(e: &mut Engine, size: u32, read: u32) -> u32 {
    let (destroy, read_slot, size_slot) = (0x0f10_0000, 0x0f10_0010, 0x0f10_0020);
    e.register_double(destroy, quiet);
    e.register_double(size_slot, move |_, _| ret(size));
    e.register_double(read_slot, move |e, a| {
        for offset in 0..a[2] {
            e.mem.set_u8(a[1] + offset, 7);
        }
        ret(read)
    });
    let vtable = 0x0f10_0100;
    let mut slots = [0u32; 11];
    slots[0] = destroy;
    slots[10] = size_slot;
    e.put_vtable(vtable, &slots);
    let file = e.mem.alloc(0x10);
    e.mem.set_u32(file, vtable);
    e.mem.set_u32(file + 8, read_slot);
    file
}

#[test]
fn speedtreert_load_tree() {
    // A null name; a file that reads and whose memory form loads nothing; an empty file, a short
    // read, a file that will not open and a negative size, each throwing a std::exception (the
    // first flag) or an unknown exception (the second); the catch reports and deletes the file.
    Diff::new(entry!(0x00b0_5420, speedtreert_i::load_tree(Ptr, u32) -> u8))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .max_cases(12)
        .max_calls(100_000)
        .setup(|e, c| {
            world(e);
            error_doubles(e);
            e.map(0x0116_f000, 0x1000);
            if c.word(1) == 0 {
                engine_core::cxx_exception::write_throw_info(
                    e,
                    0x0116_f904,
                    0,
                    &[engine_core::cxx_exception::STD_EXCEPTION_NAME],
                );
            } else {
                engine_core::cxx_exception::write_throw_info(e, 0x0116_f904, 0, &[b".?AVOther@@"]);
            }
            e.register_double(0x0f20_0010, |_, _| ret(0x1111_0000));
            e.put_vtable(0x0f20_0100, &[0, 0x0f20_0010]);
            e.register_double(0x00b1_8860, |e, a| {
                e.mem.set_u32(a[0] + 0x18, 0xf);
                Ret::default()
            });
            e.register_double(0x00ec_78f1, |e, a| {
                e.mem.set_u32(a[0], 0x0f20_0100);
                Ret::default()
            });
            e.register_double(0x0044_a730, quiet);
            e.register_double(0x00ec_7894, |e, a| {
                engine_core::cxx_exception::throw(e, a[0], a[1])
            });
            let errno = block(e, 4, &[2]);
            e.register_double(0x00ec_85e3, move |_, _| ret(errno));
            e.register_double(0x00ec_db42, |_, _| ret(0x1234_0000));
            // The memory form's own callees: the access vector's constructor, growth and clear,
            // the header check and the buffer free.
            e.register_double(0x0065_7b50, |e, a| {
                for i in 0..6 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                Ret::default()
            });
            e.register_double(0x00b0_e200, |e, a| {
                let storage = e.mem.alloc(a[1].max(8));
                e.mem.set_u32(a[0] + 0x0c, storage);
                e.mem.set_u32(a[0] + 0x10, storage + a[1]);
                e.mem.set_u32(a[0] + 0x14, storage + a[1]);
                Ret::default()
            });
            e.register_double(0x0065_7f60, quiet);
            e.register_double(0x00b2_b550, |_, _| ret(0));
            e.register_double(0x00aa_3e40, allocate_double);
            e.register_double(0x00aa_4060, quiet);
            let (size, read, finder) = match c.word(0) {
                0 => (0, 0, 0),
                1 => (4, 4, 1),
                2 => (0, 0, 1),
                3 => (8, 3, 1),
                4 => (0, 0, 0),
                _ => (0xffff_ffff, 0, 1),
            };
            let file = if finder == 1 {
                speedtreert_i_file(e, size, read)
            } else {
                0
            };
            e.register_double(0x00af_df20, move |_, _| ret(file));
            let filename = if c.word(0) == 0 { 0 } else { block(e, 8, &[]) };
            vec![speed_tree(e), filename]
        })
        .run()
        .assert_same();
}

// ---- CSpeedTreeRT (speedtreert_j): Compute and the memory LoadTree ----

/// `CSpeedTreeRT`'s lighting engine (`+0x0C`) and the fields these two functions touch.
const TREE_LIGHTING_ENGINE: u32 = 0x0c;
/// The callees of `Compute` that are not native, by address.
const COMPUTE_SEED: u32 = 0x00b2_c0c0;
const COMPUTE_LEAF_FLOAT: u32 = 0x00b2_af80;
const FROND_COMPUTE: u32 = 0x00b1_8fd0;
const LEAF_INFO_RESIZE: u32 = 0x00b3_cf40;
const WIND_SET_UP: u32 = 0x00b3_7510;
const LEAF_TABLE_BUILD: u32 = 0x00b2_8480;
const LEAF_TEX_COORD: u32 = 0x00b2_8720;
const FROND_TEX_COORD: u32 = 0x00b1_c6d0;
const GEOMETRY_PASS: u32 = 0x00b2_ed70;
const MATRIX_IDENTITY: u32 = 0x00b3_ccb0;
const LEAF_TRANSFORM: u32 = 0x00b2_8280;
const EXTENTS_INIT: u32 = 0x00b3_c930;
const EXTENTS_ADD: u32 = 0x00b2_fa30;
const LEAF_EXTENTS: u32 = 0x00b2_7910;
const VEC3_DISTANCE: u32 = 0x00b0_4d40;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
const WIND_MATRICES_SET: u32 = 0x00b3_7570;
const CLEAR_BYTE_VECTOR: u32 = 0x0065_7f60;

/// The memory `LoadTree`'s file access and parsers, by address.
const ACCESS_VECTOR_CTOR: u32 = 0x0065_7b50;
const ACCESS_VECTOR_RESIZE: u32 = 0x00b0_e200;
const PARSE_HEADER: u32 = 0x00b2_b550;

/// The throw machinery and the catch block's callees.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const EXCEPTION_THROW_INFO: u32 = 0x0116_f904;
const FORMAT_STRING: u32 = 0x00b1_8860;
const WHAT_ADDRESS: u32 = 0x0f20_0010;
const WHAT_TEXT: u32 = 0x1111_0000;

/// `memcpy(destination, source, count)`.
fn j_memcpy(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[1], a[2]);
    e.mem.write(a[0], &bytes);
    Ret::default()
}

/// The `Compute` callees that do nothing and answer zero, and the distance function's float.
fn compute_callees(e: &mut Engine) {
    for address in [
        COMPUTE_SEED,
        COMPUTE_LEAF_FLOAT,
        FROND_COMPUTE,
        LEAF_INFO_RESIZE,
        WIND_SET_UP,
        LEAF_TABLE_BUILD,
        LEAF_TEX_COORD,
        FROND_TEX_COORD,
        GEOMETRY_PASS,
        MATRIX_IDENTITY,
        LEAF_TRANSFORM,
        EXTENTS_INIT,
        EXTENTS_ADD,
        LEAF_EXTENTS,
        TRIVIAL_DESTRUCTOR,
        WIND_MATRICES_SET,
    ] {
        e.register(address, quiet);
    }
    e.register_double(VEC3_DISTANCE, |_, _| ret_f(1.25));
    e.register(0x00ec_44d0, j_memcpy);
}

/// The shared `Compute` memory: a tree whose engine, lighting, frond engine and geometry, wind
/// engine, leaf and branch geometry and sizes are all real blocks.
fn j_compute_tree(e: &mut Engine, fields: &[(u32, u32)]) -> u32 {
    let engine = block(e, 0x120, &[]);
    let lighting = block(e, 0x80, &[]);
    let frond_engine = block(e, 0x10, &[]);
    let frond_geometry = block(e, 0x30, &[]);
    let wind = block(e, 0x50, &[]);
    let leaf = block(e, 0x10, &[]);
    let branch = block(e, 0x30, &[]);
    let sizes = block(
        e,
        0x18,
        &[
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0xc000_0000,
            0xbf80_0000,
            0x3f00_0000,
        ],
    );
    let mut all = vec![
        (TREE_ENGINE, engine),
        (TREE_LIGHTING_ENGINE, lighting),
        (TREE_FROND_ENGINE, frond_engine),
        (TREE_FROND_GEOMETRY, frond_geometry),
        (TREE_WIND_ENGINE, wind),
        (TREE_LEAF_GEOMETRY, leaf),
        (TREE_BRANCH_GEOMETRY, branch),
        (TREE_SIZES, sizes),
    ];
    all.extend_from_slice(fields);
    speedtreert_tree(e, &all)
}

#[test]
fn speedtree_compute_second_time() {
    // A tree already computed: only the SetError path runs.
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert_j::compute(Ptr, Ptr, u32, bool) -> u8
    ))
    .tree()
    .inputs(&[])
    .setup(|e, _| {
        speedtreert_world(e);
        e.register(STRING_ASSIGN_TEXT, quiet);
        let tree = speedtreert_tree(e, &[(TREE_COMPUTED, 1)]);
        vec![tree, 0, 7, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_minimal() {
    // Nothing optional: no matrix, no embedded coordinates, no shadow, no horizontal billboard,
    // and the leaf lighting method not 1.
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert_j::compute(Ptr, Ptr, u32, bool) -> u8
    ))
    .tree()
    .inputs(&[])
    .setup(|e, _| {
        speedtreert_world(e);
        compute_callees(e);
        let tree = j_compute_tree(e, &[]);
        vec![tree, 0, 3, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_compute_lighting_and_shadow() {
    // The leaf lighting method 1 (the static lighting runs) and a projected shadow (its texture
    // coordinates are computed).
    Diff::new(entry!(
        0x00b0_44a0,
        speedtreert_j::compute(Ptr, Ptr, u32, bool) -> u8
    ))
    .tree()
    .inputs(&[])
    .setup(|e, _| {
        speedtreert_world(e);
        compute_callees(e);
        e.register(COMPUTE_LEAF_STATIC_LIGHTING, quiet);
        e.register(SPEEDTREERT_SHADOW, quiet);
        let shadow = block(e, 0x40, &[]);
        let tree = j_compute_tree(e, &[(TREE_SHADOW, shadow)]);
        let engine = e.mem.u32(tree + TREE_ENGINE);
        e.mem.set_u32(engine + 0xd8, 3);
        e.mem.set_u32(engine + 0xec, 7);
        let lighting = e.mem.u32(tree + TREE_LIGHTING_ENGINE);
        e.mem.set_u32(lighting + 0x38, 1);
        vec![tree, 0, 3, 0]
    })
    .run()
    .assert_same();
}

/// The `CTreeFileAccess` the memory `LoadTree` builds: the byte vector's constructor and its
/// resize, over `size` bytes.
fn access_callees(e: &mut Engine, size: u32) {
    e.register_double(ACCESS_VECTOR_CTOR, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 0x0c, 0);
        e.mem.set_u32(a[0] + 0x10, 0);
        e.mem.set_u32(a[0] + 0x14, 0);
        Ret::default()
    });
    e.register_double(ACCESS_VECTOR_RESIZE, move |e, a| {
        let storage = e.mem.alloc(size.max(4));
        e.mem.set_u32(a[0], storage);
        e.mem.set_u32(a[0] + 0x0c, storage);
        e.mem.set_u32(a[0] + 0x10, storage + size);
        e.mem.set_u32(a[0] + 0x14, storage + size);
        Ret::default()
    });
}

#[test]
fn speedtree_load_tree_from_memory_parse_fails() {
    // The engine's header check rejects the data: the access object is destroyed and 0 returned.
    Diff::new(entry!(
        0x00b0_59e0,
        speedtreert_j::load_tree_from_memory(Ptr, u32, u32) -> u8
    ))
    .tree()
    .inputs(&[])
    .setup(|e, _| {
        speedtreert_world(e);
        let size = 8;
        access_callees(e, size);
        e.register(PARSE_HEADER, answer_zero);
        e.register(CLEAR_BYTE_VECTOR, quiet);
        e.register(DEALLOCATE, quiet);
        let data = block(e, size, &[0x0102_0304, 0x0506_0708]);
        let engine = block(e, 0x10, &[]);
        let tree = speedtreert_tree(e, &[(TREE_ENGINE, engine)]);
        vec![tree, data, size]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_load_tree_from_memory_catches() {
    // The header check throws a std::exception: the access object is destroyed by the catch
    // block and the failure reported through SetError.
    Diff::new(entry!(
        0x00b0_59e0,
        speedtreert_j::load_tree_from_memory(Ptr, u32, u32) -> u8
    ))
    .tree()
    .inputs(&[])
    .setup(|e, _| {
        speedtreert_world(e);
        let size = 8;
        access_callees(e, size);
        e.register_double(CXX_THROW_EXCEPTION, |e, a| {
            engine_core::cxx_exception::throw(e, a[0], a[1])
        });
        e.map(EXCEPTION_THROW_INFO, 0x10);
        engine_core::cxx_exception::write_throw_info(
            e,
            EXCEPTION_THROW_INFO,
            EXCEPTION_DESTRUCT,
            &[engine_core::cxx_exception::STD_EXCEPTION_NAME],
        );
        e.register(EXCEPTION_DESTRUCT, quiet);
        e.register(WHAT_ADDRESS, |_, _| ret(WHAT_TEXT));
        let vtable = block(e, 8, &[0, WHAT_ADDRESS]);
        let object = block(e, 0x0c, &[vtable]);
        e.register_double(PARSE_HEADER, move |e, _| {
            e.call(CXX_THROW_EXCEPTION, &args![object, EXCEPTION_THROW_INFO]);
            Ret::default()
        });
        e.register(STRING_ASSIGN_TEXT, quiet);
        e.register(STRING_TIDY, quiet);
        e.register_double(FORMAT_STRING, |e, a| {
            e.mem.set_u32(a[0] + 0x18, 0xf);
            Ret::default()
        });
        e.register(CLEAR_BYTE_VECTOR, quiet);
        e.register(DEALLOCATE, quiet);
        let data = block(e, size, &[0x0102_0304, 0x0506_0708]);
        let engine = block(e, 0x10, &[]);
        let tree = speedtreert_tree(e, &[(TREE_ENGINE, engine)]);
        vec![tree, data, size]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_construct_memory_access() {
    Diff::new(entry!(0x00b0_6090, speedtreert_j::construct_memory_access(Ptr, u32, i32) -> Ptr))
        .tree()
        .inputs(&[Input::Of(&[u32::MAX, 0, 1, 7]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let size = c.word(0);
            let reported_len = if c.word(1) == 1 { 1 } else { 7 };
            access_callees(e, reported_len);
            let this = block(e, 0x20, &[0xdead_beef; 8]);
            // A returning invalid-parameter handler can relocate the vector before the store.
            e.register_double(0x00ec_7c56, move |e, _| {
                let storage = e.mem.alloc(8);
                e.mem.set_u32(this + 0x10, storage);
                e.mem.set_u32(this + 0x14, storage + 8);
                e.mem.set_u32(this + 0x18, storage + 8);
                ret(0)
            });
            let data = block(e, 8, &[0x1234_5678, 0x90ab_cdef]);
            vec![this, data, size]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_destruct_memory_access() {
    Diff::new(entry!(
        0x00b0_61e0,
        speedtreert_j::destruct_memory_access(Ptr)
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 0x1357_2468])])
    .setup(|e, c| {
        world(e);
        let after_clear = c.word(0);
        e.register_double(CLEAR_BYTE_VECTOR, move |e, a| {
            e.mem.set_u32(a[0], after_clear);
            ret(0)
        });
        e.register(DEALLOCATE, quiet);
        vec![block(e, 0x20, &[0, 0xaaaa_5555])]
    })
    .run()
    .assert_same();
}

// ---- The tree file's remaining chunks (speedtreert_k) ----

/// `_CxxThrowException`, the parse-error throw info, the string operations of the parse helpers,
/// `_errno` and `strerror`, the exception base constructor and the engine's own lod parser.
const K_CXX_THROW: u32 = 0x00ec_7894;
const K_STRING_ASSIGN: u32 = 0x0044_a580;
const K_STRING_FROM_C: u32 = 0x0044_a4c0;
const K_STRING_PLUS_TEXT: u32 = 0x00ad_4210;
const K_STRING_PLUS_STRING: u32 = 0x00ad_42e0;
const K_STRING_COPY: u32 = 0x0044_a500;
const K_STRCPY: u32 = 0x00ec_6370;
const K_ERRNO: u32 = 0x00ec_85e3;
const K_STRERROR: u32 = 0x00ec_db42;
const K_EXCEPTION_DEFAULT: u32 = 0x00ec_78e0;
const K_ENGINE_PARSE: u32 = 0x00b2_ceb0;
/// The block `_errno` and `strerror` answer from.
const K_ERRNO_BLOCK: u32 = LOG + 0x40;
const K_ERROR_TEXT: u32 = LOG + 0x80;
/// The object the throw stand-in reports (the same on both sides, so the stop compares).
const K_THROWN_OBJECT: u32 = LOG + 0x100;
/// The `std::string` npos word.
const K_NPOS: u32 = 0x0101_73f0;

/// The world of the file chunks: the shared one, the string operations as simple stand-ins and a
/// throw stand-in that unwinds with a fixed object, so a malformed chunk's stop compares.
fn k_parse_world(e: &mut Engine) {
    speedtreert_world(e);
    e.mem.set_u32(K_NPOS, u32::MAX);
    e.mem.set_u32(K_ERRNO_BLOCK, 2);
    e.register_double(K_STRING_ASSIGN, |e, a| {
        for i in 0..7u32 {
            let word = e.mem.u32(a[1].wrapping_add(4 * i));
            e.mem.set_u32(a[0].wrapping_add(4 * i), word);
        }
        ret(a[0])
    });
    e.register_double(STRING_TIDY, quiet);
    e.register_double(K_STRING_FROM_C, |e, a| {
        e.mem.set_u32(a[0].wrapping_add(0x18), 0);
        ret(a[0])
    });
    e.register_double(K_STRING_PLUS_TEXT, |_, a| ret(a[0]));
    e.register_double(K_STRING_PLUS_STRING, |_, a| ret(a[0]));
    e.register_double(K_STRING_COPY, |e, a| {
        for i in 0..7u32 {
            let word = e.mem.u32(a[1].wrapping_add(4 * i));
            e.mem.set_u32(a[0].wrapping_add(4 * i), word);
        }
        ret(a[0])
    });
    e.register_double(K_STRCPY, |e, a| {
        let mut i = 0u32;
        loop {
            let byte = e.mem.u8(a[1].wrapping_add(i));
            e.mem.set_u8(a[0].wrapping_add(i), byte);
            if byte == 0 {
                break;
            }
            i += 1;
        }
        ret(a[0])
    });
    e.register_double(K_ERRNO, |_, _| ret(K_ERRNO_BLOCK));
    e.register_double(K_STRERROR, |_, _| ret(K_ERROR_TEXT));
    e.register_double(K_EXCEPTION_DEFAULT, quiet);
    e.register_double(K_ENGINE_PARSE, |_, _| Ret::default());
    e.register_double(K_CXX_THROW, |_, a| {
        std::panic::resume_unwind(Box::new(engine_core::cxx_exception::Thrown {
            object: K_THROWN_OBJECT,
            throw_info: a[1],
        }))
    });
}

/// A `CTreeFileAccess` over `words`: the cursor at 0 and the byte vector holding them.
fn k_access(e: &mut Engine, words: &[u32]) -> u32 {
    let bytes = 4 * u32::try_from(words.len()).unwrap();
    let storage = block(e, bytes.max(4), words);
    block(
        e,
        0x1c,
        &[
            0,
            0,
            0,
            0,
            storage,
            storage.wrapping_add(bytes),
            storage.wrapping_add(bytes),
        ],
    )
}

/// A `CTreeFileAccess` over `bytes`: the cursor at 0 and the byte vector holding them.
fn k_access_bytes(e: &mut Engine, bytes: &[u8]) -> u32 {
    let length = u32::try_from(bytes.len()).unwrap();
    let storage = e.mem.alloc(length.max(4));
    for (i, byte) in bytes.iter().enumerate() {
        e.mem.set_u8(storage + u32::try_from(i).unwrap(), *byte);
    }
    block(
        e,
        0x1c,
        &[
            0,
            0,
            0,
            0,
            storage,
            storage.wrapping_add(length),
            storage.wrapping_add(length),
        ],
    )
}

/// A `std::string` at `at`: `text` inline, or on the heap when `heap_text` is set.
fn k_string(e: &mut Engine, at: u32, text: &[u8], heap_text: bool) {
    let length = u32::try_from(text.len()).unwrap();
    if heap_text {
        let buffer = heap(e, length + 1, &[]);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(buffer + u32::try_from(i).unwrap(), *byte);
        }
        e.mem.set_u8(buffer + length, 0);
        e.mem.set_u32(at + 4, buffer);
        e.mem.set_u32(at + 0x18, 0x10);
    } else {
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(at + 4 + u32::try_from(i).unwrap(), *byte);
        }
        e.mem.set_u8(at + 4 + length, 0);
        e.mem.set_u32(at + 0x18, 0x0f);
    }
    e.mem.set_u32(at + 0x14, length);
}

#[test]
fn speedtree_string_construct_by_value() {
    Diff::new(entry!(
        0x00b0_9ef0,
        speedtreert_k::string_construct_by_value(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        k_parse_world(e);
        let this = block(e, 0x1c, &[0xdead_beef; 7]);
        let base = c.word(0);
        vec![
            this,
            base,
            base + 1,
            base + 2,
            base + 3,
            base + 4,
            base + 5,
            base + 6,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_filename_no_path() {
    // No separator, a slash, a backslash, an empty name, a separator last and a heap text.
    Diff::new(entry!(
        0x00b0_9f90,
        speedtreert_k::filename_no_path(Ptr, Ptr) -> Ptr
    ))
    .tree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        k_parse_world(e);
        let name = block(e, 0x1c, &[]);
        let text: &[u8] = match c.word(0) {
            0 => b"plain",
            1 => b"dir/file",
            2 => b"dir\\file",
            3 => b"",
            _ => b"dir/",
        };
        k_string(e, name, text, c.word(1) != 0);
        let result = block(e, 0x1c, &[]);
        vec![name, result]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_lod_info() {
    // Every entry tag, a malformed one, and a chunk that ends without its end tag.
    Diff::new(entry!(0x00b0_92a0, speedtreert_k::parse_lod_info(Ptr, Ptr)))
        .tree()
        .goes_by_address(&[0x0044_a730])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .expect_stops(|case| case.word(0) == 1 || case.word(0) == 2)
        .setup(|e, c| {
            k_parse_world(e);
            let float = 0x3f80_0000;
            let words: &[u32] = match c.word(0) {
                0 => &[9002, 5, 9003, float, 9004, float, 9009, float, 9005, 9001],
                1 => &[42],
                2 => &[9002, 5],
                _ => &[9005, 9001],
            };
            let access = k_access(e, words);
            let engine = block(e, 0x120, &[]);
            vec![speedtreert_tree(e, &[(TREE_ENGINE, engine)]), access]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_parse_wind_info() {
    // A wind level, a malformed tag and a chunk that ends without its end tag.
    Diff::new(entry!(
        0x00b0_97e0,
        speedtreert_k::parse_wind_info(Ptr, Ptr)
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|case| case.word(0) != 0)
    .setup(|e, c| {
        k_parse_world(e);
        let words: &[u32] = match c.word(0) {
            0 => &[11002, 7, 11001],
            1 => &[42],
            _ => &[11002, 7],
        };
        let access = k_access(e, words);
        let engine = block(e, 0x120, &[]);
        vec![speedtreert_tree(e, &[(TREE_ENGINE, engine)]), access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_embedded_tex_coords() {
    // A failed record allocation, leaf maps, billboards with the odd flip, frond maps, a file
    // name, the two flags, a malformed tag and a chunk that ends without its end tag.
    Diff::new(entry!(
        0x00b0_9960,
        speedtreert_k::parse_embedded_tex_coords(Ptr, Ptr)
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) >= 6)
    .setup(|e, c| {
        k_parse_world(e);
        let scenario = c.word(0);
        if scenario == 0 {
            e.register_double(SPEEDTREERT_ALLOCATE, |_, _| ret(0));
        }
        e.mem.set_u8(0x011f_8b79, u8::from(scenario == 2));
        e.register(PARSE_STRING, |e, a| {
            let index = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], index + 8);
            let out = a[1];
            let text = b"a/b";
            for (i, byte) in text.iter().enumerate() {
                e.mem.set_u8(out + 4 + u32::try_from(i).unwrap(), *byte);
            }
            e.mem.set_u8(out + 4 + 3, 0);
            e.mem.set_u32(out + 0x14, 3);
            e.mem.set_u32(out + 0x18, 0x0f);
            ret(out)
        });
        let floats = [0x3f80_0000u32; 16];
        let words: Vec<u32> = match scenario {
            0 => vec![10006, 0, 10001],
            1 => {
                let mut w = vec![10002, 2];
                w.extend_from_slice(&floats);
                w.push(10001);
                w
            }
            2 => {
                let mut w = vec![10003, 1];
                w.extend_from_slice(&floats[..8]);
                w.push(10001);
                w
            }
            3 => vec![10004, 0, 10001],
            4 => vec![10005, 0, 0, 10001],
            5 => vec![10007, 1, 10001],
            6 => vec![42],
            _ => vec![10002, 0],
        };
        let bytes: Vec<u8> = if scenario == 0 {
            let mut bytes = 10006u32.to_le_bytes().to_vec();
            bytes.push(0);
            bytes.extend_from_slice(&10001u32.to_le_bytes());
            bytes
        } else if scenario == 5 {
            let mut bytes = 10007u32.to_le_bytes().to_vec();
            bytes.push(1);
            bytes.extend_from_slice(&10001u32.to_le_bytes());
            bytes
        } else {
            words.iter().flat_map(|word| word.to_le_bytes()).collect()
        };
        let access = k_access_bytes(e, &bytes);
        vec![speedtreert_tree(e, &[]), access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_collision_objects() {
    // A failed objects allocation, each shape type, a malformed tag and a truncated chunk.
    Diff::new(entry!(
        0x00b0_a490,
        speedtreert_k::parse_collision_objects(Ptr, Ptr)
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .expect_stops(|case| matches!(case.word(0), 0 | 4 | 5))
    .setup(|e, c| {
        k_parse_world(e);
        let scenario = c.word(0);
        if scenario == 0 {
            e.register_double(SPEEDTREERT_ALLOCATE, |_, _| ret(0));
        }
        e.register_double(PROXY_ALLOCATE, |e, _| ret(e.mem.alloc(8)));
        e.register_double(0x00b0_e9c0, |e, a| {
            let vector = a[0];
            let storage = e.mem.alloc(0x1c * 4);
            e.mem.set_u32(vector + 0x0c, storage);
            e.mem.set_u32(vector + 0x10, storage);
            e.mem.set_u32(vector + 0x14, storage + 0x1c * 4);
            Ret::default()
        });
        e.register_double(SPEEDTREERT_CONSTRUCT, |e, a| {
            let position = a[0];
            let value = a[2];
            for i in 0..7u32 {
                let word = e.mem.u32(value + 4 * i);
                e.mem.set_u32(position + 4 * i, word);
            }
            Ret::default()
        });
        let words: &[u32] = match scenario {
            1 => &[12002, 1, 2, 3, 4, 12001],
            2 => &[12003, 1, 2, 3, 4, 5, 12001],
            3 => &[12004, 1, 2, 3, 4, 5, 6, 12001],
            4 => &[42],
            5 => &[12002, 1, 2, 3, 4],
            _ => &[42],
        };
        let access = k_access(e, words);
        vec![speedtreert_tree(e, &[]), access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_composite_map() {
    // No embedded coordinates, the two flags, the shadow coordinates, a file name, a malformed
    // tag and a truncated chunk.
    Diff::new(entry!(
        0x00b0_d810,
        speedtreert_k::parse_composite_map(Ptr, Ptr)
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .expect_stops(|case| case.word(0) == 5 || case.word(0) == 6)
    .setup(|e, c| {
        k_parse_world(e);
        e.register(PARSE_STRING, |e, a| {
            let index = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], index + 8);
            let out = a[1];
            let text = b"x/y";
            for (i, byte) in text.iter().enumerate() {
                e.mem.set_u8(out + 4 + u32::try_from(i).unwrap(), *byte);
            }
            e.mem.set_u8(out + 4 + 3, 0);
            e.mem.set_u32(out + 0x14, 3);
            e.mem.set_u32(out + 0x18, 0x0f);
            ret(out)
        });
        let scenario = c.word(0);
        let words: &[u32] = match scenario {
            1 => &[20003, 0, 20001],
            2 => &[20004, 1, 20001],
            3 => &[20005, 1, 2, 3, 4, 5, 6, 7, 8, 20001],
            4 => &[20002, 0, 0, 20001],
            5 => &[42],
            6 => &[20005, 1, 2, 3, 4, 5, 6, 7, 8],
            _ => &[20003, 0, 20001],
        };
        let bytes: Vec<u8> = if scenario == 1 {
            let mut bytes = 20003u32.to_le_bytes().to_vec();
            bytes.push(0);
            bytes.extend_from_slice(&20001u32.to_le_bytes());
            bytes
        } else if scenario == 2 {
            let mut bytes = 20004u32.to_le_bytes().to_vec();
            bytes.push(1);
            bytes.extend_from_slice(&20001u32.to_le_bytes());
            bytes
        } else {
            words.iter().flat_map(|word| word.to_le_bytes()).collect()
        };
        let access = k_access_bytes(e, &bytes);
        let embedded = block(e, 0x54, &[]);
        let tree = speedtreert_tree(
            e,
            &[(TREE_EMBEDDED, if scenario == 0 { 0 } else { embedded })],
        );
        vec![tree, access]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_parse_error_construct() {
    // The message with the empty reason and with `strerror(errno)`.
    Diff::new(entry!(
        0x00b0_9480,
        speedtreert_k::parse_error_construct(Ptr, Ptr, u32) -> Ptr
    ))
    .tree()
    .goes_by_address(&[0x0044_a730])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        k_parse_world(e);
        let this = block(e, 0x28, &[0xdead_beef; 10]);
        let message = block(e, 0x1c, &[]);
        k_string(e, message, b"parse error", false);
        vec![this, message, c.word(0)]
    })
    .run()
    .assert_same();
}
