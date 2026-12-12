//! `__fpclass`, `atan`, `asin`, `acos`, `log`, `log10`, `pow` and `exp` with their register
//! entries and x87 bodies, `_CIatan2`, `pow`'s integer test and `fmod`'s handler for two normal
//! operands (`engine_typed::crt::math_a`), each against its translation.
//!
//! The world is [`crte_world`]'s (the SSE2 bodies' pages mapped) with `log10`'s tables, the x87
//! dispatchers' descriptors ([`math_descriptors`]) and the constants the x87 bodies read
//! ([`constants`]), as the exe has them. Each one-argument entry runs under every word a caller may
//! have saved and `pow`'s under [`POW_WORDS`], so both the SSE2 and the x87 path run; a body runs
//! under the word its case sets. Where a translation calls a body, a dispatcher or an SSE2 core
//! plainly, the test lists it.

use super::*;
use engine_core::typed::OTHER_THREADS;
use engine_core::units::crt::set_x87_control_word;
use engine_typed::crt::math_a;

/// The x87 bodies' constants: the word `atan`'s and the logarithms' bodies load, `pow`'s range
/// exit's scales, bounds and factors, pi/2, `pow`'s 0.5 and +infinity, the logarithms' -infinity, and
/// what `pow`'s special-value helper and `__d_inttype` read.
fn constants(e: &mut Engine) {
    e.mem.set_u16(0x010f_2a98, 0x027f);
    for (at, value) in [
        (0x010f_2aa4, f64::MAX),
        (0x010f_2aac, f64::MIN_POSITIVE),
        (0x010f_2ab4, -1536.0),
        (0x010f_2abc, 1536.0),
        (0x010f_2ac4, f64::INFINITY),
        (0x010f_2acc, 0.0),
        (0x011c_1940, 0.5),
        (0x011c_2518, -0.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    e.mem.set_u64(0x011c_2500, 0xfff8_0000_0000_0000);
    for (at, sign_exponent, significand) in [
        (0x011c_1d0a, 0x3fffu16, 0xc90f_daa2_2168_c235u64),
        (0x011c_2730, 0x7fff, 1 << 63),
        (0x011c_273a, 0xffff, 1 << 63),
    ] {
        e.mem.set_u64(at, significand);
        e.mem.set_u16(at + 8, sign_exponent);
    }
    e.map(0x0101_1000, 0x1000);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
}

/// A setup from a function of the case: [`crte_world`], `log10`'s tables, the descriptors and
/// [`constants`], the globals from the case's last word, the words.
fn maths(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        crte_world(e);
        log10_tables(e);
        math_descriptors(e);
        constants(e);
        globals(e, case.word(case.0.len() - 1));
        f(e, case)
    }
}

/// Indexes into the tables below.
const INDEXES: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// The one-argument functions' edges: each side of 1 and -1, both zeros and the smallest
/// denormals, the infinities, NaNs with a fraction bit in only one word, signalling and quiet.
const ARGUMENTS: &[u64] = &[
    0x3fef_ffff_ffff_ffff,
    0xbfef_ffff_ffff_ffff,
    0x3ff0_0000_0000_0000,
    0xbff0_0000_0000_0000,
    0x3ff0_0000_0000_0001,
    0xbff0_0001_0000_0000,
    0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000,
    0x0000_0000_0000_0001,
    0x8000_0000_0000_0001,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x4024_0000_0000_0000,
    0x3e45_798e_e230_8c3a,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0x7ff0_0001_0000_0000,
    0xfff8_0000_0000_0001,
    0x7ff8_0000_0000_0000,
    0x7fef_ffff_ffff_ffff,
    0x0010_0000_0000_0000,
];
const ARGUMENT_INDEXES: &[u32] = INDEXES.split_at(ARGUMENTS.len()).0;

/// `pow`'s bases: each sign of 2, 0.5, 3 and 1, 10, both zeros, the smallest denormals, a huge
/// number, the infinities and NaNs.
const POW_BASES: &[u64] = &[
    0x4000_0000_0000_0000,
    0xc000_0000_0000_0000,
    0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000,
    0x4024_0000_0000_0000,
    0xc008_0000_0000_0000,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x3ff0_0000_0000_0000,
    0xbff0_0000_0000_0000,
    0x0000_0000_0000_0001,
    0x8000_0000_0000_0001,
    0x7e37_e43c_8800_759c,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0xfff8_0000_0000_0000,
];
const POW_BASE_INDEXES: &[u32] = INDEXES.split_at(POW_BASES.len()).0;

/// `pow`'s exponents: both zeros, odd and even integers of each sign, halves, a non-integer, powers
/// that overflow and underflow, one past every integer test's precision, the infinities and NaNs.
const POW_EXPONENTS: &[u64] = &[
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x3ff0_0000_0000_0000,
    0x4000_0000_0000_0000,
    0x4008_0000_0000_0000,
    0xbff0_0000_0000_0000,
    0xc000_0000_0000_0000,
    0xc008_0000_0000_0000,
    0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000,
    0x4004_0000_0000_0000,
    0x4079_0000_0000_0000,
    0xc079_0000_0000_0000,
    0x4090_cc00_0000_0000,
    0x4415_af1d_78b5_8c40,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0xfff0_0000_0001_0000,
];
const POW_EXPONENT_INDEXES: &[u32] = INDEXES.split_at(POW_EXPONENTS.len()).0;

/// The globals a body's case sets: the math-error switch and `_matherr`'s skip (the SSE2 switches
/// don't reach a body).
const BODY_GLOBALS: &[u32] = &[0, 1, 2];
/// The globals an entry's case sets: the math-error switch, and the SSE2 switch (the entries read
/// neither `SSE2_AVAILABLE` nor `__locale_changed`, and `_matherr`'s skip is the bodies').
const ENTRY_GLOBALS: &[u32] = &[0, 1, 4];
/// The globals a `pow` case sets: the switch, and the SSE2 switch.
const POW_GLOBALS: &[u32] = &[0, 1, 4];
/// The saved words a `pow` entry runs under: one of each precision and exit the x87 body's word
/// load and range exit tell apart (the plain word, the main thread's, 64 bits, the precision
/// exception unmasked, which also fails the SSE2 gate), and a rounding mode.
const POW_WORDS: &[u16] = &[0x027f, 0x007f, 0x037f, 0x005f, 0x0c7f];

fn table(values: &[u64], index: u32) -> f64 {
    f64::from_bits(values[index as usize])
}

/// The setups of this part's tests, each on a [`Diff`] its test names.
trait Cases {
    /// An entry under every word a caller may have saved: [`ARGUMENTS`] with each of
    /// [`ENTRY_GLOBALS`].
    fn entry(self, plain: &[u32]) -> Diff;
    /// A body under each of [`CONTROL_WORDS`], set by the case, with every global: [`ARGUMENTS`].
    fn body_arguments(self) -> Diff;
    /// [`Cases::body_arguments`] with the doubles of [`Input::F64`] and the sweep.
    fn body_doubles(self) -> Diff;
    /// A `pow` entry under `saved`: every base of [`POW_BASES`] to every exponent of
    /// [`POW_EXPONENTS`] with each of `globals`.
    fn pow_table(self, globals: &'static [u32], saved: &[u16]) -> Diff;
    /// A `pow` entry under [`POW_WORDS`] on the doubles of [`Input::F64`] and the sweep.
    fn pow_doubles(self) -> Diff;
}

impl Cases for Diff {
    fn entry(self, plain: &[u32]) -> Diff {
        self.common()
            .translation_calls_plainly(plain)
            .control_words(&saved_words())
            .sets_control_word()
            .inputs(&[Input::Of(ARGUMENT_INDEXES), Input::Of(ENTRY_GLOBALS)])
            .setup(maths(|_, case| {
                words(table(ARGUMENTS, case.word(0))).to_vec()
            }))
    }

    fn body_arguments(self) -> Diff {
        self.common()
            .control_words(&[OTHER_THREADS])
            .sets_control_word()
            .inputs(&[
                Input::Of(ARGUMENT_INDEXES),
                Input::Of(CONTROL_WORDS),
                Input::Of(BODY_GLOBALS),
            ])
            .max_cases(ARGUMENTS.len() * CONTROL_WORDS.len() * BODY_GLOBALS.len())
            .setup(maths(|e, case| {
                set_x87_control_word(e, case.word(1) as u16);
                body_words(table(ARGUMENTS, case.word(0)))
            }))
    }

    fn body_doubles(self) -> Diff {
        self.common()
            .control_words(&[OTHER_THREADS])
            .sets_control_word()
            .inputs(&[
                Input::F64,
                Input::Of(CONTROL_WORDS),
                Input::Of(BODY_GLOBALS),
            ])
            .float_sweep(FLOAT_SWEEP)
            .setup(maths(|e, case| {
                set_x87_control_word(e, case.word(1) as u16);
                body_words(case.f64(0))
            }))
    }

    fn pow_table(self, globals: &'static [u32], saved: &[u16]) -> Diff {
        self.common()
            .translation_calls_plainly(POW_PLAIN)
            .control_words(saved)
            .sets_control_word()
            .inputs(&[
                Input::Of(POW_BASE_INDEXES),
                Input::Of(POW_EXPONENT_INDEXES),
                Input::Of(globals),
            ])
            .max_cases(POW_BASES.len() * POW_EXPONENTS.len() * globals.len())
            .setup(maths(|_, case| {
                let mut out = words(table(POW_BASES, case.word(0))).to_vec();
                out.extend(words(table(POW_EXPONENTS, case.word(1))));
                out
            }))
    }

    fn pow_doubles(self) -> Diff {
        self.common()
            .translation_calls_plainly(POW_PLAIN)
            .control_words(POW_WORDS)
            .sets_control_word()
            .inputs(&[Input::F64, Input::F64, Input::Of(POW_GLOBALS)])
            .float_sweep(FLOAT_SWEEP)
            .setup(maths(|_, case| {
                let mut out = words(case.f64(0)).to_vec();
                out.extend(words(case.f64(1)));
                out
            }))
    }
}

/// What `pow`'s entries reach plainly in the translation: the x87 body, its integer test and its
/// two-argument error handler.
const POW_PLAIN: &[u32] = &[0x00ec_9b5d, 0x00ec_9d22, 0x00ed_2720];

/// A body's words for a double: `ZF` (the exponent all ones), `EAX` as `00ed2808` and
/// `__fload_withFB` leave it, `ST0` and the double's words.
fn body_words(x: f64) -> Vec<u32> {
    let [low, high] = words(x);
    let all_ones = high & 0x7ff0_0000 == 0x7ff0_0000;
    let eax = if all_ones { high } else { high & 0x7ff0_0000 };
    vec![u32::from(all_ones), eax, low, high, low, high]
}

#[test]
fn fpclass() {
    Diff::new(entry!(0x00ec_75e5, math_a::fpclass(f64) -> u32))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(maths(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn atan() {
    Diff::new(entry!(0x00ec_9010, math_a::atan(f64) -> f64))
        .entry(&[0x00ec_90a8, 0x00ed_5d9e])
        .run()
        .assert_same();
}

#[test]
fn ci_atan() {
    Diff::new(entry!(0x00ec_9050, math_a::ci_atan(f64) -> f64))
        .entry(&[0x00ec_90a8, 0x00ed_5d9e])
        .run()
        .assert_same();
}

#[test]
fn atan_body() {
    Diff::new(entry!(0x00ec_90a8, math_a::atan_body(bool, u32, f64, u32, u32) -> f64))
        .body_arguments()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_90a8, math_a::atan_body(bool, u32, f64, u32, u32) -> f64))
        .body_doubles()
        .run()
        .assert_same();
}

/// Two normal doubles from a case's: each one as it is when normal, else 1.75 (`fmod`'s
/// dispatcher sends nothing else here).
fn normal(x: f64) -> f64 {
    if x.is_normal() {
        x
    } else {
        1.75
    }
}

/// `fmod`'s handler with the Pentium flaw flag at 0 (`FPREM`) and at 1 (`00ed6cfc`, a function on
/// the register stack on both sides).
#[test]
fn fmod_finite() {
    Diff::new(entry!(0x00ec_9144, math_a::fmod_finite(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0, 1])])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            fdiv_data(e);
            e.mem.set_u32(0x0126_fd94, case.word(2));
            let mut out = words(normal(case.f64(0))).to_vec();
            out.extend(words(normal(case.f64(1))));
            out
        })
        .run()
        .assert_same();
}

#[test]
fn asin() {
    Diff::new(entry!(0x00ec_9610, math_a::asin(f64) -> f64))
        .entry(&[0x00ec_96a8, 0x00ed_773e])
        .run()
        .assert_same();
}

#[test]
fn asin_body() {
    Diff::new(entry!(0x00ec_96a8, math_a::asin_body(bool, u32, f64, u32, u32) -> f64))
        .body_arguments()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_96a8, math_a::asin_body(bool, u32, f64, u32, u32) -> f64))
        .body_doubles()
        .run()
        .assert_same();
}

/// `_CIatan2` hands its two registers to `__cintrindisp2` with `atan2`'s descriptor.
#[test]
fn ci_atan2() {
    Diff::new(entry!(0x00ec_976a, math_a::ci_atan2(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0])])
        .setup(maths(|e, case| {
            crte_atan2_descriptor(e);
            let mut out = words(case.f64(0)).to_vec();
            out.extend(words(case.f64(1)));
            out
        }))
        .run()
        .assert_same();
}

/// `pow`'s table with each math-error switch under [`POW_WORDS`], then on the SSE2 path, then the
/// doubles.
#[test]
fn pow() {
    Diff::new(entry!(0x00ec_9ac0, math_a::pow(f64, f64) -> f64))
        .pow_table(&[0, 1], POW_WORDS)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_9ac0, math_a::pow(f64, f64) -> f64))
        .pow_table(&[4], &[OTHER_THREADS])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_9ac0, math_a::pow(f64, f64) -> f64))
        .pow_doubles()
        .run()
        .assert_same();
}

#[test]
fn ci_pow() {
    Diff::new(entry!(0x00ec_9b00, math_a::ci_pow(f64, f64) -> f64))
        .pow_doubles()
        .run()
        .assert_same();
}

/// `pow`'s body as `_CIpow` reaches it (`EAX` the exponent's high word), under each of
/// [`CONTROL_WORDS`] set by the case.
#[test]
fn pow_body() {
    Diff::new(entry!(
        0x00ec_9b5d,
        math_a::pow_body(u32, f64, u32, f64, f64) -> f64
    ))
    .common()
    .translation_calls_plainly(&[0x00ec_9d22, 0x00ed_2720])
    .control_words(&[OTHER_THREADS])
    .sets_control_word()
    .inputs(&[
        Input::Of(POW_BASE_INDEXES),
        Input::Of(POW_EXPONENT_INDEXES),
        Input::Of(CONTROL_WORDS),
        Input::Of(&[0, 1]),
    ])
    .max_cases(800)
    .setup(maths(|e, case| {
        set_x87_control_word(e, case.word(2) as u16);
        let [x_low, x_high] = words(table(POW_BASES, case.word(0)));
        let [y_low, y_high] = words(table(POW_EXPONENTS, case.word(1)));
        vec![y_high, y_low, y_high, 0, x_low, x_high, y_low, y_high]
    }))
    .run()
    .assert_same();
}

/// `pow`'s integer test under every rounding mode: [`POW_EXPONENTS`], then the doubles of
/// [`Input::F64`] and the sweep.
#[test]
fn integer_kind() {
    Diff::new(entry!(0x00ec_9d22, math_a::integer_kind(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::Of(POW_EXPONENT_INDEXES), Input::Of(&[0])])
        .setup(maths(|_, case| {
            words(table(POW_EXPONENTS, case.word(0))).to_vec()
        }))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_9d22, math_a::integer_kind(f64) -> u32))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(&[0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(maths(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn acos() {
    Diff::new(entry!(0x00ec_a190, math_a::acos(f64) -> f64))
        .entry(&[0x00ec_a228, 0x00ed_9b1e])
        .run()
        .assert_same();
}

#[test]
fn region_acos_and_normalized_vector_use_the_real_crt() {
    use engine_typed::forms::{region, FORMS};
    const ROUNDING_BY_THREAD: [u16; 2] = [engine_core::typed::MAIN_THREAD, OTHER_THREADS];
    const REGION_ARGUMENTS: &[u32] = &[
        0,
        0x8000_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x3f80_0001,
        0x3eaa_aaab,
        0x7f80_0000,
        0xff80_0001,
    ];
    let setup = |vector| {
        maths(move |e, case| {
            const UNITIZE: u32 = 0x0045_7910;
            e.register(UNITIZE, |e, a| {
                let z = e.mem.f32(a[0] + 8);
                e.mem.set_f32(a[0], -0.375);
                e.mem.set_f32(a[0] + 4, 0.625);
                e.mem.set_f32(a[0] + 8, z);
                1.234_567_890_123f64.into_ret()
            });
            if vector {
                vec![(-2.75f32).to_bits(), 4.125f32.to_bits(), case.word(0)]
            } else {
                vec![case.word(0)]
            }
        })
    };
    Diff::new(entry!(0x004f_6e40, region::float_acos(f32) -> f32))
        .common()
        .family(&FORMS)
        .translation_calls_plainly(&[0x00ec_a228, 0x00ed_9b1e])
        .control_words(&ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .inputs(&[Input::Of(REGION_ARGUMENTS), Input::Of(ENTRY_GLOBALS)])
        .setup(setup(false))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6e00, region::vector_angle(f32, f32, f32) -> f32))
        .common()
        .family(&FORMS)
        .translation_calls_plainly(&[0x00ec_a228, 0x00ed_9b1e])
        .control_words(&ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .inputs(&[Input::Of(REGION_ARGUMENTS), Input::Of(ENTRY_GLOBALS)])
        .setup(setup(true))
        .run()
        .assert_same();
}

#[test]
fn ci_acos() {
    Diff::new(entry!(0x00ec_a1d0, math_a::ci_acos(f64) -> f64))
        .entry(&[0x00ec_a228, 0x00ed_9b1e])
        .run()
        .assert_same();
}

#[test]
fn acos_body() {
    Diff::new(entry!(0x00ec_a228, math_a::acos_body(bool, u32, f64, u32, u32) -> f64))
        .body_arguments()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_a228, math_a::acos_body(bool, u32, f64, u32, u32) -> f64))
        .body_doubles()
        .run()
        .assert_same();
}

#[test]
fn log() {
    Diff::new(entry!(0x00ec_a920, math_a::log(f64) -> f64))
        .entry(&[0x00ec_a9b8, 0x00ed_bafe])
        .run()
        .assert_same();
}

#[test]
fn ci_log() {
    Diff::new(entry!(0x00ec_a960, math_a::ci_log(f64) -> f64))
        .entry(&[0x00ec_a9b8, 0x00ed_bafe])
        .run()
        .assert_same();
}

#[test]
fn log_body() {
    Diff::new(entry!(0x00ec_a9b8, math_a::log_body(bool, u32, f64, u32, u32) -> f64))
        .body_arguments()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_a9b8, math_a::log_body(bool, u32, f64, u32, u32) -> f64))
        .body_doubles()
        .run()
        .assert_same();
}

/// `exp` goes to `__ctrandisp1`.
#[test]
fn exp() {
    Diff::new(entry!(0x00ec_ae30, math_a::exp(f64) -> f64))
        .entry(&[0x00ed_bd6e])
        .run()
        .assert_same();
}

/// `_CIexp` goes to `__cintrindisp1`.
#[test]
fn ci_exp() {
    Diff::new(entry!(0x00ec_ae6c, math_a::ci_exp(f64) -> f64))
        .entry(&[0x00ed_bd6e])
        .run()
        .assert_same();
}

#[test]
fn log10() {
    Diff::new(entry!(0x00ec_bc80, math_a::log10(f64) -> f64))
        .entry(&[0x00ec_bd18])
        .run()
        .assert_same();
}

#[test]
fn ci_log10() {
    Diff::new(entry!(0x00ec_bcc0, math_a::ci_log10(f64) -> f64))
        .entry(&[0x00ec_bd18, 0x00ed_d17e])
        .run()
        .assert_same();
}

#[test]
fn log10_body() {
    Diff::new(entry!(0x00ec_bd18, math_a::log10_body(bool, u32, f64, u32, u32) -> f64))
        .body_arguments()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_bd18, math_a::log10_body(bool, u32, f64, u32, u32) -> f64))
        .body_doubles()
        .run()
        .assert_same();
}
