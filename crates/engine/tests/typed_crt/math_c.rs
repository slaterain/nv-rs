//! Batch core-005's third part (`engine_typed::crt::math_c`): the x87 descriptor dispatch with its
//! tail and handlers, `pow`'s x87 helpers and the SSE2 cores of `asin`, `acos`, `exp`, `log`,
//! `log10` and `pow`, each against its translation.
//!
//! The dispatch's data sit where the exe has them: `exp`'s, `atan2`'s and `fmod`'s descriptors, the
//! `FXAM` class table, `exp`'s bound, the tail's scaling and the extended constants, with the values
//! the translation's own tests give them; a copy of `exp`'s descriptor with the operation 5 reaches
//! `__trandisp`'s other control word. The SSE2 cores read their constants and tables either from
//! pages left zero or from pages of made-up doubles (no bytes of the exe's), so the arithmetic of
//! every path runs on real numbers; both sides read the same words.

use super::*;
use engine_core::typed::diff::MAIN_THREAD;
use engine_typed::crt::math_c;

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

/// The doubles the integer tests pick from: zero, integers odd and even, halves, large values, a
/// denormal, the infinities, a NaN.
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

/// Indices into [`INTEGERS`].
const INTEGER_INDEXES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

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

/// Indices into [`POW_SPECIALS`].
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

/// The one-argument descriptors: `exp`'s operation-5 copy, which no entry test reaches, and `exp`'s.
const ONE_ARGUMENT: &[u32] = &[OPERATION_5_DESCRIPTOR, EXP_DESCRIPTOR];

/// The globals the dispatch and its error chain read: the math-error switch and `_matherr`'s skip.
const DISPATCH_GLOBALS: &[u32] = &[0, 1, 2, 3];

#[test]
fn mathc_cintrindisp1() {
    Diff::new(entry!(0x00ed_60ae, math_c::cintrindisp1(u32, f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[
            Input::Of(ONE_ARGUMENT),
            Input::F64,
            Input::Of(&[0, 1]),
            Input::Of(DISPATCH_GLOBALS),
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            dispatch_world(e, case.word(2));
            let [low, high] = words(case.f64(1));
            vec![case.word(0), low, high]
        }))
        .run()
        .assert_same();
}

/// The words `__ctrandisp1` is called under: both threads' and one that unmasks the precision
/// exception, under which the tail reports an inexact result.
const CTRANDISP_WORDS: &[u16] = &[0x027f, 0x007f, 0x025f];

#[test]
fn mathc_ctrandisp1() {
    Diff::new(entry!(0x00ed_6281, math_c::ctrandisp1(u32, u32, f64) -> f64))
        .common()
        .control_words(CTRANDISP_WORDS)
        .inputs(&[
            Input::Of(ONE_ARGUMENT),
            Input::F64,
            Input::Of(&[0, 1]),
            Input::Of(DISPATCH_GLOBALS),
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            dispatch_world(e, case.word(2));
            let [low, high] = words(case.f64(1));
            vec![case.word(0), 0, low, high]
        }))
        .run()
        .assert_same();
}

/// `exp` through `__ctrandisp1` under `0x025f`, which unmasks the precision exception: the tail
/// reports type 8 only when the status word's precision flag is set (`FSTSW AX; AND AX, 0x20` at
/// `00ed617a`), as `__handle_exc` cannot handle it then, `__raise_exc_ex` raises it through
/// `RaiseException` (whose stand-in logs the code and the record) as an inexact result alone.
/// `exp(0)` is exact; `exp(0.5)` is not; `exp(1e-20)` is 1.0 exactly as a double, but its `F2XM1`
/// and the sum after it were inexact, so it is reported.
#[test]
fn mathc_exp_reports_only_an_inexact_result() {
    for (x, result, reported) in [
        (0.0, Some(1.0), false),
        (0.5, None, true),
        (1e-20, Some(1.0), true),
    ] {
        for typed in [false, true] {
            let mut e = Engine::new();
            dispatch_world(&mut e, 0);
            engine_core::units::crt::set_x87_control_word(&mut e, 0x025f);
            let got = if typed {
                math_c::ctrandisp1(&mut e, EXP_DESCRIPTOR, 0, x)
            } else {
                engine_core::units::crt::math::ctrandisp1(&mut e, EXP_DESCRIPTOR, 0, x)
            };
            let logged = |tag: u32| -> Vec<u32> {
                (0..e.mem.u32(LOG))
                    .filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag)
                    .map(|i| e.mem.u32(LOG + 8 + 8 * i))
                    .collect()
            };
            // `RaiseException`'s code, flags and argument count, then the record's words (its
            // cause word second).
            let raised = logged(0xf154);
            let record = logged(0xf155);
            let side = if typed { "typed" } else { "translation" };
            if reported {
                assert_eq!(
                    raised,
                    [0xc000_008f, 0, 1],
                    "{side}: exp({x}) not reported as inexact"
                );
                assert_eq!(record[1], 1, "{side}: exp({x}) reported with other causes");
            } else {
                assert!(raised.is_empty(), "{side}: exp({x}) reported as inexact");
            }
            if let Some(result) = result {
                assert_eq!(got.to_bits(), f64::to_bits(result), "{side}: exp({x})");
            }
        }
    }
}

#[test]
fn mathc_ctrandisp2() {
    Diff::new(entry!(
        0x00ed_60eb,
        math_c::ctrandisp2(u32, u32, f64, f64) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(&[ATAN2_DESCRIPTOR, FMOD_DESCRIPTOR]),
        Input::F64,
        Input::F64,
        Input::Of(&[0, 1]),
        Input::Of(DISPATCH_GLOBALS),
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
/// exception masked or not. The first range-checks, so each `ST0` alone takes its branch.
const TAIL_STATES: &[u32] = &[
    state(0xfe, 0, 0x027f),
    state(0, 0, 0x027f),
    state(0, 0, 0x005f),
    state(0, 1, 0x0040),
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
    .sets_control_word()
    .inputs(&[
        Input::Of(&[EXP_DESCRIPTOR, ATAN2_DESCRIPTOR]),
        Input::Of(TAIL_STATES),
        Input::F64,
        Input::Of(DISPATCH_GLOBALS),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(200)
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
    .sets_control_word()
    .inputs(&[
        Input::Of(&[EXP_DESCRIPTOR, ATAN2_DESCRIPTOR]),
        Input::Of(TAIL_STATES),
        Input::F64,
        Input::Of(GLOBALS),
    ])
    .setup(with(tail_case))
    .run()
    .assert_same();
}

// ---- The handlers ----

/// The words `atan2`'s handlers run under: the dispatch's 64-bit precision, the other threads'
/// 53 bits, and two directed roundings.
const ATAN2_HANDLER_WORDS: &[u16] = &[0x037f, 0x027f, 0x0c7f, 0x087f];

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
    .control_words(ATAN2_HANDLER_WORDS)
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
    .control_words(ATAN2_HANDLER_WORDS)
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
    .control_words(ATAN2_HANDLER_WORDS)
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

/// The words `exp`'s rounding handlers run under: the dispatch's 64-bit precision, then operation
/// 5's 53 bits under each rounding.
const EXP_HANDLER_WORDS: &[u16] = &[0x037f, 0x027f, 0x0c7f, 0x087f, 0x047f];

#[test]
fn mathc_exp_finite() {
    Diff::new(entry!(0x00ed_9301, math_c::exp_finite(u32, f64) -> math::EaxSt0))
        .common()
        .control_words(EXP_HANDLER_WORDS)
        .inputs(EXP_INPUTS)
        .float_sweep(FLOAT_SWEEP)
        .setup(one_operand)
        .run()
        .assert_same();
}

#[test]
fn mathc_exp_split() {
    Diff::new(entry!(0x00ed_944e, math_c::exp_split(u32, f64) -> math::EaxSt0))
        .common()
        .control_words(EXP_HANDLER_WORDS)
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

/// An integer test's setup: the world and the double.
fn integer_case(e: &mut Engine, x: f64) -> Vec<u32> {
    dispatch_world(e, 0);
    words(x).to_vec()
}

#[test]
fn mathc_integer_parity() {
    Diff::new(entry!(0x00ed_9491, math_c::integer_parity(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::Of(INTEGER_INDEXES)])
        .max_cases(INTEGERS.len())
        .setup(|e, case| integer_case(e, f64::from_bits(INTEGERS[case.word(0) as usize])))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_9491, math_c::integer_parity(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| integer_case(e, case.f64(0)))
        .run()
        .assert_same();
}

#[test]
fn mathc_d_inttype() {
    Diff::new(entry!(0x00ed_94f7, math_c::d_inttype(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::Of(INTEGER_INDEXES)])
        .max_cases(INTEGERS.len())
        .setup(|e, case| integer_case(e, f64::from_bits(INTEGERS[case.word(0) as usize])))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_94f7, math_c::d_inttype(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| integer_case(e, case.f64(0)))
        .run()
        .assert_same();
}

/// `pow`'s special case's setup: the world, the base, the exponent and the result's slot.
fn pow_special_case(e: &mut Engine, x: u64, y: u64) -> Vec<u32> {
    dispatch_world(e, 0);
    let mut out = words(f64::from_bits(x)).to_vec();
    out.extend(words(f64::from_bits(y)));
    out.push(OUT);
    out
}

#[test]
fn mathc_pow_special() {
    Diff::new(entry!(
        0x00ed_955d,
        math_c::fn_00ed955d(f64, f64, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(POW_PICKS), Input::Of(POW_PICKS)])
    .max_cases(POW_SPECIALS.len() * POW_SPECIALS.len())
    .setup(|e, case| {
        pow_special_case(
            e,
            POW_SPECIALS[case.word(0) as usize],
            POW_SPECIALS[case.word(1) as usize],
        )
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_955d,
        math_c::fn_00ed955d(f64, f64, Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1]), Input::F64])
    .setup(|e, case| {
        pow_special_case(
            e,
            POW_SPECIALS[case.word(0) as usize],
            case.f64(1).to_bits(),
        )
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
/// logarithms' denormal scales a power of two (or a denormal would scale to a denormal again) and
/// `log`'s zero still 0, like the denormal scales (or a zero would take the denormal path forever).
fn sse2_tables(e: &mut Engine, made_up: u32) {
    crte_world(e);
    if made_up != 0 {
        made_up_doubles(e, 0x010f_3000, 0x010f_e000);
        e.mem.set_u64(0x010f_c600, 0x4330_0000_0000_0000);
        e.mem.set_u64(0x010f_d410, 0x4330_0000_0000_0000);
        e.mem.set_u64(0x010f_c5f0, 0);
        e.mem.set_u64(0x010f_c5f8, 0);
    }
}

/// A core's test: the swept double over either table set.
fn core_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    sse2_tables(e, case.word(1));
    words(case.f64(0)).to_vec()
}

/// Arguments of `asin`'s reduction through `sqrt(1 - x^2)` (`00ed785e`, `|x|` from 0.865234375 up
/// to 0.99609375), which the swept doubles miss: both ends and ±0.95. Run over the made-up doubles
/// with `010f4be0` (the 1 of `1 - x^2`) 1, or the root is a NaN and so is every result.
const ASIN_NEAR_ONE: &[u64] = &[
    0x3fee_6666_6666_6666, // 0.95
    0xbfee_6666_6666_6666, // -0.95
    0x3feb_b000_0000_0000, // 0.865234375
    0xbfef_dfff_ffff_ffff, // just above -0.99609375
];

#[test]
fn mathc_asin_sse2_core() {
    Diff::new(entry!(0x00ed_773e, math_c::fn_00ed773e(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_773e, math_c::fn_00ed773e(f64) -> f64))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            sse2_tables(e, 1);
            e.mem.set_u64(0x010f_4be0, 1.0f64.to_bits());
            words(f64::from_bits(ASIN_NEAR_ONE[case.word(0) as usize])).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn mathc_acos_sse2_core() {
    Diff::new(entry!(0x00ed_9b1e, math_c::fn_00ed9b1e(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_exp_sse2_core() {
    Diff::new(entry!(0x00ed_bd6e, math_c::fn_00edbd6e(f64) -> f64))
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
    Diff::new(entry!(0x00ed_bafe, math_c::fn_00edbafe(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(core_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_log10_sse2_core() {
    Diff::new(entry!(0x00ed_d17e, math_c::fn_00edd17e(f64) -> f64))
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
    Diff::new(entry!(0x00ed_87a9, math_c::fn_00ed87a9(f64, f64) -> f64))
        .common()
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .max_cases(600)
        .setup(pow_case)
        .run()
        .assert_same();
}

#[test]
fn mathc_pow_sse2_registers() {
    Diff::new(entry!(0x00ed_8790, math_c::fn_00ed8790(f64, f64) -> f64))
        .common()
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0, 1])])
        .max_cases(56)
        .setup(pow_case)
        .run()
        .assert_same();
}
