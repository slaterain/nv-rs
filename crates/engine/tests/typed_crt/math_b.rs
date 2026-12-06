//! The x87 maths machinery of `engine_typed::crt::math_b` against its translation: the SSE2
//! switches' start-up, `floor`'s x87 body and the error reports, `___libm_error_support`, `atan`'s
//! SSE2 core, the x87 bodies' `2^x` and exits, and the two-operand dispatch with its handlers.
//!
//! What stands in, beyond the family's world: the platform's `ID` flag test and `CPUID` leaves,
//! each logging its words, and a user `_matherr` that logs the `_exception` it is given and
//! answers the case's word. The exe's constants these read are written where the exe has them;
//! `atan`'s polynomial pairs and table rows are made up, each different.

use super::*;
use engine_typed::crt::math_b;

const FMOD_DESCRIPTOR: u32 = 0x011c_18e0;
const ATAN2_DESCRIPTOR: u32 = 0x011c_26a0;
/// Where a test's own descriptor goes.
const DESCRIPTOR: u32 = OUT + 0x200;
/// A user `_matherr`, whose encoded pointer `01270a68` holds.
const USER_MATHERR: u32 = 0x0700_0000;
/// The name pointer the exits are given.
const NAME: u32 = 0x011c_1740;

/// What these read beyond [`world`]: the dispatch's tables and the tail's constants
/// ([`math_descriptors`], [`crte_atan2_descriptor`]), the extended half pi, the range exit's and
/// `atan`'s constants, the double `floor`'s x87 body adds, `_umatherr`'s names for `floor` (0xb)
/// and `fabs` (0x15) with a null name for 0x16, and a user `_matherr` at [`USER_MATHERR`] that logs
/// the `_exception`, flips a bit of its result and answers the word at `OUT + 0x1f0`.
fn mathb_constants(e: &mut Engine) {
    math_descriptors(e);
    crte_atan2_descriptor(e);
    e.mem.write(
        0x011c_1d0a,
        &[0x35, 0xc2, 0x68, 0x21, 0xa2, 0xda, 0x0f, 0xc9, 0xff, 0x3f],
    );
    e.map(0x010f_f000, 0x5000);
    for (at, value) in [
        (0x010f_2aa4u32, f64::MAX),
        (0x010f_2aac, f64::MIN_POSITIVE),
        (0x010f_2ab4, -1536.0),
        (0x010f_2abc, 1536.0),
        (0x010f_2ac4, f64::INFINITY),
        (0x010f_2acc, 0.0),
        (0x0101_2070, 1.0),
        (0x010f_32b0, std::f64::consts::FRAC_PI_2),
        (0x010f_32b8, -std::f64::consts::FRAC_PI_2),
        (0x010f_3388, 0.0),
        (0x010f_3390, -1.0),
        (0x010f_3398, 1.0),
        (0x010f_33a0, 8.0),
        (0x010f_33a8, 8.0),
        (0x010f_33b0, 0.375),
        (0x010f_33b8, 0.031_25),
        (0x010f_33c0, f64::from_bits(0x3e40_0000_0000_0000)),
        (0x010f_33c8, f64::from_bits(0x434d_0296_7c31_cdb5)),
        (0x010f_33d0, f64::MIN_POSITIVE),
        (0x010f_33d8, f64::from_bits(0x0200_0000_0000_0000)),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    e.mem.set_u64(0x010f_32a0, 0x7fff_ffff_ffff_ffff);
    e.mem.set_u64(0x010f_32a8, 0x7fff_ffff_ffff_ffff);
    e.mem.set_u64(0x010f_3290, f64::INFINITY.to_bits());
    e.mem.set_u64(0x010f_3380, 0x0004_0201);
    for (i, at) in (1u32..).zip((0x010f_32c0u32..=0x010f_3370).step_by(0x10)) {
        let k = f64::from(i);
        e.mem.set_u64(at, (1.0 / (2.0 * k + 1.0)).to_bits());
        e.mem.set_u64(at + 8, (-1.0 / (3.0 * k + 2.0)).to_bits());
    }
    for row in 0..=0x300u32 {
        let at = 0x010f_f040 + 24 * row;
        let r = f64::from(row);
        e.mem.set_u64(at, (r / 512.0 + 0.25).to_bits());
        e.mem.set_u64(at + 8, (r * 1e-18).to_bits());
        e.mem.set_u64(at + 0x10, (0.5 + r / 64.0).to_bits());
    }
    for (code, name) in [(0xbu32, PAGE + 0x10), (0x15, PAGE + 0x20), (0x16, 0)] {
        let at = 0x011c_2410 + 8 * (code - 0xb);
        e.mem.set_u32(at, code);
        e.mem.set_u32(at + 4, name);
    }
    e.mem.set_u32(0x0127_0a68, USER_MATHERR);
    e.register(USER_MATHERR, |e, a| {
        for i in 0..8 {
            let w = e.mem.u32(a[0] + 4 * i);
            log(e, 0x0a68, w);
        }
        let v = e.mem.u64(a[0] + 0x18) ^ 2;
        e.mem.set_u64(a[0] + 0x18, v);
        ret(e.mem.u32(OUT + 0x1f0))
    });
}

/// [`world`] and [`mathb_constants`].
fn mathb_world(e: &mut Engine) {
    world(e);
    mathb_constants(e);
}

/// [`with`] on [`mathb_world`].
fn mathb_with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    with(move |e, case| {
        mathb_constants(e);
        f(e, case)
    })
}

/// The words of doubles, in order.
fn doubles(values: &[f64]) -> Vec<u32> {
    values.iter().flat_map(|&x| words(x)).collect()
}

// ---- The SSE2 switches ----

/// The platform's answers: the `ID` test's change (`OUT + 0x1e0`) and leaf 1's `EDX`
/// (`OUT + 0x1e4`); each leaf writes its words (leaf 0 made-up ones), and every test logs.
fn cpuid_platform(e: &mut Engine, change: u32, edx: u32) {
    e.mem.set_u32(OUT + 0x1e0, change);
    e.mem.set_u32(OUT + 0x1e4, edx);
    e.register(0x00ed_193c, |e, _| {
        log(e, 0x193c, 0);
        ret(e.mem.u32(OUT + 0x1e0))
    });
    e.register(0x00ed_1951, |e, a| {
        log(e, 0x1951, a[0]);
        for (i, w) in (0u32..).zip([0xd, 0x756e_6547, 0x6c65_746e, 0x4965_6e69]) {
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(0)
    });
    e.register(0x00ed_1964, |e, a| {
        log(e, 0x1964, a[0]);
        let edx = e.mem.u32(OUT + 0x1e4);
        for (i, w) in (0u32..).zip([0x0001_06a5, 0x0010_0800, 0x0098_e3bd, edx]) {
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(0)
    });
}

const ID_CHANGES: &[u32] = &[0x0020_0000, 0, 0xffe0_0000];
const LEAF_1_EDX: &[u32] = &[0xbfeb_fbff, 0xbbeb_fbff, 0, 0x0400_0000];

#[test]
fn mathb_os_sse_probe() {
    Diff::new(entry!(0x00ed_18d7, math_b::os_sse_probe() -> u32))
        .common()
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn mathb_get_sse2_info() {
    Diff::new(entry!(0x00ed_1927, math_b::get_sse2_info() -> u32))
        .common()
        .inputs(&[Input::Of(ID_CHANGES), Input::Of(LEAF_1_EDX)])
        .setup(|e, case| {
            world(e);
            cpuid_platform(e, case.word(0), case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn mathb_init_sse2_available() {
    Diff::new(entry!(0x00ed_1989, math_b::init_sse2_available() -> u32))
        .common()
        .inputs(&[
            Input::Of(ID_CHANGES),
            Input::Of(LEAF_1_EDX),
            Input::Of(GLOBALS),
        ])
        .setup(with(|e, case| {
            cpuid_platform(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn mathb_init_use_sse2_mathfcns() {
    Diff::new(entry!(0x00ed_454f, math_b::init_use_sse2_mathfcns() -> u32))
        .common()
        .inputs(&[
            Input::Of(ID_CHANGES),
            Input::Of(LEAF_1_EDX),
            Input::Of(GLOBALS),
        ])
        .setup(with(|e, case| {
            cpuid_platform(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

// ---- The dispatch ----

/// `__cintrindisp2` for `fmod` and `atan2`, every pair of the doubles' classes, under every saved
/// word, with the error switch and `_matherr`'s skip each on and off.
#[test]
fn mathb_cintrindisp2() {
    Diff::new(entry!(0x00ed_6070, math_b::cintrindisp2(u32, f64, f64) -> f64))
        .common()
        .sets_control_word()
        .control_words(&saved_words())
        .inputs(&[
            Input::Of(&[ATAN2_DESCRIPTOR, FMOD_DESCRIPTOR]),
            Input::F64,
            Input::F64,
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(400)
        .float_sweep(FLOAT_SWEEP)
        .setup(mathb_with(|_, case| {
            let mut w = vec![case.word(0)];
            w.extend(doubles(&[case.f64(1), case.f64(2)]));
            w
        }))
        .run()
        .assert_same();
}

/// Doubles at the edges of `atan2`'s result range: a tiny quotient (an underflow the tail scales),
/// one past the largest double's reach, zeros and infinities of both signs.
const ATAN2_EDGES: &[u64] = &[
    0x0000_0000_0000_0001,
    0x8000_0000_0000_0003,
    0x0010_0000_0000_0000,
    0x7fef_ffff_ffff_ffff,
    0xffef_ffff_ffff_ffff,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x3ff0_0000_0000_0000,
    0xc000_0000_0000_0000,
];

#[test]
fn mathb_cintrindisp2_edges() {
    let indexes: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    Diff::new(entry!(0x00ed_6070, math_b::cintrindisp2(u32, f64, f64) -> f64))
        .common()
        .sets_control_word()
        .control_words(&[0x027f, 0x007f, 0x005f, 0x0c7f])
        .inputs(&[
            Input::Of(&[ATAN2_DESCRIPTOR, FMOD_DESCRIPTOR]),
            Input::Of(indexes),
            Input::Of(indexes),
            Input::Of(&[0, 2]),
        ])
        .max_cases(500)
        .setup(mathb_with(|_, case| {
            let y = f64::from_bits(ATAN2_EDGES[case.word(1) as usize]);
            let x = f64::from_bits(ATAN2_EDGES[case.word(2) as usize]);
            let mut w = vec![case.word(0)];
            w.extend(doubles(&[y, x]));
            w
        }))
        .run()
        .assert_same();
}

/// The translation of `__trandisp2`'s dispatch: the registered `__cintrindisp2`, whose dispatch
/// half is the function under test.
fn mathb_trandisp2_reference(e: &mut Engine, descriptor: u32, st1: f64, st0: f64) -> f64 {
    engine_core::units::crt::math::cintrindisp2(e, descriptor, st1, st0)
}

/// `__trandisp2` with every class going to one handler that leaves the error kind at 0, so the
/// reference's tail reports nothing under words that mask the precision exception.
#[test]
fn mathb_trandisp2() {
    Diff::new(entry!(0x00ed_25b7, math_b::trandisp2(u32, f64, f64) -> f64))
        .common()
        .translation(entry!(0x00ed_25b7, mathb_trandisp2_reference(u32, f64, f64) -> f64).1)
        .control_words(CRTA_WORDS)
        .inputs(&[
            Input::Of(&[0x16, 5, 0x10]),
            Input::Of(&[0x00ec_9144, 0x00ed_2654, 0x00ed_7d15, 0x00ed_7d38]),
            Input::F64,
            Input::F64,
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            mathb_world(e);
            globals(e, 0);
            e.mem.set_u8(DESCRIPTOR + 0xd, 2);
            e.mem.set_u8(DESCRIPTOR + 0xe, case.word(0) as u8);
            for i in 0..16 {
                e.mem.set_u32(DESCRIPTOR + 0x10 + 4 * i, case.word(1));
            }
            let mut w = vec![DESCRIPTOR];
            w.extend(doubles(&[case.f64(2), case.f64(3)]));
            w
        })
        .run()
        .assert_same();
}

/// NaNs of each kind and sign, with payloads, and a few numbers, by index.
const NANS: &[u64] = &[
    0x7ff8_0000_0000_0000,
    0xfff8_0000_0000_0000,
    0x7ff8_0000_0012_3456,
    0xffff_ffff_ffff_ffff,
    0x7ff0_0000_0000_0001,
    0xfff4_0000_0000_0000,
    0x7ff0_0000_8000_0000,
    0x7ff0_0000_0000_0000,
    0x3ff0_0000_0000_0000,
    0x8000_0000_0000_0000,
];
const NAN_INDEXES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

fn nan(case: &Case, i: usize) -> f64 {
    f64::from_bits(NANS[case.word(i) as usize])
}

#[test]
fn mathb_nan_plus_one() {
    Diff::new(entry!(0x00ed_2662, math_b::nan_plus_one(f64) -> math::EaxSt0))
        .common()
        .inputs(&[Input::Of(NAN_INDEXES)])
        .setup(mathb_with(|_, case| doubles(&[nan(case, 0)])))
        .run()
        .assert_same();
}

#[test]
fn mathb_nan_sum_swapped() {
    Diff::new(entry!(0x00ed_268d, math_b::nan_sum_swapped(f64, f64) -> math::EaxSt0))
        .common()
        .inputs(&[Input::Of(NAN_INDEXES), Input::Of(NAN_INDEXES)])
        .max_cases(100)
        .setup(mathb_with(|_, case| doubles(&[nan(case, 0), nan(case, 1)])))
        .run()
        .assert_same();
}

#[test]
fn mathb_nan_sum() {
    Diff::new(entry!(0x00ed_268f, math_b::nan_sum(f64, f64) -> math::EaxSt0))
        .common()
        .inputs(&[Input::Of(NAN_INDEXES), Input::Of(NAN_INDEXES)])
        .max_cases(100)
        .setup(mathb_with(|_, case| doubles(&[nan(case, 0), nan(case, 1)])))
        .run()
        .assert_same();
}

#[test]
fn mathb_nan_sum_both() {
    Diff::new(entry!(0x00ed_26b7, math_b::nan_sum_both(f64, f64) -> math::EaxSt0))
        .common()
        .inputs(&[Input::Of(NAN_INDEXES), Input::Of(NAN_INDEXES)])
        .max_cases(100)
        .setup(mathb_with(|_, case| doubles(&[nan(case, 0), nan(case, 1)])))
        .run()
        .assert_same();
}

/// Error kinds before a tail: none, types, and the bytes either side of the signed boundary.
const KINDS: &[u32] = &[0, 1, 7, 0x7f, 0x80, 0xfe, 0xff, 0x100, 0x1_0003];

#[test]
fn mathb_pop_two_indefinite() {
    Diff::new(entry!(
        0x00ed_26f6,
        math_b::pop_two_indefinite(u32, f64, f64) -> math::EaxSt0
    ))
    .common()
    .inputs(&[Input::Of(KINDS), Input::F64, Input::F64])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        mathb_world(e);
        let mut w = vec![case.word(0)];
        w.extend(doubles(&[case.f64(1), case.f64(2)]));
        w
    })
    .run()
    .assert_same();
}

#[test]
fn mathb_pop_indefinite() {
    Diff::new(entry!(
        0x00ed_26f8,
        math_b::pop_indefinite(u32, f64) -> math::EaxSt0
    ))
    .common()
    .inputs(&[Input::Of(KINDS), Input::F64])
    .setup(|e, case| {
        mathb_world(e);
        let mut w = vec![case.word(0)];
        w.extend(doubles(&[case.f64(1)]));
        w
    })
    .run()
    .assert_same();
}

#[test]
fn mathb_kind_one() {
    Diff::new(entry!(0x00ed_2709, math_b::kind_one() -> u32))
        .common()
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The x87 bodies' helpers and exits ----

/// `2^x` under every rounding mode and precision a saved word has.
#[test]
fn mathb_two_to_st0() {
    Diff::new(entry!(0x00ed_2780, math_b::two_to_st0(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            mathb_world(e);
            doubles(&[case.f64(0)])
        })
        .run()
        .assert_same();
}

#[test]
fn mathb_fast_exit() {
    Diff::new(entry!(0x00ed_281e, math_b::fast_exit(f64, u32) -> f64))
        .common()
        .sets_control_word()
        .inputs(&[Input::F64, Input::Of(CONTROL_WORDS)])
        .setup(mathb_with(|_, case| {
            let mut w = doubles(&[case.f64(0)]);
            w.push(case.word(1) | 0x1234_0000);
            w
        }))
        .run()
        .assert_same();
}

/// Results for the range exit: underflowed (zero, denormals, the smallest normal), overflowed
/// (infinities, a NaN), and numbers.
const RANGE_RESULTS: &[u64] = &[
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x0000_0000_0000_0001,
    0x800f_ffff_ffff_ffff,
    0x0010_0000_0000_0000,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x3ff8_0000_0000_0000,
    0x7fef_ffff_ffff_ffff,
];

/// `00ed2869` for `pow`'s operation (the two-argument report) and two others, every saved word,
/// `_matherr` asked and skipped.
#[test]
fn mathb_range_exit() {
    Diff::new(entry!(
        0x00ed_2869,
        math_b::range_exit(u32, u32, f64, u32, u32, f64, f64) -> f64
    ))
    .common()
    .translation_calls_plainly(&[0x00ed_2737, 0x00ed_2720])
    .sets_control_word()
    .inputs(&[
        Input::Of(&[0x1d, 5, 0x10]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(CONTROL_WORDS),
        Input::F64,
        Input::Of(&[0, 2]),
    ])
    .max_cases(300)
    .float_sweep(FLOAT_SWEEP)
    .setup(mathb_with(|_, case| {
        let result = f64::from_bits(RANGE_RESULTS[case.word(1) as usize]);
        let mut w = vec![NAME, case.word(0)];
        w.extend(doubles(&[result]));
        w.extend([case.word(2), 0x00ec_9bd5]);
        w.extend(doubles(&[case.f64(3), -0.75]));
        w
    }))
    .run()
    .assert_same();
}

/// The range exit on swept results, every saved word.
#[test]
fn mathb_range_exit_swept() {
    Diff::new(entry!(
        0x00ed_2869,
        math_b::range_exit(u32, u32, f64, u32, u32, f64, f64) -> f64
    ))
    .common()
    .translation_calls_plainly(&[0x00ed_2737, 0x00ed_2720])
    .sets_control_word()
    .inputs(&[
        Input::Of(&[0x1d, 5]),
        Input::F64,
        Input::Of(CONTROL_WORDS),
        Input::F64,
        Input::Of(&[0]),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(mathb_with(|_, case| {
        let mut w = vec![NAME, case.word(0)];
        w.extend(doubles(&[case.f64(1)]));
        w.extend([case.word(2), 0]);
        w.extend(doubles(&[case.f64(3), 2.5]));
        w
    }))
    .run()
    .assert_same();
}

#[test]
fn mathb_start_two_arg_error_handling() {
    Diff::new(entry!(
        0x00ed_2720,
        math_b::start_two_arg_error_handling(u32, u32, u32, f64, u32, u32, f64, f64) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[
        Input::Of(&[8, 1, 2, 3, 4, 5, 6, 7, 9]),
        Input::Of(&[0x1d, 5, 0x10, 0x16]),
        Input::F64,
        Input::Of(CONTROL_WORDS),
        Input::F64,
        Input::Of(GLOBALS),
    ])
    .max_cases(240)
    .float_sweep(FLOAT_SWEEP)
    .setup(mathb_with(|_, case| {
        let mut w = vec![case.word(0), NAME, case.word(1)];
        w.extend(doubles(&[case.f64(2)]));
        w.extend([case.word(3), 0]);
        w.extend(doubles(&[case.f64(4), -3.0]));
        w
    }))
    .run()
    .assert_same();
}

// ---- floor's x87 body and the error reports ----

#[test]
fn mathb_floor_x87() {
    Diff::new(entry!(0x00ed_4563, math_b::floor_x87(f64) -> f64))
        .common()
        .sets_control_word()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(&[0, 2, 1])])
        .max_cases(240)
        .float_sweep(FLOAT_SWEEP)
        .setup(mathb_with(|_, case| doubles(&[case.f64(0)])))
        .run()
        .assert_same();
}

/// A double's words for `__sptype`: each class's edges.
const SPTYPE_LOWS: &[u32] = &[0, 1, 0x8000_0000];
const SPTYPE_HIGHS: &[u32] = &[
    0x7ff0_0000,
    0xfff0_0000,
    0x7ff8_0000,
    0xfff7_ffff,
    0x7ff0_0001,
    0x7ff4_0000,
    0x7fef_ffff,
    0xffff_ffff,
    0,
    0x0008_0000,
];

#[test]
fn mathb_sptype() {
    Diff::new(entry!(0x00ed_5981, math_b::sptype(u32, u32) -> i32))
        .common()
        .inputs(&[Input::Of(SPTYPE_LOWS), Input::Of(SPTYPE_HIGHS)])
        .run()
        .assert_same();
}

#[test]
fn mathb_sptype_swept() {
    Diff::new(entry!(0x00ed_5981, math_b::sptype(u32, u32) -> i32))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

/// Function codes: `floor`'s and `fabs`'s (named), 0x16 (a null name) and one not in the table.
const CODES: &[u32] = &[0xb, 0x15, 0x16, 0x99];

#[test]
fn mathb_handle_qnan1() {
    Diff::new(entry!(0x00ed_5837, math_b::handle_qnan1(u32, f64, u32) -> f64))
        .common()
        .sets_control_word()
        .inputs(&[
            Input::Of(CODES),
            Input::F64,
            Input::Of(CONTROL_WORDS),
            Input::Of(&[0, 2]),
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(mathb_with(|_, case| {
            let mut w = vec![case.word(0)];
            w.extend(doubles(&[case.f64(1)]));
            w.push(case.word(2));
            w
        }))
        .run()
        .assert_same();
}

#[test]
fn mathb_except1() {
    Diff::new(entry!(
        0x00ed_588c,
        math_b::except1(u32, u32, f64, f64, u32) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[
        Input::Of(HANDLE_FLAGS),
        Input::Of(CODES),
        Input::F64,
        Input::F64,
        Input::Of(HANDLE_CONTROLS),
        Input::Of(&[0, 2]),
    ])
    .max_cases(300)
    .float_sweep(FLOAT_SWEEP)
    .setup(mathb_with(|_, case| {
        let mut w = vec![case.word(0), case.word(1)];
        w.extend(doubles(&[case.f64(2), case.f64(3)]));
        w.push(case.word(4));
        w
    }))
    .run()
    .assert_same();
}

#[test]
fn mathb_umatherr() {
    Diff::new(entry!(
        0x00ed_5797,
        math_b::umatherr(u32, u32, f64, f64, f64, u32) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[
        Input::Of(&[1, 2, 3, 4, 5, 8, 0, 0xffff_ffff]),
        Input::Of(CODES),
        Input::F64,
        Input::F64,
        Input::Of(CONTROL_WORDS),
        Input::Of(&[0]),
    ])
    .max_cases(200)
    .float_sweep(FLOAT_SWEEP)
    .setup(mathb_with(|_, case| {
        let mut w = vec![case.word(0), case.word(1)];
        w.extend(doubles(&[case.f64(2), 0.5, case.f64(3)]));
        w.push(case.word(4));
        w
    }))
    .run()
    .assert_same();
}

/// Every code `___libm_error_support` knows, and some it doesn't.
const LIBM_CODES: &[u32] = &[
    2,
    3,
    8,
    9,
    14,
    15,
    24,
    0x19,
    0x1a,
    0x1b,
    0x1c,
    0x1d,
    0x3a,
    0x3d,
    0xa6,
    1000,
    1001,
    1002,
    1003,
    1004,
    1005,
    1006,
    1007,
    1008,
    1009,
    1010,
    1011,
    1012,
    0,
    1,
    0x3e,
    999,
    1013,
    0xffff_ffff,
];

/// `___libm_error_support` with the default `_matherr` and with a user one answering 0 or 1, the
/// three doubles in three slots or all in one.
#[test]
fn mathb_libm_error_support() {
    Diff::new(entry!(
        0x00ed_429f,
        math_b::libm_error_support(Ptr, Ptr, Ptr, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(LIBM_CODES),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::F64,
        Input::F64,
    ])
    .max_cases(300)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        mathb_world(e);
        let user = case.word(1);
        e.mem.set_u32(0x0127_04a4, u32::from(user != 0));
        e.mem.set_u32(OUT + 0x1f0, user & 1);
        let slots = if case.word(2) == 0 {
            [OUT + 0x100, OUT + 0x108, OUT + 0x110]
        } else {
            [OUT + 0x100; 3]
        };
        e.mem.set_u64(OUT + 0x100, case.f64(3).to_bits());
        e.mem.set_u64(OUT + 0x108, (-case.f64(4)).to_bits());
        e.mem.set_u64(OUT + 0x110, case.f64(4).to_bits());
        vec![slots[0], slots[1], slots[2], case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- atan's SSE2 core ----

/// Arguments at `atan`'s thresholds: zero, the tiny ones either side of the smallest normal, the
/// small, long and reduced ranges' edges, the table's end, the huge and infinite ones, NaNs.
const ATAN_EDGES: &[u64] = &[
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x0000_0000_0000_0001,
    0x0010_0000_0000_0000,
    0x8010_0000_0000_0001,
    0x3e40_0000_0000_0000,
    0x3e3f_ffff_ffff_ffff,
    0x3fa0_0000_0000_0000,
    0xbf9f_ffff_ffff_ffff,
    0x3fd8_0000_0000_0000,
    0x3fd7_ffff_ffff_ffff,
    0x4020_0000_0000_0000,
    0xc01f_ffff_ffff_ffff,
    0x434d_0296_7c31_cdb5,
    0xc34d_0296_7c31_cdb4,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff0_0000_0000_0001,
];

#[test]
fn mathb_atan_sse2_core() {
    Diff::new(entry!(0x00ed_5d9e, math_b::atan_sse2_core(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 2])])
        .float_sweep(4 * FLOAT_SWEEP)
        .setup(mathb_with(|_, case| doubles(&[case.f64(0)])))
        .run()
        .assert_same();
}

#[test]
fn mathb_atan_sse2_core_edges() {
    let indexes: &'static [u32] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ];
    Diff::new(entry!(0x00ed_5d9e, math_b::atan_sse2_core(f64) -> f64))
        .common()
        .inputs(&[Input::Of(indexes), Input::Of(&[0])])
        .setup(mathb_with(|_, case| {
            doubles(&[f64::from_bits(ATAN_EDGES[case.word(0) as usize])])
        }))
        .run()
        .assert_same();
}
