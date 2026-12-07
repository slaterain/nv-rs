//! `cos`, `sin` and `tan` (`engine_typed::crt::trig`): each register and stack entry, stack loader,
//! x87 body, SSE2 body and SSE2 core against its translation.
//!
//! Beyond the family's world: the SSE2 cores' constants and tables (`010f8000..010fd000`) filled
//! with moderate doubles of both signs from a fixed seed (not the exe's: any values tell a wrong
//! slot or index apart), the control word the x87 bodies load, and a modulus for `FPREM1` (not the
//! exe's: any large extended value). Each case is an argument and three switches: the math-error
//! switch, `__use_sse2_mathfcns`, and the x87 bodies' word (`0x027f` or one rounding toward zero).
//! The arguments reach every path: the cores' main paths (fixed values at their ends and spread
//! ones), their tiny, denormal and zero arguments, the large ones they hand to the x87 path, the x87
//! path's operands out of range (`FPREM1`), the infinities and the NaNs.

use super::*;
use engine_core::x87::X87Ext;
use engine_typed::crt::trig;

/// The SSE2 cores' constants and tables, all inside this range.
const SSE_DATA: u32 = 0x010f_8000;
const SSE_DATA_LEN: u32 = 0x5000;
/// The x87 bodies' control word and the modulus `FPREM1` reduces by.
const BODY_CONTROL_WORD: u32 = 0x010f_2a98;
const REDUCTION_MODULUS: u32 = 0x010f_2a9a;

/// The fixed arguments, by their bits.
const FIXED: &[u64] = &[
    0x3fe0_0000_0000_0000, // 0.5
    0xbff4_0000_0000_0000, // -1.25
    0x4059_0000_0000_0000, // 100
    0x40c3_8800_0000_0000, // 10000: the sine and cosine main path
    0x40f5_ffff_ffff_ffff, // the top of the sine and cosine main path
    0xc0f6_0000_0000_0000, // just above it: to the x87 path
    0x40c8_ffff_ffff_ffff, // the top of the tangent's main path
    0x40c9_0000_0000_0000, // just above it
    0x3820_0000_0000_0000, // the bottom of the tangent's main path
    0x381f_ffff_ffff_ffff, // just below it: the tangent's tiny path
    0x3030_0000_0000_0000, // the bottom of the sine and cosine main path
    0x302f_ffff_ffff_ffff, // just below it: their tiny path
    0x0000_0000_0000_0001, // the smallest denormal
    0x8000_0000_0000_0000, // -0
    0x0000_0000_0000_0000, // 0
    0x43e0_0000_0000_0000, // 2^63: out of the x87 range
    0xc415_af1d_78b5_8c40, // -3e19
    0x7e37_e43c_8800_759c, // 1e300
    0x7ff0_0000_0000_0000, // infinity
    0xfff0_0000_0000_0000, // -infinity
    0x7ff8_0000_0000_0000, // a quiet NaN
    0x7ff0_0000_0000_0001, // a signalling NaN
    0xfff8_0000_0012_3456, // a negative NaN with a payload
];

/// Spread arguments after the fixed ones: exponents from 2^-31 to 2^16, random fractions and signs.
const SPREAD: u32 = 24;

/// Switches per argument: the error switch, the SSE2 routines, the bodies' word.
const SWITCHES: u32 = 8;

const CASE_COUNT: usize = (FIXED.len() + SPREAD as usize) * SWITCHES as usize;
static CASES: [u32; CASE_COUNT] = indexes();

/// A xorshift step.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// The argument of a case: a fixed one, or a spread one from its index.
fn argument(case: u32) -> f64 {
    let index = (case / SWITCHES) as usize;
    if let Some(bits) = FIXED.get(index) {
        return f64::from_bits(*bits);
    }
    let mut state = 0x9e37_79b9_7f4a_7c15 ^ index as u64;
    let exponent = 0x3e0 + next(&mut state) % 0x30;
    let fraction = next(&mut state) & 0x000f_ffff_ffff_ffff;
    let sign = next(&mut state) & (1 << 63);
    f64::from_bits(sign | exponent << 52 | fraction)
}

/// The world of a case: the family's, the SSE2 data, the bodies' word and modulus, and the switches.
fn trig_world(e: &mut Engine, case: u32) {
    world(e);
    let switches = case % SWITCHES;
    globals(e, (switches & 1) | (switches & 2) << 1);
    e.map(SSE_DATA, SSE_DATA_LEN);
    let mut state = 0x0123_4567_89ab_cdef;
    for at in (SSE_DATA..SSE_DATA + SSE_DATA_LEN).step_by(8) {
        let exponent = 0x3fb + next(&mut state) % 8;
        let fraction = next(&mut state) & 0x000f_ffff_ffff_ffff;
        let sign = next(&mut state) & (1 << 63);
        e.mem.set_u64(at, sign | exponent << 52 | fraction);
    }
    let word = if switches & 4 != 0 { 0x0e7f } else { 0x027f };
    e.mem.set_u16(BODY_CONTROL_WORD, word);
    let modulus = X87Ext::from_parts(0x403d, 0xb000_0000_0000_0001);
    e.mem.write(REDUCTION_MODULUS, &modulus.0);
}

/// What the trig tests add to the family's comparison.
trait TrigDiff {
    /// An entry, loader, SSE2 body or core: the argument's two words.
    fn one_double(self) -> Diff;
    /// An x87 body: `ZF` and `EAX` as `00ed2808` leaves them for the double, `ST0` and the double.
    fn x87_body(self) -> Diff;
}

impl TrigDiff for Diff {
    fn one_double(self) -> Diff {
        self.common()
            .sets_control_word()
            .inputs(&[Input::Of(&CASES)])
            .max_cases(CASE_COUNT)
            .setup(|e, case| {
                trig_world(e, case.word(0));
                words(argument(case.word(0))).to_vec()
            })
    }

    fn x87_body(self) -> Diff {
        self.common()
            .sets_control_word()
            .inputs(&[Input::Of(&CASES)])
            .max_cases(CASE_COUNT)
            .setup(|e, case| {
                trig_world(e, case.word(0));
                let [low, high] = words(argument(case.word(0)));
                let all_ones = high & 0x7ff0_0000 == 0x7ff0_0000;
                let eax = if all_ones { high } else { high & 0x7ff0_0000 };
                vec![u32::from(all_ones), eax, low, high, low, high]
            })
    }
}

#[test]
fn trig_ci_cos() {
    Diff::new(entry!(0x00ec_9f70, trig::ci_cos(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_ci_sin() {
    Diff::new(entry!(0x00ec_a0a0, trig::ci_sin(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_ci_tan() {
    Diff::new(entry!(0x00ec_a5d0, trig::ci_tan(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_cos() {
    Diff::new(entry!(0x00ec_9f30, trig::cos(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_sin() {
    Diff::new(entry!(0x00ec_a060, trig::sin(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_tan() {
    Diff::new(entry!(0x00ec_a590, trig::tan(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_cos_x87_stack() {
    Diff::new(entry!(
        0x00ec_9fbf,
        trig::cos_x87_stack(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_sin_x87_stack() {
    Diff::new(entry!(
        0x00ec_a0ef,
        trig::sin_x87_stack(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_tan_x87_stack() {
    Diff::new(entry!(
        0x00ec_a61f,
        trig::tan_x87_stack(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_cos_x87() {
    Diff::new(entry!(
        0x00ec_9fc8,
        trig::cos_x87(bool, u32, f64, u32, u32) -> f64
    ))
    .x87_body()
    .run()
    .assert_same();
}

#[test]
fn trig_sin_x87() {
    Diff::new(entry!(
        0x00ec_a0f8,
        trig::sin_x87(bool, u32, f64, u32, u32) -> f64
    ))
    .x87_body()
    .run()
    .assert_same();
}

#[test]
fn trig_tan_x87() {
    Diff::new(entry!(
        0x00ec_a628,
        trig::tan_x87(bool, u32, f64, u32, u32) -> f64
    ))
    .x87_body()
    .run()
    .assert_same();
}

#[test]
fn trig_ci_cos_sse2() {
    Diff::new(entry!(
        0x00ed_9780,
        trig::ci_cos_sse2(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_ci_sin_sse2() {
    Diff::new(entry!(
        0x00ed_9930,
        trig::ci_sin_sse2(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_ci_tan_sse2() {
    Diff::new(entry!(
        0x00ed_b880,
        trig::ci_tan_sse2(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_cos_sse2() {
    Diff::new(entry!(0x00ed_9798, trig::cos_sse2(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_sin_sse2() {
    Diff::new(entry!(0x00ed_9948, trig::sin_sse2(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_tan_sse2() {
    Diff::new(entry!(0x00ed_b898, trig::tan_sse2(f64) -> f64))
        .one_double()
        .run()
        .assert_same();
}

#[test]
fn trig_cos_sse2_core() {
    Diff::new(entry!(
        0x00ed_979e,
        trig::cos_sse2_core(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_sin_sse2_core() {
    Diff::new(entry!(
        0x00ed_994e,
        trig::sin_sse2_core(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}

#[test]
fn trig_tan_sse2_core() {
    Diff::new(entry!(
        0x00ed_b89e,
        trig::tan_sse2_core(f64) -> f64
    ))
    .one_double()
    .run()
    .assert_same();
}
