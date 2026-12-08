//! Batch core-008 (`engine_typed::crt::misc5`), each against its translation.
//!
//! The streams, their buffers and the stand-ins' control words sit in a page of their own ([`ST`]);
//! the handle table (`__pioinfo`) has two blocks of entries ([`IOINFO`]); the `type_info` nodes and
//! the objects the destructors run on sit in another ([`OBJ`]). What stands in, each logging its
//! words: the critical-section imports, `WriteFile` (writing all it is asked), `ReadFile` (reading
//! up to 0x10 bytes), `GetLastError`, `SetFilePointer` (what `_ftelli64_nolock` and
//! `_fseeki64_nolock` reach through `_lseeki64`), `_malloc_crt`, `free`, `operator
//! delete`, `malloc` (for the exceptions), `_Locimp`'s release and `_Tidy`, and `_amsg_exit`'s exit
//! routine; the thread's locale is [`text_arith`'s](super::text_arith::locales). `_errno`, the invalid-parameter report,
//! `_lock` and `_unlock` (the lock table's sections all set up), `_lock_file`, `_fileno`, `_flush`,
//! `_flsbuf`, `_write` (handle 3 open, its lock set up), `_freebuf`, `doexit`, `_amsg_exit` with
//! its banner and message (the run-time message table empty), `misc4`'s and `misc2`'s pieces (the
//! exception classes' constructors and destructor, `vprintf_helper`, `_ftelli64`, `_fseeki64`,
//! `_ftelli64_nolock`, `_fseeki64_nolock`, `_filbuf`, `_ungetc_nolock`, `_write_nolock`, `_read`,
//! the `_l` class forms, `_mbstowcs_s_l`, the `__finally` blocks) are CRT natives on the typed side
//! and translated on the other. Only
//! [`vprintf`] names no family of the C runtime, as the stdio tests that stand in for `_output_l`
//! do ([`super::stdio::Io`]).

use super::stdio::Io;
use super::*;
use engine_typed::crt::misc5;

/// The page of the streams: the stream, its buffer and the control words.
const ST: u32 = 0x0509_0000;
const STREAM: u32 = ST;
const BUFFER: u32 = ST + 0x100;
const CTRL: u32 = ST + 0x800;
/// `SetFilePointer`'s answer to the current-position seek (low, high) and `_malloc_crt`'s.
const TELL_LOW: u32 = CTRL;
const TELL_HIGH: u32 = CTRL + 4;
const MALLOC_ANSWER: u32 = CTRL + 8;
/// The handle table's two blocks.
const IOINFO: u32 = 0x050a_0000;
/// The page of the `type_info` nodes and the objects.
const OBJ: u32 = 0x050b_0000;

/// `__pioinfo`, `_nhandle`, `__badioinfo`, `__locale_changed`, `_pctype`,
/// `__type_info_root_node` and the lock table.
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const BAD_IOINFO: u32 = 0x011c_26f0;
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const PCTYPE: u32 = 0x011c_23e8;
const TYPE_INFO_ROOT: u32 = 0x0127_013c;
const LOCK_TABLE: u32 = 0x011c_28a8;
/// `_cflush`.
const CFLUSH: u32 = 0x0126_fdf0;

/// The handles: open (3), in a text mode (4), for unicode (5), one in the second block (0x21, a
/// text mode), and the two `__badioinfo` ones. Only 3 is open to `_write`.
const HANDLES: &[u32] = &[3, 4, 5, 0x21, 0xffff_ffff, 0xffff_fffe];

/// A stand-in at `addr` that logs its first word (0 without one) under the address's low half
/// and answers `body`, a word.
macro_rules! stand_in {
    ($e:expr, $addr:expr, |$ee:pat_param, $a:pat_param| $body:expr) => {
        $e.register($addr, |e, words| {
            log(e, $addr & 0xffff, words.first().copied().unwrap_or(0));
            let $ee = e;
            let $a = words;
            ret($body)
        })
    };
}

/// [`world`], the pages, the handle table, the lock table and the stand-ins.
fn misc_world(e: &mut Engine) {
    world(e);
    e.map(ST, 0x1000);
    e.map(IOINFO, 0x1000);
    e.map(OBJ, 0x1000);
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(PIOINFO + 4, IOINFO + 0x800);
    e.mem.set_u32(NHANDLE, 0x40);
    e.mem.set_u8(IOINFO + 0x40 * 3 + 4, 0x01);
    e.mem.set_u32(IOINFO + 0x40 * 3 + 8, 1);
    for n in 0..0x24u32 {
        e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.mem.set_u8(IOINFO + 0x40 * 4 + 0x24, 0x01);
    e.mem.set_u8(IOINFO + 0x40 * 5 + 0x24, 0x80);
    e.mem.set_u8(IOINFO + 0x800 + 0x40 + 0x24, 0x02);
    for i in 0..0x100u32 {
        e.mem.set_u8(BUFFER + i, (0x9c + i) as u8);
    }
    // EnterCriticalSection, LeaveCriticalSection.
    stand_in!(e, 0x00fd_f05c, |_, _| 0);
    stand_in!(e, 0x00fd_f100, |_, _| 0);
    // WriteFile and ReadFile: all that is asked for is written, the first 0x10 bytes are read.
    e.register(0x00fd_f0dc, |e, a| {
        log(e, 0xc011, a[2]);
        e.mem.set_u32(a[3], a[2]);
        ret(1)
    });
    e.register(0x00fd_f080, |e, a| {
        log(e, 0xf081, a[2]);
        e.mem.set_u32(a[3], a[2].min(0x10));
        ret(1)
    });
    // GetLastError, and SetFilePointer: the current position (_ftelli64_nolock's seek to 0 from
    // the current one) answers TELL; any other seek answers the position it is asked for, both
    // words all ones when asked for that (a failed seek).
    stand_in!(e, 0x00fd_f094, |_, _| 0);
    e.register(0x00fd_f240, |e, a| {
        for w in &a[..4] {
            log(e, 0xf240, *w);
        }
        let (low, high) = if a[3] == 1 {
            (e.mem.u32(TELL_LOW), e.mem.u32(TELL_HIGH))
        } else {
            (a[1], e.mem.u32(a[2]))
        };
        e.mem.set_u32(a[2], high);
        ret(low)
    });
    // _malloc_crt, free, operator delete.
    stand_in!(e, 0x00ed_0cdf, |e, _| e.mem.u32(MALLOC_ANSWER));
    stand_in!(e, 0x00ec_d291, |_, _| 0);
    stand_in!(e, 0x0040_1030, |_, _| 0);
}

/// A stream at [`STREAM`]: its pointer, count, base [`BUFFER`], flags and handle.
fn stream(e: &mut Engine, pointer: u32, count: u32, flags: u32, handle: u32) {
    e.mem.set_u32(STREAM, pointer);
    e.mem.set_u32(STREAM + 4, count);
    e.mem.set_u32(STREAM + 8, BUFFER);
    e.mem.set_u32(STREAM + 0xc, flags);
    e.mem.set_u32(STREAM + 0x10, handle);
    e.mem.set_u32(STREAM + 0x18, 0x100);
}

// ---- Character classes ----

/// The characters: letters of both cases, a digit, punctuation, a high byte, `EOF` and one past
/// the table's 256.
const CHARACTERS: &[u32] = &[0x41, 0x61, 0x37, 0x2d, 0xe9, 0xffff_ffff, 0x100];

/// A `_pctype` table whose entries mix the class bits, and the thread's locale (the `_l` forms run
/// as they are).
fn class_world(e: &mut Engine, locale_changed: u32) {
    misc_world(e);
    for i in 0..0x110u32 {
        e.mem
            .set_u16(OBJ + 2 * i, (i.wrapping_mul(0x9e37) >> 3) as u16 & 0x1ff);
    }
    e.mem.set_u32(PCTYPE, OBJ + 2);
    e.mem.set_u32(LOCALE_CHANGED, locale_changed);
    super::text_arith::locales(e, 3);
}

#[test]
fn isalpha() {
    Diff::new(entry!(0x00ec_86e1, misc5::isalpha(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            class_world(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn isupper() {
    Diff::new(entry!(0x00ec_8762, misc5::isupper(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            class_world(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn islower() {
    Diff::new(entry!(0x00ec_87e1, misc5::islower(u32) -> u32))
        .common()
        .inputs(&[Input::Of(CHARACTERS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            class_world(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The exception classes ----

/// The objects: one, and a second as the other of a copy.
const THIS: u32 = OBJ + 0x300;
const OTHER: u32 = OBJ + 0x340;

/// Where `malloc` puts an exception's copy of its text.
const TEXT_COPY: u32 = OBJ + 0x600;

/// Two exceptions that own their texts, and `malloc` handing out [`TEXT_COPY`]; the exception
/// classes' constructors and destructor run as they are.
fn exception_world(e: &mut Engine) {
    misc_world(e);
    for (this, vtable, text) in [
        (THIS, 0x0abc_0001, PAGE + 0x30),
        (OTHER, 0x0abc_0002, PAGE + 0x10),
    ] {
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 4, text);
        e.mem.set_u32(this + 8, 1);
    }
    stand_in!(e, 0x00ec_d1c7, |_, _| TEXT_COPY);
}

#[test]
fn bad_cast_copy() {
    Diff::new(entry!(0x00ec_79e2, misc5::bad_cast_copy(u32, u32) -> u32))
        .common()
        .setup(|e, _| {
            exception_world(e);
            vec![THIS, OTHER]
        })
        .run()
        .assert_same();
}

#[test]
fn bad_cast_destructor() {
    Diff::new(entry!(0x00ec_79ff, misc5::bad_cast_destructor(u32) -> u32))
        .common()
        .setup(|e, _| {
            exception_world(e);
            vec![THIS]
        })
        .run()
        .assert_same();
}

#[test]
fn non_rtti_object_from_text() {
    Diff::new(entry!(
        0x00ec_7a45,
        misc5::non_rtti_object_from_text(u32, u32) -> u32
    ))
    .common()
    .setup(|e, _| {
        exception_world(e);
        vec![THIS, PAGE + 0x10]
    })
    .run()
    .assert_same();
}

#[test]
fn non_rtti_object_copy() {
    Diff::new(entry!(
        0x00ec_7a62,
        misc5::non_rtti_object_copy(u32, u32) -> u32
    ))
    .common()
    .setup(|e, _| {
        exception_world(e);
        vec![THIS, OTHER]
    })
    .run()
    .assert_same();
}

#[test]
fn bad_typeid_destructor() {
    Diff::new(entry!(0x00ec_7a7f, misc5::bad_typeid_destructor(u32) -> u32))
        .common()
        .setup(|e, _| {
            exception_world(e);
            vec![THIS]
        })
        .run()
        .assert_same();
}

#[test]
fn bad_exception_destructor() {
    Diff::new(entry!(
        0x00ec_e2f0,
        misc5::bad_exception_destructor(u32) -> u32
    ))
    .common()
    .setup(|e, _| {
        exception_world(e);
        vec![THIS]
    })
    .run()
    .assert_same();
}

/// Each exception code: an access violation, a division by zero, none, a breakpoint.
#[test]
fn access_violation_filter() {
    Diff::new(entry!(0x00ec_44a1, misc5::access_violation_filter(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0xc000_0005, 0xc000_0094, 0, 0x8000_0003])])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(OBJ + 0x10, case.word(0));
            e.mem.set_u32(OBJ, OBJ + 0x10);
            e.mem.set_u32(OBJ + 4, OBJ + 0x80);
            vec![OBJ]
        })
        .run()
        .assert_same();
}

// ---- type_info and _Locimp ----

/// A `type_info`'s name, and the nodes of `__type_info_root_node`'s list.
const NAME: u32 = PAGE + 0x20;
const INFO: u32 = OBJ + 0x400;
const NODE: u32 = OBJ + 0x480;
const SECOND: u32 = OBJ + 0x4c0;

/// The `type_info` at [`INFO`] with its name word (0 or [`NAME`]), and the list: empty, a first
/// node holding the name with no next, or one holding it before a second node. (A first node that
/// doesn't hold the name spins in the exe, so no case has one.)
fn type_info_world(e: &mut Engine, name: u32, list: u32) {
    misc_world(e);
    e.mem.set_u32(INFO, 0x0abc_0003);
    e.mem.set_u32(INFO + 4, name);
    e.mem.set_u32(NODE, NAME);
    e.mem.set_u32(NODE + 4, if list == 2 { SECOND } else { 0 });
    e.mem.set_u32(SECOND, PAGE + 0x30);
    e.mem.set_u32(TYPE_INFO_ROOT, 0x0abc_0004);
    e.mem
        .set_u32(TYPE_INFO_ROOT + 4, if list == 0 { 0 } else { NODE });
}

#[test]
fn type_info_dtor_helper() {
    Diff::new(entry!(0x00ed_16a2, misc5::type_info_dtor_helper(u32)))
        .common()
        .inputs(&[Input::Of(&[NAME, 0]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            type_info_world(e, case.word(0), case.word(1));
            vec![INFO]
        })
        .run()
        .assert_same();
}

#[test]
fn type_info_destructor() {
    Diff::new(entry!(0x00ec_409b, misc5::type_info_destructor(u32)))
        .common()
        .inputs(&[Input::Of(&[NAME, 0]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            type_info_world(e, case.word(0), case.word(1));
            vec![INFO]
        })
        .run()
        .assert_same();
}

/// Each flag word: bit 0 deletes, the others don't matter.
const DELETE_FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe];

#[test]
fn type_info_deleting_destructor() {
    Diff::new(entry!(
        0x00ec_40ab,
        misc5::type_info_deleting_destructor(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(DELETE_FLAGS), Input::Of(&[NAME, 0])])
    .setup(|e, case| {
        type_info_world(e, case.word(1), 1);
        vec![INFO, case.word(0)]
    })
    .run()
    .assert_same();
}

/// `_Locimp`'s release and `_Tidy` standing in, each logging the object's first word as it finds
/// it.
fn locimp_world(e: &mut Engine) {
    misc_world(e);
    e.mem.set_u32(THIS, 0x0abc_0005);
    stand_in!(e, 0x00ec_3504, |e, a| {
        let first = e.mem.u32(a[0]);
        log(e, 0x3505, first);
        0x66
    });
    stand_in!(e, 0x0044_a730, |e, a| {
        log(e, 0xa731, a[1]);
        log(e, 0xa732, a[2]);
        let first = e.mem.u32(a[0] - 0x18);
        log(e, 0xa733, first);
        0x67
    });
}

#[test]
fn locimp_destructor() {
    Diff::new(entry!(0x00ec_3648, misc5::locimp_destructor(u32)))
        .common()
        .setup(|e, _| {
            locimp_world(e);
            vec![THIS]
        })
        .run()
        .assert_same();
}

#[test]
fn locimp_deleting_destructor() {
    Diff::new(entry!(
        0x00ec_3685,
        misc5::locimp_deleting_destructor(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(DELETE_FLAGS)])
    .setup(|e, case| {
        locimp_world(e);
        vec![THIS, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- Forwarders ----

/// `vprintf` on `stdout`, whose lock is the lock table's: [`world`] with `_lock` and `_unlock`
/// running as they are, the critical-section imports, `_output_l`, `_stbuf` and `_ftbuf` standing
/// in. `_output_l` has its own suite (`typed_crt_output`), so the test names no family of the C
/// runtime and every call into it goes by address on both sides.
#[test]
fn vprintf() {
    Diff::new(entry!(0x00ec_be60, misc5::vprintf(u32, u32) -> u32))
        .io()
        .inputs(&[Input::Of(&[PAGE + 0x10, 0]), Input::Of(&[OUT, 0])])
        .setup(|e, case| {
            world(e);
            for n in 0..0x24u32 {
                e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
            }
            stand_in!(e, 0x00fd_f05c, |_, _| 0);
            stand_in!(e, 0x00fd_f100, |_, _| 0);
            stand_in!(e, 0x00ed_2f21, |e, a| {
                for w in &a[1..4] {
                    log(e, 0x2f22, *w);
                }
                a[0] ^ a[1] ^ a[3]
            });
            stand_in!(e, 0x00ed_7d48, |_, _| 1);
            stand_in!(e, 0x00ed_7de4, |e, a| {
                log(e, 0x7de5, a[1]);
                0
            });
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn mbstowcs_s() {
    Diff::new(entry!(
        0x00ec_f315,
        misc5::mbstowcs_s(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[OUT + 0x10, 0]),
        Input::Of(&[0x10, 0]),
        Input::Of(&[PAGE + 0x10, 0]),
        Input::Of(&[5, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        misc_world(e);
        super::text_arith::locales(e, 3);
        case.words()
    })
    .run()
    .assert_same();
}

// ---- Exit and the small blocks ----

/// `doexit(0, 1, 1)` over [`runtime::exit_world`]'s tables, after a finished exit or not.
#[test]
fn c_exit() {
    Diff::new(entry!(0x00ec_cf00, misc5::c_exit()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            super::runtime::exit_world(e, case.word(0), 0, case.word(1));
            Vec::new()
        })
        .run()
        .assert_same();
}

/// `_amsg_exit(2)`: the banner and the message run as they are (not a console program, and no
/// message 2 in the empty table); the decoded exit routine stands in.
#[test]
fn fptrap() {
    Diff::new(entry!(0x00ee_1a8f, misc5::fptrap()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            stand_in!(e, 0x0400_0004, |_, _| 0);
            e.mem.set_u32(0x011c_19c0, 0x0400_0004);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn realloc_finally() {
    Diff::new(entry!(0x00ec_d0a1, misc5::realloc_finally()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn free_finally() {
    Diff::new(entry!(0x00ec_d2e7, misc5::free_finally()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn msize_finally() {
    Diff::new(entry!(0x00ec_d3b9, misc5::msize_finally()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn calloc_impl_finally() {
    Diff::new(entry!(0x00ee_16de, misc5::calloc_impl_finally()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn alloc_osfhnd_finally() {
    Diff::new(entry!(0x00ee_3114, misc5::alloc_osfhnd_finally()))
        .common()
        .setup(|e, _| {
            misc_world(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

// ---- The streams ----

/// The counts: one left, none left, the sign's edge both ways, several.
const COUNTS: &[u32] = &[1, 0, 0x8000_0000, 0x8000_0001, 5];
/// The flags: none, a string stream, writing, everything but the string bit.
const STREAM_FLAGS: &[u32] = &[0, 0x40, 0x2, 0xffff_ffbf];
/// The same and reading, which `_filbuf` refills.
const READ_FLAGS: &[u32] = &[0, 0x40, 0x2, 0xffff_ffbf, 0x1];

/// `fputc` of each character to a stream or none, its count, flags and handle, with its pointer in
/// the buffer or at the stream's own pointer word (the byte stored lands in it, and the pointer is
/// read again after).
#[test]
fn fputc() {
    Diff::new(entry!(0x00ec_d3c2, misc5::fputc(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0x41, 0x1ab, 0xffff_ffff]),
            Input::Of(&[STREAM, 0]),
            Input::Of(COUNTS),
            Input::Of(STREAM_FLAGS),
            Input::Of(HANDLES),
            Input::Of(&[BUFFER + 3, STREAM]),
        ])
        .max_cases(200)
        .setup(|e, case| {
            misc_world(e);
            stream(e, case.word(5), case.word(2), case.word(3), case.word(4));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fgetc() {
    Diff::new(entry!(0x00ec_d631, misc5::fgetc(u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[STREAM, 0]),
            Input::Of(COUNTS),
            Input::Of(READ_FLAGS),
            Input::Of(HANDLES),
            Input::Of(&[BUFFER + 3, BUFFER + 0xff]),
        ])
        .max_cases(200)
        .setup(|e, case| {
            misc_world(e);
            stream(e, case.word(4), case.word(1), case.word(2), case.word(3));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ungetc() {
    Diff::new(entry!(0x00ec_d5bf, misc5::ungetc(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0x41, 0xffff_ffff]),
            Input::Of(&[STREAM, 0]),
            Input::Of(&[BUFFER, BUFFER + 1]),
        ])
        .setup(|e, case| {
            misc_world(e);
            stream(e, case.word(2), 4, 1, 3);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// `fgetpos` with a stream or none, a position or none, and the handle's position a number,
/// -1, or either word all ones.
#[test]
fn fgetpos() {
    Diff::new(entry!(0x00ec_d735, misc5::fgetpos(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[STREAM, 0]),
            Input::Of(&[OUT, 0]),
            Input::Of(&[0x1234, 0xffff_ffff, 0]),
            Input::Of(&[5, 0xffff_ffff, 0]),
        ])
        .setup(|e, case| {
            misc_world(e);
            stream(e, BUFFER, 0, 0, 3);
            e.mem.set_u32(TELL_LOW, case.word(2));
            e.mem.set_u32(TELL_HIGH, case.word(3));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fsetpos() {
    Diff::new(entry!(0x00ec_d7a3, misc5::fsetpos(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[STREAM, 0]),
            Input::Of(&[OUT, 0]),
            Input::Of(&[0x30, 0xffff_ffff]),
            Input::Of(&[3, 0x8000_0000, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            misc_world(e);
            stream(e, BUFFER, 0, 2, 3);
            e.mem.set_u32(OUT, case.word(2));
            e.mem.set_u32(OUT + 4, case.word(3));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The modes: the three `setvbuf` takes and two it refuses.
const MODES: &[u32] = &[0, 4, 0x40, 1, 0x44];
/// The sizes: even, odd, the edges of 2..=0x7FFFFFFF both ways, and -1.
const SIZES: &[u32] = &[0x100, 0x101, 0, 1, 2, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff];
/// Flags `_flush` writes nothing for (the pointer at the base): none, all `setvbuf` clears,
/// reading and the rest, writing to its own buffer.
const SETVBUF_FLAGS: &[u32] = &[0x3d0c, 0, 0xffff_fff1, 0x0a];

/// `setvbuf` of a stream or none, with a buffer or none, each mode, size and flags, and
/// `_malloc_crt` making a buffer or failing.
#[test]
fn setvbuf() {
    Diff::new(entry!(
        0x00ec_d7e8,
        misc5::setvbuf(u32, u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[STREAM, 0]),
        Input::Of(&[0, OUT]),
        Input::Of(MODES),
        Input::Of(SIZES),
        Input::Of(SETVBUF_FLAGS),
        Input::Of(&[OBJ + 0x800, 0]),
    ])
    .max_cases(240)
    .setup(|e, case| {
        misc_world(e);
        stream(e, BUFFER, 9, case.word(4), 3);
        e.mem.set_u32(MALLOC_ANSWER, case.word(5));
        e.mem.set_u32(CFLUSH, 7);
        vec![case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// `__badioinfo`'s entry with a text mode or unicode bit: a stream on handle -1 is refused.
#[test]
fn fputc_refuses_through_badioinfo() {
    Diff::new(entry!(0x00ec_d3c2, misc5::fputc(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x01, 0x80]),
            Input::Of(&[0xffff_ffff, 0xffff_fffe]),
        ])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u8(BAD_IOINFO + 0x24, case.word(0) as u8);
            stream(e, BUFFER, 4, 0, case.word(1));
            vec![0x41, STREAM]
        })
        .run()
        .assert_same();
}
