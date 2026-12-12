//! The differential test of every typed function of the C runtime family (`engine_typed::crt`)
//! against its translation, under both control words (the family's row is `Threads::Both`). The
//! exe's constants the routines read are written where the exe has them; strings and buffers sit in
//! a page whose next page is unmapped, so a scan that read past the page of a byte the exe reads
//! would stop where the translation doesn't.
//!
//! What stands in: the thread's data as `__getptd_noexit` finds it ([`thread_data`]),
//! `RaiseException` (its import) and `__strnicmp_l`, each logging its words; everything else runs
//! translated. The case routines of a changed locale find the thread's ([`c_locale`]).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::units::crt::fdiv as fdiv_core;
use engine_typed::crt::{self, crt_a, crt_b, crt_c, crt_e, fdiv, glue, math, mem, string};

/// What the exception and trig natives (`seh.rs`, `trig.rs`) run in place rather than call, for
/// `typed_interface`'s check that no extender wraps them, no fix overrides them and no game patch
/// changes them: `__SEH_epilog4` (`00ed1759`, the `__except` blocks' leave), the x87 trig bodies
/// the loaders fall into (`00ec9fc8`, `00eca0f8`, `00eca628`) and the fast exit they jump to
/// (`00ed281e`), and the SSE2 cores the `cos`, `sin` and `tan` bodies fall into (`00ed979e`,
/// `00ed994e`, `00edb89e`).
#[allow(dead_code)]
const IN_PLACE: &[u32] = &[
    0x00ed_1759,
    0x00ec_9fc8,
    0x00ec_a0f8,
    0x00ec_a628,
    0x00ed_281e,
    0x00ed_979e,
    0x00ed_994e,
    0x00ed_b89e,
];

// Batch core-001: the rest of the runtime's own file, in four parts; batch core-013: the case and
// multibyte routines with `_stat64i32` (stat.rs) and the reading side of the streams (in stdio.rs).
// Batch unplaced-a-002: the game's own wrappers over runtime routines.
#[path = "typed_crt/game_wrappers.rs"]
mod game_wrappers;
#[path = "typed_crt/runtime.rs"]
mod runtime;
#[path = "typed_crt/stat.rs"]
mod stat;
#[path = "typed_crt/stdio.rs"]
mod stdio;
#[path = "typed_crt/text_arith.rs"]
mod text_arith;
#[path = "typed_crt/thread_data.rs"]
mod thread_data;
// Batch core-009, part b: the low-level write and the signal, path and error-mode files (its locale
// files are in `typed_crt_locale`).
#[path = "typed_crt/misc3.rs"]
mod misc3;
#[path = "typed_crt/write.rs"]
mod write;

// Batch core-009 (part a): the conversions, the C++ frame code, the files, the floating-point
// start-up and the stream positions.
#[path = "typed_crt/cvt.rs"]
mod cvt;
#[path = "typed_crt/cxxframe.rs"]
mod cxxframe;
#[path = "typed_crt/files.rs"]
mod files;
#[path = "typed_crt/fpinit.rs"]
mod fpinit;
#[path = "typed_crt/io2.rs"]
mod io2;

// Batch core-010: the formatted input and the text-to-float conversion.
#[path = "typed_crt/scanf.rs"]
mod scanf;

// Batch core-011: `units/crt/seh.rs`.
#[path = "typed_crt/seh.rs"]
mod seh;

// Batch core-012: the later runtime files, one each.
#[path = "typed_crt/misc6.rs"]
mod misc6;
#[path = "typed_crt/misc7.rs"]
mod misc7;
#[path = "typed_crt/misc8.rs"]
mod misc8;
#[path = "typed_crt/misc9.rs"]
mod misc9;
#[path = "typed_crt/printf.rs"]
mod printf;

// Batch core-012: the locale-name search, the class-hierarchy searches, the exit and heap locks,
// the small-block heap, `qsort` and the tables' start-up.
#[path = "typed_crt/exit_heap.rs"]
mod exit_heap;
#[path = "typed_crt/qualified.rs"]
mod qualified;
#[path = "typed_crt/rtti.rs"]
mod rtti;
#[path = "typed_crt/sbh.rs"]
mod sbh;
#[path = "typed_crt/sort.rs"]
mod sort;
#[path = "typed_crt/startup.rs"]
mod startup;

// Batch core-013: the local time and time zone, sine, cosine and tangent, and the wide-character
// conversions with `%a`.
#[path = "typed_crt/time.rs"]
mod time;
#[path = "typed_crt/trig.rs"]
mod trig;
#[path = "typed_crt/wide.rs"]
mod wide;

// Batch core-006: `units/crt/misc2.rs`, in two parts.
#[path = "typed_crt/misc2_a.rs"]
mod misc2_a;
#[path = "typed_crt/misc2_b.rs"]
mod misc2_b;
// Batch core-007: `units/crt/misc4.rs`.
#[path = "typed_crt/misc4.rs"]
mod misc4;
// Batch core-008: `units/crt/misc5.rs`.
#[path = "typed_crt/misc5.rs"]
mod misc5;

// Batch core-005: the x87 maths and their entries (a), the dispatch's two-operand half, the exits
// and the error reports (b), and the dispatchers, their tail and the SSE2 cores (c).
#[path = "typed_crt/math_a.rs"]
mod math_a;
#[path = "typed_crt/math_b.rs"]
mod math_b;
#[path = "typed_crt/math_c.rs"]
mod math_c;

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
/// What the handler `RaiseException` stands in for does: nonzero at +0 sets the record's first
/// word from +4, its enable word from +8 and its result from +0x10.
const HANDLER: u32 = 0x0503_0000;
/// The module handle `GetModuleHandleW` answers for `KERNEL32.DLL`.
const KERNEL32: u32 = 0x7c80_0000;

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

/// The exe's constants these routines read, the pages they live on, and the stand-ins. `_getptd`
/// (`00ed11de`) is a CRT native: it finds [`PTD`] through [`thread_data`].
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
    e.map(HANDLER, 0x1000);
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
    thread_data(e, PTD);
    // `RaiseException`: the code, then the `_FPIEEE_RECORD`'s words (the argument array's one word).
    e.register(0x00fd_f154, |e, a| {
        for w in &a[..3] {
            log(e, 0xf154, *w);
        }
        let record = e.mem.u32(a[3]);
        for offset in [0, 4, 8, 0xc, 0x10, 0x14, 0x20, 0x50, 0x54, 0x60] {
            log(e, 0xf155, e.mem.u32(record + offset));
        }
        if e.mem.u32(HANDLER) != 0 {
            e.mem.set_u32(record, e.mem.u32(HANDLER + 4));
            e.mem.set_u32(record + 8, e.mem.u32(HANDLER + 8));
            e.mem.set_u64(record + 0x50, e.mem.u64(HANDLER + 0x10));
        }
        ret(0)
    });
    // `__invoke_watson`, which the invalid-parameter report ends in without a handler (it ends the
    // process): logged instead.
    e.register(0x00ec_7b08, |e, a| {
        log(e, 0x7b08, a[0]);
        ret(0)
    });
    // `__strnicmp_l`: logs its first word and answers a mix of two.
    e.register(0x00ec_7dce, |e, a| locale_stand_in(e, 0x7dce, a));
    // The pointer-encoding chain's imports: with a thread block (whose cached pointers are 0) the
    // value passes unchanged; without one, `__encode_pointer` and `__decode_pointer` fall through
    // to `KERNEL32.DLL`'s, answered as the identity.
    e.register(0x00fd_f198, |_, _| ret(0x5000));
    e.register(0x00fd_f0ac, |_, _| ret(0x6000));
    e.register(0x00fd_f104, |_, _| ret(0));
    e.register(0x6000, |_, a| ret(a[0]));
}

/// `_pow10pos` (`011c2cb0`) and `_pow10neg` (`011c2e10`), the power-of-ten tables
/// `__multtenpow12` walks (`$I10_OUTPUT` and `__strgtold12_l` inline it): 10^(j * 8^g) for g 0..4
/// and j 1..7, then 10^4096, and their reciprocals. Each entry is computed from the exact power as
/// the exe's are (the translation's unit tests check them against the exe byte for byte): the top
/// 64 bits rounded to nearest (bytes 2-9), the next 16 rounded on their own (bytes 0-1), the
/// exponent biased by 0x3ffe (bytes 10-11). The bytes are worked out once per process: the exact
/// powers down to 10^-4096 took about 100 ms of every engine's setup in the test build.
fn pow10_tables(e: &mut Engine) {
    /// A big unsigned number in 32-bit limbs, least significant first.
    type Big = Vec<u32>;

    fn times_ten(a: &mut Big) {
        let mut carry = 0u64;
        for limb in a.iter_mut() {
            let v = u64::from(*limb) * 10 + carry;
            *limb = v as u32;
            carry = v >> 32;
        }
        if carry != 0 {
            a.push(carry as u32);
        }
    }

    fn bit(a: &Big, i: usize) -> bool {
        a.get(i / 32).is_some_and(|l| l >> (i % 32) & 1 != 0)
    }

    fn bit_length(a: &Big) -> usize {
        let top = a.iter().rposition(|&l| l != 0).unwrap();
        32 * top + (32 - a[top].leading_zeros() as usize)
    }

    /// `a >= b` for numbers of the same limb count.
    fn at_least(a: &Big, b: &Big) -> bool {
        for (x, y) in a.iter().rev().zip(b.iter().rev()) {
            if x != y {
                return x > y;
            }
        }
        true
    }

    fn subtract(a: &mut Big, b: &Big) {
        let mut borrow = 0i64;
        for (x, y) in a.iter_mut().zip(b.iter()) {
            let v = i64::from(*x) - i64::from(*y) - borrow;
            *x = v as u32;
            borrow = i64::from(v < 0);
        }
    }

    fn double(a: &mut Big) {
        let mut carry = 0u32;
        for limb in a.iter_mut() {
            let next = *limb >> 31;
            *limb = *limb << 1 | carry;
            carry = next;
        }
    }

    /// The first 81 bits of 10^k from its leading one, and the binary exponent `e` with
    /// 10^k = 0.b0b1.. * 2^e.
    fn power_bits(k: i32) -> ([bool; 81], i32) {
        let mut ten: Big = vec![1];
        for _ in 0..k.unsigned_abs() {
            times_ten(&mut ten);
        }
        let mut out = [false; 81];
        if k >= 0 {
            let length = bit_length(&ten);
            for (i, b) in out.iter_mut().enumerate() {
                *b = i < length && bit(&ten, length - 1 - i);
            }
            return (out, length as i32);
        }
        ten.push(0);
        let mut rest: Big = vec![0; ten.len()];
        rest[0] = 1;
        let mut place = 0i32;
        let mut first = None;
        let mut taken = 0;
        while taken < out.len() {
            double(&mut rest);
            place += 1;
            let one = at_least(&rest, &ten);
            if one {
                subtract(&mut rest, &ten);
                first.get_or_insert(place);
            }
            if first.is_some() {
                out[taken] = one;
                taken += 1;
            }
        }
        (out, 1 - first.unwrap())
    }

    fn entry(k: i32) -> [u8; 12] {
        let (bits, exponent) = power_bits(k);
        let take =
            |range: std::ops::Range<usize>| range.fold(0u64, |v, i| v << 1 | u64::from(bits[i]));
        let high = take(0..64).wrapping_add(u64::from(bits[64]));
        let low = (take(64..80) as u16).wrapping_add(u16::from(bits[80]));
        let mut out = [0u8; 12];
        out[0..2].copy_from_slice(&low.to_le_bytes());
        out[2..10].copy_from_slice(&high.to_le_bytes());
        out[10..12].copy_from_slice(&((exponent + 0x3ffe) as u16).to_le_bytes());
        out
    }

    static TABLES: std::sync::OnceLock<[(u32, Vec<u8>); 2]> = std::sync::OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        let mut powers = Vec::new();
        for g in 0..4 {
            for j in 1..=7 {
                powers.push(j * 8i32.pow(g));
            }
        }
        powers.push(4096);
        let table = |sign: i32| powers.iter().flat_map(|k| entry(sign * k)).collect();
        [(0x011c_2cb0, table(1)), (0x011c_2e10, table(-1))]
    });
    for (at, bytes) in tables {
        e.mem.write(*at, bytes);
    }
}

/// The thread's locale, which `_LocaleUpdate` finds when no locale is given, at the end of the
/// thread's data page: a locale info (`mb_cur_max` 1, no `LC_CTYPE` handle) with a ctype table, a
/// lower-case and an upper-case map (ASCII and Latin-1 letters), and an empty multibyte info, both
/// the global ones. `__crtLCMapStringA_stat` answers 0 (its mode word 3), so a character above 0xff
/// stays.
fn c_locale(e: &mut Engine) {
    const INFO: u32 = PTD + 0x800;
    const MBC: u32 = PTD + 0x900;
    const CTYPE: u32 = PTD + 0xc00;
    const LOWER: u32 = PTD + 0xe00;
    const UPPER: u32 = PTD + 0xf00;
    e.mem.set_u32(INFO + 0xac, 1);
    e.mem.set_u32(INFO + 0xc8, CTYPE);
    e.mem.set_u32(INFO + 0xcc, LOWER);
    e.mem.set_u32(INFO + 0xd0, UPPER);
    for c in 0..=0xffu32 {
        let upper = c.wrapping_sub(0x41) <= 0x19 || ((0xc0..=0xde).contains(&c) && c != 0xd7);
        let lower = c.wrapping_sub(0x61) <= 0x19 || ((0xe0..=0xfe).contains(&c) && c != 0xf7);
        let kind = if upper {
            0x101
        } else if lower {
            0x102
        } else if (0x30..=0x39).contains(&c) {
            0x84
        } else if c == 0x20 || (9..=0xd).contains(&c) {
            0x48
        } else {
            0
        };
        e.mem.set_u16(CTYPE + 2 * c, kind);
        e.mem
            .set_u8(LOWER + c, (if upper { c + 0x20 } else { c }) as u8);
        e.mem
            .set_u8(UPPER + c, (if lower { c - 0x20 } else { c }) as u8);
    }
    e.mem.set_u32(PTD + 0x68, MBC);
    e.mem.set_u32(PTD + 0x6c, INFO);
    e.mem.set_u32(0x011c_2218, MBC);
    e.mem.set_u32(0x011c_23f8, INFO);
    e.mem.set_u32(0x0126_fdf8, 3);
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`, which `___set_flsgetvalue`, the crt family's, reads) hands it back,
/// and `GetLastError` and `SetLastError` keep the last error. Without a block, `__calloc_crt`
/// (`00ed0d24`) has no memory for a new one, so the thread has no data (0).
fn thread_data(e: &mut Engine, block: u32) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |e, _| {
        log(e, 0x1165, 0);
        ret(block)
    });
    if block == 0 {
        e.register(0x00ed_0d24, |_, _| ret(0));
    }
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

/// The words `0..N`: one per case of a table a test indexes.
const fn indexes<const N: usize>() -> [u32; N] {
    let mut words = [0; N];
    let mut i = 0;
    while i < N {
        words[i] = i as u32;
        i += 1;
    }
    words
}

trait Common {
    fn common(self) -> Diff;

    /// [`Common::common`] without the family, its members going by address: for a test whose setup
    /// doubles a function the family holds, or may hold once another piece of the runtime is native.
    /// Every member runs translated on both sides there; the direct calls into them are compared in
    /// their own tests.
    fn by_address(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
            .max_cases(160)
    }

    fn by_address(self) -> Diff {
        let members: Vec<u32> = (crt::CRT.funcs)().iter().map(|f| f.0).collect();
        self.family(&leaf::LEAVES)
            .goes_by_address(&members)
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

/// `__raise_exc`: `__raise_exc_ex` (a native of this family) with doubles, over the flags, the
/// control words and operands.
#[test]
fn raise_exc() {
    Diff::new(entry!(
        0x00ed_5531,
        math::raise_exc(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(HANDLE_FLAGS),
        Input::Of(HANDLE_CONTROLS),
        Input::F64,
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(with(|e, case| {
        let (record, control) = (OUT + 0x200, OUT + 0x300);
        e.mem.set_u32(control, case.word(1));
        e.mem.set_u64(OUT + 0x310, case.f64(2).to_bits());
        e.mem.set_u64(OUT + 0x318, (-case.f64(2)).to_bits());
        e.mem.set_u32(HANDLER, case.word(3));
        e.mem.set_u32(HANDLER + 4, 0x1d);
        e.mem.set_u32(HANDLER + 8, 0x15);
        e.mem.set_u64(HANDLER + 0x10, 0x7ff4_0000_0000_0001);
        vec![
            record,
            control,
            case.word(0),
            0x1a,
            OUT + 0x310,
            OUT + 0x318,
        ]
    }))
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
                thread_data(e, 0);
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
        .sets_control_word()
        .inputs(&[Input::F64, Input::F64, Input::Of(&[0])])
        .setup(with(|e, case| {
            math_descriptors(e);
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
        .setup(with(|e, case| {
            c_locale(e);
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

#[test]
fn toupper() {
    Diff::new(entry!(0x00ec_a7f4, string::toupper(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 0x10])])
        .setup(with(|e, case| {
            c_locale(e);
            vec![case.word(0)]
        }))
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
        .setup(with(|e, case| {
            c_locale(e);
            vec![case.word(0), case.word(1)]
        }))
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

// ---- The SSE2 maths entries, atan2 and the start-up and I/O routines ----

/// [`world`] with every page of the maths bodies' constants (`010e0000`..`01100000`) mapped, and
/// the pointer-encoding chain's imports answered: `KERNEL32` at `0x5000`, its `EncodePointer` at
/// `0x6000` (the value passed through). The thread keeps [`world`]'s block, so `_errno` finds it.
fn crte_world(e: &mut Engine) {
    world(e);
    e.map(0x010e_0000, 0x2_0000);
    // The logarithms' denormal scales: a power of two, or a denormal argument would scale to
    // zero and stay a denormal for good.
    e.mem.set_u64(0x010f_c600, 0x4330_0000_0000_0000);
    e.mem.set_u64(0x010f_d410, 0x4330_0000_0000_0000);
    e.register(0x00fd_f198, |_, _| ret(0x5000));
    e.register(0x00fd_f0ac, |_, _| ret(0x6000));
    e.register(0x00fd_f104, |_, _| ret(0));
    e.register(0x6000, |_, a| ret(a[0]));
}

/// `atan2`'s descriptor (`011c26a0`) and handler table, and the `FXAM` class table, as the exe has
/// them.
fn crte_atan2_descriptor(e: &mut Engine) {
    let at = 0x011c_26a0;
    e.mem.write(at, b"\x05atan2");
    e.mem.write(at + 0xd, &[2, 0x10]);
    for (i, target) in [
        0x00ed_7cbcu32,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_7d38,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_26f6,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(at + 0x10 + 4 * i as u32, target);
    }
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
}

#[test]
fn crte_acos_sse2_register() {
    Diff::new(entry!(0x00ed_9b00, crt_e::acos_sse2_register(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_9b1e])
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_atan_sse2_register() {
    Diff::new(entry!(0x00ed_5d80, crt_e::atan_sse2_register(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_5d9e])
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_exp_sse2_register() {
    Diff::new(entry!(0x00ed_bd50, crt_e::exp_sse2_register(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_bd6e])
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_log_sse2_register() {
    Diff::new(entry!(0x00ed_bae0, crt_e::log_sse2_register(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_bafe])
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_log10_sse2_register() {
    Diff::new(entry!(0x00ed_d160, crt_e::log10_sse2_register(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_d17e])
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            log10_tables(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_atan2() {
    Diff::new(entry!(0x00ec_9760, crt_e::atan2(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            crte_world(e);
            crte_atan2_descriptor(e);
            words(case.f64(0))
                .into_iter()
                .chain(words(case.f64(1)))
                .collect()
        })
        .run()
        .assert_same();
}

#[test]
fn crte_initp_eh_hooks() {
    Diff::new(entry!(0x00ed_1538, crt_e::initp_eh_hooks(u32)))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            crte_world(e);
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn crte_fileno() {
    Diff::new(entry!(0x00ed_806c, crt_e::fileno(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, OUT, OUT + 0x10])])
        .setup(|e, case| {
            crte_world(e);
            e.mem.set_u32(OUT + 0x10, 3);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn crte_freea() {
    Diff::new(entry!(0x00ec_8e14, crt_e::freea(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            crte_world(e);
            let heap = e.mem.alloc(0x20);
            e.mem.set_u32(heap, 0xdddd);
            let stack = e.mem.alloc(0x20);
            e.mem.set_u32(stack, 0xcccc);
            vec![match case.word(0) {
                0 => 0,
                1 => heap + 8,
                _ => stack + 8,
            }]
        })
        .run()
        .assert_same();
}

// ---- The SSE2 maths entry points and the small routines ----

/// The pages the SSE2 maths constants and tables live on, mapped where the exe has them.
const CRTD_PAGES: &[u32] = &[
    0x010f_3000,
    0x010f_4000,
    0x010f_9000,
    0x010f_a000,
    0x010f_c000,
    0x010f_d000,
    0x010f_f000,
];

/// [`world`] plus the SSE2 maths pages.
fn crtd_world(e: &mut Engine) {
    world(e);
    for page in CRTD_PAGES {
        e.map(*page, 0x1000);
    }
    // The logarithms' denormal scales: a power of two, or a denormal argument would scale to
    // zero and stay a denormal for good.
    e.mem.set_u64(0x010f_c600, 0x4330_0000_0000_0000);
    e.mem.set_u64(0x010f_d410, 0x4330_0000_0000_0000);
}

/// A setup from a function of the case: [`crtd_world`], the globals from the case's last word, the
/// words.
fn crtd_with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        crtd_world(e);
        globals(e, case.word(case.0.len() - 1));
        f(e, case)
    }
}

#[test]
fn crtd_atan_sse2_stack() {
    Diff::new(entry!(0x00ed_5d98, crt::crt_d::atan_sse2_stack(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_5d9e])
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn crtd_asin_sse2_stack() {
    Diff::new(entry!(0x00ed_7738, crt::crt_d::asin_sse2_stack(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_773e])
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn crtd_asin_sse2_register() {
    Diff::new(entry!(
        0x00ed_7720,
        crt::crt_d::asin_sse2_register(f64) -> f64
    ))
    .common()
    .translation_calls_plainly(&[0x00ed_773e])
    .inputs(&[Input::F64, Input::Of(GLOBALS)])
    .float_sweep(FLOAT_SWEEP)
    .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
    .run()
    .assert_same();
}

#[test]
fn crtd_acos_sse2_stack() {
    Diff::new(entry!(0x00ed_9b18, crt::crt_d::acos_sse2_stack(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_9b1e])
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn crtd_log_sse2_stack() {
    Diff::new(entry!(0x00ed_baf8, crt::crt_d::log_sse2_stack(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_bafe])
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

#[test]
fn crtd_exp_sse2_stack() {
    Diff::new(entry!(0x00ed_bd68, crt::crt_d::exp_sse2_stack(f64) -> f64))
        .common()
        .translation_calls_plainly(&[0x00ed_bd6e])
        .inputs(&[Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

/// `fmod`'s descriptor (`011c18e0`) and handler table, as the exe has them.
fn crtd_fmod_descriptor(e: &mut Engine) {
    let at = 0x011c_18e0;
    e.mem.write(at, b"\x04fmod");
    e.mem.write(at + 0xd, &[2, 0x16]);
    for (i, target) in [
        0x00ec_9144u32,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_2654,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_26f6,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(at + 0x10 + 4 * i as u32, target);
    }
}

#[test]
fn crtd_fmod() {
    Diff::new(entry!(0x00ec_9130, crt::crt_d::fmod(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64, Input::Of(GLOBALS)])
        .float_sweep(FLOAT_SWEEP)
        .setup(crtd_with(|e, case| {
            crtd_fmod_descriptor(e);
            let mut input = words(case.f64(0)).to_vec();
            input.extend(words(case.f64(1)));
            input
        }))
        .run()
        .assert_same();
}

/// A locale info at [`OUT`] with counts on every field the reference walk visits.
fn crtd_locale_info(e: &mut Engine) {
    let info = OUT;
    for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
        e.mem.set_u32(info + offset, info + 0x100 + offset);
    }
    let mut category = info + 0x50;
    for i in 0..6 {
        e.mem
            .set_u32(category - 8, if i == 2 { 0x011c_2318 } else { 0 });
        e.mem.set_u32(category, info + 0x200 + i * 4);
        e.mem.set_u32(category - 4, u32::from(i % 2 == 0));
        e.mem.set_u32(category + 4, info + 0x300 + i * 4);
        category += 0x10;
    }
    e.mem.set_u32(info + 0xd4, info + 0x400);
    e.register(0x00fd_f1c4, |e, a| {
        log(e, 0xf1c4, a[0]);
        ret(0)
    });
}

#[test]
fn crtd_removelocaleref() {
    Diff::new(entry!(
        0x00ec_f645,
        crt::crt_d::removelocaleref(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, OUT])])
    .setup(|e, case| {
        crtd_world(e);
        crtd_locale_info(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The pointer routines and the start-up set-ups ----

/// The pointer routines' thread slots, imports and doubled functions.
const CRTB_TLS_INDEX: u32 = 0x011c_1cc0;
const CRTB_FLS_INDEX: u32 = 0x011c_1cbc;
const CRTB_TLS_GET_VALUE: u32 = 0x00fd_f044;
const CRTB_GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const CRTB_SLEEP: u32 = 0x00fd_f104;
const CRTB_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const CRTB_BLOCK: u32 = 0x0500_2000;
const CRTB_GET_VALUE: u32 = 0x0500_1000;
const CRTB_CACHED: u32 = 0x0500_3000;
const CRTB_PROC: u32 = 0x0500_4000;
/// The words the doubled functions read, so each stand-in stays a plain function.
const CRTB_CONFIG: u32 = 0x0500_5000;
/// The import `_unlock` leaves the section through.
const CRTB_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The lock table's entry for lock 0xA.
const CRTB_LOCK_A: u32 = 0x011c_28a8 + 0xa * 8;

/// The cases' bits: TLS set, FLS valid, block set, cached function set, module already loaded,
/// `GetProcAddress` finds it.
const CRTB_BITS: &[u32] = &[0, 1, 2, 3, 4, 8, 16, 32, 63];

/// The pointer routines' world: the thread slots, the thread block and the functions each branch
/// reaches, from the case's bits. The module handle is 0 on its first call when the case says the
/// module is not loaded, so `__crt_waiting_on_module_handle` runs its sleep once.
fn crtb_pointer_setup(offset: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        e.map(0x011c_1000, 0x1000);
        e.map(CRTB_BLOCK, 0x1000);
        let value = case.word(0);
        let bits = case.word(1);
        e.map(CRTB_CONFIG, 0x1000);
        e.mem.set_u32(CRTB_TLS_INDEX, 0x11);
        e.mem
            .set_u32(CRTB_FLS_INDEX, if bits & 2 != 0 { 0x22 } else { u32::MAX });
        e.mem
            .set_u32(CRTB_CONFIG, if bits & 1 != 0 { CRTB_GET_VALUE } else { 0 });
        e.mem
            .set_u32(CRTB_CONFIG + 4, if bits & 4 != 0 { CRTB_BLOCK } else { 0 });
        e.mem.set_u32(CRTB_CONFIG + 8, 0);
        e.mem
            .set_u32(CRTB_CONFIG + 12, if bits & 32 != 0 { CRTB_PROC } else { 0 });
        e.mem
            .set_u32(CRTB_CONFIG + 16, if bits & 16 != 0 { 0x1234 } else { 0 });
        e.mem.set_u32(CRTB_CONFIG + 20, 0x1234);
        e.mem.set_u32(
            CRTB_BLOCK + offset,
            if bits & 8 != 0 { CRTB_CACHED } else { 0 },
        );
        e.register(CRTB_TLS_GET_VALUE, |e, _| ret(e.mem.u32(CRTB_CONFIG)));
        e.register(CRTB_GET_VALUE, |e, _| ret(e.mem.u32(CRTB_CONFIG + 4)));
        e.register(CRTB_GET_MODULE_HANDLE_W, |e, _| {
            let n = e.mem.u32(CRTB_CONFIG + 8);
            e.mem.set_u32(CRTB_CONFIG + 8, n + 1);
            ret(if n == 0 {
                e.mem.u32(CRTB_CONFIG + 16)
            } else {
                e.mem.u32(CRTB_CONFIG + 20)
            })
        });
        e.register(CRTB_SLEEP, |_, _| ret(0));
        e.register(CRTB_GET_PROC_ADDRESS, |e, _| {
            ret(e.mem.u32(CRTB_CONFIG + 12))
        });
        e.register(CRTB_CACHED, |_, a| ret(a[0] ^ 0x1111));
        e.register(CRTB_PROC, |_, a| ret(a[0] ^ 0x2222));
        vec![value, bits]
    }
}

#[test]
fn crtb_encode_pointer() {
    Diff::new(entry!(0x00ed_0f17, crt_b::encode_pointer(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0x1234_5678, 0]), Input::Of(CRTB_BITS)])
        .setup(crtb_pointer_setup(0x1f8))
        .run()
        .assert_same();
}

#[test]
fn crtb_decode_pointer() {
    Diff::new(entry!(0x00ed_0f92, crt_b::decode_pointer(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0x1234_5678, 0]), Input::Of(CRTB_BITS)])
        .setup(crtb_pointer_setup(0x1fc))
        .run()
        .assert_same();
}

#[test]
fn crtb_initp_slot_0464() {
    Diff::new(entry!(0x00ed_2c6f, crt_b::initp_slot_0464(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn crtb_initp_slot_0724() {
    Diff::new(entry!(0x00ede17e, crt_b::initp_slot_0724(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn crtb_initp_slot_0728() {
    Diff::new(entry!(0x00ede18d, crt_b::initp_slot_0728(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn crtb_initp_slot_072c() {
    Diff::new(entry!(0x00ede1fc, crt_b::initp_slot_072c(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

#[test]
fn crtb_mtinitlocknum_finally() {
    Diff::new(entry!(0x00eddf30, crt_b::mtinitlocknum_finally()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(with(|e, _| {
            e.mem.set_u32(CRTB_LOCK_A, OUT);
            e.register(CRTB_LEAVE_CRITICAL_SECTION, |_, _| ret(0));
            vec![]
        }))
        .run()
        .assert_same();
}
// ---- crt_a: the smaller routines ---------------------------------------------------------------

/// The stand-ins `crt_a`'s routines reach: the kernel imports, the lock's leave and the allocator.
fn crta_stand_ins(e: &mut Engine) {
    e.register(0x00fd_f044, |_, _| ret(0)); // TlsGetValue: no thread's slots
    e.register(0x00fd_f198, |_, _| ret(1)); // GetModuleHandleW
    e.register(0x00fd_f0ac, |_, _| ret(0)); // GetProcAddress
    e.register(0x00fd_f100, |_, _| ret(0)); // LeaveCriticalSection
    e.register(0x00fd_f1c0, |_, a| ret(a[0])); // InterlockedIncrement
    e.register(0x00aa_3e40, |_, _| ret(OUT)); // MemoryManager::allocate
}

#[test]
fn crta_empty_init_pointer() {
    Diff::new(entry!(0x00ec_5eec, crt_a::fn_00ec5eec(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_encoded_null() {
    Diff::new(entry!(0x00ed_0f89, crt_a::encoded_null() -> u32))
        .common()
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            crta_stand_ins(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_unlock_d() {
    Diff::new(entry!(0x00ed_1153, crt_a::fn_00ed1153()))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            crta_stand_ins(e);
            e.mem.set_u32(0x011c_28a8 + 0xd * 8, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_unlock_c() {
    Diff::new(entry!(0x00ed_115c, crt_a::fn_00ed115c()))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            crta_stand_ins(e);
            e.mem.set_u32(0x011c_28a8 + 0xc * 8, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_operator_new() {
    Diff::new(entry!(0x0040_1000, crt_a::operator_new(u32) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            crta_stand_ins(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_iob_func() {
    Diff::new(entry!(0x00ec_df44, crt_a::iob_func() -> Ptr))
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
fn crta_addlocaleref() {
    Diff::new(entry!(0x00ec_f5b6, crt_a::addlocaleref(u32)))
        .common()
        .inputs(&[Input::Of(&[OUT])])
        .setup(|e, case| {
            world(e);
            crta_stand_ins(e);
            let info = case.word(0);
            for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
                e.mem.set_u32(info + offset, info + offset + 4);
            }
            let mut category = info + 0x50;
            for i in 0..6u32 {
                // One category is the C locale's: its name count is skipped, its wide one is not.
                let name = if i == 2 {
                    0x011c_2318
                } else {
                    category + 0x100
                };
                e.mem.set_u32(category - 8, name);
                e.mem.set_u32(category, category + 4);
                e.mem.set_u32(category + 4, category + 8);
                category += 0x10;
            }
            e.mem.set_u32(info + 0xd4, info + 0x200);
            vec![info]
        })
        .run()
        .assert_same();
}

#[test]
fn crta_pop_load_zero() {
    Diff::new(entry!(0x00ed_2656, crt_a::fn_00ed2656(f64) -> f64))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            words(case.f64(0)).to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn crta_pop_load_one() {
    Diff::new(entry!(0x00ed_265b, crt_a::fn_00ed265b(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            let [low0, high0] = words(case.f64(0));
            let [low1, high1] = words(case.f64(1));
            vec![low0, high0, low1, high1]
        })
        .run()
        .assert_same();
}

/// The translation of `__trandisp1`'s dispatch: the registered `__cintrindisp1` (`00ed60ae`),
/// whose dispatch half is the function under test.
fn crta_trandisp1_reference(e: &mut Engine, descriptor: u32, st0: f64) -> f64 {
    engine_core::units::crt::math::cintrindisp1(e, descriptor, st0)
}

/// Control words whose precision exception is masked: the tail otherwise reports type 8, which
/// the native dispatch (before the tail) does not.
const CRTA_WORDS: &[u16] = &[0x027f, 0x037f, 0x0c7f, 0x087f, 0x047f, 0x007f];

#[test]
fn crta_trandisp1() {
    Diff::new(entry!(0x00ed_2550, crt_a::trandisp1(u32, f64) -> f64))
        .common()
        .translation(entry!(0x00ed_2550, crta_trandisp1_reference(u32, f64) -> f64).1)
        .translation_calls_plainly(&[0x00ed_265d])
        .control_words(CRTA_WORDS)
        .inputs(&[
            Input::Of(&[0, 5]),
            Input::Of(&[0x00ed_265d, 0x00ed_2656]),
            Input::F64,
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            globals(e, 0);
            e.mem.set_u8(OUT + 0xe, u8::try_from(case.word(0)).unwrap());
            e.mem.set_u32(OUT + 0x10, case.word(1));
            let [low, high] = words(case.f64(2));
            vec![OUT, low, high]
        })
        .run()
        .assert_same();
}
// ---- The dispatch tails, `__frnd`, `_dosmaperr` and `log10`'s SSE2 body ----

#[test]
fn crtc_drop_st1() {
    Diff::new(entry!(0x00ed_2648, crt_c::drop_st1(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn crtc_pop_two_load_zero() {
    Diff::new(entry!(0x00ed_2654, crt_c::pop_two_load_zero(f64, f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn crtc_pop_load_one() {
    Diff::new(entry!(0x00ed_265d, crt_c::pop_load_one(f64) -> f64))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

#[test]
fn crtc_negate_unless_zero() {
    Diff::new(entry!(
        0x00ed_2713,
        crt_c::negate_unless_zero(u32, f64) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x100, 0xff, 0xffff_ff00, 0x8000_0000]),
        Input::F64,
    ])
    .float_sweep(FLOAT_SWEEP)
    .run()
    .assert_same();
}

#[test]
fn crtc_pop_half_pi() {
    Diff::new(entry!(0x00ed_7d0c, crt_c::pop_half_pi(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|_, case| words(case.f64(0)).to_vec()))
        .run()
        .assert_same();
}

/// Rounding modes for `__frnd`, which rounds as the running control word says.
#[test]
fn crtc_frnd() {
    Diff::new(entry!(0x00ee_23bc, crt_c::frnd(f64) -> f64))
        .common()
        .control_words(&saved_words())
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}

/// Windows errors that hit the table, both ranges and neither.
const DOS_ERRORS: &[u32] = &[
    2,
    5,
    0x20,
    0,
    1,
    0x13,
    0x24,
    0x25,
    0xbc,
    0xca,
    0xcb,
    0xffff_ffff,
];

#[test]
fn crtc_dosmaperr() {
    Diff::new(entry!(0x00ec_8609, crt_c::dosmaperr(u32)))
        .common()
        .inputs(&[Input::Of(DOS_ERRORS), Input::Of(&[0])])
        .setup(with(|e, case| {
            // The first three `errtable` pairs, so a code can match the table.
            for (i, (code, value)) in [(2u32, 0xdu32), (5, 9), (0x20, 0x16)].iter().enumerate() {
                e.mem.set_u32(0x011c_1758 + 8 * i as u32, *code);
                e.mem.set_u32(0x011c_1758 + 8 * i as u32 + 4, *value);
            }
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

#[test]
fn crtc_initp_misc_winsig() {
    Diff::new(entry!(0x00eddf6c, crt_c::initp_misc_winsig(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x1234_5678, 0xffff_ffff])])
        .run()
        .assert_same();
}

/// `log10`'s SSE2 tables (`010fd380`..`010fdca0`), so that every finite argument takes the
/// polynomial with real numbers. The constants are the exe's, each lane pair as (low, high):
/// - the fraction mask;
/// - `log10(e)`'s high part;
/// - the index addend;
/// - the high-part mask;
/// - `log10(2)` split in two;
/// - the exact-power masks;
/// - 1.0, zero, the denormal scale, -infinity and +infinity, a NaN;
/// - the polynomial's pairs.
///
/// The two 65-record tables are not the exe's bytes but close to them, so that every record holds a
/// real, distinct value: record `i` of the reciprocals is `log10(e)`'s high part over `1 + i/64`,
/// cut to 12 bits of fraction (the exe's keep up to 17), in both lanes. The logarithms' record `i`
/// is `-log10` of that reciprocal over the high part, split in two (record 0 is zero). Both sides
/// read the same words.
fn log10_tables(e: &mut Engine) {
    e.map(0x010f_d000, 0x2000);
    let constants: [u64; 32] = [
        0x000f_ffff_ffff_ffff,
        0x000f_ffff_ffff_ffff,
        0x3fdb_c000_0000_0000,
        0x3fdb_c000_0000_0000,
        0x428f_ffff_ffff_f810,
        0x428f_ffff_ffff_f810,
        0x7fff_ffff_8000_0000,
        0x7fff_ffff_8000_0000,
        0x3fd3_4413_509f_7800,
        0x3d1f_ef31_1f12_b358,
        0,
        u64::MAX,
        u64::MAX,
        0,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0,
        0,
        0x4330_0000_0000_0000,
        0x4330_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0x7ff0_0000_0000_0001,
        0x4035_8914_c697_cef9,
        0xc008_9309_6429_813d,
        0xc025_c980_6a35_8455,
        0x3ffc_6a02_dc96_35d2,
        0x4016_ab9f_7e18_99f7,
        0xbff2_7af2_dc77_b135,
        0x3f5a_7a6c_bf2e_4108,
        0,
    ];
    for (i, word) in (0u32..).zip(constants) {
        e.mem.set_u64(0x010f_d380 + 8 * i, word);
    }
    let high = f64::from_bits(0x3fdb_c000_0000_0000);
    for i in 0u32..=64 {
        let reciprocal =
            f64::from_bits((high / (1.0 + f64::from(i) / 64.0)).to_bits() & !0xff_ffff_ffff);
        let logarithm = -(reciprocal / high).log10();
        let logarithm_high = f64::from_bits(logarithm.to_bits() & !0xfff_ffff);
        let at = 0x10 * i;
        e.mem.set_u64(0x010f_d890 + at, reciprocal.to_bits());
        e.mem.set_u64(0x010f_d898 + at, reciprocal.to_bits());
        e.mem.set_u64(0x010f_d480 + at, logarithm_high.to_bits());
        e.mem
            .set_u64(0x010f_d488 + at, (logarithm - logarithm_high).to_bits());
    }
}

#[test]
fn crtc_log10_sse2() {
    Diff::new(entry!(0x00ed_d178, crt_c::fn_00edd178(f64) -> f64))
        .common()
        .inputs(&[Input::F64, Input::Of(&[0])])
        .float_sweep(FLOAT_SWEEP)
        .setup(with(|e, case| {
            log10_tables(e);
            words(case.f64(0)).to_vec()
        }))
        .run()
        .assert_same();
}

// ---- The Pentium FDIV/FPREM workaround ----

/// The register-form dispatcher's table (`011c259e`): the fragment of each selector, the exe's order.
const FDIV_FRAGMENTS: [u32; 64] = [
    0x00ed_6414,
    0x00ed_641a,
    0x00ed_641f,
    0x00ed_6425,
    0x00ed_642a,
    0x00ed_6430,
    0x00ed_6436,
    0x00ed_643c,
    0x00ed_6442,
    0x00ed_645e,
    0x00ed_6463,
    0x00ed_6479,
    0x00ed_647e,
    0x00ed_649a,
    0x00ed_64aa,
    0x00ed_64be,
    0x00ed_64ce,
    0x00ed_64ee,
    0x00ed_64f3,
    0x00ed_650d,
    0x00ed_6512,
    0x00ed_6532,
    0x00ed_6546,
    0x00ed_655e,
    0x00ed_6572,
    0x00ed_6592,
    0x00ed_6597,
    0x00ed_65b1,
    0x00ed_65b6,
    0x00ed_65d6,
    0x00ed_65ea,
    0x00ed_6602,
    0x00ed_6616,
    0x00ed_6636,
    0x00ed_663b,
    0x00ed_6655,
    0x00ed_665a,
    0x00ed_667a,
    0x00ed_668e,
    0x00ed_66a6,
    0x00ed_66ba,
    0x00ed_66da,
    0x00ed_66df,
    0x00ed_66f9,
    0x00ed_66fe,
    0x00ed_671e,
    0x00ed_6732,
    0x00ed_674a,
    0x00ed_675e,
    0x00ed_677e,
    0x00ed_6783,
    0x00ed_679d,
    0x00ed_67a2,
    0x00ed_67c2,
    0x00ed_67d6,
    0x00ed_67ee,
    0x00ed_6802,
    0x00ed_6822,
    0x00ed_6827,
    0x00ed_6841,
    0x00ed_6846,
    0x00ed_6866,
    0x00ed_687a,
    0x00ed_6892,
];

/// An extended value's parts: its sign and exponent, its significand.
type Parts = (u16, u64);

/// The extended values the routine's and the partial remainder's frame slots, and the register
/// stacks of the translation's callers, are taken from, by index: (sign and exponent,
/// significand). Plain numbers; divisors the exe's table marks (significand bits 56 to 58 set, bits
/// 59 to 62 = 13, 1, 4 and 10), one it doesn't (3), one marked (7) with the exponent 0x7fff (a
/// signalling NaN); a dividend with the exponent 1, and a marked divisor with it; denormals, one
/// that the denormal scale turns into a marked divisor; zero, a pseudo-denormal, an unnormal,
/// infinity, the indefinite NaN; a large number, a dividend exponent above 0x7fbe, a negative
/// denormal, and a marked divisor with the exponent 0 (a pseudo-denormal), which goes to the plain
/// division.
const FDIV_VALUES: &[Parts] = &[
    (0x3fff, 0xc000_0000_0000_0000),
    (0xc001, 0xe800_0000_0000_0000),
    (0x3fff, 0x9f12_3456_789a_bcde),
    (0x4005, 0xef12_3456_789a_bcde),
    (0x3fff, 0x8f12_3456_789a_bcde),
    (0x7fff, 0xbf12_3456_789a_bcde),
    (0x0001, 0xc000_0000_0000_0001),
    (0x0000, 0x0000_0001_0000_0000),
    (0x0000, 0x0ef1_2345_6789_abcd),
    (0x0000, 0x0000_0000_0000_0000),
    (0x0000, 0x8000_0000_0000_0001),
    (0x0005, 0x4000_0000_0000_0000),
    (0x7fff, 0x8000_0000_0000_0000),
    (0xffff, 0xc000_0000_0000_0000),
    (0x43e1, 0xbf3f_4cd0_8d2b_9c00),
    (0x7fc0, 0x8000_0000_0000_0000),
    (0x0000, 0x0000_0003_0000_0007),
    (0x0005, 0x8000_0000_0000_0001),
    (0x8000, 0x0000_0000_dead_beef),
    (0x3ffd, 0xaaaa_aaaa_aaaa_aaab),
    (0x4002, 0xa712_3456_789a_bcdf),
    (0xbffe, 0xd712_3456_789a_bcdd),
    (0x0001, 0xef00_0000_0000_0003),
    (0x0000, 0x8f12_3456_789a_bcde),
];

/// Every index into [`FDIV_VALUES`].
const FDIV_ALL: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// Dividends and divisors (extended) whose quotient as a double under the control word 0x027f
/// differs from the unscaled one only through the scaling: a marked divisor of each of the table's
/// five bytes (1, 4, 7, 10, 13) with the scale 0.9375, and one with a dividend exponent of 1 (the
/// scale 1.0625).
const FDIV_SCALED: &[(Parts, Parts)] = &[
    (
        (0x3fff, 0x8fd6_ae32_fa3a_8a42),
        (0x3fff, 0x8fbf_69e5_4a22_964a),
    ),
    (
        (0x4001, 0xb53d_c011_a04c_5084),
        (0x3fff, 0xa79a_c918_20b9_bc71),
    ),
    (
        (0x4000, 0x9e45_9267_e7ad_479f),
        (0x3fff, 0xbf72_8993_3f39_5667),
    ),
    (
        (0x3ffe, 0xbd20_e3ae_0480_e966),
        (0x3fff, 0xd733_d71d_a1d6_56c2),
    ),
    (
        (0x4001, 0xb35e_ff53_6168_513e),
        (0x3fff, 0xefa7_8450_12ac_df14),
    ),
    (
        (0x0001, 0xd4b2_794e_f61f_2edc),
        (0x0001, 0xefdc_543c_8f99_cf89),
    ),
];

/// The doubles the registers are taken from, by index: plain numbers; divisors the exe's table
/// marks (bits 59 to 62 of the extended significand = 3, unmarked, then 1, 4, 7 (3145727, the
/// flaw's known divisor, after its dividend 4195835), 10 and 13); denormals, one marked once
/// normalised; zeros, infinity, NaNs (a signalling one), the largest double and a third.
const FDIV_REGISTER_VALUES: &[u64] = &[
    0x3ff8_0000_0000_0000,
    0xc01d_0000_0000_0000,
    0x3ff3_e000_0000_0000,
    0x3ff1_e123_4567_89ab,
    0x4014_e000_0000_0000,
    0x4150_017e_c000_0000,
    0x4147_ffff_8000_0000,
    0xbffa_e000_0000_0001,
    0x3ffd_e555_5555_5555,
    0x0000_0000_0000_0001,
    0x000e_f000_0000_0000,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x7ff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff4_0000_0000_0001,
    0x7fef_ffff_ffff_ffff,
    0x3fd5_5555_5555_5555,
];

/// Every index into [`FDIV_REGISTER_VALUES`].
const FDIV_REGISTERS_ALL: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

/// The register values that stand around the ones a case varies: plain, distinct numbers.
const FDIV_AROUND: [f64; 8] = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];

/// An extended value's three words.
fn ext_words((sign_exponent, significand): Parts) -> [u32; 3] {
    [
        significand as u32,
        (significand >> 32) as u32,
        u32::from(sign_exponent),
    ]
}

/// The value at an index of [`FDIV_VALUES`], as three words.
fn fdiv_value(index: u32) -> [u32; 3] {
    ext_words(FDIV_VALUES[index as usize])
}

/// The value at an index of [`FDIV_VALUES`].
fn fdiv_ext(index: u32) -> X87Ext {
    let (sign_exponent, significand) = FDIV_VALUES[index as usize];
    X87Ext::from_parts(sign_exponent, significand)
}

/// The double at an index of [`FDIV_REGISTER_VALUES`], as two words.
fn register_value(index: u32) -> [u32; 2] {
    words(f64::from_bits(FDIV_REGISTER_VALUES[index as usize]))
}

/// `count` registers as doubles, `ST0` first: [`FDIV_AROUND`]'s, with `ST0` and `ST(i)` from the
/// case's indexes.
fn register_words(count: usize, st0: u32, i: usize, sti: u32) -> Vec<u32> {
    (0..count)
        .flat_map(|k| match k {
            0 => register_value(st0),
            _ if k == i => register_value(sti),
            _ => words(FDIV_AROUND[k]),
        })
        .collect()
}

/// The workaround's data as the exe has it: the two divisor test tables (`011c2540`, `011c255c`)
/// marking bits 59 to 62 = 1, 4, 7, 10 and 13; the scales 0.9375 and 1.0625 and a denormal
/// divisor's 2^63 (floats); the partial remainder's 2^64 and 2^-64, its halving 0.5 (doubles) and
/// the extended operand of its last `FPREM` (0x7ffe, 0xffff000000000000); and the dispatcher's
/// table.
fn fdiv_data(e: &mut Engine) {
    for table in [0x011c_2540, 0x011c_255c] {
        for marked in [1, 4, 7, 10, 13] {
            e.mem.set_u8(table + marked, marked as u8);
        }
    }
    e.mem.set_u32(0x011c_2550, 0.9375f32.to_bits());
    e.mem.set_u32(0x011c_2554, 1.0625f32.to_bits());
    e.mem.set_u32(0x011c_2558, 2f32.powi(63).to_bits());
    e.mem.set_u64(0x011c_2574, 2f64.powi(64).to_bits());
    e.mem.set_u64(0x011c_257c, 2f64.powi(-64).to_bits());
    e.mem.set_u64(0x011c_258c, 0.5f64.to_bits());
    e.mem.set_u64(0x011c_2594, 0xffff_0000_0000_0000);
    e.mem.set_u16(0x011c_259c, 0x7ffe);
    for (k, fragment) in (0u32..).zip(FDIV_FRAGMENTS) {
        e.mem.set_u32(0x011c_259e + 4 * k, fragment);
    }
}

/// A setup from a function of the case: the world, the workaround's data, the words.
fn fdiv_with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        fdiv_data(e);
        f(e, case)
    }
}

/// A fragment's test: `ST0` and the register it names varied over every value, on eight registers
/// or on as few as it needs.
trait Fragment {
    fn fragment(self, selector: usize) -> Diff;
}

impl Fragment for Diff {
    fn fragment(self, selector: usize) -> Diff {
        let i = selector >> 3;
        self.common()
            .inputs(&[
                Input::Of(FDIV_REGISTERS_ALL),
                Input::Of(FDIV_REGISTERS_ALL),
                Input::Of(&[0, 1]),
            ])
            .max_cases(160)
            .setup(fdiv_with(move |_, case| {
                let count = if case.word(2) == 0 { 8 } else { i + 1 };
                register_words(count, case.word(0), i, case.word(1))
            }))
    }
}

/// The routine by address: every divisor against every dividend, under every saved word; the
/// control-word slots hold leftovers.
#[test]
fn fdiv_routine() {
    Diff::new(entry!(
        0x00ed_62f0,
        fdiv::fdiv_routine(fdiv::Extended, fdiv::Extended, u32, u32) -> f64
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[Input::Of(FDIV_ALL), Input::Of(FDIV_ALL)])
    .max_cases(FDIV_VALUES.len() * FDIV_VALUES.len())
    .setup(fdiv_with(|_, case| {
        let mut words = fdiv_value(case.word(0)).to_vec();
        words.extend(fdiv_value(case.word(1)));
        words.extend([0xdead_0000, 0xbeef_ffff]);
        words
    }))
    .run()
    .assert_same();
}

/// The routine on the operands whose quotient shows the scaling, each of the table's bytes.
#[test]
fn fdiv_routine_scales() {
    Diff::new(entry!(
        0x00ed_62f0,
        fdiv::fdiv_routine(fdiv::Extended, fdiv::Extended, u32, u32) -> f64
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(fdiv_with(|_, case| {
        let (dividend, divisor) = FDIV_SCALED[case.word(0) as usize];
        let mut words = ext_words(divisor).to_vec();
        words.extend(ext_words(dividend));
        words.extend([0, 0]);
        words
    }))
    .run()
    .assert_same();
}

/// The selectors with a fragment that divides, with leftovers in `EAX`'s upper bits now and then.
const FDIV_SELECTORS: &[u32] = &[
    0x00,
    0x02,
    0x04,
    0x05,
    0x06,
    0x07,
    0x08,
    0x0a,
    0x0c,
    0x0d,
    0x0e,
    0x0f,
    0x10,
    0x12,
    0x14,
    0x15,
    0x16,
    0x17,
    0x18,
    0x1a,
    0x1c,
    0x1d,
    0x1e,
    0x1f,
    0x20,
    0x22,
    0x24,
    0x25,
    0x26,
    0x27,
    0x28,
    0x2a,
    0x2c,
    0x2d,
    0x2e,
    0x2f,
    0x30,
    0x32,
    0x34,
    0x35,
    0x36,
    0x37,
    0x38,
    0x3a,
    0x3c,
    0x3d,
    0x3e,
    0x3f,
    0xc5,
    0x1234_5638,
    0xffff_ffd2,
];

/// The selectors whose fragment raises `INT 6`.
const FDIV_INVALID_SELECTORS: &[u32] = &[
    0x01,
    0x03,
    0x09,
    0x0b,
    0x11,
    0x13,
    0x19,
    0x1b,
    0x21,
    0x23,
    0x29,
    0x2b,
    0x31,
    0x33,
    0x39,
    0x3b,
    0xffff_ff01,
];

/// The dispatcher by address: every selector, `ST0` and the register it names varied, on eight
/// registers or on as few as the selector needs (`ST0` alone for register 0's, whose popping forms
/// then leave the stack empty).
#[test]
fn fdiv_registers_dispatch() {
    Diff::new(entry!(
        0x00ed_6407,
        fdiv::fdiv_registers(u32, fdiv::Registers) -> fdiv::Registers
    ))
    .common()
    .inputs(&[
        Input::Of(FDIV_SELECTORS),
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(&[0, 2, 5, 6, 8, 10]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(600)
    .setup(fdiv_with(|_, case| {
        let selector = case.word(0);
        let i = (selector >> 3 & 7) as usize;
        let count = if case.word(3) == 0 { 8 } else { i + 1 };
        let mut words = vec![selector];
        words.extend(register_words(count, case.word(1), i, case.word(2)));
        words
    }))
    .run()
    .assert_same();
}

/// Register 0's forms on `ST0` alone: `FDIVP ST0, ST0` and `FDIVRP ST0, ST0` (selectors 5 and 7)
/// leave the stack empty.
#[test]
fn fdiv_registers_on_st0_alone() {
    Diff::new(entry!(
        0x00ed_6407,
        fdiv::fdiv_registers(u32, fdiv::Registers) -> fdiv::Registers
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x00, 0x02, 0x04, 0x05, 0x06, 0x07, 0xc5]),
        Input::Of(FDIV_REGISTERS_ALL),
    ])
    .setup(fdiv_with(|_, case| {
        let mut words = vec![case.word(0)];
        words.extend(register_value(case.word(1)));
        words
    }))
    .run()
    .assert_same();
}

/// The invalid selectors stop both sides at their `INT 6`.
#[test]
fn fdiv_registers_invalid() {
    Diff::new(entry!(
        0x00ed_6407,
        fdiv::fdiv_registers(u32, fdiv::Registers) -> fdiv::Registers
    ))
    .common()
    .inputs(&[Input::Of(FDIV_INVALID_SELECTORS)])
    .expect_stops(|_| true)
    .setup(fdiv_with(|_, case| {
        let mut words = vec![case.word(0)];
        words.extend(register_words(8, 0, 1, 2));
        words
    }))
    .run()
    .assert_same();
}

/// Words past a fixed form's, which it does not read: none, one, or three.
const FDIV_EXTRA_WORDS: &[u32] = &[0, 1, 3];

/// A register entry's setup: `ST0` and `ST1` from the case's first two words, then as many words
/// past the form as its third says.
fn two_registers(case: &Case) -> Vec<u32> {
    let mut out = register_words(2, case.word(0), 1, case.word(1));
    out.extend((0..case.word(2)).map(|k| 0x7b + k));
    out
}

#[test]
fn fdiv_register_entries() {
    let inputs = [
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(FDIV_EXTRA_WORDS),
    ];
    Diff::new(entry!(
        0x00ed_68a6,
        fdiv::divide_st1_by_st0(fdiv::Stack<2>) -> fdiv::Registers
    ))
    .common()
    .inputs(&inputs)
    .max_cases(400)
    .setup(fdiv_with(|_, case| two_registers(case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_68b9,
        fdiv::divide_st0_by_st1(fdiv::Stack<2>) -> fdiv::Registers
    ))
    .common()
    .inputs(&inputs)
    .max_cases(400)
    .setup(fdiv_with(|_, case| two_registers(case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6acc,
        fdiv::divide_st1_by_st0_kept(fdiv::Stack<2>) -> fdiv::Registers
    ))
    .common()
    .inputs(&inputs)
    .max_cases(400)
    .setup(fdiv_with(|_, case| two_registers(case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6ae1,
        fdiv::divide_st0_by_st1_kept(fdiv::Stack<2>) -> fdiv::Registers
    ))
    .common()
    .inputs(&inputs)
    .max_cases(400)
    .setup(fdiv_with(|_, case| two_registers(case)))
    .run()
    .assert_same();
}

/// The float operands: plain ones, one the exe's table doesn't mark (bits 59 to 62 = 3), one for
/// each byte it marks (1, 4, 7, 10, 13), a denormal, zeros, infinities and NaNs (a signalling one
/// with a payload).
const FDIV_FLOATS: &[u32] = &[
    0x3f80_0000,
    0xc0e8_0000,
    0x3f9f_0000,
    0x3f8f_0000,
    0x40a7_0000,
    0xbfbf_0000,
    0x3fd7_0000,
    0x3fef_1234,
    0x0000_0001,
    0x0000_0000,
    0x8000_0000,
    0x7f80_0000,
    0xff80_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0xffa1_2345,
];

/// The double operands, by index: as [`FDIV_FLOATS`], 3145727 among the marked ones, a denormal
/// and the largest double.
const FDIV_DOUBLES: &[u64] = &[
    0x3ff0_0000_0000_0000,
    0xc01d_0000_0000_0000,
    0x3ff3_e000_0000_0000,
    0x3ff1_e000_0000_0000,
    0x3ff4_e000_0000_0000,
    0x4147_ffff_8000_0000,
    0x3ffa_e000_0000_0000,
    0x3ffd_e123_4567_89ab,
    0x0000_0000_0000_0001,
    0x0000_0000_0000_0000,
    0x8000_0000_0000_0000,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
    0x7ff8_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0xfff4_5678_9abc_def0,
    0x7fef_ffff_ffff_ffff,
];

/// The integer operands: plain ones, one the exe's table doesn't mark (159), one for each byte it
/// marks (143, 167, 191, 215, 239, -239, and 3145727), zero, the extremes, and words whose low
/// halves are -3 and 239.
const FDIV_INTEGERS: &[u32] = &[
    1,
    0xffff_ffd8,
    159,
    143,
    167,
    191,
    215,
    239,
    0xffff_ff11,
    3_145_727,
    0,
    0x7fff,
    0x8000,
    0x7fff_ffff,
    0x8000_0000,
    0xabcd_fffd,
    0xabcd_00ef,
];

/// A memory-operand entry's inputs: the operand, `ST0`, and how many words past the form.
fn memory_inputs(operands: &'static [u32]) -> [Input; 3] {
    [
        Input::Of(operands),
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(FDIV_EXTRA_WORDS),
    ]
}

/// A memory-operand entry's words: `ST0`, the operand's, then the words past the form.
fn memory_words(operand: &[u32], case: &Case) -> Vec<u32> {
    let mut words = register_value(case.word(1)).to_vec();
    words.extend(operand);
    words.extend((0..case.word(2)).map(|k| 0x7b + k));
    words
}

/// The register and memory entries on deeper stacks than their uniform forms carry, called
/// directly: `ST0` comes out as on `ST0` alone (or `ST0` and `ST1`), and every register below as
/// it was, up to a full stack (where a memory entry keeps `ST1` aside, `00ed68dd`).
#[test]
fn fdiv_entries_on_deeper_stacks() {
    type Entry = fn(&mut Engine, fdiv::Registers) -> fdiv::Registers;
    let memory: [(&str, Entry); 8] = [
        ("fdiv_m32", |e, r| {
            fdiv::fdiv_m32(e, fdiv::Stack(r), 0x3fef_1234)
        }),
        ("fdiv_m64", |e, r| {
            fdiv::fdiv_m64(e, fdiv::Stack(r), 0x4147_ffff_8000_0000)
        }),
        ("fdiv_m16i", |e, r| {
            fdiv::fdiv_m16i(e, fdiv::Stack(r), 0xabcd_00ef)
        }),
        ("fdiv_m32i", |e, r| fdiv::fdiv_m32i(e, fdiv::Stack(r), 191)),
        ("fdivr_m32", |e, r| {
            fdiv::fdivr_m32(e, fdiv::Stack(r), 0x40a7_0000)
        }),
        ("fdivr_m64", |e, r| {
            fdiv::fdivr_m64(e, fdiv::Stack(r), 0x3ffd_e123_4567_89ab)
        }),
        ("fdivr_m16i", |e, r| {
            fdiv::fdivr_m16i(e, fdiv::Stack(r), 0xffff_fffd)
        }),
        ("fdivr_m32i", |e, r| {
            fdiv::fdivr_m32i(e, fdiv::Stack(r), 3_145_727)
        }),
    ];
    let register: [(&str, Entry); 4] = [
        ("divide_st1_by_st0", |e, r| {
            fdiv::divide_st1_by_st0(e, fdiv::Stack(r))
        }),
        ("divide_st0_by_st1", |e, r| {
            fdiv::divide_st0_by_st1(e, fdiv::Stack(r))
        }),
        ("divide_st1_by_st0_kept", |e, r| {
            fdiv::divide_st1_by_st0_kept(e, fdiv::Stack(r))
        }),
        ("divide_st0_by_st1_kept", |e, r| {
            fdiv::divide_st0_by_st1_kept(e, fdiv::Stack(r))
        }),
    ];
    let mut e = Engine::new_untyped_for_test();
    world(&mut e);
    fdiv_data(&mut e);
    let around: Vec<X87Ext> = FDIV_AROUND.iter().map(|&x| X87Ext::load64(x)).collect();
    for (taken, entries) in [(1, &memory[..]), (2, &register[..])] {
        for &(name, entry) in entries {
            for &top in FDIV_REGISTER_VALUES {
                let top = X87Ext::load64(f64::from_bits(top));
                let alone = entry(
                    &mut e,
                    fdiv::Registers(vec![around[7], top][2 - taken..].to_vec()),
                );
                for depth in taken + 1..=8 {
                    let below = &around[..depth - taken];
                    let mut regs = below.to_vec();
                    regs.extend(&[around[7], top][2 - taken..]);
                    let got = entry(&mut e, fdiv::Registers(regs));
                    let mut want = below.to_vec();
                    want.extend(&alone.0);
                    assert_eq!(got.0, want, "{name} on {depth} registers, ST0 {top:x?}");
                }
            }
        }
    }
}

/// The indexes of [`FDIV_DOUBLES`].
const FDIV_DOUBLE_INDEXES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

/// A double operand's words, by its index.
fn double_words(index: u32) -> [u32; 2] {
    words(f64::from_bits(FDIV_DOUBLES[index as usize]))
}

#[test]
fn fdiv_memory_entries() {
    Diff::new(entry!(
        0x00ed_68cc,
        fdiv::fdiv_m32(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_FLOATS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6918,
        fdiv::fdiv_m64(fdiv::Stack<1>, u64) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_DOUBLE_INDEXES))
    .max_cases(400)
    .setup(fdiv_with(|_, case| {
        memory_words(&double_words(case.word(0)), case)
    }))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6964,
        fdiv::fdiv_m16i(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_INTEGERS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6998,
        fdiv::fdiv_m32i(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_INTEGERS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
}

#[test]
fn fdivr_memory_entries() {
    Diff::new(entry!(
        0x00ed_69cc,
        fdiv::fdivr_m32(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_FLOATS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6a18,
        fdiv::fdivr_m64(fdiv::Stack<1>, u64) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_DOUBLE_INDEXES))
    .max_cases(400)
    .setup(fdiv_with(|_, case| {
        memory_words(&double_words(case.word(0)), case)
    }))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6a64,
        fdiv::fdivr_m16i(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_INTEGERS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ed_6a98,
        fdiv::fdivr_m32i(fdiv::Stack<1>, u32) -> fdiv::Registers
    ))
    .common()
    .inputs(&memory_inputs(FDIV_INTEGERS))
    .max_cases(400)
    .setup(fdiv_with(|_, case| memory_words(&[case.word(0)], case)))
    .run()
    .assert_same();
}

/// The partial remainder by address: every dividend against every divisor, with a register below
/// them or none, under every saved word.
#[test]
fn fprem_adjusted() {
    Diff::new(entry!(
        0x00ed_6cfc,
        fdiv::fprem_adjusted(fdiv::Stack<2>) -> fdiv::Remainder
    ))
    .common()
    .sets_control_word()
    .control_words(&saved_words())
    .inputs(&[
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(FDIV_REGISTERS_ALL),
        Input::Of(&[0, 1]),
    ])
    .max_cases(400)
    .setup(fdiv_with(|_, case| two_registers(case)))
    .run()
    .assert_same();
}

/// What the uniform answer leaves out: the partial remainder leaves the divisor in `ST1` as it was
/// (a denormal one kept and put back, not the scaled one) and the registers below as they were.
#[test]
fn fprem_adjusted_leaves_the_divisor() {
    let mut e = Engine::new_untyped_for_test();
    world(&mut e);
    fdiv_data(&mut e);
    let below = X87Ext::load64(FDIV_AROUND[0]);
    for dividend in FDIV_ALL.iter().map(|&k| fdiv_ext(k)) {
        for divisor in FDIV_ALL.iter().map(|&k| fdiv_ext(k)) {
            let regs = fdiv::Registers(vec![below, divisor, dividend]);
            let left = fdiv::fprem_adjusted(&mut e, fdiv::Stack(regs));
            assert_eq!(
                left.regs.0[..2],
                [below, divisor],
                "{dividend:x?} rem {divisor:x?}"
            );
            assert_eq!(left.regs.0.len(), 3, "{dividend:x?} rem {divisor:x?}");
            engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
        }
    }
}

/// The body by address: each `EDX` with every divisor, kept divisor and dividend.
#[test]
fn fprem_body() {
    Diff::new(entry!(
        0x00ed_6af6,
        fdiv::fprem_body(u32, fdiv::Extended, fdiv::Extended, fdiv::Extended) -> fdiv::Remainder
    ))
    .common()
    .control_words(&saved_words())
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(FDIV_ALL),
        Input::Of(FDIV_ALL),
        Input::Of(FDIV_ALL),
    ])
    .max_cases(400)
    .setup(fdiv_with(|_, case| {
        let mut words = vec![case.word(0)];
        for k in 1..4 {
            words.extend(fdiv_value(case.word(k)));
        }
        words
    }))
    .run()
    .assert_same();
}

/// An engine with the workaround's data and the Pentium flag at 1, with only the translation or
/// with the `crt` family on.
fn flawed_engine(crt_on: bool) -> Engine {
    let mut e = Engine::new_untyped_for_test();
    if crt_on {
        e.typed_apply_for_test(&[&crt::CRT, &leaf::LEAVES], "");
    }
    world(&mut e);
    fdiv_data(&mut e);
    e.mem.set_u32(0x0126_fd94, 1);
    assert_eq!(e.typed_family_direct(crt::FAMILY), crt_on);
    e.next_stack_local(4);
    e
}

/// The mark [`locals_after`] fills the stack for locals with.
const LOCALS_MARK: u8 = 0xa5;

/// Runs `call` with the `size` bytes of the stack for locals just below its top filled with
/// [`LOCALS_MARK`], and answers those bytes afterwards. The translation's routines keep the exe's
/// frames there (`Engine::with_stack`); the native ones keep none: what a call leaves shows which
/// ran.
fn locals_after(e: &mut Engine, size: u32, call: impl FnOnce(&mut Engine)) -> Vec<u8> {
    let (_, top) = e.locals_below();
    e.mem.write(top - size, &vec![LOCALS_MARK; size as usize]);
    call(e);
    e.mem.bytes(top - size, size)
}

/// Whether `call` left the 0x200 bytes below the stack for locals' top as they were: no frame of
/// the translation's.
fn no_frame_below(e: &mut Engine, call: impl FnOnce(&mut Engine)) -> bool {
    locals_after(e, 0x200, call)
        .iter()
        .all(|&b| b == LOCALS_MARK)
}

/// `exp`'s and `fmod`'s handlers hand `00ed6ae1` and `00ed6cfc` their whole register stack: the
/// native versions run with the family on (no frame in the stack for locals) and the translation
/// with it off (its frames there), and they leave every register at full width, the condition codes
/// and the control word alike, under every saved word. Three registers: below, the divisor and the
/// dividend.
#[test]
fn fdiv_callers_with_a_register_stack() {
    let mut off = flawed_engine(false);
    let mut on = flawed_engine(true);
    let below = X87Ext::load64(FDIV_AROUND[0]);
    for &word in &saved_words() {
        for dividend in FDIV_ALL.iter().map(|&k| fdiv_ext(k)) {
            for divisor in FDIV_ALL.iter().map(|&k| fdiv_ext(k)) {
                let what = format!("{dividend:x?} by {divisor:x?} under {word:04x}");
                let mut stacks = Vec::new();
                for (e, native) in [(&mut off, false), (&mut on, true)] {
                    engine_core::units::crt::set_x87_control_word(e, word);
                    let mut quotient = vec![below, divisor, dividend];
                    let ran = no_frame_below(e, |e| {
                        fdiv_core::call_divide_st0_by_st1_kept(e, &mut quotient)
                    });
                    assert_eq!(ran, native, "00ed6ae1 native: {what}");
                    let after_divide = engine_core::units::crt::x87_control_word(e);
                    engine_core::units::crt::set_x87_control_word(e, word);
                    let mut remainder = vec![below, divisor, dividend];
                    let mut status = 0;
                    let ran = no_frame_below(e, |e| {
                        status = fdiv_core::call_fprem_adjusted(e, &mut remainder)
                    });
                    assert_eq!(ran, native, "00ed6cfc native: {what}");
                    let after_remainder = engine_core::units::crt::x87_control_word(e);
                    stacks.push((quotient, after_divide, remainder, status, after_remainder));
                }
                assert_eq!(stacks[0], stacks[1], "{what}");
            }
        }
    }
}

/// What `exp` and `fmod` read through the x87 dispatcher, as the exe has it: `FXAM`'s classes
/// (`011c1d1c`), the double a NaN is added to (`011c1d14`, 1.0), `exp`'s bound (`011c274e`, an
/// extended value), the tail's scales, bounds and factors (`010f33e0` to `010f3408`), and the exp and
/// fmod descriptors (`011c276a`, `011c18e0`: the name, the argument count and flags, and the handler
/// of each argument class).
fn math_descriptors(e: &mut Engine) {
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
    e.mem.set_u64(0x011c_1d14, 1.0f64.to_bits());
    e.mem.set_u64(0x011c_274e, 0xffff_0000_0000_0000);
    e.mem.set_u16(0x011c_2756, 0x400d);
    e.map(0x010f_3000, 0x1000);
    for (at, value) in [
        (0x010f_33e0, f64::MAX),
        (0x010f_33e8, f64::MIN_POSITIVE),
        (0x010f_33f0, -1536.0),
        (0x010f_33f8, 1536.0),
        (0x010f_3400, f64::INFINITY),
        (0x010f_3408, 0.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    e.mem.write(0x011c_276a, b"\x03exp");
    e.mem.write(0x011c_276a + 0xd, &[1, 0x14]);
    for (k, target) in (0u32..).zip([0x00ed_9301u32, 0x00ed_265d, 0x00ed_2662, 0x00ed_9441]) {
        e.mem.set_u32(0x011c_276a + 0x10 + 4 * k, target);
    }
    e.mem.write(0x011c_18e0, b"\x04fmod");
    e.mem.write(0x011c_18e0 + 0xd, &[2, 0x16]);
    for (k, target) in (0u32..).zip([
        0x00ec_9144u32,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_2654,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_26f6,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
    ]) {
        e.mem.set_u32(0x011c_18e0 + 0x10 + 4 * k, target);
    }
}

/// `exp` and `fmod` by address with the Pentium flag at 1 give, with the family on and off, what
/// they give with the flag at 0. Where the flag sends them through `00ed6ae1` or `00ed6cfc` (`exp`
/// with a negative fraction, `fmod` always), it adds the translation's frame to the stack for
/// locals with the family off, and none with it on (the native routines ran).
#[test]
fn exp_and_fmod_with_the_pentium_flag() {
    let mut off = flawed_engine(false);
    let mut on = flawed_engine(true);
    for e in [&mut off, &mut on] {
        math_descriptors(e);
    }
    let runs = |e: &mut Engine, call: &dyn Fn(&mut Engine) -> u64| {
        [0, 1].map(|flag| {
            e.mem.set_u32(0x0126_fd94, flag);
            let mut got = 0;
            let locals = locals_after(e, 0x200, |e| got = call(e));
            (got, locals)
        })
    };
    let check = |what: &str,
                 reached: bool,
                 call: &dyn Fn(&mut Engine) -> u64,
                 off: &mut Engine,
                 on: &mut Engine| {
        let [(off_plain, off_plain_locals), (off_flawed, off_flawed_locals)] = runs(off, call);
        let [(on_plain, on_plain_locals), (on_flawed, on_flawed_locals)] = runs(on, call);
        assert_eq!([off_flawed, on_plain, on_flawed], [off_plain; 3], "{what}");
        assert_eq!(
            off_flawed_locals != off_plain_locals,
            reached,
            "{what}: the translation's frame with the family off"
        );
        assert_eq!(
            on_flawed_locals, on_plain_locals,
            "{what}: a frame with the family on"
        );
        off_plain
    };
    for (x, reached) in [
        (-2.75f64, false),
        (-0.3, true),
        (-100.125, true),
        (0.4, true),
        (0.3, false),
    ] {
        let what = format!("exp({x:e})");
        let got = check(
            &what,
            reached,
            &|e| e.call(0x00ec_ae30, &args![x]).f64().to_bits(),
            &mut off,
            &mut on,
        );
        let near = (f64::from_bits(got) / x.exp() - 1.0).abs();
        assert!(near < 1e-12, "{what}: {:e}", f64::from_bits(got));
    }
    for (y, x) in [
        (9.0f64, 4.0f64),
        (-17.5, 0.75),
        (1e300, 3.0),
        (2.5e-300, 7e-310),
        (4_195_835.0, 3_145_727.0),
    ] {
        let what = format!("fmod({y:e}, {x:e})");
        let got = check(
            &what,
            true,
            &|e| e.call(0x00ec_9130, &args![y, x]).f64().to_bits(),
            &mut off,
            &mut on,
        );
        assert_eq!(got, (y % x).to_bits(), "{what}");
    }
}

#[test]
fn fdiv_fragments_of_st0() {
    Diff::new(entry!(0x00ed_6414, fdiv::form0_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x00)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_641f, fdiv::form2_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x02)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_642a, fdiv::form4_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x04)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6430, fdiv::form5_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x05)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6436, fdiv::form6_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x06)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_643c, fdiv::form7_st0(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x07)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st1() {
    Diff::new(entry!(0x00ed_6442, fdiv::form0_st1(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x08)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6463, fdiv::form2_st1(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x0a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_647e, fdiv::form4_st1(fdiv::Registers) -> fdiv::Written<1>))
        .fragment(0x0c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_649a, fdiv::form5_st1(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x0d)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_64aa, fdiv::form6_st1(fdiv::Registers) -> fdiv::Written<1>))
        .fragment(0x0e)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_64be, fdiv::form7_st1(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x0f)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st2() {
    Diff::new(entry!(0x00ed_64ce, fdiv::form0_st2(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x10)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_64f3, fdiv::form2_st2(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x12)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6512, fdiv::form4_st2(fdiv::Registers) -> fdiv::Written<2>))
        .fragment(0x14)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6532, fdiv::form5_st2(fdiv::Registers) -> fdiv::Written<1>))
        .fragment(0x15)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6546, fdiv::form6_st2(fdiv::Registers) -> fdiv::Written<2>))
        .fragment(0x16)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_655e, fdiv::form7_st2(fdiv::Registers) -> fdiv::Written<1>))
        .fragment(0x17)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st3() {
    Diff::new(entry!(0x00ed_6572, fdiv::form0_st3(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x18)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6597, fdiv::form2_st3(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x1a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_65b6, fdiv::form4_st3(fdiv::Registers) -> fdiv::Written<3>))
        .fragment(0x1c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_65d6, fdiv::form5_st3(fdiv::Registers) -> fdiv::Written<2>))
        .fragment(0x1d)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_65ea, fdiv::form6_st3(fdiv::Registers) -> fdiv::Written<3>))
        .fragment(0x1e)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6602, fdiv::form7_st3(fdiv::Registers) -> fdiv::Written<2>))
        .fragment(0x1f)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st4() {
    Diff::new(entry!(0x00ed_6616, fdiv::form0_st4(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_663b, fdiv::form2_st4(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x22)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_665a, fdiv::form4_st4(fdiv::Registers) -> fdiv::Written<4>))
        .fragment(0x24)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_667a, fdiv::form5_st4(fdiv::Registers) -> fdiv::Written<3>))
        .fragment(0x25)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_668e, fdiv::form6_st4(fdiv::Registers) -> fdiv::Written<4>))
        .fragment(0x26)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_66a6, fdiv::form7_st4(fdiv::Registers) -> fdiv::Written<3>))
        .fragment(0x27)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st5() {
    Diff::new(entry!(0x00ed_66ba, fdiv::form0_st5(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x28)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_66df, fdiv::form2_st5(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x2a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_66fe, fdiv::form4_st5(fdiv::Registers) -> fdiv::Written<5>))
        .fragment(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_671e, fdiv::form5_st5(fdiv::Registers) -> fdiv::Written<4>))
        .fragment(0x2d)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6732, fdiv::form6_st5(fdiv::Registers) -> fdiv::Written<5>))
        .fragment(0x2e)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_674a, fdiv::form7_st5(fdiv::Registers) -> fdiv::Written<4>))
        .fragment(0x2f)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st6() {
    Diff::new(entry!(0x00ed_675e, fdiv::form0_st6(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x30)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6783, fdiv::form2_st6(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x32)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_67a2, fdiv::form4_st6(fdiv::Registers) -> fdiv::Written<6>))
        .fragment(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_67c2, fdiv::form5_st6(fdiv::Registers) -> fdiv::Written<5>))
        .fragment(0x35)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_67d6, fdiv::form6_st6(fdiv::Registers) -> fdiv::Written<6>))
        .fragment(0x36)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_67ee, fdiv::form7_st6(fdiv::Registers) -> fdiv::Written<5>))
        .fragment(0x37)
        .run()
        .assert_same();
}

#[test]
fn fdiv_fragments_of_st7() {
    Diff::new(entry!(0x00ed_6802, fdiv::form0_st7(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6827, fdiv::form2_st7(fdiv::Registers) -> fdiv::Written<0>))
        .fragment(0x3a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6846, fdiv::form4_st7(fdiv::Registers) -> fdiv::Written<7>))
        .fragment(0x3c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6866, fdiv::form5_st7(fdiv::Registers) -> fdiv::Written<6>))
        .fragment(0x3d)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_687a, fdiv::form6_st7(fdiv::Registers) -> fdiv::Written<7>))
        .fragment(0x3e)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_6892, fdiv::form7_st7(fdiv::Registers) -> fdiv::Written<6>))
        .fragment(0x3f)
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
/// the TLS callback's page, the handle table's blocks (blocks -1, 0 and 1). `_lock`, `_unlock`,
/// `_unlock_fhandle` and `__unlock_file` are CRT natives: every lock has a section, and
/// `EnterCriticalSection` and `LeaveCriticalSection` log the section they are given.
fn glue_world(e: &mut Engine) {
    world(e);
    e.map(ANSWERS, 0x1000);
    e.map(0x0127_1000, 0x1000);
    e.map(BLOCKS, 0x2000);
    for i in 0..0x800u32 {
        e.mem.set_u32(BLOCKS + 4 * i, 0xffff_ffff - i);
    }
    e.mem.set_u32(0x0127_095c, BLOCKS + 0x1000);
    e.mem.set_u32(0x0127_0960, BLOCKS);
    e.mem.set_u32(0x0127_0964, BLOCKS + 0x800);
    for n in 0..0x24u32 {
        e.mem.set_u32(0x011c_28a8 + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
}

/// Handles in blocks 0 and 1 and in block -1 (a negative handle).
const HANDLES: &[u32] = &[0, 1, 0x1f, 0x20, 0x3f, 0xffff_ffe0, 0xffff_ffff];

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

/// Sizes that leave `esp + 4 - size` aligned or not (the size grows by its low bits, all ones when
/// that carries), within the mapped stack and past it. `__alloca_probe` (`00ec8660`) is a CRT
/// native and runs: past the stack its read of the page below stops, as the exe's would fault.
#[test]
fn alloca_probe_16() {
    const STACK: u32 = 0x0510_0000;
    Diff::new(entry!(0x00ec_5ec0, glue::alloca_probe_16(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                0,
                4,
                0x13,
                0xfec,
                0x1000,
                0x2404,
                0x6ff0,
                0x7ffc,
                0x8000,
                0xffff_fff0,
                0xffff_fffc,
                0xffff_ffff,
            ]),
            Input::Of(&[
                STACK + 0x7ff0,
                STACK + 0x7ffc,
                STACK + 0x7ff3,
                STACK + 0x4008,
            ]),
        ])
        .expect_stops(|case| {
            let (size, esp) = (case.word(0), case.word(1));
            let size = size.saturating_add(esp.wrapping_add(4).wrapping_sub(size) & 0xf);
            esp.saturating_sub(size) < STACK
        })
        .setup(|e, case| {
            glue_world(e);
            e.map(STACK, 0x8000);
            e.mem.set_u32(case.word(1), 0x00ab_cdef);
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
            // `__encode_pointer` (`00ed0f17`) is a CRT native: its imports answer no thread's slots,
            // `KERNEL32` at 0x5000 and its `EncodePointer` at 0x6000, which flips bits so the stored
            // words show the encoding.
            e.register(0x00fd_f044, |_, _| ret(0));
            e.register(0x00fd_f198, |_, _| ret(0x5000));
            e.register(0x00fd_f0ac, |_, _| ret(0x6000));
            e.register(0x00fd_f104, |_, _| ret(0));
            e.register(0x6000, |_, a| ret(a[0] ^ 0x55aa));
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
        .inputs(&[Input::Of(HANDLES)])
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
        .inputs(&[Input::Of(HANDLES)])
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
        .inputs(&[Input::Of(HANDLES)])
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

/// `__sopen_helper`'s `__finally` block: [`HELPER_FINALLY`].
#[test]
fn sopen_helper_finally() {
    Diff::new(entry!(
        0x00ee_38da,
        glue::sopen_helper_finally(u32, u32, u32)
    ))
    .common()
    .inputs(HELPER_FINALLY)
    .setup(helper_finally)
    .run()
    .assert_same();
}

/// `_wsopen_helper`'s `__finally` block: [`HELPER_FINALLY`].
#[test]
fn wsopen_helper_finally() {
    Diff::new(entry!(
        0x00ee_58ad,
        glue::wsopen_helper_finally(u32, u32, u32)
    ))
    .common()
    .inputs(HELPER_FINALLY)
    .setup(helper_finally)
    .run()
    .assert_same();
}

/// An open helper's `__finally` block: no unlock, an unlock, and an unlock after an error that
/// clears the handle's `FOPEN` bit, for handles in the first and second block, the last entry of
/// one, and a negative one (the block before the table). Every handle starts open, so the clear
/// shows.
const HELPER_FINALLY: &[Input] = &[
    Input::Of(&[0, 1, 0x8000_0000]),
    Input::Of(&[0, 1, 0xffff_fff5]),
    Input::Of(&[0, 3, 0x1f, 0x20, 0x23, 0x3f, 0xffff_ffff]),
];

/// [`HELPER_FINALLY`]' set-up.
fn helper_finally(e: &mut Engine, case: &Case) -> Vec<u32> {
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

/// The iterator's `__finally` block: `__ArrayUnwind` (the family's) of the elements made unless the
/// loop was done, the destructor logging each element.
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
        e.register(DTOR, |e, a| {
            log(e, DTOR, a[0]);
            ret(0)
        });
        vec![case.word(0), case.word(1), case.word(2), case.word(3), DTOR]
    })
    .run()
    .assert_same();
}

/// `__strupr_s`, with `__strupr_s_l` (a member, compared in `misc3`) standing in.
#[test]
fn strupr_s() {
    Diff::new(entry!(0x00ec_bc5b, glue::strupr_s(u32, u32) -> u32))
        .by_address()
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
            // `_atexit` and `__onexit` (`00ec658f`, `00ec6553`) are CRT natives: the exit table
            // (its start and end, unencoded through the thread block's null pointers) is an empty
            // block of 0x80 bytes whose size `_msize` answers, and the function is stored in it.
            let table = e.mem.alloc(0x80);
            e.mem.set_u32(0x0127_1a8c, table);
            e.mem.set_u32(0x0127_1a88, table);
            e.register(0x00ec_d31f, |e, a| {
                log(e, 0xd31f, a[0]);
                ret(0x80)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `doexit(code, 0, 0)`. `doexit` (`00eccd99`) is a CRT native and runs over its own tests' exit
/// tables ([`runtime::exit_world`]): every table, after a finished exit or not.
#[test]
fn exit() {
    Diff::new(entry!(0x00ec_cec5, glue::exit(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 3, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            runtime::exit_world(e, case.word(1), 0, case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The stdio terminator: `_flushall` (a CRT native, over no streams), `_fcloseall` only when the
/// byte is set (the family's, closing nothing: no streams past the standard three); the table freed,
/// null or not.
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
/// `_ownlocale` or the global status keeps, or that `___updatetlocinfo` refreshes. That is a CRT
/// native and runs: under `_lock(0xC)` it puts the global info in the thread's slot, raising its
/// counts and lowering the old info's (`InterlockedIncrement` and `InterlockedDecrement` log the
/// count's address); the old info keeps a count, so nothing is freed.
fn thread_locales(e: &mut Engine, case: &Case) -> Vec<u32> {
    glue_world(e);
    let (global, own) = (OUT + 0x400, OUT + 0x500);
    for (n, info) in [global, own].iter().enumerate() {
        e.mem.set_u32(*info, 2);
        e.mem.set_u32(info + 0xc8, 0x0c80_0000 + n as u32);
    }
    e.mem.set_u32(PTLOCINFO, global);
    e.mem
        .set_u32(PTD + 0x6c, if case.word(0) == 0 { global } else { own });
    e.mem.set_u32(PTD + 0x70, case.word(1));
    e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(2));
    interlocked_counts(e);
    vec![]
}

/// `InterlockedIncrement` and `InterlockedDecrement`, which the CRT's locale reference walks reach:
/// they log the count's address and leave it.
fn interlocked_counts(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        log(e, 0xf1c0, a[0]);
        ret(0)
    });
    e.register(0x00fd_f1c4, |e, a| {
        log(e, 0xf1c4, a[0]);
        ret(0)
    });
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

/// `setlocale` over every branch: categories in range and past it, no text, `"C"` and another text,
/// no new info, `__setlocale_nolock` failing or not, and the thread's `_ownlocale` and the global
/// status keeping the global locale or not. `strcmp`, `memcpy`, `___updatetlocinfo`,
/// `__updatetlocinfoEx_nolock`, the reference walks (`___addlocaleref`, `___removelocaleref`) and
/// `___freetlocinfo` run, with `InterlockedIncrement`, `InterlockedDecrement` and `free` logging
/// what they are given; the rest of the locale machinery (`__copytlocinfo_nolock`,
/// `__setlocale_nolock` and `sync_legacy_variables_lk`, members compared in `locale2`) is stood in,
/// so the family goes by address.
#[test]
fn setlocale() {
    Diff::new(entry!(0x00ed_036e, glue::setlocale(u32, u32) -> u32))
        .by_address()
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
            // The new info as `___freetlocinfo` frees it when `__setlocale_nolock` fails: no
            // `lconv` or ctype tables, the C locale's `lc_time` and category names and no wide
            // names, so only the info itself goes to `free`. The global info keeps a count, so
            // swapping it out frees nothing.
            e.mem.set_u32(OUT + 0x8bc, 0);
            e.mem.set_u32(OUT + 0x8c0, 0);
            e.mem.set_u32(OUT + 0x8d4, 0x011c_2a98);
            for i in 0..6 {
                e.mem.set_u32(OUT + 0x848 + 0x10 * i, 0x011c_2318);
                e.mem.set_u32(OUT + 0x84c + 0x10 * i, 0);
            }
            e.mem.set_u32(OUT + 0xa00, 1);
            e.mem.set_u32(PTLOCINFO, OUT + 0xa00);
            e.mem.set_u32(PTD + 0x6c, OUT + 0x900);
            e.mem.set_u32(PTD + 0x70, case.word(4));
            e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(5));
            e.mem.set_u32(ANSWERS, case.word(2));
            e.mem.set_u32(ANSWERS + 4, case.word(3));
            e.register(0x00ed_0d24, |e, _| answer(e, 0));
            e.register(0x00ec_f6de, |e, a| {
                let w = e.mem.u32(a[1] + 0xc);
                e.mem.set_u32(a[0] + 0x10, w);
                ret(0)
            });
            e.register(0x00ed_0153, |e, _| answer(e, 1));
            interlocked_counts(e);
            e.register(0x00ec_d291, |e, a| {
                log(e, 0xd291, a[0]);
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
