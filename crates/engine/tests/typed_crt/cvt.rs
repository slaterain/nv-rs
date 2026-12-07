//! The floating-point conversions to text (`engine_typed::crt::cvt`), each against its translation.
//!
//! The world, beyond the family's: the power-of-ten tables `$I10_OUTPUT` walks, computed from the
//! exact powers as the exe's entries are (the translation's unit tests check them against the exe
//! byte for byte), the special texts and the `%e` exponent template where the exe has them, the
//! output-format byte, and a locale: the thread's (its locale and multibyte infos the global ones,
//! so `_LocaleUpdate` updates nothing) and an object, with the decimal point `'.'` or `','` and the
//! ctype table `__atof_l` skips spaces by (`mb_cur_max` 1 or 2). Nothing else stands in: `strcpy_s`
//! and `_fltin2` run translated, `__invoke_watson` logs.

use super::*;
use engine_typed::crt::cvt;

/// A page for the locale and the conversions' buffers.
const CVT: u32 = 0x050c_0000;
/// The locale infos (`mb_cur_max` 1 and 2), the multibyte info, the objects for each, the `lconv`,
/// the decimal point's text and the ctype table.
const INFO: u32 = CVT;
const MB_INFO: u32 = CVT + 0x100;
const MBC: u32 = CVT + 0x200;
const LOCALE_OBJECT: u32 = CVT + 0x210;
const MB_LOCALE_OBJECT: u32 = CVT + 0x218;
const LCONV: u32 = CVT + 0x220;
const POINT: u32 = CVT + 0x230;
const CTYPES: u32 = CVT + 0x400;
/// The double a conversion reads, the `_strflt`, its digits, the `_FloatOutStruct`, a text and the
/// buffer the text is built in (with room for 400 digits).
const VALUE: u32 = CVT + 0x600;
const FLT: u32 = CVT + 0x620;
const DIGITS: u32 = CVT + 0x640;
const FOS: u32 = CVT + 0x680;
const TEXT: u32 = CVT + 0x6c0;
const BUFFER: u32 = CVT + 0x800;
/// `__ptlocinfo` and `__ptmbcinfo`.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
/// The tables, the texts, the template and the output-format byte.
const POW10_POSITIVE: u32 = 0x011c_2cb0;
const POW10_NEGATIVE: u32 = 0x011c_2e10;
const SPECIAL_TEXTS: [(u32, &[u8]); 5] = [
    (0x0110_0894, b"1#QNAN\0"),
    (0x0110_089c, b"1#INF\0"),
    (0x0110_08a4, b"1#IND\0"),
    (0x0110_08ac, b"1#SNAN\0"),
    (0x010f_2a48, b"e+000\0"),
];
const OUTPUT_FORMAT: u32 = 0x0127_0800;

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

/// One table entry: the top 64 bits rounded to nearest (bytes 2-9), the next 16 rounded on their
/// own (bytes 0-1), the exponent biased by 0x3ffe (bytes 10-11).
fn entry(k: i32) -> [u8; 12] {
    let (bits, exponent) = power_bits(k);
    let take = |range: std::ops::Range<usize>| range.fold(0u64, |v, i| v << 1 | u64::from(bits[i]));
    let high = take(0..64).wrapping_add(u64::from(bits[64]));
    let low = (take(64..80) as u16).wrapping_add(u16::from(bits[80]));
    let mut out = [0u8; 12];
    out[0..2].copy_from_slice(&low.to_le_bytes());
    out[2..10].copy_from_slice(&high.to_le_bytes());
    out[10..12].copy_from_slice(&((exponent + 0x3ffe) as u16).to_le_bytes());
    out
}

/// The tables: 10^(j * 8^g) for g 0..4 and j 1..7, then 10^4096, positive and negative. Their
/// bytes are worked out once per process: the exact powers down to 10^-4096 took about 100 ms of
/// every engine's setup in the test build, nearly all of a case's time.
fn power_tables(e: &mut Engine) {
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
        [(POW10_POSITIVE, table(1)), (POW10_NEGATIVE, table(-1))]
    });
    for (at, bytes) in tables {
        e.mem.write(*at, bytes);
    }
}

/// The ctype bits `__atof_l` reads: spaces 8, digits 0x84.
fn ctype(c: u8) -> u16 {
    match c {
        0x09..=0x0d | b' ' => 8,
        b'0'..=b'9' => 0x84,
        _ => 0,
    }
}

/// The family's world, the tables and texts, the output-format byte and the locales with the
/// decimal point `point`; the thread keeps its own locale when `own` (bit 1 of `_ownlocale` set).
fn cvt_world(e: &mut Engine, point: u8, format: u8, own: bool) {
    world(e);
    e.map(0x0110_0000, 0x1000);
    e.map(CVT, 0x2000);
    power_tables(e);
    for (at, text) in SPECIAL_TEXTS {
        e.mem.write(at, text);
    }
    e.mem.set_u8(OUTPUT_FORMAT, format);
    for (info, mb_cur_max) in [(INFO, 1), (MB_INFO, 2)] {
        e.mem.set_u32(info + 0xac, mb_cur_max);
        e.mem.set_u32(info + 0xbc, LCONV);
        e.mem.set_u32(info + 0xc8, CTYPES);
    }
    e.mem.set_u32(LCONV, POINT);
    e.mem.set_u8(POINT, point);
    for c in 0..=255u8 {
        e.mem.set_u16(CTYPES + 2 * u32::from(c), ctype(c));
    }
    for (object, info) in [(LOCALE_OBJECT, INFO), (MB_LOCALE_OBJECT, MB_INFO)] {
        e.mem.set_u32(object, info);
        e.mem.set_u32(object + 4, MBC);
    }
    e.mem.set_u32(GLOBAL_LOCALE_INFO, INFO);
    e.mem.set_u32(GLOBAL_MBC_INFO, MBC);
    e.mem.set_u32(PTD + 0x68, MBC);
    e.mem.set_u32(PTD + 0x6c, INFO);
    e.mem.set_u32(PTD + 0x70, if own { 7 } else { 5 });
    for i in 0..0x800u32 {
        e.mem.set_u8(BUFFER + i, 0xee);
    }
}

/// The doubles the conversions see: zeros, a denormal, the extremes, infinities and NaNs, numbers
/// that round at a 5, powers of ten and their neighbours, and ordinary ones of each size.
fn doubles() -> &'static [u32] {
    &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
    ]
}

/// [`doubles`]'s double at an index.
fn double_at(i: u32) -> f64 {
    const BITS: [u64; 24] = [
        0,
        1 << 63,
        1,
        0x000f_ffff_ffff_ffff,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0xfff8_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0xfff8_0000_0000_0001,
        0x3ff0_0000_0000_0000,
        0x4004_0000_0000_0000,
        0x3fb9_9999_9999_999a,
        0xbfe0_0000_0000_0000,
        0x4058_e000_0000_0000,
        0x408f_3c00_0000_0000,
        0x3fef_ae14_7ae1_47ae,
        0x44b5_2d02_c7e1_4af6,
        0x3e45_798e_e230_8c3a,
        0x4122_d687_e000_0000,
        0xc0c8_1cd6_e631_f8a1,
        0x4341_c37a_e000_0000,
    ];
    f64::from_bits(BITS[i as usize])
}

/// The 80-bit form of a double (as `___dtold` makes it): the significand's two words and the sign
/// and exponent word, its upper half `junk`.
fn wide(x: f64, junk: u32) -> [u32; 3] {
    let bits = x.to_bits();
    let sign = (bits >> 48) as u32 & 0x8000;
    let exponent = (bits >> 52) as u32 & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let (significand, biased) = match exponent {
        0 if fraction == 0 => (0, 0),
        0 => {
            let shift = fraction.leading_zeros() - 11;
            (fraction << (11 + shift), 0x3c01 - shift)
        }
        0x7ff => (1 << 63 | fraction << 11, 0x7fff),
        _ => (1 << 63 | fraction << 11, exponent + 0x3c00),
    };
    [
        significand as u32,
        (significand >> 32) as u32,
        sign | biased | junk << 16,
    ]
}

/// Special 80-bit numbers: zeros, unnormal significands, each NaN and infinity pattern, the
/// smallest and largest exponents, numbers past the double range, and denormals (an exponent of
/// 0: the multiplication counts it one more, and `[1, 0, 0]`'s product moves down to exponent 0).
const SPECIALS: &[[u32; 3]] = &[
    [0, 0, 0],
    [0, 0, 0x8000],
    [0, 0x8000_0000, 0x7fff],
    [0, 0x8000_0000, 0xffff],
    [0, 0xc000_0000, 0xffff],
    [1, 0xc000_0000, 0xffff],
    [0, 0xc000_0000, 0x7fff],
    [0, 0xa000_0000, 0x7fff],
    [5, 0x8000_0000, 0x7fff],
    [0, 0, 0x7fff],
    [0x1234, 0x0000_0001, 0xffff],
    [0, 0x4000_0000, 0x3fff],
    [0xffff_ffff, 0xffff_ffff, 0x3ffe],
    [0xffff_ffff, 0xffff_ffff, 0x7ffe],
    [0x9abc_def0, 0x1234_5678, 0x0001],
    [0x0000_0001, 0x8000_0000, 0x43ff],
    [0x5555_5555, 0xaaaa_aaaa, 0x0123],
    [0x8765_4321, 0xfedc_ba98, 0x5432],
    [0, 0x8000_0000, 0x3fff],
    [0, 0xa000_0000, 0x4002],
    [1, 0, 0],
    [0, 0x4000_0000, 0],
];

/// Digit counts: the 17 `__fltout2` asks, none, one, negative, and past the 21 kept.
const DIGIT_COUNTS: &[u32] = &[0x11, 0, 1, 5, 0xffff_fffd, 0x18];

/// `___dtold` of every kind of double.
#[test]
fn dtold() {
    Diff::new(entry!(0x00ed_f2ae, cvt::dtold(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::F64])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            cvt_world(e, b'.', 0, false);
            e.mem.set_u64(VALUE, case.f64(0).to_bits());
            e.mem.write(FLT, &[0xcc; 12]);
            vec![FLT, VALUE]
        })
        .run()
        .assert_same();
}

/// `$I10_OUTPUT` of doubles widened, with each digit count and both flags.
#[test]
fn i10_output_doubles() {
    Diff::new(entry!(
        0x00ee_47cb,
        cvt::i10_output(u32, u32, u32, i32, u32, Ptr) -> i32
    ))
    .common()
    .inputs(&[
        Input::F64,
        Input::Of(DIGIT_COUNTS),
        Input::Flag,
        Input::Of(&[0, 0x1234]),
    ])
    .float_sweep(FLOAT_SWEEP)
    .max_cases(400)
    .setup(|e, case| {
        cvt_world(e, b'.', 0, false);
        e.mem.write(FOS, &[0xcc; 0x20]);
        let [w0, w1, w2] = wide(case.f64(0), case.word(3));
        vec![w0, w1, w2, case.word(1), case.word(2), FOS]
    })
    .run()
    .assert_same();
}

/// `$I10_OUTPUT` of the special 80-bit numbers, with each digit count and both flags.
#[test]
fn i10_output_specials() {
    Diff::new(entry!(
        0x00ee_47cb,
        cvt::i10_output(u32, u32, u32, i32, u32, Ptr) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
        ]),
        Input::Of(DIGIT_COUNTS),
        Input::Flag,
    ])
    .max_cases(300)
    .setup(|e, case| {
        cvt_world(e, b'.', 0, false);
        e.mem.write(FOS, &[0xcc; 0x20]);
        let [w0, w1, w2] = SPECIALS[case.word(0) as usize];
        vec![w0, w1, w2, case.word(1), case.word(2), FOS]
    })
    .run()
    .assert_same();
}

/// `__fltout2` of every kind of double, into a buffer that fits the digits and one that doesn't
/// (`strcpy_s` fails: `__invoke_watson`).
#[test]
fn fltout2() {
    Diff::new(entry!(
        0x00ed_f36b,
        cvt::fltout2(u32, u32, Ptr, Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::F64, Input::Of(&[0x16, 4])])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        cvt_world(e, b'.', 0, false);
        let [low, high] = words(case.f64(0));
        vec![low, high, FLT, DIGITS, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Mantissas `__fptostr` rounds: plain, all nines (a carry into the first place), a 5 next, short,
/// empty, 17 digits.
const MANTISSAS: &[&[u8]] = &[
    b"12345678901234567",
    b"99999",
    b"5",
    b"12",
    b"",
    b"49999",
    b"95",
];

/// `__fptostr`: a null buffer, no size, sizes too small and enough, counts negative to past the
/// mantissa, each mantissa.
#[test]
fn fptostr() {
    Diff::new(entry!(0x00ee_18cb, cvt::fptostr(Ptr, u32, i32, Ptr) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[BUFFER, 0]),
            Input::Of(&[0x40, 0, 1, 4, 6]),
            Input::Of(&[3, 0, 0xffff_ffff, 5, 17, 0x1e]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[3, 0xffff_fffe]),
        ])
        .max_cases(500)
        .setup(|e, case| {
            cvt_world(e, b'.', 0, false);
            let mantissa = MANTISSAS[case.word(3) as usize];
            e.mem.write(DIGITS, mantissa);
            e.mem.set_u8(DIGITS + mantissa.len() as u32, 0);
            e.mem.set_u32(FLT, 0x20);
            e.mem.set_u32(FLT + 4, case.word(4));
            e.mem.set_u32(FLT + 0xc, DIGITS);
            vec![case.word(0), case.word(1), case.word(2), FLT]
        })
        .run()
        .assert_same();
}

/// `__shift` by nothing, one and more, of an empty text and longer ones.
#[test]
fn shift() {
    const TEXTS: [&[u8]; 3] = [b"", b"12345", b"1234567890123456789012345678901234567890"];
    Diff::new(entry!(0x00ed_1b03, cvt::shift(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 3, 0x10])])
        .setup(|e, case| {
            cvt_world(e, b'.', 0, false);
            let text = TEXTS[case.word(0) as usize];
            e.mem.write(TEXT, text);
            e.mem.set_u8(TEXT + text.len() as u32, 0);
            vec![TEXT, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The buffer sizes the layouts get: roomy, none, unbounded, and small ones.
const SIZES: &[u32] = &[0x40, 0, 0xffff_ffff, 3, 0xb];
/// The decimals they get.
const DECIMALS: &[u32] = &[6, 0, 2, 0xffff_ffff, 17, 0x20];

/// `__cftof_l` of every kind of double, each size and number of decimals, with the thread's locale
/// (point `','`, its own or not) and an object's.
#[test]
fn cftof_l() {
    Diff::new(entry!(
        0x00ed_2211,
        cvt::cftof_l(Ptr, Ptr, u32, i32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(doubles()),
        Input::Of(&[BUFFER, 0]),
        Input::Of(SIZES),
        Input::Of(DECIMALS),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(500)
    .setup(|e, case| {
        cvt_world(e, b',', 0, case.word(4) == 1);
        e.mem.set_u64(VALUE, double_at(case.word(0)).to_bits());
        let locale = if case.word(4) == 2 { LOCALE_OBJECT } else { 0 };
        vec![VALUE, case.word(1), case.word(2), case.word(3), locale]
    })
    .run()
    .assert_same();
}

/// `__cftof` (the thread's locale) of every kind of double.
#[test]
fn cftof() {
    Diff::new(entry!(0x00ed_22cc, cvt::cftof(Ptr, Ptr, u32, i32) -> i32))
        .common()
        .inputs(&[
            Input::Of(doubles()),
            Input::Of(&[0x40, 0xffff_ffff, 3]),
            Input::Of(&[6, 0, 3]),
        ])
        .setup(|e, case| {
            cvt_world(e, b'.', 0, false);
            e.mem.set_u64(VALUE, double_at(case.word(0)).to_bits());
            vec![VALUE, BUFFER, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// `__cftoe_l` of every kind of double, each size and number of decimals, small and capital `e`,
/// the output-format bit (a leading 0 of the exponent dropped), with the thread's locale and an
/// object's.
#[test]
fn cftoe_l() {
    Diff::new(entry!(
        0x00ed_1cb7,
        cvt::cftoe_l(Ptr, Ptr, u32, i32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(doubles()),
        Input::Of(&[BUFFER, 0]),
        Input::Of(SIZES),
        Input::Of(DECIMALS),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        cvt_world(e, b',', case.word(6) as u8, case.word(5) == 1);
        e.mem.set_u64(VALUE, double_at(case.word(0)).to_bits());
        let locale = if case.word(5) == 2 { LOCALE_OBJECT } else { 0 };
        vec![
            VALUE,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            locale,
        ]
    })
    .run()
    .assert_same();
}

/// `__cftoe` (the thread's locale) of every kind of double.
#[test]
fn cftoe() {
    Diff::new(entry!(
        0x00ed_1d87,
        cvt::cftoe(Ptr, Ptr, u32, i32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(doubles()),
        Input::Of(&[0x40, 0xffff_ffff, 9]),
        Input::Of(&[6, 0, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        cvt_world(e, b'.', 0, false);
        e.mem.set_u64(VALUE, double_at(case.word(0)).to_bits());
        vec![VALUE, BUFFER, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// A `_strflt` for the layouts called on their own: the sign, the point position and the digits
/// `__fptostr` would have left in the buffer after the sign's (and the point's) place.
fn laid_digits(e: &mut Engine, negative: bool, decpt: u32, at: u32) {
    e.mem.set_u32(FLT, if negative { 0x2d } else { 0x20 });
    e.mem.set_u32(FLT + 4, decpt);
    e.mem.set_u32(FLT + 0xc, DIGITS);
    e.mem.write(DIGITS, b"1234567\0");
    e.mem.write(at, b"1234567\0");
}

/// Point positions: inside the digits, before them, far before, at the first.
const POSITIONS: &[u32] = &[3, 0, 0xffff_fffd, 0xffff_fff0, 1, 8];

/// `__cftof2_l` with and without the `%g` flag (which `__cftof_l` never passes), each position and
/// number of decimals, a negative number, no buffer or size.
#[test]
fn cftof2_l() {
    Diff::new(entry!(
        0x00ed_211a,
        cvt::cftof2_l(u32, u32, u32, i32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(POSITIONS),
        Input::Of(&[3, 0, 2, 7, 0x10, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x100]),
        Input::Flag,
        Input::Of(&[BUFFER, 0]),
        Input::Of(&[0x40, 0]),
        Input::Of(&[0, LOCALE_OBJECT]),
    ])
    .max_cases(500)
    .setup(|e, case| {
        cvt_world(e, b',', 0, false);
        let negative = case.word(3) == 1;
        laid_digits(e, negative, case.word(0), BUFFER + u32::from(negative));
        vec![
            FLT,
            case.word(4),
            case.word(5),
            case.word(1),
            case.word(2),
            case.word(6),
        ]
    })
    .run()
    .assert_same();
}

/// `__cftoe2_l` with and without the `%g` flag, each exponent size and sign, a zero mantissa, each
/// number of decimals, sizes too small, a negative number, capitals and the output-format bit.
#[test]
fn cftoe2_l() {
    Diff::new(entry!(
        0x00ed_1b48,
        cvt::cftoe2_l(u32, u32, i32, u32, u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 1, 0, 0xffff_fff0, 0x65, 0xffff_ff9c, 0x135]),
        Input::Of(&[3, 0, 0xffff_ffff, 0x20]),
        Input::Of(&[0, 1, 0x100]),
        Input::Flag,
        Input::Of(&[0x40, 0, 0xc, 0xffff_ffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[BUFFER, 0]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        cvt_world(e, b',', case.word(6) as u8, false);
        let negative = case.word(3) == 1;
        let decimals = case.word(1) as i32;
        laid_digits(
            e,
            negative,
            case.word(0),
            BUFFER + u32::from(negative) + u32::from(decimals > 0),
        );
        if case.word(5) == 2 {
            e.mem.write(DIGITS, b"0\0");
        }
        let capitals = u32::from(case.word(5) == 1);
        vec![
            case.word(7),
            case.word(4),
            case.word(1),
            capitals,
            FLT,
            case.word(2),
            if case.word(6) == 1 { LOCALE_OBJECT } else { 0 },
        ]
    })
    .run()
    .assert_same();
}

/// `__gcvt_s`: a null buffer, no size, a digit count not below the size, `%e` and `%f` choices for
/// every kind of double, a size too small for the text (the conversion's error), the point `','`.
#[test]
fn gcvt_s() {
    Diff::new(entry!(0x00ec_dbf6, cvt::gcvt_s(Ptr, u32, f64, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(doubles()),
            Input::Of(&[BUFFER, 0]),
            Input::Of(&[0x40, 0, 5, 0x18, 8]),
            Input::Of(&[6, 1, 0, 17, 0x40, 3]),
            Input::Of(&[b'.' as u32, b',' as u32]),
        ])
        .max_cases(500)
        .setup(|e, case| {
            cvt_world(e, case.word(4) as u8, 0, false);
            let [low, high] = words(double_at(case.word(0)));
            vec![case.word(1), case.word(2), low, high, case.word(3)]
        })
        .run()
        .assert_same();
}

/// `__gcvt_s` over the float sweep.
#[test]
fn gcvt_s_sweep() {
    Diff::new(entry!(0x00ec_dbf6, cvt::gcvt_s(Ptr, u32, f64, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[BUFFER]),
            Input::Of(&[0x40]),
            Input::F64,
            Input::Of(&[6, 17, 1]),
        ])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            cvt_world(e, b'.', 0, false);
            let [low, high] = words(case.f64(2));
            vec![case.word(0), case.word(1), low, high, case.word(3)]
        })
        .run()
        .assert_same();
}

/// The texts `__atof_l` reads.
const ATOF_TEXTS: &[&[u8]] = &[
    b"  1.5",
    b"\t\n-2,25e3",
    b"abc",
    b"",
    b"1e400",
    b" 3.25x",
    b"-0",
    b"   ",
];

/// `__atof_l`: a null string, leading spaces through the table and through `_isctype_l`, each text,
/// the thread's locale and the objects.
#[test]
fn atof_l() {
    Diff::new(entry!(0x00ec_a4c8, cvt::atof_l(Ptr, u32) -> f64))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, case| {
            cvt_world(e, if case.word(2) == 1 { b',' } else { b'.' }, 0, false);
            let string = match case.word(0) {
                8 => 0,
                i => {
                    let text = ATOF_TEXTS[i as usize];
                    e.mem.write(TEXT, text);
                    e.mem.set_u8(TEXT + text.len() as u32, 0);
                    TEXT
                }
            };
            let locale = match case.word(1) {
                1 => LOCALE_OBJECT,
                2 => MB_LOCALE_OBJECT,
                _ => 0,
            };
            vec![string, locale]
        })
        .run()
        .assert_same();
}
