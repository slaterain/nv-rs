//! The differential test of the `printf` cores (`engine_typed::crt::output`: `_output_l`, the
//! secure `_output_s_l`, `write_char`, `write_multi_char`, `write_string`) against their translations, under both control
//! words (the C runtime family's row is `Threads::Both`).
//!
//! The format state machine reads `__lookuptable` as LIBCMT defines it (a second, altered table
//! reaches the states the real one never gives); the secure core reads `__lookuptable_s`, the same
//! classes with a ninth state, the invalid one, that some transitions lead to. Streams are `FILE`s of every kind the writers tell
//! apart: string streams with room, full or with no buffer, file streams that `_flsbuf` stores
//! into or refuses, and streams `_output_l` refuses by their handle's `ioinfo` entry.
//!
//! What stands in: the thread block that holds `errno` and `_ownlocale`, as `__getptd_noexit` finds
//! it (the FLS getter `___set_flsgetvalue` answers, `GetLastError` and `SetLastError` over one
//! last-error word), `WideCharToMultiByte` (under `wctomb_s` and `_wctomb_s_l`, which run as they
//! are), `_malloc_crt`, `free`, the invalid-parameter handler and the three floating-point helpers,
//! each answering from its words. `_fileno`, `_flsbuf`, `_isleadbyte_l`, `wctomb_s`,
//! `_wctomb_s_l` and `_get_printf_count_output` are not stood in; nor are `_LocaleUpdate` and
//! `__decode_pointer`, main's natives, which find the thread's locale already the global one and no
//! `DecodePointer` in its block.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, output};

/// The page of formats, argument lists, strings, counters and streams.
const DATA: u32 = 0x0500_0000;
const FORMAT: u32 = DATA;
const LIST: u32 = DATA + 0x200;
const STRINGS: u32 = DATA + 0x400;
const S_HI: u32 = STRINGS;
const W_HI: u32 = STRINGS + 0x20;
const W_TWO: u32 = STRINGS + 0x40;
const W_BAD: u32 = STRINGS + 0x60;
const W_EMPTY: u32 = STRINGS + 0x80;
const Z_ANSI: u32 = STRINGS + 0xa0;
const Z_WIDE: u32 = STRINGS + 0xb0;
const Z_NOBUF: u32 = STRINGS + 0xc0;
const Z_NEG: u32 = STRINGS + 0xd0;
const NULL_TEXT: u32 = STRINGS + 0xe0;
const NULL_WIDE: u32 = STRINGS + 0xf0;
const LONG: u32 = STRINGS + 0x100;
const TARGETS: u32 = DATA + 0x600;
const COUNT: u32 = DATA + 0x700;
const STREAM: u32 = DATA + 0x800;
/// Nonzero: `_malloc_crt` fails.
const MALLOC_FAILS: u32 = DATA + 0x900;
/// The last error `GetLastError` answers and `SetLastError` and `WideCharToMultiByte` set.
const LAST_ERROR: u32 = DATA + 0x904;
/// The stream's buffer.
const OUT: u32 = 0x0501_0000;
/// The `ioinfo` block of handles 0 to 0x1f.
const IOINFO: u32 = 0x0502_0000;
/// The thread block `__getptd_noexit` answers, and the FLS getter that hands it out.
const PTD: u32 = 0x0503_0000;
const FLS_GETTER: u32 = 0x0e7f_0000;
/// Two locale infos (their ctype tables at +0x100), and a locale argument naming the second.
const LOCINFO: u32 = 0x0504_0000;
const LOCINFO_ODD: u32 = 0x0504_0400;
const LOCALE_ODD: u32 = 0x0504_0800;

/// The exe's places these functions read.
const LOOKUP_CLASSES: u32 = 0x010f_3080;
const LOOKUP_STATES: u32 = 0x010f_30a0;
const NULL_STRING: u32 = 0x011c_1de8;
const NULL_WIDE_STRING: u32 = 0x011c_1dec;
const CFLTCVT: u32 = 0x011c_1cec;
const CROPZEROS: u32 = 0x011c_1cf4;
const FORCDECPT: u32 = 0x011c_1cf8;
const SECURITY_COOKIE: u32 = 0x011c_16bc;
const BAD_IOINFO: u32 = 0x011c_26f0;
/// `__ptlocinfo`, the global locale info `_LocaleUpdate` compares the thread's with.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const INVALID_PARAMETER_HANDLER: u32 = 0x0126_fd9c;
const PRINTF_COUNT_OUTPUT: u32 = 0x0126_fda8;
const PIOINFO: u32 = 0x0127_0960;

/// The doubles' addresses: the handler and the three floating-point helpers (decoded as they are).
const HANDLER: u32 = 0x0e30_0000;
const CONVERT: u32 = 0x0e31_0000;
const FORCE_POINT: u32 = 0x0e32_0000;
const CROP: u32 = 0x0e33_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn wide(e: &Engine, at: u32, chars: &[u16]) {
    for (i, c) in (0u32..).zip(chars) {
        e.mem.set_u16(at + 2 * i, *c);
    }
    e.mem.set_u16(at + 2 * chars.len() as u32, 0);
}

/// `__lookuptable` as LIBCMT defines it: each character's class in the low nibble of the byte at
/// `010f3080 + character`, each (class, state)'s next state in the high nibble of the byte at
/// `010f30a0 + class * 8 + state`. `odd` alters it: `k` is a conversion, `j` class 11, a flag
/// after `%` gives state 15 (none), and a conversion after a conversion is one again.
fn lookup_table(e: &Engine, odd: bool) {
    let mut classes: Vec<(&[u8], u8)> = vec![
        (b" #+-", 6),
        (b"%", 1),
        (b"*", 3),
        (b".", 2),
        (b"0", 4),
        (b"123456789", 5),
        (b"FILNhlw", 7),
        (b"ACEGSXZacdefginopsux", 8),
    ];
    // Rows: classes 0 (other) to 8 (conversion); columns: states 0 (normal) to 7 (conversion).
    let mut next: [[u8; 8]; 9] = [
        [0, 0, 0, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0, 1],
        [0, 4, 4, 4, 0, 0, 0, 0],
        [0, 3, 3, 0, 5, 0, 0, 0],
        [0, 2, 2, 3, 5, 5, 0, 0],
        [0, 3, 3, 3, 5, 5, 0, 0],
        [0, 2, 2, 0, 0, 0, 0, 0],
        [0, 6, 6, 6, 6, 6, 6, 0],
        [0, 7, 7, 7, 7, 7, 7, 0],
    ];
    if odd {
        classes.push((b"k", 8));
        classes.push((b"j", 11));
        next[6][1] = 15;
        next[8][7] = 7;
    }
    for (characters, class) in classes {
        for c in characters {
            let at = LOOKUP_CLASSES + u32::from(*c);
            e.mem.set_u8(at, e.mem.u8(at) | class);
        }
    }
    for (class, row) in (0u32..).zip(next) {
        for (state, value) in (0u32..).zip(row) {
            let at = LOOKUP_STATES + class * 8 + state;
            e.mem.set_u8(at, e.mem.u8(at) | (value << 4));
        }
    }
}

/// `__lookuptable_s` (`010f3190` the classes, `010f31b0` the states, nine to a class): the classes
/// of [`lookup_table`], and its transitions with state 8 (invalid) for another character after a
/// `%`, a flag or width (states 1 to 5), a `*` after a precision's digits, and a size after a size;
/// `odd` adds the altered classes and lets a conversion follow a conversion.
fn lookup_table_s(e: &Engine, odd: bool) {
    const CLASSES: u32 = 0x010f_3190;
    const STATES: u32 = 0x010f_31b0;
    let mut classes: Vec<(&[u8], u8)> = vec![
        (b" #+-", 6),
        (b"%", 1),
        (b"*", 3),
        (b".", 2),
        (b"0", 4),
        (b"123456789", 5),
        (b"FILNhlw", 7),
        (b"ACEGSXZacdefginopsux", 8),
    ];
    let mut next: [[u8; 9]; 9] = [
        [0, 8, 8, 8, 8, 8, 0, 0, 8],
        [1, 0, 8, 8, 8, 8, 8, 1, 8],
        [0, 4, 4, 4, 8, 8, 8, 0, 8],
        [0, 3, 3, 8, 8, 8, 8, 0, 8],
        [0, 2, 2, 3, 5, 5, 8, 0, 8],
        [0, 3, 3, 3, 5, 5, 8, 0, 8],
        [0, 2, 2, 8, 8, 8, 8, 0, 8],
        [0, 6, 6, 6, 6, 6, 8, 0, 8],
        [0, 7, 7, 7, 7, 7, 7, 0, 8],
    ];
    if odd {
        classes.push((b"k", 8));
        classes.push((b"j", 11));
        next[8][7] = 7;
    }
    for (characters, class) in classes {
        for c in characters {
            let at = CLASSES + u32::from(*c);
            e.mem.set_u8(at, e.mem.u8(at) | class);
        }
    }
    for (class, row) in (0u32..).zip(next) {
        for (state, value) in (0u32..).zip(row) {
            let at = STATES + class * 9 + state;
            e.mem.set_u8(at, e.mem.u8(at) | (value << 4));
        }
    }
}

/// A locale info whose ctype table (+0xc8, at +0x100) marks `leads` as lead bytes (`_LEADBYTE`).
fn locale_info(e: &Engine, info: u32, leads: &[u8]) {
    let table = info + 0x100;
    e.mem.set_u32(info + 0xc8, table);
    for c in leads {
        e.mem.set_u16(table + 2 * u32::from(*c), 0x8000);
    }
}

/// The world of every test. `env`: bit 0 `%n` allowed, bit 1 `_malloc_crt` fails, bit 2 `errno`
/// is `EILSEQ` beforehand, bit 3 the thread already owns its locale; `odd` the altered table.
fn world(e: &mut Engine, env: u32, odd: bool) {
    for page in [
        0x010f_3000,
        0x011c_1000,
        0x011c_2000,
        0x0126_f000,
        0x0127_0000,
        DATA,
        OUT,
        IOINFO,
        PTD,
        LOCINFO,
    ] {
        e.map(page, 0x1000);
    }
    lookup_table(e, odd);
    let leads: Vec<u8> = (0x81..=0x9f).collect();
    locale_info(e, LOCINFO, &leads);
    let mut odd_leads = leads.clone();
    odd_leads.extend_from_slice(b"IA");
    locale_info(e, LOCINFO_ODD, &odd_leads);
    e.mem.set_u32(LOCALE_ODD, LOCINFO_ODD);
    e.mem.set_cstr(S_HI, b"hi there");
    wide(e, W_HI, &[0x57, 0x69, 0x64, 0x65]);
    wide(e, W_TWO, &[0x1234, 0x41, 0x7a]);
    wide(e, W_BAD, &[0x41, 0xfffe, 0x42]);
    wide(e, W_EMPTY, &[0x41, 0xfffd, 0x42]);
    // Counted strings: a 16-bit length, then the buffer at +4.
    e.mem.set_u16(Z_ANSI, 5);
    e.mem.set_u32(Z_ANSI + 4, S_HI);
    e.mem.set_u16(Z_WIDE, 8);
    e.mem.set_u32(Z_WIDE + 4, W_HI);
    e.mem.set_u16(Z_NOBUF, 3);
    e.mem.set_u16(Z_NEG, 0xfffd);
    e.mem.set_u32(Z_NEG + 4, W_HI);
    e.mem.set_cstr(NULL_TEXT, b"(null)");
    wide(e, NULL_WIDE, &[0x28, 0x6e, 0x75, 0x6c, 0x6c, 0x29]);
    e.mem.set_u32(NULL_STRING, NULL_TEXT);
    e.mem.set_u32(NULL_WIDE_STRING, NULL_WIDE);
    e.mem
        .set_cstr(LONG, b"a string longer than the small stream's room, 48");
    e.mem.set_u32(SECURITY_COOKIE, 0x1234_5670);
    if env & 1 != 0 {
        e.mem.set_u32(PRINTF_COUNT_OUTPUT, 0x1234_5671);
    }
    e.mem.set_u32(MALLOC_FAILS, env >> 1 & 1);
    if env & 4 != 0 {
        e.mem.set_u32(PTD + 8, 0x2a);
    }
    if env & 8 != 0 {
        e.mem.set_u32(PTD + 0x70, 2);
    }
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(INVALID_PARAMETER_HANDLER, HANDLER);
    e.mem.set_u32(CFLTCVT, CONVERT);
    e.mem.set_u32(FORCDECPT, FORCE_POINT);
    e.mem.set_u32(CROPZEROS, CROP);
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, |_, _| ret(PTD));
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00fd_f1dc, |e, a| {
        e.mem.set_u32(LAST_ERROR, a[0]);
        ret(0)
    });
    e.register(HANDLER, |_, _| Ret::default());
    // `_LocaleUpdate` and `__decode_pointer` run as they are: the thread's locale info is the
    // global one and its multibyte info is null like the global one, so neither is brought up to
    // date; the thread block's `DecodePointer` (+0x1fc) is null, so pointers decode to themselves.
    e.mem.set_u32(PTD + 0x6c, LOCINFO);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, LOCINFO);
    // `WideCharToMultiByte` under the CRT's `_wctomb_s_l` (the thread's locale info has a
    // `LC_CTYPE` handle): 0xfffe fails (last error 0: `EILSEQ`), 0xfffd takes the default
    // character (`EILSEQ`), a character below 0x100 is its byte, any other two bytes; what does not
    // fit fails with `ERROR_INSUFFICIENT_BUFFER` (`ERANGE`).
    e.mem.set_u32(LOCINFO + 4, 1252);
    e.mem.set_u32(LOCINFO + 0x14, 0x409);
    e.register(0x00fd_f170, |e, a| {
        let (wide, target, size, used) = (a[2], a[4], a[5], a[7]);
        let c = e.mem.u16(wide);
        let bytes: Vec<u8> = match c {
            0xfffe => {
                e.mem.set_u32(LAST_ERROR, 0);
                return ret(0);
            }
            0xfffd => {
                e.mem.set_u32(used, 1);
                vec![b'?']
            }
            0..=0xff => vec![c as u8],
            _ => vec![(c >> 8) as u8, c as u8],
        };
        if bytes.len() as u32 > size {
            e.mem.set_u32(LAST_ERROR, 0x7a);
            return ret(0);
        }
        e.mem.write(target, &bytes);
        ret(bytes.len() as u32)
    });
    e.register(0x00ed_0cdf, |e, a| {
        if e.mem.u32(MALLOC_FAILS) != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0]))
        }
    });
    e.register(0x00ec_d291, |_, _| Ret::default());
    // `_cfltcvt`: the sign, "1", the precision's digits (as many as fit), and an exponent for `e`
    // (capital with the flag), a binary one for `a`, trailing zeros for `g`.
    e.register(CONVERT, |e, a| {
        let negative = e.mem.u32(a[0] + 4) >> 31 != 0;
        let mut text = Vec::new();
        if negative {
            text.push(b'-');
        }
        text.push(b'1');
        let digits = a[4].min(a[2] - 0x10);
        if digits > 0 {
            text.push(b'.');
            for i in 0..digits {
                text.push(if i % 3 == 2 { b'0' } else { b'5' });
            }
        }
        match a[3] as u8 {
            b'e' if a[5] != 0 => text.extend_from_slice(b"E+005"),
            b'e' => text.extend_from_slice(b"e+005"),
            b'a' => text.extend_from_slice(b"p+3"),
            b'g' => text.extend_from_slice(b"000"),
            _ => {}
        }
        e.mem.set_cstr(a[1], &text);
        Ret::default()
    });
    // `_forcdecpt`: a point added when there is none.
    e.register(FORCE_POINT, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        if !text.contains(&b'.') {
            text.push(b'.');
        }
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    // `_cropzeros`: a point's trailing zeros dropped.
    e.register(CROP, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        if text.contains(&b'.') {
            while text.last() == Some(&b'0') {
                text.pop();
            }
        }
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
}

/// The stream kinds (a `FILE` at [`STREAM`] writing into [`OUT`]; the answer is its address):
const STRING_ROOMY: u32 = 0;
const COUNT_ONLY: u32 = 1;
const STRING_SMALL: u32 = 2;
const FILE_STORES: u32 = 3;
const FILE_TEXT_MODE: u32 = 4;
const FILE_UNICODE: u32 = 5;
const FILE_BAD_HANDLE: u32 = 6;
const FILE_BAD_HANDLE_2: u32 = 7;
const FILE_REFUSES: u32 = 8;
const NO_STREAM: u32 = 9;
const STRING_FULL: u32 = 10;
const PLAIN_NO_BASE: u32 = 11;
const FILE_BAD_HANDLE_UNICODE: u32 = 12;
const STRING_LAST: u32 = 13;

fn stream(e: &Engine, kind: u32) -> u32 {
    // (_ptr, _cnt, _base, _flag, _file, ioinfo +0x24)
    let (ptr, cnt, base, flag, handle, modes) = match kind {
        STRING_ROOMY => (OUT, 0x1000, OUT, 0x42, 0, 0),
        COUNT_ONLY => (OUT, 0, 0, 0x42, 0, 0),
        STRING_SMALL => (OUT, 6, OUT, 0x42, 0, 0),
        FILE_STORES => (OUT, 0, OUT, 0x0a, 3, 0),
        FILE_TEXT_MODE => (OUT, 0, OUT, 0x0a, 3, 0x01),
        FILE_UNICODE => (OUT, 0, OUT, 0x0a, 3, 0x80),
        FILE_BAD_HANDLE => (OUT, 0, OUT, 0x0a, u32::MAX, 0),
        FILE_BAD_HANDLE_2 => (OUT, 0, OUT, 0x0a, 0xffff_fffe, 0),
        FILE_REFUSES => (OUT, 0, OUT, 0x81, 3, 0),
        NO_STREAM => return 0,
        STRING_FULL => (OUT, 0, OUT, 0x42, 0, 0),
        PLAIN_NO_BASE => (OUT, 4, 0, 0x02, 3, 0),
        FILE_BAD_HANDLE_UNICODE => (OUT, 0, OUT, 0x0a, 0xffff_fffe, 0x80),
        STRING_LAST => (OUT, 1, OUT, 0x42, 0, 0),
        _ => unreachable!(),
    };
    e.mem.set_u32(STREAM, ptr);
    e.mem.set_u32(STREAM + 4, cnt);
    e.mem.set_u32(STREAM + 8, base);
    e.mem.set_u32(STREAM + 0xc, flag);
    e.mem.set_u32(STREAM + 0x10, handle);
    e.mem.set_u32(STREAM + 0x18, 0x1000);
    let entry = if handle >= 0xffff_fffe {
        BAD_IOINFO
    } else {
        IOINFO + 3 * 0x40
    };
    e.mem.set_u8(entry + 0x24, modes);
    STREAM
}

/// A double's words: 1.5 and -2.25.
const PLUS: [u32; 2] = [0, 0x3ff8_0000];
const MINUS: [u32; 2] = [0, 0xc002_0000];

/// The formats and their argument words.
fn formats() -> Vec<(&'static [u8], Vec<u32>)> {
    let m = |v: i32| v as u32;
    let mut floats = Vec::new();
    for i in 0..17 {
        floats.extend_from_slice(if i % 2 == 0 { &PLUS } else { &MINUS });
    }
    vec![
        (b"", vec![]),
        (b"plain text, no conversions", vec![]),
        (b"100%% sure%%", vec![]),
        (b"[%d|%i|%u|%d|%i]", vec![42, m(-7), m(-7), 0, m(i32::MIN)]),
        (
            b"[%+d|% d|%+ d|%-6d|%06d|%-06d|% 05i|%+u]",
            vec![5, 5, m(-5), 12, m(-12), 34, 7, 9],
        ),
        (
            b"[%x|%X|%#x|%#X|%#x|%o|%#o|%#o|%#.0o|%.0x|%.0d|%#5x]",
            vec![0xbeef, 0xbeef, 0x1f, 0xabc, 0, 8, 8, 0, 0, 0, 0, 0x3c],
        ),
        (b"[%p|%#p|%10p|%-10p|]", vec![0x1234, 0xdead_beef, 1, 2]),
        (
            b"[%5.3d|%.10d|%*d|%-*d|%*d|%.*d|%.*d|%.d|%012.4d]",
            vec![7, m(-42), 6, 9, 4, 9, m(-4), 9, 3, 1, m(-1), 5, 0, 77],
        ),
        (b"[%.600d|%.0600x]", vec![1, 0xf]),
        (
            b"[%hd|%hu|%hx|%ld|%lu|%lld|%llx|%I64d|%I64u|%I32d|%Ix|%Iu|%I64o]",
            vec![
                0xffff_8001,
                0x1_fffe,
                0xabcd_1234,
                m(-3),
                7,
                m(-5),
                u32::MAX,
                0x89ab_cdef,
                0x0123_4567,
                0,
                0x8000_0000,
                u32::MAX,
                u32::MAX,
                m(-9),
                0xff,
                3,
                0xffff_ffff,
                0x7,
            ],
        ),
        (
            b"[%I64I32d|%Iz|%I6x|%I3d|%Id|%llu|%hhd|%lhd|%wd|%I]",
            vec![5, 6, 1, 0, 0xffff, 0x1_0002, 8],
        ),
        (
            b"[%c|%3c|%-3c|%hc|%lc|%wc|%C|%hC|%lC|%C|%C|%-4C|]",
            vec![
                0x61, 0x162, 0x63, 0x64, 0x41, 0x1234, 0x42, 0x65, 0x43, 0xfffe, 0x44, 0x45,
            ],
        ),
        (
            b"[%s|%10s|%-10s|%.3s|%.0s|%s|%hs|%S|%ls|%ws|%.2S|%S|%10S|%-8S|%.*s]",
            vec![
                S_HI,
                S_HI,
                S_HI,
                S_HI,
                S_HI,
                0,
                S_HI,
                W_HI,
                W_HI,
                W_HI,
                W_HI,
                0,
                W_TWO,
                W_HI,
                0xffff_fff0,
                S_HI,
            ],
        ),
        (b"[%S] after", vec![W_BAD]),
        (b"[%S] after", vec![W_EMPTY]),
        (
            b"[%Z|%wZ|%Z|%Z|%5Z|%wZ|%Z|%-9wZ|]",
            vec![Z_ANSI, Z_WIDE, 0, Z_NOBUF, Z_ANSI, Z_NEG, Z_NEG, Z_WIDE],
        ),
        (
            b"ab%ncd%hn|%ln|end",
            vec![TARGETS, TARGETS + 8, TARGETS + 16],
        ),
        (
            b"[%f|%e|%E|%g|%G|%a|%A|%.2f|%#.0f|%.0e|%.0g|%#g|%+f|% e|%-12f|%012f|%12.3e]",
            floats,
        ),
        (
            b"[%.200f|%.600e|%.163f|%.164g|%#.300G]",
            [PLUS, MINUS, PLUS, MINUS, PLUS].concat(),
        ),
        (b"a\x81Bc\x82\x83d\xe0\xff~\t", vec![]),
        (b"xy\x81", vec![]),
        (b"ok%", vec![]),
        (b"[%-+ #0|%5|%.5|%l]", vec![]),
        (b"[%k|%q|%5k|%d%%%s]", vec![3, S_HI]),
        (b"[%Iq|%IA|xAB|%I", vec![]),
        (
            b"[%dd|%-d|%jd|%k|%Cx|%xd]",
            vec![1, 2, 0xfffe, 0x1f, 0xab, 0x10],
        ),
        (b"%-60s|%-8S|", vec![LONG, W_HI]),
    ]
}

/// The format `index` and its arguments written; the call's words.
fn call_words(e: &Engine, index: u32, kind: u32, locale: u32) -> Vec<u32> {
    let all = formats();
    let (format, list) = &all[index as usize];
    e.mem.set_cstr(FORMAT, format);
    for (i, word) in (0u32..).zip(list) {
        e.mem.set_u32(LIST + 4 * i, *word);
    }
    vec![stream(e, kind), FORMAT, locale, LIST]
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT).max_calls(20_000)
    }
}

/// The formats' indices, all of them.
const ALL_FORMATS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26,
];

/// Every format into a roomy string stream, in the thread's locale and in one with more lead
/// bytes (`I` and `A`).
#[test]
fn output_l_formats() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[Input::Of(ALL_FORMATS), Input::Of(&[0, LOCALE_ODD])])
        .max_cases(ALL_FORMATS.len() * 2)
        .setup(|e, case: &Case| {
            world(e, 1, false);
            call_words(e, case.word(0), STRING_ROOMY, case.word(1))
        })
        .run()
        .assert_same();
}

/// `%n` refused and allowed, `_malloc_crt` failing, `errno` at `EILSEQ`, and the locale owned by
/// the thread before or taken (and given back) by `_output_l`.
#[test]
fn output_l_environments() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[16, 18, 17, 24, 3]),
            Input::Of(&[0, 1, 2, 4, 8, 0xf]),
            Input::Of(&[0, LOCALE_ODD]),
        ])
        .max_cases(60)
        .setup(|e, case: &Case| {
            world(e, case.word(1), false);
            call_words(e, case.word(0), STRING_ROOMY, case.word(2))
        })
        .run()
        .assert_same();
}

/// The formats into every kind of stream: counting only, overflowing, file streams `_flsbuf`
/// stores into or refuses (with `errno` at `EILSEQ` or not), refused handles, no stream.
#[test]
fn output_l_streams() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[3, 1, 12, 13, 19, 26]),
            Input::Of(&[
                COUNT_ONLY,
                STRING_SMALL,
                FILE_STORES,
                FILE_TEXT_MODE,
                FILE_UNICODE,
                FILE_BAD_HANDLE,
                FILE_BAD_HANDLE_2,
                FILE_BAD_HANDLE_UNICODE,
                FILE_REFUSES,
                NO_STREAM,
                STRING_FULL,
            ]),
            Input::Of(&[1, 5]),
        ])
        .max_cases(132)
        .setup(|e, case: &Case| {
            world(e, case.word(2), false);
            call_words(e, case.word(0), case.word(1), 0)
        })
        .run()
        .assert_same();
}

/// A null format, after the stream's checks.
#[test]
fn output_l_null_format() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[STRING_ROOMY, FILE_STORES, FILE_TEXT_MODE]),
            Input::Of(&[0, 8]),
        ])
        .setup(|e, case: &Case| {
            world(e, case.word(1), false);
            vec![stream(e, case.word(0)), 0, 0, LIST]
        })
        .run()
        .assert_same();
}

/// A format that ends in `%I` on the last bytes of its page: the exe reads the byte after the
/// `I` and nothing past it, since that byte is neither `6` nor `3`.
#[test]
fn output_l_format_ends_at_a_page_end() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[Input::Of(&[STRING_ROOMY, COUNT_ONLY])])
        .setup(|e, case: &Case| {
            world(e, 1, false);
            let format = DATA + 0x1000 - 3;
            e.mem.set_cstr(format, b"%I");
            vec![stream(e, case.word(0)), format, 0, LIST]
        })
        .run()
        .assert_same();
}

/// The altered table: a conversion character the switch doesn't know, a state above 7, a class
/// past the table's rows and a conversion right after another.
#[test]
fn output_l_odd_table() {
    Diff::new(entry!(0x00ed_2f21, output::output_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[25, 22, 3, 10, 11]),
            Input::Of(&[STRING_ROOMY, COUNT_ONLY]),
        ])
        .setup(|e, case: &Case| {
            world(e, 1, true);
            call_words(e, case.word(0), case.word(1), 0)
        })
        .run()
        .assert_same();
}

/// The characters and streams `write_char` tells apart, with the counter at 0, 5 and -2.
#[test]
fn write_char() {
    Diff::new(entry!(
        0x00ed_2ec8,
        output::write_char(u32, Ptr, Ptr) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x41, 0x1234_56f0, 0xffff_ff80, 0]),
        Input::Of(&[
            STRING_ROOMY,
            COUNT_ONLY,
            FILE_STORES,
            FILE_REFUSES,
            STRING_FULL,
            PLAIN_NO_BASE,
            STRING_LAST,
        ]),
        Input::Of(&[0, 5, 0xffff_fffe]),
    ])
    .setup(|e, case: &Case| {
        world(e, 0, false);
        e.mem.set_u32(COUNT, case.word(2));
        vec![case.word(0), stream(e, case.word(1)), COUNT]
    })
    .run()
    .assert_same();
}

/// Repeats that run out, stop at a full stream or a counter that reaches -1, or never start.
#[test]
fn write_multi_char() {
    Diff::new(entry!(
        0x00ed_2efb,
        output::write_multi_char(u32, i32, Ptr, Ptr)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x20, 0x30, 0x1234_5641]),
        Input::Of(&[3, 0, 1, u32::MAX, 20, 0x8000_0000]),
        Input::Of(&[
            STRING_ROOMY,
            COUNT_ONLY,
            STRING_SMALL,
            FILE_STORES,
            FILE_REFUSES,
        ]),
        Input::Of(&[0, 0xffff_fffe]),
    ])
    .setup(|e, case: &Case| {
        world(e, 0, false);
        e.mem.set_u32(COUNT, case.word(3));
        vec![case.word(0), case.word(1), stream(e, case.word(2)), COUNT]
    })
    .run()
    .assert_same();
}

/// Lengths that run out or never start, streams that count, fill up or refuse, and a refusal
/// with `errno` at `EILSEQ` (a `?` for each byte) or not (the end).
#[test]
fn write_string() {
    Diff::new(entry!(
        0x00ed_4638,
        output::write_string(Ptr, Ptr, Ptr, i32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[5, 0, 1, u32::MAX, 40]),
        Input::Of(&[
            STRING_ROOMY,
            COUNT_ONLY,
            STRING_SMALL,
            FILE_STORES,
            FILE_REFUSES,
            STRING_FULL,
        ]),
        Input::Of(&[LONG, S_HI]),
        Input::Of(&[0, 4]),
    ])
    .max_cases(160)
    .setup(|e, case: &Case| {
        world(e, case.word(3), false);
        e.mem.set_u32(COUNT, 3);
        vec![COUNT, case.word(2), stream(e, case.word(1)), case.word(0)]
    })
    .run()
    .assert_same();
}

/// What the fixtures give, read back from the stream, so a fixture that stopped reaching its
/// branches shows: the answer and the text of a few formats.
#[test]
fn output_l_writes_what_printf_writes() {
    let cases: &[(u32, bool, i32, &[u8])] = &[
        (3, false, 32, b"[42|-7|4294967289|0|-2147483648]"),
        (4, false, 39, b"[+5| 5|-5|12    |-00012|34    | 0007|9]"),
        (5, false, 43, b"[beef|BEEF|0x1f|0XABC|0|10|010|0|0||| 0x3c]"),
        (
            6,
            false,
            44,
            b"[00001234|0XDEADBEEF|  00000001|00000002  |]",
        ),
        (10, false, 27, b"[5|Iz|I6x|I3d|6|1|-1|2|8|I]"),
        (13, false, -1, b"[A"),
        (16, false, 9, b"abcd||end"),
        (20, false, -1, b"xy\x81"),
        (25, true, 17, b"[12|d|jd|2||ab16]"),
    ];
    for (index, odd, answer, text) in cases {
        let mut e = Engine::new();
        world(&mut e, 1, *odd);
        let words = call_words(&e, *index, STRING_ROOMY, 0);
        let result = e.call(0x00ed_2f21, &words).i32();
        let written = e.mem.u32(STREAM) - OUT;
        assert_eq!(
            (result, e.mem.bytes(OUT, written)),
            (*answer, text.to_vec()),
            "format {index}"
        );
    }
}

/// Every format into a roomy string stream through the secure core, in the thread's locale and in
/// one with more lead bytes: the valid ones run as `_output_l` runs them, a sequence the secure
/// table finds invalid (or a format that ends in the middle of one) reports and answers -1.
#[test]
fn output_s_l_formats() {
    Diff::new(entry!(0x00ed_4685, output::output_s_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[Input::Of(ALL_FORMATS), Input::Of(&[0, LOCALE_ODD])])
        .max_cases(ALL_FORMATS.len() * 2)
        .setup(|e, case: &Case| {
            world(e, 1, false);
            lookup_table_s(e, false);
            call_words(e, case.word(0), STRING_ROOMY, case.word(1))
        })
        .run()
        .assert_same();
}

/// The secure core into the other streams, with the altered table, and with a null format.
#[test]
fn output_s_l_streams() {
    Diff::new(entry!(0x00ed_4685, output::output_s_l(Ptr, Ptr, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[3, 1, 12, 25, 22, 0xffff_ffff]),
            Input::Of(&[
                COUNT_ONLY,
                STRING_SMALL,
                FILE_STORES,
                NO_STREAM,
                STRING_FULL,
            ]),
            Input::Flag,
        ])
        .max_cases(60)
        .setup(|e, case: &Case| {
            world(e, 1, false);
            lookup_table_s(e, case.word(2) != 0);
            if case.word(0) == 0xffff_ffff {
                return vec![stream(e, case.word(1)), 0, 0, LIST];
            }
            call_words(e, case.word(0), case.word(1), 0)
        })
        .run()
        .assert_same();
}
