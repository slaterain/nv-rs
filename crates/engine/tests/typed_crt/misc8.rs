//! `__init_ctype`, the entry point, the exception filters and `std::bad_exception`'s copy
//! (`engine_typed::crt::misc8`), each against its translation.
//!
//! What stands in, each logging its words: for `__init_ctype` the heap's `_malloc_crt`,
//! `_calloc_crt` and `free`, `__getlocaleinfo`, `GetCPInfo`, `__crtGetStringTypeA`,
//! `__crtLCMapStringA` and `InterlockedDecrement`; for `_WinMainCRTStartup` the cookie's set-up and
//! `__tmainCRTStartup`; for `__XcptFilter` the signal handler. Some of those are the family's or
//! another batch's, so those tests name no family ([`Common::by_address`]). `std::exception`'s copy
//! runs as it is.

use super::*;
use engine_typed::crt::misc8;

const AREA: u32 = 0x0509_0000;
const CONTROL: u32 = AREA + 0xff0;
const COUNT: u32 = AREA + 0xff4;
const HEAP_TOP: u32 = AREA + 0xff8;
/// The signal handler `__XcptFilter` calls.
const HANDLER: u32 = 0x0400_0000;

fn area(e: &mut Engine) {
    world(e);
    e.map(AREA, 0x1000);
}

/// What `__init_ctype` reaches, from the case's control word: bits 0-3 the allocation that fails
/// (counted from 1, 0 none), bit 4 `__getlocaleinfo` fails, bit 5 `GetCPInfo` does, bit 6
/// `__crtGetStringTypeA` does, bits 8-9 the `__crtLCMapStringA` call that fails (counted from 1),
/// bits 12-14 the code page's kind: one byte a character, two with lead ranges, two with a range
/// whose low end is above its high, six bytes a character.
fn ctype_world(e: &mut Engine, control: u32) {
    e.mem.set_u32(CONTROL, control);
    e.mem.set_u32(COUNT, 0);
    e.mem.set_u32(HEAP_TOP, AREA + 0x200);
    fn hand_out(e: &mut Engine, size: u32) -> Ret {
        let n = e.mem.u32(COUNT) + 1;
        e.mem.set_u32(COUNT, n);
        if e.mem.u32(CONTROL) & 0xf == n {
            return ret(0);
        }
        let at = e.mem.u32(HEAP_TOP);
        for i in 0..size {
            e.mem.set_u8(at + i, 0);
        }
        e.mem.set_u32(HEAP_TOP, at + ((size + 3) & !3));
        ret(at)
    }
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        hand_out(e, a[0])
    });
    e.register(0x00ed_0d24, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d25, a[1]);
        hand_out(e, a[0] * a[1])
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    e.register(0x00ed_2af0, |e, a| {
        for w in &a[1..5] {
            log(e, 0x2af0, *w);
        }
        e.mem.set_u32(a[4], 0x3a4);
        ret(e.mem.u32(CONTROL) >> 4 & 1)
    });
    e.register(0x00fd_f1d8, |e, a| {
        log(e, 0xf1d8, a[0]);
        let control = e.mem.u32(CONTROL);
        let info = a[1];
        let (max, ranges): (u32, &[u8]) = match control >> 12 & 7 {
            0 => (1, &[]),
            1 => (2, &[0x81, 0x9f, 0xe0, 0xfc]),
            2 => (2, &[0x90, 0x80, 0xa0, 0xa1]),
            _ => (6, &[0x81, 0x9f]),
        };
        e.mem.set_u32(info, max);
        e.mem.set_u16(info + 4, 0x3f);
        for i in 0..12 {
            e.mem
                .set_u8(info + 6 + i, ranges.get(i as usize).copied().unwrap_or(0));
        }
        ret(u32::from(control & 0x20 == 0))
    });
    e.register(0x00ee_13a3, |e, a| {
        for w in &a[1..8] {
            log(e, 0x13a3, *w);
        }
        for i in 0..a[3] {
            e.mem
                .set_u16(a[4] + 2 * i, 0x100 + u32::from(e.mem.u8(a[2] + i)) as u16);
        }
        ret(u32::from(e.mem.u32(CONTROL) & 0x40 == 0))
    });
    e.register(0x00ed_0883, |e, a| {
        for w in &a[..9] {
            log(e, 0x0883, *w);
        }
        let n = e.mem.u32(COUNT + 8) + 1;
        e.mem.set_u32(COUNT + 8, n);
        for i in 0..a[4] {
            let c = e.mem.u8(a[3] + i);
            e.mem.set_u8(a[5] + i, c ^ (a[2] >> 4) as u8);
        }
        ret(u32::from(e.mem.u32(CONTROL) >> 8 & 3 != n))
    });
    e.register(0x00fd_f1c4, |e, a| {
        log(e, 0xf1c4, a[0]);
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// The C locale (no handle) and another; the code page known or read; the stand-ins' failures and
/// the code page's kinds ([`ctype_world`]); the old tables' count (none, one that reaches 0, one
/// that stays).
#[test]
fn init_ctype() {
    Diff::new(entry!(0x00ed_08f1, misc8::init_ctype(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[0x4e4, 0]),
            Input::Of(&[
                0x1000, 0, 0x2000, 0x3000, 0x10, 1, 2, 5, 0x20, 0x40, 0x100, 0x200, 0x1040,
            ]),
            Input::Of(&[1, 0, 2]),
        ])
        .setup(|e, case| {
            area(e);
            let info = AREA + 0x100;
            e.mem.set_u32(info + 0x14, case.word(0));
            e.mem.set_u32(info + 4, case.word(1));
            e.mem.set_u32(info + 0x30, 0x0411);
            ctype_world(e, case.word(2));
            let count = AREA + 0x1f0;
            e.mem.set_u32(count, case.word(3));
            e.mem
                .set_u32(info + 0xc0, if case.word(3) == 0 { 0 } else { count });
            e.mem.set_u32(info + 0xc4, 0x0c40_00fe);
            e.mem.set_u32(info + 0xcc, 0x0cc0_0080);
            e.mem.set_u32(info + 0xd0, 0x0cd0_0080);
            vec![info]
        })
        .run()
        .assert_same();
}

#[test]
fn tmain_crt_startup_filter() {
    Diff::new(entry!(0x00ec_c4c2, misc8::tmain_crt_startup_filter() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            area(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn build_catch_object_filter() {
    Diff::new(entry!(0x00ec_e9e5, misc8::build_catch_object_filter() -> u32))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            area(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The cookie's set-up (the family's) and `__tmainCRTStartup` stand in: the order and the answer.
#[test]
fn win_main_crt_startup() {
    Diff::new(entry!(0x00ec_c4db, misc8::win_main_crt_startup() -> u32))
        .by_address()
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            area(e);
            e.mem.set_u32(CONTROL, case.word(0));
            e.register(0x00ed_db9a, |e, _| {
                log(e, 0xdb9a, 0);
                ret(0x77)
            });
            e.register(0x00ec_c35d, |e, _| {
                log(e, 0xc35d, 0);
                ret(e.mem.u32(CONTROL))
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_unwind_to_state_finally() {
    Diff::new(entry!(0x00ec_e490, misc8::frame_unwind_to_state_finally()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 5, 0x8000_0000])])
        .setup(|e, case| {
            area(e);
            e.mem.set_u32(PTD + 0x90, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// The code, the parameter count, the magic numbers and the throw information (none: a rethrow).
#[test]
fn ex_filter_rethrow() {
    Diff::new(entry!(0x00ec_e4ab, misc8::ex_filter_rethrow(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0xe06d_7363, 0xc000_0005]),
            Input::Of(&[3, 4]),
            Input::Of(&[
                0x1993_0520,
                0x1993_0521,
                0x1993_0522,
                0x1993_051f,
                0x1993_0523,
            ]),
            Input::Of(&[0, 0x0040_1000]),
        ])
        .setup(|e, case| {
            area(e);
            let (pointers, record) = (AREA + 0x100, AREA + 0x120);
            e.mem.set_u32(pointers, record);
            e.mem.set_u32(record, case.word(0));
            e.mem.set_u32(record + 0x10, case.word(1));
            e.mem.set_u32(record + 0x14, case.word(2));
            e.mem.set_u32(record + 0x1c, case.word(3));
            vec![pointers]
        })
        .run()
        .assert_same();
}

/// The copy of an exception whose text it borrows (`std::exception`'s copy runs as it is).
#[test]
fn bad_exception_copy() {
    Diff::new(entry!(0x00ec_ee9b, misc8::bad_exception_copy(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[PAGE + 0x10, 0])])
        .setup(|e, case| {
            area(e);
            let (this, other) = (AREA + 0x100, AREA + 0x120);
            e.mem.set_u32(other, 0x010f_20a8);
            e.mem.set_u32(other + 4, case.word(0));
            e.mem.set_u32(other + 8, 0);
            for i in 0..3 {
                e.mem.set_u32(this + 4 * i, 0x5a5a_5a5a);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The action table: an access violation (signal 11) and eight floating-point codes (signal 8; each
/// of the seven `__XcptFilter` keeps an `_FPE_` code for, then one it keeps none for), the
/// floating-point entries from index 1.
const ACTIONS: &[(u32, u32)] = &[
    (0xc000_0005, 11),
    (0xc000_008e, 8),
    (0xc000_0090, 8),
    (0xc000_0091, 8),
    (0xc000_0093, 8),
    (0xc000_008d, 8),
    (0xc000_008f, 8),
    (0xc000_0092, 8),
    (0xc000_0094, 8),
];

/// The code (each entry's, and one the table lacks), the matched entry's action (default, `SIG_DIE`,
/// `SIG_IGN`, a handler), the floating-point entries' count, and thread data or none.
#[test]
fn xcpt_filter() {
    Diff::new(entry!(0x00ed_d4f5, misc8::xcpt_filter(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[HANDLER, 0, 5, 1]),
            Input::Of(&[3, 0, 8]),
            Input::Flag,
        ])
        .setup(|e, case| {
            area(e);
            if case.word(3) != 0 {
                thread_data(e, 0);
            }
            e.register(HANDLER, |e, a| {
                log(e, 0x4004, a.len() as u32);
                for (i, word) in a.iter().enumerate() {
                    log(e, 0x4000 + i as u32, *word);
                }
                log(e, 0x4002, e.mem.u32(PTD + 0x60));
                log(e, 0x4003, e.mem.u32(PTD + 0x64));
                ret(0)
            });
            let table = AREA + 0x100;
            for (i, (code, signal)) in ACTIONS.iter().enumerate() {
                let entry = table + 0xc * i as u32;
                e.mem.set_u32(entry, *code);
                e.mem.set_u32(entry + 4, *signal);
                e.mem.set_u32(entry + 8, HANDLER);
            }
            let k = case.word(0);
            if (k as usize) < ACTIONS.len() {
                e.mem.set_u32(table + 0xc * k + 8, case.word(1));
            }
            e.mem.set_u32(PTD + 0x5c, table);
            e.mem.set_u32(PTD + 0x60, 0x0600_0000);
            e.mem.set_u32(PTD + 0x64, 0x99);
            e.mem.set_u32(0x011c_289c, ACTIONS.len() as u32);
            e.mem.set_u32(0x011c_2890, 1);
            e.mem.set_u32(0x011c_2894, case.word(2));
            let code = ACTIONS.get(k as usize).map_or(0x1234_5678, |a| a.0);
            vec![code, AREA + 0x300]
        })
        .run()
        .assert_same();
}
