//! The null-locale wrappers, `std::exception`'s destructor, the flushing family, `wcslen` and the
//! `__finally` blocks of `engine_typed::crt::misc2` (`0071cfd0` to `00ecdb00`), each against its
//! translation.
//!
//! The stream table (`__piob`) holds the test's streams from slot 0x14 on, so `_lock_file2` takes
//! their own critical sections; the slots below stay empty, because `flsall` takes `_lock(1)` by
//! address while the stream locks' translations take theirs plainly. No stream holds bytes, so
//! `_flush` writes nothing but in [`fflush_nolock_flush_writes`]. The handle table has one block:
//! two open handles and a closed one. What stands in, each logging its words: the critical-section
//! imports (entering stream A's section can change A or its slot, as the case says),
//! `FlushFileBuffers` and `GetLastError` (answering the case's words), `_write_nolock`, `free` and
//! the routines the null-locale wrappers pass on to. `_lock`, `_unlock`, `_commit`, `_write` and the
//! handle locks run translated.

use super::*;
use engine_typed::crt::misc2;

/// The page of the stream table, the streams, their buffer and the stand-ins' words.
const MP: u32 = 0x0509_0000;
const TABLE: u32 = MP;
const BUFFER: u32 = MP + 0x800;
const OBJECT: u32 = MP + 0xe00;
const CTRL: u32 = MP + 0xf00;
/// What entering stream A's section does (see [`files`]), `FlushFileBuffers`' answer,
/// `GetLastError`'s and `_write_nolock`'s mode.
const SWAP: u32 = CTRL;
const FLUSH_ANSWER: u32 = CTRL + 4;
const LAST_ERROR: u32 = CTRL + 8;
const WRITE_MODE: u32 = CTRL + 0xc;
/// The handle table's first block.
const IOINFO: u32 = 0x050a_0000;
/// The wide strings' page; the page after it is unmapped.
const WIDE: u32 = 0x050c_0000;

/// The streams: A (its flags the case's), B (writing, commit, a closed handle), C (reading,
/// commit), D (not in use), E (writing), and F, which entering A's section may put in A's slot.
const A: u32 = MP + 0x100;
const B: u32 = MP + 0x140;
const C: u32 = MP + 0x180;
const D: u32 = MP + 0x1c0;
const E: u32 = MP + 0x200;
const F: u32 = MP + 0x240;
/// A's slot in the table.
const A_SLOT: u32 = 0x14;

/// `_iob`'s first stream, stdout, one in the middle and its last.
const IOB: u32 = 0x011c_1a08;
const STDOUT: u32 = IOB + 0x20;
const IOB_MIDDLE: u32 = IOB + 0x20 * 5;
const IOB_LAST: u32 = 0x011c_1c68;

/// The lock table, `__pioinfo`, `_nhandle`, `__piob` and `_nstream`.
const LOCK_TABLE: u32 = 0x011c_28a8;
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;

/// The callees the translations reach with a plain Rust call: `_lock`, `_unlock` and `_write`.
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
const WRITE: u32 = 0x00ed_c743;

/// The handles: open (3, Windows handle 0x777), open (4, 0x888), not open (6).
const OPEN: u32 = 3;
const OPEN_TOO: u32 = 4;
const CLOSED: u32 = 6;

/// The flags A is tried with: writing, with commit, reading, reading with commit, read-write,
/// none, commit alone, and writing with a buffer of its own, locked.
const A_FLAGS: &[u32] = &[0x2, 0x4002, 0x1, 0x4001, 0x80, 0, 0x4000, 0x8102];

/// A stream at `at`: its pointer at its buffer's base, 7 left, the flags, the handle.
fn stream(e: &mut Engine, at: u32, flags: u32, handle: u32) {
    e.mem.set_u32(at, BUFFER);
    e.mem.set_u32(at + 4, 7);
    e.mem.set_u32(at + 8, BUFFER);
    e.mem.set_u32(at + 0xc, flags);
    e.mem.set_u32(at + 0x10, handle);
    e.mem.set_u32(at + 0x18, 8);
}

/// [`world`], the streams' page, the table of streams (A to E from slot 0x14, 0x1a of them), the
/// handle table, the lock table and the stand-ins.
fn files(e: &mut Engine) {
    world(e);
    e.map(MP, 0x1000);
    e.map(IOINFO, 0x1000);
    e.map(0x0127_1000, 0x1000);
    for n in 0..0x24u32 {
        e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(NHANDLE, 0x20);
    for (handle, os_handle) in [(OPEN, 0x777), (OPEN_TOO, 0x888)] {
        e.mem.set_u32(IOINFO + 0x40 * handle, os_handle);
        e.mem.set_u8(IOINFO + 0x40 * handle + 4, 1);
    }
    for handle in [OPEN, OPEN_TOO, CLOSED] {
        e.mem.set_u32(IOINFO + 0x40 * handle + 8, 1);
    }
    for i in 0..0x10u32 {
        e.mem.set_u8(BUFFER + i, 0x61 + i as u8);
    }
    stream(e, A, 0x2, OPEN);
    stream(e, B, 0x4002, CLOSED);
    stream(e, C, 0x4001, OPEN);
    stream(e, D, 0, OPEN);
    stream(e, E, 0x2, OPEN_TOO);
    stream(e, F, 0x4002, OPEN_TOO);
    for (slot, at) in [(A_SLOT, A), (0x16, B), (0x17, C), (0x18, D), (0x19, E)] {
        e.mem.set_u32(TABLE + 4 * slot, at);
    }
    e.mem.set_u32(PIOB, TABLE);
    e.mem.set_u32(NSTREAM, 0x1a);
    e.mem.set_u32(FLUSH_ANSWER, 1);
    e.mem.set_u32(LAST_ERROR, 5);
    // `EnterCriticalSection`: on A's section, as `SWAP` says, A is no longer in use (1), only read
    // (2), or its slot holds F (3).
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        if a[0] == A + 0x20 {
            match e.mem.u32(SWAP) {
                1 => e.mem.set_u32(A + 0xc, 0),
                2 => e.mem.set_u32(A + 0xc, 0x1),
                3 => e.mem.set_u32(TABLE + 4 * A_SLOT, F),
                _ => {}
            }
        }
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(0x00fd_f138, |e, a| {
        log(e, 0xf138, a[0]);
        ret(e.mem.u32(FLUSH_ANSWER))
    });
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00ed_c010, |e, a| {
        for w in &a[..3] {
            log(e, 0xc010, *w);
        }
        ret(match e.mem.u32(WRITE_MODE) {
            0 => a[2],
            1 => a[2].saturating_sub(2),
            _ => 0xffff_ffff,
        })
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    e.register(0x00ec_a820, |e, a| passed_on(e, 0xa820, &a[..4]));
    e.register(0x00ec_aa70, |e, a| passed_on(e, 0xaa70, &a[..4]));
    e.register(0x00ec_accc, |e, a| passed_on(e, 0xaccc, &a[..6]));
    e.register(0x00ec_b6df, |e, a| passed_on(e, 0xb6df, &a[..4]));
    e.register(0x00ec_b863, |e, a| passed_on(e, 0xb863, &a[..4]));
}

/// A routine a null-locale wrapper passes on to: its words logged, a mix of them answered.
fn passed_on(e: &mut Engine, tag: u32, words: &[u32]) -> Ret {
    for w in words {
        log(e, tag, *w);
    }
    ret(words[0] ^ words[1].rotate_left(7) ^ words[2].rotate_left(13) ^ words[3])
}

/// The texts and counts the wrappers are tried with.
const TEXTS: &[u32] = &[PAGE + 0x10, PAGE + 0x20, 0];
const COUNTS: &[u32] = &[5, 0, 0xffff_ffff];

/// The cases this file's wrappers and `__finally` blocks share.
trait Misc2Cases {
    /// A wrapper of three words.
    fn three_words(self) -> Diff;
    /// A `__finally` block that unlocks the stream it is given.
    fn unlocks_its_stream(self) -> Diff;
}

impl Misc2Cases for Diff {
    fn three_words(self) -> Diff {
        self.common()
            .inputs(&[Input::Of(TEXTS), Input::Of(TEXTS), Input::Of(COUNTS)])
            .setup(|e, case| {
                files(e);
                case.words()
            })
    }

    fn unlocks_its_stream(self) -> Diff {
        self.common()
            .translation_calls_plainly(&[UNLOCK])
            .inputs(&[
                Input::Of(UNLOCKED_STREAMS),
                Input::Of(&[0x8002, 0, 0xffff_ffff]),
            ])
            .setup(|e, case| {
                files(e);
                e.mem.set_u32(case.word(0) + 0xc, case.word(1));
                vec![case.word(0)]
            })
    }
}

#[test]
fn game_mbsnbcmp() {
    Diff::new(entry!(
        0x0071_cfd0,
        misc2::game_mbsnbcmp(u32, u32, u32) -> u32
    ))
    .three_words()
    .run()
    .assert_same();
}

#[test]
fn game_mbsnicmp() {
    Diff::new(entry!(
        0x0071_cff0,
        misc2::game_mbsnicmp(u32, u32, u32) -> u32
    ))
    .three_words()
    .run()
    .assert_same();
}

#[test]
fn mbsnbcpy() {
    Diff::new(entry!(0x00ec_a903, misc2::mbsnbcpy(u32, u32, u32) -> u32))
        .three_words()
        .run()
        .assert_same();
}

#[test]
fn wcstombs() {
    Diff::new(entry!(0x00ec_acb2, misc2::wcstombs(u32, u32, u32) -> u32))
        .three_words()
        .run()
        .assert_same();
}

#[test]
fn mbsnbcmp() {
    Diff::new(entry!(0x00ec_b849, misc2::mbsnbcmp(u32, u32, u32) -> u32))
        .three_words()
        .run()
        .assert_same();
}

#[test]
fn mbsnbicmp() {
    Diff::new(entry!(0x00ec_ba8e, misc2::mbsnbicmp(u32, u32, u32) -> u32))
        .three_words()
        .run()
        .assert_same();
}

#[test]
fn wcstombs_s() {
    Diff::new(entry!(
        0x00ec_ad86,
        misc2::wcstombs_s(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[OUT + 0x10, 0]),
        Input::Of(&[0x10, 0, 0xffff_ffff]),
        Input::Of(&[WIDE, 0]),
        Input::Of(COUNTS),
    ])
    .setup(|e, case| {
        files(e);
        case.words()
    })
    .run()
    .assert_same();
}

/// `std::exception`'s destructor of an object that owns its text or not (any set word owns it),
/// with a text or none.
#[test]
fn exception_destructor() {
    Diff::new(entry!(0x00ec_79a1, misc2::exception_destructor(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 0x100, 0x8000_0000]),
            Input::Of(&[PAGE + 0x10, 0]),
        ])
        .setup(|e, case| {
            files(e);
            e.mem.set_u32(OBJECT, 0x1234_5678);
            e.mem.set_u32(OBJECT + 4, case.word(1));
            e.mem.set_u32(OBJECT + 8, case.word(0));
            vec![OBJECT]
        })
        .run()
        .assert_same();
}

/// `printf`'s `__finally` block, stdout's flags locked or not.
#[test]
fn printf_finally() {
    Diff::new(entry!(0x00ec_9de6, misc2::printf_finally()))
        .common()
        .translation_calls_plainly(&[UNLOCK])
        .inputs(&[Input::Of(&[0x8002, 0, 0xffff_ffff])])
        .setup(|e, case| {
            files(e);
            stream(e, STDOUT, case.word(0), 1);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// The streams `__unlock_file` tells apart: `_iob`'s first, middle and last, the bytes just outside
/// it, and one of the test's own.
const UNLOCKED_STREAMS: &[u32] = &[IOB, IOB_MIDDLE, IOB_LAST, IOB - 1, IOB_LAST + 1, A];

#[test]
fn fread_s_finally() {
    Diff::new(entry!(0x00ec_b39e, misc2::fread_s_finally(u32)))
        .unlocks_its_stream()
        .run()
        .assert_same();
}

#[test]
fn ftell_finally() {
    Diff::new(entry!(0x00ec_b5c6, misc2::ftell_finally(u32)))
        .unlocks_its_stream()
        .run()
        .assert_same();
}

#[test]
fn fseek_finally() {
    Diff::new(entry!(0x00ec_b6d5, misc2::fseek_finally(u32)))
        .unlocks_its_stream()
        .run()
        .assert_same();
}

#[test]
fn fflush_finally() {
    Diff::new(entry!(0x00ec_dab9, misc2::fflush_finally(u32)))
        .unlocks_its_stream()
        .run()
        .assert_same();
}

#[test]
fn getcwd_finally() {
    Diff::new(entry!(0x00ec_cc1c, misc2::getcwd_finally()))
        .common()
        .setup(|e, _| {
            files(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn flsall_finally() {
    Diff::new(entry!(0x00ec_da67, misc2::flsall_finally()))
        .common()
        .setup(|e, _| {
            files(e);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// `flsall`'s inner `__finally` block for slots below 20 (`_unlock`) and from 20 on (the stream's
/// own section), the stream locked or not.
#[test]
fn flsall_finally_stream() {
    Diff::new(entry!(0x00ec_da38, misc2::flsall_finally_stream(u32)))
        .common()
        .translation_calls_plainly(&[UNLOCK])
        .inputs(&[
            Input::Of(&[0x14, 0, 3, 0x13, 0x15, 0x1f]),
            Input::Of(&[0x8002, 0, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            files(e);
            e.mem.set_u32(TABLE + 4 * case.word(0), A);
            e.mem.set_u32(A + 0xc, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The table's lengths `flsall` is tried with: all of the streams, part of them, none of them,
/// none (0), negative ones, and past the last stream.
const LENGTHS: &[u32] = &[0x1a, 0x18, 0x14, 0, 0xffff_ffff, 0x8000_0000, 0x20];

/// The case's words for [`files`]: the table's length, A's flags, what entering A's section does,
/// `FlushFileBuffers`' and `GetLastError`'s answers.
fn table_case(e: &mut Engine, case: &Case, first: usize) {
    files(e);
    e.mem.set_u32(NSTREAM, case.word(first));
    e.mem.set_u32(A + 0xc, case.word(first + 1));
    e.mem.set_u32(SWAP, case.word(first + 2));
    e.mem.set_u32(FLUSH_ANSWER, case.word(first + 3));
    e.mem.set_u32(LAST_ERROR, case.word(first + 4));
}

/// [`table_case`]'s inputs.
const TABLE_INPUTS: [Input; 5] = [
    Input::Of(LENGTHS),
    Input::Of(A_FLAGS),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[1, 0]),
    Input::Of(&[5, 0]),
];

/// `flsall` in each mode over every table: streams in use or not, being written or not, committed
/// with success or failure (a closed handle, `FlushFileBuffers` failing with an error or none), and
/// A changed or replaced while it is being locked.
#[test]
fn flsall() {
    let mut inputs = vec![Input::Of(&[1, 0, 2, 0xffff_ffff])];
    inputs.extend(TABLE_INPUTS);
    Diff::new(entry!(0x00ec_d996, misc2::flsall(u32) -> u32))
        .common()
        .max_cases(400)
        .inputs(&inputs)
        .setup(|e, case| {
            table_case(e, case, 1);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn flushall() {
    Diff::new(entry!(0x00ec_dac3, misc2::flushall() -> u32))
        .common()
        .max_cases(300)
        .inputs(&TABLE_INPUTS)
        .setup(|e, case| {
            table_case(e, case, 0);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// The streams `_fflush_nolock` and `fflush` are given: each of the table's, and none (every
/// stream).
const FLUSHED: &[u32] = &[A, B, C, D, E, 0];

/// `_fflush_nolock` of each stream, A's flags varied, its commit succeeding or failing.
#[test]
fn fflush_nolock() {
    Diff::new(entry!(0x00ec_d94e, misc2::fflush_nolock(u32) -> u32))
        .common()
        .max_cases(300)
        .inputs(&[
            Input::Of(FLUSHED),
            Input::Of(A_FLAGS),
            Input::Of(&[1, 0]),
            Input::Of(&[5, 0]),
        ])
        .setup(|e, case| {
            files(e);
            e.mem.set_u32(A + 0xc, case.word(1));
            e.mem.set_u32(FLUSH_ANSWER, case.word(2));
            e.mem.set_u32(LAST_ERROR, case.word(3));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `_fflush_nolock` of a stream whose `_flush` writes its bytes (through the real `_write`, which
/// `_flush`'s translation calls plainly): all of them, fewer, or none (-1); then a stream opened
/// for commit commits.
#[test]
fn fflush_nolock_flush_writes() {
    Diff::new(entry!(0x00ec_d94e, misc2::fflush_nolock(u32) -> u32))
        .common()
        .translation_calls_plainly(&[WRITE])
        .inputs(&[
            Input::Of(&[0x102, 0x10a, 0x4102, 0x182, 0x400a]),
            Input::Of(&[5, 0x10]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            files(e);
            e.mem.set_u32(A, BUFFER + case.word(1));
            e.mem.set_u32(A + 0xc, case.word(0));
            e.mem.set_u32(WRITE_MODE, case.word(2));
            vec![A]
        })
        .run()
        .assert_same();
}

/// `fflush` of each stream of the test's own (their own critical sections), A's flags varied,
/// changed while it is locked or not, and its commit succeeding or failing.
#[test]
fn fflush() {
    Diff::new(entry!(0x00ec_da70, misc2::fflush(u32) -> u32))
        .common()
        .max_cases(300)
        .inputs(&[
            Input::Of(FLUSHED),
            Input::Of(A_FLAGS),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            files(e);
            e.mem.set_u32(A + 0xc, case.word(1));
            e.mem.set_u32(SWAP, case.word(2));
            e.mem.set_u32(FLUSH_ANSWER, case.word(3));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `fflush` of a stream of `_iob` (locked with `_lock`, which the stream locks' translations take
/// plainly), open or not, committed or not.
#[test]
fn fflush_iob() {
    Diff::new(entry!(0x00ec_da70, misc2::fflush(u32) -> u32))
        .common()
        .translation_calls_plainly(&[LOCK, UNLOCK])
        .inputs(&[
            Input::Of(&[IOB_MIDDLE, STDOUT]),
            Input::Of(&[0x4002, 0x2, 0x4001, 0, 0x8002]),
            Input::Of(&[OPEN, CLOSED]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            files(e);
            stream(e, case.word(0), case.word(1), case.word(2));
            e.mem.set_u32(FLUSH_ANSWER, case.word(3));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The wide strings: (offset in [`WIDE`], characters without the zero). One starts at an odd
/// address, one has characters whose low or high byte is zero, one is longer than a scan chunk, and
/// the last ends on the page's last two bytes.
const WIDE_STRINGS: &[(u32, &[u16])] = &[
    (0x000, &[]),
    (0x010, &[0x48, 0x69, 0x21]),
    (0x021, &[0x61, 0x62, 0x63]),
    (0x040, &[0x0100, 0x4100, 0x0041, 0xff00, 0x00ff]),
    (0xffa, &[0x74, 0x61]),
];

/// The wide strings' addresses, and one of 100 characters at [`WIDE`] + 0x100.
const WIDE_AT: &[u32] = &[
    WIDE,
    WIDE + 0x10,
    WIDE + 0x21,
    WIDE + 0x40,
    WIDE + 0xffa,
    WIDE + 0x100,
];

#[test]
fn wcslen() {
    Diff::new(entry!(0x00ec_db00, misc2::wcslen(u32) -> u32))
        .common()
        .inputs(&[Input::Of(WIDE_AT)])
        .setup(|e, case| {
            files(e);
            e.map(WIDE, 0x1000);
            for (offset, text) in WIDE_STRINGS {
                for (i, c) in text.iter().enumerate() {
                    e.mem.set_u16(WIDE + offset + 2 * i as u32, *c);
                }
                e.mem.set_u16(WIDE + offset + 2 * text.len() as u32, 0);
            }
            for i in 0..100u32 {
                e.mem.set_u16(WIDE + 0x100 + 2 * i, 0x30 + (i % 10) as u16);
            }
            e.mem.set_u16(WIDE + 0x100 + 200, 0);
            case.words()
        })
        .run()
        .assert_same();
}
