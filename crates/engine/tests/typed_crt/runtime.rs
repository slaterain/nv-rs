//! The start-up, exit, error and heap routines (`engine_typed::crt::runtime`), each against its
//! translation.
//!
//! What stands in, besides the family's [`world`]: `EncodePointer` and `DecodePointer` (the thread
//! block's, and `KERNEL32.DLL`'s without one), which the family's `__encode_pointer` and
//! `__decode_pointer` find (each XORs a key, so `__encoded_null` answers the key), `_msize`,
//! `__realloc_crt`, `GetStdHandle` (no handle for `_amsg_exit`'s message), the
//! critical sections, the exit routines, `GetSystemTimeAsFileTime` and the handlers the exit path
//! runs, each answering what the case put in [`CONTROL`] and logging its words. The `errtable` is
//! the test's own, with rows inside the ranges the code maps without it.

use super::sbh::lock_world;
use super::*;
use engine_typed::crt::runtime;

/// What `__encode_pointer` XORs a pointer with.
const KEY: u32 = 0x5a5a_a5a5;
/// The words the stand-ins answer from, as the case set them.
const CONTROL: u32 = 0x0506_0000;
/// A page for the tables and arrays the routines walk.
const TABLE: u32 = 0x0508_0000;
/// The block `__realloc_crt` answers.
const GROWN: u32 = TABLE + 0x200;
/// A stack for the probe: eight pages, with nothing mapped below.
const STACK: u32 = 0x0510_0000;

/// Stand-ins called by address: a destructor, the exit routine `_amsg_exit` decodes,
/// `GetSystemTimeAsFileTime`, and the exit handlers (one never registered, one that stops, one that
/// registers another, one that moves the table's start up a word, one that moves the table).
const DESTRUCTOR: u32 = 0x0400_0000;
const EXIT_ROUTINE: u32 = 0x0400_0004;
const SYSTEM_TIME: u32 = 0x0400_0008;
const HANDLER_A: u32 = 0x0400_0010;
const HANDLER_B: u32 = 0x0400_0020;
const HANDLER_C: u32 = 0x0400_0030;
const HANDLER_OPEN: u32 = 0x0400_0040;
const HANDLER_STOP: u32 = 0x0400_0050;
const HANDLER_GROW: u32 = 0x0400_0060;
const HANDLER_SHIFT: u32 = 0x0400_0070;
const HANDLER_MOVE: u32 = 0x0400_0080;
/// `KERNEL32.DLL`'s `EncodePointer` and `DecodePointer`.
const ENCODE: u32 = 0x0400_0100;
const DECODE: u32 = 0x0400_0110;

/// The exit table's encoded start and end, and the exit path's words.
const ONEXIT_BEGIN: u32 = 0x0127_1a8c;
const ONEXIT_END: u32 = 0x0127_1a88;
const EXIT_DONE: u32 = 0x0126_fde8;

/// The encoded pointers: `__encode_pointer`, `__decode_pointer` and `__encoded_null` run as the
/// family's. The thread block caches [`ENCODE`] and [`DECODE`] as its `EncodePointer` and
/// `DecodePointer` (+0x1F8, +0x1FC); with no block they find `KERNEL32.DLL`'s, the same two (by
/// the names' addresses).
fn pointers(e: &mut Engine) {
    e.mem.set_u32(PTD + 0x1f8, ENCODE);
    e.mem.set_u32(PTD + 0x1fc, DECODE);
    e.register(0x00fd_f0ac, |e, a| {
        log(e, 0xf0ac, a[1]);
        ret(match a[1] {
            0x010f_29d8 => ENCODE,
            0x010f_2a04 => DECODE,
            _ => 0,
        })
    });
    e.register(ENCODE, |e, a| {
        log(e, 0x0f17, a[0]);
        ret(a[0] ^ KEY)
    });
    e.register(DECODE, |e, a| {
        log(e, 0x0f92, a[0]);
        ret(a[0] ^ KEY)
    });
}

/// The family's world, the encoded pointers, and the pages this file's routines use.
fn runtime_world(e: &mut Engine) {
    world(e);
    pointers(e);
    e.map(CONTROL, 0x1000);
    e.map(TABLE, 0x1000);
    e.map(0x0127_1000, 0x1000);
    e.map(0x0101_1000, 0x1000);
}

#[test]
fn operator_new() {
    Diff::new(entry!(0x0040_1000, crt_a::operator_new(u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x10, 0x1000])])
        .setup(|e, case| {
            runtime_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Each count (a negative one runs nothing) and element size; the destructor logs its `this`.
#[test]
fn eh_vector_destructor_iterator() {
    Diff::new(entry!(
        0x00ec_5fce,
        runtime::eh_vector_destructor_iterator(Ptr, u32, i32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 4, 0x10]), Input::Of(&[0xffff_ffff, 0, 1, 3])])
    .setup(|e, case| {
        runtime_world(e);
        e.register(DESTRUCTOR, |e, a| {
            log(e, 0xd70, a[0]);
            ret(0)
        });
        vec![OUT, case.word(0), case.word(1), DESTRUCTOR]
    })
    .run()
    .assert_same();
}

/// The table's (start, end) shapes `__onexit_nolock` is given: empty, three words, four, 0x3ff
/// (more than a grow of 0x800 bytes holds), the end below the start, a byte count whose next word
/// wraps, and counts near 2^32 that only a wrapped grow would hold.
const ONEXIT_SHAPES: &[(u32, u32)] = &[
    (TABLE, TABLE),
    (TABLE, TABLE + 0xc),
    (TABLE, TABLE + 0x10),
    (TABLE, TABLE + 0xffc),
    (TABLE + 8, TABLE),
    (0, 0xffff_fffc),
    (0, 0xffff_fff8),
    (0, 0xffff_fff0),
];

/// `_msize` answers [`CONTROL`]`+8`; `__realloc_crt` answers [`GROWN`] on its first call in mode 0,
/// on its second in mode 1, never in mode 2, and when it answers it copies the old block there as
/// `realloc` does: the smaller of the old size and the new, at most a page (the old blocks here sit
/// in [`TABLE`]; the overlap of a large one with [`GROWN`] copies as `memmove` would).
fn onexit_heap(e: &mut Engine, size: u32, mode: u32) {
    e.mem.set_u32(CONTROL, mode);
    e.mem.set_u32(CONTROL + 8, size);
    e.register(0x00ec_d31f, |e, a| {
        log(e, 0xd31f, a[0]);
        ret(e.mem.u32(CONTROL + 8))
    });
    e.register(0x00ed_0d70, |e, a| {
        log(e, 0x0d70, a[0]);
        log(e, 0x0d70, a[1]);
        let n = e.mem.u32(CONTROL + 4);
        e.mem.set_u32(CONTROL + 4, n + 1);
        let mode = e.mem.u32(CONTROL);
        let grown = (mode == 0 && n == 0) || (mode == 1 && n == 1);
        if !grown {
            return ret(0);
        }
        let kept = e.mem.u32(CONTROL + 8).min(a[1]).min(0x1000);
        if a[0] != 0 && kept != 0 {
            let old = e.mem.bytes(a[0], kept);
            e.mem.write(GROWN, &old);
        }
        ret(GROWN)
    });
}

/// The inputs of a test of the table: each of [`ONEXIT_SHAPES`], the size `_msize` answers and
/// how `__realloc_crt` answers ([`onexit_heap`]).
pub(super) const ONEXIT_INPUTS: [Input; 3] = [
    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    Input::Of(&[0, 0x10, 0xc00, 0x1000, 0xffff_f900, 0xffff_fff0]),
    Input::Of(&[0, 1, 2]),
];

/// The family's world and the exit table of a case of [`ONEXIT_INPUTS`].
pub(super) fn onexit_world(e: &mut Engine, case: &Case) {
    onexit_table(e, case.word(0), case.word(1), case.word(2));
}

/// The family's world and the exit table: [`ONEXIT_SHAPES`]`[shape]`, a table in [`TABLE`] holding
/// its handlers (distinct encoded words), `_msize` answering `size` and `__realloc_crt` answering
/// as `mode` says ([`onexit_heap`]).
fn onexit_table(e: &mut Engine, shape: u32, size: u32, mode: u32) {
    runtime_world(e);
    e.map(TABLE, 0x2000);
    let (begin, end) = ONEXIT_SHAPES[shape as usize];
    if begin == TABLE {
        for at in (begin..end).step_by(4) {
            e.mem.set_u32(at, (HANDLER_A + (at - begin)) ^ KEY);
        }
    }
    e.mem.set_u32(ONEXIT_BEGIN, begin ^ KEY);
    e.mem.set_u32(ONEXIT_END, end ^ KEY);
    onexit_heap(e, size, mode);
}

/// The function `__onexit` and `__onexit_nolock` are handed.
pub(super) const ONEXIT_FUNCTION: u32 = HANDLER_A;

/// Every shape against a block with room, one without (a grow by its size and one by 0x800, each
/// way the grow goes), and sizes whose grow wraps once or twice. A grow shows the table's handlers
/// kept where the new one is appended: four in a block of 0x10 bytes grow to 0x20 with the fifth
/// after them.
#[test]
fn onexit_nolock() {
    Diff::new(entry!(0x00ec_6468, runtime::onexit_nolock(u32) -> u32))
        .common()
        .inputs(&ONEXIT_INPUTS)
        .max_cases(200)
        .setup(|e, case| {
            onexit_world(e, case);
            vec![ONEXIT_FUNCTION]
        })
        .run()
        .assert_same();
}

/// A null function and another, handed to `__onexit` (the family's) over an empty table in a block
/// with room, which stores it, and over a table whose end is below its start, which answers 0.
/// The exit lock's section is set up ([`lock_world`]).
#[test]
fn atexit() {
    Diff::new(entry!(0x00ec_658f, runtime::atexit(Ptr) -> i32))
        .common()
        .inputs(&[Input::Of(&[0, HANDLER_A]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            onexit_table(e, case.word(1), 0x10, 2);
            lock_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// With a handler stored (it gets the five words) and without one (`00ed5bae` and
/// `__invoke_watson`).
#[test]
fn invalid_parameter() {
    Diff::new(entry!(
        0x00ec_7c30,
        runtime::fn_00ec7c30(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, HANDLER_A]), Input::Of(&[0, PAGE + 0x10])])
    .setup(|e, case| {
        runtime_world(e);
        e.register(HANDLER_A, |e, a| {
            for w in a {
                log(e, 0xa, *w);
            }
            ret(0)
        });
        e.mem.set_u32(0x0126_fd9c, case.word(0) ^ KEY);
        vec![case.word(1), PAGE + 0x20, PAGE + 0x30, 0x7b, 0]
    })
    .run()
    .assert_same();
}

/// `_invalid_parameter_noinfo`: the report with five zeros, to a handler or to Watson.
#[test]
fn invalid_parameter_noinfo() {
    Diff::new(entry!(0x00ec_7c56, runtime::invalid_parameter_noinfo()))
        .common()
        .inputs(&[Input::Of(&[0, HANDLER_A])])
        .setup(|e, case| {
            runtime_world(e);
            e.register(HANDLER_A, |e, a| {
                for w in a {
                    log(e, 0xa, *w);
                }
                ret(0)
            });
            e.mem.set_u32(0x0126_fd9c, case.word(0) ^ KEY);
            vec![]
        })
        .run()
        .assert_same();
}

/// The test's `errtable`: (Windows error, `errno`) rows, the first inside 0x13..0x24 and the last
/// inside 0xbc..0xca, so a hit there shows the table is read first.
fn error_table(e: &mut Engine) {
    for row in 0..0x2du32 {
        let code = match row {
            0 => 0x15,
            0x2c => 0xc0,
            _ => 0x300 + row,
        };
        e.mem.set_u32(0x011c_1758 + 8 * row, code);
        e.mem.set_u32(0x011c_175c + 8 * row, 0x40 + row);
    }
}

/// Table hits (its first, a middle and its last row) and each range's ends, inside and out.
const OS_ERRORS: &[u32] = &[
    0x15,
    0xc0,
    0x301,
    0x32b,
    0x13,
    0x24,
    0x12,
    0x25,
    0xbc,
    0xca,
    0xbb,
    0xcb,
    0,
    0xffff_ffff,
];

#[test]
fn get_errno_from_oserr() {
    Diff::new(entry!(
        0x00ec_85a1,
        runtime::get_errno_from_oserr(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(OS_ERRORS)])
    .setup(|e, case| {
        runtime_world(e);
        error_table(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

/// The thread's block, or the static word without one.
#[test]
fn doserrno() {
    Diff::new(entry!(0x00ec_85f6, runtime::doserrno() -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            runtime_world(e);
            if case.word(0) == 0 {
                thread_data(e, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// Both words stored, in the thread's block and in the static words.
#[test]
fn dosmaperr() {
    Diff::new(entry!(0x00ec_8609, crt_c::dosmaperr(u32)))
        .common()
        .inputs(&[Input::Of(OS_ERRORS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            runtime_world(e);
            error_table(e);
            if case.word(1) == 0 {
                thread_data(e, 0);
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Sizes within the frame's page, across one and several pages, to the stack's lowest byte (no read
/// below it), and past the mapped stack (the probe's read of the page below stops, as the exe's
/// would fault) or past address 0.
#[test]
fn alloca_probe() {
    Diff::new(entry!(0x00ec_8660, runtime::alloca_probe(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                0,
                4,
                0xfec,
                0x1000,
                0x2400,
                0x6ff0,
                0x7004,
                0x8000,
                0xffff_fff0,
            ]),
            Input::Of(&[STACK + 0x7ff0, STACK + 0x7004, STACK + 0x4000]),
        ])
        .expect_stops(|case| case.word(1).saturating_sub(case.word(0)) < STACK)
        .setup(|e, case| {
            runtime_world(e);
            e.map(STACK, 0x8000);
            e.mem.set_u32(case.word(1), 0x00ab_cdef);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// A null buffer, a heap block's and a stack block's.
#[test]
fn freea() {
    Diff::new(entry!(0x00ec_8e14, crt_e::freea(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0xdddd, 0xcccc])])
        .setup(|e, case| {
            runtime_world(e);
            if case.word(0) == 0 {
                return vec![0];
            }
            let block = e.mem.alloc_asked(0x20);
            e.mem.set_u32(block, case.word(0));
            vec![block + 8]
        })
        .run()
        .assert_same();
}

/// `FILETIME`s: one in 2026, the epoch, one before it (the sum wraps: -1), the last tick of the
/// largest second kept (0x793406fff) and the first of the next, and the largest.
const FILE_TIMES: &[u64] = &[
    0x01dd_5a1b_2c3d_4e5f,
    116_444_736_000_000_000,
    1,
    441_797_183_999_999_999,
    441_797_184_000_000_000,
    u64::MAX,
];

#[test]
fn time64() {
    Diff::new(entry!(0x00ec_adda, runtime::time64(Ptr) -> u64))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, OUT])])
        .setup(|e, case| {
            runtime_world(e);
            e.map(0x00fd_f000, 0x1000);
            e.mem.set_u32(0x00fd_f184, SYSTEM_TIME);
            e.mem.set_u64(CONTROL, FILE_TIMES[case.word(0) as usize]);
            e.register(SYSTEM_TIME, |e, a| {
                log(e, 0xf184, a[0]);
                let time = e.mem.u64(CONTROL);
                e.mem.set_u64(a[0], time);
                ret(0)
            });
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// The banner, the message and the decoded exit routine with 0xFF.
#[test]
fn amsg_exit() {
    Diff::new(entry!(0x00ec_cc55, runtime::amsg_exit(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0x1e, 0xff])])
        .setup(|e, case| {
            runtime_world(e);
            // The banner and the message run as the family's: a console program (`__app_type` 1)
            // whose message table is empty, so only message 0 is found, and `GetStdHandle` gives no
            // handle to write it to.
            e.mem.set_u32(0x011c_19b0, 1);
            e.register(0x00fd_f1e0, |e, a| {
                log(e, 0xf1e0, a[0]);
                ret(0)
            });
            e.register(EXIT_ROUTINE, |e, a| {
                log(e, 0xe417, a[0]);
                ret(0)
            });
            e.mem.set_u32(0x011c_19c0, EXIT_ROUTINE ^ KEY);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Both sides end in the same panic after `___crtCorExitProcess` and `ExitProcess`.
#[test]
fn crt_exit_process() {
    Diff::new(entry!(0x00ec_cca9, runtime::crt_exit_process(i32)))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0xffff_ffff])])
        .expect_stops(|_| true)
        .setup(|e, case| {
            runtime_world(e);
            // `___crtCorExitProcess` runs as the family's: `GetModuleHandleW` finds no
            // `mscoree.dll`.
            e.register(0x00fd_f198, |e, a| {
                log(e, 0xf198, a[0]);
                ret(0)
            });
            e.register(0x00fd_f0ec, |e, a| {
                log(e, 0xf0ec, a[0]);
                ret(0)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `_lock` and `_unlock` (`00eddf39`, `00edde5f`, cdecl, the lock's number), and
/// `___crtExitProcess` (`00eccca9`, cdecl, the exit code).
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
const CRT_EXIT_PROCESS: u32 = 0x00ec_cca9;

/// The exit tables of a case: the exit functions (`table`: none, five with an encoded null, one
/// never registered and one that stops, three whose middle one registers another, three whose
/// middle one moves the start up a word and leaves the end, three whose middle one copies the table
/// to [`GROWN`] with the end at the same offset, or an empty table), the pre-terminators (one, a
/// null, one never registered), the terminators' one slot (`terminator`, 0 as in the exe), and
/// whether an earlier exit finished. Lock 8 has a section, and the critical sections `_lock` and
/// `_unlock` would enter and leave log their words.
pub(super) fn exit_world(e: &mut Engine, table: u32, terminator: u32, done: u32) {
    runtime_world(e);
    // Lock 8's section, and the critical sections `_lock` and `_unlock` (the family's) would
    // enter and leave.
    e.mem.set_u32(0x011c_28a8 + 8 * 8, CONTROL + 0x100);
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xdf39, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xde5f, a[0]);
        ret(0)
    });
    for handler in [HANDLER_A, HANDLER_B, HANDLER_C] {
        e.register(handler, |e, _| {
            let tag = e.mem.u32(CONTROL + 0x10);
            e.mem.set_u32(CONTROL + 0x10, tag + 1);
            log(e, 0xe0, tag);
            ret(0)
        });
    }
    e.register(HANDLER_STOP, |e, _| {
        log(e, 0xe1, 0);
        panic!("the exit handler stopped");
    });
    e.register(HANDLER_GROW, |e, _| {
        log(e, 0xe2, 0);
        let end = e.mem.u32(ONEXIT_END) ^ KEY;
        e.mem.set_u32(end, HANDLER_C ^ KEY);
        e.mem.set_u32(ONEXIT_END, (end + 4) ^ KEY);
        ret(0)
    });
    e.register(HANDLER_SHIFT, |e, _| {
        log(e, 0xe3, 0);
        let begin = e.mem.u32(ONEXIT_BEGIN) ^ KEY;
        e.mem.set_u32(ONEXIT_BEGIN, (begin + 4) ^ KEY);
        ret(0)
    });
    e.register(HANDLER_MOVE, |e, _| {
        log(e, 0xe4, 0);
        let begin = e.mem.u32(ONEXIT_BEGIN) ^ KEY;
        let end = e.mem.u32(ONEXIT_END) ^ KEY;
        for at in (begin..end).step_by(4) {
            let word = e.mem.u32(at);
            e.mem.set_u32(GROWN + (at - begin), word);
        }
        e.mem.set_u32(ONEXIT_BEGIN, GROWN ^ KEY);
        e.mem.set_u32(ONEXIT_END, (GROWN + (end - begin)) ^ KEY);
        ret(0)
    });
    let functions: &[u32] = match table {
        1 => &[HANDLER_A, 0, HANDLER_OPEN, HANDLER_STOP, HANDLER_B],
        2 => &[HANDLER_A, HANDLER_GROW, HANDLER_B],
        3 => &[HANDLER_A, HANDLER_SHIFT, HANDLER_B],
        4 => &[HANDLER_A, HANDLER_MOVE, HANDLER_B],
        _ => &[],
    };
    for (i, f) in functions.iter().enumerate() {
        e.mem.set_u32(TABLE + 4 * i as u32, f ^ KEY);
    }
    let begin = if table == 0 { 0 } else { TABLE };
    e.mem.set_u32(ONEXIT_BEGIN, begin ^ KEY);
    e.mem
        .set_u32(ONEXIT_END, (TABLE + 4 * functions.len() as u32) ^ KEY);
    for (i, f) in [HANDLER_B, 0, HANDLER_OPEN].iter().enumerate() {
        e.mem.set_u32(0x0101_13f4 + 4 * i as u32, *f);
    }
    e.mem.set_u32(0x0101_1404, terminator);
    e.mem.set_u32(EXIT_DONE, done);
}

/// Every table, with a terminator or none, quick or not, returning to the caller or not (0x100: a
/// nonzero word whose low byte, the one stored, is 0), after a finished exit or not.
#[test]
fn doexit() {
    Diff::new(entry!(0x00ec_cd99, runtime::doexit(i32, i32, i32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[HANDLER_C, 0]),
        ])
        .max_cases(300)
        .setup(|e, case| {
            exit_world(e, case.word(4), case.word(5), case.word(3));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The exe's `doexit` takes `_lock(8)` and releases it, and with `retcaller` 0 ends in
/// `___crtExitProcess(code)`. The translation leaves the three out (its `Translation incomplete`
/// marker: one thread runs the exit, and the host decides how the process ends), and the typed
/// version does the same: with the `atexit` table empty and no terminator in its slot (as the exe
/// has it), neither calls `_lock`, `_unlock` or `___crtExitProcess` whatever `quick` and
/// `retcaller` say; the started word is set, and the finished word only when `retcaller` is 0.
#[test]
fn doexit_leaves_the_lock_and_the_exit_to_the_host() {
    for (quick, retcaller) in [(1u32, 0u32), (0, 0), (0, 1)] {
        for typed in [false, true] {
            let mut e = Engine::new_untyped_for_test();
            exit_world(&mut e, 0, 0, 0);
            e.call_log = Some(Vec::new());
            if typed {
                runtime::doexit(&mut e, 42, quick as i32, retcaller as i32);
            } else {
                e.call(0x00ec_cd99, &args![42u32, quick, retcaller]);
            }
            let reached: Vec<u32> = e
                .call_log
                .as_ref()
                .unwrap()
                .iter()
                .map(|c| c.0)
                .filter(|a| [LOCK, UNLOCK, CRT_EXIT_PROCESS].contains(a))
                .collect();
            let locked = (0..e.mem.u32(LOG))
                .map(|n| e.mem.u32(LOG + 4 + 8 * n))
                .any(|tag| tag == 0xdf39 || tag == 0xde5f);
            let case = format!("quick {quick}, retcaller {retcaller}, typed {typed}");
            assert_eq!(reached, [], "{case}");
            assert!(!locked, "{case}");
            assert_eq!(e.mem.u32(0x0126_fde4), 1);
            assert_eq!(e.mem.u32(EXIT_DONE), u32::from(retcaller == 0));
        }
    }
}

/// `doexit(code, 1, 0)`: the terminators only, once.
#[test]
fn exit_quick() {
    Diff::new(entry!(0x00ec_cedb, runtime::exit_quick(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0xffff_ffff]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            exit_world(e, 1, HANDLER_C, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}
