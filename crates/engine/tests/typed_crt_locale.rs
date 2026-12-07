//! The differential test of the C runtime's locale helpers (`engine_typed::crt::locale`) against
//! their translations, under both control words (the family's row is `Threads::Both`).
//!
//! The locale infos, their ctype tables (entries -1 to 255, lead bytes marked 0x8000), the thread
//! data and the globals sit where the runtime has them; `_LocaleUpdate`, `_getptd` (down to the FLS
//! read), `_lock`, `_unlock`, `__freea`, `free` and `memset` run as they are, and so do `strtol`
//! (over a C locale) and `_amsg_exit` (no message, then the exit routine). What stands in: the
//! FLS getter, the kernel's string, code page and locale calls, `GetLastError`, the critical
//! sections and interlocked counts, `_malloc`, `__calloc_crt`, the exit routine and
//! `_wctomb_s_l`, each driven by a scenario word whose bits make a call fail. The import table's
//! words hold their slots' own addresses, as the engine's loader leaves them; a scenario bit puts
//! other functions in the words of `GetCPInfo`, `MultiByteToWideChar` and `WideCharToMultiByte`,
//! which the exe calls through a word it read first: each is its slot's stand-in, counting its
//! calls.
//!
//! Batch core-009's locale, code page and multibyte-string natives are compared in the files below
//! on the same world. Most of them go by address ([`ByAddress`]): their tests stand in for some of
//! the family's members, and the translations they reach call `memset` and `atol` plainly.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::crt::{self, locale};

// Batch core-009, part b: `__crtLCMapStringA_stat`, the code page and locale information,
// `setlocale`'s machinery and the multibyte strings.
#[path = "typed_crt_locale/lcmap.rs"]
mod lcmap;
#[path = "typed_crt_locale/locale2.rs"]
mod locale2;
#[path = "typed_crt_locale/locale3.rs"]
mod locale3;
#[path = "typed_crt_locale/mbs.rs"]
mod mbs;

/// The most calls one run makes here is a few dozen.
const MAX_CALLS: usize = 4_000;

/// The strings and source bytes; the page after it is unmapped.
const PAGE: u32 = 0x0500_0000;
/// A writable page for outputs and length slots.
const OUT: u32 = 0x0502_0000;
/// The thread data block `_getptd` reads from the FLS slot.
const PTD: u32 = 0x0504_0000;
/// The locale infos, their ctype tables, the multibyte infos and the locale objects.
const LOC: u32 = 0x0506_0000;
/// The scenario word and the stand-ins' counters.
const CFG: u32 = 0x0508_0000;
/// The address the FLS getter answers, where the thread data comes from.
const FLS_GET: u32 = 0x0509_0000;

/// Two locale infos: code page 1252 / locale 0x409, and code page 932 / locale 0x411.
const INFO: u32 = LOC;
const INFO2: u32 = LOC + 0x100;
/// Their ctype tables (entry -1 just before each).
const TABLE: u32 = LOC + 0x402;
const TABLE2: u32 = LOC + 0x602;
/// The global multibyte info, the thread's other one, and a spare one counted twice.
const MBC: u32 = LOC + 0x800;
/// The locale objects `{info, multibyte info}`.
const LOCALE: u32 = LOC + 0x900;
const LOCALE2: u32 = LOC + 0x910;
/// A C locale info and its ctype table (entries 0 to 255), for `strtol` (this family's), which
/// reads the initial locale object `{info, multibyte info}` while `__locale_changed` is 0.
const C_INFO: u32 = LOC + 0xa00;
const C_TABLE: u32 = LOC + 0xb00;
const INITIAL_LOCALE: u32 = 0x011c_2400;

/// The runtime's globals.
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
const LOCK_TABLE: u32 = 0x011c_28a8;
const FLS_INDEX: u32 = 0x011c_1cbc;
const STRING_TYPE_MODE: u32 = 0x0127_07c0;
const EMPTY_WIDE_STRING: u32 = 0x0101_1d78;

/// The scenario word's bits: the string-type mode (0 to 3), the probe's answer, `GetLastError`
/// answering `ERROR_CALL_NOT_IMPLEMENTED`, then the calls that fail.
const MODE: u32 = 0x3;
const PROBE_OK: u32 = 0x4;
const NOT_IMPLEMENTED: u32 = 0x8;
/// `MultiByteToWideChar`'s first and second call fail.
const MB_FAIL0: u32 = 0x10;
const MB_FAIL1: u32 = 0x20;
/// `WideCharToMultiByte`'s first and second call fail.
const WC_FAIL0: u32 = 0x40;
const WC_FAIL1: u32 = 0x80;
const MALLOC_FAIL: u32 = 0x200;
const STW_FAIL: u32 = 0x400;
const STA_FAIL: u32 = 0x800;
const GLI_FAIL: u32 = 0x1000;
/// `GetCPInfo`'s first and second call fail.
const CP_FAIL0: u32 = 0x2000;
const CP_FAIL1: u32 = 0x4000;
const CALLOC_FAIL: u32 = 0x8000;
/// The import table's words of `GetCPInfo`, `MultiByteToWideChar` and `WideCharToMultiByte` hold
/// other functions: the same stand-ins, counting their calls at `CFG + 0x18`.
const OTHER_IMPORTS: u32 = 0x1_0000;

/// The import table's page, the slots the scenario bit changes and the functions it puts there.
const IMPORTS: u32 = 0x00fd_f000;
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_CP_INFO: u32 = 0x00fd_f1d8;
const OTHER_TO_WIDE: u32 = 0x050a_0000;
const OTHER_TO_MULTI: u32 = 0x050a_0010;
const OTHER_CP_INFO: u32 = 0x050a_0020;
/// The exit routine `_amsg_exit` calls: its encoded word holds it (decoding changes nothing here).
const EXIT_ROUTINE: u32 = 0x050a_0030;
const ENCODED_EXIT: u32 = 0x011c_19c0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn config(e: &Engine) -> u32 {
    e.mem.u32(CFG)
}

/// The stand-in's call number (its counter at `slot`, then counted).
fn next(e: &Engine, slot: u32) -> u32 {
    let n = e.mem.u32(CFG + slot);
    e.mem.set_u32(CFG + slot, n + 1);
    n
}

fn strlen(e: &Engine, at: u32) -> u32 {
    let mut n = 0;
    while e.mem.u8(at + n) != 0 {
        n += 1;
    }
    n
}

/// A ctype table entry: a mix of the character's bits, with `_LEADBYTE` for 0x81 to 0x9F and 0xE0
/// to 0xFC.
fn entry(c: i32, salt: u32) -> u16 {
    let b = c as u32 & 0x1ff;
    let lead = (0x81..=0x9f).contains(&b) || (0xe0..=0xfc).contains(&b);
    let mix = (b.wrapping_mul(0x9e37) ^ salt) & 0x7fff;
    (mix | if lead { 0x8000 } else { 0 }) as u16
}

/// The memory and the stand-ins. `scenario` is the scenario word; `thread` sets the thread data:
/// bit 0 its `_ownlocale` bit 1 already set, bit 1 its multibyte info not the global one, bit 2 a
/// bit of `__globallocalestatus` in its `_ownlocale`.
fn world(e: &mut Engine, scenario: u32, thread: u32) {
    for page in [
        IMPORTS,
        0x0101_1000,
        0x011c_1000,
        0x011c_2000,
        0x0126_f000,
        0x0127_0000,
        PAGE,
        OUT,
        PTD,
        LOC,
        CFG,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.write(PAGE, b"abc\x81\x40xyz\0");
    e.mem
        .write(PAGE + 0x20, b"\xe0\x41long text past the stack block\0");
    for i in 0..0x400u32 {
        e.mem.set_u8(PAGE + 0x100 + i, 0x20 + (i % 0x5f) as u8);
    }
    for i in 0..0x40u32 {
        e.mem.set_u8(OUT + i, 0x40 + i as u8);
    }
    for (info, table, page, lcid, salt) in [
        (INFO, TABLE, 1252, 0x409, 0x1234),
        (INFO2, TABLE2, 932, 0x411, 0x0f0f),
    ] {
        e.mem.set_u32(info + 4, page);
        e.mem.set_u32(info + 0x14, lcid);
        e.mem.set_u32(info + 0xc8, table);
        for c in -1..=255i32 {
            e.mem.set_u16(
                table.wrapping_add((c as u32).wrapping_mul(2)),
                entry(c, salt),
            );
        }
    }
    // The C locale: digits, spaces and letters as the C runtime's table has them, one byte a
    // character.
    e.mem.set_u32(C_INFO + 0xac, 1);
    e.mem.set_u32(C_INFO + 0xc8, C_TABLE);
    for c in 0..=255u8 {
        let kind: u16 = match c {
            b'0'..=b'9' => 0x84,
            b' ' => 0x48,
            9..=13 => 0x08,
            b'A'..=b'F' => 0x181,
            b'G'..=b'Z' => 0x101,
            b'a'..=b'f' => 0x182,
            b'g'..=b'z' => 0x102,
            _ => 0,
        };
        e.mem.set_u16(C_TABLE + u32::from(c) * 2, kind);
    }
    e.mem.set_u32(INITIAL_LOCALE, C_INFO);
    e.mem.set_u32(INITIAL_LOCALE + 4, MBC);
    e.mem.set_u32(ENCODED_EXIT, EXIT_ROUTINE);
    e.mem.set_u32(MBC, 3);
    e.mem.set_u32(LOCALE, INFO);
    e.mem.set_u32(LOCALE + 4, MBC);
    e.mem.set_u32(LOCALE2, INFO2);
    e.mem.set_u32(LOCALE2 + 4, MBC);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, INFO);
    e.mem.set_u32(GLOBAL_MBC_INFO, MBC);
    e.mem.set_u32(INITIAL_MBC_INFO, 1);
    e.mem.set_u32(GLOBAL_LOCALE_STATUS, 1);
    e.mem.set_u32(FLS_INDEX, 7);
    e.mem.set_u32(LOCK_TABLE + 0xc * 8, CFG + 0x100);
    e.mem.set_u32(LOCK_TABLE + 0xd * 8, CFG + 0x120);
    e.mem.set_u32(PTD + 0x6c, INFO);
    let own = ((thread & 1) * 2) | ((thread >> 2) & 1);
    e.mem.set_u32(PTD + 0x70, own);
    let other = if thread & 2 != 0 {
        let block = e.mem.alloc(0x120);
        e.mem.set_u32(block, 1);
        block
    } else {
        MBC
    };
    e.mem.set_u32(PTD + 0x68, other);
    for slot in (IMPORTS..IMPORTS + 0x1000).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    if scenario & OTHER_IMPORTS != 0 {
        e.mem.set_u32(MULTI_BYTE_TO_WIDE_CHAR, OTHER_TO_WIDE);
        e.mem.set_u32(WIDE_CHAR_TO_MULTI_BYTE, OTHER_TO_MULTI);
        e.mem.set_u32(GET_CP_INFO, OTHER_CP_INFO);
    }
    e.mem.set_u32(CFG, scenario);
    e.mem.set_u32(STRING_TYPE_MODE, scenario & MODE);
    stand_ins(e);
}

/// An other function in an import word: counted by `weight` at `CFG + 0x18`.
fn other(e: &Engine, weight: u32) {
    let n = e.mem.u32(CFG + 0x18);
    e.mem.set_u32(CFG + 0x18, n.wrapping_add(weight));
}

/// `MultiByteToWideChar(code page, flags, text, length, wide, wide count)`: as Windows does, a
/// wide buffer too small is filled as far as it goes and the call answers 0.
fn multi_byte_to_wide_char(e: &mut Engine, a: &[u32]) -> Ret {
    let (page, flags, text, length, wide, room) = (a[0], a[1], a[2], a[3], a[4], a[5]);
    let call = next(e, 4);
    if config(e) >> call & MB_FAIL0 != 0 {
        return ret(0);
    }
    let n = if length == u32::MAX {
        strlen(e, text) + 1
    } else {
        length
    };
    if wide == 0 {
        return ret(n);
    }
    for i in 0..n.min(room) {
        let c = u16::from(e.mem.u8(text + i)) | ((page ^ flags) as u16) << 8;
        e.mem.set_u16(wide + 2 * i, c);
    }
    ret(if n > room { 0 } else { n })
}

/// `WideCharToMultiByte(code page, flags, wide, count, out, out size, 0, 0)`: a size query
/// answers one more byte for a double-byte code page; as Windows does, an output buffer too small
/// is filled as far as it goes and the call answers 0.
fn wide_char_to_multi_byte(e: &mut Engine, a: &[u32]) -> Ret {
    let (page, wide, count, out, room) = (a[0], a[2], a[3], a[4], a[5]);
    let call = next(e, 8);
    if config(e) >> call & WC_FAIL0 != 0 {
        return ret(0);
    }
    if out == 0 {
        return ret(count + u32::from(page == 932));
    }
    for i in 0..count.min(room) {
        let c = e.mem.u16(wide + 2 * i);
        e.mem.set_u8(out + i, (c as u8) ^ (page as u8));
    }
    ret(if count > room { 0 } else { count })
}

/// `GetCPInfo(code page, info)`: 932 has two-byte characters.
fn get_cp_info(e: &mut Engine, a: &[u32]) -> Ret {
    let call = next(e, 0xc);
    if config(e) >> call & CP_FAIL0 != 0 {
        return ret(0);
    }
    e.mem.set_u32(a[1], if a[0] == 932 { 2 } else { 1 });
    e.mem.set_u32(a[1] + 4, 0x3f);
    ret(1)
}

fn stand_ins(e: &mut Engine) {
    // The TLS slot holds the FLS getter (`TlsGetValue`, which the crt family's `___set_flsgetvalue`
    // reads), which answers the thread data.
    e.register(0x00fd_f044, |_, _| ret(FLS_GET));
    e.register(FLS_GET, |_, _| ret(PTD));
    // GetLastError, SetLastError.
    e.register(0x00fd_f094, |e, _| {
        ret(if config(e) & NOT_IMPLEMENTED != 0 {
            0x78
        } else {
            5
        })
    });
    e.register(0x00fd_f1dc, |e, a| {
        e.mem.set_u32(CFG + 0x10, a[0]);
        ret(0)
    });
    // EnterCriticalSection, LeaveCriticalSection.
    e.register(0x00fd_f05c, |e, a| {
        let n = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], n + 1);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        let n = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], n.wrapping_sub(1));
        ret(0)
    });
    // InterlockedIncrement, InterlockedDecrement.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    // The exit routine `_amsg_exit` (this family's) decodes and calls after its message (none:
    // the message table is empty): noted, and it returns.
    e.register(EXIT_ROUTINE, |e, a| {
        e.mem.set_u32(CFG + 0x14, a[0]);
        ret(0)
    });
    // GetStringTypeW(info type, text, count, types): the probe (on the empty wide string) answers
    // as the scenario says; otherwise each type is the character mixed with the info type.
    e.register(0x00fd_f230, |e, a| {
        let (info_type, text, count, types) = (a[0], a[1], a[2], a[3]);
        if text == EMPTY_WIDE_STRING {
            e.mem.set_u16(types, 0x20);
            return ret(u32::from(config(e) & PROBE_OK != 0));
        }
        if config(e) & STW_FAIL != 0 {
            return ret(0);
        }
        for i in 0..count {
            let c = e.mem.u16(text + 2 * i);
            e.mem.set_u16(types + 2 * i, c ^ (info_type as u16) << 8);
        }
        ret(1)
    });
    // GetStringTypeA(locale id, info type, text, count, types).
    e.register(0x00fd_f234, |e, a| {
        let (lcid, info_type, text, count, types) = (a[0], a[1], a[2], a[3], a[4]);
        let count = if count == u32::MAX {
            strlen(e, text) + 1
        } else {
            count
        };
        if config(e) & STA_FAIL != 0 || count > 0x1000 {
            return ret(0);
        }
        for i in 0..count {
            let c = u32::from(e.mem.u8(text + i));
            e.mem
                .set_u16(types + 2 * i, ((c * 3) ^ lcid ^ (info_type << 12)) as u16);
        }
        ret(1)
    });
    // The code-page calls, at their slots and as the other functions the scenario bit puts in
    // their words.
    e.register(MULTI_BYTE_TO_WIDE_CHAR, multi_byte_to_wide_char);
    e.register(WIDE_CHAR_TO_MULTI_BYTE, wide_char_to_multi_byte);
    e.register(GET_CP_INFO, get_cp_info);
    e.register(OTHER_TO_WIDE, |e, a| {
        other(e, 1);
        multi_byte_to_wide_char(e, a)
    });
    e.register(OTHER_TO_MULTI, |e, a| {
        other(e, 0x100);
        wide_char_to_multi_byte(e, a)
    });
    e.register(OTHER_CP_INFO, |e, a| {
        other(e, 0x1_0000);
        get_cp_info(e, a)
    });
    // GetLocaleInfoA(locale id, LOCALE_IDEFAULTANSICODEPAGE, buffer, size).
    e.register(0x00fd_f268, |e, a| {
        if config(e) & GLI_FAIL != 0 {
            return ret(0);
        }
        let text: &[u8] = match a[0] {
            0x411 => b"932\0",
            0x405 => b"1250\0",
            _ => b"1252\0",
        };
        let n = (text.len() as u32).min(a[3]);
        e.mem.write(a[2], &text[..n as usize]);
        ret(n)
    });
    // `_malloc`'s body and `__calloc_crt`.
    e.register(0x00ec_d1c7, |e, a| {
        if config(e) & MALLOC_FAIL != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0]))
    });
    e.register(0x00ed_0d24, |e, a| {
        if config(e) & CALLOC_FAIL != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0] * a[1]))
    });
    // `_wctomb_s_l`: one byte, noted.
    e.register(0x00ee_21a9, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0], 1);
        }
        if a[1] != 0 && a[2] != 0 {
            e.mem.set_u8(a[1], a[3] as u8);
        }
        ret(a[2].wrapping_sub(1))
    });
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
            .max_cases(512)
    }
}

/// The C runtime's family not named: its members go by address on both sides, so a setup may stand in
/// for one and the translations' plain calls meet no native. What each member does is compared in
/// its own test.
trait ByAddress {
    fn by_address(self) -> Diff;
}

impl ByAddress for Diff {
    fn by_address(self) -> Diff {
        let members: Vec<u32> = (crt::CRT.funcs)().iter().map(|f| f.0).collect();
        self.family(&leaf::LEAVES)
            .goes_by_address(&members)
            .max_calls(MAX_CALLS)
            .max_cases(512)
    }
}

/// What the translations reach plainly: `memset` and `atol`'s body.
const MEMSET: u32 = 0x00ec_61c0;
const ATOL: u32 = 0x00ec_a6bd;

// ---- __updatetmbcinfo ----

/// The thread's multibyte info: the global one, a block counted once (freed), one counted twice,
/// the static initial one, none.
const THREAD_MBC: &[u32] = &[0, 1, 2, 3, 4];

/// The fast path and the locked one, with `__ptmbcinfo` set or null. A null `__ptmbcinfo` that
/// replaces a thread's info is counted up through a null pointer, a fault in the exe too: those
/// cases stop.
#[test]
fn update_tmbcinfo() {
    Diff::new(entry!(0x00ed_3cdf, locale::update_tmbcinfo() -> u32))
        .common()
        .expect_stops(|case| case.word(0) != 4 && case.word(1) != 0 && case.word(2) != 3)
        .inputs(&[
            Input::Of(THREAD_MBC),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            world(e, 0, 0);
            let mbc = match case.word(0) {
                0 => MBC,
                1 | 2 => {
                    let block = e.mem.alloc(0x120);
                    e.mem.set_u32(block, case.word(0));
                    block
                }
                3 => INITIAL_MBC_INFO,
                _ => 0,
            };
            e.mem.set_u32(PTD + 0x68, mbc);
            if case.word(1) != 0 {
                e.mem.set_u32(GLOBAL_MBC_INFO, 0);
            }
            let keep = case.word(2);
            e.mem.set_u32(PTD + 0x70, keep & 1);
            e.mem
                .set_u32(PTD + 0x6c, if keep & 2 != 0 { INFO } else { 0 });
            Vec::new()
        })
        .run()
        .assert_same();
}

// ---- _isleadbyte_l and _isctype_l ----

/// The thread data's states ([`world`]'s `thread`).
const THREADS: &[u32] = &[0, 1, 2, 3, 4, 6];

#[test]
fn isleadbyte_l() {
    Diff::new(entry!(0x00ed_419c, locale::isleadbyte_l(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x41, 0x81, 0x181, 0xffff_ff9f, 0xe0, 0xfd, 0x100, 0xff]),
            Input::Of(&[LOCALE, LOCALE2, 0]),
            Input::Of(THREADS),
        ])
        .setup(|e, case| {
            world(e, 0, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The scenarios a string type is asked under from `_isctype_l`: the wide API (known, or found by
/// the probe), the ANSI one (known, or found by the probe's error), each failing, and an unknown
/// mode.
const CTYPE_SCENARIOS: &[u32] = &[
    1,
    PROBE_OK,
    2,
    NOT_IMPLEMENTED,
    1 | STW_FAIL,
    1 | MB_FAIL0,
    2 | STA_FAIL,
    3,
];

#[test]
fn isctype_l() {
    Diff::new(entry!(0x00ed_41e7, locale::isctype_l(i32, u32, u32) -> u32))
        .common()
        .translation_calls_plainly(&[MEMSET, ATOL])
        .max_cases(700)
        .inputs(&[
            Input::Of(&[
                0xffff_ffff,
                0,
                0x41,
                0xff,
                0x100,
                0x8142,
                0x4142,
                0xffff_fffe,
                0x1_e041,
            ]),
            Input::Of(&[0xffff, 0x8000, 0x0104]),
            Input::Of(&[LOCALE, LOCALE2, 0]),
            Input::Of(CTYPE_SCENARIOS),
        ])
        .setup(|e, case| {
            world(e, case.word(3), 0);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

// ---- __crtGetStringTypeA and its body ----

#[test]
fn crt_get_string_type_a() {
    Diff::new(entry!(
        0x00ee_13a3,
        locale::crt_get_string_type_a(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMSET, ATOL])
    .inputs(&[
        Input::Of(&[LOCALE, 0]),
        Input::Of(&[0, 1252]),
        Input::Of(&[0, 0x409]),
        Input::Of(&[1, 2]),
        Input::Of(&[1, 2 | STA_FAIL, PROBE_OK]),
        Input::Of(THREADS),
    ])
    .setup(|e, case| {
        world(e, case.word(4), case.word(5));
        vec![
            case.word(0),
            case.word(3),
            PAGE,
            3,
            OUT + 0x100,
            case.word(1),
            case.word(2),
            case.word(3) - 1,
        ]
    })
    .run()
    .assert_same();
}

/// The wide path's scenarios: known, found by the probe, an unknown mode, and each failure.
const WIDE_SCENARIOS: &[u32] = &[
    1,
    PROBE_OK,
    3,
    1 | MB_FAIL0,
    1 | MB_FAIL1,
    1 | MALLOC_FAIL,
    1 | STW_FAIL,
    1 | OTHER_IMPORTS,
    1 | OTHER_IMPORTS | MB_FAIL1,
];

/// The lengths that read the 0x400-byte text at `PAGE + 0x100`.
const LONG_LENGTHS: &[u32] = &[0x1fc, 0x1fd, 0x300];

/// The lengths: a few bytes, to the terminator, the last that fits the stack block (0x400 bytes),
/// the first past it and one further (heap blocks), past what `_malloca` takes, and negative.
const WIDE_LENGTHS: &[u32] = &[3, u32::MAX, 0x1fc, 0x1fd, 0x300, 0x7fff_fff8, 0x8000_0001];

#[test]
fn crt_get_string_type_a_stat_wide() {
    Diff::new(entry!(
        0x00ee_11e9,
        locale::crt_get_string_type_a_stat(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMSET])
    .inputs(&[
        Input::Of(&[0, 932]),
        Input::Of(WIDE_LENGTHS),
        Input::Of(&[0, 1]),
        Input::Of(WIDE_SCENARIOS),
    ])
    .setup(|e, case| {
        world(e, case.word(3), 0);
        let text = if LONG_LENGTHS.contains(&case.word(1)) {
            PAGE + 0x100
        } else {
            PAGE + 0x20
        };
        vec![
            LOCALE2,
            1,
            text,
            case.word(1),
            OUT + 0x400,
            case.word(0),
            0,
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

/// The ANSI path's scenarios: known, found by the probe's error, the mode left 0 by another error,
/// and each failure on the way (the code page, the conversion, the type call).
const ANSI_SCENARIOS: &[u32] = &[
    2,
    NOT_IMPLEMENTED,
    0,
    2 | GLI_FAIL,
    2 | MB_FAIL0,
    2 | MB_FAIL1,
    2 | WC_FAIL0,
    2 | STA_FAIL,
    2 | OTHER_IMPORTS,
];

#[test]
fn crt_get_string_type_a_stat_ansi() {
    Diff::new(entry!(
        0x00ee_11e9,
        locale::crt_get_string_type_a_stat(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMSET, ATOL])
    .inputs(&[
        Input::Of(&[0, 1252, 932]),
        Input::Of(&[0, 0x409, 0x411]),
        Input::Of(&[3, u32::MAX]),
        Input::Of(ANSI_SCENARIOS),
    ])
    .setup(|e, case| {
        world(e, case.word(3), 0);
        vec![
            LOCALE2,
            2,
            PAGE,
            case.word(2),
            OUT + 0x400,
            case.word(0),
            case.word(1),
            1,
        ]
    })
    .run()
    .assert_same();
}

// ---- ___ansicp, ___convertcp, wctomb_s ----

#[test]
fn ansicp() {
    Diff::new(entry!(0x00ee_13e5, locale::ansicp(u32) -> u32))
        .common()
        .translation_calls_plainly(&[ATOL])
        .inputs(&[Input::Of(&[0x409, 0x411, 0x405]), Input::Of(&[0, GLI_FAIL])])
        .setup(|e, case| {
            world(e, case.word(1), 0);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The conversion's scenarios: everything works, then each call failing in turn, and other
/// functions in the import words, with and without a failure.
const CONVERT_SCENARIOS: &[u32] = &[
    0,
    CP_FAIL0,
    CP_FAIL1,
    MB_FAIL0,
    MB_FAIL1,
    WC_FAIL0,
    WC_FAIL1,
    MALLOC_FAIL,
    CALLOC_FAIL,
    OTHER_IMPORTS,
    OTHER_IMPORTS | CP_FAIL0,
    OTHER_IMPORTS | WC_FAIL1,
];

/// The lengths: a few bytes, to the terminator, none, the last that fits the stack block, the
/// first past it and one further, past what `_malloca` takes.
const CONVERT_LENGTHS: &[u32] = &[5, u32::MAX, 0, 0x1fc, 0x1fd, 0x300, 0x7fff_fff8];

#[test]
fn convertcp() {
    Diff::new(entry!(
        0x00ee_142e,
        locale::convertcp(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMSET])
    .max_cases(1008)
    .inputs(&[
        Input::Of(&[1252, 932]),
        Input::Of(&[1250, 1252, 932]),
        Input::Of(CONVERT_LENGTHS),
        Input::Of(&[0, OUT + 0x100]),
        Input::Of(CONVERT_SCENARIOS),
    ])
    .setup(|e, case| {
        world(e, case.word(4), 0);
        let length = case.word(2);
        let text = if LONG_LENGTHS.contains(&length) {
            PAGE + 0x100
        } else {
            PAGE
        };
        e.mem.set_u32(OUT + 0x80, length);
        vec![
            case.word(0),
            case.word(1),
            text,
            OUT + 0x80,
            case.word(3),
            8,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn wctomb_s() {
    Diff::new(entry!(
        0x00ee_2315,
        locale::wctomb_s(Ptr, Ptr, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[OUT + 0x10, 0]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0x41, 0x3042, 0xffff]),
    ])
    .setup(|e, case: &Case| {
        world(e, 0, 0);
        case.words()
    })
    .run()
    .assert_same();
}
