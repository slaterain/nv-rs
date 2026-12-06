//! The error texts, `_commit`, `___get_sigabrt`, `__statfp`, `__clrfp`, `00ecdf2d` and the
//! `__finally` blocks of `engine_typed::crt::misc2` (`00ecdb1a` to `00ee3056`), each against its
//! translation.
//!
//! What stands in, besides the glue's world: `__calloc_crt` (answering [`ANSWERS`]`+4`), and for
//! `_commit` `___lock_fhandle` (closing the handle when the case says), `__get_osfhandle`,
//! `FlushFileBuffers` and `GetLastError`; `00ecde0e` answers a double made of its words. The error
//! table is the test's own: a short text, a null entry (`strcpy_s` refuses it), a text longer than
//! `strerror`'s buffer, and the "unknown" entry, with a word before the table for a negative
//! count.

use super::*;
use engine_typed::crt::misc2;

/// `_sys_nerr` and `_sys_errlist`.
const SYS_NERR: u32 = 0x011c_2a78;
const SYS_ERRLIST: u32 = 0x011c_29c8;
/// A text longer than `strerror`'s 0x86-byte buffer.
const LONG_TEXT: u32 = OUT + 0x800;
/// The thread's `strerror` buffer when it has one, and the one `__calloc_crt` hands out.
const HELD_BUFFER: u32 = OUT + 0x100;
const NEW_BUFFER: u32 = OUT + 0x200;
/// `_nhandle` and `__pioinfo`.
const NHANDLE: u32 = 0x0127_094c;
const PIOINFO: u32 = 0x0127_0960;

/// The error table: four entries, `_sys_nerr` the case's, and a pointer in the word before it.
fn error_table(e: &mut Engine, count: u32) {
    e.mem.write(LONG_TEXT, &[b'x'; 0x90]);
    e.mem.set_u8(LONG_TEXT + 0x90, 0);
    e.mem.set_u32(SYS_NERR, count);
    e.mem.set_u32(SYS_ERRLIST - 8, PAGE + 0x50);
    e.mem.set_u32(SYS_ERRLIST - 4, PAGE + 0x70);
    for (i, text) in [PAGE + 0x10, 0, LONG_TEXT, PAGE + 0x100, PAGE + 0x30]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(SYS_ERRLIST + 4 * i as u32, text);
    }
}

/// Numbers in and out of the table, at both ends of the signed range, against counts of 4, 0,
/// a negative one, and `0x80000000` (whose index times four wraps to the table's start).
#[test]
fn get_sys_err_msg() {
    Diff::new(entry!(0x00ec_db1a, misc2::get_sys_err_msg(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 0x7fff_ffff, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[4, 0, 0xffff_fffe, 0x8000_0000]),
        ])
        .setup(|e, case| {
            glue_world(e);
            error_table(e, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Each entry (copied, refused as null, refused as too long) with no thread data, a buffer the
/// thread holds, one `__calloc_crt` makes, and one it can't.
#[test]
fn strerror() {
    Diff::new(entry!(0x00ec_db42, misc2::strerror(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 9]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            glue_world(e);
            error_table(e, 4);
            let mode = case.word(1);
            e.mem.set_u32(ANSWERS, if mode == 0 { 0 } else { PTD });
            e.mem
                .set_u32(ANSWERS + 4, if mode == 3 { 0 } else { NEW_BUFFER });
            e.mem
                .set_u32(PTD + 0x24, if mode == 1 { HELD_BUFFER } else { 0 });
            e.register(0x00ed_1165, |e, _| {
                log(e, 0x1165, 0);
                answer(e, 0)
            });
            e.register(0x00ed_0d24, |e, a| {
                log(e, 0x0d24, a[0]);
                log(e, 0x0d24, a[1]);
                answer(e, 1)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The words `00ecde0e` is handed, through the double it answers.
#[test]
fn fn_00ecdf2d() {
    Diff::new(entry!(0x00ec_df2d, misc2::fn_00ecdf2d(u32, u32) -> f64))
        .common()
        .inputs(&[
            Input::Of(&[0, PAGE + 0x10, 0xffff_ffff]),
            Input::Of(&[0, 7, 0x8000_0000]),
        ])
        .setup(|e, case| {
            glue_world(e);
            e.register(0x00ec_de0e, |e, a| {
                for w in a.iter().take(3) {
                    log(e, 0xde0e, *w);
                }
                Ret {
                    st0: f64::from(a[0]) - f64::from(a[1]) / 2.0,
                    ..Ret::default()
                }
            });
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn statfp() {
    Diff::new(entry!(0x00ed_5a9a, misc2::statfp() -> u32))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn clrfp() {
    Diff::new(entry!(0x00ed_5aaa, misc2::clrfp() -> u32))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The encoded `SIGABRT` handler, decoded through the family's `__decode_pointer`.
#[test]
fn get_sigabrt() {
    Diff::new(entry!(0x00ed_dfc1, misc2::get_sigabrt() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
        .setup(|e, case| {
            glue_world(e);
            e.mem.set_u32(0x0127_0718, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// The handle blocks: 0x40 handles in two blocks, all open but 0x21; handle 1's `osfile` byte has
/// its sign bit set too.
fn handles(e: &mut Engine) {
    e.mem.set_u32(NHANDLE, 0x40);
    e.mem.set_u32(PIOINFO, BLOCKS);
    e.mem.set_u32(PIOINFO + 4, BLOCKS + 0x800);
    for block in [BLOCKS, BLOCKS + 0x800] {
        for entry in 0..0x20 {
            e.mem.set_u8(block + 0x40 * entry + 4, 0x01);
        }
    }
    e.mem.set_u8(BLOCKS + 0x40 + 4, 0x81);
    e.mem.set_u8(BLOCKS + 0x800 + 0x40 + 4, 0x80);
}

/// Handles -2, negative, past `_nhandle`, closed, open in either block; for an open one the lock
/// closing it, `FlushFileBuffers` failing with an error or with none, or succeeding.
#[test]
fn commit() {
    Diff::new(entry!(0x00ed_f1c1, misc2::commit(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                0xffff_fffe,
                0xffff_ffff,
                0x8000_0000,
                0,
                1,
                0x1f,
                0x20,
                0x21,
                0x3f,
                0x40,
                0x41,
            ]),
            Input::Of(&[0, 1, 2, 6]),
        ])
        .setup(|e, case| {
            glue_world(e);
            handles(e);
            e.mem.set_u32(ANSWERS, case.word(1));
            e.register(0x00ee_2ebc, |e, a| {
                log(e, 0x2ebc, a[0]);
                if e.mem.u32(ANSWERS) & 1 != 0 {
                    let block = e.mem.u32(PIOINFO + 4 * (a[0] >> 5));
                    let osfile = block + 0x40 * (a[0] & 0x1f) + 4;
                    let byte = e.mem.u8(osfile) & 0xfe;
                    e.mem.set_u8(osfile, byte);
                }
                ret(0)
            });
            e.register(0x00ee_2e45, |e, a| {
                log(e, 0x2e45, a[0]);
                ret(a[0] ^ 0x700)
            });
            e.register(0x00fd_f138, |e, a| {
                log(e, 0xf138, a[0]);
                ret(u32::from(e.mem.u32(ANSWERS) & 2 == 0))
            });
            e.register(0x00fd_f094, |e, _| {
                log(e, 0xf094, 0);
                ret(if e.mem.u32(ANSWERS) & 4 != 0 { 0 } else { 6 })
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a handle back: `__unlock_fhandle` of the handle.
#[test]
fn read_finally() {
    Diff::new(entry!(0x00ed_cfff, misc2::read_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn lseek_finally() {
    Diff::new(entry!(0x00ed_d150, misc2::lseek_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn commit_finally() {
    Diff::new(entry!(0x00ed_f298, misc2::commit_finally(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// `_raise`'s `__finally` block: no unlock, then an unlock for any set word.
#[test]
fn raise_finally() {
    Diff::new(entry!(0x00ed_e142, misc2::raise_finally(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x100, 0xffff_ffff])])
        .setup(|e, case| {
            glue_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn sys_nerr() {
    Diff::new(entry!(0x00ed_f2a2, misc2::sys_nerr() -> u32))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn sys_errlist() {
    Diff::new(entry!(0x00ed_f2a8, misc2::sys_errlist() -> u32))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The `__finally` blocks that give a lock back: `_unlock` of their lock.
#[test]
fn unlock_block_00ed049c() {
    Diff::new(entry!(0x00ed_049c, misc2::unlock_block_00ed049c()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ed04a8() {
    Diff::new(entry!(0x00ed_04a8, misc2::unlock_block_00ed04a8()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00edf496() {
    Diff::new(entry!(0x00ed_f496, misc2::unlock_block_00edf496()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ee2782() {
    Diff::new(entry!(0x00ee_2782, misc2::unlock_block_00ee2782()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ee2c31() {
    Diff::new(entry!(0x00ee_2c31, misc2::unlock_block_00ee2c31()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ee2c72() {
    Diff::new(entry!(0x00ee_2c72, misc2::unlock_block_00ee2c72()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ee2f53() {
    Diff::new(entry!(0x00ee_2f53, misc2::unlock_block_00ee2f53()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unlock_block_00ee3056() {
    Diff::new(entry!(0x00ee_3056, misc2::unlock_block_00ee3056()))
        .common()
        .setup(|e, _| {
            glue_world(e);
            vec![]
        })
        .run()
        .assert_same();
}
