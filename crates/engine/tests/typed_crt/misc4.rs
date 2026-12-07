//! The pieces of the translation's `units/crt/misc4.rs` (`engine_typed::crt::misc4`, batch
//! core-007), each against its translation.
//!
//! What stands in, besides the family's [`world`], each logging its words and answering what the
//! case's control words ([`CTRL`]) say: `malloc` (a block of [`HEAP`], or none), `free`, `operator
//! delete`, the handlers and hooks a case stores, the output function, the critical-section
//! imports, `SetFilePointer` (over the one open handle [`handle_table`] builds: the position
//! `_ftelli64_nolock` reads, or the answer of the seek `_fseeki64_nolock` makes), the
//! `UnhandledExceptionFilter` imports `abort` reaches, `GetLastError` and the float `atan2`
//! worker. `strlen`, `strcpy_s`, the exception destructor, `abort` (which ends in the same panic
//! as `_exit` on both sides), `_ftelli64_nolock`, `_fseeki64_nolock` and the crt family's `_lock` and
//! `_unlock` (the lock table's sections all set up, so they only enter and leave them),
//! `_NMSG_WRITE` and `_FF_MSGBANNER` (the run-time message table empty, so no message these tests
//! ask for is found), and `_stbuf` and `_ftbuf` (over `stdout`'s handle, a device or not) run as
//! they are.

use super::*;
use engine_typed::crt::misc4;

/// The page of this file's objects: the exceptions, a stream of its own, the heap block `malloc`
/// answers and the control words.
const OWN: u32 = 0x0509_0000;
const THIS: u32 = OWN;
const OTHER: u32 = OWN + 0x40;
const STREAM: u32 = OWN + 0x100;
const HEAP: u32 = OWN + 0x400;
/// The stand-ins' control words: whether `malloc` answers a block, and what the output function,
/// `_ftelli64_nolock` (two words) and `_fseeki64_nolock` answer.
const CTRL: u32 = OWN + 0x800;
const MALLOC_FAILS: u32 = CTRL;
const OUTPUT_ANSWER: u32 = CTRL + 8;
const TELL_LOW: u32 = CTRL + 0xc;
const TELL_HIGH: u32 = CTRL + 0x10;
const SEEK_ANSWER: u32 = CTRL + 0x14;
const SET_FILE_POINTER: u32 = 0x00fd_f240;
const SET_UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f180;
const UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f17c;
const GET_LAST_ERROR: u32 = 0x00fd_f094;

/// `_iob`'s first stream, `stdout` (its second) and its last, and the lock table.
const IOB: u32 = 0x011c_1a08;
const STDOUT: u32 = IOB + 0x20;
const IOB_LAST: u32 = 0x011c_1c68;
const LOCK_TABLE: u32 = 0x011c_28a8;
/// The handle table's first block (`__pioinfo`, 32 entries of 0x40 bytes), `_nhandle`, and
/// `stdout`'s slot in `_stdbuf` with the buffer it holds.
const IOINFO: u32 = OWN + 0x1000;
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const STDOUT_BUFFER_SLOT: u32 = 0x0127_04a8;
const STDOUT_BUFFER: u32 = OWN + 0xc00;

/// The streams the stream routines get: three of `_iob` and one of its own.
const STREAMS: &[u32] = &[IOB, STDOUT, IOB_LAST, STREAM];

/// Stand-ins called by address: the `_purecall` handler, the thread's terminate and unexpected
/// handlers, the `_inconsistency` hook and `vprintf_helper`'s output function.
const PURECALL_HANDLER: u32 = 0x0400_0200;
const TERMINATE_HANDLER: u32 = 0x0400_0210;
const UNEXPECTED_HANDLER: u32 = 0x0400_0220;
const INCONSISTENCY_HOOK: u32 = 0x0400_0230;
const OUTPUT: u32 = 0x0400_0240;

/// The words the routines read: the encoded `_purecall` handler and `_inconsistency` hook (the
/// world's `DecodePointer` is the identity), `__abort_behavior` and `__error_mode`.
const PURECALL_SLOT: u32 = 0x0127_0464;
const INCONSISTENCY_SLOT: u32 = 0x0126_fe10;
const ABORT_BEHAVIOR: u32 = 0x011c_1cac;
const ERROR_MODE: u32 = 0x0126_fdb4;

/// A stand-in that logs its first `n` words under `tag` and answers the word at `answer` (0 for
/// none).
fn stand_in(e: &mut Engine, addr: u32, tag: u32, n: usize, answer: u32) {
    e.register_double(addr, move |e, a| {
        for w in &a[..n] {
            log(e, tag, *w);
        }
        if n == 0 {
            log(e, tag, 0);
        }
        ret(if answer == 0 { 0 } else { e.mem.u32(answer) })
    });
}

/// The family's world, this file's page, the lock table and the stand-ins.
fn misc4_world(e: &mut Engine) {
    world(e);
    e.map(OWN, 0x1000);
    for i in 0..0x40u32 {
        e.mem.set_u32(OWN + 4 * i, 0x5100_0000 + i);
    }
    for n in 0..0x24u32 {
        e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.register(0x00ec_d1c7, |e, a| {
        log(e, 0xd1c7, a[0]);
        ret(if e.mem.u32(MALLOC_FAILS) != 0 {
            0
        } else {
            HEAP
        })
    });
    stand_in(e, 0x00ec_d291, 0xd291, 1, 0);
    stand_in(e, 0x0040_1030, 0x1030, 1, 0);
    stand_in(e, SET_UNHANDLED_EXCEPTION_FILTER, 0xf180, 1, 0);
    stand_in(e, UNHANDLED_EXCEPTION_FILTER, 0xf17c, 1, 0);
    e.register(GET_LAST_ERROR, |_, _| ret(0));
    stand_in(e, PURECALL_HANDLER, 0x0200, 0, 0);
    stand_in(e, TERMINATE_HANDLER, 0x0210, 0, 0);
    stand_in(e, UNEXPECTED_HANDLER, 0x0220, 0, 0);
    stand_in(e, INCONSISTENCY_HOOK, 0x0230, 0, 0);
    stand_in(e, OUTPUT, 0x0240, 4, OUTPUT_ANSWER);
    stand_in(e, 0x00fd_f05c, 0xf05c, 1, 0);
    stand_in(e, 0x00fd_f100, 0xf100, 1, 0);
    e.register(SET_FILE_POINTER, |e, a| {
        for w in &a[..4] {
            log(e, 0xf240, *w);
        }
        let (low, high) = if a[3] == 1 {
            (e.mem.u32(TELL_LOW), e.mem.u32(TELL_HIGH))
        } else {
            let answer = e.mem.u32(SEEK_ANSWER);
            (answer, answer)
        };
        e.mem.set_u32(a[2], high);
        ret(low)
    });
    e.register(0x004b_5570, |e, a| {
        log(e, 0x5570, a[0]);
        log(e, 0x5570, a[1]);
        Ret {
            st0: f64::from(a[0]) - f64::from(a[1]),
            ..Ret::default()
        }
    });
}

/// The handle table with the one open handle every stream here names (handle 0, whose lock is set
/// up), so `_lseeki64` reaches `SetFilePointer`.
fn handle_table(e: &mut Engine) {
    e.map(IOINFO, 0x1000);
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(NHANDLE, 0x20);
    e.mem.set_u32(IOINFO, 0x77);
    e.mem.set_u8(IOINFO + 4, 1);
    e.mem.set_u32(IOINFO + 8, 1);
}

/// A stream's flags (+0xc) from a case: none, `_IOLOCKED` and others.
const STREAM_FLAGS: &[u32] = &[0, 0x8000, 0x48];
/// The flags `_fseeki64` meets: none, others that make it fail, and read, write and read-write
/// streams (the last two, a buffered read one among them, flushed first).
const SEEK_FLAGS: &[u32] = &[0, 0x8000, 0x48, 0x2, 0x9, 0x82];

/// The stream routines' setup: the stream and its flags.
fn stream_case(e: &mut Engine, stream: u32, flags: u32) -> Vec<u32> {
    misc4_world(e);
    e.mem.set_u32(stream + 0xc, flags);
    vec![stream]
}

#[test]
fn atan2_float() {
    Diff::new(entry!(0x004b_5550, misc4::atan2_float(f32, f32) -> f32))
        .common()
        .max_cases(56)
        .inputs(&[Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            misc4_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// With a handler and without, over abort flags with the message bit set and clear; `abort` ends
/// both sides in the same panic.
#[test]
fn purecall() {
    Diff::new(entry!(0x00ec_60fa, misc4::purecall()))
        .common()
        .inputs(&[
            Input::Of(&[0, PURECALL_HANDLER]),
            Input::Of(&[0, 1, 3, 0xffff_ffff]),
        ])
        .expect_stops(|_| true)
        .setup(|e, case| {
            misc4_world(e);
            e.mem.set_u32(PURECALL_SLOT, case.word(0));
            e.mem.set_u32(ABORT_BEHAVIOR, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

/// The texts an exception is made from: none, an empty one, a short one, a long one and one that
/// ends on its page's last byte.
const TEXTS: &[u32] = &[0, PAGE, PAGE + 0x10, PAGE + 0x100, PAGE + 0xffb];

/// An exception (`OTHER`): its vtable, text and "owns its text" word.
fn other_exception(e: &mut Engine, text: u32, owns: u32) {
    e.mem.set_u32(OTHER, 0x010f_1fa4);
    e.mem.set_u32(OTHER + 4, text);
    e.mem.set_u32(OTHER + 8, owns);
}

/// Each text, with `malloc` answering a block or none.
#[test]
fn exception_from_text() {
    Diff::new(entry!(
        0x00ec_78f1,
        misc4::exception_from_text(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(TEXTS), Input::Flag])
    .setup(|e, case| {
        misc4_world(e);
        e.mem.set_u32(MALLOC_FAILS, case.word(1));
        e.mem.set_u32(OTHER, case.word(0));
        vec![THIS, OTHER]
    })
    .run()
    .assert_same();
}

/// Each text, owned or borrowed (any nonzero word owns), with `malloc` answering a block or none.
#[test]
fn exception_copy() {
    Diff::new(entry!(0x00ec_7944, misc4::exception_copy(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(TEXTS), Input::Of(&[0, 1, 0x100]), Input::Flag])
        .setup(|e, case| {
            misc4_world(e);
            e.mem.set_u32(MALLOC_FAILS, case.word(2));
            other_exception(e, case.word(0), case.word(1));
            vec![THIS, OTHER]
        })
        .run()
        .assert_same();
}

#[test]
fn exception_what() {
    Diff::new(entry!(0x00ec_79b7, misc4::exception_what(u32) -> u32))
        .common()
        .inputs(&[Input::Of(TEXTS)])
        .setup(|e, case| {
            misc4_world(e);
            other_exception(e, case.word(0), 1);
            vec![OTHER]
        })
        .run()
        .assert_same();
}

/// The cases this file's constructors, destructors and `__finally` blocks share.
trait Misc4Cases {
    /// The derived constructors from a text: the exception constructor gets the address of a stack
    /// word holding it.
    fn derived_from_text(self) -> Diff;
    /// The scalar deleting destructors: an exception owning its text or not, under each flag word
    /// (bit 0 deletes).
    fn deleting_destructor(self) -> Diff;
    /// The `__finally` blocks that give a stream back, on each stream.
    fn stream_finally(self) -> Diff;
}

impl Misc4Cases for Diff {
    fn derived_from_text(self) -> Diff {
        self.common()
            .local_at(0x00ec_78f1, 1, 4)
            .inputs(&[Input::Of(TEXTS), Input::Flag])
            .setup(|e, case| {
                misc4_world(e);
                e.mem.set_u32(MALLOC_FAILS, case.word(1));
                vec![THIS, case.word(0)]
            })
    }

    fn deleting_destructor(self) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
            .setup(|e, case| {
                misc4_world(e);
                other_exception(e, PAGE + 0x10, case.word(0));
                e.mem.set_u32(OTHER, 0x5100_1234);
                vec![OTHER, case.word(1)]
            })
    }

    fn stream_finally(self) -> Diff {
        self.common()
            .inputs(&[Input::Of(STREAMS), Input::Of(STREAM_FLAGS)])
            .setup(|e, case| stream_case(e, case.word(0), case.word(1)))
    }
}

#[test]
fn bad_typeid_from_text() {
    Diff::new(entry!(
        0x00ec_7a0a,
        misc4::bad_typeid_from_text(u32, u32) -> u32
    ))
    .derived_from_text()
    .run()
    .assert_same();
}

#[test]
fn bad_exception_from_text() {
    Diff::new(entry!(
        0x00ec_e2d2,
        misc4::bad_exception_from_text(u32, u32) -> u32
    ))
    .derived_from_text()
    .run()
    .assert_same();
}

#[test]
fn bad_typeid_copy() {
    Diff::new(entry!(0x00ec_7a28, misc4::bad_typeid_copy(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(TEXTS), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            misc4_world(e);
            e.mem.set_u32(MALLOC_FAILS, case.word(2));
            other_exception(e, case.word(0), case.word(1));
            vec![THIS, OTHER]
        })
        .run()
        .assert_same();
}

#[test]
fn exception_deleting_destructor() {
    Diff::new(entry!(
        0x00ec_7a8a,
        misc4::exception_deleting_destructor(u32, u32) -> u32
    ))
    .deleting_destructor()
    .run()
    .assert_same();
}

#[test]
fn bad_cast_deleting_destructor() {
    Diff::new(entry!(
        0x00ec_7aab,
        misc4::bad_cast_deleting_destructor(u32, u32) -> u32
    ))
    .deleting_destructor()
    .run()
    .assert_same();
}

#[test]
fn bad_exception_deleting_destructor() {
    Diff::new(entry!(
        0x00ec_e2fb,
        misc4::bad_exception_deleting_destructor(u32, u32) -> u32
    ))
    .deleting_destructor()
    .run()
    .assert_same();
}

/// A null format (the invalid-parameter report, no handler) and a format, `stdout`'s flags, its
/// handle (1) a device or not (whether `_stbuf` gives it `_stdbuf`'s buffer for the call, which
/// `_ftbuf` flushes and takes back), and what the output function answers.
#[test]
fn vprintf_helper() {
    Diff::new(entry!(
        0x00ec_bdd0,
        misc4::vprintf_helper(u32, u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, PAGE + 0x10]),
        Input::Of(STREAM_FLAGS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x17, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        stream_case(e, STDOUT, case.word(1));
        e.map(IOINFO, 0x1000);
        e.mem.set_u32(PIOINFO, IOINFO);
        e.mem.set_u32(NHANDLE, 0x20);
        e.mem.set_u32(STDOUT + 0x10, 1);
        e.mem.set_u8(
            IOINFO + 0x40 + 4,
            if case.word(2) == 0 { 0x01 } else { 0x41 },
        );
        e.mem.set_u32(STDOUT_BUFFER_SLOT, STDOUT_BUFFER);
        e.mem.set_u32(OUTPUT_ANSWER, case.word(3));
        vec![OUTPUT, case.word(0), 0x0509_0f00, 0x0509_0f80]
    })
    .run()
    .assert_same();
}

#[test]
fn vprintf_helper_finally() {
    Diff::new(entry!(0x00ec_be58, misc4::vprintf_helper_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn fputc_finally() {
    Diff::new(entry!(0x00ec_d4c6, misc4::fputc_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn ungetc_finally() {
    Diff::new(entry!(0x00ec_d627, misc4::ungetc_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn fgetc_finally() {
    Diff::new(entry!(0x00ec_d72d, misc4::fgetc_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn setvbuf_finally() {
    Diff::new(entry!(0x00ec_d8dc, misc4::setvbuf_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn tmpfile_helper_finally() {
    Diff::new(entry!(0x00ec_f05a, misc4::tmpfile_helper_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn ftelli64_finally() {
    Diff::new(entry!(0x00ed_f0cc, misc4::ftelli64_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

#[test]
fn fseeki64_finally() {
    Diff::new(entry!(0x00ed_f1b7, misc4::fseeki64_finally(u32)))
        .stream_finally()
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a lock back: `_unlock` of theirs, called by address, and direct
/// on the direct run.
#[test]
fn type_info_dtor_finally() {
    Diff::new(entry!(0x00ed_1709, misc4::type_info_dtor_finally()))
        .common()
        .setup(|e, _| {
            misc4_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn setmbcp_finally() {
    Diff::new(entry!(0x00ed_4145, misc4::setmbcp_finally()))
        .common()
        .setup(|e, _| {
            misc4_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// Each stream and its flags, the 64-bit position `_ftelli64_nolock` answers (both halves).
#[test]
fn ftelli64() {
    Diff::new(entry!(0x00ed_f08c, misc4::ftelli64(u32) -> u64))
        .common()
        .max_cases(36)
        .inputs(&[
            Input::Of(STREAMS),
            Input::Of(STREAM_FLAGS),
            Input::Of(&[0, 0x89ab_cdef, 0xffff_ffff]),
            Input::Of(&[0, 0x0123_4567, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            let words = stream_case(e, case.word(0), case.word(1));
            handle_table(e);
            e.mem.set_u32(TELL_LOW, case.word(2));
            e.mem.set_u32(TELL_HIGH, case.word(3));
            words
        })
        .run()
        .assert_same();
}

/// Each stream and its flags, the offset's halves, each origin, and what `_fseeki64_nolock`
/// answers.
#[test]
fn fseeki64() {
    Diff::new(entry!(
        0x00ed_f172,
        misc4::fseeki64(u32, u32, u32, u32) -> i32
    ))
    .common()
    .max_cases(48)
    .inputs(&[
        Input::Of(STREAMS),
        Input::Of(SEEK_FLAGS),
        Input::Of(&[0, 0x8000_0001]),
        Input::Of(&[0, 0xffff_ffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        let stream = stream_case(e, case.word(0), case.word(1))[0];
        handle_table(e);
        e.mem.set_u32(SEEK_ANSWER, case.word(5));
        vec![stream, case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

/// Over `__error_mode` 0, 1 (`_OUT_TO_STDERR`: the banner) and 2, each error number; both sides
/// end in the same panic after `___crtCorExitProcess` (no `mscoree.dll`) and `ExitProcess`.
#[test]
fn fast_error_exit() {
    Diff::new(entry!(0x00ec_c334, misc4::fast_error_exit(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x10, 0x1e, 0xff])])
        .expect_stops(|_| true)
        .setup(|e, case| {
            misc4_world(e);
            e.mem.set_u32(ERROR_MODE, case.word(0));
            stand_in(e, 0x00fd_f198, 0xf198, 1, 0);
            stand_in(e, 0x00fd_f0ec, 0xf0ec, 1, 0);
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// `doexit(0, 0, 1)` over every exit table of the runtime tests, with a terminator or none, after a
/// finished exit or not.
#[test]
fn cexit() {
    Diff::new(entry!(0x00ec_cef1, misc4::cexit()))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0x0400_0030, 0]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            super::runtime::exit_world(e, case.word(0), case.word(1), case.word(2));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_abort_behavior() {
    Diff::new(entry!(
        0x00ec_f44c,
        misc4::set_abort_behavior(u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 0x0f0f_0f0f, 0xffff_ffff]),
        Input::Of(&[0, 0xa5a5_a5a5]),
    ])
    .setup(|e, case| {
        misc4_world(e);
        e.mem.set_u32(ABORT_BEHAVIOR, case.word(2));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The thread's handlers (`_getptd()` +0x78 terminate, +0x7C unexpected), each there or not.
fn handlers(e: &mut Engine, case: &Case) {
    misc4_world(e);
    e.mem.set_u32(PTD + 0x78, case.word(0));
    e.mem.set_u32(PTD + 0x7c, case.word(1));
}

const TERMINATE_HANDLERS: &[u32] = &[0, TERMINATE_HANDLER];
const UNEXPECTED_HANDLERS: &[u32] = &[0, UNEXPECTED_HANDLER];

#[test]
fn terminate() {
    Diff::new(entry!(0x00ed_14b4, misc4::terminate()))
        .common()
        .inputs(&[
            Input::Of(TERMINATE_HANDLERS),
            Input::Of(UNEXPECTED_HANDLERS),
        ])
        .expect_stops(|_| true)
        .setup(|e, case| {
            handlers(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unexpected() {
    Diff::new(entry!(0x00ed_14ed, misc4::unexpected()))
        .common()
        .inputs(&[
            Input::Of(TERMINATE_HANDLERS),
            Input::Of(UNEXPECTED_HANDLERS),
        ])
        .expect_stops(|_| true)
        .setup(|e, case| {
            handlers(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn inconsistency() {
    Diff::new(entry!(0x00ed_1500, misc4::inconsistency()))
        .common()
        .inputs(&[
            Input::Of(TERMINATE_HANDLERS),
            Input::Of(UNEXPECTED_HANDLERS),
            Input::Of(&[0, INCONSISTENCY_HOOK]),
        ])
        .expect_stops(|_| true)
        .setup(|e, case| {
            handlers(e, case);
            e.mem.set_u32(INCONSISTENCY_SLOT, case.word(2));
            vec![]
        })
        .run()
        .assert_same();
}
