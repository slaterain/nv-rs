//! `_write_nolock`, `_mbtowc` and `__putwch_nolock` (`engine_typed::crt::write`), each against its
//! translation.
//!
//! On the parent's world, with a handle table: `__pioinfo` pointing at one block of 32 entries,
//! handle [`HANDLE`]'s `osfile` and text mode from the case. `_isatty`, `_lseeki64_nolock`,
//! `_getptd`, `_dosmaperr` and the error words run translated on both sides ([`Writes`]). Standing
//! in, each logging its words and answering what the control page [`CTRL`] says: `WriteFile` (all,
//! one byte short, or failing from a given call on), `GetLastError`, `SetFilePointer`, the console
//! calls (`GetConsoleMode`, `GetConsoleCP`, `GetConsoleOutputCP`, `WriteConsoleW`,
//! `WriteConsoleA`), `WideCharToMultiByte`, `__initconout`, `_isleadbyte` (0x81 to 0x9F) and
//! `_mbtowc_l` (a lead byte joins the next, 0xFF fails).

use super::*;
use engine_typed::crt::write;

/// The control page: `WriteFile`'s behaviour (0 all, 1 one byte short but never none, 2 failing
/// from the call in +4 on), `GetLastError`'s answer, whether the handle is a console, the calls of
/// `WideCharToMultiByte` that fail (bit n: call n), what `__initconout` opens, whether
/// `WriteConsoleW` and `WriteConsoleA` fail, and the call counters.
const CTRL: u32 = HANDLER + 0x100;
const WRITE_MODE: u32 = CTRL;
const WRITE_FAILS_AT: u32 = CTRL + 4;
const LAST_ERROR: u32 = CTRL + 8;
const CONSOLE: u32 = CTRL + 0xc;
const TO_MULTI_FAILS: u32 = CTRL + 0x10;
const CONSOLE_OPENS: u32 = CTRL + 0x14;
const CONSOLE_FAILS: u32 = CTRL + 0x18;
const WRITE_CALLS: u32 = CTRL + 0x20;
const TO_MULTI_CALLS: u32 = CTRL + 0x24;

/// The handle block, the handle the tests write to, and its entry.
const IOBLOCK: u32 = 0x0509_0000;
const HANDLE: u32 = 3;
const ENTRY: u32 = IOBLOCK + 0x40 * HANDLE;
/// The thread's locale information (its `LC_CTYPE` handle at +0x14).
const LOCALE_INFO: u32 = OUT + 0xd00;
/// `__putwch_nolock`'s globals.
const CONSOLE_WIDE: u32 = 0x011c_2f6c;
const CONSOLE_OUT: u32 = 0x011c_2f74;

/// The buffers: text with LFs, lead bytes, a failing byte and a Ctrl-Z, a Ctrl-Z first, UTF-16
/// text, and [`BIG`] filled past one buffer of the text loops.
const TEXT: u32 = OUT + 0x400;
const CTRL_Z: u32 = OUT + 0x480;
const WIDE_TEXT: u32 = OUT + 0x500;
const BIG_COUNT: u32 = 0x2900;

/// The stand-in's call number (its counter at `slot`, then counted).
fn next(e: &Engine, slot: u32) -> u32 {
    let n = e.mem.u32(slot);
    e.mem.set_u32(slot, n + 1);
    n
}

/// A small sum of `count` bytes from `at`, for the log.
fn sum(e: &Engine, at: u32, count: u32) -> u32 {
    (0..count.min(0x3000)).fold(0u32, |s, i| s.rotate_left(3) ^ u32::from(e.mem.u8(at + i)))
}

/// `WriteFile(handle, from, count, written, NULL)`.
fn write_file(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf0dc, a[0]);
    log(e, 0xf0dc, a[2]);
    log(e, 0xf0dd, sum(e, a[1], a[2]));
    let call = next(e, WRITE_CALLS);
    let mode = e.mem.u32(WRITE_MODE);
    if mode == 2 && call >= e.mem.u32(WRITE_FAILS_AT) {
        return ret(0);
    }
    let written = if mode == 1 && a[2] > 1 {
        a[2] - 1
    } else {
        a[2]
    };
    e.mem.set_u32(a[3], written);
    ret(1)
}

/// `WideCharToMultiByte(code page, 0, wide, count, out, size, 0, 0)`: each unit a byte (two above
/// 0xFF), as far as the output goes.
fn wide_char_to_multi_byte(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf170, a[0]);
    log(e, 0xf170, a[3]);
    let call = next(e, TO_MULTI_CALLS);
    if e.mem.u32(TO_MULTI_FAILS) >> call.min(31) & 1 != 0 {
        return ret(0);
    }
    let mut n = 0;
    for i in 0..a[3] {
        let c = e.mem.u16(a[2] + 2 * i);
        let bytes: &[u8] = if c > 0xff {
            &[(c >> 8) as u8, c as u8]
        } else {
            &[c as u8]
        };
        for b in bytes {
            if n < a[5] {
                e.mem.set_u8(a[4] + n, b ^ a[0] as u8);
                n += 1;
            }
        }
    }
    ret(n)
}

/// The pages, the handle table and the stand-ins. The log is widened to 1 MB: the ANSI console
/// path over [`BIG`] logs about 78,000 entries (seven a byte, three more a line), past the parent's
/// 0x2000 bytes.
fn write_world(e: &mut Engine) {
    world(e);
    e.map(LOG, 0x10_0000);
    e.map(IOBLOCK, 0x1000);
    e.map(BIG, 0x4000);
    e.mem.set_u32(0x0127_0960, IOBLOCK);
    e.mem.set_u32(0x0127_094c, 32);
    for h in 0..32 {
        e.mem.set_u32(IOBLOCK + 0x40 * h, 0x1000 + 4 * h);
        e.mem.set_u8(IOBLOCK + 0x40 * h + 4, 1);
    }
    e.mem.set_u32(PTD + 0x6c, LOCALE_INFO);
    e.mem
        .write(TEXT, b"line one\nlead \x81\x40 two\n\x82\n\xffz\x1a\n");
    e.mem.write(CTRL_Z, b"\x1a\x1a\n");
    for (i, unit) in (0u32..).zip([0x41u16, 0x0a, 0x3b1, 0x20ac, 0x0a, 0x42, 0x0a, 0x43]) {
        e.mem.set_u16(WIDE_TEXT + 2 * i, unit);
    }
    for i in 0..BIG_COUNT {
        let b = if i % 7 == 6 {
            b'\n'
        } else {
            b'a' + (i % 23) as u8
        };
        e.mem.set_u8(BIG + i, b);
    }
    e.mem.set_u32(CONSOLE_WIDE, 2);
    e.mem.set_u32(CONSOLE_OUT, 0xffff_fffe);
    e.mem.set_u32(CONSOLE_OPENS, 0x77);
    e.register(0x00fd_f0dc, write_file);
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00fd_f240, |e, a| {
        log(e, 0xf240, a[0]);
        log(e, 0xf240, a[3]);
        ret(0x100)
    });
    e.register(0x00fd_f23c, |e, a| {
        log(e, 0xf23c, a[0]);
        e.mem.set_u32(a[1], 3);
        ret(e.mem.u32(CONSOLE))
    });
    e.register(0x00fd_f204, |_, _| ret(437));
    e.register(0x00fd_f21c, |_, _| ret(850));
    e.register(0x00fd_f170, wide_char_to_multi_byte);
    e.register(0x00ed_41d4, |e, a| {
        log(e, 0x41d4, a[0]);
        ret(u32::from((0x81..=0x9f).contains(&(a[0] & 0xff))))
    });
    e.register(0x00ee_3928, |e, a| {
        log(e, 0x3928, a[2]);
        let first = e.mem.u8(a[1]);
        if first == 0xff {
            return ret(u32::MAX);
        }
        let (wide, size) = if a[2] >= 2 && (0x81..=0x9f).contains(&first) {
            (u16::from(first) << 8 | u16::from(e.mem.u8(a[1] + 1)), 2)
        } else {
            (u16::from(first), 1)
        };
        if a[0] != 0 {
            e.mem.set_u16(a[0], wide);
        }
        ret(size)
    });
    e.register(0x00ee_626f, |e, _| {
        log(e, 0x626f, 0);
        e.mem.set_u32(CONSOLE_OUT, e.mem.u32(CONSOLE_OPENS));
        ret(0)
    });
    e.register(0x00fd_f218, |e, a| {
        log(e, 0xf218, a[0]);
        log(e, 0xf218, e.mem.u32(a[1]));
        ret(if e.mem.u32(CONSOLE_FAILS) & 1 != 0 {
            0
        } else {
            0x0003_0001
        })
    });
    e.register(0x00fd_f220, |e, a| {
        log(e, 0xf220, a[0]);
        log(e, 0xf220, a[2]);
        log(e, 0xf221, sum(e, a[1], a[2]));
        ret(if e.mem.u32(CONSOLE_FAILS) & 2 != 0 {
            0
        } else {
            0x0005_0001
        })
    });
}

/// The C runtime's family by address: the setups stand in `_isleadbyte` and `_mbtowc_l`, its
/// members. The console path makes a few calls a character, so a buffer past the text loops' takes
/// tens of thousands.
trait Writes {
    fn writes(self) -> Diff;
}

impl Writes for Diff {
    fn writes(self) -> Diff {
        self.by_address().max_calls(80_000).max_cases(600)
    }
}

/// The buffers and counts the cases write: text (in pieces, with a lead byte last), a Ctrl-Z first,
/// UTF-16 text (an odd count is refused on the Unicode modes), none, and past a buffer.
const BUFFERS: &[(u32, u32)] = &[
    (TEXT, 0x1c),
    (TEXT, 0x0f),
    (TEXT, 0x18),
    (CTRL_Z, 3),
    (WIDE_TEXT, 0x10),
    (WIDE_TEXT, 7),
    (TEXT, 0),
    (0, 4),
    (BIG, BIG_COUNT),
];

/// `osfile`: open, text, a text device, appending, a device, everything.
const OSFILE: &[u32] = &[0x81, 0x01, 0xc1, 0x21, 0x41, 0xe1];
/// The text-mode byte (+0x24): ANSI, UTF-16, UTF-8, with the high bit set or not.
const MODES: &[u32] = &[0x00, 0x02, 0x01, 0x82, 0x80];

/// `_write_nolock` over the handle's kinds and modes, the console path (with the locale's `LC_CTYPE`
/// handle or not) and the file paths, `WriteFile` writing all, short or failing, and the errors it
/// leaves.
#[test]
fn write_nolock() {
    Diff::new(entry!(
        0x00ed_c010,
        write::write_nolock(u32, Ptr, u32) -> i32
    ))
    .writes()
    .max_cases(900)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(OSFILE),
        Input::Of(MODES),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 5, 0x20]),
        Input::Of(&[1, 0]),
        Input::Of(&[0x409, 0]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        write_world(e);
        let (buffer, count) = BUFFERS[case.word(0) as usize];
        e.mem.set_u8(ENTRY + 4, case.word(1) as u8);
        e.mem.set_u8(ENTRY + 0x24, case.word(2) as u8);
        e.mem.set_u32(WRITE_MODE, case.word(3));
        e.mem.set_u32(WRITE_FAILS_AT, case.word(4));
        e.mem.set_u32(LAST_ERROR, case.word(5));
        e.mem.set_u32(CONSOLE, case.word(6));
        e.mem.set_u32(LOCALE_INFO + 0x14, case.word(7));
        e.mem.set_u32(TO_MULTI_FAILS, case.word(8));
        vec![HANDLE, buffer, count]
    })
    .run()
    .assert_same();
}

/// The console path's kept lead byte: a write that ends in a lead byte keeps it in the entry, and
/// the next write's first byte joins it.
#[test]
fn write_nolock_kept_lead_byte() {
    Diff::new(entry!(
        0x00ed_c010,
        write::write_nolock(u32, Ptr, u32) -> i32
    ))
    .writes()
    .inputs(&[
        Input::Of(&[0x40, 0x0a, 0xff]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        write_world(e);
        e.mem.set_u8(ENTRY + 4, 0xc1);
        e.mem.set_u8(ENTRY + 0x34, 0x81);
        e.mem.set_u32(ENTRY + 0x38, case.word(1));
        e.mem.set_u32(CONSOLE, 1);
        e.mem.set_u32(LOCALE_INFO + 0x14, 0x409);
        e.mem.set_u32(WRITE_MODE, case.word(2));
        e.mem.set_u8(OUT + 0x600, case.word(0) as u8);
        e.mem.set_u8(OUT + 0x601, b'k');
        vec![HANDLE, OUT + 0x600, 2]
    })
    .run()
    .assert_same();
}

/// `_mbtowc`: `_mbtowc_l` in the current locale.
#[test]
fn write_mbtowc() {
    Diff::new(entry!(0x00ee_3a3f, write::mbtowc(u32, u32, u32) -> i32))
        .writes()
        .inputs(&[
            Input::Of(&[OUT + 0x700, 0]),
            Input::Of(&[TEXT, TEXT + 0x0e, TEXT + 0x16]),
            Input::Of(&[1, 2, 0]),
        ])
        .setup(|e, case| {
            write_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// `__putwch_nolock`: `WriteConsoleW` untried, known to work or not supported; the console output
/// not opened yet (opening or failing), open or failed; each console call working or failing, with
/// the error that marks `WriteConsoleW` unsupported or another.
#[test]
fn write_putwch_nolock() {
    Diff::new(entry!(0x00ee_46af, write::putwch_nolock(u32) -> u32))
        .writes()
        .inputs(&[
            Input::Of(&[0x1234_00e9, 0x0a, 0x20ac]),
            Input::Of(&[2, 1, 0]),
            Input::Of(&[0xffff_fffe, 0x99, 0xffff_ffff]),
            Input::Of(&[0x77, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x78, 5]),
        ])
        .setup(|e, case| {
            write_world(e);
            e.mem.set_u32(CONSOLE_WIDE, case.word(1));
            e.mem.set_u32(CONSOLE_OUT, case.word(2));
            e.mem.set_u32(CONSOLE_OPENS, case.word(3));
            e.mem.set_u32(CONSOLE_FAILS, case.word(4));
            e.mem.set_u32(LAST_ERROR, case.word(5));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}
