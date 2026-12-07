//! The differential test of the C runtime's low-level file handles (`engine_typed::crt::lowio`)
//! against their translations, under both control words (the family's row is `Threads::Both`).
//! The handle table is built as the exe keeps it: `__pioinfo` pointing at blocks of 32 entries of
//! 0x40 bytes, `_nhandle` counting them, the locks' table with sections for locks 0xa and 0xb.
//!
//! What stands in: the thread's data block as `__getptd_noexit` finds it (the FLS getter
//! `___set_flsgetvalue` answers, and `SetLastError`), `__invoke_watson`, `__calloc_crt`,
//! `_write_nolock`, `_get_fmode` and the Windows imports (`ReadFile` under the family's
//! `_read_nolock`). Each answers from a script in memory (a count and up to eight answers, the last
//! repeated), so a call made out of turn changes the answers after it and the memory both sides end
//! with.
//! `EnterCriticalSection` can play another thread: on a set section it opens, closes or sets up an
//! entry once, as a thread holding the lock would. The import table's words hold their slots' own
//! addresses, as the engine's loader leaves them; a case can put another `CreateFileA` in its word
//! (or `CreateFileW`'s), which `__tsopen_nolock` (or `__wtsopen_nolock`) calls through for its open
//! and retry: the slot's stand-in, counting its calls. Each open test runs on both builds, the wide
//! one with a wide path; `CreateFileW`'s stand-in counts its own calls, so an open through the
//! other import shows. Everything else runs: `__decode_pointer` (this family's) finds no
//! `DecodePointer` in the block and a null handler word, so there is no handler.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, files, io2, lowio};

/// The most calls one run makes here is a few dozen.
const MAX_CALLS: usize = 2_000;

/// `__pioinfo`, `_nhandle`, `__app_type`, `_umask`'s mask, `__mtinitlocks`' done flag, the locks'
/// table and the `errtable` of (Windows error, `errno`) pairs.
const PIOINFO: u32 = 0x0127_0960;
const NHANDLE: u32 = 0x0127_094c;
const APP_TYPE: u32 = 0x011c_19b0;
const UMASK: u32 = 0x0126_fdb8;
const LOCKS_READY: u32 = 0x0127_05bc;
const LOCK_TABLE: u32 = 0x011c_28a8;
const ERROR_TABLE: u32 = 0x011c_1758;

/// The thread data block (`errno` +8, `_doserrno` +0xc), and the FLS getter that hands it out.
const PTD: u32 = 0x0504_0000;
const FLS_GETTER: u32 = 0x0e7f_0000;
/// The stand-ins' scripts, one per 0x40 bytes, and the other thread's move.
const CTRL: u32 = 0x0300_0000;
const RACE: u32 = CTRL + 0x800;
const STICKY: u32 = CTRL + 0x810;
/// The critical sections of locks 0xa and 0xb.
const SECTIONS: u32 = 0x0301_0000;
const LOCK_A: u32 = SECTIONS;
const LOCK_B: u32 = SECTIONS + 0x18;
/// The handle blocks: block `b` at `BLOCKS + 0x800 * b`, room for all 64.
const BLOCKS: u32 = 0x0510_0000;
/// The block `__calloc_crt` hands out (not zeroed: the code sets every field it relies on).
const SPARE: u32 = 0x0508_0000;
/// The process heap `GetProcessHeap` answers.
const HEAP: u32 = 0x0e7f_0100;
/// The path, the wide path, the result handle, the unlock flag and a buffer to write from.
const OUT: u32 = 0x0509_0000;
const PATH: u32 = OUT;
const WIDE_PATH: u32 = OUT + 0x40;
const RESULT: u32 = OUT + 0x100;
const FLAG: u32 = OUT + 0x104;
const BUFFER: u32 = OUT + 0x200;

/// -1.
const NONE: u32 = 0xffff_ffff;
/// A `_write_nolock` answer that is the count it was given.
const WHOLE: u32 = 0x7fff_fffe;

/// The scripts.
const S_INIT: u32 = 0;
const S_CLOSE: u32 = 1;
const S_TYPE: u32 = 2;
const S_SEEK: u32 = 3;
const S_SEEK_HIGH: u32 = 4;
const S_ERROR: u32 = 5;
const S_WRITE: u32 = 6;
const S_READ: u32 = 7;
const S_READ_BYTES: u32 = 8;
const S_END_OF_FILE: u32 = 9;
const S_FMODE: u32 = 10;
const S_FMODE_ANSWER: u32 = 11;
const S_CREATE: u32 = 12;
const S_CALLOC: u32 = 13;

/// The import table's page, `CreateFileA`'s and `CreateFileW`'s slots (the latter counting its
/// calls at `WIDE_CREATE_CALLS`) and the other `CreateFileA` a case can put in either word, which
/// counts its calls at `OTHER_CREATE_CALLS`.
const IMPORTS: u32 = 0x00fd_f000;
const CREATE_FILE_A: u32 = 0x00fd_f088;
const CREATE_FILE_W: u32 = 0x00fd_f214;
const OTHER_CREATE_FILE_A: u32 = 0x0e7f_0010;
const OTHER_CREATE_CALLS: u32 = CTRL + 0x820;
const WIDE_CREATE_CALLS: u32 = CTRL + 0x824;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Script `k` set to answer `answers` in turn (the last repeated).
fn script(e: &Engine, k: u32, answers: &[u32]) {
    let at = CTRL + 0x40 * k;
    assert!(!answers.is_empty() && answers.len() <= 8);
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at + 4, answers.len() as u32);
    for (i, answer) in (0u32..).zip(answers) {
        e.mem.set_u32(at + 8 + 4 * i, *answer);
    }
}

/// Script `k`'s next answer.
fn next(e: &Engine, k: u32) -> u32 {
    let at = CTRL + 0x40 * k;
    let count = e.mem.u32(at);
    let i = count.min(e.mem.u32(at + 4) - 1);
    e.mem.set_u32(at, count + 1);
    e.mem.u32(at + 8 + 4 * i)
}

/// Handle `h`'s entry.
fn entry(h: u32) -> u32 {
    BLOCKS + 0x800 * (h >> 5) + 0x40 * (h & 0x1f)
}

/// `blocks` blocks of open handles (`osfhnd` 0x1000 + 4 h, `osfile` `FOPEN`, `pipech` 0xa, the
/// lock set up), `_nhandle` counting them.
fn table(e: &Engine, blocks: u32) {
    for b in 0..blocks {
        e.mem.set_u32(PIOINFO + 4 * b, BLOCKS + 0x800 * b);
        for h in 32 * b..32 * b + 32 {
            let at = entry(h);
            e.mem.set_u32(at, 0x1000 + 4 * h);
            e.mem.set_u8(at + 4, 1);
            e.mem.set_u8(at + 5, 0xa);
            e.mem.set_u32(at + 8, 1);
            e.mem.set_u8(at + 0x24, 0x80 * (h & 1) as u8);
        }
    }
    e.mem.set_u32(NHANDLE, 32 * blocks);
}

/// Another thread's move on the next `EnterCriticalSection` of `section`: `value` stored at `at`
/// (a byte or a word).
fn race(e: &Engine, section: u32, at: u32, value: u32, byte: bool) {
    e.mem.set_u32(RACE, section);
    e.mem.set_u32(RACE + 4, at);
    e.mem.set_u32(RACE + 8, value);
    e.mem.set_u32(RACE + 12, u32::from(byte));
}

/// The pages, the globals, one block of open handles, the default scripts and the stand-ins.
fn world(e: &mut Engine) {
    for (page, size) in [
        (IMPORTS, 0x1000),
        (0x011c_1000, 0x2000),
        (0x0126_f000, 0x2000),
        (CTRL, 0x1000),
        (SECTIONS, 0x1000),
        (PTD, 0x1000),
        (SPARE, 0x1000),
        (OUT, 0x1000),
        (BLOCKS, 0x20000),
    ] {
        e.map(page, size);
    }
    for slot in (IMPORTS..IMPORTS + 0x1000).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    e.mem.set_u32(LOCKS_READY, 1);
    e.mem.set_u32(LOCK_TABLE + 8 * 0xa, LOCK_A);
    e.mem.set_u32(LOCK_TABLE + 8 * 0xb, LOCK_B);
    e.mem.set_u32(APP_TYPE, 2);
    e.mem.set_u32(PTD + 8, 0x77);
    e.mem.set_u32(PTD + 0xc, 0x78);
    for (i, (code, errno)) in (0u32..).zip([(2u32, 2u32), (5, 0xd), (6, 9), (0x83, 0x16)]) {
        e.mem.set_u32(ERROR_TABLE + 8 * i, code);
        e.mem.set_u32(ERROR_TABLE + 8 * i + 4, errno);
    }
    for i in 0..0x800u32 {
        e.mem.set_u8(SPARE + i, 0xcc);
    }
    e.mem.write(PATH, b"Data\\file.txt\0");
    for (i, c) in (0u32..).zip(b"Data\\file.txt\0") {
        e.mem.set_u16(WIDE_PATH + 2 * i, u16::from(*c));
    }
    e.mem.write(BUFFER, b"text");
    table(e, 1);
    script(e, S_INIT, &[1]);
    script(e, S_CLOSE, &[1]);
    script(e, S_TYPE, &[1]);
    script(e, S_SEEK, &[0x40]);
    script(e, S_SEEK_HIGH, &[0]);
    script(e, S_ERROR, &[0]);
    script(e, S_WRITE, &[WHOLE]);
    script(e, S_READ, &[0]);
    script(e, S_READ_BYTES, &[0]);
    script(e, S_END_OF_FILE, &[1]);
    script(e, S_FMODE, &[0]);
    script(e, S_FMODE_ANSWER, &[0]);
    script(e, S_CREATE, &[0x500]);
    script(e, S_CALLOC, &[SPARE]);
    // The FLS getter in the TLS slot (`TlsGetValue`, read by the crt family's
    // `___set_flsgetvalue`), which `__getptd_noexit` (in the crt family) asks for the thread's
    // data: also, while one is armed, an entry another thread keeps opening. `SetLastError` and
    // `__invoke_watson`. `__decode_pointer` (this family's) runs: the block holds no
    // `DecodePointer` and the handler's word is null, so there is no handler.
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, |e, _| {
        let sticky = e.mem.u32(STICKY);
        if sticky != 0 {
            let file = e.mem.u8(sticky) | 1;
            e.mem.set_u8(sticky, file);
        }
        ret(PTD)
    });
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00ec_7b08, |_, _| ret(0));
    // `InitializeCriticalSectionAndSpinCount`, `CloseHandle`, `GetFileType`, `GetLastError`,
    // `CreateFileA`, `SetStdHandle`, `LeaveCriticalSection`.
    e.register(0x00fd_f130, |e, _| ret(next(e, S_INIT)));
    e.register(0x00fd_f07c, |e, _| ret(next(e, S_CLOSE)));
    e.register(0x00fd_f200, |e, _| ret(next(e, S_TYPE)));
    e.register(0x00fd_f094, |e, _| ret(next(e, S_ERROR)));
    e.register(CREATE_FILE_A, |e, _| ret(next(e, S_CREATE)));
    e.register(CREATE_FILE_W, |e, _| {
        let n = e.mem.u32(WIDE_CREATE_CALLS);
        e.mem.set_u32(WIDE_CREATE_CALLS, n + 1);
        ret(next(e, S_CREATE))
    });
    e.register(OTHER_CREATE_FILE_A, |e, _| {
        let n = e.mem.u32(OTHER_CREATE_CALLS);
        e.mem.set_u32(OTHER_CREATE_CALLS, n + 1);
        ret(next(e, S_CREATE))
    });
    e.register(0x00fd_f224, |_, _| ret(0));
    e.register(0x00fd_f100, |_, _| ret(0));
    // `SetFilePointer`: the new position, and the high word through the pointer when there is one.
    e.register(0x00fd_f240, |e, a| {
        let low = next(e, S_SEEK);
        let high = next(e, S_SEEK_HIGH);
        if a[2] != 0 {
            e.mem.set_u32(a[2], high);
        }
        ret(low)
    });
    // `EnterCriticalSection`: another thread's move once, on its section.
    e.register(0x00fd_f05c, |e, a| {
        let section = e.mem.u32(RACE);
        if section != 0 && a[0] == section {
            let at = e.mem.u32(RACE + 4);
            let value = e.mem.u32(RACE + 8);
            if e.mem.u32(RACE + 12) != 0 {
                e.mem.set_u8(at, value as u8);
            } else {
                e.mem.set_u32(at, value);
            }
            e.mem.set_u32(RACE, 0);
        }
        ret(0)
    });
    // `_write_nolock`, `ReadFile` (the script's bytes into the buffer, the script's count through
    // the pointer; -1 fails), `_get_fmode` and `__calloc_crt`.
    e.register(0x00ed_c010, |e, a| {
        let wrote = next(e, S_WRITE);
        ret(if wrote == WHOLE { a[2] } else { wrote })
    });
    e.register(0x00fd_f080, |e, a| {
        let read = next(e, S_READ);
        let bytes = next(e, S_READ_BYTES).to_le_bytes();
        e.mem.write(a[1], &bytes[..a[2].min(4) as usize]);
        e.mem.set_u32(a[3], if read == NONE { 0 } else { read });
        ret(u32::from(read != NONE))
    });
    e.register(0x00ee_6236, |e, a| {
        let mode = next(e, S_FMODE);
        e.mem.set_u32(a[0], mode);
        ret(next(e, S_FMODE_ANSWER))
    });
    e.register(0x00ed_0d24, |e, _| ret(next(e, S_CALLOC)));
    // `_chsize_nolock`'s imports (the family's `_chsize_nolock` runs): `GetProcessHeap`, `HeapAlloc`
    // (as `__calloc_crt` answers), `HeapFree` and `SetEndOfFile`.
    e.register(0x00fd_f20c, |_, _| ret(HEAP));
    e.register(0x00fd_f1a0, |e, _| ret(next(e, S_CALLOC)));
    e.register(0x00fd_f1a4, |_, _| ret(1));
    e.register(0x00fd_f210, |e, _| ret(next(e, S_END_OF_FILE)));
}

/// The comparison: the C runtime's family not named. The world stands in for `_write_nolock`, one
/// of its members, so every call into the family goes by address on both sides, its words compared;
/// what each member does is compared in its own test.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        let members: Vec<u32> = (crt::CRT.funcs)().iter().map(|f| f.0).collect();
        self.goes_by_address(&members)
            .max_calls(MAX_CALLS)
            .max_cases(400)
    }
}

/// A setup from a function of the case, on the world.
fn with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        f(e, case)
    }
}

/// Handles: in the first block, in the second, past both, -2, -1 and negative.
const HANDLES: &[u32] = &[
    0,
    3,
    0x1f,
    0x20,
    0x21,
    0x3f,
    0x40,
    0xffff_fffe,
    0xffff_ffff,
    0x8000_0000,
];

// ---- The table ----

#[test]
fn get_osfhandle() {
    Diff::new(entry!(0x00ee_2e45, lowio::get_osfhandle(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(HANDLES),
            Input::Of(&[0x01, 0x00, 0x81]),
            Input::Of(&[1, 2]),
        ])
        .setup(with(|e, case| {
            let handle = case.word(0);
            table(e, case.word(2));
            if handle < 0x40 {
                e.mem.set_u8(entry(handle) + 4, case.word(1) as u8);
            }
            vec![handle]
        }))
        .run()
        .assert_same();
}

#[test]
fn set_osfhnd() {
    Diff::new(entry!(0x00ee_2d3e, lowio::set_osfhnd(u32, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 0x21, 0x40, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[NONE, 0x600]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[2, 1]),
        ])
        .setup(with(|e, case| {
            let handle = case.word(0);
            table(e, case.word(3));
            e.mem.set_u32(APP_TYPE, case.word(2));
            if handle < 0x40 {
                e.mem.set_u32(entry(handle), case.word(1));
            }
            vec![handle, 0x777]
        }))
        .run()
        .assert_same();
}

#[test]
fn free_osfhnd() {
    Diff::new(entry!(0x00ee_2dbf, lowio::free_osfhnd(u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 0x21, 0x40, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[0x01, 0x00, 0x41]),
            Input::Of(&[0x600, NONE]),
            Input::Of(&[1, 0]),
            Input::Of(&[2, 1]),
        ])
        .setup(with(|e, case| {
            let handle = case.word(0);
            table(e, case.word(4));
            e.mem.set_u32(APP_TYPE, case.word(3));
            if handle < 0x40 {
                e.mem.set_u8(entry(handle) + 4, case.word(1) as u8);
                e.mem.set_u32(entry(handle), case.word(2));
            }
            vec![handle]
        }))
        .run()
        .assert_same();
}

/// A handle's lock: set up already or not, its set-up failing, and another thread setting it up
/// while this one waits for lock 0xa.
#[test]
fn lock_fhandle() {
    Diff::new(entry!(0x00ee_2ebc, lowio::lock_fhandle(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[3, 0x21, 0]),
            Input::Of(&[1, 0, 5]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
        ])
        .setup(with(|e, case| {
            let handle = case.word(0);
            table(e, 2);
            e.mem.set_u32(entry(handle) + 8, case.word(1));
            script(e, S_INIT, &[case.word(2)]);
            if case.word(3) != 0 {
                race(e, LOCK_A, entry(handle) + 8, 1, false);
            }
            vec![handle]
        }))
        .run()
        .assert_same();
}

#[test]
fn unlock_fhandle() {
    Diff::new(entry!(0x00ee_2f5c, lowio::unlock_fhandle(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0x1f, 0x21])])
        .setup(with(|e, case| {
            table(e, 2);
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

/// `_alloc_osfhnd`'s ways, by scenario, with the free entry at a few places in its block.
#[test]
fn alloc_osfhnd() {
    Diff::new(entry!(0x00ee_2f83, lowio::alloc_osfhnd() -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
            Input::Of(&[0, 5, 0x1f]),
        ])
        .setup(with(|e, case| {
            let free = case.word(1);
            let at = entry(free);
            match case.word(0) {
                // A free entry with its lock set up: taken.
                0 => e.mem.set_u8(at + 4, 0),
                // Its lock not set up: set up, then taken.
                1 => {
                    e.mem.set_u8(at + 4, 0);
                    e.mem.set_u32(at + 8, 0);
                }
                // The set-up fails: the entry and every free one after it skipped; a new block,
                // its lock set up, or not (3).
                2 | 3 => {
                    e.mem.set_u8(at + 4, 0);
                    e.mem.set_u32(at + 8, 0);
                    e.mem.set_u8(entry(free ^ 1) + 4, 0);
                    script(
                        e,
                        S_INIT,
                        if case.word(0) == 2 {
                            &[0, 1][..]
                        } else {
                            &[0][..]
                        },
                    );
                }
                // Another thread opens the entry while this one waits for it: a new block.
                4 => {
                    e.mem.set_u8(at + 4, 0);
                    race(e, at + 0xc, at + 4, 1, true);
                }
                // Another thread sets up its lock while this one waits for lock 0xa.
                5 => {
                    e.mem.set_u8(at + 4, 0);
                    e.mem.set_u32(at + 8, 0);
                    race(e, LOCK_A, at + 8, 1, false);
                }
                // Nothing free: a new block; none to be had (7).
                6 => {}
                7 => script(e, S_CALLOC, &[0]),
                // Every block full.
                8 => table(e, 64),
                // Lock 0xb not set up yet: set up (9), or failing (10).
                9 | 10 => {
                    e.mem.set_u32(LOCK_TABLE + 8 * 0xb, 0);
                    e.mem.set_u8(at + 4, 0);
                    script(e, S_INIT, &[u32::from(case.word(0) == 9)]);
                }
                // The free entry in the second block.
                11 => {
                    table(e, 2);
                    e.mem.set_u8(entry(0x20 + free) + 4, 0);
                }
                // A new block whose lock can't be set up.
                12 => script(e, S_INIT, &[0]),
                // A free entry in a third block after a gap is never reached: the gap is filled.
                13 => {
                    table(e, 3);
                    e.mem.set_u32(PIOINFO + 4, 0);
                    e.mem.set_u8(entry(0x40 + free) + 4, 0);
                }
                // The set-up fails in the first block: the free entry of the second, its lock set
                // up, is skipped too; a new third block.
                _ => {
                    table(e, 2);
                    e.mem.set_u8(at + 4, 0);
                    e.mem.set_u32(at + 8, 0);
                    e.mem.set_u8(entry(0x20 + free) + 4, 0);
                    script(e, S_INIT, &[0, 1]);
                }
            }
            vec![]
        }))
        .run()
        .assert_same();
}

// ---- Seeks ----

#[test]
fn lseek_nolock() {
    Diff::new(entry!(
        0x00ed_d009,
        lowio::lseek_nolock(u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 4, 0xffff_fffe, 0x40]),
        Input::Of(&[0x40, NONE]),
        Input::Of(&[0, 6, 0x83]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x03, 0x01]),
    ])
    .setup(with(|e, case| {
        e.mem.set_u8(entry(4) + 4, 0);
        e.mem.set_u8(entry(3) + 4, case.word(4) as u8);
        script(e, S_SEEK, &[case.word(1)]);
        script(e, S_ERROR, &[case.word(2)]);
        vec![case.word(0), 5, case.word(3)]
    }))
    .run()
    .assert_same();
}

#[test]
fn lseeki64_nolock() {
    Diff::new(entry!(
        0x00ee_1fa7,
        lowio::lseeki64_nolock(u32, u32, u32, u32) -> u64
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 4, 0xffff_fffe]),
        Input::Of(&[0x40, NONE]),
        Input::Of(&[0, 7, NONE]),
        Input::Of(&[0, 6]),
        Input::Of(&[0, NONE]),
    ])
    .setup(with(|e, case| {
        e.mem.set_u8(entry(4) + 4, 0);
        e.mem.set_u8(entry(3) + 4, 0x03);
        script(e, S_SEEK, &[case.word(1)]);
        script(e, S_SEEK_HIGH, &[case.word(2)]);
        script(e, S_ERROR, &[case.word(3)]);
        vec![case.word(0), 0x10, case.word(4), 1]
    }))
    .run()
    .assert_same();
}

/// `_lseeki64`: refused handles, a handle another thread closes while this one waits for its lock,
/// the lock set up or failing, and the seek's own ways.
#[test]
fn lseeki64() {
    Diff::new(entry!(
        0x00ee_202c,
        lowio::lseeki64(u32, u32, u32, u32) -> u64
    ))
    .common()
    .inputs(&[
        Input::Of(&[3, 4, 0x40, 0xffff_fffe, 0x8000_0000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x40, NONE]),
        Input::Of(&[0, 6]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
    ])
    .setup(with(|e, case| {
        let handle = case.word(0);
        e.mem.set_u8(entry(4) + 4, 0);
        e.mem.set_u32(entry(3) + 8, case.word(4));
        script(e, S_INIT, &[case.word(5)]);
        if case.word(1) != 0 {
            race(e, entry(3) + 0xc, entry(3) + 4, 0x80, true);
        }
        script(e, S_SEEK, &[case.word(2)]);
        script(e, S_SEEK_HIGH, &[2]);
        script(e, S_ERROR, &[case.word(3)]);
        vec![handle, 0x20, 0, 2]
    }))
    .run()
    .assert_same();
}

#[test]
fn isatty() {
    Diff::new(entry!(0x00ee_2145, lowio::isatty(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 3, 0x1f, 0x20, 0xffff_fffe, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[0x01, 0x41, 0xc1, 0x40, 0x81]),
        ])
        .setup(with(|e, case| {
            let handle = case.word(0);
            if handle < 0x20 {
                e.mem.set_u8(entry(handle) + 4, case.word(1) as u8);
            }
            vec![handle]
        }))
        .run()
        .assert_same();
}

// ---- Closing and writing ----

/// `_close_nolock`: handles 1 and 2 with the other open or not and on the same Windows handle or
/// not, an open handle without a Windows handle (5), a failed close with and without an error, and
/// a console program (the standard handles cleared).
#[test]
fn close_nolock() {
    Diff::new(entry!(0x00ed_809e, lowio::close_nolock(u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[1, 2, 3, 5]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 6]),
            Input::Of(&[0, 1]),
        ])
        .setup(with(|e, case| {
            e.mem.set_u8(entry(1) + 4, case.word(1) as u8);
            e.mem.set_u8(entry(2) + 4, case.word(2) as u8);
            if case.word(3) != 0 {
                e.mem.set_u32(entry(2), e.mem.u32(entry(1)));
            }
            e.mem.set_u32(entry(5), NONE);
            script(e, S_CLOSE, &[case.word(4)]);
            script(e, S_ERROR, &[case.word(5)]);
            e.mem.set_u32(APP_TYPE, case.word(6));
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

/// `_close`: refused handles, a handle another thread closes while this one waits, and the close's
/// own ways.
#[test]
fn close() {
    Diff::new(entry!(0x00ed_813a, lowio::close(u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[3, 4, 0x40, 0xffff_fffe, 0x8000_0000]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 6]),
        ])
        .setup(with(|e, case| {
            e.mem.set_u8(entry(4) + 4, 0);
            if case.word(1) != 0 {
                race(e, entry(3) + 0xc, entry(3) + 4, 0, true);
            }
            script(e, S_CLOSE, &[case.word(2)]);
            script(e, S_ERROR, &[case.word(3)]);
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

#[test]
fn write() {
    Diff::new(entry!(0x00ed_c743, lowio::write(u32, Ptr, u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[3, 4, 0x40, 0xffff_fffe, 0x8000_0000]),
            Input::Of(&[0, 1]),
            Input::Of(&[WHOLE, NONE, 1]),
            Input::Of(&[3, 0]),
        ])
        .setup(with(|e, case| {
            e.mem.set_u8(entry(4) + 4, 0);
            if case.word(1) != 0 {
                race(e, entry(3) + 0xc, entry(3) + 4, 0x80, true);
            }
            script(e, S_WRITE, &[case.word(2)]);
            vec![case.word(0), BUFFER, case.word(3)]
        }))
        .run()
        .assert_same();
}

// ---- Opening ----

/// The handle every open takes: the first block full but handle 7.
fn free_handle(e: &Engine) {
    e.mem.set_u8(entry(7) + 4, 0);
    e.mem.set_u32(entry(7), NONE);
    e.mem.set_u8(entry(7) + 0x24, 0xff);
}

/// The arguments: every access, creation, attribute and text-mode flag, the share flags (one
/// bad), the permission modes against `_umask`, and `_get_fmode`'s default.
const ARGUMENTS: &[Input] = &[
    Input::Of(&[
        0x8000, 0x8001, 0x8002, 0x8003, 0x4000, 0x4002, 0, 0x8101, 0x8301, 0x8501, 0x8701, 0x8200,
        0x8600, 0x8400, 0x8080, 0x8040, 0x9000, 0x8020, 0x8010, 0x8030, 0x8008, 0x8009, 0x1_4009,
        0x1_0301, 0x4_0301, 0x2_0302, 0x4_0002, 0x4_0000, 0x1_4000, 0x2_4000, 0x4_4301, 0x1_0302,
        0x2_0000,
    ]),
    Input::Of(&[0x40, 0x10, 0x20, 0x30, 0x80, 0x50]),
    Input::Of(&[0x180, 0x100, 0x80]),
    Input::Of(&[0, 0x80]),
    Input::Of(&[0, 0x8000, 0x4_0000, 0x2_0000]),
];

/// [`ARGUMENTS`]' set-up, with the narrow path or, for the wide build, the wide one.
fn arguments(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        e.mem.set_u32(UMASK, case.word(3));
        script(e, S_FMODE, &[case.word(4)]);
        vec![
            RESULT,
            FLAG,
            path(wide),
            case.word(0),
            case.word(1),
            case.word(2),
        ]
    })
}

/// The open's failures and file types, by scenario, over a few flags: no handle, the create
/// failing (retried write-only where the flags allow) or failing once, `GetFileType` 0 with and
/// without an error, a device, a pipe, `_get_fmode` failing or answering binary or UTF-8, the
/// reopen of a write-only file opened to read its mark failing or not, and another `CreateFileA` in
/// the create's import word for an open, a retried open and an open then reopened.
const FAILURES: &[Input] = &[
    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]),
    Input::Of(&[0x8001, 0x8002, 0x1_8009, 0x8000, 0x4002, 0x4_0000, 0x2_4109]),
];

/// [`FAILURES`]' set-up, with the narrow path or, for the wide build, the wide one.
fn failures(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        if case.word(0) >= 11 {
            e.mem.set_u32(create_file(wide), OTHER_CREATE_FILE_A);
        }
        match case.word(0) {
            0 => {
                e.mem.set_u32(LOCK_TABLE + 8 * 0xb, 0);
                script(e, S_INIT, &[0]);
            }
            1 => {
                script(e, S_CREATE, &[NONE]);
                script(e, S_ERROR, &[2]);
            }
            2 => {
                script(e, S_CREATE, &[NONE, 0x504]);
                script(e, S_ERROR, &[5]);
            }
            3 => script(e, S_TYPE, &[0]),
            4 => {
                script(e, S_TYPE, &[0]);
                script(e, S_ERROR, &[6]);
            }
            5 => script(e, S_TYPE, &[2]),
            6 => script(e, S_TYPE, &[3]),
            7 => {
                script(e, S_FMODE, &[0x8000]);
                script(e, S_FMODE_ANSWER, &[0x16]);
            }
            8 => script(e, S_FMODE, &[0x4_0000]),
            9 => {
                script(e, S_CREATE, &[0x500, NONE]);
                script(e, S_ERROR, &[5]);
            }
            11 => {}
            12 => {
                script(e, S_CREATE, &[NONE, 0x504]);
                script(e, S_ERROR, &[5]);
            }
            _ => script(e, S_CREATE, &[0x500, 0x504]),
        }
        vec![RESULT, FLAG, path(wide), case.word(1), 0x40, 0x180]
    })
}

/// A text file opened read-write: the trailing Ctrl-Z cut off or not, every seek and the cut
/// failing, a negative end, and a device or pipe, which is left alone. The cut is the family's
/// `_chsize_nolock` (the seeks answer the last byte at 0x40): no change; growing to it with the
/// write failing, which answers `errno` (-1 here, so the open fails); shrinking to it with
/// `SetEndOfFile` failing (`EACCES`, which the open does not take for a failure); growing to it.
const CTRL_Z: &[Input] = &[
    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
    Input::Of(&[0x4002, 0x4302, 0x4102]),
    Input::Of(&[1, 2, 3]),
];

/// [`CTRL_Z`]' set-up, with the narrow path or, for the wide build, the wide one.
fn ctrl_z(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        script(e, S_TYPE, &[case.word(2)]);
        script(e, S_READ_BYTES, &[0x1a]);
        match case.word(0) {
            0 => {}
            1 => {
                script(e, S_SEEK, &[0x40, 0x40, 0x20]);
                script(e, S_WRITE, &[NONE]);
                e.mem.set_u32(PTD + 8, NONE);
            }
            2 => script(e, S_READ_BYTES, &[0x61]),
            3 => script(e, S_READ, &[1]),
            4 => {
                script(e, S_SEEK, &[NONE, 0]);
                script(e, S_ERROR, &[0x83]);
            }
            5 => {
                script(e, S_SEEK, &[NONE, 0]);
                script(e, S_ERROR, &[6]);
            }
            6 => {
                script(e, S_SEEK, &[0x40, NONE]);
                script(e, S_ERROR, &[6]);
            }
            7 => script(e, S_SEEK, &[0x8000_0010, 0]),
            9 => {
                script(e, S_SEEK, &[0x40, 0x40, 0x80, 0x40]);
                script(e, S_END_OF_FILE, &[0]);
                script(e, S_ERROR, &[5]);
            }
            10 => script(e, S_SEEK, &[0x40, 0x40, 0x20, 0x40]),
            _ => script(e, S_SEEK, &[NONE, 0]),
        }
        vec![RESULT, FLAG, path(wide), case.word(1), 0x40, 0x180]
    })
}

/// The byte-order marks: each access and creation, each Unicode mode, an empty file or not (by its
/// low or high word), the mark read (each answer and mark) and written (whole, a byte at a time,
/// failing), and each seek of the step failing.
const MARKS: &[Input] = &[
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 0x100, 0x200, 0x300, 0x500]),
    Input::Of(&[0x4_0000, 0x1_0000, 0x2_0000, 0x1_4000, 0x4_4000]),
    Input::Of(&[0x40, 0, 1]),
    Input::Of(&[3, 2, NONE, 1]),
    Input::Of(&[0x00bf_bbef, 0xfffe, 0xfeff, 0x41]),
    Input::Of(&[WHOLE, 1, NONE]),
    Input::Of(&[0, 1, 2]),
];

/// [`MARKS`]' set-up, with the narrow path or, for the wide build, the wide one.
fn marks(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        let end = case.word(3);
        let fails = case.word(7);
        script(
            e,
            S_SEEK,
            &[
                if end == 1 { 0 } else { end },
                if fails == 1 { NONE } else { 0 },
                if fails == 2 { NONE } else { 0 },
            ],
        );
        script(e, S_SEEK_HIGH, &[u32::from(end == 1), 0]);
        script(e, S_ERROR, &[6]);
        script(e, S_READ, &[case.word(4)]);
        script(e, S_READ_BYTES, &[case.word(5)]);
        let write = case.word(6);
        if write == 1 {
            script(e, S_WRITE, &[1, WHOLE]);
        } else {
            script(e, S_WRITE, &[write]);
        }
        let flags = case.word(0) | case.word(1) | case.word(2);
        vec![RESULT, FLAG, path(wide), flags, 0x40, 0x180]
    })
}

/// The open helper: no result pointer, no path, the secure flag against the mode, and the open
/// succeeding, failing with the handle locked, failing before it, and finding no handle. Every way
/// the open fails with the flag set has cleared the handle's `FOPEN` already, so the last
/// (4) has another thread open the entry again meanwhile, for the clearing here to show.
const HELPER: &[Input] = &[
    Input::Of(&[1, 0]),
    Input::Of(&[1, 0]),
    Input::Of(&[1, 0]),
    Input::Of(&[0x180, 0x100, 0x181, 0x80, 0x200]),
    Input::Of(&[0, 1, 2, 3, 4]),
];

/// [`HELPER`]' set-up, with the narrow path or, for the wide build, the wide one.
fn helper(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        let share = match case.word(4) {
            1 | 4 => {
                script(e, S_CREATE, &[NONE]);
                script(e, S_ERROR, &[2]);
                if case.word(4) == 4 {
                    e.mem.set_u32(STICKY, entry(7) + 4);
                }
                0x40
            }
            2 => 0x50,
            3 => {
                e.mem.set_u32(LOCK_TABLE + 8 * 0xb, 0);
                script(e, S_INIT, &[0]);
                0x40
            }
            _ => 0x40,
        };
        vec![
            path(wide) * case.word(1),
            0x8000,
            share,
            case.word(3),
            RESULT * case.word(0),
            case.word(2),
        ]
    })
}

/// `_sopen_s`: no result pointer, no path, a bad mode, each kind of access, and the open failing.
const SECURE: &[Input] = &[
    Input::Of(&[1, 0]),
    Input::Of(&[0x180, 1]),
    Input::Of(&[0x8000, 0x4_0301, 0x8003]),
    Input::Of(&[0, 1]),
];

/// [`SECURE`]' set-up, with the narrow path or, for the wide build, the wide one.
fn secure(wide: bool) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    with(move |e, case| {
        free_handle(e);
        if case.word(3) != 0 {
            script(e, S_CREATE, &[NONE]);
            script(e, S_ERROR, &[2]);
        }
        vec![
            RESULT,
            path(wide) * case.word(0),
            case.word(2),
            0x40,
            case.word(1),
        ]
    })
}

/// The open's path: narrow, or wide for the wide build.
fn path(wide: bool) -> u32 {
    if wide {
        WIDE_PATH
    } else {
        PATH
    }
}

/// The import slot the open calls through: `CreateFileW`'s for the wide build.
fn create_file(wide: bool) -> u32 {
    if wide {
        CREATE_FILE_W
    } else {
        CREATE_FILE_A
    }
}

#[test]
fn tsopen_nolock_arguments() {
    Diff::new(entry!(
        0x00ee_311d,
        lowio::tsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(ARGUMENTS)
    .setup(arguments(false))
    .run()
    .assert_same();
}

#[test]
fn wtsopen_nolock_arguments() {
    Diff::new(entry!(
        0x00ee_50ef,
        lowio::wtsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(ARGUMENTS)
    .setup(arguments(true))
    .run()
    .assert_same();
}

#[test]
fn tsopen_nolock_failures() {
    Diff::new(entry!(
        0x00ee_311d,
        lowio::tsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(FAILURES)
    .setup(failures(false))
    .run()
    .assert_same();
}

#[test]
fn wtsopen_nolock_failures() {
    Diff::new(entry!(
        0x00ee_50ef,
        lowio::wtsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(FAILURES)
    .setup(failures(true))
    .run()
    .assert_same();
}

#[test]
fn tsopen_nolock_ctrl_z() {
    Diff::new(entry!(
        0x00ee_311d,
        lowio::tsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(CTRL_Z)
    .setup(ctrl_z(false))
    .run()
    .assert_same();
}

#[test]
fn wtsopen_nolock_ctrl_z() {
    Diff::new(entry!(
        0x00ee_50ef,
        lowio::wtsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(CTRL_Z)
    .setup(ctrl_z(true))
    .run()
    .assert_same();
}

#[test]
fn tsopen_nolock_marks() {
    Diff::new(entry!(
        0x00ee_311d,
        lowio::tsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(MARKS)
    .max_cases(600)
    .setup(marks(false))
    .run()
    .assert_same();
}

#[test]
fn wtsopen_nolock_marks() {
    Diff::new(entry!(
        0x00ee_50ef,
        lowio::wtsopen_nolock(Ptr, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(MARKS)
    .max_cases(600)
    .setup(marks(true))
    .run()
    .assert_same();
}

#[test]
fn sopen_helper() {
    Diff::new(entry!(
        0x00ee_383c,
        lowio::sopen_helper(Ptr, u32, u32, u32, Ptr, u32) -> u32
    ))
    .common()
    .inputs(HELPER)
    .setup(helper(false))
    .run()
    .assert_same();
}

#[test]
fn wsopen_helper() {
    Diff::new(entry!(
        0x00ee_580f,
        lowio::wsopen_helper(Ptr, u32, u32, u32, Ptr, u32) -> u32
    ))
    .common()
    .inputs(HELPER)
    .setup(helper(true))
    .run()
    .assert_same();
}

#[test]
fn sopen_s() {
    Diff::new(entry!(
        0x00ee_3908,
        lowio::sopen_s(Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(SECURE)
    .setup(secure(false))
    .run()
    .assert_same();
}

#[test]
fn wsopen_s() {
    Diff::new(entry!(
        0x00ee_58db,
        lowio::wsopen_s(Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(SECURE)
    .setup(secure(true))
    .run()
    .assert_same();
}

// ---- Batch core-009 (part a): `_chsize_nolock` and the stream positions ----

/// `_chsize_nolock`'s ways, as `(SetFilePointer's answers, the new size)`: the same size; the
/// position's or the end's seek failing; growing by a little, past a write's 0x1000 bytes, with
/// the heap failing, the write failing (`ERROR_ACCESS_DENIED` in `_doserrno` or not) or short;
/// shrinking, with `SetEndOfFile` failing or the seek to the size failing; the way back failing.
const CHSIZE_WAYS: &[(&[u32], u64)] = &[
    (&[0x40], 0x40),
    (&[NONE], 0x40),
    (&[0x40, NONE], 0x40),
    (&[0x10, 0x20], 0x40),
    (&[0x10, 0x20], 0x2040),
    (&[0x10, 0x20], 0x40),
    (&[0x10, 0x20], 0x40),
    (&[0x10, 0x20], 0x40),
    (&[0x10, 0x20], 0x1_0000_0000),
    (&[0x10, 0x80], 0x40),
    (&[0x10, 0x80], 0x40),
    (&[0x10, 0x80, NONE], 0x40),
    (&[0x40, 0x40, NONE], 0x40),
    (&[0x10, 0x20], 0x30),
];

#[test]
fn chsize_nolock() {
    Diff::new(entry!(
        0x00ee_5fc4,
        files::chsize_nolock(u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]),
        Input::Of(&[3, 4]),
    ])
    .setup(with(|e, case| {
        let way = case.word(0);
        let (seeks, size) = CHSIZE_WAYS[way as usize];
        script(e, S_SEEK, seeks);
        script(e, S_ERROR, &[6]);
        match way {
            5 => script(e, S_CALLOC, &[0]),
            6 => {
                script(e, S_WRITE, &[NONE]);
                e.mem.set_u32(PTD + 0xc, 5);
            }
            7 => script(e, S_WRITE, &[NONE]),
            8 => script(e, S_WRITE, &[0x800, 0x7fff_f000, 0x7fff_f000, WHOLE]),
            10 => script(e, S_END_OF_FILE, &[0]),
            13 => script(e, S_WRITE, &[4, 0, WHOLE]),
            _ => {}
        }
        vec![case.word(1), size as u32, (size >> 32) as u32]
    }))
    .run()
    .assert_same();
}

/// `_setmode_nolock`: each mode from each state of `osfile`'s `FTEXT` and the text-mode byte.
#[test]
fn setmode_nolock() {
    Diff::new(entry!(0x00ee_617a, files::setmode_nolock(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[3, 0x21, 0xffff_ffe0]),
            Input::Of(&[0x4000, 0x8000, 0x1_0000, 0x2_0000, 0x4_0000, 0x1234, 0]),
            Input::Of(&[0x81, 0x01]),
            Input::Of(&[0, 0x80, 0x01, 0x82, 0x7f, 0xc1]),
        ])
        .setup(with(|e, case| {
            table(e, 2);
            e.mem.set_u32(PIOINFO - 4, BLOCKS + 0x1000);
            let handle = case.word(0);
            let at = if handle == 0xffff_ffe0 {
                BLOCKS + 0x1000
            } else {
                entry(handle)
            };
            e.mem.set_u8(at + 4, case.word(2) as u8);
            e.mem.set_u8(at + 0x24, case.word(3) as u8);
            vec![handle, case.word(1)]
        }))
        .run()
        .assert_same();
}

/// The stream `_ftelli64_nolock` and `_fseeki64_nolock` work on, and its buffer's bytes (line ends
/// of both kinds, a UTF-8 sequence).
const STREAM: u32 = OUT + 0x300;
/// How many bytes `ReadFile` answers.
const READ_ANSWER: u32 = OUT + 0x340;
const STREAM_BYTES: &[u8] = b"ab\ncd\r\nef\xc3\xa9g\nhijklmnop";

/// `ReadFile`'s import slot, and the UTF-8 trail-byte counts.
const READ_FILE: u32 = 0x00fd_f080;
const TRAIL_BYTES: u32 = 0x011c_2790;

/// A stream on `handle` with `flags`, its pointer `ahead` bytes into the buffer and `count` bytes
/// left; the handle's `osfile` and text mode as given; `ReadFile` answering `read` bytes of the
/// buffer's text (0: it fails), the trail-byte table filled.
#[allow(clippy::too_many_arguments)]
fn stream(
    e: &mut Engine,
    handle: u32,
    flags: u32,
    ahead: u32,
    count: u32,
    osfile: u8,
    mode: u8,
    read: u32,
) {
    e.mem.write(BUFFER, STREAM_BYTES);
    e.mem.set_u32(STREAM, BUFFER + ahead);
    e.mem.set_u32(STREAM + 4, count);
    e.mem.set_u32(STREAM + 8, BUFFER);
    e.mem.set_u32(STREAM + 0xc, flags);
    e.mem.set_u32(STREAM + 0x10, handle);
    e.mem.set_u32(STREAM + 0x18, 0x1000);
    let at = entry(handle);
    e.mem.set_u8(at + 4, osfile);
    e.mem.set_u8(at + 0x24, mode);
    e.mem.set_u32(at + 0x28, 0x30);
    e.mem.set_u32(at + 0x2c, 0);
    e.mem.set_u32(at + 0x30, u32::from(mode == 1));
    for c in 0..0x100u32 {
        let trail = match c {
            0xc0..=0xdf => 1,
            0xe0..=0xef => 2,
            0xf0..=0xf7 => 3,
            _ => 0,
        };
        e.mem.set_u8(TRAIL_BYTES + c, trail);
    }
    e.mem.set_u32(READ_ANSWER, read);
    e.register(READ_FILE, |e, a| {
        let read = e.mem.u32(READ_ANSWER);
        e.mem.write(
            a[1],
            &STREAM_BYTES[..read.min(STREAM_BYTES.len() as u32) as usize],
        );
        e.mem.set_u32(a[3], read);
        ret(u32::from(read != 0))
    });
}

/// Flags: unbuffered, read, write and read-write buffered, a `setvbuf` buffer, no mode, a CR LF
/// pending.
const STREAM_FLAGS: &[u32] = &[0x0, 0x9, 0xa, 0x89, 0x101, 0x8, 0x2009, 0x80];

/// `_ftelli64_nolock`: each kind of stream, text and binary handles in each mode, the position
/// found or failing (or 0), the end the position or not, the seek back failing, the UTF-8 re-read
/// from its start (found or not) failing or short.
#[test]
fn ftelli64_nolock() {
    Diff::new(entry!(0x00ed_ed40, io2::ftelli64_nolock(u32) -> u64))
        .common()
        .inputs(&[
            Input::Of(STREAM_FLAGS),
            Input::Of(&[0x81, 0x01, 0x85]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[6, 0, 0x14]),
            Input::Of(&[5, 0, 0xffff_fff0]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0x1c, 0, 3]),
        ])
        .max_cases(700)
        .setup(with(|e, case| {
            stream(
                e,
                3,
                case.word(0),
                case.word(3),
                case.word(4),
                case.word(1) as u8,
                case.word(2) as u8,
                case.word(6),
            );
            script(e, S_ERROR, &[6]);
            match case.word(5) {
                1 => script(e, S_SEEK, &[NONE]),
                2 => script(e, S_SEEK, &[0x40, 0x80, 0x40]),
                3 => script(e, S_SEEK, &[0x40, 0x30, NONE]),
                4 => script(e, S_SEEK, &[0]),
                5 => script(e, S_SEEK, &[0x40, 0x40]),
                _ => script(e, S_SEEK, &[0x40, 0x30, 0x40]),
            }
            vec![STREAM]
        }))
        .run()
        .assert_same();
}

/// `_fseeki64_nolock`: no mode or a bad origin (`EINVAL`), each origin (the current one through
/// `_ftelli64_nolock`), a write buffer flushed, a read-write stream dropping its mode, a read buffer
/// without `setvbuf` back to 0x200, the seek failing.
#[test]
fn fseeki64_nolock() {
    Diff::new(entry!(
        0x00ed_f0d6,
        io2::fseeki64_nolock(u32, u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x1, 0x0, 0x2, 0x82, 0x9, 0x409, 0x11, 0xa]),
        Input::Of(&[0x10, 0xffff_fff0]),
        Input::Of(&[0, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .max_cases(400)
    .setup(with(|e, case| {
        stream(e, 4, case.word(0), 6, 5, 0x01, 0, 0);
        script(e, S_ERROR, &[6]);
        if case.word(4) == 1 {
            script(e, S_SEEK, &[0x40, NONE]);
        }
        vec![STREAM, case.word(1), case.word(2), case.word(3)]
    }))
    .run()
    .assert_same();
}
