//! The differential test of the C runtime family's stream functions (`engine_typed::crt::stream`:
//! `_flsbuf`, `_stbuf`, `_ftbuf`, `_fileno`, `_freebuf`, `_openfile`, `_getstream`, `_getbuf`)
//! against their translations, under both control words (the family's row is `Threads::Both`).
//!
//! The world holds the runtime's own tables at the exe's addresses: the standard streams
//! (`__iob_func`'s table), `__piob` and `_nstream`, `__pioinfo` with two blocks of `ioinfo` entries
//! and `_nhandle`, the lock table with a critical section for each lock, `_stdbuf`, `_cflush` and
//! `_commode`, the `ccs=` mode strings and the import table's words (their slots' own addresses,
//! as the engine's loader leaves them). The runtime's translations run on them: `_isatty`,
//! `_flush`, `_write`, `_lseeki64`, `_sopen_s` down to `_alloc_osfhnd`, `_lock` and the lock
//! helpers.
//!
//! What stands in: the thread block as `__getptd_noexit` finds it (the FLS getter
//! `___set_flsgetvalue` answers, logged, and `SetLastError`), `__decode_pointer` (no
//! invalid-parameter handler) and `__invoke_watson`, `_malloc_crt` (fails when the case says) and
//! `free` (logged), `_write_nolock` (writes short when the case says), `_get_fmode`,
//! `_mbsnbcmp` and `_mbsnbicmp`, and the Windows imports the runtime calls: the critical sections
//! (initialising fails when the case says; entering one may mark a stream busy), `SetFilePointer`
//! (fails when the case says), `GetLastError`, `CreateFileA`, `GetFileType`, `CloseHandle` and
//! `SetStdHandle`. Each logs its words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, stream};

/// The most calls one run makes here is a few hundred.
const MAX_CALLS: usize = 4_000;

/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
/// The case's switches the stand-ins read.
const CTRL: u32 = 0x0306_0000;
/// `_malloc_crt` answers 0.
const MALLOC_FAILS: u32 = CTRL;
/// `_write_nolock` writes one byte less than asked.
const WRITE_SHORT: u32 = CTRL + 4;
/// `SetFilePointer` fails (with `GetLastError` 5).
const SEEK_FAILS: u32 = CTRL + 8;
/// `InitializeCriticalSectionAndSpinCount` fails.
const INIT_FAILS: u32 = CTRL + 0xc;
/// Entering the critical section at this address marks the stream at [`BUSY_STREAM`] in use
/// (`_IOREAD`).
const BUSY_SECTION: u32 = CTRL + 0x10;
const BUSY_STREAM: u32 = CTRL + 0x14;

/// The streams `_getstream` searches (0x40 apart), and the one stream the other tests use.
const STREAMS: u32 = 0x0500_0000;
const STREAM: u32 = STREAMS + 0x800;
/// Buffers: a stream's own, and `_stdbuf`'s preset one.
const BUFFER: u32 = 0x0501_0000;
const SHARED_BUFFER: u32 = 0x0501_2000;
/// The two blocks of `ioinfo` entries.
const IOINFO: u32 = 0x0502_0000;
/// The thread's CRT data block, and the FLS getter that hands it out.
const PTD: u32 = 0x0504_0000;
const FLS_GETTER: u32 = 0x0e7f_0000;
/// The mode strings and paths.
const TEXT: u32 = 0x0505_0000;
/// `__piob`'s array.
const PIOB_ARRAY: u32 = 0x0506_0000;
/// The locks' critical sections (0x18 bytes each, by lock number).
const SECTIONS: u32 = 0x0507_0000;

/// The runtime's globals.
const IOB: u32 = 0x011c_1a08;
const STDOUT: u32 = IOB + 0x20;
const STDERR: u32 = IOB + 0x40;
const BAD_IOINFO: u32 = 0x011c_26f0;
const LOCK_TABLE: u32 = 0x011c_28a8;
const CFLUSH: u32 = 0x0126_fdf0;
const STDBUF: u32 = 0x0127_04a8;
const LOCKS_READY: u32 = 0x0127_05bc;
const COMMODE: u32 = 0x0127_08d8;
const NHANDLE: u32 = 0x0127_094c;
const PIOINFO: u32 = 0x0127_0960;
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;

/// Callees the translations reach with a plain Rust call: `_errno`, the invalid-parameter report,
/// `__doserrno` and `_dosmaperr` (from the low-level file handles' translations), `__iob_func`,
/// `_lock_file2` and `_unlock_file2`.
const ERRNO: u32 = 0x00ec_85e3;
const INVALID_PARAMETER: u32 = 0x00ec_7c30;
const DOSERRNO: u32 = 0x00ec_85f6;
const DOSMAPERR: u32 = 0x00ec_8609;
const IOB_FUNC: u32 = 0x00ec_df44;
const LOCK_FILE2: u32 = 0x00ec_e05c;
const UNLOCK_FILE2: u32 = 0x00ec_e0ca;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_all(e: &mut Engine, tag: u32, words: &[u32]) {
    for w in words {
        log(e, tag, *w);
    }
}

/// The bytes at `at` up to its zero.
fn c_string(e: &Engine, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut p = at;
    loop {
        let b = e.mem.u8(p);
        if b == 0 {
            return out;
        }
        out.push(b);
        p += 1;
    }
}

/// `_mbsnbcmp`'s and `_mbsnbicmp`'s answer in the C locale: the first `n` bytes compared, up to a
/// zero; 0 when alike.
fn compare(e: &Engine, a: u32, b: u32, n: u32, fold: bool) -> u32 {
    for i in 0..n {
        let (mut x, mut y) = (e.mem.u8(a + i), e.mem.u8(b + i));
        if fold {
            x = x.to_ascii_lowercase();
            y = y.to_ascii_lowercase();
        }
        if x != y {
            return if x < y { u32::MAX } else { 1 };
        }
        if x == 0 {
            return 0;
        }
    }
    0
}

/// A lock's critical section.
fn section(lock: u32) -> u32 {
    SECTIONS + lock * 0x18
}

/// The `ioinfo` entry of a handle in the two blocks.
fn entry(handle: u32) -> u32 {
    IOINFO + (handle >> 5) * 0x800 + (handle & 0x1f) * 0x40
}

/// The pages, the tables, the strings and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.map(CTRL, 0x1000);
    for page in [
        0x00fd_f000,
        0x010f_4000,
        0x011c_1000,
        0x011c_2000,
        0x0126_f000,
        0x0127_0000,
        0x0127_1000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(STREAMS, 0x1000);
    e.map(BUFFER, 0x3000);
    e.map(IOINFO, 0x1000);
    e.map(PTD, 0x1000);
    e.map(TEXT, 0x1000);
    e.map(PIOB_ARRAY, 0x1000);
    e.map(SECTIONS, 0x1000);
    // The `ccs=` strings `_openfile` compares with.
    for (at, text) in [
        (0x010f_4c10u32, &b"ccs"[..]),
        (0x010f_4c14, b"UTF-8"),
        (0x010f_4c1c, b"UTF-16LE"),
        (0x010f_4c28, b"UNICODE"),
    ] {
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
    }
    for slot in (0x00fd_f000..0x00fd_f400).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    // Every lock has its section; the start-up is done.
    for lock in 0..0x24 {
        e.mem.set_u32(LOCK_TABLE + 8 * lock, section(lock));
        e.mem.set_u32(LOCK_TABLE + 8 * lock + 4, 1);
    }
    e.mem.set_u32(LOCKS_READY, 1);
    // Two blocks of handles: block 0's first five open, the rest free; block 1 all open. Each
    // entry has its Windows handle (0x700 + the handle) and a lock set up.
    e.mem.set_u32(PIOINFO, IOINFO);
    e.mem.set_u32(PIOINFO + 4, IOINFO + 0x800);
    e.mem.set_u32(NHANDLE, 0x40);
    for handle in 0..0x40 {
        let at = entry(handle);
        let open = !(5..0x20).contains(&handle);
        e.mem
            .set_u32(at, if open { 0x700 + handle } else { u32::MAX });
        e.mem.set_u8(at + 4, u8::from(open));
        e.mem.set_u8(at + 5, 0xa);
        e.mem.set_u32(at + 8, 1);
    }
    e.mem.set_u32(PIOB, PIOB_ARRAY);
    e.mem.set_u32(COMMODE, 0);
    e.mem.set_u32(CFLUSH, 7);

    // The FLS getter in the TLS slot (`TlsGetValue`, read by the crt family's
    // `___set_flsgetvalue`), which `__getptd_noexit` (in the crt family) asks for the thread block,
    // and `SetLastError`.
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, |e, _| {
        log(e, 0x1165, 0);
        ret(PTD)
    });
    e.register(0x00fd_f1dc, |e, a| {
        log(e, 0xf1dc, a[0]);
        ret(0)
    });
    e.register(0x00ed_0f92, |e, a| {
        log(e, 0x0f92, a[0]);
        ret(0)
    });
    e.register(0x00ec_7b08, |e, a| {
        log_all(e, 0x7b08, a);
        ret(0)
    });
    // `_malloc_crt` and `free`.
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        if e.mem.u32(MALLOC_FAILS) != 0 {
            return ret(0);
        }
        ret(engine_core::units::crt::malloc(e, a[0]).addr())
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    // `_write_nolock`: the handle, the count and the first byte.
    e.register(0x00ed_c010, |e, a| {
        log_all(e, 0xc010, &a[..3]);
        log(e, 0xc011, u32::from(e.mem.u8(a[1])));
        let short = e.mem.u32(WRITE_SHORT);
        ret(a[2].wrapping_sub(short))
    });
    // `_get_fmode`: the text default.
    e.register(0x00ee_6236, |e, a| {
        log(e, 0x6236, 0);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x00ec_b849, |e, a| {
        log_all(e, 0xb849, &a[..3]);
        ret(compare(e, a[0], a[1], a[2], false))
    });
    e.register(0x00ec_ba8e, |e, a| {
        log_all(e, 0xba8e, &a[..3]);
        ret(compare(e, a[0], a[1], a[2], true))
    });
    // EnterCriticalSection, LeaveCriticalSection, InitializeCriticalSectionAndSpinCount.
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        if a[0] == e.mem.u32(BUSY_SECTION) {
            let stream = e.mem.u32(BUSY_STREAM);
            let flags = e.mem.u32(stream + 0xc) | 1;
            e.mem.set_u32(stream + 0xc, flags);
        }
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(0x00fd_f130, |e, a| {
        log_all(e, 0xf130, &a[..2]);
        ret(u32::from(e.mem.u32(INIT_FAILS) == 0))
    });
    // SetFilePointer: position 0x100 (high word 0), or -1.
    e.register(0x00fd_f240, |e, a| {
        log_all(e, 0xf240, &a[..4]);
        if e.mem.u32(SEEK_FAILS) != 0 {
            return ret(u32::MAX);
        }
        if a[2] != 0 {
            e.mem.set_u32(a[2], 0);
        }
        ret(0x100)
    });
    e.register(0x00fd_f094, |e, _| {
        log(e, 0xf094, 0);
        ret(5 * e.mem.u32(SEEK_FAILS))
    });
    // CreateFileA, GetFileType (a character device), CloseHandle, SetStdHandle.
    e.register(0x00fd_f088, |e, a| {
        log_all(e, 0xf088, &a[..7]);
        let path = c_string(e, a[0]);
        log(e, 0xf089, path.len() as u32);
        ret(0x0bad_0001)
    });
    e.register(0x00fd_f200, |e, a| {
        log(e, 0xf200, a[0]);
        ret(2)
    });
    e.register(0x00fd_f07c, |e, a| {
        log(e, 0xf07c, a[0]);
        ret(1)
    });
    e.register(0x00fd_f224, |e, a| {
        log_all(e, 0xf224, &a[..2]);
        ret(1)
    });
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
            .max_cases(400)
    }
}

/// A setup from a function of the case, after the world.
fn with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        f(e, case)
    }
}

/// A stream's fields: pointer, count, base, flags, handle, buffer size.
fn set_stream(e: &mut Engine, at: u32, fields: [u32; 6]) {
    let [ptr, count, base, flags, handle, size] = fields;
    e.mem.set_u32(at, ptr);
    e.mem.set_u32(at + 4, count);
    e.mem.set_u32(at + 8, base);
    e.mem.set_u32(at + 0xc, flags);
    e.mem.set_u32(at + 0x10, handle);
    e.mem.set_u32(at + 0x14, 0x5a5a_5a5a);
    e.mem.set_u32(at + 0x18, size);
    e.mem.set_u32(at + 0x1c, 0x0123_4567);
}

// ---- _flsbuf ----

/// The case's switches: `_malloc_crt` fails, a short write, a failing seek, `__badioinfo`
/// appending.
const NO_MEMORY: u32 = 1;
const SHORT: u32 = 2;
const NO_SEEK: u32 = 4;
const BAD_APPENDS: u32 = 8;

/// Which stream a case writes to.
#[derive(Clone, Copy)]
enum Which {
    Own,
    Stdout,
    Stderr,
}

/// One `_flsbuf` case: the stream, its flags, its handle and that handle's `osfile`, the pointer's
/// offset from the base (a buffer is set up when the flags have one), and the switches.
struct Flush {
    which: Which,
    flags: u32,
    handle: u32,
    osfile: u8,
    pending: i32,
    switches: u32,
}

const fn flush(
    which: Which,
    flags: u32,
    handle: u32,
    osfile: u8,
    pending: i32,
    switches: u32,
) -> Flush {
    Flush {
        which,
        flags,
        handle,
        osfile,
        pending,
        switches,
    }
}

const FLUSHES: &[Flush] = &[
    // Not open for writing; a string stream.
    flush(Which::Own, 0x01, 3, 1, 0, 0),
    flush(Which::Own, 0x42, 3, 1, 0, 0),
    // Reading, not at the end; at the end (the buffer kept, the pointer back to its base).
    flush(Which::Own, 0x81, 3, 1, 0, 0),
    flush(Which::Own, 0x99, 3, 1, 5, 0),
    // No buffer: one is made; appending seeks (or fails to); no memory writes the byte alone.
    flush(Which::Own, 0x02, 3, 1, 0, 0),
    flush(Which::Own, 0x02, 3, 0x21, 0, 0),
    flush(Which::Own, 0x02, 3, 0x21, 0, NO_SEEK),
    flush(Which::Own, 0x02, 3, 1, 0, NO_MEMORY),
    flush(Which::Own, 0x02, 3, 1, 0, NO_MEMORY | SHORT),
    flush(Which::Own, 0x02, 0x40, 1, 0, NO_MEMORY),
    // stdout and stderr on a device write the byte alone; not on a device they get a buffer.
    flush(Which::Stdout, 0x02, 3, 0x41, 0, 0),
    flush(Which::Stdout, 0x02, 3, 1, 0, 0),
    flush(Which::Stderr, 0x02, 3, 0x41, 0, 0),
    flush(Which::Stderr, 0x02, 3, 0x41, 0, SHORT),
    flush(Which::Stderr, 0x02, 0x23, 0x21, 0, 0),
    // A buffer with bytes waiting: written whole or short; the caller's buffer too.
    flush(Which::Own, 0x0a, 3, 1, 0x10, 0),
    flush(Which::Own, 0x0a, 3, 1, 0x10, SHORT),
    flush(Which::Own, 0x102, 3, 0x21, 3, 0),
    flush(Which::Own, 0x8a, 0x23, 1, 1, 0),
    flush(Which::Own, 0x1a, 3, 1, 1, 0),
    // A pointer below its base; an unbuffered stream with its own byte.
    flush(Which::Own, 0x0a, 3, 1, -4, 0),
    flush(Which::Own, 0x06, 3, 1, 0, 0),
    // Nothing waiting on handles -1 and -2 (`__badioinfo`, appending or not), and on block 1.
    flush(Which::Own, 0x0a, u32::MAX, 1, 0, BAD_APPENDS),
    flush(Which::Own, 0x0a, 0xffff_fffe, 1, 0, 0),
    flush(Which::Own, 0x0a, 0xffff_fffe, 1, 0, BAD_APPENDS),
    flush(Which::Own, 0x0a, 0x23, 0x21, 0, 0),
    flush(Which::Own, 0x0a, 0x23, 0x21, 0, NO_SEEK),
    flush(Which::Own, 0x0a, 0x3f, 0x21, 0, 0),
];

/// The switches in [`CTRL`].
fn switches(e: &mut Engine, switches: u32) {
    e.mem.set_u32(MALLOC_FAILS, switches & NO_MEMORY);
    e.mem.set_u32(WRITE_SHORT, (switches & SHORT) >> 1);
    e.mem.set_u32(SEEK_FAILS, (switches & NO_SEEK) >> 2);
    if switches & BAD_APPENDS != 0 {
        e.mem.set_u8(BAD_IOINFO + 4, 0x20);
    }
}

#[test]
fn flsbuf() {
    let scenarios: &'static [u32] = Box::leak(
        (0..FLUSHES.len() as u32)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    Diff::new(entry!(0x00ed_2d64, stream::flsbuf(u32, Ptr) -> i32))
        .common()
        .translation_calls_plainly(&[ERRNO, INVALID_PARAMETER, DOSERRNO, DOSMAPERR, IOB_FUNC])
        .inputs(&[Input::Of(&[0x41, 0x1ff, 0xffff_ff80]), Input::Of(scenarios)])
        .setup(with(|e, case| {
            let s = &FLUSHES[case.word(1) as usize];
            let at = match s.which {
                Which::Own => STREAM,
                Which::Stdout => STDOUT,
                Which::Stderr => STDERR,
            };
            let (ptr, base) = if s.flags & 0x10c != 0 {
                for i in 0..0x20 {
                    e.mem.set_u8(BUFFER + i, 0x30 + i as u8);
                }
                (BUFFER.wrapping_add_signed(s.pending), BUFFER)
            } else {
                (0, 0)
            };
            set_stream(e, at, [ptr, 9, base, s.flags, s.handle, 0x200]);
            if s.handle < 0x40 {
                e.mem.set_u8(entry(s.handle) + 4, s.osfile);
            }
            switches(e, s.switches);
            vec![case.word(0), at]
        }))
        .run()
        .assert_same();
}

// ---- _stbuf, _ftbuf, _getbuf ----

/// One `_stbuf` case: the stream (0 for null), its handle and that handle's `osfile`, its flags,
/// whether its `_stdbuf` slot already holds a buffer, and the switches.
const STBUFS: &[(u32, u32, u8, u32, bool, u32)] = &[
    (STREAM, 3, 0x41, 0x02, false, 0),
    (STDOUT, 3, 0x01, 0x02, false, 0),
    (STDOUT, 3, 0x41, 0x08, false, 0),
    (STDOUT, 3, 0x41, 0x02, false, 0),
    (STDOUT, 3, 0x41, 0x02, false, NO_MEMORY),
    (STDOUT, 0x23, 0x41, 0x02, true, 0),
    (STDERR, 3, 0x41, 0x02, true, 0),
    (STDERR, 3, 0x41, 0x102, false, 0),
    (STDERR, 3, 0x41, 0x04, false, 0),
    (STDERR, 0x23, 0x41, 0x1000, false, 0),
    (STDERR, 3, 0x41, 0x02, false, NO_MEMORY),
    (STDOUT, 0xffff_fffe, 0x41, 0x02, false, 0),
    (STDOUT, 0x40, 0x41, 0x02, false, 0),
    (0, 3, 0x41, 0x02, false, 0),
];

#[test]
fn stbuf() {
    let scenarios: &'static [u32] = Box::leak(
        (0..STBUFS.len() as u32)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    Diff::new(entry!(0x00ed_7d48, stream::stbuf(Ptr) -> u32))
        .common()
        .translation_calls_plainly(&[ERRNO, INVALID_PARAMETER])
        .inputs(&[Input::Of(scenarios)])
        .setup(with(|e, case| {
            let (at, handle, osfile, flags, preset, switch) = STBUFS[case.word(0) as usize];
            if at != 0 {
                set_stream(e, at, [0x11, 0x22, 0x33, flags, handle, 0x44]);
            }
            if handle < 0x40 {
                e.mem.set_u8(entry(handle) + 4, osfile);
            }
            if preset {
                e.mem.set_u32(STDBUF, SHARED_BUFFER);
                e.mem.set_u32(STDBUF + 4, SHARED_BUFFER + 0x1000);
            }
            switches(e, switch);
            vec![at]
        }))
        .run()
        .assert_same();
}

/// `_flush` runs translated: a stream writing with its temporary buffer has its four pending
/// bytes written (all, or short) and its count cleared before the buffer goes.
#[test]
fn ftbuf() {
    Diff::new(entry!(0x00ed_7de4, stream::ftbuf(u32, Ptr)))
        .common()
        .inputs(&[
            Input::Of(&[1, 0, 0x100, 0x8000_0000]),
            Input::Of(&[0x1102, 0, 0x1000, 0x110a, 0x1182, 0xefff, u32::MAX]),
            Input::Of(&[0, SHORT]),
        ])
        .setup(with(|e, case| {
            set_stream(e, STREAM, [BUFFER + 4, 3, BUFFER, case.word(1), 3, 0x1000]);
            switches(e, case.word(2));
            vec![case.word(0), STREAM]
        }))
        .run()
        .assert_same();
}

#[test]
fn getbuf() {
    Diff::new(entry!(0x00ed_ecf7, stream::getbuf(Ptr)))
        .common()
        .inputs(&[
            Input::Of(&[0x02, 0, 0x81, 0x1f3, u32::MAX]),
            Input::Of(&[0, NO_MEMORY]),
        ])
        .setup(with(|e, case| {
            set_stream(e, STREAM, [0x11, 0x22, 0x33, case.word(0), 3, 0x44]);
            switches(e, case.word(1));
            vec![STREAM]
        }))
        .run()
        .assert_same();
}

// ---- _fileno, _freebuf ----

#[test]
fn fileno() {
    Diff::new(entry!(0x00ed_806c, stream::fileno(Ptr) -> u32))
        .common()
        .translation_calls_plainly(&[ERRNO, INVALID_PARAMETER])
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[3, u32::MAX, 0x8000_0000])])
        .setup(with(|e, case| {
            set_stream(e, STREAM, [0, 0, 0, 2, case.word(1), 0]);
            vec![STREAM * case.word(0)]
        }))
        .run()
        .assert_same();
}

#[test]
fn freebuf() {
    Diff::new(entry!(0x00ed_8207, stream::freebuf(Ptr)))
        .common()
        .inputs(&[Input::Of(&[
            0x09,
            0,
            0x08,
            0x01,
            0x02,
            0x0a,
            0x80,
            0x88,
            0x40c,
            0x48b,
            0x8008,
            0xffff_ff7c,
            u32::MAX,
        ])])
        .setup(with(|e, case| {
            set_stream(
                e,
                STREAM,
                [BUFFER + 7, 0x22, BUFFER, case.word(0), 3, 0x1000],
            );
            vec![STREAM]
        }))
        .run()
        .assert_same();
}

// ---- _openfile ----

/// The modes: every letter, alone, repeated and in conflict, the encodings, spaces where they may
/// be and where they may not, and what isn't a mode.
const MODES: &[&[u8]] = &[
    b"r",
    b"w",
    b"a",
    b"  r+",
    b"w+b",
    b"a+t",
    b"rb",
    b"wt",
    b"rbt",
    b"rtb x",
    b"r+b+",
    b"rc",
    b"wn",
    b"rcn",
    b"rnc ",
    b"rS",
    b"rR",
    b"rSR",
    b"rRS",
    b"rT",
    b"rTT",
    b"rD",
    b"rDD",
    b"rN",
    b"rNN",
    b"r b",
    b"rb ",
    b"rb x",
    b"r+bx",
    b"r\x80",
    b"x",
    b"",
    b"  ",
    b"R",
    b"r,ccs=UTF-8",
    b"w , ccs = utf-16le  ",
    b"a,ccs=UNICODE",
    b"a+,ccs=UNICODE",
    b"r,ccs=UTF-7",
    b"r,cc",
    b"r,ccs UTF-8",
    b"r,ccs=UTF-8x",
    b"rb,ccs=unicode",
    b"rbb,ccs=UTF-8",
    b"rz",
];

#[test]
fn openfile() {
    let modes: &'static [u32] = Box::leak(
        (0..MODES.len() as u32)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    Diff::new(entry!(
        0x00ed_8238,
        stream::openfile(Ptr, Ptr, u32, Ptr) -> Ptr
    ))
    .common()
    .translation_calls_plainly(&[ERRNO, INVALID_PARAMETER, DOSERRNO, DOSMAPERR])
    .max_cases(600)
    .inputs(&[
        Input::Of(modes),
        Input::Of(&[0x40, 0x50, 0x10]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 0x4000]),
    ])
    .setup(with(|e, case| {
        let mode = TEXT + 0x100;
        let text = MODES[case.word(0) as usize];
        e.mem.write(mode, text);
        e.mem.set_u8(mode + text.len() as u32, 0);
        e.mem.write(TEXT, b"Data\\file.txt\0");
        e.mem.set_u32(COMMODE, case.word(3));
        set_stream(e, STREAM, [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
        vec![TEXT * case.word(2), mode, case.word(1), STREAM]
    }))
    .run()
    .assert_same();
}

// ---- _getstream ----

/// A `__piob` slot: empty, a free stream, a free stream with every other flag, one in use, one
/// locked, a free stream that is in use once its lock is entered.
#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Empty,
    Free,
    FreeFlags,
    InUse,
    Locked,
    Busy,
}

/// One `_getstream` case: `_nstream`, the slots (the rest empty), the switches, and a lock whose
/// section is missing (0 for none).
struct Search {
    count: u32,
    slots: &'static [Slot],
    switches: u32,
    missing_lock: u32,
}

const fn search(count: u32, slots: &'static [Slot], switches: u32, missing_lock: u32) -> Search {
    Search {
        count,
        slots,
        switches,
        missing_lock,
    }
}

use Slot::{Busy, Empty, Free, FreeFlags, InUse, Locked};

/// Twenty streams in use.
const TWENTY: [Slot; 20] = [InUse; 20];
const TWENTY_FREE: &[Slot] = &{
    let mut s = [InUse; 22];
    s[20] = Free;
    s[21] = Empty;
    s
};
const TWENTY_BUSY: &[Slot] = &{
    let mut s = [InUse; 22];
    s[20] = Busy;
    s[21] = FreeFlags;
    s
};
const NINETEEN_FREE: &[Slot] = &{
    let mut s = [InUse; 20];
    s[19] = Free;
    s
};

/// The 0x20-bit switch: `__crtInitCritSecAndSpinCount` fails.
const NO_SECTION: u32 = 0x20;

const SEARCHES: &[Search] = &[
    search(0, &[Free], 0, 0),
    search(0x8000_0000, &[Free], 0, 0),
    search(3, &[InUse, Locked, Empty], 0, 0),
    search(3, &[InUse, Locked, Empty], NO_MEMORY, 0),
    search(3, &[InUse, Locked, Empty], NO_SECTION, 0),
    search(3, &[InUse, Free, Empty], 0, 0),
    search(3, &[InUse, FreeFlags, Empty], 0, 0),
    search(5, &[InUse, InUse, InUse, Free, Empty], 0, 0),
    search(5, &[InUse, InUse, InUse, Free, Empty], NO_SECTION, 0x13),
    search(5, &[InUse, InUse, InUse, FreeFlags, Empty], 0, 0x13),
    search(4, &[InUse, Busy, Free, Empty], 0, 0),
    search(4, &[Locked, Busy, InUse, Empty], 0, 0),
    search(2, &[InUse, InUse], 0, 0),
    search(20, &TWENTY, 0, 0),
    search(22, TWENTY_FREE, 0, 0),
    search(22, TWENTY_BUSY, 0, 0),
    search(20, NINETEEN_FREE, 0, 0x23),
    search(20, NINETEEN_FREE, NO_SECTION, 0x23),
];

#[test]
fn getstream() {
    let scenarios: &'static [u32] = Box::leak(
        (0..SEARCHES.len() as u32)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    Diff::new(entry!(0x00ed_8501, stream::getstream() -> Ptr))
        .common()
        .translation_calls_plainly(&[ERRNO, LOCK_FILE2, UNLOCK_FILE2])
        .inputs(&[Input::Of(scenarios)])
        .setup(with(|e, case| {
            let s = &SEARCHES[case.word(0) as usize];
            e.mem.set_u32(NSTREAM, s.count);
            for (i, slot) in s.slots.iter().enumerate() {
                let i = i as u32;
                let at = STREAMS + 0x40 * i;
                let flags = match slot {
                    Empty => continue,
                    Free | Busy => 0,
                    FreeFlags => 0x7f7c,
                    InUse => [1, 2, 0x80, 0x83][i as usize % 4],
                    Locked => 0x8000,
                };
                set_stream(e, at, [0x11, 0x22, 0x33, flags, 3 + i, 0x44]);
                e.mem.set_u32(PIOB_ARRAY + 4 * i, at);
                if *slot == Busy {
                    let lock = if i < 20 { section(0x10 + i) } else { at + 0x20 };
                    e.mem.set_u32(BUSY_SECTION, lock);
                    e.mem.set_u32(BUSY_STREAM, at);
                }
            }
            if s.missing_lock != 0 {
                e.mem.set_u32(LOCK_TABLE + 8 * s.missing_lock, 0);
            }
            switches(e, s.switches & 0xf);
            e.mem.set_u32(INIT_FAILS, s.switches & NO_SECTION);
            vec![]
        }))
        .run()
        .assert_same();
}
