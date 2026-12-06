//! Batch core-005's third part: the x87 descriptor dispatch with its tail and handlers, `pow`'s
//! x87 helpers (`engine_typed::crt::math_c`) and the SSE2 cores of `asin`, `acos`, `exp`, `log`,
//! `log10` and `pow` (`engine_typed::crt::math_c_sse2`), each against its translation.
//!
//! The dispatch's data sit where the exe has them: `exp`'s, `atan2`'s and `fmod`'s descriptors, the
//! `FXAM` class table, `exp`'s bound, the tail's scaling and the extended constants, with the values
//! the translation's own tests give them; a copy of `exp`'s descriptor with the operation 5 reaches
//! `__trandisp`'s other control word. The SSE2 cores read their constants and tables either from
//! pages left zero or from pages of made-up doubles (no bytes of the exe's), so the arithmetic of
//! every path runs on real numbers; both sides read the same words.

use super::*;
use engine_typed::crt::{math_c, math_c_sse2};

/// `exp`'s, `atan2`'s and `fmod`'s descriptors.
const EXP_DESCRIPTOR: u32 = 0x011c_276a;
const ATAN2_DESCRIPTOR: u32 = 0x011c_26a0;
const FMOD_DESCRIPTOR: u32 = 0x011c_18e0;
/// A copy of `exp`'s descriptor with the operation 5, in a writable page.
const OPERATION_5_DESCRIPTOR: u32 = OUT + 0x100;
/// The Pentium `FDIV` flag.
const FDIV_FLAWED: u32 = 0x0126_fd94;

/// The words `ECX` takes in a handler's registered form: `CL` and `CH` clear, the signs
/// `__trandisp` leaves (4), other bits and both bytes.
const ECX_VALUES: &[u32] = &[0, 4, 0x400, 0x404, 1, 0x100, 0xffff_ffff];

/// The doubles the integer tests pick from (index 0 is the swept double): integers odd and even,
/// halves, large values, the infinities, a NaN.
const INTEGERS: &[u64] = &[
    0,
    0x4008_0000_0000_0000, // 3
    0x4010_0000_0000_0000, // 4
    0xc014_0000_0000_0000, // -5
    0xc018_0000_0000_0000, // -6
    0x3ff8_0000_0000_0000, // 1.5
    0x4330_0000_0000_0001, // 2^52 + 1
    0x4340_0000_0000_0000, // 2^53
    0x0000_0000_0000_0003, // a denormal
    0xfff0_0000_0000_0000,
    0x7ff0_0000_0000_0000,
    0x7ff4_0000_0000_0000,
];

/// The integer tests' double: the swept one at index 0, else [`INTEGERS`]'s.
fn integer_argument(case: &Case) -> f64 {
    match case.word(1) {
        0 => case.f64(0),
        i => f64::from_bits(INTEGERS[i as usize]),
    }
}

/// `pow`'s special values: the infinities, with and without a low word, ones, halves, twos and
/// threes, the zeros and a NaN.
const POW_SPECIALS: &[u64] = &[
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0xfff0_0000_0000_0001,
    0x3ff0_0000_0000_0000,
    0xbff0_0000_0000_0000,
    0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000,
    0x4000_0000_0000_0000,
    0xc000_0000_0000_0000,
    0x4008_0000_0000_0000,
    0xc008_0000_0000_0000,
    0,
    0x8000_0000_0000_0000,
    0x7ff8_0000_0000_0000,
];

/// Indices into [`POW_SPECIALS`] (the exponent's 0 is the swept double).
const POW_PICKS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

/// An extended value at `at`.
fn put_extended(e: &mut Engine, at: u32, sign_exponent: u16, significand: u64) {
    e.mem.set_u64(at, significand);
    e.mem.set_u16(at + 8, sign_exponent);
}

/// A descriptor at `at`: its name, argument count, operation and handler table.
fn descriptor(e: &mut Engine, at: u32, name: &[u8], count: u8, operation: u8, table: &[u32]) {
    e.mem.write(at, name);
    e.mem.write(at + 0xd, &[count, operation]);
    for (i, target) in (0u32..).zip(table) {
        e.mem.set_u32(at + 0x10 + 4 * i, *target);
    }
}

/// `exp`'s handler table: normal, zero, NaN, infinity.
const EXP_TABLE: &[u32] = &[0x00ed_9301, 0x00ed_265d, 0x00ed_2662, 0x00ed_9441];

/// [`world`] with the dispatch's data, `pow`'s helpers' constants, the maths bodies' pages mapped
/// (`010e0000`..`01100000`, zero) and the Pentium flag from `fdiv`.
fn dispatch_world(e: &mut Engine, fdiv: u32) {
    crte_world(e);
    e.map(0x0101_1000, 0x1000);
    crte_atan2_descriptor(e);
    crtd_fmod_descriptor(e);
    descriptor(e, EXP_DESCRIPTOR, b"\x03exp", 1, 0x14, EXP_TABLE);
    descriptor(e, OPERATION_5_DESCRIPTOR, b"\x03exp", 1, 5, EXP_TABLE);
    put_extended(e, 0x011c_274e, 0x400d, 0xffff_0000_0000_0000);
    put_extended(e, 0x011c_2730, 0x7fff, 0x8000_0000_0000_0000);
    put_extended(e, 0x011c_1d0a, 0x3fff, 0xc90f_daa2_2168_c235);
    e.mem.set_u64(0x011c_1d14, 1.0f64.to_bits());
    e.mem.set_u64(0x010f_33f8, 1536.0f64.to_bits());
    e.mem.set_u64(0x010f_33e8, f64::MIN_POSITIVE.to_bits());
    e.mem.set_u64(0x010f_3408, 0);
    e.mem.set_u64(0x010f_33f0, (-1536.0f64).to_bits());
    e.mem.set_u64(0x010f_33e0, f64::MAX.to_bits());
    e.mem.set_u64(0x010f_3400, f64::INFINITY.to_bits());
    e.mem.set_u64(0x011c_2762, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x011c_2500, 1.0f64.to_bits());
    e.mem.set_u64(0x011c_2518, (-0.0f64).to_bits());
    e.mem.set_u32(FDIV_FLAWED, fdiv);
}

// ---- The dispatchers ----

/// The one-argument descriptors: `exp`'s and its operation-5 copy.
const ONE_ARGUMENT: &[u32] = &[EXP_DESCRIPTOR, OPERATION_5_DESCRIPTOR];

#[test]
fn mathc_cintrindisp1() {
    Diff::new(entry!(0x00ed_60ae, math_c::cintrindisp1(u32, f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[
            Input::Of(ONE_ARGUMENT),
            Input::F64,
            Input::Of(&[0, 1]),
            Input::Of(GLOBALS),
        ])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(300)
        .setup(with(|e, case| {
            dispatch_world(e, case.word(2));
            let [low, high] = words(case.f64(1));
            vec![case.word(0), low, high]
        }))
        .run()
        .assert_same();
}

#[test]
fn mathc_ctrandisp1() {
    Diff::new(entry!(0x00ed_6281, math_c::ctrandisp1(u32, u32, f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[
            Input::Of(ONE_ARGUMENT),
            Input::F64,
            Input::Of(&[0, 1]),
            Input::Of(GLOBALS),
        ])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(300)
        .setup(with(|e, case| {
            dispatch_world(e, case.word(2));
            let [low, high] = words(case.f64(1));
            vec![case.word(0), 0, low, high]
        }))
        .run()
        .assert_same();
}

#[test]
fn mathc_ctrandisp2() {
    Diff::new(entry!(
        0x00ed_60eb,
        math_c::ctrandisp2(u32, u32, f64, f64) -> f64
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[
        Input::Of(&[ATAN2_DESCRIPTOR, FMOD_DESCRIPTOR]),
        Input::F64,
        Input::F64,
        Input::Of(&[0, 1]),
        Input::Of(GLOBALS),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(400)
    .setup(with(|e, case| {
        dispatch_world(e, case.word(3));
        let [y_low, y_high] = words(case.f64(1));
        let [x_low, x_high] = words(case.f64(2));
        vec![case.word(0), 0, y_low, y_high, x_low, x_high]
    }))
    .run()
    .assert_same();
}

#[test]
fn mathc_dispatch_load() {
    Diff::new(entry!(0x00ed_62b4, math_c::fn_00ed62b4(f64) -> f64))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

/// A tail frame's state word: the error kind, the flags and the saved control word.
const fn state(kind: u32, flags: u32, saved: u32) -> u32 {
    kind | flags << 8 | saved << 16
}

/// The tail's frame states: error kinds (none, the range checks, types and a negative byte), the
/// flags (the arguments in the block or not, one or two of them) and saved words with the precision
/// exception masked or not.
const TAIL_STATES: &[u32] = &[
    state(0, 0, 0x027f),
    state(0, 0, 0x005f),
    state(0, 1, 0x0040),
    state(0xfe, 0, 0x027f),
    state(0xfe, 2, 0x005f),
    state(0xfe, 3, 0x037f),
    state(0xff, 0, 0x027f),
    state(0xff, 1, 0x0040),
    state(1, 0, 0x027f),
    state(7, 2, 0x027f),
    state(3, 3, 0x037f),
    state(4, 1, 0x007f),
    state(8, 0, 0x027f),
    state(0x80, 0, 0x027f),
];

/// A tail test's setup: the descriptor, the state, `ST0` swept, two fixed arguments.
fn tail_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    dispatch_world(e, 0);
    let mut out = vec![case.word(0), case.word(1)];
    out.extend(words(case.f64(2)));
    out.extend(words(1.25));
    out.extend(words(-3.5));
    out
}

#[test]
fn mathc_dispatch_tail() {
    Diff::new(entry!(
        0x00ed_613a,
        math_c::dispatch_tail(u32, u32, f64, f64, f64) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(&[EXP_DESCRIPTOR, ATAN2_DESCRIPTOR]),
        Input::Of(TAIL_STATES),
        Input::F64,
        Input::Of(GLOBALS),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(400)
    .setup(with(tail_case))
    .run()
    .assert_same();
}

#[test]
fn mathc_dispatch_tail_from_ctrandisp() {
    Diff::new(entry!(
        0x00ed_6133,
        math_c::dispatch_tail_from_ctrandisp(u32, u32, f64, f64, f64) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(&[EXP_DESCRIPTOR, ATAN2_DESCRIPTOR]),
        Input::Of(TAIL_STATES),
        Input::F64,
        Input::Of(GLOBALS),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(400)
    .setup(with(tail_case))
    .run()
    .assert_same();
}

// ---- The handlers ----

/// A two-operand handler's setup: `ECX`, `ST0` (`x`), `ST1` (`y`).
fn two_operands(e: &mut Engine, case: &Case) -> Vec<u32> {
    dispatch_world(e, 0);
    let mut out = vec![case.word(0)];
    out.extend(words(case.f64(1)));
    out.extend(words(case.f64(2)));
    out
}

#[test]
fn mathc_atan2_finite() {
    Diff::new(entry!(
        0x00ed_7cbc,
        math_c::atan2_finite(u32, f64, f64) -> math::EaxSt0
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[Input::Of(ECX_VALUES), Input::F64, Input::F64])
    .float_sweep(FLOAT_SWEEP)
    .setup(two_operands)
    .run()
    .assert_same();
}

#[test]
fn mathc_atan2_zero_y() {
    Diff::new(entry!(
        0x00ed_7d15,
        math_c::atan2_zero_y(u32, f64, f64) -> math::EaxSt0
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[Input::Of(ECX_VALUES), Input::F64, Input::F64])
    .float_sweep(FLOAT_SWEEP)
    .setup(two_operands)
    .run()
    .assert_same();
}

#[test]
fn mathc_atan2_half_pi() {
    Diff::new(entry!(
        0x00ed_7d38,
        math_c::atan2_half_pi(u32, f64, f64) -> math::EaxSt0
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[Input::Of(ECX_VALUES), Input::F64, Input::F64])
    .float_sweep(FLOAT_SWEEP)
    .setup(two_operands)
    .run()
    .assert_same();
}

/// A one-operand handler's setup: `ECX`, `ST0`, the Pentium flag.
fn one_operand(e: &mut Engine, case: &Case) -> Vec<u32> {
    dispatch_world(e, case.word(2));
    let mut out = vec![case.word(0)];
    out.extend(words(case.f64(1)));
    out
}

/// `exp`'s handlers' arguments: `ECX`, the swept double and the Pentium flag.
const EXP_INPUTS: &[Input] = &[Input::Of(ECX_VALUES), Input::F64, Input::Of(&[0, 1])];

#[test]
fn mathc_exp_finite() {
    Diff::new(entry!(0x00ed_9301, math_c::exp_finite(u32, f64) -> math::EaxSt0))
        .common()
        .control_words(&saved_words())
        .inputs(EXP_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .max_cases(300)
        .setup(one_operand)
        .run()
        .assert_same();
}

#[test]
fn mathc_exp_split() {
    Diff::new(entry!(0x00ed_944e, math_c::exp_split(u32, f64) -> math::EaxSt0))
        .common()
        .control_words(&saved_words())
        .inputs(EXP_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .setup(one_operand)
        .run()
        .assert_same();
}

#[test]
fn mathc_exp_out_of_range() {
    Diff::new(entry!(
        0x00ed_9400,
        math_c::exp_out_of_range(u32, f64) -> math::EaxSt0
    ))
    .common()
    .inputs(EXP_INPUTS)
    .float_sweep(FLOAT_SWEEP)
    .setup(one_operand)
    .run()
    .assert_same();
}

#[test]
fn mathc_exp_infinite() {
    Diff::new(entry!(0x00ed_9441, math_c::exp_infinite(u32, f64) -> math::EaxSt0))
        .common()
        .inputs(EXP_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .setup(one_operand)
        .run()
        .assert_same();
}

// ---- pow's helpers ----

/// An integer test's inputs: the swept double, or one of [`INTEGERS`].
const INTEGER_INPUTS: &[Input] = &[
    Input::F64,
    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
];

#[test]
fn mathc_integer_parity() {
    Diff::new(entry!(0x00ed_9491, math_c::integer_parity(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(INTEGER_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            dispatch_world(e, 0);
            words(integer_argument(case)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn mathc_d_inttype() {
    Diff::new(entry!(0x00ed_94f7, math_c::d_inttype(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(INTEGER_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            dispatch_world(e, 0);
            words(integer_argument(case)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn mathc_pow_special() {
    Diff::new(entry!(
        0x00ed_955d,
        math_c::fn_00ed955d(f64, f64, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(POW_PICKS), Input::Of(POW_PICKS), Input::F64])
    .max_cases(400)
    .setup(|e, case| {
        dispatch_world(e, 0);
        let x = POW_SPECIALS[case.word(0) as usize];
        let y = match case.word(1) {
            0 => case.f64(2).to_bits(),
            i => POW_SPECIALS[i as usize],
        };
        let mut out = words(f64::from_bits(x)).to_vec();
        out.extend(words(f64::from_bits(y)));
        out.push(OUT);
        out
    })
    .run()
    .assert_same();
}

// ---- The SSE2 cores ----

/// Made-up doubles over `from..to`: a sign, an exponent near 1 and a fraction from a fixed
/// sequence, so every word is a real number.
fn made_up_doubles(e: &mut Engine, from: u32, to: u32) {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut at = from;
    while at < to {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let exponent = 0x3f8 + (x >> 56) % 0x10;
        e.mem.set_u64(
            at,
            (x & (1 << 63)) | exponent << 52 | (x & 0x000f_ffff_ffff_ffff),
        );
        at += 8;
    }
}

/// The maths bodies' pages: zero, or made-up doubles from `010f3000` to `010fe000` with the
/// logarithms' denormal scales a power of two (or a denormal would scale to a denormal again).
fn sse2_tables(e: &mut Engine, made_up: u32) {
    crte_world(e);
    if made_up != 0 {
        made_up_doubles(e, 0x010f_3000, 0x010f_e000);
        e.mem.set_u64(0x010f_c600, 0x4330_0000_0000_0000);
        e.mem.set_u64(0x010f_d410, 0x4330_0000_0000_0000);
    }
}

/// A core's test: the swept double over either table set.
fn core_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    sse2_tables(e, case.word(1));
    words(case.f64(0)).to_vec()
}

#[test]
fn mathc_asin_sse2_core() {
    Diff::new(entry!(0x00ed_773e, math_c_sse2::fn_00ed773e(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_acos_sse2_core() {
    Diff::new(entry!(0x00ed_9b1e, math_c_sse2::fn_00ed9b1e(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_exp_sse2_core() {
    Diff::new(entry!(0x00ed_bd6e, math_c_sse2::fn_00edbd6e(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_log_sse2_core() {
    Diff::new(entry!(0x00ed_bafe, math_c_sse2::fn_00edbafe(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_log10_sse2_core() {
    Diff::new(entry!(0x00ed_d17e, math_c_sse2::fn_00edd17e(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            sse2_tables(e, case.word(1));
            log10_tables(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

/// `pow`'s cases: the base and the exponent swept over either table set.
fn pow_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    sse2_tables(e, case.word(2));
    let mut out = words(case.f64(0)).to_vec();
    out.extend(words(case.f64(1)));
    out
}

#[test]
fn mathc_pow_sse2_body() {
    Diff::new(entry!(0x00ed_87a9, math_c_sse2::fn_00ed87a9(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(600)
        .setup(pow_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_pow_sse2_registers() {
    Diff::new(entry!(0x00ed_8790, math_c_sse2::fn_00ed8790(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(300)
        .setup(pow_case)
        .run()
        .assert_same();
}
