//! The streams (`engine_typed::crt::stdio`), each against its translation.
//!
//! The streams, their buffers and the bytes written sit in a page of their own ([`ST`]); the handle
//! table (`__pioinfo`) has one block of entries ([`IOINFO`]), each with its lock set up; the lock
//! table's sections are all set up, so `_lock` only enters them. What stands in, each logging its
//! words and answering what the case's control words ([`CTRL`]) say: the critical-section imports,
//! `GetFileAttributesA`, `GetLastError`, `CloseHandle`, `_write_nolock` and `_vsnprintf_l`, and
//! beneath `_openfile` `CreateFileA`, `GetFileType` and `_get_fmode` ([`opening`]). The low-level
//! I/O beneath the streams (`_write`, `_close`, `_freebuf`, `_getstream`, `_openfile`, `_stbuf`,
//! `_output_l`, `_ftbuf`, `_flsbuf`), `_lock`, `_unlock`, `_fileno`, `__doserrno`, `_dosmaperr` and
//! the invalid-parameter report are CRT natives on the typed side and translated on the other.

use super::*;
use engine_typed::crt::stdio;

/// The page of the streams: the stream, its buffer, the bytes written, the mode strings,
/// `__piob`'s array, the control words and a locale info.
const ST: u32 = 0x0506_0000;
const STREAM: u32 = ST;
const BUFFER: u32 = ST + 0x100;
const DATA: u32 = ST + 0x400;
/// The modes `_openfile` opens with: to write, to read in binary, to append.
const W_MODE: u32 = ST + 0x500;
const RB_MODE: u32 = ST + 0x508;
const A_MODE: u32 = ST + 0x510;
/// `__piob`'s array: `_iob`'s 20 streams, then [`STREAM`].
const PIOB_ARRAY: u32 = ST + 0x600;
/// The stand-ins' control words: `_write_nolock`'s answer, `CloseHandle`'s, the attributes, the
/// Windows error.
const CTRL: u32 = ST + 0x800;
const WRITE_MODE: u32 = CTRL;
const CLOSE_ANSWER: u32 = CTRL + 4;
const ATTRIBUTES: u32 = CTRL + 8;
const LAST_ERROR: u32 = CTRL + 0xc;
/// The thread's and the global locale info, its ctype table at +0x100 (no lead bytes).
const LOCINFO: u32 = ST + 0xa00;
/// The handle table's first block.
const IOINFO: u32 = 0x0507_0000;

/// `_iob`'s first stream, `stdout`, one in the middle and its last.
const IOB: u32 = 0x011c_1a08;
const STDOUT: u32 = IOB + 0x20;
const IOB_MIDDLE: u32 = IOB + 0x20 * 5;
const IOB_LAST: u32 = 0x011c_1c68;

/// The lock table (`_lock`'s sections), `__mtinitlocknum`'s start-up word, `__pioinfo`,
/// `_nhandle`, `__badioinfo`, `__piob` and `_nstream`.
const LOCK_TABLE: u32 = 0x011c_28a8;
const LOCKS_READY: u32 = 0x0127_05bc;
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const BAD_IOINFO: u32 = 0x011c_26f0;
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
/// `__ptlocinfo`, the global locale info.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
/// `__lookuptable`'s page (`010f3080`, `_output_l`'s classes and states).
const LOOKUP_TABLE: u32 = 0x010f_3000;
/// The import slot of `CreateFileA`, which `__tsopen_nolock` reads and calls.
const CREATE_FILE_A: u32 = 0x00fd_f088;

/// The callee the translations reach with a plain Rust call: `memcpy`.
const MEMCPY: u32 = 0x00ec_44d0;
/// `_malloc_crt`.
const MALLOC_CRT: u32 = 0x00ed_0cdf;

/// The handles: open (3), open in a text mode (4), open for unicode (5), not open (6), a device
/// (7).
const OPEN: u32 = 3;
const TEXT_MODE: u32 = 4;
const UNICODE: u32 = 5;
const CLOSED: u32 = 6;
const DEVICE: u32 = 7;

/// What `_write_nolock` answers for `count` bytes, by the mode word: all of them, four fewer, -1,
/// one more.
fn written(mode: u32, count: u32) -> u32 {
    match mode {
        0 => count,
        1 => count.saturating_sub(4),
        2 => 0xffff_ffff,
        _ => count + 1,
    }
}

/// [`world`], the streams' page, the handle table, the lock table and the stand-ins.
fn streams(e: &mut Engine) {
    world(e);
    e.map(ST, 0x1000);
    e.map(IOINFO, 0x1000);
    for i in 0..0x100u32 {
        e.mem.set_u8(DATA + i, (0x7c + i) as u8);
    }
    for n in 0..0x24u32 {
        e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.mem.set_u32(LOCKS_READY, 1);
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(NHANDLE, 0x20);
    for handle in 0..0x20u32 {
        e.mem.set_u32(IOINFO + 0x40 * handle + 8, 1);
    }
    for handle in [OPEN, TEXT_MODE, UNICODE, DEVICE] {
        e.mem.set_u32(IOINFO + 0x40 * handle, 0x700 + handle);
        e.mem.set_u8(IOINFO + 0x40 * handle + 4, 1);
    }
    e.mem.set_u8(IOINFO + 0x40 * DEVICE + 4, 0x41);
    e.mem.set_u8(IOINFO + 0x40 * TEXT_MODE + 0x24, 0x01);
    e.mem.set_u8(IOINFO + 0x40 * UNICODE + 0x24, 0x80);
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(0x00fd_f160, |e, a| {
        log(e, 0xf160, a[0]);
        ret(e.mem.u32(ATTRIBUTES))
    });
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00fd_f07c, |e, a| {
        log(e, 0xf07c, a[0]);
        ret(e.mem.u32(CLOSE_ANSWER))
    });
    e.register(0x00ed_c010, |e, a| {
        for w in &a[..3] {
            log(e, 0xc010, *w);
        }
        ret(written(e.mem.u32(WRITE_MODE), a[2]))
    });
    e.register(0x00ec_dd3e, |e, a| {
        for w in &a[..5] {
            log(e, 0xdd3e, *w);
        }
        ret(0x2a)
    });
}

/// What `_fsopen` reaches beneath `_getstream` and `_openfile`: `__piob` holding `_iob`'s streams
/// and then [`STREAM`], every one in use (`_IOWRT`) but `free` (none for 0); the import table's
/// words (their slots' own addresses); `CreateFileA`, which opens a path that starts with `H` and
/// no other (`GetLastError` then says `ERROR_FILE_NOT_FOUND`); `GetFileType`, a disk file; and
/// `_get_fmode`, the text default.
fn opening(e: &mut Engine, free: u32) {
    e.map(0x00fd_f000, 0x1000);
    e.map(0x0127_1000, 0x1000);
    for slot in (0x00fd_f000..0x00fd_f400).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    e.mem.set_cstr(W_MODE, b"w");
    e.mem.set_cstr(RB_MODE, b"rb");
    e.mem.set_cstr(A_MODE, b"a");
    e.mem.set_u32(PIOB, PIOB_ARRAY);
    e.mem.set_u32(NSTREAM, 0x15);
    for slot in 0..0x15u32 {
        let at = if slot < 0x14 {
            IOB + 0x20 * slot
        } else {
            STREAM
        };
        e.mem.set_u32(PIOB_ARRAY + 4 * slot, at);
        e.mem.set_u32(at + 0xc, if at == free { 0 } else { 2 });
    }
    e.mem.set_u32(LAST_ERROR, 2);
    e.register(CREATE_FILE_A, |e, a| {
        let first = u32::from(e.mem.u8(a[0]));
        for w in [first, a[1], a[2], a[4], a[5]] {
            log(e, 0xf088, w);
        }
        ret(if first == u32::from(b'H') {
            0x0bad_0001
        } else {
            0xffff_ffff
        })
    });
    e.register(0x00fd_f200, |e, a| {
        log(e, 0xf200, a[0]);
        ret(1)
    });
    e.register(0x00ee_6236, |e, a| {
        log(e, 0x6236, 0);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
}

/// What `_output_l` reads: `__lookuptable` (all zero, so every character of a format is written as
/// it is) and the thread's locale info, the global one ([`LOCINFO`]).
fn printing(e: &mut Engine) {
    e.map(LOOKUP_TABLE, 0x1000);
    e.mem.set_u32(LOCINFO + 0xc8, LOCINFO + 0x100);
    e.mem.set_u32(PTD + 0x6c, LOCINFO);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, LOCINFO);
}

/// A stream at `at`: its pointer `held` bytes past its buffer, `room` left, the flags, the handle
/// and the buffer size.
fn stream(e: &mut Engine, at: u32, held: u32, room: u32, flags: u32, handle: u32, size: u32) {
    e.mem.set_u32(at, BUFFER.wrapping_add(held));
    e.mem.set_u32(at + 4, room);
    e.mem.set_u32(at + 8, BUFFER);
    e.mem.set_u32(at + 0xc, flags);
    e.mem.set_u32(at + 0x10, handle);
    e.mem.set_u32(at + 0x18, size);
}

#[test]
fn iob_func() {
    Diff::new(entry!(0x00ec_df44, crt_a::iob_func() -> Ptr))
        .common()
        .setup(|e, _| {
            streams(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn get_printf_count_output() {
    Diff::new(entry!(0x00ec_9df9, stdio::get_printf_count_output() -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x1234_5678, 0, 0xffff_ffff, 0x8000_0001]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            streams(e);
            let cookie = case.word(0);
            let word = match case.word(1) {
                0 => cookie | 1,
                1 => cookie,
                2 => cookie & !1,
                _ => 1,
            };
            e.mem.set_u32(0x011c_16bc, cookie);
            e.mem.set_u32(0x0126_fda8, word);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn vsnprintf() {
    Diff::new(entry!(
        0x00ec_ddf1,
        stdio::vsnprintf(Ptr, u32, Ptr, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[0x10, 0, 0xffff_ffff]),
        Input::Of(&[PAGE + 0x10, 0]),
        Input::Of(&[DATA, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        case.words()
    })
    .run()
    .assert_same();
}

/// The streams `_lock_file` tells apart: `_iob`'s first, middle and last, the bytes just outside
/// it, and a stream of its own.
const LOCKED_STREAMS: &[u32] = &[IOB, IOB_MIDDLE, IOB_LAST, IOB - 1, IOB_LAST + 1, STREAM];

#[test]
fn lock_file() {
    Diff::new(entry!(0x00ec_e01b, stdio::lock_file(Ptr)))
        .common()
        .inputs(&[
            Input::Of(LOCKED_STREAMS),
            Input::Of(&[0, 0x8000, 0x7fff_ffff, 0x48]),
        ])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(case.word(0) + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_file() {
    Diff::new(entry!(0x00ec_e08e, stdio::unlock_file(Ptr)))
        .common()
        .inputs(&[
            Input::Of(LOCKED_STREAMS),
            Input::Of(&[0, 0x8000, 0xffff_ffff, 0x8048]),
        ])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(case.word(0) + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The indexes `_lock_file2` tells apart: below 20, 20 and above, negative.
const INDEXES: &[u32] = &[3, 0, 0x13, 0x14, 0x15, 0x100, 0xffff_ffff, 0xffff_fff6];

#[test]
fn lock_file2() {
    Diff::new(entry!(0x00ec_e05c, stdio::lock_file2(i32, Ptr)))
        .common()
        .inputs(&[Input::Of(INDEXES), Input::Of(&[0, 0x8000, 0x7fff_7fff])])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(STREAM + 0xc, case.word(1));
            vec![case.word(0), STREAM]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_file2() {
    Diff::new(entry!(0x00ec_e0ca, stdio::unlock_file2(i32, Ptr)))
        .common()
        .inputs(&[Input::Of(INDEXES), Input::Of(&[0, 0x8000, 0xffff_ffff])])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(STREAM + 0xc, case.word(1));
            vec![case.word(0), STREAM]
        })
        .run()
        .assert_same();
}

/// `_flush` of every kind of stream, its bytes written by `_write` to a handle open, not open or
/// -2, whose `_write_nolock` writes all, fewer or fails.
#[test]
fn flush() {
    Diff::new(entry!(0x00ec_d8e6, stdio::flush(Ptr) -> i32))
        .common()
        .max_cases(400)
        .inputs(&[
            Input::Of(&[0x0a, 0x102, 0x8a, 0x2, 0x9, 0xb, 0x88, 0x1a]),
            Input::Of(&[5, 0, 0x8000_0000, 0xffff_fff0]),
            Input::Of(&[OPEN, CLOSED, 0xffff_fffe, 0x40]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            streams(e);
            stream(e, STREAM, case.word(1), 0x10, case.word(0), case.word(2), 8);
            e.mem.set_u32(WRITE_MODE, case.word(3));
            vec![STREAM]
        })
        .run()
        .assert_same();
}

/// A stream at [`STREAM`] for `_fclose_nolock`: [`stream`] with a buffer from `_malloc_crt`, which
/// `_freebuf` frees when the stream owns it.
fn closing(e: &mut Engine, flags: u32, handle: u32) {
    let buffer = e.call(MALLOC_CRT, &args![8u32]).u32();
    stream(e, STREAM, 0, 0x10, flags, handle, 8);
    e.mem.set_u32(STREAM, buffer);
    e.mem.set_u32(STREAM + 8, buffer);
}

/// `_fclose_nolock` of a stream in use or not, on a handle whose `CloseHandle` works or fails
/// (`ERROR_INVALID_HANDLE`) and on one not open, which `_close` refuses. A stream being written
/// holds nothing, so its flush writes nothing. The temporary name is in
/// [`fclose_nolock_frees_the_name`].
#[test]
fn fclose_nolock() {
    Diff::new(entry!(0x00ec_9890, stdio::fclose_nolock(Ptr) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0x0a, 0x1, 0x2, 0x80, 0x83, 0x4, 0, 0x40, 0x8009]),
            Input::Of(&[OPEN, CLOSED]),
            Input::Of(&[1, 0]),
            Input::Of(&[STREAM, 0]),
        ])
        .setup(|e, case| {
            streams(e);
            closing(e, case.word(0), case.word(1));
            e.mem.set_u32(CLOSE_ANSWER, case.word(2));
            e.mem.set_u32(LAST_ERROR, 6);
            vec![case.word(3)]
        })
        .run()
        .assert_same();
}

/// `_fclose_nolock` of a stream with a temporary file's name, whose `CloseHandle` works or fails:
/// the name is freed by `free` (`00ecd291`, overridable), which the translation calls plainly and
/// the typed version by address, so a [`Diff`] can't list it either way. Run both by hand: the same
/// answer, stream and heap, and the typed version's call to `free` with the name.
#[test]
fn fclose_nolock_frees_the_name() {
    for close in [1u32, 0] {
        let run = |typed: bool| {
            let mut e = Engine::new_untyped_for_test();
            streams(&mut e);
            closing(&mut e, 0x1, OPEN);
            e.mem.set_u32(CLOSE_ANSWER, close);
            e.mem.set_u32(LAST_ERROR, 6);
            let name = e.call(MALLOC_CRT, &args![8u32]).u32();
            assert_ne!(name, 0);
            e.mem.set_u32(STREAM + 0x1c, name);
            e.call_log = Some(Vec::new());
            let result = if typed {
                stdio::fclose_nolock(&mut e, Ptr::new(STREAM))
            } else {
                e.call(0x00ec_9890, &args![STREAM]).i32()
            };
            let frees: Vec<Vec<u32>> = e
                .call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|c| c.0 == 0x00ec_d291)
                .map(|c| c.1.clone())
                .collect();
            let page = e.mem.bytes(ST, 0x40);
            let kept = e.mem.asked_size(name).is_some();
            (result, page, kept, e.mem.u32(LOG), name, frees)
        };
        let (result, page, kept, logged, name, _) = run(false);
        let (typed_result, typed_page, typed_kept, typed_logged, typed_name, frees) = run(true);
        assert_eq!(
            (result, &page, kept, logged, name),
            (
                typed_result,
                &typed_page,
                typed_kept,
                typed_logged,
                typed_name
            )
        );
        assert_eq!(kept, close == 0);
        let expected: Vec<Vec<u32>> = if close != 0 {
            vec![vec![name]]
        } else {
            Vec::new()
        };
        assert_eq!(frees, expected);
    }
}

/// The paths `_fsopen` tells apart: a name `CreateFileA` opens, one it can't, an empty one, none.
const NAMES: &[u32] = &[PAGE + 0x10, PAGE + 0x20, PAGE, 0];
/// The modes: to write, to read in binary, to append, one that isn't a mode, an empty one, none.
const OPEN_MODES: &[u32] = &[W_MODE, RB_MODE, A_MODE, PAGE + 0x10, PAGE, 0];
/// The streams `_getstream` finds free ([`opening`]): one of its own, one of `_iob`, none.
const GOT: &[u32] = &[STREAM, IOB_MIDDLE, 0];

#[test]
fn fsopen() {
    Diff::new(entry!(0x00ec_9983, stdio::fsopen(Ptr, Ptr, u32) -> Ptr))
        .common()
        .inputs(&[
            Input::Of(NAMES),
            Input::Of(OPEN_MODES),
            Input::Of(&[0x40, 0x10]),
            Input::Of(GOT),
        ])
        .setup(|e, case| {
            streams(e);
            opening(e, case.word(3));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn fopen() {
    Diff::new(entry!(0x00ec_9a47, stdio::fopen(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(NAMES), Input::Of(OPEN_MODES), Input::Of(GOT)])
        .setup(|e, case| {
            streams(e);
            opening(e, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The streams `_fwrite_nolock` is tried on, by kind: (flags, room, buffer size). Read streams,
/// which `_flsbuf` refuses unless at their end; one being written without a buffer, which
/// `_flsbuf` gets one; one being written with its buffer full, whose held bytes `_flush` or
/// `_flsbuf` write; and unbuffered ones, one with a size below zero.
const WRITERS: &[(u32, u32, u32)] = &[
    (0x2, 0, 8),
    (0x10b, 4, 8),
    (0x10b, 0x40, 8),
    (0x10b, 0xffff_ffff, 8),
    (0x4, 0, 0),
    (0x4, 0, 2),
    (0x109, 0, 0),
    (0x9, 2, 0xffff_fff0),
    (0xa, 0, 8),
    (0x6, 0, 0xffff_fff0),
    (0x99, 0, 8),
];

/// The (element size, count) pairs `_fwrite_nolock` is tried with: a few elements, one, none of
/// either, more than a buffer, and more than a word can count (refused). The bytes stay in the
/// streams' page.
const SHAPES: &[(u32, u32)] = &[
    (4, 5),
    (1, 1),
    (0, 5),
    (4, 0),
    (3, 3),
    (1, 0x13),
    (2, 0x30),
    (0x10, 0x1000_0000),
    (4, 0x4000_0000),
];

/// `_fwrite_nolock` of every size and count through every kind of stream ([`WRITERS`]), holding
/// none or three bytes, with the `_write_nolock` under `_write` and `_flsbuf` answering all, part
/// or failing.
#[test]
fn fwrite_nolock() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMCPY])
    .max_cases(600)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 3]),
        Input::Of(&[DATA, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        let kind = case.word(1) as usize;
        let at = if let Some(&(flags, room, size)) = WRITERS.get(kind) {
            stream(e, STREAM, case.word(3), room, flags, OPEN, size);
            STREAM
        } else {
            0
        };
        e.mem.set_u32(WRITE_MODE, case.word(2));
        let (size, count) = SHAPES[case.word(0) as usize];
        vec![case.word(4), size, count, at]
    })
    .run()
    .assert_same();
}

/// `_fwrite_nolock` at the edge of its refusal, for sizes that divide `0xffffffff` and sizes that
/// don't: the largest count it takes (`0xffffffff / size`) and the next, refused. A taken count goes
/// to an unbuffered stream with a buffer size of 0, so the whole `size * count` is one `_write`,
/// whose `_write_nolock` writes all, part or nothing.
#[test]
fn fwrite_nolock_count_edge() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 7, 0x10, 0x18, 0xffff_ffff]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        stream(e, STREAM, 0, 0, 0x4, OPEN, 0);
        e.mem.set_u32(WRITE_MODE, case.word(2));
        let size = case.word(0);
        vec![DATA, size, u32::MAX / size + case.word(1), STREAM]
    })
    .run()
    .assert_same();
}

/// `_fwrite_nolock` with a buffer whose bytes `_flush` can't write: the elements written answer.
/// Its flush writes through `_write`, whose `_write_nolock` writes fewer or fails, and every case
/// stops there, before `_fwrite_nolock`'s own call of it.
#[test]
fn fwrite_nolock_flush_fails() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMCPY])
    .inputs(&[
        Input::Of(&[1, 2, 4]),
        Input::Of(&[0x20, 0x11]),
        Input::Of(&[0, 4]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        stream(e, STREAM, 6, case.word(2), 0x10a, OPEN, 8);
        e.mem.set_u32(WRITE_MODE, case.word(3));
        vec![DATA, case.word(0), case.word(1), STREAM]
    })
    .run()
    .assert_same();
}

/// `fwrite` of nothing, to no stream, and to a stream of its own or of `_iob` that writes all or
/// fails.
#[test]
fn fwrite() {
    Diff::new(entry!(
        0x00ec_b086,
        stdio::fwrite(Ptr, u32, u32, Ptr) -> u32
    ))
    .common()
    .translation_calls_plainly(&[MEMCPY])
    .inputs(&[
        Input::Of(&[4, 0]),
        Input::Of(&[3, 0]),
        Input::Of(&[STREAM, IOB_MIDDLE, 0]),
        Input::Of(&[0, 2]),
        Input::Of(&[DATA, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        let at = case.word(2);
        if at != 0 {
            stream(e, at, 0, 0, 0x4, OPEN, 0);
        }
        e.mem.set_u32(WRITE_MODE, case.word(3));
        vec![case.word(4), case.word(0), case.word(1), at]
    })
    .run()
    .assert_same();
}

/// `fprintf` to no stream or with no format, to a string stream, and to a stream of its own or
/// `stdout` whose handle is open, a device (`_stbuf` lends `stdout` its buffer, which `_ftbuf`
/// flushes), in a text mode, for unicode or -1 or -2 (`__badioinfo`, in a text mode or not), with
/// none to three arguments. `_output_l` writes the format ([`printing`]) through `_flsbuf` or the
/// lent buffer.
#[test]
fn fprintf() {
    Diff::new((0x00ec_9774, stdio::fprintf_entry as AbiFn))
        .common()
        .max_cases(450)
        .inputs(&[
            Input::Of(&[STREAM, STDOUT, 0]),
            Input::Of(&[PAGE + 0x10, 0]),
            Input::Of(&[0x2, 0x42]),
            Input::Of(&[OPEN, DEVICE, TEXT_MODE, UNICODE, 0xffff_ffff, 0xffff_fffe]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, case| {
            streams(e);
            printing(e);
            let at = case.word(0);
            if at != 0 {
                stream(e, at, 0, 0, case.word(2), case.word(3), 0);
            }
            e.mem.set_u8(BAD_IOINFO + 0x24, case.word(4) as u8);
            let mut words = vec![at, case.word(1)];
            words.extend(
                [0x1111, 0x2222_0000, 0xffff_ffff]
                    .iter()
                    .take(case.word(5) as usize),
            );
            words
        })
        .run()
        .assert_same();
}

/// The modes `_access_s` tells apart: existence, write, read, both, and others.
const MODES: &[u32] = &[2, 0, 4, 6, 1, 8, 0x8000_0002];
/// The attributes it tells apart: none, plain, read-only, a read-only directory, a directory, and
/// read-only with others.
const ATTRIBUTE_WORDS: &[u32] = &[1, 0xffff_ffff, 0, 0x11, 0x10, 0x21, 0x80];

#[test]
fn access_s() {
    Diff::new(entry!(0x00ec_be7c, stdio::access_s(Ptr, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[PAGE + 0x10, 0]),
            Input::Of(MODES),
            Input::Of(ATTRIBUTE_WORDS),
            Input::Of(&[2, 5]),
        ])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(ATTRIBUTES, case.word(2));
            e.mem.set_u32(LAST_ERROR, case.word(3));
            vec![case.word(0), case.word(1)]
        })
        .max_cases(300)
        .run()
        .assert_same();
}

#[test]
fn access() {
    Diff::new(entry!(0x00ec_bf05, stdio::access(Ptr, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[PAGE + 0x10, 0]),
            Input::Of(MODES),
            Input::Of(ATTRIBUTE_WORDS),
        ])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(ATTRIBUTES, case.word(2));
            e.mem.set_u32(LAST_ERROR, 2);
            vec![case.word(0), case.word(1)]
        })
        .max_cases(300)
        .run()
        .assert_same();
}
