//! `strtoul`, the error mode, the signals and `abort`, `__raise_exc_ex`, the working directory and
//! full paths, and `__strupr_s_l` (`engine_typed::crt::misc3`), each against its translation.
//!
//! On the parent's world: the control page [`CTRL`] says what the stand-ins answer. Standing in,
//! each logging its words: `GetDriveTypeA`, `GetCurrentDirectoryA` (under the family's `_getdrive`),
//! `GetFullPathNameA` (the current directory `C:\Games\` before the path), `GetLastError`, `_calloc`,
//! `malloc`, `free` and the critical sections `_lock` enters and leaves. The thin wrappers
//! (`strtoul`, `__getcwd`, `__strupr_s_l`, `abort`, `raise`) are compared with their callees
//! standing in, and `_strupr_s_l_stat` with `___crtLCMapStringA` (upper case) standing in, so the
//! family goes by address there ([`super::Common::by_address`]).

use super::*;
use engine_typed::crt::misc3;

/// The control page: `GetDriveTypeA`'s answer, the current drive, the calls of `GetFullPathNameA` that
/// fail (bit n: call n), whether `_calloc` and `malloc` fail, `GetLastError`'s answer, the calls of
/// `___crtLCMapStringA` that answer 0, and the stand-ins' call counters.
const CTRL: u32 = HANDLER + 0x100;
const DRIVE_TYPE: u32 = CTRL;
const DRIVE: u32 = CTRL + 4;
const PATH_FAILS: u32 = CTRL + 8;
const HEAP_FAILS: u32 = CTRL + 0xc;
const LAST_ERROR: u32 = CTRL + 0x10;
const MAP_FAILS: u32 = CTRL + 0x14;
const PATH_CALLS: u32 = CTRL + 0x20;
const MAP_CALLS: u32 = CTRL + 0x24;
/// What a stand-in answers or the case's thread block is (`__getptd_noexit` in the wrappers).
const ANSWER: u32 = CTRL + 0x28;

/// The current directory `GetFullPathNameA` puts before a path.
const DIRECTORY: &[u8] = b"C:\\Games\\";

/// Texts: a path, an empty text, a short text to upper-case and a long one past a stack block.
const PATH: u32 = OUT + 0x100;
const EMPTY: u32 = OUT + 0x120;
const SHORT: u32 = OUT + 0x140;
const LONG: u32 = OUT + 0x400;
/// Outputs, a `_LocaleUpdate` object and its locale information.
const TARGET: u32 = OUT + 0x180;
const SLOT: u32 = OUT + 0x1f0;
const UPDATE: u32 = OUT + 0xc00;
const INFO: u32 = OUT + 0xd00;

/// The functions the signal tests' handlers are, each logging its words.
const SIGNAL_HANDLER: u32 = 0x0400_0100;

/// The stand-in's call number (its counter at `slot`, then counted).
fn next(e: &Engine, slot: u32) -> u32 {
    let n = e.mem.u32(slot);
    e.mem.set_u32(slot, n + 1);
    n
}

/// `GetFullPathNameA(path, size, buffer, file part)`: [`DIRECTORY`] and the path; a buffer too
/// small (or none) answers the size needed with its zero, else the length written.
fn full_path_name(e: &mut Engine, a: &[u32]) -> Ret {
    let (path, size, buffer) = (a[0], a[1], a[2]);
    log(e, 0xf194, size);
    log(e, 0xf194, e.mem.u32(path));
    let call = next(e, PATH_CALLS);
    if e.mem.u32(PATH_FAILS) >> call & 1 != 0 {
        return ret(0);
    }
    let mut text = DIRECTORY.to_vec();
    text.extend(e.mem.cstr(path));
    let length = text.len() as u32;
    if buffer == 0 || size <= length {
        return ret(length + 1);
    }
    text.push(0);
    e.mem.write(buffer, &text);
    e.mem.set_u32(a[3], buffer + 3);
    ret(length)
}

/// The pages, the texts, lock 7's and lock 0's sections, and the stand-ins.
fn misc_world(e: &mut Engine) {
    world(e);
    e.mem.write(PATH, b"Save\\a.fos\0");
    e.mem.set_u8(EMPTY, 0);
    e.mem.write(SHORT, b"vault\xe9 Boy 101\0");
    for i in 0..0x500u32 {
        e.mem.set_u8(LONG + i, b'a' + (i % 26) as u8);
    }
    e.mem.set_u8(LONG + 0x500, 0);
    e.mem.set_u32(UPDATE, INFO);
    e.mem.set_u32(INFO + 4, 1252);
    e.mem.set_u32(0x011c_28a8 + 7 * 8, HANDLER + 0x800);
    e.mem.set_u32(0x011c_28a8, HANDLER + 0x820);
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(0x00fd_f094, |e, _| ret(e.mem.u32(LAST_ERROR)));
    e.register(0x00fd_f0e8, |e, a| {
        log(e, 0xf0e8, e.mem.u32(a[0]));
        ret(e.mem.u32(DRIVE_TYPE))
    });
    // `GetCurrentDirectoryA(size, buffer)`: the root of drive [`DRIVE`], or a share for none.
    e.register(0x00fd_f0c0, |e, a| {
        log(e, 0xf0c0, a[0]);
        let drive = e.mem.u32(DRIVE);
        let mut text = if drive == 0 {
            b"\\\\srv\\".to_vec()
        } else {
            vec![b'@' + drive as u8, b':', b'\\']
        };
        let length = text.len() as u32;
        if a[0] > length {
            text.push(0);
            e.mem.write(a[1], &text);
        }
        ret(length)
    });
    e.register(0x00fd_f194, full_path_name);
    e.register(0x00ed_dd7d, |e, a| {
        log(e, 0xdd7d, a[0]);
        log(e, 0xdd7d, a[1]);
        if e.mem.u32(HEAP_FAILS) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0] * a[1]))
    });
    e.register(0x00ec_d1c7, |e, a| {
        log(e, 0xd1c7, a[0]);
        if e.mem.u32(HEAP_FAILS) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[0]))
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
}

/// `___crtLCMapStringA(update, lcid, flags, text, length, target, size, code page, fail)`, a member
/// of the family: upper case, the calls [`MAP_FAILS`] names answering 0.
fn map_stand_in(e: &mut Engine) {
    e.register(0x00ed_0883, |e, a| {
        for w in a {
            log(e, 0x0883, *w);
        }
        let call = next(e, MAP_CALLS);
        if e.mem.u32(MAP_FAILS) >> call & 1 != 0 {
            return ret(0);
        }
        let mut text = e.mem.cstr(a[3]).to_ascii_uppercase();
        text.push(0);
        if a[5] != 0 {
            let n = (text.len() as u32).min(a[6]) as usize;
            e.mem.write(a[5], &text[..n]);
        }
        ret(text.len() as u32)
    });
}

/// A stand-in that logs its words under `tag` and answers [`ANSWER`].
fn logs_words(e: &mut Engine, tag: u32, a: &[u32]) -> Ret {
    for w in a {
        log(e, tag, *w);
    }
    ret(e.mem.u32(ANSWER))
}

/// The C runtime's family named: the setups stand in for no member.
trait Misc {
    fn misc(self) -> Diff;
}

impl Misc for Diff {
    fn misc(self) -> Diff {
        self.family(&crt::CRT).max_calls(MAX_CALLS).max_cases(320)
    }
}

/// `strtoul`: `strtoxl` (standing in) in the initial locale or the thread's, as unsigned.
#[test]
fn misc3_strtoul() {
    Diff::new(entry!(0x00ec_8d33, misc3::strtoul(u32, u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Word,
            Input::Of(&[0, OUT + 0x10]),
            Input::Of(&[0, 10, 16, 37]),
        ])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(0x0126_fdf4, case.word(0));
            e.mem.set_u32(ANSWER, 0x1234_5678);
            e.register(0x00ec_8ad9, |e, a| logs_words(e, 0x8ad9, &a[..5]));
            vec![case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc3_set_error_mode() {
    Diff::new(entry!(0x00ee_1dac, misc3::set_error_mode(u32) -> u32))
        .misc()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(0x0126_fdb4, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `siglookup` over tables of none to all of their entries, the signal in the first entry, a later
/// one or none.
#[test]
fn misc3_siglookup() {
    Diff::new(entry!(0x00ed_df8a, misc3::siglookup(u32, u32) -> u32))
        .misc()
        .inputs(&[Input::Of(&[2, 8, 0x16, 0x17]), Input::Of(&[0, 1, 3, 6])])
        .setup(|e, case| {
            misc_world(e);
            let table = OUT + 0x400;
            for (i, signal) in (0u32..).zip([2u32, 4, 8, 0xb, 0x15, 0x16]) {
                e.mem.set_u32(table + 0xc * i, 0xc000_0000 + i);
                e.mem.set_u32(table + 0xc * i + 4, signal);
            }
            e.mem.set_u32(0x011c_289c, case.word(1));
            vec![case.word(0), table]
        })
        .run()
        .assert_same();
}

#[test]
fn misc3_validdrive() {
    Diff::new(entry!(0x00ec_ca6c, misc3::validdrive(u32) -> u32))
        .misc()
        .inputs(&[Input::Of(&[0, 1, 3, 26, 0x141]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(DRIVE_TYPE, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `__getcwd`: lock 7, `__getdcwd_nolock` and the `__finally` block standing in.
#[test]
fn misc3_getcwd() {
    Diff::new(entry!(0x00ec_cbdc, misc3::getcwd(u32, u32) -> u32))
        .by_address()
        .inputs(&[Input::Word, Input::Word, Input::Of(&[0, TARGET])])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(ANSWER, case.word(2));
            e.register(0x00ed_df39, |e, a| logs_words(e, 0xdf39, &a[..1]));
            e.register(0x00ec_caa5, |e, a| logs_words(e, 0xcaa5, &a[..3]));
            e.register(0x00ec_cc1c, |e, _| logs_words(e, 0xcc1c, &[]));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// `__getdcwd_nolock`: the current drive or a valid or invalid one, into a target of no, a too
/// small or a big enough size, or into a new block (failing or not), with the path calls failing.
#[test]
fn misc3_getdcwd_nolock() {
    Diff::new(entry!(
        0x00ec_caa5,
        misc3::getdcwd_nolock(u32, u32, u32) -> u32
    ))
    .misc()
    .max_cases(400)
    .inputs(&[
        Input::Of(&[0, 3, 27]),
        Input::Of(&[0, TARGET]),
        Input::Of(&[0, 4, 0x40, 0xffff_fff0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[3, 1, 0]),
    ])
    .setup(|e, case| {
        misc_world(e);
        e.mem.set_u32(PATH_FAILS, case.word(3));
        e.mem.set_u32(HEAP_FAILS, case.word(4));
        e.mem.set_u32(DRIVE_TYPE, case.word(5));
        e.mem.set_u32(DRIVE, case.word(5));
        e.mem.set_u32(LAST_ERROR, 3);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The paths of `__fullpath` and `__fullpath_helper`: none, empty (the current directory, under lock
/// 7) and a relative one.
const PATHS: &[u32] = &[0, EMPTY, PATH];

#[test]
fn misc3_fullpath() {
    Diff::new(entry!(0x00ed_707b, misc3::fullpath(u32, u32, u32) -> u32))
        .misc()
        .max_cases(400)
        .inputs(&[
            Input::Of(&[0, TARGET]),
            Input::Of(PATHS),
            Input::Of(&[0, 8, 0x40]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(PATH_FAILS, case.word(3));
            e.mem.set_u32(HEAP_FAILS, case.word(4));
            e.mem.set_u32(DRIVE, 3);
            e.mem.set_u32(LAST_ERROR, 5);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// `__fullpath_helper`: a path that fits, one that fails, and one too long for the target, asked
/// again into a new block.
#[test]
fn misc3_fullpath_helper() {
    Diff::new(entry!(
        0x00ec_91dc,
        misc3::fullpath_helper(u32, u32, u32, u32) -> u32
    ))
    .misc()
    .inputs(&[
        Input::Of(&[0, TARGET]),
        Input::Of(PATHS),
        Input::Of(&[0, 8, 0x40]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x63]),
    ])
    .setup(|e, case| {
        misc_world(e);
        e.mem.set_u32(PATH_FAILS, case.word(3));
        e.mem.set_u32(PTD + 8, case.word(4));
        e.mem.set_u32(DRIVE, 3);
        e.mem.set_u32(LAST_ERROR, 2);
        vec![case.word(0), case.word(1), case.word(2), SLOT]
    })
    .run()
    .assert_same();
}

/// `__strupr_s_l`: the `_LocaleUpdate` constructor (setting the `_ownlocale` flag or not) and the
/// body standing in; the destructor clears the thread's bit only when the constructor set it.
#[test]
fn misc3_strupr_s_l() {
    Diff::new(entry!(
        0x00ec_bc26,
        misc3::strupr_s_l(u32, u32, u32) -> u32
    ))
    .by_address()
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Of(&[0, OUT + 0x300]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2, 3]),
    ])
    .setup(|e, case| {
        misc_world(e);
        e.mem.set_u32(ANSWER, case.word(3));
        e.mem.set_u32(PTD + 0x70, case.word(4));
        e.register(0x00ec_660e, |e, a| {
            log(e, 0x660e, a[1]);
            e.mem.set_u32(a[0], INFO);
            e.mem.set_u32(a[0] + 4, 0x0505_0000);
            e.mem.set_u32(a[0] + 8, PTD);
            e.mem.set_u8(a[0] + 0xc, e.mem.u32(ANSWER) as u8);
            ret(a[0])
        });
        e.register(0x00ec_baa8, |e, a| {
            for w in &a[..3] {
                log(e, 0xbaa8, *w);
            }
            ret(a[0] ^ a[1] ^ 0x2a)
        });
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `_strupr_s_l_stat`: no text, no end within the size, the C locale's ASCII loop, and the
/// locale's map (failing to measure, not fitting, into a stack block or a heap block, the heap
/// failing, the map failing).
#[test]
fn misc3_strupr_s_l_stat() {
    Diff::new(entry!(
        0x00ec_baa8,
        misc3::strupr_s_l_stat(u32, u32, u32) -> u32
    ))
    .by_address()
    .max_cases(400)
    .inputs(&[
        Input::Of(&[SHORT, 0, LONG]),
        Input::Of(&[0x20, 0, 4, 0x10, 0x600]),
        Input::Of(&[0x409, 0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        misc_world(e);
        map_stand_in(e);
        e.mem.set_u32(INFO + 0x14, case.word(2));
        e.mem.set_u32(MAP_FAILS, case.word(3));
        e.mem.set_u32(HEAP_FAILS, case.word(4));
        vec![case.word(0), case.word(1), UPDATE]
    })
    .run()
    .assert_same();
}

/// `abort` with each bit of `__abort_behavior`, with and without a `SIGABRT` handler: `_NMSG_WRITE`,
/// `raise`, the exception filters and `_exit` stand in, `_exit` ending the run.
#[test]
fn misc3_abort() {
    Diff::new(entry!(0x00ec_f335, misc3::abort()))
        .by_address()
        .expect_stops(|_| true)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x0040_4000])])
        .setup(|e, case| {
            misc_world(e);
            e.mem.set_u32(0x011c_1cac, case.word(0));
            e.mem.set_u32(ANSWER, case.word(1));
            e.register(0x00ed_290c, |e, a| logs_words(e, 0x290c, &a[..1]));
            e.register(0x00ed_dfc1, |e, _| logs_words(e, 0xdfc1, &[]));
            e.register(0x00ed_dfce, |e, a| {
                log(e, 0xdfce, a[0]);
                ret(7)
            });
            e.register(0x00fd_f180, |e, a| logs_words(e, 0xf180, &a[..1]));
            e.register(0x00fd_f17c, |e, a| {
                let (record, context) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                for offset in [0, 4, 0xc, 0x10, 0x4c] {
                    log(e, 0xf17c, e.mem.u32(record + offset));
                }
                log(e, 0xf17d, e.mem.u32(context));
                log(e, 0xf17d, e.mem.u32(context + 0xb0));
                // `Esp`, the frame's `EBP + 4`: where it is from the `CONTEXT`.
                log(e, 0xf17d, e.mem.u32(context + 0xc4).wrapping_sub(context));
                ret(0)
            });
            e.register(0x00ec_cedb, |e, a| {
                log(e, 0xcedb, a[0]);
                panic!("_exit ended the process");
            });
            vec![]
        })
        .run()
        .assert_same();
}

/// `raise` of each global and thread signal and an unknown one (refused: the invalid-parameter
/// report finds the encoded null, so no handler, and `__invoke_watson` logs), with the handler the
/// default (the process ends), ignored or a function (which logs the words it gets: two for
/// `SIGFPE`, one for the rest), and with or without the thread's block. The pointer coding,
/// `_getptd_noexit`, `_lock`, the `__finally` block and `_exit` stand in.
#[test]
fn misc3_raise() {
    const KEY: u32 = 0x5a5a_0000;
    Diff::new(entry!(0x00ed_dfce, misc3::raise(u32) -> u32))
        .by_address()
        .max_cases(400)
        .expect_stops(|case| {
            let global = matches!(case.word(0), 2 | 6 | 0xf | 0x15 | 0x16);
            let thread = matches!(case.word(0), 4 | 8 | 0xb);
            case.word(1) == 0 && (global || (thread && case.word(2) != 0))
        })
        .inputs(&[
            Input::Of(&[2, 4, 6, 8, 0xb, 0xf, 0x15, 0x16, 3]),
            Input::Of(&[0, 1, SIGNAL_HANDLER]),
            Input::Of(&[PTD, 0]),
        ])
        .setup(|e, case| {
            misc_world(e);
            let handler = case.word(1);
            for slot in [0x0127_0710u32, 0x0127_0714, 0x0127_0718, 0x0127_071c] {
                e.mem.set_u32(slot, handler ^ KEY);
            }
            e.mem.set_u32(0x0126_fd9c, KEY);
            let table = OUT + 0x400;
            for (i, signal) in (0u32..).zip([2u32, 4, 8, 0xb, 0x15, 0x16, 8, 8]) {
                e.mem.set_u32(table + 0xc * i, 0xc000_0000 + i);
                e.mem.set_u32(table + 0xc * i + 4, signal);
                e.mem.set_u32(table + 0xc * i + 8, handler);
            }
            e.mem.set_u32(0x011c_289c, 8);
            e.mem.set_u32(0x011c_2890, 5);
            e.mem.set_u32(0x011c_2894, 3);
            e.mem.set_u32(PTD + 0x5c, table);
            e.mem.set_u32(PTD + 0x60, 0x0abc_0060);
            e.mem.set_u32(PTD + 0x64, 0x0abc_0064);
            e.mem.set_u32(ANSWER, case.word(2));
            e.register(0x00ed_0f92, |e, a| {
                log(e, 0x0f92, a[0]);
                ret(a[0] ^ KEY)
            });
            e.register(0x00ed_0f89, |_, _| ret(KEY ^ 0x1234));
            e.register(0x00ed_1165, |e, _| ret(e.mem.u32(ANSWER)));
            e.register(0x00ed_df39, |e, a| logs_words(e, 0xdf39, &a[..1]));
            e.register(0x00ed_e142, |e, a| logs_words(e, 0xe142, &a[..1]));
            e.register(0x00ec_cedb, |e, a| {
                log(e, 0xcedb, a[0]);
                panic!("_exit ended the process");
            });
            e.register(SIGNAL_HANDLER, |e, a| {
                for &word in a {
                    log(e, 0x0100, word);
                }
                log(e, 0x0101, e.mem.u32(PTD + 0x60));
                log(e, 0x0101, e.mem.u32(PTD + 0x64));
                ret(0)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `__raise_exc_ex` over the flags, the control words, operation codes, floats and doubles, and a
/// handler (`RaiseException`'s stand-in) that leaves the record or sets each rounding mode and
/// precision and some enable bits.
#[test]
fn misc3_raise_exc_ex() {
    Diff::new(entry!(
        0x00ed_5255,
        misc3::raise_exc_ex(u32, u32, u32, u32, u32, u32, u32)
    ))
    .misc()
    .max_cases(500)
    .float_sweep(FLOAT_SWEEP)
    .inputs(&[
        Input::Of(&[0x10, 8, 4, 1, 2, 0x1f, 0, 0x12]),
        Input::Of(&[
            0x3f, 0x01, 0x04, 0x08, 0x10, 0x20, 0x43f, 0x83f, 0xc3f, 0x23f, 0x33f, 0,
        ]),
        Input::Of(&[0, 0x1a, 0xfff]),
        Input::F64,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, case| {
        misc_world(e);
        let (record, control, operand, result) =
            (OUT + 0x200, OUT + 0x300, OUT + 0x310, OUT + 0x318);
        for i in 0..0x1c {
            e.mem.set_u32(record + 4 * i, 0x0101_0101 * i);
        }
        e.mem.set_u32(control, case.word(1));
        let x = case.f64(3);
        if case.word(4) != 0 {
            e.mem.set_u32(operand, (x as f32).to_bits());
            e.mem.set_u32(result, (-x as f32).to_bits() ^ 0x0040_0000);
        } else {
            e.mem.set_u64(operand, x.to_bits());
            e.mem
                .set_u64(result, (-x).to_bits() ^ 0x0008_0000_0000_0000);
        }
        let (first, enable) = match case.word(5) {
            1 => (0x1d, 0x15),
            2 => (0x02, 0x0a),
            3 => (0x07, 0x1f),
            4 => (0x08, 0x00),
            _ => (0, 0),
        };
        e.mem.set_u32(HANDLER, case.word(5));
        e.mem.set_u32(HANDLER + 4, first);
        e.mem.set_u32(HANDLER + 8, enable);
        e.mem.set_u64(HANDLER + 0x10, 0x7ff4_0000_0000_0001);
        vec![
            record,
            control,
            case.word(0),
            case.word(2),
            operand,
            result,
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}
