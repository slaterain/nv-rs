//! The streams (`engine_typed::crt::stdio` and the reading side, `stdio_b`), each against its
//! translation.
//!
//! The streams, their buffers and the bytes written sit in a page of their own ([`ST`]); the handle
//! table (`__pioinfo`) has one block of entries ([`IOINFO`]); the lock table's sections are all set
//! up, so `_lock` only enters them. What stands in, each logging its words and answering what the
//! case's control words ([`CTRL`]) say: the critical-section imports, `GetFileAttributesA`,
//! `GetLastError` and, where a flush reaches it, `WriteFile` ([`write_file`]). In the tests that
//! name the C runtime's family, its members (`_write`, `_fileno`, `__doserrno`, `_dosmaperr`, the
//! invalid-parameter report, `_lock`, `_unlock`) run as natives on the typed side and translated on
//! the other; the translations call them all by address. The tests
//! that reach `_openfile`, `_output_l`, `_close`, `_freebuf`, `_getstream`, `_stbuf`, `_ftbuf`,
//! `_flsbuf`, `_write_nolock` or `_vsnprintf_l` (natives with tests of their own) stand those in
//! and name no family of the C runtime ([`Io`]). There every member runs translated on both sides,
//! so the typed callers' direct calls into the members are compared in the other tests and suites,
//! not in these. The reading side's tests stand in `ReadFile`, `SetFilePointer`,
//! `MultiByteToWideChar`, `MoveFileA`, `__malloc_crt` and `free` too ([`readers`]); those that read
//! through `_filbuf` (the family's) stand it in as well and go by address.

use super::*;
use engine_typed::crt::{stdio, stdio_b};

/// The page of the streams: the stream, its buffer, the bytes written and the control words.
const ST: u32 = 0x0506_0000;
const STREAM: u32 = ST;
const BUFFER: u32 = ST + 0x100;
const DATA: u32 = ST + 0x400;
/// The stand-ins' control words: `_write`'s and `_write_nolock`'s answer, `_flsbuf`'s, `_close`'s,
/// `_getstream`'s stream, the attributes, the Windows error.
const CTRL: u32 = ST + 0x800;
const WRITE_MODE: u32 = CTRL;
const FLSBUF_MODE: u32 = CTRL + 4;
const CLOSE_ANSWER: u32 = CTRL + 8;
const GETSTREAM_ANSWER: u32 = CTRL + 0xc;
const ATTRIBUTES: u32 = CTRL + 0x10;
const LAST_ERROR: u32 = CTRL + 0x14;
/// The handle table's first block.
const IOINFO: u32 = 0x0507_0000;

/// `_iob`'s first stream, one in the middle and its last.
const IOB: u32 = 0x011c_1a08;
const IOB_MIDDLE: u32 = IOB + 0x20 * 5;
const IOB_LAST: u32 = 0x011c_1c68;

/// The lock table (`_lock`'s sections), `__pioinfo`, `_nhandle` and `__badioinfo`.
const LOCK_TABLE: u32 = 0x011c_28a8;
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const BAD_IOINFO: u32 = 0x011c_26f0;

/// `memcpy`, which the translations reach with a plain Rust call.
const MEMCPY: u32 = 0x00ec_44d0;
/// `_write`, a native of this family that some tests stand in.
const WRITE: u32 = 0x00ed_c743;

/// The handles: open (3), open in a text mode (4), open for unicode (5), not open (6).
const OPEN: u32 = 3;
const TEXT_MODE: u32 = 4;
const UNICODE: u32 = 5;
const CLOSED: u32 = 6;

/// What `_write` (or `_write_nolock`) answers for `count` bytes, by the mode word: all of them, four
/// fewer, -1, one more.
fn written(mode: u32, count: u32) -> u32 {
    match mode {
        0 => count,
        1 => count.saturating_sub(4),
        2 => 0xffff_ffff,
        _ => count + 1,
    }
}

/// `WriteFile(handle, bytes, count, written out, overlapped)` under the family's `_write_nolock`:
/// its handle, count and bytes logged; by the mode word ([`written`]) it fails (-1, answering 0,
/// `GetLastError` saying why) or claims that many bytes written.
fn write_file(e: &mut Engine) {
    e.register(0x00fd_f0dc, |e, a| {
        log(e, 0xf0dc, a[0]);
        log(e, 0xf0dc, a[2]);
        for i in 0..a[2].min(0x20) {
            let byte = e.mem.u8(a[1] + i);
            log(e, 0xf0dd, u32::from(byte));
        }
        let count = written(e.mem.u32(WRITE_MODE), a[2]);
        if count == u32::MAX {
            return ret(0);
        }
        e.mem.set_u32(a[3], count);
        ret(1)
    });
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
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(NHANDLE, 0x20);
    for handle in [OPEN, TEXT_MODE, UNICODE] {
        e.mem.set_u8(IOINFO + 0x40 * handle + 4, 1);
        e.mem.set_u32(IOINFO + 0x40 * handle + 8, 1);
    }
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
}

/// `_openfile`, `_output_l`, `_close`, `_freebuf`, `_getstream`, `_stbuf`, `_ftbuf`, `_flsbuf` and
/// `_write_nolock`: natives of this family with suites of their own (`typed_crt_lowio`,
/// `typed_crt_stream`, `typed_crt_output`, `typed_crt`). The tests that reach them name no
/// family of the C runtime ([`Io::io`]), so they stand in here, each logging its words and answering
/// what the case's control words say.
fn io_stand_ins(e: &mut Engine) {
    e.register(0x00ed_c010, |e, a| {
        for w in &a[..3] {
            log(e, 0xc010, *w);
        }
        ret(written(e.mem.u32(WRITE_MODE), a[2]))
    });
    e.register(0x00ed_8238, |e, a| {
        for w in &a[..4] {
            log(e, 0x8238, *w);
        }
        ret(if e.mem.u8(a[0]) == b'H' { a[3] } else { 0 })
    });
    e.register(0x00ed_2f21, |e, a| {
        for w in &a[..3] {
            log(e, 0x2f21, *w);
        }
        for i in 0..3 {
            let word = e.mem.u32(a[3] + 4 * i);
            log(e, 0x2f22, word);
        }
        ret(0x11)
    });
    e.register(0x00ed_813a, |e, a| {
        log(e, 0x813a, a[0]);
        ret(e.mem.u32(CLOSE_ANSWER))
    });
    e.register(0x00ed_8207, |e, a| {
        log(e, 0x8207, a[0]);
        ret(0)
    });
    e.register(0x00ed_8501, |e, _| {
        log(e, 0x8501, 0);
        ret(e.mem.u32(GETSTREAM_ANSWER))
    });
    e.register(0x00ed_7d48, |e, a| {
        log(e, 0x7d48, a[0]);
        ret(0x55)
    });
    e.register(0x00ed_7de4, |e, a| {
        log(e, 0x7de4, a[0]);
        log(e, 0x7de4, a[1]);
        ret(0)
    });
    e.register(0x00ed_2d64, |e, a| {
        log(e, 0x2d64, a[0]);
        log(e, 0x2d64, a[1]);
        let size = match e.mem.u32(FLSBUF_MODE) {
            1 => return ret(0xffff_ffff),
            2 => 0,
            3 => 0xffff_ff00,
            4 => 3,
            _ => e.mem.u32(a[1] + 0x18),
        };
        e.mem.set_u32(a[1] + 0x18, size);
        ret(a[0] & 0xff)
    });
}

/// The tests that reach the stand-ins of [`io_stand_ins`]: [`Common::common`] without the C
/// runtime's family, so every call into it goes by address on both sides, its words compared, and
/// what each of its natives does is compared in its own test.
pub(super) trait Io {
    fn io(self) -> Diff;
}

impl Io for Diff {
    fn io(self) -> Diff {
        let members: Vec<u32> = (crt::CRT.funcs)().iter().map(|f| f.0).collect();
        self.family(&leaf::LEAVES)
            .goes_by_address(&members)
            .max_calls(MAX_CALLS)
            .max_cases(160)
    }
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
    .io()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[0x10, 0, 0xffff_ffff]),
        Input::Of(&[PAGE + 0x10, 0]),
        Input::Of(&[DATA, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        e.register(0x00ec_dd3e, |e, a| {
            for w in &a[..5] {
                log(e, 0xdd3e, *w);
            }
            ret(0x2a)
        });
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

/// `_flush` of every kind of stream, its bytes written by the real `_write` to a handle open, not
/// open or -2, whose `_write_nolock` writes all, fewer or fails.
#[test]
fn flush() {
    Diff::new(entry!(0x00ec_d8e6, stdio::flush(Ptr) -> i32))
        .io()
        .max_cases(400)
        .inputs(&[
            Input::Of(&[0x0a, 0x102, 0x8a, 0x2, 0x9, 0xb, 0x88, 0x1a]),
            Input::Of(&[5, 0, 0x8000_0000, 0xffff_fff0]),
            Input::Of(&[OPEN, CLOSED, 0xffff_fffe, 0x40]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
            stream(e, STREAM, case.word(1), 0x10, case.word(0), case.word(2), 8);
            e.mem.set_u32(WRITE_MODE, case.word(3));
            vec![STREAM]
        })
        .run()
        .assert_same();
}

/// `_fclose_nolock` of a stream in use or not, whose close works or fails. A stream being written
/// holds nothing, so its flush writes nothing (`_flush` writes through `_fileno` and `_write`). The
/// temporary name is in [`fclose_nolock_frees_the_name`].
#[test]
fn fclose_nolock() {
    Diff::new(entry!(0x00ec_9890, stdio::fclose_nolock(Ptr) -> i32))
        .io()
        .inputs(&[
            Input::Of(&[0x0a, 0x1, 0x2, 0x80, 0x83, 0x4, 0, 0x40, 0x8009]),
            Input::Of(&[0, 0xffff_ffff, 0x8000_0000, 1]),
            Input::Of(&[STREAM, 0]),
        ])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
            stream(e, STREAM, 0, 0x10, case.word(0), OPEN, 8);
            e.mem.set_u32(CLOSE_ANSWER, case.word(1));
            vec![case.word(2)]
        })
        .run()
        .assert_same();
}

/// `_fclose_nolock` of a stream with a temporary file's name, closed or not: the name is freed by
/// `free` (`00ecd291`, overridable), which the translation calls plainly and the typed version by
/// address, so a [`Diff`] can't list it either way. Run both by hand: the same answer, stream and
/// heap, and the typed version's call to `free` with the name.
#[test]
fn fclose_nolock_frees_the_name() {
    for close in [0u32, 0xffff_ffff] {
        let run = |typed: bool| {
            let mut e = Engine::new_untyped_for_test();
            streams(&mut e);
            io_stand_ins(&mut e);
            stream(&mut e, STREAM, 0, 0x10, 0x1, OPEN, 8);
            e.mem.set_u32(CLOSE_ANSWER, close);
            let name = e.call(0x00ed_0cdf, &args![8u32]).u32();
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
        assert_eq!(kept, close != 0);
        let expected: Vec<Vec<u32>> = if close == 0 {
            vec![vec![name]]
        } else {
            Vec::new()
        };
        assert_eq!(frees, expected);
    }
}

/// The paths and modes `_fsopen` tells apart: a name `_openfile` opens, one it can't, an empty
/// one, none.
const NAMES: &[u32] = &[PAGE + 0x10, PAGE + 0x20, PAGE, 0];
/// The streams `_getstream` answers: one of its own, one of `_iob`, none.
const GOT: &[u32] = &[STREAM, IOB_MIDDLE, 0];

#[test]
fn fsopen() {
    Diff::new(entry!(0x00ec_9983, stdio::fsopen(Ptr, Ptr, u32) -> Ptr))
        .io()
        .inputs(&[
            Input::Of(NAMES),
            Input::Of(NAMES),
            Input::Of(&[0x40, 0x10]),
            Input::Of(GOT),
        ])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
            e.mem.set_u32(GETSTREAM_ANSWER, case.word(3));
            e.mem.set_u32(IOB_MIDDLE + 0xc, 0x8000);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn fopen() {
    Diff::new(entry!(0x00ec_9a47, stdio::fopen(Ptr, Ptr) -> Ptr))
        .io()
        .inputs(&[Input::Of(NAMES), Input::Of(NAMES), Input::Of(GOT)])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
            e.mem.set_u32(GETSTREAM_ANSWER, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The streams `_fwrite_nolock` is tried on, by kind: (flags, room, buffer size). None is being
/// written (flags & 3 is not 2), so its flush writes nothing: that one is
/// [`fwrite_nolock_flush_fails`].
const WRITERS: &[(u32, u32, u32)] = &[
    (0x2, 0, 8),
    (0x10b, 4, 8),
    (0x10b, 0x40, 8),
    (0x10b, 0xffff_ffff, 8),
    (0x4, 0, 0),
    (0x4, 0, 2),
    (0x109, 0, 0),
    (0x9, 2, 0xffff_fff0),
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

/// `_fwrite_nolock` of every size and count through every kind of stream ([`WRITERS`]), with
/// `_write` and `_flsbuf` answering all, part or failing.
#[test]
fn fwrite_nolock() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .io()
    .translation_calls_plainly(&[MEMCPY])
    .max_cases(600)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[1, 0, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[DATA, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        io_stand_ins(e);
        e.register(WRITE, |e, a| {
            for w in &a[..3] {
                log(e, 0xc743, *w);
            }
            ret(written(e.mem.u32(WRITE_MODE), a[2]))
        });
        let kind = case.word(1) as usize;
        let at = if let Some(&(flags, room, size)) = WRITERS.get(kind) {
            stream(e, STREAM, 0, room, flags, OPEN, size);
            STREAM
        } else {
            0
        };
        e.mem.set_u32(WRITE_MODE, case.word(2));
        e.mem.set_u32(FLSBUF_MODE, case.word(3));
        let (size, count) = SHAPES[case.word(0) as usize];
        vec![case.word(4), size, count, at]
    })
    .run()
    .assert_same();
}

/// `_fwrite_nolock` at the edge of its refusal, for sizes that divide `0xffffffff` and sizes that
/// don't: the largest count it takes (`0xffffffff / size`) and the next, refused. A taken count goes
/// to an unbuffered stream with a buffer size of 0, so the whole `size * count` is one `_write`,
/// which writes all, part or nothing.
#[test]
fn fwrite_nolock_count_edge() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .io()
    .inputs(&[
        Input::Of(&[3, 7, 0x10, 0x18, 0xffff_ffff]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        io_stand_ins(e);
        e.register(WRITE, |e, a| {
            for w in &a[..3] {
                log(e, 0xc743, *w);
            }
            ret(written(e.mem.u32(WRITE_MODE), a[2]))
        });
        stream(e, STREAM, 0, 0, 0x4, OPEN, 0);
        e.mem.set_u32(WRITE_MODE, case.word(2));
        let size = case.word(0);
        vec![DATA, size, u32::MAX / size + case.word(1), STREAM]
    })
    .run()
    .assert_same();
}

/// `_fwrite_nolock` with a buffer whose bytes `_flush` can't write: the elements written answer.
/// Its flush writes through `_write` (translated on both sides here: [`Io`]), and every case stops
/// there, before `_fwrite_nolock`'s own call of it.
#[test]
fn fwrite_nolock_flush_fails() {
    Diff::new(entry!(
        0x00ec_af24,
        stdio::fwrite_nolock(Ptr, u32, u32, Ptr) -> u32
    ))
    .io()
    .translation_calls_plainly(&[MEMCPY])
    .inputs(&[
        Input::Of(&[1, 2, 4]),
        Input::Of(&[0x20, 0x11]),
        Input::Of(&[0, 4]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        io_stand_ins(e);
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
    .io()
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
        io_stand_ins(e);
        e.register(WRITE, |e, a| {
            for w in &a[..3] {
                log(e, 0xc743, *w);
            }
            ret(written(e.mem.u32(WRITE_MODE), a[2]))
        });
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

/// `fprintf` to no stream or with no format, to a string stream, and to a stream of its own or of
/// `_iob` whose handle is open, in a text mode, for unicode or -1 or -2 (`__badioinfo`, in a text
/// mode or not), with none to three arguments.
#[test]
fn fprintf() {
    Diff::new((0x00ec_9774, stdio::fprintf_entry as AbiFn))
        .io()
        .max_cases(400)
        .inputs(&[
            Input::Of(&[STREAM, IOB_MIDDLE, 0]),
            Input::Of(&[PAGE + 0x10, 0]),
            Input::Of(&[0x2, 0x42]),
            Input::Of(&[OPEN, TEXT_MODE, UNICODE, 0xffff_ffff, 0xffff_fffe]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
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

// ---- The reading side (`engine_typed::crt::stdio_b`) ----

/// What the reading side's stand-ins read: the bytes `ReadFile` hands out, those `_filbuf` hands
/// out, and the buffer the handle reads go into.
const SOURCE: u32 = ST + 0x600;
const FILL: u32 = ST + 0x700;
const READ_INTO: u32 = ST + 0xa00;
/// Their control words: the source's length and position, the `ReadFile` call that fails (or, from
/// 0x100 on, claims one byte more than asked), the call count, the file position, the end,
/// `SetFilePointer`'s call that fails, its call count, `_filbuf`'s length and position, the
/// `MoveFileA` answer, whether `__malloc_crt` and `MultiByteToWideChar` fail.
const SOURCE_LENGTH: u32 = CTRL + 0x20;
const SOURCE_AT: u32 = CTRL + 0x24;
const READ_FAILS: u32 = CTRL + 0x28;
const READ_CALLS: u32 = CTRL + 0x2c;
const POSITION: u32 = CTRL + 0x30;
const END: u32 = CTRL + 0x34;
const SEEK_FAILS: u32 = CTRL + 0x38;
const SEEK_CALLS: u32 = CTRL + 0x3c;
const FILL_LENGTH: u32 = CTRL + 0x40;
const FILL_AT: u32 = CTRL + 0x44;
const MOVE_ANSWER: u32 = CTRL + 0x48;
const MALLOC_FAILS: u32 = CTRL + 0x4c;
const WIDE_FAILS: u32 = CTRL + 0x50;

/// What `ReadFile` reads, by the case's source word: CR-LF with a CR at the end and an LF after it,
/// a Ctrl-Z, an LF first and two CRs at the end, UTF-8 with a sequence cut at the end, UTF-16 with
/// CR-LF and a CR at the end, a CR then something else, nothing.
const SOURCES: &[&[u8]] = &[
    b"ab\r\ncd\r\nef",
    b"x\ry\x1az",
    b"\nfoo\r\rq",
    b"h\xc3\xa9\xe2\x82\xac\xe2\x82",
    b"a\0\r\0\n\0b\0\r\0c\0",
    b"\r\r\rx",
    b"",
];

/// The stand-ins of the reading side: `ReadFile`, `SetFilePointer`, `MultiByteToWideChar`,
/// `MoveFileA`, `__malloc_crt` and `free`, each logging its words but the stack's, and the UTF-8
/// trail-byte table. The file's bytes are [`SOURCES`]' `source`, [`filbuf_stand_in`]'s the first
/// `fill` of "xy\nz" and more.
fn readers(e: &mut Engine, source: u32, fill: u32) {
    let bytes = SOURCES[source as usize];
    e.mem.write(SOURCE, bytes);
    e.mem.set_u32(SOURCE_LENGTH, bytes.len() as u32);
    e.mem.write(FILL, b"xy\nzw\nuvtsrqponm");
    e.mem.set_u32(FILL_LENGTH, fill);
    e.mem.set_u32(POSITION, 0x40);
    e.mem.set_u32(END, 0x80);
    for c in 0..0x100u32 {
        let trail = match c {
            0xc0..=0xdf => 1,
            0xe0..=0xef => 2,
            0xf0..=0xf7 => 3,
            _ => 0,
        };
        e.mem.set_u8(0x011c_2790 + c, trail);
    }
    e.register(0x00fd_f080, |e, a| {
        log(e, 0xf080, a[0]);
        log(e, 0xf080, a[2]);
        let calls = e.mem.u32(READ_CALLS) + 1;
        e.mem.set_u32(READ_CALLS, calls);
        let fails = e.mem.u32(READ_FAILS);
        if fails == calls {
            e.mem.set_u32(a[3], 0);
            return ret(0);
        }
        let at = e.mem.u32(SOURCE_AT);
        let n = a[2].min(e.mem.u32(SOURCE_LENGTH) - at);
        for i in 0..n {
            let b = e.mem.u8(SOURCE + at + i);
            e.mem.set_u8(a[1] + i, b);
        }
        e.mem.set_u32(SOURCE_AT, at + n);
        e.mem
            .set_u32(a[3], if fails == 0x100 + calls { a[2] + 1 } else { n });
        ret(1)
    });
    e.register(0x00fd_f240, |e, a| {
        log(e, 0xf240, a[1]);
        log(e, 0xf240, a[3]);
        let calls = e.mem.u32(SEEK_CALLS) + 1;
        e.mem.set_u32(SEEK_CALLS, calls);
        if e.mem.u32(SEEK_FAILS) == calls {
            return ret(u32::MAX);
        }
        let base = match a[3] {
            0 => 0,
            1 => e.mem.u32(POSITION),
            _ => e.mem.u32(END),
        };
        let position = base.wrapping_add(a[1]);
        e.mem.set_u32(POSITION, position);
        if a[2] != 0 {
            e.mem.set_u32(a[2], 0);
        }
        ret(position)
    });
    e.register(0x00fd_f128, |e, a| {
        for w in [a[0], a[1], a[3], a[5]] {
            log(e, 0xf128, w);
        }
        if e.mem.u32(WIDE_FAILS) != 0 {
            return ret(0);
        }
        let n = a[3].min(a[5]);
        for i in 0..n {
            let b = e.mem.u8(a[2] + i);
            e.mem.set_u16(a[4] + 2 * i, u16::from(b));
        }
        ret(n)
    });
    e.register(0x00fd_f188, |e, _| {
        log(e, 0xf188, 0);
        ret(e.mem.u32(MOVE_ANSWER))
    });
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        if e.mem.u32(MALLOC_FAILS) != 0 {
            return ret(0);
        }
        let block = e.mem.alloc(a[0]);
        ret(block)
    });
    e.register(0x00ec_d291, |e, _| {
        log(e, 0xd291, 0);
        ret(0)
    });
}

/// `_filbuf` standing in, a byte of [`readers`]' fill at a time and -1 past it. It is the family's,
/// so the tests that stand it in go by address.
fn filbuf_stand_in(e: &mut Engine) {
    e.register(0x00ed_c81f, |e, a| {
        log(e, 0xc81f, a[0]);
        let at = e.mem.u32(FILL_AT);
        if at >= e.mem.u32(FILL_LENGTH) {
            return ret(u32::MAX);
        }
        e.mem.set_u32(FILL_AT, at + 1);
        ret(u32::from(e.mem.u8(FILL + at)))
    });
}

#[test]
fn rename() {
    Diff::new(entry!(0x00ec_862c, stdio_b::rename(Ptr, Ptr) -> i32))
        .common()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 2, 5, 0x50])])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            e.mem.set_u32(MOVE_ANSWER, case.word(0));
            e.mem.set_u32(LAST_ERROR, case.word(1));
            vec![PAGE + 0x10, PAGE + 0x20]
        })
        .run()
        .assert_same();
}

/// `_fopen_s` with no out pointer, and storing what `_fsopen` gives (a stream, or none with
/// `errno`).
#[test]
fn fopen_s() {
    Diff::new(entry!(
        0x00ec_9a5e,
        stdio_b::fopen_s(Ptr, Ptr, Ptr) -> u32
    ))
    .io()
    .inputs(&[
        Input::Of(&[OUT + 0x100, 0]),
        Input::Of(NAMES),
        Input::Of(&[PAGE + 0x10, 0]),
        Input::Of(GOT),
    ])
    .setup(|e, case| {
        streams(e);
        io_stand_ins(e);
        e.mem.set_u32(GETSTREAM_ANSWER, case.word(3));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn feof() {
    Diff::new(entry!(0x00ec_dacc, stdio_b::feof(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[STREAM, 0]), Input::Of(&[0x10, 0, 0x8019])])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(STREAM + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks unlock `_iob`'s streams and others.
#[test]
fn fgets_finally() {
    Diff::new(entry!(0x00ec_c244, stdio_b::fgets_finally(Ptr)))
        .common()
        .inputs(&[Input::Of(LOCKED_STREAMS), Input::Of(&[0, 0x8000])])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(case.word(0) + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fclose_finally() {
    Diff::new(entry!(0x00ec_997b, stdio_b::fclose_finally(Ptr)))
        .common()
        .inputs(&[Input::Of(LOCKED_STREAMS), Input::Of(&[0, 0x8000])])
        .setup(|e, case| {
            streams(e);
            e.mem.set_u32(case.word(0) + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `fgets` refused (a null buffer with a count, a negative count, no stream), of a count of 0 and 1,
/// from a string stream or one whose handle is open, in a text mode, for unicode, -1 or -2; the
/// line from the buffer, then from `_filbuf`, ending at a `\n`, the count or the end.
#[test]
fn fgets() {
    Diff::new(entry!(0x00ec_c104, stdio_b::fgets(Ptr, i32, Ptr) -> Ptr))
        .by_address()
        .max_cases(500)
        .inputs(&[
            Input::Of(&[OUT + 0x100, 0]),
            Input::Of(&[8, 0, 1, 2, 3, 0x20, 0xffff_ffff]),
            Input::Of(&[STREAM, 0]),
            Input::Of(&[0x1, 0x41]),
            Input::Of(&[OPEN, TEXT_MODE, UNICODE, 0xffff_ffff, 0xffff_fffe]),
            Input::Of(&[2, 0, 6]),
            Input::Of(&[3, 0, 0x10]),
        ])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, case.word(6));
            filbuf_stand_in(e);
            e.mem.write(BUFFER, b"pq\nrstuv");
            stream(e, STREAM, 0, case.word(5), case.word(3), case.word(4), 8);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// `strtok_s` refused (no context, no delimiters, no string and no `*context`), from a string or
/// from `*context`, with delimiters that do and don't occur.
#[test]
fn strtok_s() {
    Diff::new(entry!(
        0x00ec_c5f8,
        stdio_b::strtok_s(Ptr, Ptr, Ptr) -> Ptr
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        e.mem.write(OUT + 0x100, b",,a,b;;c\0");
        e.mem.write(OUT + 0x120, b";;;\0");
        e.mem.write(OUT + 0x140, b",;\0");
        e.mem.write(OUT + 0x148, b"#\0");
        let string = [0, OUT + 0x100, OUT + 0x120, PAGE][case.word(0) as usize];
        let delimiters = [0, OUT + 0x140, OUT + 0x148][case.word(1) as usize];
        let context = OUT + 0x160;
        e.mem
            .set_u32(context, if case.word(2) == 1 { OUT + 0x103 } else { 0 });
        let context = if case.word(2) == 2 { 0 } else { context };
        vec![string, delimiters, context]
    })
    .run()
    .assert_same();
}

/// Handle 3 made what a case says: its `osfile` (binary, text, a text device, a text pipe, at its
/// end, text with `FCRLF`), its mode (ANSI, UTF-8, UTF-16) and its look-ahead bytes (none, or
/// three).
fn handle_state(e: &mut Engine, osfile: u32, mode: u32, ahead: u32) {
    let entry = IOINFO + 0x40 * OPEN;
    e.mem.set_u8(entry + 4, osfile as u8);
    e.mem.set_u8(entry + 0x24, mode as u8);
    let (a, b, c) = if ahead != 0 {
        (b'K', b'L', b'M')
    } else {
        (0xa, 0xa, 0xa)
    };
    e.mem.set_u8(entry + 5, a);
    e.mem.set_u8(entry + 0x25, b);
    e.mem.set_u8(entry + 0x26, c);
}

const OSFILES: &[u32] = &[0x81, 0x01, 0xc1, 0x89, 0x83, 0x85];

/// `_read_nolock` of handle 3 in every state ([`handle_state`]) from every source ([`SOURCES`]),
/// with `ReadFile` failing or claiming too much on its first or second call, `__malloc_crt` and
/// `MultiByteToWideChar` failing, and the look-ahead's seek back; and the refusals (-2, out of range,
/// not open, a count above 0x7fffffff, a null buffer, an odd count in UTF-8 or UTF-16).
#[test]
fn read_nolock() {
    Diff::new(entry!(
        0x00ed_c94a,
        stdio_b::read_nolock(u32, Ptr, u32) -> i32
    ))
    .common()
    .max_cases(900)
    .inputs(&[
        Input::Of(&[OPEN, CLOSED, 0xffff_fffe, 0x40]),
        Input::Of(&[READ_INTO, 0]),
        Input::Of(&[0x10, 0, 1, 3, 6, 0x8000_0000]),
        Input::Of(OSFILES),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 0x101, 0x102]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, case.word(5), 0);
        handle_state(e, case.word(3), case.word(4), case.word(6));
        e.mem.set_u32(READ_FAILS, case.word(7));
        e.mem
            .set_u32(LAST_ERROR, [5, 0x6d, 6, 0][(case.word(8) & 3) as usize]);
        match case.word(8) {
            1 => e.mem.set_u32(MALLOC_FAILS, 1),
            2 => e.mem.set_u32(WIDE_FAILS, 1),
            3 => e.mem.set_u32(SEEK_FAILS, 1),
            _ => {}
        }
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The text sources of [`read_nolock_text`], by mode. ANSI (16 bytes read, or 1): CR-LF and a lone
/// CR inside with a CR at the end and an LF or a `z` after it; CR-LF and CR-`x` first; a Ctrl-Z; a
/// CR at the end with nothing after; three CRs; an LF first. UTF-8 (8 bytes read, or 4): a complete
/// 2- and 3-byte sequence at the end; a 2-, 3- and 4-byte one cut after 1, 2 and 3 bytes; trail
/// bytes with no lead (`EILSEQ`); a CR at the end with an LF after; a Ctrl-Z. UTF-16 (8 units read,
/// or 1): the ANSI shapes in 16-bit units.
const TEXT_SOURCES: [[&[u8]; 8]; 3] = [
    [
        b"abc\r\ndef\rghijkl\r\nz",
        b"abc\r\ndef\rghijkl\rz",
        b"\r\nab",
        b"\rxab",
        b"ab\x1acd",
        b"abc\r",
        b"\r\r\rx",
        b"\nab\r\r\n",
    ],
    [
        b"abcdef\xc3\xa9",
        b"abcde\xe2\x82\xac",
        b"abcdefg\xc3zz",
        b"abcdef\xe2\x82\xacz",
        b"abcde\xf0\x9f\x98\x80",
        b"ab\x80\x80\x80\x80\x80\x80",
        b"abcdefg\r\nz",
        b"a\x1ab\xc3\xa9",
    ],
    [
        b"a\0\r\0\n\0b\0\r\0c\0d\0\r\0\n\0z\0",
        b"a\0\r\0\n\0b\0\r\0c\0d\0\r\0z\0",
        b"\r\0\n\0a\0",
        b"\r\0x\0a\0",
        b"a\0\x1a\0b\0",
        b"a\0b\0\r\0",
        b"\r\0\r\0\r\0x\0",
        b"\n\0a\0\r\0",
    ],
];

/// `_read_nolock`'s text passes, every case past the checks: handle 3 open in text as a file, a
/// device, a pipe and with `FCRLF`, in each mode, from each of the mode's [`TEXT_SOURCES`], with
/// the long count or the short one (1, 8 or 2 by mode), with and without look-ahead bytes, and the
/// look-ahead `ReadFile` failing with an error or none, or `MultiByteToWideChar` failing.
#[test]
fn read_nolock_text() {
    Diff::new(entry!(
        0x00ed_c94a,
        stdio_b::read_nolock(u32, Ptr, u32) -> i32
    ))
    .common()
    .max_cases(1536)
    .inputs(&[
        Input::Of(&[0x81, 0xc1, 0x89, 0x85]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, 6, 0);
        let mode = case.word(1);
        let bytes = TEXT_SOURCES[mode as usize][case.word(2) as usize];
        e.mem.write(SOURCE, bytes);
        e.mem.set_u32(SOURCE_LENGTH, bytes.len() as u32);
        handle_state(e, case.word(0), mode, case.word(4));
        match case.word(5) {
            1 | 2 => e.mem.set_u32(READ_FAILS, 2),
            3 => e.mem.set_u32(WIDE_FAILS, 1),
            _ => {}
        }
        if case.word(5) != 2 {
            e.mem.set_u32(LAST_ERROR, 6);
        }
        let count = if case.word(3) == 0 {
            0x10
        } else {
            [1, 8, 2][mode as usize]
        };
        vec![OPEN, READ_INTO, count]
    })
    .run()
    .assert_same();
}

/// `_read`'s own refusals, and `_read_nolock` under the handle's lock.
#[test]
fn read() {
    Diff::new(entry!(0x00ed_cf0c, stdio_b::read(u32, Ptr, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[OPEN, CLOSED, 0xffff_fffe, 0x40]),
            Input::Of(&[0x10, 0, 0x8000_0000]),
            Input::Of(&[0x81, 0x01]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            handle_state(e, case.word(2), 0, 0);
            e.mem.set_u32(READ_FAILS, case.word(3) >> 1);
            e.mem.set_u32(LAST_ERROR, case.word(3));
            vec![case.word(0), READ_INTO, case.word(1)]
        })
        .run()
        .assert_same();
}

/// `_lseek` of a handle open, not open, -2 or out of range, from each origin, `SetFilePointer`
/// failing with an error or none.
#[test]
fn lseek() {
    Diff::new(entry!(0x00ed_d07e, stdio_b::lseek(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[OPEN, CLOSED, 0xffff_fffe, 0x40]),
            Input::Of(&[0, 0x10, 0xffff_fff0]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[6, 0]),
        ])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            handle_state(e, 0x83, 0, 0);
            e.mem.set_u32(SEEK_FAILS, case.word(3));
            e.mem.set_u32(LAST_ERROR, case.word(4));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The streams the position is asked of, by kind: (flags, room, offset in the buffer, buffer size):
/// unbuffered, read and written ones with their own buffer, a set buffer, read-write, neither,
/// at a Ctrl-Z, more than 0x200 read, a negative count.
const TELLERS: &[(u32, u32, u32, u32)] = &[
    (0x1, 4, 0, 0),
    (0x9, 4, 3, 0x10),
    (0x109, 0, 6, 0x10),
    (0x409, 5, 2, 0x10),
    (0xa, 0, 5, 0x10),
    (0x88, 2, 4, 0x10),
    (0x8, 2, 4, 0x10),
    (0x2009, 3, 4, 0x10),
    (0x9, 0x300, 2, 0x400),
    (0x9, 0xffff_fffc, 2, 0x10),
];

/// A stream at [`STREAM`] of kind `kind` ([`TELLERS`]) on handle 3, its buffer holding `\n`s.
fn teller(e: &mut Engine, kind: u32) {
    e.mem.write(BUFFER, b"a\nb\n\ncdef\ngh\nijkl");
    let (flags, room, held, size) = TELLERS[kind as usize];
    stream(e, STREAM, held, room, flags, OPEN, size);
}

/// `_ftell_nolock` of every kind of stream ([`TELLERS`]) on a binary, text or `FCRLF` text handle,
/// at position 0, mid-file or at its end, each seek failing.
#[test]
fn ftell_nolock() {
    let kinds: Vec<u32> = (0..TELLERS.len() as u32).collect();
    let kinds: &'static [u32] = kinds.leak();
    Diff::new(entry!(0x00ec_b3c5, stdio_b::ftell_nolock(Ptr) -> u32))
        .common()
        .max_cases(600)
        .inputs(&[
            Input::Of(kinds),
            Input::Of(&[0x81, 0x01, 0x85]),
            Input::Of(&[0x40, 0, 0x80, 0x8000_0000]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[STREAM, 0]),
        ])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            handle_state(e, case.word(1), 0, 0);
            teller(e, case.word(0));
            e.mem.set_u32(POSITION, case.word(2));
            e.mem.set_u32(SEEK_FAILS, case.word(3));
            e.mem.set_u32(LAST_ERROR, 6);
            vec![case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn ftell() {
    Diff::new(entry!(0x00ec_b562, stdio_b::ftell(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[STREAM, 0]), Input::Of(&[1, 2, 4])])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            handle_state(e, 0x81, 0, 0);
            teller(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `_fseek_nolock` of every kind of stream from each origin, its flush writing all or failing (the
/// family's `_write` and `_write_nolock` run, over [`write_file`]), the seek failing.
#[test]
fn fseek_nolock() {
    let kinds: Vec<u32> = (0..TELLERS.len() as u32).collect();
    let kinds: &'static [u32] = kinds.leak();
    Diff::new(entry!(
        0x00ec_b5d0,
        stdio_b::fseek_nolock(Ptr, u32, u32) -> u32
    ))
    .common()
    .max_cases(500)
    .inputs(&[
        Input::Of(kinds),
        Input::Of(&[0x10, 0, 0xffff_fff8]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, 0, 0);
        handle_state(e, 0x81, 0, 0);
        teller(e, case.word(0));
        write_file(e);
        e.mem.set_u32(WRITE_MODE, case.word(3));
        e.mem.set_u32(SEEK_FAILS, case.word(4));
        e.mem.set_u32(LAST_ERROR, 6);
        vec![STREAM, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn fseek() {
    Diff::new(entry!(0x00ec_b65a, stdio_b::fseek(Ptr, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[STREAM, 0]),
            Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
            Input::Of(&[1, 2]),
        ])
        .setup(|e, case| {
            streams(e);
            readers(e, 0, 0);
            handle_state(e, 0x81, 0, 0);
            teller(e, case.word(2));
            vec![case.word(0), 4, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The destination of the stream reads, and its sizes: unknown (-1), room, too little, none.
const DESTINATION: u32 = ST + 0xc00;
const DESTINATION_SIZES: &[u32] = &[0xffff_ffff, 0x80, 5, 0];

/// The streams read from, by kind: (flags, room, buffer size): buffered with bytes, buffered and
/// empty with a buffer size of 8 or 0, an error count, unbuffered.
const READERS: &[(u32, u32, u32)] = &[
    (0x109, 6, 8),
    (0x9, 0, 8),
    (0x109, 0, 0),
    (0x9, 0xffff_ffff, 8),
    (0x1, 0, 0x200),
    (0x1, 3, 2),
];

/// `_fread_nolock_s`: refused (no destination, no stream, a count too big for the element size), the
/// bytes from the stream's buffer, from the handle in whole buffers (`_read` reading all, failing or
/// at the end) and from `_filbuf` a byte at a time, each with the destination big enough or not.
#[test]
fn fread_nolock_s() {
    let kinds: Vec<u32> = (0..=READERS.len() as u32).collect();
    let kinds: &'static [u32] = kinds.leak();
    Diff::new(entry!(
        0x00ec_b108,
        stdio_b::fread_nolock_s(Ptr, u32, u32, u32, Ptr) -> u32
    ))
    .by_address()
    .max_cases(800)
    .inputs(&[
        Input::Of(&[DESTINATION, 0]),
        Input::Of(DESTINATION_SIZES),
        Input::Of(&[1, 0, 4, 3]),
        Input::Of(&[5, 0, 1, 0x20, 0x4000_0001]),
        Input::Of(kinds),
        Input::Of(&[0, 1, 6]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, case.word(5), 6);
        filbuf_stand_in(e);
        handle_state(e, 0x01, 0, 0);
        e.mem.set_u32(READ_FAILS, case.word(6));
        e.mem.set_u32(LAST_ERROR, 6);
        e.mem.write(BUFFER, b"0123456789");
        let at = match READERS.get(case.word(4) as usize) {
            Some(&(flags, room, size)) => {
                stream(e, STREAM, 0, room, flags, OPEN, size);
                STREAM
            }
            None => 0,
        };
        vec![case.word(0), case.word(1), case.word(2), case.word(3), at]
    })
    .run()
    .assert_same();
}

#[test]
fn fread_s() {
    Diff::new(entry!(
        0x00ec_b312,
        stdio_b::fread_s(Ptr, u32, u32, u32, Ptr) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(DESTINATION_SIZES),
        Input::Of(&[1, 0, 2]),
        Input::Of(&[4, 0]),
        Input::Of(&[STREAM, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, 0, 6);
        filbuf_stand_in(e);
        handle_state(e, 0x01, 0, 0);
        e.mem.write(BUFFER, b"0123456789");
        stream(e, STREAM, 0, 6, 0x109, OPEN, 8);
        vec![
            DESTINATION,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fread() {
    Diff::new(entry!(
        0x00ec_b3a8,
        stdio_b::fread(Ptr, u32, u32, Ptr) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[1, 0, 2]),
        Input::Of(&[4, 0, 0x10]),
        Input::Of(&[STREAM, 0]),
    ])
    .setup(|e, case| {
        streams(e);
        readers(e, 1, 6);
        filbuf_stand_in(e);
        handle_state(e, 0x01, 0, 0);
        e.mem.write(BUFFER, b"0123456789");
        stream(e, STREAM, 0, 6, 0x109, OPEN, 8);
        vec![DESTINATION, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `printf` with no format, and with none to three arguments to `stdout`.
#[test]
fn printf() {
    Diff::new((0x00ec_9d4a, stdio_b::printf_entry as AbiFn))
        .io()
        .inputs(&[Input::Of(&[PAGE + 0x10, 0]), Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            streams(e);
            io_stand_ins(e);
            stream(e, IOB + 0x20, 0, 0, 0x2, 1, 0);
            let mut words = vec![case.word(0)];
            words.extend(
                [0x1111, 0x2222_0000, 0xffff_ffff]
                    .iter()
                    .take(case.word(1) as usize),
            );
            words
        })
        .run()
        .assert_same();
}
