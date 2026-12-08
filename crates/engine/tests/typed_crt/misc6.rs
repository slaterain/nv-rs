//! The wide comparisons, the C++ exception helpers, `_calloc_impl` and the command line and
//! environment (`engine_typed::crt::misc6`), each against its translation.
//!
//! The texts and structures sit in a page of their own ([`AREA`]). What stands in, besides the
//! family's [`world`], each logging its words: `_towlower_l` (ASCII lowering), `_CallMemberFunction0`,
//! `terminate` (for `__CxxUnhandledExceptionFilter`), the `_inconsistency` hook, the thread's
//! terminate handler (which stops the run, as the exe's `terminate` never comes back),
//! `___initmbctable`, `_ismbblead` (0x81 is the one lead byte), `_calloc_crt` and `free` (a bump
//! heap that fails where the case says), and for `_calloc_impl` the heap's `__sbh_alloc_block`,
//! `_callnewh`, the heap lock's `__finally` block and `HeapAlloc`. Those other than the hook, the
//! handler, `_calloc_crt`, `free` and `HeapAlloc` belong to other batches of the runtime (core-007
//! to core-013), whose functions may join the family: the tests that stand them in name no family
//! ([`Common::by_address`]).

use super::*;
use engine_typed::crt::misc6;

/// The page of the texts and structures.
const AREA: u32 = 0x0509_0000;
/// The stand-ins' control word (what each answers, by bits) and a count they keep.
const CONTROL: u32 = AREA + 0xff0;
const COUNT: u32 = AREA + 0xff4;
/// The bump heap `_calloc_crt` hands out from.
const HEAP: u32 = AREA + 0xc00;
const HEAP_TOP: u32 = AREA + 0xfe0;

/// `str` as wide units with the zero at `at`.
fn wide(e: &mut Engine, at: u32, text: &str) {
    let mut at = at;
    for unit in text.encode_utf16().chain([0]) {
        e.mem.set_u16(at, unit);
        at += 2;
    }
}

/// The pairs the wide comparisons are given: equal, a unit apart, one a prefix, empty, case apart,
/// past ASCII, the brackets around the capitals, and a null string either side (9 and 10).
const PAIRS: &[(&str, &str)] = &[
    ("abc", "abd"),
    ("abc", "abc"),
    ("ab", "abc"),
    ("", "x"),
    ("Hello", "hELLO"),
    ("\u{ff41}z", "\u{ff41}y"),
    ("[Z]", "{z}"),
    ("@AZ", "`az"),
    ("ABC", "abd"),
];
const PAIR_INDEX: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

/// The pair's two addresses (a null one for 9 and 10).
fn pair(e: &mut Engine, n: u32) -> (u32, u32) {
    let (a, b) = (AREA, AREA + 0x40);
    let (x, y) = PAIRS[(n as usize).min(PAIRS.len() - 1)];
    wide(e, a, x);
    wide(e, b, y);
    match n {
        9 => (0, b),
        10 => (a, 0),
        _ => (a, b),
    }
}

/// The locale info (handle at +0x14) and a locale object for it; the thread's info is the same,
/// and it is the global one, so `_LocaleUpdate` brings nothing up to date.
const INFO: u32 = AREA + 0x100;
const LOCALE: u32 = AREA + 0x180;
const PTLOCINFO: u32 = 0x011c_23f8;

fn locales(e: &mut Engine, handle: u32, own: u32) {
    e.mem.set_u32(INFO + 0x14, handle);
    e.mem.set_u32(LOCALE, INFO);
    e.mem.set_u32(PTD + 0x6c, INFO);
    e.mem.set_u32(PTLOCINFO, INFO);
    e.mem.set_u32(PTD + 0x70, own);
    e.register(0x00ed_d3f0, |e, a| {
        log(e, 0xd3f0, a[0]);
        log(e, 0xd3f1, a[1]);
        let c = a[0] & 0xffff;
        let lower = if (0x41..=0x5a).contains(&c) {
            c + 0x20
        } else {
            c
        };
        ret(lower | 0xabcd_0000)
    });
}

fn area(e: &mut Engine) {
    world(e);
    e.map(AREA, 0x1000);
    e.map(0x0127_1000, 0x1000);
}

/// The pairs, and one equal through the terminator with units apart after it (9).
#[test]
fn wcsncmp() {
    Diff::new(entry!(0x00ee_5a8b, misc6::wcsncmp(u32, u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 1, 2, 3, 6, 0x10]),
        ])
        .setup(|e, case| {
            area(e);
            let (a, b) = if case.word(0) == 9 {
                wide(e, AREA, "ab\0X");
                wide(e, AREA + 0x40, "ab\0Y");
                (AREA, AREA + 0x40)
            } else {
                pair(e, case.word(0))
            };
            vec![a, b, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The locale: the thread's (handle set), an object without an `LC_CTYPE` handle, one with; the
/// thread's own-locale bit clear or set.
#[test]
fn wcsnicmp_l() {
    Diff::new(entry!(0x00ee_58fb, misc6::wcsnicmp_l(u32, u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(PAIR_INDEX),
            Input::Of(&[0, 1, 3, 0x10]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            area(e);
            let (a, b) = pair(e, case.word(0));
            let kind = case.word(2);
            locales(e, u32::from(kind != 1), case.word(3));
            vec![a, b, case.word(1), if kind == 0 { 0 } else { LOCALE }]
        })
        .run()
        .assert_same();
}

#[test]
fn wcsnicmp() {
    Diff::new(entry!(0x00ee_59e5, misc6::wcsnicmp(u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(PAIR_INDEX),
            Input::Of(&[0, 1, 3, 0x10]),
            Input::Flag,
        ])
        .setup(|e, case| {
            area(e);
            let (a, b) = pair(e, case.word(0));
            locales(e, 1, 0);
            e.mem.set_u32(0x0126_fdf4, case.word(2));
            vec![a, b, case.word(1)]
        })
        .run()
        .assert_same();
}

/// Type descriptors: one named `int`, another named `int`, one named `float`, one with an empty
/// name.
const INT: u32 = AREA + 0x200;
const INT_TOO: u32 = AREA + 0x240;
const FLOAT: u32 = AREA + 0x280;
const UNNAMED: u32 = AREA + 0x2c0;

fn descriptors(e: &mut Engine) {
    for (at, name) in [
        (INT, &b"int"[..]),
        (INT_TOO, b"int"),
        (FLOAT, b"float"),
        (UNNAMED, b""),
    ] {
        e.mem.set_u32(at, 0x0101_0000);
        e.mem.write(at + 8, name);
        e.mem.set_u8(at + 8 + name.len() as u32, 0);
    }
}

/// The handler's descriptor (none, unnamed, `int`), the catchable type's (`int`, the other `int`,
/// `float`), the handler's attributes, the catchable type's (by reference or not) and the throw
/// attributes (const, volatile).
#[test]
fn type_match() {
    Diff::new(entry!(0x00ec_e322, misc6::type_match(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[INT, 0, UNNAMED]),
            Input::Of(&[INT, INT_TOO, FLOAT]),
            Input::Of(&[0, 1, 2, 8, 0xb]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            area(e);
            descriptors(e);
            let (handler, catchable, throw) = (AREA + 0x300, AREA + 0x310, AREA + 0x320);
            e.mem.set_u32(handler, case.word(2));
            e.mem.set_u32(handler + 4, case.word(0));
            e.mem.set_u32(catchable, case.word(3));
            e.mem.set_u32(catchable + 4, case.word(1));
            e.mem.set_u32(throw, case.word(4));
            vec![handler, catchable, throw]
        })
        .run()
        .assert_same();
}

/// `mdisp`, `pdisp` (none, 0, 4) and `vdisp`; the object holds two virtual base tables.
#[test]
fn adjust_pointer() {
    Diff::new(entry!(0x00ec_e545, misc6::adjust_pointer(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 8, 0xffff_fff0]),
            Input::Of(&[0xffff_ffff, 0, 4, 0x8000_0000]),
            Input::Of(&[0, 4, 8]),
        ])
        .setup(|e, case| {
            area(e);
            let (pmd, object) = (AREA + 0x400, AREA + 0x420);
            e.mem.set_u32(pmd, case.word(0));
            e.mem.set_u32(pmd + 4, case.word(1));
            e.mem.set_u32(pmd + 8, case.word(2));
            e.mem.set_u32(object, AREA + 0x440);
            e.mem.set_u32(object + 4, AREA + 0x460);
            for i in 0..3 {
                e.mem.set_u32(AREA + 0x440 + 4 * i, 0x10 * (i + 1));
                e.mem.set_u32(AREA + 0x460 + 4 * i, 0x100 * (i + 1));
            }
            vec![object, pmd]
        })
        .run()
        .assert_same();
}

#[test]
fn processing_throw() {
    Diff::new(entry!(0x00ec_e56e, misc6::processing_throw() -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x8000_0000])])
        .setup(|e, case| {
            area(e);
            e.mem.set_u32(PTD + 0x90, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// The `_inconsistency` hook and the thread's terminate handler.
const INCONSISTENCY_HOOK: u32 = 0x0400_0300;
const TERMINATE_HANDLER: u32 = 0x0400_0310;

/// The specification's count of handler types (0 to 3), the thrown object's count of catchable
/// types (0 to 2) and which descriptors they have, so that none, the first, a later one or several
/// match; and no specification (the flag): `_inconsistency` runs its hook, which returns, and
/// `terminate` the thread's terminate handler, which stops the run as the exe's `terminate` never
/// comes back.
#[test]
fn is_in_exception_spec() {
    Diff::new(entry!(0x00ec_e581, misc6::is_in_exception_spec(u32, u32) -> u8))
        .common()
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 0xffff_ffff]),
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
        ])
        .expect_stops(|case| case.word(3) != 0)
        .setup(|e, case| {
            area(e);
            descriptors(e);
            e.mem.set_u32(0x0126_fe10, INCONSISTENCY_HOOK);
            e.register(INCONSISTENCY_HOOK, |e, _| {
                log(e, 0x1500, 0);
                ret(0)
            });
            e.mem.set_u32(PTD + 0x78, TERMINATE_HANDLER);
            e.register(TERMINATE_HANDLER, |e, _| {
                log(e, 0x14b4, 0);
                panic!("the terminate handler stopped");
            });
            let kinds = [INT, FLOAT, UNNAMED, INT_TOO];
            let (spec, entries, record, throw, array) = (
                AREA + 0x500,
                AREA + 0x520,
                AREA + 0x600,
                AREA + 0x640,
                AREA + 0x660,
            );
            e.mem.set_u32(spec, case.word(0));
            e.mem.set_u32(spec + 4, entries);
            for i in 0..3u32 {
                e.mem.set_u32(entries + 0x10 * i, 0);
                e.mem.set_u32(entries + 0x10 * i + 4, kinds[i as usize + 1]);
            }
            e.mem.set_u32(record + 0x1c, throw);
            e.mem.set_u32(throw + 0xc, array);
            e.mem.set_u32(array, case.word(1));
            for j in 0..2u32 {
                let catchable = AREA + 0x6a0 + 0x10 * j;
                e.mem.set_u32(array + 4 + 4 * j, catchable);
                let kind = (j + case.word(2)) as usize % kinds.len();
                e.mem.set_u32(catchable + 4, kinds[kind]);
            }
            vec![if case.word(3) != 0 { 0 } else { spec }, record]
        })
        .run()
        .assert_same();
}

/// The record: none, another exception's, a C++ one without throw information, one whose type has
/// no destructor, and one with a destructor; the throw flag.
#[test]
fn destruct_exception_object() {
    Diff::new(entry!(
        0x00ec_e4f0,
        misc6::destruct_exception_object(u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[4, 0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        area(e);
        e.register(0x00ec_3cd8, |e, a| {
            log(e, 0x3cd8, a[0]);
            log(e, 0x3cd9, a[1]);
            ret(0)
        });
        let (record, throw) = (AREA + 0x700, AREA + 0x740);
        let kind = case.word(0);
        e.mem
            .set_u32(record, if kind == 1 { 0xc000_0005 } else { 0xe06d_7363 });
        e.mem.set_u32(record + 0x18, AREA + 0x780);
        e.mem
            .set_u32(record + 0x1c, if kind == 2 { 0 } else { throw });
        e.mem
            .set_u32(throw + 4, if kind == 3 { 0 } else { 0x0040_5000 });
        vec![if kind == 0 { 0 } else { record }, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn destruct_exception_object_filter() {
    Diff::new(entry!(
        0x00ec_e533,
        misc6::destruct_exception_object_filter(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x100, 0x1ff])])
    .run()
    .assert_same();
}

/// The code (C++ or not), the parameter count, and the magic numbers.
#[test]
fn cxx_unhandled_exception_filter() {
    Diff::new(entry!(
        0x00ed_d4a5,
        misc6::cxx_unhandled_exception_filter(u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[0xe06d_7363, 0xc000_0005]),
        Input::Of(&[3, 2]),
        Input::Of(&[
            0x1993_0520,
            0x1993_0521,
            0x1993_0522,
            0x0199_4000,
            0x1993_0523,
            0,
        ]),
    ])
    .setup(|e, case| {
        area(e);
        e.register(0x00ed_14b4, |e, _| {
            log(e, 0x14b4, 0);
            ret(0)
        });
        let (pointers, record) = (AREA + 0x800, AREA + 0x820);
        e.mem.set_u32(pointers, record);
        e.mem.set_u32(record, case.word(0));
        e.mem.set_u32(record + 0x10, case.word(1));
        e.mem.set_u32(record + 0x14, case.word(2));
        vec![pointers]
    })
    .run()
    .assert_same();
}

/// The heap `_calloc_impl` reaches, from the case's bits: bit 0 the small-block heap is active,
/// bit 1 its threshold is 0x3f8 (else 0), bit 2 `__sbh_alloc_block` answers a block, bit 3
/// `HeapAlloc` does, bit 4 `_newmode` is set, bit 5 `_callnewh` succeeds once. The lock's section
/// is set up, so `_lock(4)` only enters it.
fn calloc_heap(e: &mut Engine, bits: u32) {
    e.mem.set_u32(CONTROL, bits);
    e.mem
        .set_u32(0x0127_0948, if bits & 1 != 0 { 3 } else { 1 });
    e.mem
        .set_u32(0x0127_0938, if bits & 2 != 0 { 0x3f8 } else { 0 });
    e.mem.set_u32(0x0127_05bc, 0x0ee0_0000);
    e.mem.set_u32(0x0127_0730, bits >> 4 & 1);
    e.mem.set_u32(0x011c_28a8 + 8 * 4, AREA + 0xf00);
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00ed_ea12, |e, a| {
        log(e, 0xea12, a[0]);
        for i in 0..0x40 {
            e.mem.set_u8(HEAP + i, 0x5a);
        }
        ret(if e.mem.u32(CONTROL) & 4 != 0 { HEAP } else { 0 })
    });
    e.register(0x00ee_16de, |e, _| {
        log(e, 0x16de, 0);
        ret(0)
    });
    e.register(0x00fd_f1a0, |e, a| {
        for w in &a[..3] {
            log(e, 0xf1a0, *w);
        }
        ret(if e.mem.u32(CONTROL) & 8 != 0 {
            HEAP + 0x100
        } else {
            0
        })
    });
    e.register(0x00ed_e20b, |e, a| {
        log(e, 0xe20b, a[0]);
        let n = e.mem.u32(COUNT);
        e.mem.set_u32(COUNT, n + 1);
        ret(u32::from(e.mem.u32(CONTROL) & 0x20 != 0 && n == 0))
    });
}

#[test]
fn calloc_impl() {
    Diff::new(entry!(0x00ee_15e2, misc6::calloc_impl(u32, u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[3, 0, 1, 0x1000_0000, 0xffff_ffff]),
            Input::Of(&[4, 0, 0x10, 0x10_0000, 0xffff_ffff]),
            Input::Of(&[AREA + 0x900, 0]),
            Input::Of(&[0xf, 0xb, 0x7, 0x3, 0x8, 0, 0x30, 0x10, 0x3b]),
        ])
        .setup(|e, case| {
            area(e);
            calloc_heap(e, case.word(3));
            e.mem.set_u32(AREA + 0x900, 0x1234);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The command lines `_wincmdln` and `parse_cmdline` are given: plain, the name quoted with a
/// blank in it, quotes and backslashes in the arguments, a lead byte with a blank as its second
/// byte, tabs, only a name, empty, and blanks after the name.
const COMMAND_LINES: &[&[u8]] = &[
    b"prog.exe  one two",
    b"\"C:\\a b\\p.exe\" x \"y z\"",
    b"p a\\\\\"b c\\\"d e\\\\f \"g\"\"h\" \\\\\\\"",
    b"\x81\x20name\x81 \x81\x22x\x81",
    b"p\t\ta\tb\t",
    b"prog.exe",
    b"",
    b"p   ",
    b"\"unclosed name",
];
const LINE_INDEX: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];
const LINE: u32 = AREA + 0xa00;

/// The multibyte stand-ins: `___initmbctable` logs, `_ismbblead` takes 0x81 for a lead byte.
fn multibyte(e: &mut Engine, initialized: u32) {
    e.mem.set_u32(0x0127_1a90, initialized);
    e.register(0x00ed_417e, |e, _| {
        log(e, 0x417e, 0);
        ret(0)
    });
    e.register(0x00ed_5c8d, |e, a| {
        log(e, 0x5c8d, a[0]);
        ret(u32::from(a[0] & 0xff == 0x81))
    });
}

fn command_line(e: &mut Engine, n: u32) -> u32 {
    let text = COMMAND_LINES[n as usize];
    e.mem.write(LINE, text);
    e.mem.set_u8(LINE + text.len() as u32, 0);
    LINE
}

/// Each command line, a null `_acmdln` (the empty text), the table set up or not.
#[test]
fn wincmdln() {
    Diff::new(entry!(0x00ed_d655, misc6::wincmdln() -> u32))
        .by_address()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), Input::Flag])
        .setup(|e, case| {
            area(e);
            e.map(0x0101_1000, 0x1000);
            e.mem.set_u8(0x0101_1584, 0);
            multibyte(e, case.word(1));
            let n = case.word(0);
            let line = if n == 9 { 0 } else { command_line(e, n) };
            e.mem.set_u32(0x0127_1a98, line);
            vec![]
        })
        .run()
        .assert_same();
}

/// Each command line, counted only (null outputs), into the table and buffer, or into the buffer
/// alone.
#[test]
fn parse_cmdline() {
    Diff::new(entry!(
        0x00ed_d792,
        misc6::parse_cmdline(u32, u32, u32, u32, u32)
    ))
    .by_address()
    .inputs(&[Input::Of(LINE_INDEX), Input::Of(&[1, 0, 2])])
    .setup(|e, case| {
        area(e);
        multibyte(e, 1);
        let line = command_line(e, case.word(0));
        let (counts, argv, text) = (AREA + 0xb00, AREA + 0xb10, AREA + 0xb80);
        let (argv, text) = match case.word(1) {
            0 => (0, 0),
            1 => (argv, text),
            _ => (0, text),
        };
        vec![line, counts, argv, text, counts + 4]
    })
    .run()
    .assert_same();
}

/// The environment blocks `_setenvp` is given (the third with `=` texts to skip), and the copies
/// `_calloc_crt` refuses: none, the table, the second text.
const ENVIRONMENTS: &[&[u8]] = &[b"A=1\0", b"\0", b"A=1\0=C:=C:\\x\0BB=22\0=D:=y\0CCC=\0"];

/// `_calloc_crt` hands out the bump heap, failing at the call the case's word says (0 never);
/// `free` logs.
fn bump_heap(e: &mut Engine, failing: u32) {
    e.mem.set_u32(CONTROL, failing);
    e.mem.set_u32(COUNT, 0);
    e.mem.set_u32(HEAP_TOP, HEAP);
    e.register(0x00ed_0d24, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d25, a[1]);
        let n = e.mem.u32(COUNT) + 1;
        e.mem.set_u32(COUNT, n);
        if e.mem.u32(CONTROL) == n {
            return ret(0);
        }
        let at = e.mem.u32(HEAP_TOP);
        let size = a[0] * a[1];
        for i in 0..size {
            e.mem.set_u8(at + i, 0);
        }
        e.mem.set_u32(HEAP_TOP, (at + size + 3) & !3);
        ret(at)
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
}

#[test]
fn setenvp() {
    Diff::new(entry!(0x00ed_d6b4, misc6::setenvp() -> i32))
        .by_address()
        .inputs(&[Input::Of(&[2, 0, 1, 3]), Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            area(e);
            multibyte(e, case.word(2));
            bump_heap(e, case.word(1));
            let block = AREA + 0xa00;
            let n = case.word(0);
            if n < 3 {
                e.mem.write(block, ENVIRONMENTS[n as usize]);
                e.mem
                    .set_u8(block + ENVIRONMENTS[n as usize].len() as u32, 0);
            }
            e.mem.set_u32(0x0126_fdac, if n == 3 { 0 } else { block });
            vec![]
        })
        .run()
        .assert_same();
}
