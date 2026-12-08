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
use engine_typed::crt::{self, error, locale, math, mem, process, stdio, string};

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
    // `__invoke_watson`, which the invalid-parameter report ends in without a handler (it ends the
    // process): logged instead.
    e.register(0x00ec_7b08, |e, a| {
        log(e, 0x7b08, a[0]);
        ret(0)
    });
    // `___set_flsgetvalue`'s function (the FLS slot's getter): `_getptd` and the thread data
    // reach it by address, and it hands back the thread block.
    e.mem.set_u32(0x0126_fe04, 0x0090_2000);
    e.register(0x0090_2000, |_, _| ret(PTD));
    // The KERNEL32 imports the CRT's pointer encoding, thread data and locks reach: each answers
    // a plain value (the value the call gives back, not the one it would change).
    for (addr, value) in [
        (0x00fd_f044, 0),      // TlsGetValue: no thread block
        (0x00fd_f04c, 1),      // TlsSetValue
        (0x00fd_f048, 1),      // TlsAlloc
        (0x00fd_f050, 1),      // TlsFree
        (0x00fd_f198, 1),      // GetModuleHandleW: found
        (0x00fd_f0ac, 0),      // GetProcAddress: none
        (0x00fd_f104, 0),      // Sleep
        (0x00fd_f094, 0),      // GetLastError
        (0x00fd_f1dc, 0),      // SetLastError
        (0x00fd_f1d0, 0x1234), // GetCurrentThreadId
        (0x00fd_f1c0, 1),      // InterlockedIncrement
        (0x00fd_f1c4, 0),      // InterlockedDecrement
        (0x00fd_f05c, 0),      // EnterCriticalSection
        (0x00fd_f100, 0),      // LeaveCriticalSection
        (0x00fd_f0ec, 0),      // ExitProcess
    ] {
        e.register_double(addr, move |_, _| ret(value));
    }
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
fn fabs() {
    // Every double: the NaNs and infinities take `__sptype`'s path, with `_matherr` asked or skipped
    // by the globals.
    Diff::new(entry!(0x00ec_6cde, math::fabs(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0, 2, 0x1f])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

#[test]
fn fabs_of_an_infinity_is_positive_infinity() {
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        for &bits in GLOBALS {
            let mut e = Engine::new();
            world(&mut e);
            globals(&mut e, bits);
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            assert_eq!(
                math::fabs(&mut e, x).to_bits(),
                f64::INFINITY.to_bits(),
                "fabs({x}) with globals {bits:#x}"
            );
        }
    }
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

// ---- The process, pointer and exit functions (core-001) ----

/// The world of the process, locale, stdio and error functions: the shared world plus the exit
/// table's page.
fn core_world(e: &mut Engine) {
    world(e);
    e.map(0x0127_1000, 0x1000);
}

/// A zero-terminated string at `at`.
fn cstr_at(e: &mut Engine, at: u32, text: &[u8]) {
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// The four entries of `_LOCK_TABLE` for the CRT locks 0xC to 0xF (and any others a caller
/// uses): each a critical section at [`OUT`] + 0x600.
fn lock_table(e: &mut Engine) {
    for number in 0..0x30u32 {
        e.mem
            .set_u32(0x011c_28a8 + number * 8, OUT + 0x600 + number * 0x20);
    }
}

#[test]
fn operator_new() {
    Diff::new(entry!(0x0040_1000, process::operator_new(u32) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            core_world(e);
            e.register(0x00aa_3e40, |_, _| ret(OUT));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00ec5eec() {
    Diff::new(entry!(0x00ec_5eec, process::fn_00ec5eec(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            core_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn eh_vector_destructor_iterator() {
    Diff::new(entry!(
        0x00ec_5fce,
        process::eh_vector_destructor_iterator(Ptr, u32, i32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x100]),
        Input::Of(&[0, 4, 0x10]),
        Input::Of(&[0, 1, 3, -1i32 as u32]),
        Input::Of(&[0x0090_0000]),
    ])
    .max_cases(64)
    .setup(|e, case| {
        core_world(e);
        e.register(0x0090_0000, |_, _| Ret::default());
        vec![
            PAGE + case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn onexit_nolock() {
    Diff::new(entry!(0x00ec_6468, process::onexit_nolock(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x1234, 0x5678]),
            Input::Of(&[0, 4, 8, 0x100, 0xffff_fffc]),
            Input::Of(&[0x20, 4, 8, 0x800, 0x900, 0x1100, 0xffff_fff0]),
        ])
        .max_cases(64)
        .setup(|e, case| {
            core_world(e);
            let table = OUT + 0x100;
            e.mem.set_u32(0x0127_1a8c, table);
            e.mem.set_u32(0x0127_1a88, table.wrapping_add(case.word(1)));
            let capacity = case.word(2);
            e.register_double(0x00ec_d31f, move |_, _| ret(capacity));
            e.register(0x00ed_0d70, move |_, a| {
                if a[1] <= 0x1000 {
                    ret(OUT + 0x800)
                } else {
                    ret(0)
                }
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn atexit() {
    Diff::new(entry!(0x00ec_658f, process::atexit(Ptr) -> i32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            core_world(e);
            e.register(0x00ec_6553, |_, a| ret(a[0].wrapping_mul(2)));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn locale_update() {
    Diff::new(entry!(
        0x00ec_660e,
        locale::locale_update(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .translation_calls_plainly(&[0x00ed11de, 0x00ed3cdf])
    .setup(|e, case| {
        core_world(e);
        lock_table(e);
        // A locale object's two words at 011c2400.
        e.mem.set_u32(0x011c_2400, OUT + 0x200);
        e.mem.set_u32(0x011c_2404, 0x011c_1df0);
        // The thread's own-locale bits, its multibyte info, and the globals' bits.
        e.mem.set_u32(PTD + 0x70, case.word(1) & 3);
        e.mem.set_u32(PTD + 0x68, 0x011c_1df0);
        e.mem.set_u32(0x011c_2218, 0x011c_1df0);
        e.mem.set_u32(0x011c_2310, case.word(1) & 2);
        if case.word(2) == 1 {
            // The update path: another info in the thread's slot, so __updatetlocinfo
            // takes the global one.
            e.mem.set_u32(PTD + 0x6c, OUT + 0x210);
            e.mem.set_u32(OUT + 0x210, 1);
            e.mem.set_u32(0x011c_23f8, OUT + 0x200);
        } else {
            e.mem.set_u32(PTD + 0x6c, OUT + 0x200);
            e.mem.set_u32(0x011c_23f8, OUT + 0x200);
        }
        let locale = if case.word(0) == 1 { 0x011c_2400 } else { 0 };
        vec![OUT, locale]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00ec7c30() {
    Diff::new(entry!(
        0x00ec_7c30,
        process::fn_00ec7c30(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 0x0100_0000])])
    .setup(|e, case| {
        core_world(e);
        let handler = case.word(2);
        e.mem.set_u32(0x0126_fd9c, handler);
        e.register(0x00ed_5bae, |_, _| Ret::default());
        if handler != 0 {
            e.register(handler, |_, _| Ret::default());
        }
        vec![case.word(0), case.word(1), 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn encode_pointer() {
    Diff::new(entry!(0x00ed_0f17, process::encode_pointer(u32) -> u32))
        .common()
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0xffff_ffff, 5]),
            Input::Of(&[0, 0x0090_0000]),
        ])
        .setup(|e, case| {
            core_world(e);
            let tls = case.word(1);
            let fls = case.word(2);
            let function = case.word(3);
            e.mem.set_u32(0x011c_1cc0, 7);
            e.mem.set_u32(0x011c_1cbc, fls);
            e.register_double(0x00fd_f044, move |_, _| {
                if tls == 0 {
                    ret(0)
                } else {
                    ret(0x0090_1000)
                }
            });
            e.register(0x0090_1000, move |_, a| {
                if a[0] == 0xffff_ffff {
                    ret(0)
                } else {
                    ret(PTD)
                }
            });
            e.mem.set_u32(PTD + 0x1f8, function);
            e.mem.set_u32(PTD + 0x1fc, function);
            if function != 0 {
                e.register(function, |_, a| ret(a[0] ^ 0x55));
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn decode_pointer() {
    Diff::new(entry!(0x00ed_0f92, process::decode_pointer(u32) -> u32))
        .common()
        .inputs(&[
            Input::Word,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0xffff_ffff, 5]),
            Input::Of(&[0, 0x0090_0000]),
        ])
        .setup(|e, case| {
            core_world(e);
            let tls = case.word(1);
            let fls = case.word(2);
            let function = case.word(3);
            e.mem.set_u32(0x011c_1cc0, 7);
            e.mem.set_u32(0x011c_1cbc, fls);
            e.register_double(0x00fd_f044, move |_, _| {
                if tls == 0 {
                    ret(0)
                } else {
                    ret(0x0090_1000)
                }
            });
            e.register(0x0090_1000, move |_, a| {
                if a[0] == 0xffff_ffff {
                    ret(0)
                } else {
                    ret(PTD)
                }
            });
            e.mem.set_u32(PTD + 0x1f8, function);
            e.mem.set_u32(PTD + 0x1fc, function);
            if function != 0 {
                e.register(function, |_, a| ret(a[0] ^ 0x55));
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn encoded_null() {
    Diff::new(entry!(0x00ed_0f89, process::encoded_null() -> u32))
        .common()
        .translation_calls_plainly(&[0x00ed0f17])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x0090_0000])])
        .setup(|e, case| {
            core_world(e);
            let tls = case.word(0);
            let function = case.word(1);
            e.mem.set_u32(0x011c_1cc0, 7);
            e.mem.set_u32(0x011c_1cbc, 3);
            e.register_double(0x00fd_f044, move |_, _| {
                if tls == 0 {
                    ret(0)
                } else {
                    ret(0x0090_1000)
                }
            });
            e.register(0x0090_1000, |_, _| ret(PTD));
            e.mem.set_u32(PTD + 0x1f8, function);
            if function != 0 {
                e.register(function, |_, a| ret(a[0] ^ 0x55));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_flsgetvalue() {
    Diff::new(entry!(0x00ed_100d, process::set_flsgetvalue() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            core_world(e);
            let tls = case.word(0);
            e.mem.set_u32(0x011c_1cc0, 7);
            e.mem.set_u32(0x011c_1cbc, 0xffff_ffff);
            e.mem.set_u32(0x0126_fe04, 0x0090_0000);
            e.register_double(0x00fd_f044, move |_, _| {
                if tls == 0 {
                    ret(0)
                } else {
                    ret(0x0090_1000)
                }
            });
            e.register(0x00fd_f04c, |_, _| ret(1));
            e.register(0x0090_1000, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_tls_alloc() {
    Diff::new(entry!(0x00ed_1004, process::crt_tls_alloc(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            core_world(e);
            let answer = case.word(0);
            e.register_double(0x00fd_f048, move |_, _| ret(answer));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_waiting_on_module_handle() {
    Diff::new(entry!(
        0x00eccc25,
        process::crt_waiting_on_module_handle(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(500)
    .setup(|e, case| {
        core_world(e);
        let handle = case.word(0);
        e.register_double(0x00fd_f198, move |_, _| ret(handle));
        vec![0x010f_29e8]
    })
    .run()
    .assert_same();
}

#[test]
fn amsg_exit() {
    Diff::new(entry!(0x00eccc55, process::amsg_exit(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            core_world(e);
            e.register(0x00ed_2ab7, |_, _| ret(0));
            e.register(0x00ed_290c, |_, _| ret(0));
            e.mem.set_u32(0x011c_19c0, 0x0090_0000);
            e.register(0x0090_0000, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn exit_quick() {
    Diff::new(entry!(0x00eccedb, process::exit_quick(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            core_world(e);
            e.register(0x00eccd99, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_exit_process() {
    Diff::new(entry!(0x00eccca9, process::crt_exit_process(i32)))
        .common()
        .inputs(&[Input::Word])
        .expect_stops(|_| true)
        .setup(|e, case| {
            core_world(e);
            e.register(0x00fd_f0ec, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_pointers() {
    Diff::new(entry!(0x00eccf0f, process::init_pointers()))
        .common()
        .translation_calls_plainly(&[0x00ed0f17])
        .inputs(&[])
        .setup(|e, _| {
            core_world(e);
            e.register(0x00ec_7af9, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn mtterm() {
    Diff::new(entry!(0x00ed1041, process::mtterm()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            core_world(e);
            let word = case.word(0);
            e.mem
                .set_u32(0x011c_1cbc, if word & 1 != 0 { 0xffff_ffff } else { 3 });
            e.mem
                .set_u32(0x011c_1cc0, if word & 2 != 0 { 0xffff_ffff } else { 4 });
            e.mem.set_u32(0x0126_fe0c, 0x0090_0000);
            e.register(0x0090_0000, |_, _| ret(1));
            e.register(0x00ed_de08, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00ed1153() {
    Diff::new(entry!(0x00ed_1153, process::fn_00ed1153()))
        .common()
        .inputs(&[])
        .translation_calls_plainly(&[0x00edde5f])
        .setup(|e, _| {
            core_world(e);
            lock_table(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn initptd() {
    Diff::new(entry!(0x00ed107e, process::initptd(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0x011c_2320])])
        .translation_calls_plainly(&[0x00eddf39, 0x00edde5f, 0x00ed115c])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            let block = OUT + 0x400;
            e.mem.set_u32(0x011c_23f8, 0x011c_2320);
            e.mem.set_u32(0x011c_2310, 0);
            vec![block, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The locale reference counting and release (core-001) ----

/// A locale info at [`OUT`] + 0x200: its own count and the counts of its `lconv`, categories and
/// `lc_time`, each a block whose first word is `count`.
fn locale_info(e: &mut Engine, count: u32) {
    let info = OUT + 0x200;
    e.mem.set_u32(info, count);
    for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
        let block = OUT + 0x300 + offset;
        e.mem.set_u32(info + offset, block);
        e.mem.set_u32(block, count);
    }
    let mut category = info + 0x50;
    for i in 0..6u32 {
        e.mem.set_u32(category - 8, OUT + 0x400 + i * 0x20);
        e.mem.set_u32(category, OUT + 0x500 + i * 0x10);
        e.mem.set_u32(category - 4, 1);
        e.mem.set_u32(category + 4, OUT + 0x600 + i * 0x10);
        category += 0x10;
    }
    e.mem.set_u32(info + 0xd4, OUT + 0x700);
    e.mem.set_u32(OUT + 0x700 + 0xb4, count);
    e.mem.set_u32(info + 0xbc, OUT + 0x800);
}

#[test]
fn locale_references() {
    Diff::new(entry!(0x00ec_f5b6, locale::addlocaleref(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            core_world(e);
            locale_info(e, case.word(0));
            vec![OUT + 0x200]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ec_f645,
        locale::removelocaleref(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, OUT + 0x200])])
    .setup(|e, case| {
        core_world(e);
        locale_info(e, 1);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_tlocinfo_ex_nolock() {
    Diff::new(entry!(
        0x00ec_f704,
        locale::update_tlocinfo_ex_nolock(u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, OUT + 0x210]),
        Input::Of(&[0, OUT + 0x200, 0x011c_2320]),
        Input::Of(&[0, OUT + 0x200]),
    ])
    .setup(|e, case| {
        core_world(e);
        let slot = case.word(0);
        let info = case.word(1);
        let old = case.word(2);
        locale_info(e, 1);
        e.mem.set_u32(OUT + 0x210, old);
        if old == OUT + 0x200 {
            // The old info has a count, so the release only lowers it.
            e.mem.set_u32(old, 1);
        }
        vec![slot, info]
    })
    .run()
    .assert_same();
}

#[test]
fn update_tlocinfo() {
    Diff::new(entry!(0x00ec_f742, locale::update_tlocinfo() -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .translation_calls_plainly(&[0x00ed11de])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            e.mem
                .set_u32(PTD + 0x6c, if case.word(0) == 0 { 0 } else { OUT + 0x200 });
            e.mem.set_u32(PTD + 0x70, case.word(1));
            e.mem.set_u32(0x011c_2310, 2);
            e.mem
                .set_u32(0x011c_23f8, if case.word(2) == 0 { 0 } else { OUT + 0x200 });
            e.mem.set_u32(OUT + 0x200, 1);
            // The program-ending path.
            e.register(0x00ed_2ab7, |_, _| ret(0));
            e.register(0x00ed_290c, |_, _| ret(0));
            e.mem.set_u32(0x011c_19c0, 0x0090_0000);
            e.register(0x0090_0000, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn freetlocinfo() {
    Diff::new(entry!(0x00ec_f46d, locale::freetlocinfo(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            core_world(e);
            for addr in [0x00ee_06e6, 0x00ee_04d7, 0x00ee_02c9] {
                e.register(addr, |_, _| Ret::default());
            }
            let info = e.mem.alloc(0x100);
            let full = case.word(0) == 1;
            let lconv = e.mem.alloc(8);
            e.mem.set_u32(info + 0xbc, lconv);
            for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
                let b = e.mem.alloc(8);
                e.mem.set_u32(info + offset, b);
                e.mem.set_u32(b, if full { 0 } else { 1 });
            }
            let table = e.mem.alloc(8);
            e.mem.set_u32(info + 0xc4, table + 0xfe);
            let lower = e.mem.alloc(8);
            e.mem.set_u32(info + 0xcc, lower + 0x80);
            let upper = e.mem.alloc(8);
            e.mem.set_u32(info + 0xd0, upper + 0x80);
            let time = e.mem.alloc(0x100);
            e.mem.set_u32(info + 0xd4, time);
            e.mem.set_u32(time + 0xb4, if full { 0 } else { 1 });
            let mut category = info + 0x50;
            for _ in 0..6 {
                e.mem.set_u32(category - 8, OUT);
                let name = e.mem.alloc(8);
                e.mem.set_u32(category, name);
                e.mem.set_u32(name, if full { 0 } else { 1 });
                e.mem.set_u32(category - 4, 1);
                let wide = e.mem.alloc(8);
                e.mem.set_u32(category + 4, wide);
                e.mem.set_u32(wide, if full { 0 } else { 1 });
                category += 0x10;
            }
            vec![info]
        })
        .run()
        .assert_same();
}

// ---- The Windows error mapping (core-001) ----

#[test]
fn get_errno_from_oserr() {
    Diff::new(entry!(0x00ec_85a1, error::get_errno_from_oserr(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[
            0,
            1,
            2,
            0x13,
            0x24,
            0x25,
            0xbc,
            0xca,
            0xcb,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            core_world(e);
            for (i, (code, errno)) in [(0u32, 5u32), (2, 2), (0x25, 0xd), (0xbc, 8)]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(0x011c_1758 + 8 * i as u32, *code);
                e.mem.set_u32(0x011c_1758 + 8 * i as u32 + 4, *errno);
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn doserrno() {
    Diff::new(entry!(0x00ec_85f6, error::doserrno() -> Ptr))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            core_world(e);
            let thread = if case.word(0) == 1 { PTD } else { 0 };
            e.register_double(0x00ed_1165, move |_, _| ret(thread));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn dosmaperr() {
    Diff::new(entry!(0x00ec_8609, error::dosmaperr(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 2, 0x13, 0xbc, 0xff])])
        .setup(|e, case| {
            core_world(e);
            e.mem.set_u32(0x011c_1758, 2);
            e.mem.set_u32(0x011c_1758 + 4, 2);
            // The thread has a block, so `_doserrno` is its +0xC.
            e.mem.set_u32(PTD + 0xc, 0);
            e.register(0x00ed_1165, |_, _| ret(PTD));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The stdio streams and their locks (core-001) ----

/// A `FILE` at [`OUT`] + 0x100.
const STREAM: u32 = OUT + 0x100;

#[test]
fn stream_locks() {
    Diff::new(entry!(0x00ec_e01b, stdio::lock_file(Ptr)))
        .common()
        .translation_calls_plainly(&[0x00eddf39])
        .inputs(&[Input::Of(&[0, 0x20, 0x100])])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            let stream = if case.word(0) < 0x100 {
                0x011c_1a08 + case.word(0)
            } else {
                STREAM
            };
            vec![stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_e08e, stdio::unlock_file(Ptr)))
        .common()
        .translation_calls_plainly(&[0x00edde5f])
        .inputs(&[Input::Of(&[0, 0x20, 0x100])])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            let stream = if case.word(0) < 0x100 {
                0x011c_1a08 + case.word(0)
            } else {
                STREAM
            };
            vec![stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_e05c, stdio::lock_file2(i32, Ptr)))
        .common()
        .translation_calls_plainly(&[0x00eddf39])
        .inputs(&[
            Input::Of(&[0, 0x13, 0x14, -1i32 as u32]),
            Input::Of(&[0x011c_1a08, STREAM]),
        ])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_e0ca, stdio::unlock_file2(i32, Ptr)))
        .common()
        .translation_calls_plainly(&[0x00edde5f])
        .inputs(&[
            Input::Of(&[0, 0x13, 0x14, -1i32 as u32]),
            Input::Of(&[0x011c_1a08, STREAM]),
        ])
        .setup(|e, case| {
            core_world(e);
            lock_table(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn iob_func() {
    Diff::new(entry!(0x00ec_df44, stdio::iob_func() -> Ptr))
        .common()
        .inputs(&[])
        .setup(|e, _| {
            core_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn get_printf_count_output() {
    Diff::new(entry!(
        0x00ec_9df9,
        stdio::get_printf_count_output() -> u32
    ))
    .common()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        core_world(e);
        e.mem.set_u32(0x011c_16bc, case.word(0));
        e.mem.set_u32(0x0126_fda8, case.word(1));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn flush() {
    Diff::new(entry!(0x00ec_d8e6, stdio::flush(Ptr) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 0x100, 0x102]),
            Input::Of(&[0, 0x80]),
            Input::Of(&[0, 1, 2, 4]),
        ])
        .setup(|e, case| {
            core_world(e);
            e.mem.set_u32(STREAM + 0xc, case.word(0));
            e.mem.set_u32(STREAM + 8, OUT + 0x200);
            e.mem.set_u32(STREAM, OUT + 0x200 + case.word(2));
            e.mem.set_u32(STREAM + 4, 5);
            e.mem.set_u32(STREAM + 0x10, 3);
            // The handle's ioinfo entry, open, with its lock set up.
            e.mem.set_u32(0x0127_0960, OUT + 0x500);
            e.mem.set_u32(0x0127_094c, 0x40);
            e.mem.set_u32(OUT + 0x500 + 0xc0 + 4, 1);
            e.mem.set_u32(OUT + 0x500 + 0xc0 + 8, 1);
            let short = case.word(1);
            e.register_double(0x00ed_c010, move |_, a| ret(a[2].wrapping_sub(short)));
            vec![STREAM]
        })
        .run()
        .assert_same();
}

#[test]
fn fclose_nolock() {
    Diff::new(entry!(0x00ec_9890, stdio::fclose_nolock(Ptr) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x83]),
            Input::Of(&[0, 0x10]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            core_world(e);
            let stream = if case.word(1) == 0 { 0 } else { STREAM };
            if stream != 0 {
                e.mem.set_u8(stream + 0xc, case.word(0) as u8);
                if case.word(2) == 1 {
                    let name = e.mem.alloc(8);
                    e.mem.set_u32(stream + 0x1c, name);
                }
            }
            e.register(0x00ed_8207, |_, _| Ret::default());
            e.register(0x00ed_806c, |_, _| ret(3));
            let close = if case.word(2) == 1 { -1i32 } else { 0 };
            e.register_double(0x00ed_813a, move |_, _| ret(close as u32));
            vec![stream]
        })
        .run()
        .assert_same();
}

/// The paths and modes `fsopen` and `fopen` test: null, a string, an empty string.
fn open_strings(e: &mut Engine) {
    cstr_at(e, PAGE + 0x400, b"file");
    cstr_at(e, PAGE + 0x410, b"");
    cstr_at(e, PAGE + 0x420, b"r");
}

#[test]
fn fsopen() {
    Diff::new(entry!(0x00ec_9983, stdio::fsopen(Ptr, Ptr, u32) -> Ptr))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            core_world(e);
            open_strings(e);
            let paths = [0, PAGE + 0x400, PAGE + 0x410];
            let modes = [0, PAGE + 0x420, PAGE + 0x410];
            let got_stream = case.word(2) == 1;
            e.register_double(0x00ed_8501, move |_, _| {
                ret(if got_stream { STREAM } else { 0 })
            });
            e.register(0x00ed_8238, |_, _| ret(OUT + 0x120));
            vec![
                paths[case.word(0) as usize % 3],
                modes[case.word(1) as usize % 3],
                0x40,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn fopen() {
    Diff::new(entry!(0x00ec_9a47, stdio::fopen(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            core_world(e);
            open_strings(e);
            let paths = [0, PAGE + 0x400, PAGE + 0x410];
            let modes = [0, PAGE + 0x420, PAGE + 0x410];
            e.register(0x00ed_8501, |_, _| ret(STREAM));
            e.register(0x00ed_8238, |_, _| ret(OUT + 0x120));
            vec![
                paths[case.word(0) as usize % 3],
                modes[case.word(1) as usize % 3],
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn fwrite() {
    Diff::new(entry!(0x00ec_b086, stdio::fwrite(Ptr, u32, u32, Ptr) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            core_world(e);
            let stream = if case.word(3) == 0 { 0 } else { STREAM };
            if stream != 0 {
                e.mem.set_u32(stream + 0xc, 0);
                e.mem.set_u32(stream + 0x18, 0);
            }
            cstr_at(e, PAGE + 0x400, b"abc");
            e.register(0x00ed_2d64, |_, _| ret(0));
            e.register(0x00ed_806c, |_, _| ret(3));
            e.register(0x00ed_c743, |_, _| ret(1));
            vec![PAGE + 0x400, case.word(1), case.word(2), stream]
        })
        .run()
        .assert_same();
}

#[test]
fn fwrite_nolock() {
    // The family is not named: the typed calls go by address to the translations of `memcpy`
    // and `flush`, which is what the translation does too (their own tests run them native).
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .common()
    .translation_calls_plainly(&[0x00ec44d0, 0x00ec85e3, 0x00ec7c30])
    .inputs(&[
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 1, 3, 0x20]),
        Input::Of(&[0, 1, 3, 0xffff_ffff]),
        Input::Of(&[0, 0x108, 8, 0x100]),
        Input::Flag,
    ])
    .setup(|e, case| {
        core_world(e);
        e.mem.set_u32(STREAM + 0xc, case.word(3));
        e.mem.set_u32(STREAM + 4, case.word(2));
        e.mem.set_u32(STREAM + 8, OUT + 0x200);
        e.mem.set_u32(STREAM, OUT + 0x300);
        e.mem.set_u32(STREAM + 0x18, 0x40);
        e.mem.set_u32(STREAM + 0x10, 3);
        // The handle's ioinfo entry, open, with its lock set up.
        e.mem.set_u32(0x0127_0960, OUT + 0x500);
        e.mem.set_u32(0x0127_094c, 0x40);
        e.mem.set_u32(OUT + 0x500 + 0xc0 + 4, 1);
        e.mem.set_u32(OUT + 0x500 + 0xc0 + 8, 1);
        for i in 0..0x100u32 {
            e.mem.set_u8(PAGE + 0x400 + i, (i * 3) as u8);
        }
        e.register(0x00ed_2d64, |_, _| ret(0));
        e.register(0x00ed_c010, |_, a| ret(a[2]));
        let buffer = if case.word(4) == 1 { PAGE + 0x400 } else { 0 };
        vec![buffer, case.word(0), case.word(1), STREAM]
    })
    .run()
    .assert_same();
}

#[test]
fn fprintf() {
    Diff::new((0x00ec_9774, stdio::fprintf_entry as AbiFn))
        .common()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x40, 0x80]),
            Input::Word,
        ])
        .setup(|e, case| {
            core_world(e);
            let stream = if case.word(0) == 0 { 0 } else { STREAM };
            if stream != 0 {
                e.mem.set_u8(stream + 0xc, case.word(2) as u8);
                e.mem.set_u32(stream + 0x10, 3);
            }
            cstr_at(e, PAGE + 0x400, b"%d");
            // The handle's ioinfo entry.
            e.mem.set_u32(0x0127_0960 + 0, OUT + 0x500);
            e.mem.set_u8(OUT + 0x500 + 0x24, case.word(2) as u8);
            e.register(0x00ed_806c, |_, _| ret(3));
            e.register(0x00ed_7d48, |_, _| ret(0));
            e.register(0x00ed_2f21, |_, _| ret(7));
            e.register(0x00ed_7de4, |_, _| Ret::default());
            let format = if case.word(1) == 0 { 0 } else { PAGE + 0x400 };
            vec![stream, format, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn vsnprintf() {
    Diff::new(entry!(
        0x00ec_ddf1,
        stdio::vsnprintf(Ptr, u32, Ptr, u32) -> i32
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        core_world(e);
        e.register(0x00ec_dd3e, |_, a| {
            assert_eq!(a[3], 0);
            ret(a[1])
        });
        cstr_at(e, PAGE + 0x400, b"%d");
        vec![OUT + 0x10, case.word(0), PAGE + 0x400, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn access_s() {
    // A path found: its attributes decide (a plain file, a directory, a read-only file).
    Diff::new(entry!(0x00ec_be7c, stdio::access_s(Ptr, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, PAGE + 0x400]),
            Input::Of(&[0, 2, 4, 6, 1, 3]),
            Input::Of(&[0, 0x10, 1, 0x11]),
        ])
        .setup(|e, case| {
            core_world(e);
            cstr_at(e, PAGE + 0x400, b"file");
            let attributes = case.word(2);
            e.register_double(0x00fd_f160, move |_, _| ret(attributes));
            e.register(0x00ed_1165, |_, _| ret(PTD));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    // A path whose attributes fail: the Windows error maps to `errno`.
    Diff::new(entry!(0x00ec_be7c, stdio::access_s(Ptr, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[PAGE + 0x400]), Input::Of(&[0, 2]), Input::Word])
        .setup(|e, case| {
            core_world(e);
            cstr_at(e, PAGE + 0x400, b"file");
            e.register(0x00fd_f160, |_, _| ret(0xffff_ffff));
            let code = case.word(2);
            e.register_double(0x00fd_f094, move |_, _| ret(code));
            e.mem.set_u32(0x011c_1758, 2);
            e.mem.set_u32(0x011c_1758 + 4, 2);
            e.register(0x00ed_1165, |_, _| ret(PTD));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn access() {
    Diff::new(entry!(0x00ec_bf05, stdio::access(Ptr, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, PAGE + 0x400]),
            Input::Of(&[0, 2, 4, 6, 1, 3]),
            Input::Of(&[0, 0x10, 1, 0x11, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            core_world(e);
            cstr_at(e, PAGE + 0x400, b"file");
            let attributes = case.word(2);
            e.register_double(0x00fd_f160, move |_, _| ret(attributes));
            e.register(0x00fd_f094, |_, _| ret(2));
            e.mem.set_u32(0x011c_1758, 2);
            e.mem.set_u32(0x011c_1758 + 4, 2);
            e.register(0x00ed_1165, |_, _| ret(PTD));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The remaining maths, memory and string functions (core-001) ----

#[test]
fn gcvt() {
    Diff::new(entry!(0x00ec_dd16, math::gcvt(f64, i32, Ptr) -> Ptr))
        .common()
        .inputs(&[
            Input::F64,
            Input::Of(&[0, 1, 0xffff_ffff]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            core_world(e);
            let failed = case.word(2);
            e.register_double(0x00ec_dbf6, move |_, _| ret(failed));
            let mut w = words(case.f64(0)).to_vec();
            w.push(case.word(1));
            w.push(OUT + 0x10);
            w
        })
        .run()
        .assert_same();
}

#[test]
fn ceil() {
    Diff::new(entry!(0x00ec_9e10, math::ceil(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            // ceil's SSE2 constants and its round-up control word.
            e.mem.set_u64(0x010f_2000, 0x433);
            e.mem.set_u64(0x010f_1ff0, 1.0f64.to_bits());
            e.mem.set_u64(0x010f_2010, 0.0f64.to_bits());
            e.mem.set_u64(0x010f_2020, 0x7ff);
            e.mem.set_u64(0x010f_2030, (-0.0f64).to_bits());
            e.mem.set_u16(0x011c_278c, 0x0b3f);
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

#[test]
fn ci_asin() {
    Diff::new(entry!(0x00ec_9650, math::ci_asin(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            // The SSE2 body is not this batch's: a stand-in answers a third of the argument.
            e.register(0x00ed_7720, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) / 3.0,
                ..Ret::default()
            });
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

#[test]
fn aulldvrm() {
    Diff::new((0x00ec_c4f0, math::aulldvrm_entry as AbiFn))
        .common()
        .inputs(&[
            Input::Of(LOW_WORDS),
            Input::Of(HIGH_WORDS),
            Input::Of(&[1, 7, 0xffff_ffff, 0x8000_0000, 3]),
            Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000, 0x7fff_ffff, 2]),
        ])
        .max_cases(400)
        .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0)
        .run()
        .assert_same();
}

#[test]
fn time64() {
    Diff::new(entry!(0x00ec_adda, math::time64(Ptr) -> u64))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x100]),
            Input::Of(&[0, 1, 0xffff_ffff, 0xc00e980, 0xc998000, 0xd321680]),
            Input::Of(&[0, 1, 0xffff_ffff, 0x2e63075, 0x3270221]),
        ])
        .setup(|e, case| {
            core_world(e);
            let low = case.word(1);
            let high = case.word(2);
            e.map(0x00fd_f000, 0x1000);
            e.mem.set_u32(0x00fd_f184, 0x0090_0010);
            e.register_double(0x0090_0010, move |e, a| {
                e.mem.set_u32(a[0], low);
                e.mem.set_u32(a[0] + 4, high);
                Ret::default()
            });
            vec![if case.word(0) == 0 { 0 } else { OUT }]
        })
        .run()
        .assert_same();
}

#[test]
fn alloca_probe() {
    Diff::new(entry!(0x00ec_8660, mem::alloca_probe(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 4, 0x100, 0x2400, 0x2f00]),
            Input::Of(&[0x2f00]),
        ])
        .setup(|e, case| {
            core_world(e);
            let stack = e.mem.alloc(0x3000);
            let esp = stack + case.word(1);
            e.mem.set_u32(esp, 0x00c0_ffee);
            vec![case.word(0), esp]
        })
        .run()
        .assert_same();
    // A size above ESP: the new top borrows to 0, where the return address cannot be stored.
    Diff::new(entry!(0x00ec_8660, mem::alloca_probe(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0x2000]), Input::Of(&[0x1000])])
        .expect_stops(|_| true)
        .setup(|e, _| {
            core_world(e);
            e.map(0x1000, 0x1000);
            e.mem.set_u32(0x1000, 0xdead_beef);
            vec![0x2000, 0x1000]
        })
        .run()
        .assert_same();
}

#[test]
fn freea() {
    Diff::new(entry!(0x00ec_8e14, mem::freea(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 8, 0x10])])
        .setup(|e, case| {
            core_world(e);
            let block = e.mem.alloc(0x20);
            let marker = match case.word(0) {
                8 => 0xdddd,
                0x10 => 0,
                _ => 0xcccc,
            };
            e.mem.set_u32(block, marker);
            vec![block + 8]
        })
        .run()
        .assert_same();
}

#[test]
fn strcat() {
    Diff::new(entry!(0x00ec_6380, string::strcat(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1, 8]), Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            core_world(e);
            cstr_at(e, PAGE, b"hello");
            cstr_at(e, PAGE + 0x10, b"");
            cstr_at(e, PAGE + 0x20, b" world");
            cstr_at(e, PAGE + 0x200 + case.word(1), b"tail");
            vec![PAGE + case.word(0), PAGE + 0x200 + case.word(1)]
        })
        .run()
        .assert_same();
}

/// The texts `strtoxl` reads, at [`PAGE`] + 0x400.
const TEXT_STRINGS: &[u32] = &[
    PAGE + 0x400,
    PAGE + 0x410,
    PAGE + 0x420,
    PAGE + 0x440,
    PAGE + 0x460,
    PAGE + 0x470,
    PAGE + 0x480,
    PAGE + 0x490,
    0,
];

/// The world `strtoxl` and `strtol` read: the texts, a locale info with its ctype table, the
/// locale object and a thread that keeps its own locale. Answers the info's address.
fn strtoxl_world(e: &mut Engine, mb_cur_max: u32) -> u32 {
    cstr_at(e, PAGE + 0x400, b"123");
    cstr_at(e, PAGE + 0x410, b"0x1f");
    cstr_at(e, PAGE + 0x420, b"  -42xyz");
    cstr_at(e, PAGE + 0x440, b"999999999999999999999");
    cstr_at(e, PAGE + 0x460, b"z");
    cstr_at(e, PAGE + 0x470, b"+7");
    cstr_at(e, PAGE + 0x480, b"");
    cstr_at(e, PAGE + 0x490, b"4294967295");
    let info = OUT + 0x200;
    e.mem.set_u32(info + 0xac, mb_cur_max);
    e.mem.set_u32(info + 0xc8, OUT + 0x300);
    for c in 0..=0xffu32 {
        let kind = if (0x30..=0x39).contains(&c) {
            4
        } else if (0x41..=0x46).contains(&c) || (0x61..=0x66).contains(&c) {
            0x103
        } else if c == 0x20 {
            8
        } else {
            0
        };
        e.mem.set_u16(OUT + 0x300 + c * 2, kind);
    }
    e.register(0x00ed_41e7, |_, a| ret(if a[0] == 0x20 { 8 } else { 0 }));
    e.mem.set_u32(0x011c_2400, info);
    e.mem.set_u32(0x011c_2404, 0x011c_1df0);
    e.mem.set_u32(PTD + 0x6c, info);
    e.mem.set_u32(PTD + 0x68, 0x011c_1df0);
    e.mem.set_u32(PTD + 0x70, 2);
    e.mem.set_u32(0x011c_2310, 2);
    info
}

#[test]
fn strtoxl() {
    Diff::new(entry!(
        0x00ec_8ad9,
        string::strtoxl(u32, u32, u32, i32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Flag,
        Input::Of(&[0, 2, 8, 10, 16, 36, 1, 0x25, -1i32 as u32]),
        Input::Of(&[0, 1, 2, 8]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(400)
    .translation_calls_plainly(&[0x00ed11de])
    .setup(|e, case| {
        core_world(e);
        strtoxl_world(e, case.word(5));
        let locale = if case.word(0) == 1 { 0x011c_2400 } else { 0 };
        let end = if case.word(2) == 1 { OUT + 0x10 } else { 0 };
        vec![
            locale,
            TEXT_STRINGS[case.word(1) as usize % TEXT_STRINGS.len()],
            end,
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn strtol() {
    Diff::new(entry!(0x00ec_8d08, string::strtol(u32, u32, i32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Flag,
            Input::Of(&[0, 2, 8, 10, 16, 36, 1, 0x25]),
            Input::Flag,
        ])
        .max_cases(200)
        .translation_calls_plainly(&[0x00ed11de])
        .setup(|e, case| {
            core_world(e);
            strtoxl_world(e, 1);
            e.mem.set_u32(0x0126_fdf4, case.word(3));
            let end = if case.word(1) == 1 { OUT + 0x10 } else { 0 };
            vec![
                TEXT_STRINGS[case.word(0) as usize % TEXT_STRINGS.len()],
                end,
                case.word(2),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn strncpy() {
    Diff::new(entry!(0x00ec_c7b0, string::strncpy(Ptr, Ptr, u32) -> Ptr))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 4, 0x100]),
            Input::Of(&[0, 1, 3, 0x10, 0x20, 0x21]),
            Input::Of(&[0, 1, 3, 4, 5, 8, 0x10]),
        ])
        .setup(|e, case| {
            core_world(e);
            cstr_at(e, PAGE + 0x800, b"abc");
            cstr_at(e, PAGE + 0x810, b"");
            cstr_at(e, PAGE + 0x820, b"abcdef");
            for i in 0..0x40u32 {
                e.mem.set_u8(OUT + 0x400 + i, 0xaa);
            }
            vec![
                OUT + 0x400 + case.word(0),
                PAGE + 0x800 + case.word(1),
                case.word(2),
            ]
        })
        .run()
        .assert_same();
}
