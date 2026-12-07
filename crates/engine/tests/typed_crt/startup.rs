//! The start-up of the heap, handle and stream tables (`engine_typed::crt::startup`), each against
//! its translation.
//!
//! What stands in, besides the family's [`world`], each logging its words and answering what the
//! case put in [`CTRL`]: `HeapCreate`, `GetStartupInfoA` (the handles a parent passed, from the
//! case), `__calloc_crt` (blocks of [`BLOCKS`] in turn, failing on the call the case names),
//! `GetStdHandle`, `GetFileType` (by handle), `SetHandleCount` and
//! `InitializeCriticalSectionAndSpinCount`, which the family's `__crtInitCritSecAndSpinCount` calls.

use super::*;
use engine_typed::crt::startup;

/// This file's page: the control words and the handles a parent passed.
const OWN: u32 = 0x050c_0000;
/// The stand-ins' control words: `HeapCreate`'s answer, the `__calloc_crt` call that fails (1 the
/// first, 0 none) and the count of calls so far, `GetStdHandle`'s answer and whether a lock's set-up
/// works.
const CTRL: u32 = OWN;
const HEAP_ANSWER: u32 = CTRL;
const CALLOC_FAILS: u32 = CTRL + 4;
const CALLOC_CALLS: u32 = CTRL + 8;
const STD_HANDLE: u32 = CTRL + 0xc;
const LOCK_WORKS: u32 = CTRL + 0x10;
/// The handles a parent passed (`lpReserved2`): a count, the `osfile` bytes, the handles.
const PASSED: u32 = OWN + 0x1000;
/// Where `__calloc_crt`'s blocks come from, 0x800 bytes each.
const BLOCKS: u32 = 0x0540_0000;

/// `__pioinfo`, `_nhandle`, `_nstream`, `__piob` and `__active_heap`.
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const NSTREAM: u32 = 0x0127_1a80;

/// The family's world, this file's pages and the stand-ins.
fn startup_world(e: &mut Engine) {
    world(e);
    e.map(OWN, 0x4000);
    e.map(0x0127_1000, 0x1000);
    e.map(BLOCKS, 0x2_2000);
    e.mem.set_u32(LOCK_WORKS, 1);
    e.register(0x00fd_f254, |e, a| {
        for w in a {
            log(e, 0xf254, *w);
        }
        ret(e.mem.u32(HEAP_ANSWER))
    });
    e.register(0x00ed_0d24, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d24, a[1]);
        let n = e.mem.u32(CALLOC_CALLS) + 1;
        e.mem.set_u32(CALLOC_CALLS, n);
        ret(if n == e.mem.u32(CALLOC_FAILS) {
            0
        } else {
            BLOCKS + 0x800 * (n - 1)
        })
    });
    e.register(0x00fd_f1e0, |e, a| {
        log(e, 0xf1e0, a[0]);
        ret(e.mem.u32(STD_HANDLE))
    });
    e.register(0x00fd_f200, |e, a| {
        log(e, 0xf200, a[0]);
        ret(match a[0] {
            0x100 => 2,
            0x200 => 3,
            0x300 | 0x10 => 1,
            0x12 => 0x103,
            _ => 0,
        })
    });
    e.register(0x00fd_f1fc, |e, a| {
        log(e, 0xf1fc, a[0]);
        ret(a[0])
    });
    e.register(0x00fd_f130, |e, a| {
        log(e, 0xf130, a[0]);
        log(e, 0xf130, a[1]);
        ret(e.mem.u32(LOCK_WORKS))
    });
}

/// `HeapCreate` answering a heap or none, for each flag.
#[test]
fn heap_init() {
    Diff::new(entry!(0x00ed_db6a, startup::heap_init(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x0e50_0000, 0])])
        .setup(|e, case| {
            startup_world(e);
            e.mem.set_u32(HEAP_ANSWER, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The table is empty: nothing runs.
#[test]
fn rtc_initialize() {
    Diff::new(entry!(0x00ed_db1e, startup::rtc_initialize()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            startup_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The handles a parent passed for a shape: none (no count), a count with no table, four (open,
/// open as a pipe, no handle, closed), 0x30 (a second block), and 0x900 (cut to 0x800).
fn pass_handles(e: &mut Engine, shape: u32) {
    let count = match shape {
        0 | 1 => 0,
        2 => 4,
        3 => 0x30,
        _ => 0x900,
    };
    let info_bytes: u16 = if shape == 0 { 0 } else { 0x40 };
    let table = if shape == 1 { 0 } else { PASSED };
    e.mem.set_u32(PASSED, count);
    let flags = PASSED + 4;
    let handles = flags + count;
    for (i, (flag, handle)) in [
        (1u8, 0x10u32),
        (9, 0x11),
        (1, 0xffff_ffff),
        (0, 0x12),
        (1, 0x12),
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u8(flags + i as u32, flag);
        e.mem.set_u32(handles + 4 * i as u32, handle);
    }
    e.register_double(0x00fd_f190, move |e, a| {
        log(e, 0xf190, 0);
        e.mem.set_u16(a[0] + 0x32, info_bytes);
        e.mem.set_u32(a[0] + 0x34, table);
        ret(0)
    });
}

/// Each shape of passed handles, with every allocation working or the first or the second failing,
/// each standard handle `GetStdHandle` may answer (none, -1, a character device, a pipe, a disk
/// file, one of no known type, a pipe with bits above the type's low byte), and locks that set up
/// or don't.
#[test]
fn ioinit() {
    Diff::new(entry!(0x00ed_7e18, startup::ioinit() -> i32))
        .common()
        .max_cases(240)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0xffff_ffff, 0x100, 0x200, 0x300, 0x400, 0x12]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            startup_world(e);
            pass_handles(e, case.word(0));
            e.mem.set_u32(CALLOC_FAILS, case.word(1));
            e.mem.set_u32(STD_HANDLE, case.word(2));
            e.mem.set_u32(LOCK_WORKS, case.word(3));
            vec![]
        })
        .run()
        .assert_same();
}

/// Each `_nstream` (none, below 20, 20, more, negative), the allocations working, the first
/// failing or both, and the standard handles as `_ioinit` may leave them (-1, -2, 0, a handle).
#[test]
fn initstdio() {
    Diff::new(entry!(0x00ec_df4a, startup::initstdio() -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 5, 0x14, 0x40, 0xffff_fff0]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0xffff_ffff, 0xffff_fffe, 0, 0x44]),
        ])
        .setup(|e, case| {
            startup_world(e);
            e.mem.set_u32(NSTREAM, case.word(0));
            e.mem.set_u32(CALLOC_FAILS, case.word(1));
            if case.word(1) == 2 {
                e.register(0x00ed_0d24, |e, a| {
                    log(e, 0x0d24, a[0]);
                    ret(0)
                });
            }
            let block = OWN + 0x2000;
            e.mem.set_u32(PIOINFO, block);
            e.mem.set_u32(NHANDLE, 0x20);
            for (i, handle) in [case.word(2), 0x45, 0xffff_fffe].into_iter().enumerate() {
                e.mem.set_u32(block + 0x40 * i as u32, handle);
            }
            vec![]
        })
        .run()
        .assert_same();
}
