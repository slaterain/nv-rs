//! The floating-point start-up and control words (`engine_typed::crt::fpinit`), each against its
//! translation, under every control word a thread may hold.
//!
//! What stands in, beyond the family's world: `GetModuleHandleA` and `GetProcAddress` for
//! `IsProcessorFeaturePresent`, and that function, each answering what the case chose. `__sse2_available`
//! and the denormals-are-zero flag come from the case. `MXCSR` is every thread's `0x1f80`: a load of
//! any other value stops both sides, which the cases that ask for one expect.

use super::*;
use engine_typed::crt::fpinit;

/// `__sse2_available` and the flag `___set_fpsr_sse2` keeps the denormals-are-zero bit by.
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const DAZ_SUPPORTED: u32 = 0x011c_2538;
/// The `FDIV` test's operands.
const FDIV_DIVIDEND: u32 = 0x010f_2a50;
const FDIV_DIVISOR: u32 = 0x010f_2a58;
/// `GetModuleHandleA`'s and `GetProcAddress`'s import slots, the module and the function they
/// answer.
const GET_MODULE_HANDLE_A: u32 = 0x00fd_f118;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const MODULE: u32 = 0x7c80_0000;
const FEATURE_PRESENT: u32 = 0x0e60_0000;

/// The control words a case runs under, as a thread may hold them.
fn control_words() -> Vec<u16> {
    CONTROL_WORDS.iter().map(|&w| w as u16).collect()
}

/// The family's world with `__sse2_available` and the denormals-are-zero flag as the case says.
fn fp_world(e: &mut Engine, sse2: u32, daz: u32) {
    world(e);
    e.mem.set_u32(SSE2_AVAILABLE, sse2);
    e.mem.set_u32(DAZ_SUPPORTED, daz);
}

/// `MXCSR`'s state as `_control87`'s abstract bits.
const SSE_STATE: u32 = 0x8_001f;

/// Whether `_control87(new, mask)` loads an `MXCSR` other than `0x1f80`, which stops the run: with
/// SSE2, any change under the mask but the denormals-are-zero control alone on a processor that
/// drops that bit.
fn sse_stops(new: u32, mask: u32, sse2: u32, daz: u32) -> bool {
    if sse2 == 0 {
        return false;
    }
    let mask = mask & 0x308_031f;
    let wanted = (!mask & SSE_STATE) | (mask & new);
    wanted != SSE_STATE && !(wanted == SSE_STATE | 0x200_0000 && daz == 0)
}

/// Abstract bits: none, each mask, each rounding, each precision, infinity control, the denormal
/// controls, everything.
const ABSTRACT: &[u32] = &[
    0,
    0x10,
    8,
    4,
    2,
    1,
    0x8_0000,
    0x100,
    0x200,
    0x300,
    0x1_0000,
    0x2_0000,
    0x3_0000,
    0x4_0000,
    0x100_0000,
    0x200_0000,
    0x300_0000,
    0x8_001f,
    0xffff_ffff,
];

#[test]
fn hw_cw() {
    Diff::new(entry!(0x00ee_5ac2, fpinit::hw_cw(u32) -> u32))
        .common()
        .inputs(&[Input::Of(ABSTRACT)])
        .setup(|e, case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn hw_cw_sse2() {
    Diff::new(entry!(0x00ee_5b50, fpinit::hw_cw_sse2(u32) -> u32))
        .common()
        .inputs(&[Input::Of(ABSTRACT)])
        .setup(|e, case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// `___set_fpsr_sse2`: nothing without SSE2; with it the value loaded, the denormals-are-zero bit
/// kept or dropped; any value but `0x1f80` stops.
#[test]
fn set_fpsr_sse2() {
    Diff::new(entry!(0x00ed_5b3c, fpinit::set_fpsr_sse2(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0x1f80, 0x1fc0, 0x1f00, 0x9f80]),
            Input::Flag,
            Input::Flag,
        ])
        .expect_stops(|case| {
            let value = case.word(0);
            let loaded = if case.word(2) != 0 {
                value
            } else {
                value & !0x40
            };
            case.word(1) != 0 && loaded != 0x1f80
        })
        .setup(|e, case| {
            fp_world(e, case.word(1), case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// News and masks for `_control87` and `_controlfp_s`: each x87 field, the SSE ones, everything.
const NEWS: &[u32] = &[
    0,
    0x8_001f,
    0x1_0000,
    0x2_0000,
    0x300,
    0x100,
    0x4_0000,
    0x208_001f,
    0x308_001f,
    0xffff_ffff,
    0x8_0000,
];
const MASKS: &[u32] = &[
    0,
    0x3_0000,
    0x300,
    0x8_031f,
    0x300_0000,
    0x4_0000,
    0xffff_ffff,
    0x8_0000,
];

/// `_control87` under every thread's control word: no change, each x87 field changed (the word
/// loaded and read back), with SSE2 the state or'd in and the ambiguous bit, an `MXCSR` change.
#[test]
fn control87() {
    Diff::new(entry!(0x00ee_5bf0, fpinit::control87(u32, u32) -> u32))
        .common()
        .sets_control_word()
        .control_words(&control_words())
        .inputs(&[Input::Of(NEWS), Input::Of(MASKS), Input::Flag, Input::Flag])
        .max_cases(400)
        .expect_stops(|case| sse_stops(case.word(0), case.word(1), case.word(2), case.word(3)))
        .setup(|e, case| {
            fp_world(e, case.word(2), case.word(3));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// `_controlfp_s`: bits outside the valid ones (the state stored when asked, `EINVAL`), the
/// denormal mask ignored, the state stored or not.
#[test]
fn controlfp_s() {
    Diff::new(entry!(0x00ee_1a98, fpinit::controlfp_s(u32, u32, u32) -> u32))
        .common()
        .sets_control_word()
        .control_words(&control_words())
        .inputs(&[
            Input::Of(&[OUT + 0x100, 0]),
            Input::Of(NEWS),
            Input::Of(MASKS),
            Input::Flag,
        ])
        .max_cases(400)
        .expect_stops(|case| {
            let mask = case.word(2) & 0xfff7_ffff;
            let valid = case.word(1) & mask & 0xfcf0_fce0 == 0;
            valid && sse_stops(case.word(1), mask, case.word(3), 0)
        })
        .setup(|e, case| {
            fp_world(e, case.word(3), 0);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// `__setdefaultprecision` under every thread's word, with SSE2 and without.
#[test]
fn setdefaultprecision() {
    Diff::new(entry!(0x00ed_24af, fpinit::setdefaultprecision()))
        .common()
        .sets_control_word()
        .control_words(&control_words())
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            fp_world(e, case.word(0), 0);
            vec![]
        })
        .run()
        .assert_same();
}

/// The `FDIV` test's operands: the exe's (`4195835 / 3145727`), `1e20 / 3` and `123456789 / 7`
/// (a rest above 1 at 24 bits: about `6.8e12` chopped or rounded up, 5 to nearest), others with a
/// small rest, none, a NaN.
const OPERANDS: &[(f64, f64)] = &[
    (4_195_835.0, 3_145_727.0),
    (1.0e20, 3.0),
    (123_456_789.0, 7.0),
    (1.0, 3.0),
    (7.0, 0.0),
    (0.0, 0.0),
    (1.0e300, 1.0e-300),
    (f64::NAN, 2.0),
    (-5.5, 1.25),
];

/// `_ms_p5_test_fdiv` of each pair under every thread's precision.
#[test]
fn ms_p5_test_fdiv() {
    Diff::new(entry!(0x00ed_24da, fpinit::ms_p5_test_fdiv() -> u32))
        .common()
        .control_words(&control_words())
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case| {
            world(e);
            let (dividend, divisor) = OPERANDS[case.word(0) as usize];
            e.mem.set_u64(FDIV_DIVIDEND, dividend.to_bits());
            e.mem.set_u64(FDIV_DIVISOR, divisor.to_bits());
            vec![]
        })
        .run()
        .assert_same();
}

/// The `FDIV` test's imports: `GetModuleHandleA` finds `KERNEL32` or not, `GetProcAddress` finds
/// `IsProcessorFeaturePresent` or not, which answers what the case says.
fn fdiv_imports(e: &mut Engine, module: u32, found: u32, present: u32) {
    e.mem.set_u64(FDIV_DIVIDEND, 4_195_835.0f64.to_bits());
    e.mem.set_u64(FDIV_DIVISOR, 3_145_727.0f64.to_bits());
    e.mem.set_u32(OUT + 0x200, present);
    e.mem
        .set_u32(OUT + 0x204, if module != 0 { MODULE } else { 0 });
    e.mem
        .set_u32(OUT + 0x208, if found != 0 { FEATURE_PRESENT } else { 0 });
    e.register(GET_MODULE_HANDLE_A, |e, a| {
        log(e, 0xf118, a[0]);
        ret(e.mem.u32(OUT + 0x204))
    });
    e.register(GET_PROC_ADDRESS, |e, a| {
        log(e, 0xf0ac, a[1]);
        ret(e.mem.u32(OUT + 0x208))
    });
    e.register(FEATURE_PRESENT, |e, a| {
        log(e, 0x0e60, a[0]);
        ret(e.mem.u32(OUT + 0x200))
    });
}

/// `_ms_p5_mp_test_fdiv`: the processor's answer when `KERNEL32` has the function, the test
/// otherwise.
#[test]
fn ms_p5_mp_test_fdiv() {
    Diff::new(entry!(0x00ed_2518, fpinit::ms_p5_mp_test_fdiv() -> u32))
        .common()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            fdiv_imports(e, case.word(0), case.word(1), case.word(2));
            vec![]
        })
        .run()
        .assert_same();
}

/// `_fpmath`'s `FNCLEX` (`00ec5f6c`) clears the status word's precision flag, on both sides (the
/// comparison above does not look at the flag).
#[test]
fn fpmath_clears_the_precision_flag() {
    for typed in [false, true] {
        let mut e = Engine::new();
        fp_world(&mut e, 0, 0);
        fdiv_imports(&mut e, 0, 0, 1);
        engine_core::x87::x87_set_precision_flag(true);
        if typed {
            fpinit::fpmath(&mut e, 0);
        } else {
            engine_core::units::crt::fpinit::fpmath(&mut e, 0);
        }
        assert!(
            !engine_core::x87::x87_precision_flag(),
            "typed {typed}: the flag left set"
        );
    }
}

/// `_fpmath`: `_cfltcvt_tab` filled, the test's answer kept, the default precision set when asked,
/// with SSE2 and without.
#[test]
fn fpmath() {
    Diff::new(entry!(0x00ec_5f4d, fpinit::fpmath(u32)))
        .common()
        .sets_control_word()
        .control_words(&control_words())
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            fp_world(e, case.word(1), 0);
            fdiv_imports(e, case.word(2), case.word(2), 1);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}
