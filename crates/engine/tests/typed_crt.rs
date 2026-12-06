//! The differential test of every typed function of the C runtime family (`engine_typed::crt`)
//! against its translation, under both control words (the family's row is `Threads::Both`). The
//! exe's constants the routines read are written where the exe has them; strings and buffers sit in
//! a page whose next page is unmapped, so a scan that read past the page of a byte the exe reads
//! would stop where the translation doesn't.
//!
//! What stands in: `__getptd_noexit`, `_getptd`, `__raise_exc_ex`, `___libm_error_support`,
//! `__cintrindisp2` and the locale-aware case routines, each logging its words; everything else runs
//! translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, glue, math, mem, string};

/// The most calls one run makes here is a few dozen.
const MAX_CALLS: usize = 2_000;
/// Swept cases per float test.
const FLOAT_SWEEP: usize = 48;

/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
/// The page the strings and source buffers sit in; the page after it is unmapped.
const PAGE: u32 = 0x0500_0000;
/// A writable page for destinations.
const OUT: u32 = 0x0502_0000;

/// The thread data block `__getptd_noexit` and `_getptd` hand back.
const PTD: u32 = 0x0504_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The double's two words.
fn words(x: f64) -> [u32; 2] {
    let b = x.to_bits();
    [b as u32, (b >> 32) as u32]
}

/// The strings: (offset in [`PAGE`], bytes without the zero). The last ends on the page's last byte.
const STRINGS: &[(u32, &[u8])] = &[
    (0x000, b""),
    (0x010, b"Hello"),
    (0x020, b"hello"),
    (0x030, b"HELLO world"),
    (0x050, b"hello World!"),
    (0x070, b"help"),
    (0x080, b"\x80\xff\x7f bytes"),
    (0x0a0, b"abc[\\]^_`{AZaz@"),
    (
        0x100,
        b"meshes\\Characters\\_Male\\Skeleton.NIF and a long tail past a scan chunk of sixty-four",
    ),
    (
        0x200,
        b"MESHES\\characters\\_male\\skeleton.nif and a long tail past a scan chunk of sixty-four",
    ),
    (0x300, b"ZEBRA zone"),
    (0x320, b"zebra ZONE"),
    (0xffb, b"tail"),
];

/// The strings' addresses.
const S: &[u32] = &[
    PAGE,
    PAGE + 0x10,
    PAGE + 0x20,
    PAGE + 0x30,
    PAGE + 0x50,
    PAGE + 0x70,
    PAGE + 0x80,
    PAGE + 0xa0,
    PAGE + 0x100,
    PAGE + 0x200,
    PAGE + 0x300,
    PAGE + 0x320,
    PAGE + 0xffb,
];

/// The control words a saved word is taken from: the two threads', the plain one, other precisions
/// and rounding modes, the precision exception unmasked, everything unmasked.
const CONTROL_WORDS: &[u32] = &[
    0x027f, 0x007f, 0x037f, 0x0c7f, 0x087f, 0x047f, 0x005f, 0x0040,
];

/// The exe's constants these routines read, the pages they live on, and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x2000);
    for page in [
        0x0101_2000,
        0x010f_1000,
        0x010f_2000,
        0x011c_1000,
        0x011c_2000,
        0x0126_f000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(PAGE, 0x1000);
    e.map(OUT, 0x1000);
    e.map(PTD, 0x1000);
    // The extended indefinite NaN, the doubles 1.0 and 0.0, +infinity and the largest double.
    e.mem.set_u64(0x011c_1d00, 0xc000_0000_0000_0000);
    e.mem.set_u16(0x011c_1d08, 0xffff);
    e.mem.set_u64(0x010f_2a90, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x011c_24f8, f64::INFINITY.to_bits());
    e.mem.set_u64(0x011c_2508, f64::MAX.to_bits());
    // `floor`'s SSE2 constants.
    e.mem.set_u64(0x010f_1f30, 1.0f64.to_bits());
    e.mem.set_u64(0x010f_1f40, 0x433);
    e.mem.set_u64(0x010f_1f50, (-1.0f64).to_bits());
    e.mem.set_u64(0x010f_1f60, (-0.0f64).to_bits());
    e.mem.set_u64(0x010f_1f70, 0x7ff);
    // `floor`'s x87 body: its round-down control word.
    e.mem.set_u16(0x011c_2408, 0x173f);
    for (offset, text) in STRINGS {
        e.mem.write(PAGE + offset, text);
        e.mem.set_u8(PAGE + offset + text.len() as u32, 0);
    }
    for i in 0..0x40u32 {
        e.mem.set_u8(OUT + i, 0x40 + i as u8);
    }
    e.register(0x00ed_1165, |e, _| {
        log(e, 0x1165, 0);
        ret(PTD)
    });
    e.register(0x00ed_11de, |e, _| {
        log(e, 0x11de, 0);
        ret(PTD)
    });
    e.register(0x00ed_5255, |e, a| {
        for w in a {
            log(e, 0x5255, *w);
        }
        ret(0)
    });
    e.register(0x00ed_429f, |e, a| {
        log(e, 0x429f, a[3]);
        let slot = a[0];
        let v = e.mem.u64(slot) ^ 1;
        e.mem.set_u64(slot, v);
        ret(0)
    });
    e.register(0x00ed_6070, |e, a| {
        log(e, 0x6070, a[0]);
        Ret {
            st0: f64::from_bits(u64::from(a[1]) | u64::from(a[2]) << 32)
                - f64::from_bits(u64::from(a[3]) | u64::from(a[4]) << 32),
            ..Ret::default()
        }
    });
    // `__decode_pointer` (it reads the thread's slots through the kernel): no handler. And
    // `__invoke_watson`, which the invalid-parameter report ends in without a handler (it ends the
    // process): logged instead.
    e.register(0x00ed_0f92, |e, a| {
        log(e, 0x0f92, a[0]);
        ret(0)
    });
    e.register(0x00ec_7b08, |e, a| {
        log(e, 0x7b08, a[0]);
        ret(0)
    });
    // The locale-aware case routines: each logs its first word and answers a mix of two.
    e.register(0x00ec_6695, |e, a| locale_stand_in(e, 0x6695, a));
    e.register(0x00ec_a6de, |e, a| locale_stand_in(e, 0xa6de, a));
    e.register(0x00ec_680f, |e, a| locale_stand_in(e, 0x680f, a));
    e.register(0x00ec_7dce, |e, a| locale_stand_in(e, 0x7dce, a));
}

/// The globals a case sets: the math-error switch, `_matherr`'s skip, the two SSE2 switches and
/// `__locale_changed`, from one word's bits.
fn globals(e: &mut Engine, bits: u32) {
    e.mem.set_u32(0x0126_fd90, bits & 1);
    e.mem.set_u32(0x011c_2b60, bits >> 1 & 1);
    e.mem.set_u32(0x0127_0a64, bits >> 2 & 1);
    e.mem.set_u32(0x0127_0a6c, bits >> 3 & 1);
    e.mem.set_u32(0x0126_fdf4, bits >> 4 & 1);
}

const GLOBALS: &[u32] = &[0, 1, 2, 4, 8, 0xc, 0x10, 0x1f];

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
            .max_cases(160)
    }
}

/// A setup from a function of the case: the world, the globals from the case's last word, the words.
fn with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        globals(e, case.word(case.0.len() - 1));
        f(e, case)
    }
}

// ---- The square roots and the error machinery ----

/// [`CONTROL_WORDS`] as the words a case runs under: a square root holds the caller's word.
fn saved_words() -> Vec<u16> {
    CONTROL_WORDS.iter().map(|&w| w as u16).collect()
}

/// A square root's argument that gives a number, from a case's double: its magnitude (-0 kept), and
/// for a NaN or an infinity the double with its exponent's top bit cleared (a number from 1 up).
fn root_argument(x: f64) -> f64 {
    if !x.is_finite() {
        f64::from_bits(x.to_bits() & 0x3fff_ffff_ffff_ffff)
    } else if x == 0.0 {
        x
    } else {
        x.abs()
    }
}

/// A square root's argument that takes the body: a NaN or an infinity as it is, any other double
/// negative and nonzero (both zeros become -1).
fn body_argument(x: f64) -> f64 {
    if !x.is_finite() {
        x
    } else if x == 0.0 {
        -1.0
    } else {
        -x.abs()
    }
}

/// `_CIsqrt` of a number, computed in place: the body and the error machinery it ends in are left
/// out of the translation's calls, and the result, memory and control word (held through the call
/// under every word a caller may have saved) compare.
#[test]
fn ci_sqrt_root() {
    Diff::new(entry!(0x00ec_6040, math::ci_sqrt(f64) -> f64))
        .common()
        .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(root_argument(case.f64(0))).to_vec()))
        .run()
        .assert_same();
}

/// `_CIsqrt` of a NaN, an infinity or a negative number: the body and the machinery, call for call.
#[test]
fn ci_sqrt_body() {
    Diff::new(entry!(0x00ec_6040, math::ci_sqrt(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(body_argument(case.f64(0))).to_vec()))
        .run()
        .assert_same();
}

/// `sqrt` of a number, computed in place, as [`ci_sqrt_root`].
#[test]
fn sqrt_root() {
    Diff::new(entry!(0x00ec_6054, math::sqrt(f64) -> f64))
        .common()
        .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(root_argument(case.f64(0))).to_vec()))
        .run()
        .assert_same();
}

/// `sqrt` of a NaN, an infinity or a negative number, as [`ci_sqrt_body`].
#[test]
fn sqrt_body_path() {
    Diff::new(entry!(0x00ec_6054, math::sqrt(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(body_argument(case.f64(0))).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn sqrt_body() {
    Diff::new(entry!(
        0x00ec_605d,
        math::sqrt_body(bool, f64, u32, u32) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[Input::F64, Input::Of(CONTROL_WORDS), Input::Of(GLOBALS)])
    .float_sweep(FLOAT_SWEEP)
    .setup(with(|e, case| {
        engine_core::units::crt::set_x87_control_word(e, case.word(1) as u16);
        let [low, high] = words(case.f64(0));
        let zf = u32::from(high & 0x7ff0_0000 == 0x7ff0_0000);
        vec![zf, low, high, low, high]
    }))
    .run()
    .assert_same();
}

#[test]
fn nan_error_type() {
    Diff::new(entry!(
        0x00ed_27ac,
        math::nan_error_type(u32, f64) -> math::EaxSt0
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x7ff8_0000, 0x7ff0_0001, 0xfff4_0000, 0]),
        Input::F64,
        Input::Of(&[0]),
    ])
    .setup(with(|_, case| {
        let [low, high] = words(case.f64(1));
        vec![case.word(0), low, high]
    }))
    .run()
    .assert_same();
}

#[test]
fn fload_with_fb() {
    Diff::new(entry!(
        0x00ed_27c5,
        math::fload_with_fb(u32, Ptr) -> math::EaxSt0
    ))
    .common()
    .inputs(&[Input::F64, Input::Of(&[0])])
    .setup(with(|e, case| {
        e.mem.set_u64(OUT + 8, case.f64(0).to_bits());
        vec![0x1234, OUT + 8]
    }))
    .run()
    .assert_same();
}

#[test]
fn math_exit() {
    Diff::new(entry!(
        0x00ed_282b,
        math::math_exit(u32, u32, f64, u32, u32, u32, u32) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[
        Input::Of(&[5, 0x12]),
        Input::F64,
        Input::Of(CONTROL_WORDS),
        Input::Of(GLOBALS),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(with(|_, case| {
        let [low, high] = words(case.f64(1));
        vec![
            case.word(0),
            0x011c_1740,
            low,
            high,
            case.word(2),
            0,
            2,
            0x4000_0000,
        ]
    }))
    .run()
    .assert_same();
}

#[test]
fn start_one_arg_error_handling() {
    Diff::new(entry!(
        0x00ed_2737,
        math::start_one_arg_error_handling(u32, u32, u32, f64, u32, u32, u32, u32) -> f64
    ))
    .common()
    .sets_control_word()
    .inputs(&[
        Input::Of(&[8, 1, 2, 3, 4, 5, 6, 7, 9]),
        Input::Of(&[5, 0x10, 0x16, 0x1d]),
        Input::F64,
        Input::Of(CONTROL_WORDS),
        Input::Of(GLOBALS),
    ])
    .max_cases(240)
    .float_sweep(FLOAT_SWEEP)
    .setup(with(|_, case| {
        let [low, high] = words(case.f64(2));
        vec![
            case.word(0),
            0x011c_1740,
            case.word(1),
            low,
            high,
            case.word(3),
            0,
            1,
            0x4000_0000,
        ]
    }))
    .run()
    .assert_same();
}

#[test]
fn except_87() {
    Diff::new(entry!(0x00ee_1b04, math::except_87(u32, Ptr, Ptr)))
        .common()
        .sets_control_word()
        .inputs(&[
            Input::Of(&[5, 0x10, 0x16, 0x1d]),
            Input::Of(&[8, 1, 2, 3, 4, 5, 6, 7, 0]),
            Input::F64,
            Input::Of(CONTROL_WORDS),
            Input::Of(GLOBALS),
        ])
        .max_cases(240)
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            let exception = OUT + 0x100;
            e.mem.set_u32(exception, case.word(1));
            e.mem.set_u32(exception + 4, 0x011c_1740);
            e.mem.set_u64(exception + 8, 2.5f64.to_bits());
            e.mem.set_u64(exception + 0x10, case.f64(2).to_bits());
            e.mem.set_u64(exception + 0x18, (-case.f64(2)).to_bits());
            e.mem.set_u32(OUT + 0x140, case.word(3));
            vec![case.word(0), exception, OUT + 0x140]
        }))
        .run()
        .assert_same();
}

/// The flags of every branch of `__handle_exc`, alone and together.
const HANDLE_FLAGS: &[u32] = &[0x10, 8, 4, 1, 2, 0x12, 0x11, 0x18, 0x1f, 0, 0x20];
/// Control words for `__handle_exc`: each mask bit, each rounding mode.
const HANDLE_CONTROLS: &[u32] = &[0x3f, 0x01, 0x04, 0x08, 0x10, 0x20, 0x43f, 0x83f, 0xc3f, 0];

#[test]
fn handle_exc() {
    Diff::new(entry!(
        0x00ed_5554,
        math::handle_exc(u32, Ptr, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(HANDLE_FLAGS),
        Input::F64,
        Input::Of(HANDLE_CONTROLS),
        Input::Of(&[0]),
    ])
    .max_cases(300)
    .float_sweep(FLOAT_SWEEP)
    .setup(with(|e, case| {
        e.mem.set_u64(OUT + 0x20, case.f64(1).to_bits());
        vec![case.word(0), OUT + 0x20, case.word(2)]
    }))
    .run()
    .assert_same();
}

/// `__handle_exc`'s underflow path over tiny results: denormals and normals at the edges where the
/// shift starts and where the result is lost.
#[test]
fn handle_exc_underflow() {
    Diff::new(entry!(
        0x00ed_5554,
        math::handle_exc(u32, Ptr, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[2, 0x12]),
        Input::Of(&[
            0x0000_0000,
            0x0000_0001,
            0x0001_0000,
            0x0010_0000,
            0x0010_0001,
            0x0020_0000,
            0x8008_0000,
            0x3000_0000,
            0x2000_0000,
            0x1ff0_0000,
            0x6000_0000,
            0x5ff0_0003,
        ]),
        Input::Of(&[0, 1, 0x8000_0001, 0xffff_ffff]),
        Input::Of(&[0]),
    ])
    .setup(with(|e, case| {
        e.mem.set_u32(OUT + 0x20, case.word(2));
        e.mem.set_u32(OUT + 0x24, case.word(1));
        vec![case.word(0), OUT + 0x20, 0x10]
    }))
    .run()
    .assert_same();
}

#[test]
fn raise_exc() {
    Diff::new(entry!(
        0x00ed_5531,
        math::raise_exc(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[1, 0x10]), Input::Of(&[0])])
    .setup(with(|_, case| vec![case.word(0), 2, case.word(1), 4, 5, 6]))
    .run()
    .assert_same();
}

#[test]
fn errcode() {
    Diff::new(entry!(0x00ed_5763, math::errcode(u32) -> i32))
        .common()
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 8, 0x10, 0x20, 0x22, 0x0f, 0x3f, 0x100, 0xff,
        ])])
        .run()
        .assert_same();
}

#[test]
fn set_errno_from_matherr() {
    Diff::new(entry!(0x00ed_5736, math::set_errno_from_matherr(i32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 8, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[0]),
        ])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn default_matherr() {
    Diff::new(entry!(0x00ee_0a3a, math::default_matherr(Ptr) -> u32))
        .common()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn decomp() {
    Diff::new(entry!(0x00ed_59e1, math::decomp(f64, Ptr) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| {
            let [low, high] = words(case.f64(0));
            vec![low, high, OUT + 0x30]
        }))
        .run()
        .assert_same();
}

#[test]
fn set_exp() {
    Diff::new(entry!(0x00ed_5955, math::set_exp(f64, i32) -> f64))
        .common()
        .inputs(&[
            Input::F64,
            Input::Of(&[0, 1, 0xffff_ffff, 0x400, 0xffff_fc02, 0x7fff_ffff]),
        ])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn errno() {
    Diff::new(entry!(0x00ec_85e3, math::errno() -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 0 {
                e.register(0x00ed_1165, |_, _| ret(0));
            }
            vec![]
        })
        .run()
        .assert_same();
}

// ---- Conversions and integer arithmetic ----

#[test]
fn ftol2_sse() {
    Diff::new(entry!(0x00ec_62c0, math::ftol2_sse(f64) -> u64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 8])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn ftol2_x87() {
    Diff::new(entry!(0x00ec_62f6, math::ftol2_x87(f64) -> u64))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn floor() {
    Diff::new(entry!(0x00ec_6940, math::floor(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_4563])
        .inputs(&[Input::F64, Input::Of(&[4, 0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn isnan() {
    Diff::new(entry!(0x00ec_75b1, math::isnan(u32, u32) -> u32))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn finite() {
    Diff::new(entry!(0x00ec_7595, math::finite(u32, u32) -> u32))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn ci_fmod() {
    Diff::new(entry!(0x00ec_913a, math::ci_fmod(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0])])
        .setup(with(|_, case| {
            let mut w = words(case.f64(0)).to_vec();
            w.extend(words(case.f64(1)));
            w
        }))
        .run()
        .assert_same();
}

/// 64-bit operands as word pairs: zero, small, high words set, the sign bit, all ones.
const LOW_WORDS: &[u32] = &[0, 1, 7, 0x8000_0000, 0xffff_ffff, 0x1234_5678];
const HIGH_WORDS: &[u32] = &[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff, 0x0001_0000];

#[test]
fn allmul() {
    Diff::new(entry!(0x00ec_c300, math::allmul(u64, u64) -> u64))
        .common()
        .inputs(&[
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
        ])
        .run()
        .assert_same();
}

#[test]
fn alldiv() {
    Diff::new(entry!(0x00ec_c250, math::alldiv(u64, u64) -> u64))
        .common()
        .inputs(&[
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
            Input::Of(&[1, 7, 0xffff_ffff, 0x8000_0000, 0]),
            Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000]),
        ])
        .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0)
        .run()
        .assert_same();
}

#[test]
fn aulldiv() {
    Diff::new(entry!(
        0x00ec_c590,
        math::aulldiv(u32, u32, u32, u32) -> u64
    ))
    .common()
    .inputs(&[
        Input::Of(LOW_WORDS),
        Input::Of(HIGH_WORDS),
        Input::Of(&[1, 7, 0xffff_ffff, 0x8000_0000, 3]),
        Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000, 0x7fff_ffff, 2]),
    ])
    .max_cases(400)
    .run()
    .assert_same();
}

#[test]
fn rand() {
    Diff::new(entry!(0x00ec_adb8, math::rand() -> i32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(PTD + 0x14, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn srand() {
    Diff::new(entry!(0x00ec_ada6, math::srand(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- Memory ----

/// Offsets into the pages: aligned, odd, and near each other for overlaps.
const OFFSETS: &[u32] = &[0, 1, 3, 4, 0x10, 0x11, 0x20, 0x40, 0x41, 0x50, 0x84];
/// Counts: none, short, around the dword and 16-byte steps, the SSE2 limit and blocks.
const COUNTS: &[u32] = &[
    0, 1, 3, 4, 5, 7, 8, 15, 16, 33, 0xff, 0x100, 0x101, 0x180, 0x1ff, 0x203,
];

/// A source page of patterned bytes and the destination page; `(dst, src)` from two offsets, both in
/// [`OUT`] when `same` (overlapping copies), else the destination in [`OUT`] and the source in
/// [`PAGE`].
fn buffers(e: &mut Engine, dst_off: u32, src_off: u32, same: bool) -> (u32, u32) {
    for i in 0..0x400u32 {
        e.mem.set_u8(OUT + i, (i * 7 + 3) as u8);
        e.mem.set_u8(PAGE + i, (i * 13 + 5) as u8);
    }
    let dst = OUT + 0x200 + dst_off;
    let src = if same { OUT + 0x200 } else { PAGE } + src_off;
    (dst, src)
}

fn copy_inputs() -> [Input; 5] {
    [
        Input::Of(OFFSETS),
        Input::Of(OFFSETS),
        Input::Of(COUNTS),
        Input::Flag,
        Input::Of(&[0, 8]),
    ]
}

#[test]
fn memcpy() {
    Diff::new(entry!(0x00ec_44d0, mem::memcpy(u32, u32, u32) -> u32))
        .common()
        .inputs(&copy_inputs())
        .max_cases(400)
        .setup(with(|e, case| {
            let (dst, src) = buffers(e, case.word(0), case.word(1), case.word(3) == 1);
            vec![dst, src, case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memmove() {
    Diff::new(entry!(0x00ec_7230, mem::memmove(u32, u32, u32) -> u32))
        .common()
        .inputs(&copy_inputs())
        .max_cases(400)
        .setup(with(|e, case| {
            let (dst, src) = buffers(e, case.word(0), case.word(1), case.word(3) == 1);
            vec![dst, src, case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memset() {
    Diff::new(entry!(0x00ec_61c0, mem::memset(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(OFFSETS),
            Input::Of(&[0, 0xab, 0x1ff, 0x100, 0xffff_ff00]),
            Input::Of(COUNTS),
            Input::Of(&[0, 8]),
        ])
        .max_cases(300)
        .setup(with(|e, case| {
            let (dst, _) = buffers(e, case.word(0), 0, true);
            vec![dst, case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn vec_memcpy() {
    Diff::new(entry!(0x00ed_17f4, mem::vec_memcpy(u32, u32, u32) -> u32))
        .common()
        .inputs(&copy_inputs())
        .max_cases(400)
        .setup(with(|e, case| {
            let (dst, src) = buffers(e, case.word(0), case.word(1), case.word(3) == 1);
            vec![dst, src, case.word(2) | 0x80]
        }))
        .run()
        .assert_same();
}

#[test]
fn vec_memcpy_blocks() {
    Diff::new(entry!(0x00ed_176d, mem::vec_memcpy_blocks(u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x20, 0x40, 0x50, 0x80, 0x90]),
            Input::Of(&[0, 0x10, 0x40]),
            Input::Of(&[0x80, 0x100, 0x17f, 0x180]),
            Input::Flag,
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let (dst, src) = buffers(e, case.word(0), case.word(1), case.word(3) == 1);
            vec![
                dst - 0x200 * case.word(3),
                src - 0x200 * case.word(3),
                case.word(2),
            ]
        }))
        .run()
        .assert_same();
}

#[test]
fn fastzero_i() {
    Diff::new(entry!(0x00ed_2c7e, mem::fastzero_i(u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x40]),
            Input::Of(&[0x80, 0x100, 0x17f, 0x1ff]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let (dst, _) = buffers(e, case.word(0), 0, true);
            vec![dst - 0x200, case.word(1)]
        }))
        .run()
        .assert_same();
}

#[test]
fn vec_memzero() {
    Diff::new(entry!(0x00ed_2cd5, mem::vec_memzero(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(OFFSETS),
            Input::Of(&[0x80, 0x100, 0x101, 0x17f, 0x1f0, 0x10]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let (dst, _) = buffers(e, case.word(0), 0, true);
            vec![dst - 0x200, 0x55, case.word(1)]
        }))
        .run()
        .assert_same();
}

/// Two buffers for `memcmp`: equal but for one byte at an offset from the case; the second sits at
/// the end of [`PAGE`], so a read past the first difference there would stop.
fn compare_buffers(e: &mut Engine, at: u32, differ: u32) -> (u32, u32) {
    let a = OUT + 0x300;
    let b = PAGE + 0x1000 - 0x40;
    for i in 0..0x40 {
        e.mem.set_u8(a + i, (i * 5) as u8);
        e.mem.set_u8(b + i, (i * 5) as u8);
    }
    if differ != 0 {
        e.mem.set_u8(a + at, differ as u8);
    }
    (a, b)
}

#[test]
fn memcmp() {
    Diff::new(entry!(0x00ec_4835, mem::memcmp(u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 3, 4, 5, 0x1f, 0x20, 0x3f]),
            Input::Of(&[0, 0xff, 0x01, 0x80]),
            Input::Of(&[0, 1, 4, 5, 8, 0x20, 0x21, 0x40]),
            Input::Of(&[0]),
        ])
        .max_cases(256)
        .setup(with(|e, case| {
            let (a, b) = compare_buffers(e, case.word(0), case.word(1));
            vec![a, b, case.word(2)]
        }))
        .run()
        .assert_same();
}

/// `memcmp` with a count past the end of the second buffer's page: the difference before it ends
/// the compare, as in the exe.
#[test]
fn memcmp_stops_at_the_difference() {
    Diff::new(entry!(0x00ec_4835, mem::memcmp(u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x3c, 0x3f]),
            Input::Of(&[0xff, 0x01]),
            Input::Of(&[0x41, 0x100]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let (a, b) = compare_buffers(e, case.word(0), case.word(1));
            vec![a, b, case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memchr() {
    Diff::new(entry!(0x00ec_a2e0, mem::memchr(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 3, 0x40, 0xfbf]),
            Input::Of(&[0x6c, 0x48, 0x00, 0x175, 0x99]),
            Input::Of(&[0, 1, 4, 5, 0x10, 0x30, 0x41]),
            Input::Of(&[0]),
        ])
        .max_cases(256)
        .setup(with(|_, case| {
            vec![PAGE + case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memcpy_wrapper() {
    Diff::new(entry!(
        0x0040_1460,
        mem::memcpy_wrapper(Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&copy_inputs())
    .setup(with(|e, case| {
        let (dst, src) = buffers(e, case.word(0), case.word(1), case.word(3) == 1);
        vec![dst, src, case.word(2)]
    }))
    .run()
    .assert_same();
}

#[test]
fn memset_wrapper() {
    Diff::new(entry!(
        0x0040_3d30,
        mem::memset_wrapper(Ptr, i32, u32) -> Ptr
    ))
    .common()
    .inputs(&[
        Input::Of(OFFSETS),
        Input::Of(&[0, 0xab, 0xffff_ffff]),
        Input::Of(COUNTS),
        Input::Of(&[0, 8]),
    ])
    .setup(with(|e, case| {
        let (dst, _) = buffers(e, case.word(0), 0, true);
        vec![dst, case.word(1), case.word(2)]
    }))
    .run()
    .assert_same();
}

#[test]
fn memcpy_s() {
    Diff::new(entry!(
        0x00ec_7c66,
        mem::memcpy_s(Ptr, u32, Ptr, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[0x00ec_85e3, 0x00ec_7c30])
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 4, 0x10, 0x200]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 4, 0x10, 0x11, 0x180]),
        Input::Of(&[0, 8]),
    ])
    .setup(with(|e, case| {
        let (dst, src) = buffers(e, 0, 0, false);
        vec![
            dst * case.word(0),
            case.word(1),
            src * case.word(2),
            case.word(3),
        ]
    }))
    .run()
    .assert_same();
}

// ---- Strings ----

#[test]
fn strlen() {
    Diff::new(entry!(0x00ec_6130, string::strlen(u32) -> u32))
        .common()
        .inputs(&[Input::Of(S), Input::Of(&[0])])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn strcmp() {
    Diff::new(entry!(0x00ec_6da0, string::strcmp(u32, u32) -> i32))
        .common()
        .inputs(&[Input::Of(S), Input::Of(S), Input::Of(&[0])])
        .max_cases(200)
        .setup(with(|_, case| vec![case.word(0), case.word(1)]))
        .run()
        .assert_same();
}

#[test]
fn strcpy() {
    Diff::new(entry!(0x00ec_6370, string::strcpy(u32, u32) -> u32))
        .common()
        .inputs(&[
            // Below, inside and above the sources: just above one, the exe's dword steps smear and stop.
            Input::Of(&[
                OUT,
                OUT + 1,
                OUT + 0x3f,
                PAGE + 0xf,
                PAGE + 0x2f,
                PAGE + 0x11,
                PAGE + 0x31,
                PAGE + 0x33,
                PAGE + 0x102,
            ]),
            Input::Of(S),
            Input::Of(&[0]),
        ])
        .max_cases(200)
        .setup(with(|_, case| vec![case.word(0), case.word(1)]))
        .run()
        .assert_same();
}

#[test]
fn strchr() {
    Diff::new(entry!(0x00ec_7690, string::strchr(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(S),
            Input::Of(&[0x6c, 0x48, 0x00, 0x16c, 0x99, 0x5c, 0x6c69]),
            Input::Of(&[0]),
        ])
        .max_cases(200)
        .setup(with(|_, case| vec![case.word(0), case.word(1)]))
        .run()
        .assert_same();
}

#[test]
fn strncmp() {
    Diff::new(entry!(0x00ec_8a19, string::strncmp(u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(S),
            Input::Of(S),
            Input::Of(&[0, 1, 3, 4, 5, 0x50, 0xffff_ffff]),
            Input::Of(&[0]),
        ])
        .max_cases(300)
        .setup(with(|_, case| {
            vec![case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

/// Characters around the case ranges, and words with high bits.
const CHARACTERS: &[u32] = &[
    0x40,
    0x41,
    0x4d,
    0x5a,
    0x5b,
    0x60,
    0x61,
    0x7a,
    0x7b,
    0,
    0xc1,
    0x141,
    0xffff_ff41,
];

#[test]
fn tolower() {
    Diff::new(entry!(0x00ec_67aa, string::tolower(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 0x10])])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn toupper() {
    Diff::new(entry!(0x00ec_a7f4, string::toupper(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 0x10])])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// String addresses with a null.
const S_OR_NULL: &[u32] = &[
    PAGE + 0x10,
    PAGE + 0x20,
    PAGE + 0x30,
    PAGE + 0x50,
    PAGE + 0x100,
    PAGE + 0x200,
    PAGE + 0xffb,
    PAGE + 0xa0,
    PAGE + 0x300,
    PAGE + 0x320,
    0,
];

#[test]
fn stricmp() {
    Diff::new(entry!(0x00ec_68e4, string::stricmp(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(S_OR_NULL),
            Input::Of(S_OR_NULL),
            Input::Of(&[0, 0x10]),
        ])
        .max_cases(200)
        .setup(with(|_, case| vec![case.word(0), case.word(1)]))
        .run()
        .assert_same();
}

#[test]
fn ascii_stricmp() {
    Diff::new(entry!(
        0x00ec_67d6,
        string::ascii_stricmp(Ptr, Ptr) -> i32
    ))
    .common()
    .inputs(&[Input::Of(S), Input::Of(S), Input::Of(&[0])])
    .max_cases(200)
    .setup(with(|_, case| vec![case.word(0), case.word(1)]))
    .run()
    .assert_same();
}

#[test]
fn strnicmp() {
    Diff::new(entry!(0x00ec_7ec0, string::strnicmp(u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(S_OR_NULL),
            Input::Of(S_OR_NULL),
            Input::Of(&[0, 3, 6, 0x60, 0x7fff_ffff, 0x8000_0000]),
            Input::Of(&[0, 0x10]),
        ])
        .max_cases(300)
        .setup(with(|_, case| {
            vec![case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn ascii_strnicmp() {
    Diff::new(entry!(
        0x00ed_5bc0,
        string::ascii_strnicmp(u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(S),
        Input::Of(S),
        Input::Of(&[0, 1, 3, 6, 0x50, 0xffff_ffff]),
        Input::Of(&[0]),
    ])
    .max_cases(300)
    .setup(with(|_, case| {
        vec![case.word(0), case.word(1), case.word(2)]
    }))
    .run()
    .assert_same();
}

#[test]
fn strcat_s() {
    Diff::new(entry!(0x00ec_6bd2, string::strcat_s(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1, 3, 6, 0x10, 0x60]),
            Input::Of(S_OR_NULL),
            Input::Of(&[0]),
        ])
        .max_cases(200)
        .setup(with(|e, case| {
            // An empty destination, one holding "ab", or none.
            e.mem.write(OUT + 0x80, b"ab\0");
            let dst = match case.word(0) {
                0 => 0,
                1 => OUT + 0x82,
                _ => OUT + 0x80,
            };
            if dst == OUT + 0x82 {
                e.mem.set_u8(dst, 0);
            }
            vec![dst, case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn strncpy_s() {
    Diff::new(entry!(
        0x00ec_8d5f,
        string::strncpy_s(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 3, 6, 0x10, 0x60]),
        Input::Of(S_OR_NULL),
        Input::Of(&[0, 1, 3, 5, 6, 0x60, 0xffff_ffff]),
        Input::Of(&[0]),
    ])
    .max_cases(300)
    .setup(with(|_, case| {
        vec![
            (OUT + 0x80) * case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    }))
    .run()
    .assert_same();
}

#[test]
fn strcspn() {
    Diff::new(entry!(0x00ec_dbb0, string::strcspn(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(S), Input::Of(S), Input::Of(&[0])])
        .max_cases(200)
        .setup(with(|_, case| vec![case.word(0), case.word(1)]))
        .run()
        .assert_same();
}

#[test]
fn byteswap_ulong() {
    Diff::new(entry!(0x00ec_3bad, string::byteswap_ulong(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[
            0,
            1,
            0x1122_3344,
            0xff00_ff00,
            0x8000_0001,
            u32::MAX,
        ])])
        .run()
        .assert_same();
}

#[test]
fn type_info_equal() {
    Diff::new(entry!(
        0x00ec_40cc,
        string::type_info_equal(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(S), Input::Of(S), Input::Of(&[0])])
    .max_cases(120)
    .setup(with(|_, case| vec![case.word(0) - 9, case.word(1) - 9]))
    .run()
    .assert_same();
}

#[test]
fn find_complete_object() {
    Diff::new(entry!(
        0x00ec_40ec,
        string::find_complete_object(u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 8, 0x10]),
        Input::Of(&[0, 4, 0x20]),
        Input::Of(&[0]),
    ])
    .setup(with(|e, case| {
        // A locator with the offset and displacement of the case; the word at the displacement.
        let locator = OUT + 0x400;
        e.mem.set_u32(locator + 4, case.word(0));
        e.mem.set_u32(locator + 8, case.word(1));
        let vtable = OUT + 0x420;
        e.mem.set_u32(vtable - 4, locator);
        let object = OUT + 0x480;
        e.mem.set_u32(object, vtable);
        if case.word(1) != 0 {
            e.mem.set_u32(object - case.word(1), 0x18);
        }
        vec![object]
    }))
    .run()
    .assert_same();
}

#[test]
fn pmd_to_offset() {
    Diff::new(entry!(0x00ec_4179, string::pmd_to_offset(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 4, 0x10]),
            Input::Of(&[0xffff_ffff, 0, 8, 0x8000_0000]),
            Input::Of(&[0, 4]),
            Input::Of(&[0]),
        ])
        .setup(with(|e, case| {
            let pmd = OUT + 0x500;
            e.mem.set_u32(pmd, case.word(0));
            e.mem.set_u32(pmd + 4, case.word(1));
            e.mem.set_u32(pmd + 8, case.word(2));
            let object = OUT + 0x540;
            let table = OUT + 0x5c0;
            if case.word(1) != 0xffff_ffff && case.word(1) != 0x8000_0000 {
                e.mem.set_u32(object + case.word(1), table);
            }
            e.mem.set_u32(table, 0x30);
            e.mem.set_u32(table + 4, 0x44);
            vec![pmd, object]
        }))
        .run()
        .assert_same();
}

/// `memchr` finding its byte before the end of the page with a count past it: no read past the page.
#[test]
fn memchr_stops_at_the_byte() {
    Diff::new(entry!(0x00ec_a2e0, mem::memchr(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0xff0, 0xffb]),
            Input::Of(&[0x6c, 0x74, 0x00]),
            Input::Of(&[0x100, 0x20]),
            Input::Of(&[0]),
        ])
        .setup(with(|_, case| {
            vec![PAGE + case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

fn locale_stand_in(e: &mut Engine, tag: u32, a: &[u32]) -> Ret {
    log(e, tag, a[0]);
    ret(a[0] ^ a[1] ^ 0x5a)
}

/// A page-sized block for the long copies.
const BIG: u32 = 0x0506_0000;

/// Copies longer than one of the typed version's runs (0x1000 bytes), overlapping from above and
/// from below by a little and by more than a run.
#[test]
fn memmove_long() {
    Diff::new(entry!(0x00ec_7230, mem::memmove(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 4, 0x10, 0x100, 0x1001]),
            Input::Of(&[0x1800, 0x2001]),
            Input::Flag,
            Input::Of(&[0, 8]),
        ])
        .setup(with(|e, case| {
            e.map(BIG, 0x6000);
            let bytes: Vec<u8> = (0..0x6000u32).map(|i| (i * 11 + i / 251) as u8).collect();
            e.mem.write(BIG, &bytes);
            let (a, b) = (BIG + 0x1000, BIG + 0x1000 + case.word(0));
            let (dst, src) = if case.word(2) == 1 { (b, a) } else { (a, b) };
            vec![dst, src, case.word(1)]
        }))
        .run()
        .assert_same();
}

/// Pages around 2 GB: addresses whose signed remainder by 16 differs from their low bits.
const HIGH: u32 = 0x7fff_f000;
/// Addresses there: `7ffffff1` and `80000001` have the same low bits and remainders 1 and -15.
const HIGH_ADDRESSES: &[u32] = &[
    0x7fff_fff1,
    0x8000_0001,
    0x8000_0010,
    0x8000_0100,
    0x7fff_ff00,
    0x8000_000f,
];

fn high_pages(e: &mut Engine) {
    e.map(HIGH, 0x3000);
    let bytes: Vec<u8> = (0..0x3000u32).map(|i| (i * 7 + i / 253) as u8).collect();
    e.mem.write(HIGH, &bytes);
}

#[test]
fn vec_memcpy_high() {
    Diff::new(entry!(0x00ed_17f4, mem::vec_memcpy(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(HIGH_ADDRESSES),
            Input::Of(HIGH_ADDRESSES),
            Input::Of(&[0x80, 0x100, 0x1f0, 0x203]),
            Input::Of(&[8]),
        ])
        .setup(with(|e, case| {
            high_pages(e);
            vec![case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memcpy_high() {
    Diff::new(entry!(0x00ec_44d0, mem::memcpy(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(HIGH_ADDRESSES),
            Input::Of(HIGH_ADDRESSES),
            Input::Of(&[0x100, 0x1f0, 0x203, 0x10]),
            Input::Of(&[8, 0]),
        ])
        .setup(with(|e, case| {
            high_pages(e);
            vec![case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

#[test]
fn vec_memzero_high() {
    Diff::new(entry!(0x00ed_2cd5, mem::vec_memzero(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(HIGH_ADDRESSES),
            Input::Of(&[0x80, 0x101, 0x1f0, 0x100]),
            Input::Of(&[8]),
        ])
        .setup(with(|e, case| {
            high_pages(e);
            vec![case.word(0), 0, case.word(1)]
        }))
        .run()
        .assert_same();
}

#[test]
fn memset_high() {
    Diff::new(entry!(0x00ec_61c0, mem::memset(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(HIGH_ADDRESSES),
            Input::Of(&[0, 0x5a]),
            Input::Of(&[0x100, 0x1f0, 0x10]),
            Input::Of(&[8]),
        ])
        .setup(with(|e, case| {
            high_pages(e);
            vec![case.word(0), case.word(1), case.word(2)]
        }))
        .run()
        .assert_same();
}

// ---- The glue ----

/// The words the glue's stand-ins answer, one each, set by a case.
const ANSWERS: u32 = 0x0508_0000;
/// The handle blocks `__sopen_helper`'s `__finally` block reaches.
const BLOCKS: u32 = 0x050a_0000;
/// Functions the glue calls through a pointer: two initializers, a copy constructor, a destructor,
/// `CorExitProcess`.
const INIT_A: u32 = 0x0510_0000;
const INIT_B: u32 = 0x0510_0010;
const CTOR: u32 = 0x0510_0020;
const DTOR: u32 = 0x0510_0030;
const COR: u32 = 0x0510_0040;
/// The image base, and the pointers `__cinit` checks there: the floating-point initializer
/// (`010f1f1c`) and the TLS callback (`01271a94`).
const IMAGE: u32 = 0x0040_0000;
const FPINIT_POINTER: u32 = 0x010f_1f1c;
const TLS_CALLBACK: u32 = 0x0127_1a94;
/// `__cinit`'s tables: the C initializers and the C++ ones.
const C_INIT: (u32, u32) = (0x0101_13c4, 0x0101_13e8);
const CPP_INIT: (u32, u32) = (0x00fd_f4a4, 0x0101_13c0);
/// `__ptlocinfo` and `__globallocalestatus`.
const PTLOCINFO: u32 = 0x011c_23f8;
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;

/// The answer the case set for stand-in `n`.
fn answer(e: &Engine, n: u32) -> Ret {
    ret(e.mem.u32(ANSWERS + 4 * n))
}

/// [`world`] and the pages the glue reaches past it: the stand-ins' answers, the exit table's and
/// the TLS callback's page, the stream table's handle blocks; `_lock`, `_unlock`,
/// `__unlock_file` and `_unlock_fhandle` stood in.
fn glue_world(e: &mut Engine) {
    world(e);
    e.map(ANSWERS, 0x1000);
    e.map(0x0127_1000, 0x1000);
    e.map(BLOCKS, 0x2000);
    for i in 0..0x800u32 {
        e.mem.set_u32(BLOCKS + 4 * i, 0xffff_ffff - i);
    }
    e.register(0x00ed_df39, |e, a| {
        log(e, 0xdf39, a[0]);
        ret(0)
    });
    e.register(0x00ed_de5f, |e, a| {
        log(e, 0xde5f, a[0]);
        ret(0)
    });
    e.register(0x00ec_e08e, |e, a| {
        log(e, 0xe08e, a[0]);
        ret(0)
    });
    e.register(0x00ee_2f5c, |e, a| {
        log(e, 0x2f5c, a[0]);
        ret(0)
    });
}

/// A PE image at `00400000`: `MZ`, the PE header at +0x80 and two sections, A (RVA `1000`, up to
/// `cf3000`, holding the floating-point initializer pointer) and B (up to `ef3000`, holding the TLS
/// callback pointer), read-only. Variants: 1 A writable, 2 B writable, 3 no `MZ`, 4 a PE32+
/// magic, 5 another signature, 6 no sections, 7 a longer optional header (the table read 0x10
/// bytes on).
fn image(e: &mut Engine, variant: u32) {
    const READ_ONLY: u32 = 0x4000_0040;
    const WRITABLE: u32 = 0xc000_0040;
    e.map(IMAGE, 0x1000);
    e.mem
        .set_u16(IMAGE, if variant == 3 { 0x5a4e } else { 0x5a4d });
    e.mem.set_u32(IMAGE + 0x3c, 0x80);
    let pe = IMAGE + 0x80;
    e.mem
        .set_u32(pe, if variant == 5 { 0x0001_4550 } else { 0x4550 });
    e.mem.set_u16(pe + 6, if variant == 6 { 0 } else { 2 });
    e.mem
        .set_u16(pe + 0x14, if variant == 7 { 0xf0 } else { 0xe0 });
    e.mem
        .set_u16(pe + 0x18, if variant == 4 { 0x20b } else { 0x10b });
    let sections = pe + 0x18 + 0xe0;
    let table = [
        (
            0x1000,
            0xcf_2000,
            if variant == 1 { WRITABLE } else { READ_ONLY },
        ),
        (
            0xcf_3000,
            0x20_0000,
            if variant == 2 { WRITABLE } else { READ_ONLY },
        ),
    ];
    for (i, (rva, size, flags)) in table.iter().enumerate() {
        let s = sections + 0x28 * i as u32;
        e.mem.set_u32(s + 8, *size);
        e.mem.set_u32(s + 0xc, *rva);
        e.mem.set_u32(s + 0x24, *flags);
    }
}

const IMAGE_VARIANTS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];

#[test]
fn alloca_probe_16() {
    Diff::new(entry!(0x00ec_5ec0, glue::alloca_probe_16(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Word,
            Input::Of(&[0x0019_fff0, 0x0019_fffc, 0x0019_fff3, 0, 0xffff_fffc, 8]),
        ])
        .setup(|e, case| {
            glue_world(e);
            e.register(0x00ec_8660, |_, a| ret(a[1].wrapping_sub(a[0])));
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn onexit_init() {
    Diff::new(entry!(0x00ec_6522, glue::onexit_init() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, OUT + 0x100])])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u32(ANSWERS, case.word(0));
            e.mem.set_u32(OUT + 0x100, 0x1234_5678);
            e.register(0x00ed_0d24, |e, _| answer(e, 0));
            e.register(0x00ed_0f17, |_, a| ret(a[0] ^ 0x55aa));
            vec![]
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a stream back: `__unlock_file` of the stream.
#[test]
fn fprintf_finally() {
    Diff::new(entry!(0x00ec_9886, glue::fprintf_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn fsopen_finally() {
    Diff::new(entry!(0x00ec_9a3d, glue::fsopen_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn fwrite_finally() {
    Diff::new(entry!(0x00ec_b0fe, glue::fwrite_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a handle back: `_unlock_fhandle` of the handle.
#[test]
fn close_finally() {
    Diff::new(entry!(0x00ed_81fd, glue::close_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn write_finally() {
    Diff::new(entry!(0x00ed_c815, glue::write_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn lseeki64_finally() {
    Diff::new(entry!(0x00ee_213b, glue::lseeki64_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a lock back: `_unlock` of their lock.
#[test]
fn doexit_finally() {
    Diff::new(entry!(0x00ec_ceb0, glue::doexit_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn updatetlocinfo_finally() {
    Diff::new(entry!(0x00ec_f7ac, glue::updatetlocinfo_finally(u32) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_mbc_finally() {
    Diff::new(entry!(0x00ed_1312, glue::unlock_mbc_finally()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_locale_finally() {
    Diff::new(entry!(0x00ed_131e, glue::unlock_locale_finally()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn updatetmbcinfo_finally() {
    Diff::new(entry!(0x00ed_3d7a, glue::updatetmbcinfo_finally()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn getstream_finally() {
    Diff::new(entry!(0x00ed_8630, glue::getstream_finally()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// `setlocale`'s last `__finally` block: bit 0x10 of the thread's `_ownlocale` cleared.
#[test]
fn setlocale_finally() {
    Diff::new(entry!(0x00ed_04d9, glue::setlocale_finally(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x12, 0xffff_ffff]),
            Input::Of(&[PTD, OUT + 0x10]),
        ])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u32(case.word(1) + 0x70, case.word(0));
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// `__sopen_helper`'s `__finally` block: no unlock, an unlock, and an unlock after an error that
/// clears the handle's `FOPEN` bit, for handles in the first and second block, the last entry of
/// one, and a negative one (the block before the table). Every handle starts open, so the clear
/// shows.
#[test]
fn sopen_helper_finally() {
    Diff::new(entry!(
        0x00ee_38da,
        glue::sopen_helper_finally(u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 0x8000_0000]),
        Input::Of(&[0, 1, 0xffff_fff5]),
        Input::Of(&[0, 3, 0x1f, 0x20, 0x23, 0x3f, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        glue_world(e);
        e.mem.set_u32(0x0127_095c, BLOCKS + 0x1000);
        e.mem.set_u32(0x0127_0960, BLOCKS);
        e.mem.set_u32(0x0127_0964, BLOCKS + 0x800);
        for block in [BLOCKS, BLOCKS + 0x800, BLOCKS + 0x1000] {
            for entry in 0..0x20 {
                e.mem.set_u8(block + 0x40 * entry + 4, 0xff);
            }
        }
        e.mem.set_u32(OUT + 0x200, case.word(2));
        vec![case.word(0), case.word(1), OUT + 0x200]
    })
    .run()
    .assert_same();
}

/// The word cleared before a Watson report, whatever its caller pushes.
#[test]
fn clear_watson_word() {
    Diff::new(entry!(0x00ed_5bae, glue::clear_watson_word(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u32(0x0127_0a60, 0x89ab_cdef);
            case.words()
        })
        .run()
        .assert_same();
}

/// The copy constructor runs on each element pair in order (it copies the source's word, changed,
/// to the destination), for no count, short counts, sizes from 0 and negative counts; the
/// `__finally` block runs with the loop done.
#[test]
fn eh_vector_copy_constructor_iterator() {
    Diff::new(entry!(
        0x00ec_aebb,
        glue::eh_vector_copy_constructor_iterator(u32, u32, u32, i32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 4, 0xc]),
        Input::Of(&[0, 1, 3, 0xffff_ffff, 0x8000_0000]),
    ])
    .setup(|e, case| {
        glue_world(e);
        e.register(CTOR, |e, a| {
            let w = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], w ^ 0x0101_0101);
            ret(a[0])
        });
        e.register(0x00ec_5f70, |e, a| {
            for w in a {
                log(e, 0x5f70, *w);
            }
            ret(0)
        });
        vec![
            OUT + 0x100,
            PAGE + 0x100,
            case.word(0),
            case.word(1),
            CTOR,
            DTOR,
        ]
    })
    .run()
    .assert_same();
}

/// The iterator's `__finally` block: `__ArrayUnwind` of the elements made unless the loop was done.
#[test]
fn eh_vector_copy_constructor_finally() {
    Diff::new(entry!(
        0x00ec_af0c,
        glue::eh_vector_copy_constructor_finally(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[OUT, 0]),
        Input::Of(&[0, 4, 0xc]),
        Input::Of(&[0, 1, 7]),
    ])
    .setup(|e, case| {
        glue_world(e);
        e.register(0x00ec_5f70, |e, a| {
            for w in a {
                log(e, 0x5f70, *w);
            }
            ret(0)
        });
        vec![case.word(0), case.word(1), case.word(2), case.word(3), DTOR]
    })
    .run()
    .assert_same();
}

#[test]
fn strupr_s() {
    Diff::new(entry!(0x00ec_bc5b, glue::strupr_s(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            glue_world(e);
            e.register(0x00ec_bc26, |_, a| ret(a[0] ^ a[1] ^ a[2] ^ 0x77));
            case.words()
        })
        .run()
        .assert_same();
}

/// `__crtCorExitProcess`: no module, no function, and the function called with the code.
#[test]
fn crt_cor_exit_process() {
    Diff::new(entry!(0x00ec_cc7e, glue::crt_cor_exit_process(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x1000_0000]),
            Input::Of(&[0, COR]),
            Input::Of(&[0, 1, 0xc000_0005]),
        ])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u32(ANSWERS, case.word(0));
            e.mem.set_u32(ANSWERS + 4, case.word(1));
            e.register(0x00fd_f198, |e, _| answer(e, 0));
            e.register(0x00fd_f0ac, |e, _| answer(e, 1));
            e.register(COR, |e, a| {
                log(e, COR, a[0]);
                ret(0)
            });
            vec![case.word(2)]
        })
        .run()
        .assert_same();
}

/// A table of initializers in [`OUT`]: A, none, B, A, B; A logs and answers 0, B logs and answers
/// the case's word. Its start and end from two slot numbers.
fn init_table(e: &mut Engine, case: &Case) -> Vec<u32> {
    glue_world(e);
    let table = OUT + 0x300;
    for (i, f) in [INIT_A, 0, INIT_B, INIT_A, INIT_B].iter().enumerate() {
        e.mem.set_u32(table + 4 * i as u32, *f);
    }
    e.mem.set_u32(ANSWERS, case.word(2));
    e.register(INIT_A, |e, _| {
        log(e, INIT_A, 0);
        ret(0)
    });
    e.register(INIT_B, |e, _| {
        log(e, INIT_B, 0);
        answer(e, 0)
    });
    vec![table + 4 * case.word(0), table + 4 * case.word(1)]
}

const INIT_SLOTS: &[u32] = &[0, 1, 2, 5];
const INIT_ENDS: &[u32] = &[0, 2, 3, 5];

#[test]
fn initterm() {
    Diff::new(entry!(0x00ec_ccd3, glue::initterm(u32, u32)))
        .common()
        .inputs(&[
            Input::Of(INIT_SLOTS),
            Input::Of(INIT_ENDS),
            Input::Of(&[0, 0x18]),
        ])
        .setup(init_table)
        .run()
        .assert_same();
}

#[test]
fn initterm_e() {
    Diff::new(entry!(0x00ec_ccf0, glue::initterm_e(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(INIT_SLOTS),
            Input::Of(INIT_ENDS),
            Input::Of(&[0, 0x18]),
        ])
        .setup(init_table)
        .run()
        .assert_same();
}

/// `__cinit` over the exe's table addresses, mapped: the floating-point initializer set or not, in
/// a read-only section or not; a C initializer that fails or not; the C++ table with an initializer
/// in it and at its end; the TLS callback set or not, read-only or not.
#[test]
fn cinit() {
    Diff::new(entry!(0x00ec_cd14, glue::cinit(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, INIT_A]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x18]),
            Input::Of(&[0, INIT_A]),
        ])
        .setup(|e, case| {
            glue_world(e);
            image(e, case.word(2));
            e.map(0x00fd_f000, 0x0101_2000 - 0x00fd_f000);
            e.mem.set_u32(FPINIT_POINTER, case.word(1));
            e.mem.set_u32(TLS_CALLBACK, case.word(4));
            e.mem.set_u32(C_INIT.0, INIT_B);
            e.mem.set_u32(C_INIT.0 + 8, INIT_A);
            e.mem.set_u32(C_INIT.1 - 4, INIT_A);
            e.mem.set_u32(CPP_INIT.0 + 0x100, INIT_A);
            e.mem.set_u32(CPP_INIT.1 - 4, INIT_A);
            e.mem.set_u32(ANSWERS, case.word(3));
            e.register(INIT_A, |e, a| {
                log(e, INIT_A, a.len() as u32);
                ret(0)
            });
            e.register(INIT_B, |e, _| {
                log(e, INIT_B, 0);
                answer(e, 0)
            });
            e.register(0x00ed_248e, |e, _| {
                log(e, 0x248e, 0);
                ret(0)
            });
            e.register(0x00ec_658f, |e, a| {
                log(e, 0x658f, a[0]);
                ret(0)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn exit() {
    Diff::new(entry!(0x00ec_cec5, glue::exit(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            e.register(0x00ec_cd99, |e, a| {
                log(e, 0xcd99, a[0]);
                ret(0)
            });
            case.words()
        })
        .run()
        .assert_same();
}

/// The stdio terminator: `_fcloseall` only when the byte is set; the table freed, null or not.
#[test]
fn end_stdio() {
    Diff::new(entry!(0x00ec_dffb, glue::end_stdio()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, OUT])])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u8(0x0126_fde0, case.word(0) as u8);
            e.mem.set_u32(0x0126_fde1, 0xffff_ffff);
            e.mem.set_u32(0x0127_0a70, case.word(1));
            e.register(0x00ec_dac3, |e, _| {
                log(e, 0xdac3, 0);
                ret(0)
            });
            e.register(0x00ed_f400, |e, _| {
                log(e, 0xf400, 0);
                ret(0)
            });
            e.register(0x00ec_d291, |e, a| {
                log(e, 0xd291, a[0]);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn run_cpp_terminators() {
    Diff::new(entry!(0x00ed_db44, glue::run_cpp_terminators()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            e.map(0x0113_e000, 0x1000);
            e.mem.set_u32(0x0113_ec3c, INIT_A);
            e.register(INIT_A, |e, _| {
                log(e, INIT_A, 0);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn validate_image_base() {
    Diff::new(entry!(0x00ed_dc30, glue::validate_image_base(u32) -> u32))
        .common()
        .inputs(&[Input::Of(IMAGE_VARIANTS)])
        .setup(|e, case| {
            glue_world(e);
            image(e, case.word(0));
            vec![IMAGE]
        })
        .run()
        .assert_same();
}

#[test]
fn find_pe_section() {
    Diff::new(entry!(0x00ed_dc70, glue::find_pe_section(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(IMAGE_VARIANTS),
            Input::Of(&[
                0,
                0x10,
                0x1000,
                0x1234,
                0xcf_2fff,
                0xcf_3000,
                0xef_2fff,
                0xef_3000,
                0xffff_ffff,
            ]),
        ])
        .setup(|e, case| {
            glue_world(e);
            image(e, case.word(0));
            vec![IMAGE, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn is_nonwritable_in_current_image() {
    Diff::new(entry!(
        0x00ed_dcc0,
        glue::is_nonwritable_in_current_image(u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(IMAGE_VARIANTS),
        Input::Of(&[
            IMAGE + 0x10,
            IMAGE + 0x1000,
            FPINIT_POINTER,
            IMAGE + 0xcf_3000,
            TLS_CALLBACK,
            IMAGE + 0xef_3000,
            0x0030_0000,
            0xffff_ffff,
        ]),
    ])
    .setup(|e, case| {
        glue_world(e);
        image(e, case.word(0));
        vec![case.word(1)]
    })
    .run()
    .assert_same();
}

/// The thread's locale for the accessors: the global one, or another that the thread's
/// `_ownlocale` or the global status keeps, or that `___updatetlocinfo` refreshes.
fn thread_locales(e: &mut Engine, case: &Case) -> Vec<u32> {
    glue_world(e);
    let (global, own, refreshed) = (OUT + 0x400, OUT + 0x500, OUT + 0x600);
    for (n, info) in [global, own, refreshed].iter().enumerate() {
        e.mem.set_u32(info + 0xc8, 0x0c80_0000 + n as u32);
    }
    e.mem.set_u32(PTLOCINFO, global);
    e.mem
        .set_u32(PTD + 0x6c, if case.word(0) == 0 { global } else { own });
    e.mem.set_u32(PTD + 0x70, case.word(1));
    e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(2));
    e.mem.set_u32(ANSWERS, refreshed);
    e.register(0x00ec_f742, |e, _| answer(e, 0));
    vec![]
}

const LOCALE_INPUTS: &[Input] = &[
    Input::Of(&[0, 1]),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[0, 1, 2]),
];

#[test]
fn pctype_func() {
    Diff::new(entry!(0x00ed_08c8, glue::pctype_func() -> u32))
        .common()
        .inputs(LOCALE_INPUTS)
        .setup(thread_locales)
        .run()
        .assert_same();
}

#[test]
fn lc_handle_func() {
    Diff::new(entry!(0x00ed_0cb9, glue::lc_handle_func() -> u32))
        .common()
        .inputs(LOCALE_INPUTS)
        .setup(thread_locales)
        .run()
        .assert_same();
}

/// `setlocale` over every branch: categories in range and past it, no text, `"C"` and another
/// text, no new info, `__setlocale_nolock` failing or not, and the thread's `_ownlocale` and the
/// global status keeping the global locale or not. `strcmp` and `memcpy` run in this family; the
/// locale machinery is stood in (the slot setter stores the info it is given).
#[test]
fn setlocale() {
    Diff::new(entry!(0x00ed_036e, glue::setlocale(u32, u32) -> u32))
        .common()
        .max_cases(512)
        .inputs(&[
            Input::Of(&[0, 2, 5, 6, 0xffff_ffff]),
            Input::Of(&[0, OUT + 0x700, PAGE + 0x10]),
            Input::Of(&[0, OUT + 0x800]),
            Input::Of(&[0, 0x0700_0000]),
            Input::Of(&[0, 2, 0x12]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            glue_world(e);
            e.mem.write(0x011c_2318, b"C\0");
            e.mem.write(OUT + 0x700, b"C\0");
            for i in 0..0x40u32 {
                e.mem.set_u32(OUT + 0x800 + 4 * i, 0x0800_0000 + i);
                e.mem.set_u32(OUT + 0x900 + 4 * i, 0x0900_0000 + i);
            }
            e.mem.set_u32(PTLOCINFO, OUT + 0xa00);
            e.mem.set_u32(PTD + 0x6c, OUT + 0x900);
            e.mem.set_u32(PTD + 0x70, case.word(4));
            e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(5));
            e.mem.set_u32(ANSWERS, case.word(2));
            e.mem.set_u32(ANSWERS + 4, case.word(3));
            e.register(0x00ec_f742, |e, _| {
                log(e, 0xf742, 0);
                ret(OUT + 0x900)
            });
            e.register(0x00ed_0d24, |e, _| answer(e, 0));
            e.register(0x00ec_f6de, |e, a| {
                let w = e.mem.u32(a[1] + 0xc);
                e.mem.set_u32(a[0] + 0x10, w);
                ret(0)
            });
            e.register(0x00ed_0153, |e, _| answer(e, 1));
            e.register(0x00ec_f704, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[1])
            });
            e.register(0x00ec_f645, |e, a| {
                log(e, 0xf645, a[0]);
                ret(0)
            });
            e.register(0x00ec_f46d, |e, a| {
                log(e, 0xf46d, a[0]);
                ret(0)
            });
            e.register(0x00ec_f7b8, |e, _| {
                log(e, 0xf7b8, 0);
                ret(0)
            });
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}
