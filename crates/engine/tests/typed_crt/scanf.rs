//! The formatted input (`engine_typed::crt::scanf`, batch core-010): `sscanf`, `_vscan_fn`,
//! `_input_l` and its character helpers, the character classes, `_mbtowc_l`, the `_cfltcvt_tab`
//! set-up and the text-to-float conversion, each against its translation.
//!
//! Two locales: the C one ([`INFO`]: one byte a character, no `LC_CTYPE` handle, '.' the decimal
//! point) and a multibyte one ([`INFO_MB`]: `mb_cur_max` 2, lead bytes 0x81 to 0x9f, a handle, ','
//! the decimal point), each with its own ctype table, as locale arguments ([`LOCALE`],
//! [`LOCALE_MB`]) and as the thread's (the global one, so `_LocaleUpdate` updates nothing). The
//! powers of ten and the format descriptors are written where the exe has them, computed: the
//! entries are the powers' top 64 bits rounded to nearest, then the next 16 bits rounded.
//!
//! What stands in, each logging its words and answering what the case's environment word ([`env`])
//! says: `__calloc_crt`, `__recalloc_crt` (overridable, so translated), `free`, `_malloc_crt`, the
//! `MultiByteToWideChar` import (a first byte 0xfe or the lead byte 0x9f fails), and the input
//! routine `_vscan_fn` is handed in its own test. The tests that read a file stream stand in
//! `_read` too (which hands the stream's text over once, or nothing, or an error) and so go by
//! address ([`read_stand_in`]). Every member of the C runtime family the code reaches
//! (`_LocaleUpdate`, `_isleadbyte_l`, `_isctype_l`, `strlen`, `memcpy`, `memset`, `_allmul`,
//! `_fileno`, `_getbuf`, the pointer codings, `errno` and the invalid-parameter report) runs native
//! on the typed side in the others.

use super::*;
use engine_typed::crt::scanf;

/// The page of the texts, formats, outputs, argument lists, streams and the stand-ins' words.
const SC: u32 = 0x0508_0000;
const TEXT: u32 = SC;
const FORMAT: u32 = SC + 0x400;
const OUTS: u32 = SC + 0x600;
const LIST: u32 = SC + 0x800;
const STREAM: u32 = SC + 0x900;
const BUF: u32 = SC + 0xa00;
/// The environment word of the case, and how many times `_read` was called.
const ENV: u32 = SC + 0xf00;
const READS: u32 = SC + 0xf04;
/// The page of the locales: the two ctype tables (index -1 first), the two locale infos, their
/// `lconv`s and decimal points, and the two `_locale_t`s.
const LOC: u32 = 0x0509_0000;
const TABLE: u32 = LOC + 0x200;
const TABLE_MB: u32 = LOC + 0x600;
const INFO: u32 = LOC + 0x800;
const INFO_MB: u32 = LOC + 0x900;
const LCONV: u32 = LOC + 0xa00;
const LCONV_MB: u32 = LOC + 0xa20;
const LOCALE: u32 = LOC + 0xa40;
const LOCALE_MB: u32 = LOC + 0xa48;
/// The `ioinfo` block of handles 0 to 0x1f.
const IOINFO: u32 = 0x050a_0000;
/// The page of the long float's text.
const LONG: u32 = 0x050c_0000;
/// The input routine `_vscan_fn` is handed in its own test.
const INPUT_STAND_IN: u32 = 0x0e40_0000;

/// The handles: open on a device (`ioinfo` flags 0x82: `_IOCTRLZ`), open on a file, open in a text
/// mode, open for Unicode.
const DEVICE: u32 = 3;
const FILE: u32 = 4;
const TEXT_MODE: u32 = 5;
const UNICODE: u32 = 6;

/// The environment word's bits: the thread owns its locale (`_LocaleUpdate` flags nothing),
/// `__calloc_crt`, `__recalloc_crt` and `_malloc_crt` fail, `_read` answers nothing (0x10) or an
/// error (0x20), `__locale_changed` is set, the thread's locale is the multibyte one.
const OWN_LOCALE: u32 = 1;
const CALLOC_FAILS: u32 = 2;
const RECALLOC_FAILS: u32 = 4;
const MALLOC_FAILS: u32 = 8;
const READ_NOTHING: u32 = 0x10;
const READ_ERROR: u32 = 0x20;
const LOCALE_CHANGED: u32 = 0x40;
const THREAD_MB: u32 = 0x80;

const ENVS: &[u32] = &[
    0,
    OWN_LOCALE,
    LOCALE_CHANGED,
    THREAD_MB,
    LOCALE_CHANGED | THREAD_MB,
    CALLOC_FAILS,
    CALLOC_FAILS | RECALLOC_FAILS,
    MALLOC_FAILS,
];

/// Case indices.
const IDX: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73,
    74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
];

/// The C locale's class bits for `c` (upper 1, lower 2, digit 4, space 8, punctuation 0x10, hex
/// 0x80, alpha 0x100), and in the multibyte table `_LEADBYTE` 0x8000 for 0x81 to 0x9f.
fn c_type(c: u8, multibyte: bool) -> u16 {
    let mut bits = 0;
    if c.is_ascii_uppercase() {
        bits |= 0x101;
    }
    if c.is_ascii_lowercase() {
        bits |= 0x102;
    }
    if c.is_ascii_digit() {
        bits |= 4;
    }
    if c == b' ' || (9..=13).contains(&c) {
        bits |= 8;
    }
    if c.is_ascii_punctuation() {
        bits |= 0x10;
    }
    if c.is_ascii_hexdigit() {
        bits |= 0x80;
    }
    if multibyte && (0x81..=0x9f).contains(&c) {
        bits |= 0x8000;
    }
    bits
}

/// A number as little-endian 32-bit limbs.
type Big = Vec<u32>;

fn big_mul_small(v: &mut Big, m: u32) {
    let mut carry = 0u64;
    for limb in v.iter_mut() {
        let x = u64::from(*limb) * u64::from(m) + carry;
        *limb = x as u32;
        carry = x >> 32;
    }
    if carry != 0 {
        v.push(carry as u32);
    }
}

fn big_bits(v: &Big) -> u32 {
    let top = v.iter().rposition(|l| *l != 0).unwrap();
    top as u32 * 32 + (32 - v[top].leading_zeros())
}

fn big_bit(v: &Big, i: u32) -> bool {
    let limb = (i / 32) as usize;
    limb < v.len() && v[limb] >> (i % 32) & 1 != 0
}

fn big_ge(a: &Big, b: &Big) -> bool {
    let n = a.len().max(b.len());
    for i in (0..n).rev() {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    true
}

fn big_sub(a: &mut Big, b: &Big) {
    let mut borrow = 0i64;
    for (i, limb) in a.iter_mut().enumerate() {
        let x = i64::from(*limb) - i64::from(b.get(i).copied().unwrap_or(0)) - borrow;
        borrow = i64::from(x < 0);
        *limb = x.rem_euclid(1 << 32) as u32;
    }
}

fn big_pow10(n: u32) -> Big {
    let mut v = vec![1];
    for _ in 0..n {
        big_mul_small(&mut v, 10);
    }
    v
}

/// The `_LDBL12` the CRT's power tables hold for 10^n or 10^-n, computed: the top 64 significand
/// bits rounded to nearest, then the next 16 bits (after the unrounded 64) rounded to nearest.
fn pow10_entry(n: u32, negative: bool) -> [u8; 12] {
    let mut bits = [false; 81];
    let exponent = if negative {
        let d = big_pow10(n);
        let length = big_bits(&d);
        let mut r: Big = vec![0; (length / 32 + 2) as usize];
        r[((length - 1) / 32) as usize] = 1 << ((length - 1) % 32);
        for bit in bits.iter_mut() {
            big_mul_small(&mut r, 2);
            if big_ge(&r, &d) {
                *bit = true;
                big_sub(&mut r, &d);
            }
        }
        -(length as i32)
    } else {
        let v = big_pow10(n);
        let length = big_bits(&v);
        for (k, bit) in bits.iter_mut().enumerate() {
            let k = k as u32;
            *bit = k < length && big_bit(&v, length - 1 - k);
        }
        length as i32 - 1
    };
    let take = |from: usize, count: usize| {
        bits[from..from + count]
            .iter()
            .fold(0u64, |acc, b| acc << 1 | u64::from(*b))
    };
    let high = take(0, 64) + u64::from(bits[64]);
    let low = take(64, 16) + u64::from(bits[80]);
    let mut entry = [0u8; 12];
    entry[0..2].copy_from_slice(&(low as u16).to_le_bytes());
    entry[2..10].copy_from_slice(&high.to_le_bytes());
    entry[10..12].copy_from_slice(&((0x3fff + exponent) as u16).to_le_bytes());
    entry
}

/// `_pow10pos` and `_pow10neg` as [`pow10_entry`] computes them (10^1..10^7, then by 8, 64, 512 and
/// 4096), worked out once for the process: the big-number arithmetic is most of a case's cost in
/// the test build, and every engine of every case writes the same bytes.
fn pow10_tables() -> &'static [([u8; 12], [u8; 12]); 29] {
    static TABLES: std::sync::OnceLock<[([u8; 12], [u8; 12]); 29]> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        std::array::from_fn(|index| {
            let index = index as u32;
            let n = (index % 7 + 1) * 8u32.pow(index / 7);
            (pow10_entry(n, false), pow10_entry(n, true))
        })
    })
}

/// The locales, the tables the conversion reads, the thread's locale, the `ioinfo` block and the
/// stand-ins, from the environment word `env` ([`ENVS`]).
fn scan_world(e: &mut Engine, env: u32) {
    world(e);
    e.map(SC, 0x1000);
    e.map(LOC, 0x1000);
    e.map(IOINFO, 0x1000);
    e.mem.set_u32(ENV, env);
    for c in 0..=255u8 {
        e.mem.set_u16(TABLE + 2 * u32::from(c), c_type(c, false));
        e.mem.set_u16(TABLE_MB + 2 * u32::from(c), c_type(c, true));
    }
    for (info, table, lconv, point, max, handle) in [
        (INFO, TABLE, LCONV, b'.', 1, 0),
        (INFO_MB, TABLE_MB, LCONV_MB, b',', 2, 0x411),
    ] {
        e.mem.set_u32(info + 4, 932);
        e.mem.set_u32(info + 0x14, handle);
        e.mem.set_u32(info + 0xac, max);
        e.mem.set_u32(info + 0xbc, lconv);
        e.mem.set_u32(info + 0xc8, table);
        e.mem.set_u32(lconv, lconv + 0x10);
        e.mem.set_u8(lconv + 0x10, point);
    }
    e.mem.set_u32(LOCALE, INFO);
    e.mem.set_u32(LOCALE_MB, INFO_MB);
    // `_pctype`, `__locale_changed`, the thread's locale (the global one) and its ownership.
    e.mem.set_u32(0x011c_23e8, TABLE);
    e.mem
        .set_u32(0x0126_fdf4, u32::from(env & LOCALE_CHANGED != 0));
    let thread_info = if env & THREAD_MB != 0 { INFO_MB } else { INFO };
    e.mem.set_u32(PTD + 0x6c, thread_info);
    e.mem.set_u32(0x011c_23f8, thread_info);
    e.mem.set_u32(PTD + 0x68, 0);
    e.mem.set_u32(0x011c_2218, 0);
    e.mem
        .set_u32(PTD + 0x70, if env & OWN_LOCALE != 0 { 2 } else { 0 });
    // `_fassign_l` in its `_cfltcvt_tab` slot (decoding passes it as it is).
    e.mem.set_u32(0x011c_1cf0, 0x00ed_1aa7);
    for (at, words) in [
        (0x011c_2c80, [0x400, 0xffff_fc01, 53, 11, 64, 0x3ff]),
        (0x011c_2c98, [0x80, 0xffff_ff81, 24, 8, 32, 0x7f]),
    ] {
        for (i, word) in (0u32..).zip(words) {
            e.mem.set_u32(at + 4 * i, word);
        }
    }
    for (index, (positive, negative)) in (0u32..).zip(pow10_tables()) {
        e.mem.write(0x011c_2cb0 + 12 * index, positive);
        e.mem.write(0x011c_2e10 + 12 * index, negative);
    }
    // The `ioinfo` block and `__badioinfo`'s flags.
    e.mem.set_u32(0x0127_0960, IOINFO);
    e.mem.set_u8(IOINFO + 0x40 * DEVICE + 4, 0x82);
    e.mem.set_u8(IOINFO + 0x40 * FILE + 4, 0x02);
    e.mem.set_u8(IOINFO + 0x40 * TEXT_MODE + 0x24, 0x01);
    e.mem.set_u8(IOINFO + 0x40 * UNICODE + 0x24, 0x80);
    e.mem.set_u8(0x011c_26f0 + 4, 0x82);
    stand_ins(e);
}

/// Whether the case's environment word has `bit`.
fn fails(e: &Engine, bit: u32) -> bool {
    e.mem.u32(ENV) & bit != 0
}

/// The stand-ins (see the file's head).
fn stand_ins(e: &mut Engine) {
    e.register(0x00ed_0d24, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d24, a[1]);
        if fails(e, CALLOC_FAILS) {
            return ret(0);
        }
        ret(e.mem.alloc(a[0].wrapping_mul(a[1])))
    });
    e.register(0x00ed_0dbe, |e, a| {
        log(e, 0x0dbe, a[0]);
        log(e, 0x0dbe, a[1]);
        log(e, 0x0dbe, a[2]);
        if fails(e, RECALLOC_FAILS) {
            return ret(0);
        }
        let block = e.mem.alloc(a[1].wrapping_mul(a[2]));
        let old = e.mem.bytes(a[0], a[1]);
        e.mem.write(block, &old);
        ret(block)
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        if fails(e, MALLOC_FAILS) {
            return ret(0);
        }
        ret(e.mem.alloc(a[0]))
    });
    // `MultiByteToWideChar(page, flags, text, count, out, size)`.
    e.register(0x00fd_f128, |e, a| {
        log(e, 0xf128, a[0]);
        log(e, 0xf128, a[3]);
        log(e, 0xf128, a[5]);
        let first = e.mem.u8(a[2]);
        if first == 0xfe || first == 0x9f {
            return ret(0);
        }
        if a[4] != 0 {
            let wide = if a[3] == 2 {
                u16::from_le_bytes([e.mem.u8(a[2] + 1), first])
            } else {
                0x100 + u16::from(first)
            };
            e.mem.set_u16(a[4], wide);
        }
        ret(1)
    });
}

/// `_read(handle, buffer, count)` standing in: the text at [`TEXT`] the first time, then nothing.
/// It is the family's, so the tests that read a file stream stand it in and go by address.
fn read_stand_in(e: &mut Engine) {
    e.register(0x00ed_cf0c, |e, a| {
        log(e, 0xcf0c, a[0]);
        log(e, 0xcf0c, a[2]);
        if fails(e, READ_ERROR) {
            return ret(0xffff_ffff);
        }
        let reads = e.mem.u32(READS);
        e.mem.set_u32(READS, reads + 1);
        if fails(e, READ_NOTHING) || reads != 0 {
            return ret(0);
        }
        let text = e.mem.cstr(TEXT);
        let n = (text.len() as u32).min(a[2]);
        e.mem.write(a[1], &text[..n as usize]);
        ret(n)
    });
}

/// A setup from a function of the case: [`scan_world`] with the case's last word as the
/// environment, the words.
fn scan(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        scan_world(e, case.word(case.0.len() - 1));
        f(e, case)
    }
}

fn cstr(e: &Engine, at: u32, text: &[u8]) {
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// The stream kinds: a string stream on [`TEXT`] (0), one with nothing left (1), a file stream
/// reading with its own buffer (2), one open for writing only (3), one not open (4), one with no
/// buffer yet (5), a read-write one (6), one with a buffer of its own set by `setvbuf` (7), and the
/// same file stream on a device (8), on a handle in a text mode (9), for Unicode (10) and on handle
/// -1 (11).
fn stream(e: &Engine, kind: u32) -> u32 {
    let length = e.mem.cstr(TEXT).len() as u32;
    let (ptr, count, base, flags, handle) = match kind {
        0 => (TEXT, length, TEXT, 0x49, 0xffff_ffff),
        1 => (TEXT + length, 0, TEXT, 0x49, 0xffff_ffff),
        2 => (BUF, 0, BUF, 0x09, FILE),
        3 => (BUF, 0, BUF, 0x0a, FILE),
        4 => (BUF, 0, BUF, 0x08, FILE),
        5 => (0, 0, 0, 0x01, FILE),
        6 => (BUF, 0, BUF, 0x88, FILE),
        7 => (BUF, 0, BUF, 0x409, FILE),
        8 => (BUF, 0, BUF, 0x09, DEVICE),
        9 => (BUF, 0, BUF, 0x09, TEXT_MODE),
        10 => (BUF, 0, BUF, 0x09, UNICODE),
        _ => (BUF, 0, BUF, 0x09, 0xffff_ffff),
    };
    e.mem.set_u32(STREAM, ptr);
    e.mem.set_u32(STREAM + 4, count);
    e.mem.set_u32(STREAM + 8, base);
    e.mem.set_u32(STREAM + 0xc, flags);
    e.mem.set_u32(STREAM + 0x10, handle);
    e.mem.set_u32(STREAM + 0x18, 0x200);
    STREAM
}

/// The scans: input text, format. Each gets four argument slots of 0x20 bytes from [`OUTS`].
const SCANS: &[(&[u8], &[u8])] = &[
    (b"255,128,64", b"%u,%u,%u"),
    (b"640,480", b"%u,%u,%u"),
    (b"7,x,9", b"%u,%u,%u"),
    (b"", b"%u"),
    (b" 1 , 2,3", b"%u , %u,%u"),
    (b"-42", b"%d"),
    (b"+17", b"%d"),
    (b"0x1F", b"%x"),
    (b"ff", b"%X"),
    (b"178", b"%o"),
    (b"0x10", b"%i"),
    (b"010", b"%i"),
    (b"12345", b"%3d"),
    (b"70000", b"%hd"),
    (b"-12345678901", b"%lld"),
    (b"123456789abc", b"%I64x"),
    (b"1 2", b"%*d %d"),
    (b"-x", b"%d"),
    (b" 123", b"%d%n"),
    (b"  abc def", b"%s"),
    (b"abcdef", b"%3c"),
    (b" x", b"%c"),
    (b"abcd", b"%[a-c]"),
    (b"xy,z", b"%[^,]"),
    (b"]]a", b"%[]]"),
    (b"abcdef", b"%4s"),
    (b"a=1", b"b=%s"),
    (b"%x", b"%%%s"),
    (b"0.1", b"%f"),
    (b"  -2.25", b"%f"),
    (b"3.4028235e38", b"%f"),
    (b"1e-40", b"%f"),
    (b"1e39", b"%lf"),
    (b"25E-1x", b"%f"),
    (b".5", b"%f"),
    (b"5.e1", b"%lf"),
    (b"1.5e+3", b"%Le"),
    (b"12.5", b"%3f"),
    (b"1e", b"%f"),
    (b"nan", b"%g"),
    (b"-0", b"%lf"),
    (b"0x", b"%x"),
    (b"0x12", b"%2x"),
    (b"07", b"%o"),
    (b"0777", b"%2i"),
    (b"0", b"%i"),
    (b"-0x1f", b"%I64i"),
    (b"12", b"%I32d"),
    (b"34", b"%Id"),
    (b"56", b"%Iq"),
    (b"ab", b"%ls"),
    (b"ab", b"%S"),
    (b"\x82\x41b", b"%lc"),
    (b"ab", b"%2wc"),
    (b"x-", b"%[a-]"),
    (b"zyq", b"%[z-a]"),
    (b"q]", b"%[^]a]"),
    (b"abc", b"%0s"),
    (b"5", b"%Ld"),
    (b"6", b"%hhd"),
    (b"7 8", b"%Nd %Fd"),
    (b"x5", b"x%d"),
    (b"\x82\x41\x39", b"\x82\x41%d"),
    (b"\x82\x42", b"\x82\x41"),
    (b"5", b"%*n%d"),
    (b"  ", b"%d"),
    (b"1.5 2", b"%*f%d"),
    (b"1,5", b"%f"),
    (b"x", b"%y"),
    (b"y", b"%y"),
    (b"-", b"%d"),
    (b"+", b"%3f"),
    (b"1e+5", b"%3f"),
    (b"1e-", b"%f"),
    (b"0x1g", b"%i"),
    (b"-12", b"%2u"),
    (b"-5", b"%1d"),
    (b"1A2B", b"%p"),
    (b"\x82\x41 z", b"%[\x82-\x90A]"),
    (b"12 34", b"%hn%d%ln"),
    (b"9", b"%lln%d"),
    (b"  \t", b" "),
    (b"ab", b"a b"),
    (b"\xff1", b"%d"),
    (b"1e5", b"%5lf%n"),
    (b"07", b"%x"),
    (b"07", b"%1i"),
    (b"017", b"%I64o"),
    (b"ab 5", b"%*s %d"),
    (b"xy 5", b"%*c%*[y] %d"),
    (b"abd", b"%l[a-c]"),
    (b"1e+5", b"%2f"),
];

/// The [`SCANS`] rows with lead bytes in the text or the format.
const MB_ROWS: &[u32] = &[52, 62, 63, 78];

/// [`SCANS`] row `index` written to [`TEXT`] and [`FORMAT`], the four argument slots filled with
/// 0x55 and listed at [`LIST`].
fn scan_case(e: &Engine, index: u32) -> [u32; 4] {
    let (text, format) = SCANS[index as usize];
    cstr(e, TEXT, text);
    cstr(e, FORMAT, format);
    e.mem.write(OUTS, &[0x55; 0x80]);
    let slots = [OUTS, OUTS + 0x20, OUTS + 0x40, OUTS + 0x60];
    for (i, slot) in (0u32..).zip(slots) {
        e.mem.set_u32(LIST + 4 * i, slot);
    }
    slots
}

/// Every row in the environments, then the rows with lead bytes with the thread's locale the
/// multibyte one, which `isleadbyte` reads for the format's literals.
#[test]
fn scanf_sscanf() {
    for inputs in [
        [Input::Of(&IDX[..SCANS.len()]), Input::Of(ENVS)],
        [
            Input::Of(MB_ROWS),
            Input::Of(&[THREAD_MB, LOCALE_CHANGED | THREAD_MB]),
        ],
    ] {
        Diff::new((0x00ec_a4a6, scanf::sscanf_entry as AbiFn))
            .common()
            .max_cases(400)
            .inputs(&inputs)
            .setup(scan(|e, case| {
                let slots = scan_case(e, case.word(0));
                let mut words = vec![TEXT, FORMAT];
                words.extend(slots);
                words
            }))
            .run()
            .assert_same();
    }
}

#[test]
fn scanf_input_l() {
    Diff::new(entry!(0x00ed_a11e, scanf::input_l(u32, u32, u32, u32) -> i32))
        .by_address()
        .max_cases(400)
        .inputs(&[
            Input::Of(&IDX[..SCANS.len()]),
            Input::Of(&[0, 2, 8, 9, 10, 0xffff]),
            Input::Of(&[0, LOCALE_MB, LOCALE]),
            Input::Of(&[FORMAT, 0]),
            Input::Of(&[0, OWN_LOCALE, THREAD_MB, READ_ERROR]),
        ])
        .setup(scan(|e, case| {
            read_stand_in(e);
            scan_case(e, case.word(0));
            let stream = match case.word(1) {
                0xffff => 0,
                kind => stream(e, kind),
            };
            vec![stream, case.word(3), case.word(2), LIST]
        }))
        .run()
        .assert_same();
}

/// A float of 400 and of 1000 digits: the 0x15e-byte stack buffer goes to the heap
/// (`__calloc_crt`), then grows (`__recalloc_crt`), and is freed; or an allocation fails.
#[test]
fn scanf_input_l_long_float() {
    Diff::new(entry!(0x00ed_a11e, scanf::input_l(u32, u32, u32, u32) -> i32))
        .common()
        .max_calls(40_000)
        .inputs(&[
            Input::Of(&[400, 1000]),
            Input::Of(&[0, CALLOC_FAILS, RECALLOC_FAILS]),
        ])
        .setup(scan(|e, case| {
            e.map(LONG, 0x1000);
            let mut text = vec![b'0'; case.word(0) as usize];
            text.extend_from_slice(b"1 5");
            cstr(e, LONG, &text);
            cstr(e, FORMAT, b"%lf %d");
            e.mem.set_u32(LIST, OUTS);
            e.mem.set_u32(LIST + 4, OUTS + 0x20);
            let at = stream(e, 0);
            e.mem.set_u32(at, LONG);
            e.mem.set_u32(at + 4, text.len() as u32);
            e.mem.set_u32(at + 8, LONG);
            vec![at, FORMAT, 0, LIST]
        }))
        .run()
        .assert_same();
}

#[test]
fn scanf_vscan_fn() {
    Diff::new(entry!(0x00ec_a43c, scanf::vscan_fn(u32, u32, u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[TEXT, 0]),
            Input::Of(&[FORMAT, 0]),
            Input::Of(&[0, LOCALE]),
            Input::Of(&[0]),
        ])
        // `strlen` reads a null string before the test of it.
        .expect_stops(|case| case.word(0) == 0)
        .setup(scan(|e, case| {
            cstr(e, TEXT, b"some text");
            cstr(e, FORMAT, b"%s");
            e.register(INPUT_STAND_IN, |e, a| {
                for i in 0..4 {
                    let word = e.mem.u32(a[0] + 4 * i);
                    log(e, 0x5ca9, word);
                }
                for w in &a[1..4] {
                    log(e, 0x5ca9, *w);
                }
                ret(7)
            });
            vec![
                case.word(0),
                INPUT_STAND_IN,
                case.word(1),
                case.word(2),
                LIST,
            ]
        }))
        .run()
        .assert_same();
}

/// The characters the classes are asked about: letters, digits, white space, punctuation, a lead
/// byte of the multibyte locale, the top byte and -1.
const CHARS: &[u32] = &[
    0x41,
    0x7a,
    0x35,
    0x20,
    0x09,
    0x2d,
    0x66,
    0x82,
    0xff,
    0xffff_ffff,
    0x5f,
    0x47,
];

/// The classes' cases.
trait Classes {
    /// A class's `_l` form over [`CHARS`], no locale and the two, and the thread's locale owned or
    /// not, or the multibyte one.
    fn class_l(self) -> Diff;
    /// A class's plain form over [`CHARS`] up to 0xff, with the locale changed or not.
    fn class(self) -> Diff;
}

impl Classes for Diff {
    fn class_l(self) -> Diff {
        self.common()
            .inputs(&[
                Input::Of(CHARS),
                Input::Of(&[0, LOCALE, LOCALE_MB]),
                Input::Of(&[0, OWN_LOCALE, THREAD_MB]),
            ])
            .setup(scan(|_, case| vec![case.word(0), case.word(1)]))
    }

    fn class(self) -> Diff {
        self.common()
            .inputs(&[
                Input::Of(&CHARS[..9]),
                Input::Of(&[0, LOCALE_CHANGED, LOCALE_CHANGED | THREAD_MB]),
            ])
            .setup(scan(|_, case| vec![case.word(0)]))
    }
}

#[test]
fn scanf_classes() {
    Diff::new(entry!(0x00ec_868b, scanf::isalpha_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8711, scanf::isupper_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8790, scanf::islower_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_880f, scanf::isdigit_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_888e, scanf::isxdigit_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8914, scanf::isspace_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8993, scanf::isalnum_l(u32, u32) -> u32))
        .class_l()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8860, scanf::isdigit(u32) -> u32))
        .class()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_88e4, scanf::isxdigit(u32) -> u32))
        .class()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8965, scanf::isspace(u32) -> u32))
        .class()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_41d4, scanf::isleadbyte(u32) -> u32))
        .class()
        .run()
        .assert_same();
}

#[test]
fn scanf_hextodec() {
    Diff::new(entry!(0x00ed_a0ab, scanf::hextodec(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x30, 0x39, 0x61, 0x46, 0x67, 0x80, 0x1_0035, 0xffff_ffff]),
            Input::Of(&[0, LOCALE_CHANGED]),
        ])
        .setup(scan(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// `_mbtowc_l`: out or none; no text, an empty one, a byte, a lead byte with its second, a lead
/// byte alone, a byte the conversion refuses, a lead byte it refuses with its second and alone;
/// sizes 0, 1, 2; the C locale, the multibyte one, none.
#[test]
fn scanf_mbtowc_l() {
    Diff::new(entry!(0x00ee_3928, scanf::mbtowc_l(u32, u32, u32, u32) -> i32))
        .common()
        .max_cases(300)
        .inputs(&[
            Input::Of(&[OUTS, 0]),
            Input::Of(&[
                TEXT,
                0,
                TEXT + 0x10,
                TEXT + 0x20,
                TEXT + 0x30,
                TEXT + 0x40,
                TEXT + 0x50,
                TEXT + 0x60,
            ]),
            Input::Of(&[2, 0, 1, 3]),
            Input::Of(&[LOCALE_MB, LOCALE, 0]),
            Input::Of(&[0, OWN_LOCALE, THREAD_MB]),
        ])
        .setup(scan(|e, case| {
            cstr(e, TEXT, b"A");
            cstr(e, TEXT + 0x10, b"");
            cstr(e, TEXT + 0x20, b"\x82\x41");
            cstr(e, TEXT + 0x30, b"\x82");
            cstr(e, TEXT + 0x40, b"\xfe");
            cstr(e, TEXT + 0x50, b"\x9f\x41");
            cstr(e, TEXT + 0x60, b"\x9f");
            e.mem.set_u32(OUTS, 0x5555_5555);
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        }))
        .run()
        .assert_same();
}

#[test]
fn scanf_inc_and_un_inc() {
    Diff::new(entry!(0x00ed_a0cb, scanf::inc(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 2, 5, 8]),
            Input::Of(&[0, READ_NOTHING, MALLOC_FAILS]),
        ])
        .setup(scan(|e, case| {
            read_stand_in(e);
            cstr(e, TEXT, b"xyz");
            vec![stream(e, case.word(0))]
        }))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_a0e1, scanf::un_inc(u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0x62, 0xffff_ffff, 0x78]),
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
        ])
        .setup(scan(|e, case| {
            cstr(e, TEXT, b"xyz");
            let at = stream(e, case.word(1));
            e.mem.set_u32(at, TEXT + 1);
            e.mem.set_u32(at + 4, 2);
            vec![case.word(0), at]
        }))
        .run()
        .assert_same();
}

#[test]
fn scanf_whiteout() {
    Diff::new(entry!(0x00ed_a0f4, scanf::whiteout(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, LOCALE_CHANGED])])
        .setup(scan(|e, case| {
            let text: &[u8] = match case.word(0) {
                0 => b"  \t x",
                1 => b"",
                2 => b"   ",
                _ => b"y ",
            };
            cstr(e, TEXT, text);
            e.mem.set_u32(OUTS, 7);
            vec![OUTS, stream(e, 0)]
        }))
        .run()
        .assert_same();
}

/// `__check_float_string`: a buffer not full, the stack buffer full (to the heap, or the
/// allocation failing), a heap buffer full (grown, or failing).
#[test]
fn scanf_check_float_string() {
    Diff::new(entry!(
        0x00ed_a054,
        scanf::check_float_string(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[4, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, CALLOC_FAILS, RECALLOC_FAILS]),
    ])
    .setup(scan(|e, case| {
        let initial = OUTS + 0x10;
        e.mem.write(initial, b"1.25");
        e.mem.write(OUTS + 0x40, b"6.5e");
        e.mem.set_u32(OUTS, 4);
        let buffer = if case.word(1) == 0 {
            initial
        } else {
            OUTS + 0x40
        };
        e.mem.set_u32(OUTS + 4, buffer);
        e.mem.set_u32(OUTS + 8, 0);
        vec![OUTS, OUTS + 4, case.word(0), initial, OUTS + 8]
    }))
    .run()
    .assert_same();
}

#[test]
fn scanf_filbuf() {
    Diff::new(entry!(0x00ed_c81f, scanf::filbuf(Ptr) -> i32))
        .by_address()
        .max_cases(200)
        .inputs(&[
            Input::Of(&[2, 0, 0xffff, 3, 4, 5, 6, 7, 8, 9, 11]),
            Input::Of(&[0, READ_NOTHING, READ_ERROR, MALLOC_FAILS]),
        ])
        .setup(scan(|e, case| {
            read_stand_in(e);
            cstr(e, TEXT, b"read me");
            let at = match case.word(0) {
                0xffff => 0,
                kind => stream(e, kind),
            };
            vec![at]
        }))
        .run()
        .assert_same();
}

/// `_ungetc_nolock`: a character, `EOF` and one that differs from the string's; string streams
/// after their first byte, at their start with nothing left, and at their start with bytes left;
/// file streams of each kind and handle; no buffer.
#[test]
fn scanf_ungetc_nolock() {
    Diff::new(entry!(0x00ec_d4ce, scanf::ungetc_nolock(u32, Ptr) -> i32))
        .common()
        .max_cases(300)
        .inputs(&[
            Input::Of(&[0x61, 0xffff_ffff, 0x171, 0x62]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, MALLOC_FAILS]),
        ])
        .setup(scan(|e, case| {
            cstr(e, TEXT, b"abc");
            let at = stream(e, case.word(1));
            let base = e.mem.u32(at + 8);
            match case.word(2) {
                0 => {
                    e.mem.set_u32(at, base.wrapping_add(1));
                    e.mem.set_u32(at + 4, 2);
                }
                1 => {
                    e.mem.set_u32(at, base);
                    e.mem.set_u32(at + 4, 0);
                }
                _ => {
                    e.mem.set_u32(at, base);
                    e.mem.set_u32(at + 4, 3);
                }
            }
            vec![case.word(0), at]
        }))
        .run()
        .assert_same();
}

#[test]
fn scanf_cfltcvt_table() {
    Diff::new(entry!(0x00ec_5eed, scanf::cfltcvt_init()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(scan(|e, _| {
            for i in 0..10 {
                e.mem.set_u32(0x011c_1cd4 + 4 * i, 0x1000 + i);
            }
            vec![]
        }))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_248e, scanf::initp_misc_cfltcvt_tab()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(scan(|e, _| {
            for i in 0..10 {
                e.mem.set_u32(0x011c_1cd4 + 4 * i, 0x00ed_1000 + 0x111 * i);
            }
            vec![]
        }))
        .run()
        .assert_same();
}

/// The texts the conversions read.
const NUMBERS: &[&[u8]] = &[
    b"1",
    b" \t+1.000x",
    b"1e+",
    b"  -x",
    b"1+2",
    b"1e6000",
    b"-1e-6000",
    b"0",
    b"000.000",
    b".5",
    b"5.",
    b"0.0001234e2",
    b"123456789012345678901234567890",
    b"99999999999999999999999999",
    b"1.5d3",
    b"2D-2",
    b"+",
    b"-.",
    b"1e0005",
    b"1e-0",
    b"3.14159e+00x",
    b"0x10",
    b".",
    b"1,5",
    b"e5",
    b"1E99999",
    b"0.1",
    b"3.4028235e38",
    b"1.17549435e-38",
    b"1e-40",
    b"1e-46",
    b"16777219",
    b"16777217",
    b"1e308",
    b"1e309",
    b"2.2250738585072014e-308",
    b"4.9e-324",
    b"2e-324",
    b"0.000000000000000000000000000000001",
    b"-7e-5",
    b"\n\r12",
    b"0e5",
    b"1-2",
];

#[test]
fn scanf_strgtold12_l() {
    Diff::new(entry!(
        0x00ed_b182,
        scanf::strgtold12_l(u32, u32, u32, u32, i32, i32, u32, u32) -> u32
    ))
    .common()
    .max_cases(400)
    .inputs(&[
        Input::Of(&IDX[..NUMBERS.len()]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[LOCALE, LOCALE_MB, 0]),
        Input::Of(&[0]),
    ])
    .setup(scan(|e, case| {
        cstr(e, TEXT, NUMBERS[case.word(0) as usize]);
        e.mem.write(OUTS, &[0x55; 0x10]);
        vec![
            OUTS,
            OUTS + 0x10,
            TEXT,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            case.word(5),
        ]
    }))
    .run()
    .assert_same();
}

/// `_atodbl_l`, `_atoflt_l` and `_fassign_l` over [`NUMBERS`], with no locale and the two.
#[test]
fn scanf_text_to_float() {
    let inputs = [
        Input::Of(&IDX[..NUMBERS.len()]),
        Input::Of(&[0, LOCALE, LOCALE_MB]),
        Input::Of(&[0, OWN_LOCALE]),
    ];
    let setup = |e: &mut Engine, case: &Case| {
        cstr(e, TEXT, NUMBERS[case.word(0) as usize]);
        e.mem.write(OUTS, &[0x55; 0x10]);
        vec![OUTS, TEXT, case.word(1)]
    };
    Diff::new(entry!(0x00ee_177b, scanf::atodbl_l(u32, u32, u32) -> u32))
        .common()
        .inputs(&inputs)
        .setup(scan(setup))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_1823, scanf::atoflt_l(u32, u32, u32) -> u32))
        .common()
        .inputs(&inputs)
        .setup(scan(setup))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_1aa7, scanf::fassign_l(u32, u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 0x8000_0000]),
            Input::Of(&IDX[..NUMBERS.len()]),
            Input::Of(&[0, LOCALE_MB]),
            Input::Of(&[0]),
        ])
        .setup(scan(|e, case| {
            cstr(e, TEXT, NUMBERS[case.word(1) as usize]);
            e.mem.write(OUTS, &[0x55; 0x10]);
            vec![case.word(0), OUTS, TEXT, case.word(2)]
        }))
        .run()
        .assert_same();
}

/// `__mtold12`'s digit strings: (digits, count).
const DIGITS: &[(&[u8], u32)] = &[
    (&[1, 2, 3], 3),
    (&[9; 25], 25),
    (&[0, 0, 7], 3),
    (&[5], 1),
    (
        &[
            1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        21,
    ),
    (&[10], 1),
    (&[9; 30], 30),
    (&[0x80, 1], 2),
    (&[4, 2, 9, 4, 9, 6, 7, 2, 9, 5], 10),
    (
        &[1, 8, 4, 4, 6, 7, 4, 4, 0, 7, 3, 7, 0, 9, 5, 5, 1, 6, 1, 5],
        20,
    ),
];

#[test]
fn scanf_mtold12() {
    Diff::new(entry!(0x00ee_44e1, scanf::mtold12(u32, u32, u32)))
        .common()
        .inputs(&[Input::Of(&IDX[..DIGITS.len()]), Input::Of(&[0])])
        .setup(scan(|e, case| {
            let (digits, count) = DIGITS[case.word(0) as usize];
            e.mem.write(OUTS, digits);
            e.mem.write(OUTS + 0x80, &[0x55; 0x10]);
            vec![OUTS, count, OUTS + 0x80]
        }))
        .run()
        .assert_same();
}

/// The `_LDBL12`s the conversions to `double` and `float` round: 1.0, a mantissa with a zero
/// exponent, just below 2.0 (the rounding carries out), the largest exponent below infinity,
/// infinity, one far below the denormals, a `double` and a `float` denormal, exact halves of the
/// `float` precision (not rounded) and just above them (rounded), negative, zero, a `double` exact
/// half and just above it.
const LDBL12S: &[[u8; 12]] = &[
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x3f],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80],
    [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x3f,
    ],
    [0, 0, 0x34, 0x12, 0, 0, 0, 0, 0, 0xc0, 0xfe, 0x7f],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x7f],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x00, 0x3f],
    [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xf9, 0x3b,
    ],
    [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0x7d, 0x3f,
    ],
    [0, 0, 0, 0, 0, 0, 0x80, 0, 0, 0x80, 0x05, 0x40],
    [0, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0x80, 0x05, 0x40],
    [0, 0, 0, 0, 0, 0, 0x80, 0x01, 0, 0x80, 0x05, 0xc0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0x04, 0, 0, 0, 0, 0, 0x80, 0x05, 0x40],
    [0, 0, 0x01, 0x04, 0, 0, 0, 0, 0, 0x80, 0x05, 0x40],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x81, 0x3f],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x7e, 0x3f],
];

#[test]
fn scanf_ld12_conversions() {
    let setup = |e: &mut Engine, case: &Case| {
        e.mem.write(OUTS, &LDBL12S[case.word(0) as usize]);
        e.mem.write(OUTS + 0x20, &[0x55; 8]);
        vec![OUTS, OUTS + 0x20]
    };
    Diff::new(entry!(0x00ee_3a59, scanf::ld12tod(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&IDX[..LDBL12S.len()]), Input::Of(&[0])])
        .setup(scan(setup))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_3f9d, scanf::ld12tof(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&IDX[..LDBL12S.len()]), Input::Of(&[0])])
        .setup(scan(setup))
        .run()
        .assert_same();
}

/// Texts read as `float`s (`%f`) and `double`s (`%lf`), and the bits each gives.
const FLOATS: &[(&[u8], &[u8], u64)] = &[
    (b"0.1", b"%f", 0x3dcc_cccd),
    (b"  -2.25", b"%f", 0xc010_0000),
    (b"16777219", b"%f", 0x4b80_0001),
    (b"1e-40", b"%f", 0x0001_16c2),
    (b"0.1", b"%lf", 0x3fb9_9999_9999_999a),
];

/// The conversions the game's text reaches, bit for bit against values worked out by hand: the
/// native `sscanf` (and the translation, which the other tests compare it with) reads `float`s and
/// `double`s as the exe does, an exact half rounded down.
#[test]
fn scanf_reads_floats_bit_exact() {
    for (text, format, bits) in FLOATS {
        let mut e = Engine::new();
        scan_world(&mut e, 0);
        cstr(&e, TEXT, text);
        cstr(&e, FORMAT, format);
        e.mem.write(OUTS, &[0; 8]);
        let n = scanf::sscanf_entry(&mut e, &[TEXT, FORMAT, OUTS]).eax;
        assert_eq!(n, 1, "{}", String::from_utf8_lossy(text));
        let mask = if format.len() == 2 {
            0xffff_ffff
        } else {
            u64::MAX
        };
        assert_eq!(e.mem.u64(OUTS) & mask, *bits);
    }
}
