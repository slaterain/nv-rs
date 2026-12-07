//! The start-up (`engine_typed::crt::misc9`), each against its translation.
//!
//! What stands in, each logging its words and answering what the case's control word says: the
//! clock and id imports for the cookie; for `__tmainCRTStartup` every step it calls (`_heap_init`,
//! `__mtinit`, `_RTC_Initialize`, `_ioinit`, `_amsg_exit`, `fast_error_exit`, the command line and
//! environment set-ups, `_cinit`, `WinMain`, `exit`, `_cexit`), several of them the family's or
//! another batch's, so that test names no family ([`Common::by_address`]); the environment imports
//! and the heap's `_malloc_crt` and `free`; `___initmbctable`, `GetModuleFileNameA` and
//! `parse_cmdline` (the family's) for `__setargv`.

use super::*;
use engine_typed::crt::misc9;

const AREA: u32 = 0x0509_0000;
const CONTROL: u32 = AREA + 0xff0;
const COUNT: u32 = AREA + 0xff4;
const IMAGE: u32 = 0x0040_0000;

fn area(e: &mut Engine) {
    world(e);
    e.map(AREA, 0x1000);
}

/// A stand-in at `at` that logs its words under `tag` and answers the control word at `answer`.
fn stand_in(e: &mut Engine, at: u32, tag: u32, answer: u32) {
    e.register_double(at, move |e, a| {
        log(e, tag, a.first().copied().unwrap_or(0));
        ret(e.mem.u32(answer))
    });
}

/// The kept cookie (neither the default nor without high bits), the default, one without high
/// bits, and 0; the clocks and ids all 0 but the tick count (which then makes the default, a value
/// without high bits, or another) or all set.
#[test]
fn security_init_cookie() {
    Diff::new(entry!(0x00ed_db9a, misc9::security_init_cookie()))
        .common()
        .inputs(&[
            Input::Of(&[0xbb40_e64e, 0x1234_5678, 0x1234, 0]),
            Input::Of(&[0x0bad_f00d, 0xbb40_e64e, 0x1234, 0]),
            Input::Flag,
        ])
        .setup(|e, case| {
            area(e);
            e.mem.set_u32(0x011c_16bc, case.word(0));
            let all = case.word(2) != 0;
            e.mem.set_u32(CONTROL, case.word(1));
            e.mem.set_u32(CONTROL + 4, u32::from(all));
            e.register(0x00fd_f184, |e, a| {
                log(e, 0xf184, e.mem.u32(a[0]) | e.mem.u32(a[0] + 4));
                if e.mem.u32(CONTROL + 4) != 0 {
                    e.mem.set_u32(a[0], 0x1111_0000);
                    e.mem.set_u32(a[0] + 4, 0x0000_2222);
                }
                ret(0)
            });
            e.register(0x00fd_f258, |e, _| {
                log(e, 0xf258, 0);
                ret(0x10 * e.mem.u32(CONTROL + 4))
            });
            e.register(0x00fd_f1d0, |e, _| {
                log(e, 0xf1d0, 0);
                ret(0x200 * e.mem.u32(CONTROL + 4))
            });
            stand_in(e, 0x00fd_f060, 0xf060, CONTROL);
            e.register(0x00fd_f0a0, |e, a| {
                log(e, 0xf0a0, 0);
                let all = e.mem.u32(CONTROL + 4);
                e.mem.set_u32(a[0], 0x0004_0000 * all);
                e.mem.set_u32(a[0] + 4, 0x0050_0000 * all);
                ret(1)
            });
            vec![]
        })
        .run()
        .assert_same();
}

/// The image's headers: no `MZ`, a managed image, an unmanaged one (no CLR directory), the wrong
/// optional header magic, too few data directories, and no `PE` signature.
fn image(e: &mut Engine, kind: u32) {
    e.map(IMAGE, 0x1000);
    if kind == 0 {
        return;
    }
    e.mem.set_u16(IMAGE, 0x5a4d);
    e.mem.set_u32(IMAGE + 0x3c, 0x100);
    let header = IMAGE + 0x100;
    e.mem
        .set_u32(header, if kind == 5 { 0x4551 } else { 0x4550 });
    e.mem
        .set_u16(header + 0x18, if kind == 3 { 0x20b } else { 0x10b });
    e.mem
        .set_u32(header + 0x74, if kind == 4 { 0xe } else { 0x10 });
    e.mem
        .set_u32(header + 0xe8, if kind == 2 { 0 } else { 0x2000 });
}

/// Every step of the start-up stands in. The control word's bits: 0 `_heap_init` fails, 1
/// `__mtinit` fails, 2 `_ioinit` answers negative, 3 `__setargv` does, 4 `_setenvp` does, 5
/// `_cinit` answers 0x1f; the start-up information with or without `STARTF_USESHOWWINDOW`.
#[test]
fn tmain_crt_startup() {
    Diff::new(entry!(0x00ec_c35d, misc9::tmain_crt_startup() -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 4, 8, 0x10, 0x20, 0x3f]),
            Input::Flag,
        ])
        .setup(|e, case| {
            area(e);
            image(e, case.word(0));
            let bits = case.word(1);
            let answers = AREA + 0x100;
            for (k, answer) in [
                u32::from(bits & 1 == 0),
                u32::from(bits & 2 == 0),
                if bits & 4 != 0 { 0xffff_fff0 } else { 0 },
                if bits & 8 != 0 { 0xffff_ffff } else { 0 },
                if bits & 0x10 != 0 { 0xffff_ffff } else { 0 },
                if bits & 0x20 != 0 { 0x1f } else { 0 },
                AREA + 0x200,
                AREA + 0x300,
                AREA + 0x400,
                0x2a,
                0,
            ]
            .iter()
            .enumerate()
            {
                e.mem.set_u32(answers + 4 * k as u32, *answer);
            }
            for (at, tag, k) in [
                (0x00ed_db6a, 0xdb6a, 0),
                (0x00ed_1327, 0x1327, 1),
                (0x00ed_7e18, 0x7e18, 2),
                (0x00ed_d92c, 0xd92c, 3),
                (0x00ed_d6b4, 0xd6b4, 4),
                (0x00ec_cd14, 0xcd14, 5),
                (0x00fd_f18c, 0xf18c, 6),
                (0x00ed_d9e7, 0xd9e7, 7),
                (0x00ed_d655, 0xd655, 8),
                (0x00ec_c334, 0xc334, 10),
                (0x00ec_cc55, 0xcc55, 10),
                (0x00ed_db1e, 0xdb1e, 10),
                (0x00ec_cec5, 0xcec5, 10),
                (0x00ec_cef1, 0xcef1, 10),
            ] {
                stand_in(e, at, tag, answers + 4 * k);
            }
            e.register_double(0x0086_a850, move |e, a| {
                for w in &a[..4] {
                    log(e, 0xa850, *w);
                }
                ret(e.mem.u32(answers + 4 * 9))
            });
            let show = case.word(2);
            e.mem.set_u32(CONTROL, show);
            e.register(0x00fd_f190, |e, a| {
                log(e, 0xf190, 0);
                for i in 0..0x11 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                e.mem.set_u32(a[0] + 0x2c, 0x100 | e.mem.u32(CONTROL));
                e.mem.set_u16(a[0] + 0x30, 3);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

/// The environment's stand-ins, from the case: the kind already found, whether
/// `GetEnvironmentStringsW` answers a block on its first call and its second, `GetLastError`,
/// `WideCharToMultiByte`'s size and conversion, `GetEnvironmentStrings`, and the allocation.
fn environment(e: &mut Engine, case: &Case) {
    let wide = AREA + 0x100;
    let mut at = wide;
    let texts: &[&str] = if case.word(2) != 0 {
        &["A=1", "BB=22", ""]
    } else {
        &[""]
    };
    for text in texts {
        for unit in text.encode_utf16().chain([0]) {
            e.mem.set_u16(at, unit);
            at += 2;
        }
    }
    let ansi = AREA + 0x200;
    e.mem.write(ansi, b"A=1\0BB=22\0\0");
    e.mem.set_u32(0x0127_05b8, case.word(0));
    let flags = case.word(1);
    e.mem.set_u32(CONTROL, flags);
    e.mem.set_u32(COUNT, 0);
    e.register_double(0x00fd_f250, move |e, _| {
        let n = e.mem.u32(COUNT);
        e.mem.set_u32(COUNT, n + 1);
        log(e, 0xf250, n);
        ret(if e.mem.u32(CONTROL) >> n & 1 != 0 {
            wide
        } else {
            0
        })
    });
    e.register(0x00fd_f094, |e, _| {
        log(e, 0xf094, 0);
        ret(if e.mem.u32(CONTROL) & 4 != 0 { 0x78 } else { 5 })
    });
    e.register(0x00fd_f170, |e, a| {
        for w in &a[..8] {
            log(e, 0xf170, *w);
        }
        let control = e.mem.u32(CONTROL);
        if a[4] == 0 {
            return ret(if control & 8 != 0 { 0x20 } else { 0 });
        }
        for i in 0..a[5] {
            e.mem.set_u8(a[4] + i, 0x61 + i as u8);
        }
        ret(u32::from(control & 0x10 != 0))
    });
    e.register_double(0x00fd_f248, move |e, _| {
        log(e, 0xf248, 0);
        ret(if e.mem.u32(CONTROL) & 0x20 != 0 {
            ansi
        } else {
            0
        })
    });
    for (at, tag) in [
        (0x00fd_f24c, 0xf24c),
        (0x00fd_f244, 0xf244),
        (0x00ec_d291, 0xd291),
    ] {
        e.register_double(at, move |e, a| {
            log(e, tag, a[0]);
            ret(1)
        });
    }
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        ret(if e.mem.u32(CONTROL) & 0x40 != 0 {
            AREA + 0x400
        } else {
            0
        })
    });
}

/// The kind already found (none, wide, ANSI, another), and the stand-ins' answers: bit 0 and 1
/// the wide block on the first and second call, bit 2 `GetLastError` 0x78, bit 3 a size, bit 4 the
/// conversion done, bit 5 the ANSI block, bit 6 the allocation; the wide block with texts or empty.
#[test]
fn crt_get_environment_strings_a() {
    Diff::new(entry!(
        0x00ed_d9e7,
        misc9::crt_get_environment_strings_a() -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[
            0x7b, 0, 1, 2, 3, 4, 0x24, 0x64, 0x6b, 0x63, 0x73, 0x7f, 0x5b, 0x60,
        ]),
        Input::Flag,
    ])
    .setup(|e, case| {
        area(e);
        environment(e, case);
        vec![]
    })
    .run()
    .assert_same();
}

/// `parse_cmdline` stands in: the first call (counting) sets the counts the case gives, the second
/// writes a word at each output. `_acmdln`: a command line, an empty one, none; the table set up or
/// not; the allocation.
#[test]
fn setargv() {
    Diff::new(entry!(0x00ed_d92c, misc9::setargv() -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            area(e);
            let (arguments, characters) = [
                (2u32, 0x10u32),
                (0x3fff_ffff, 1),
                (1, 0xffff_ffff),
                (0x3fff_fff0, 0x100),
                (0x3fff_fffe, 0),
            ][case.word(0) as usize];
            e.mem.set_u32(CONTROL, arguments);
            e.mem.set_u32(CONTROL + 4, characters);
            e.mem.set_u32(CONTROL + 8, case.word(3));
            let line = AREA + 0x100;
            e.mem.write(line, b"prog a\0");
            e.mem.set_u8(AREA + 0x180, 0);
            e.mem.set_u32(
                0x0127_1a98,
                match case.word(1) {
                    0 => line,
                    1 => AREA + 0x180,
                    _ => 0,
                },
            );
            e.mem.set_u32(0x0127_1a90, case.word(2));
            e.register(0x00ed_417e, |e, _| {
                log(e, 0x417e, 0);
                ret(0)
            });
            e.register(0x00fd_f150, |e, a| {
                log(e, 0xf150, a[0]);
                log(e, 0xf151, a[1]);
                log(e, 0xf152, a[2]);
                e.mem.write(a[1], b"C:\\game\\FalloutNV.exe\0");
                ret(21)
            });
            e.register(0x00ed_d792, |e, a| {
                for w in [a[0], a[2], a[3]] {
                    log(e, 0xd792, w);
                }
                if a[2] == 0 {
                    e.mem.set_u32(a[4], e.mem.u32(CONTROL));
                    e.mem.set_u32(a[1], e.mem.u32(CONTROL + 4));
                } else {
                    e.mem.set_u32(a[2], a[3]);
                    e.mem.set_u32(a[4], 3);
                }
                ret(0)
            });
            e.register(0x00ed_0cdf, |e, a| {
                log(e, 0x0cdf, a[0]);
                ret(if e.mem.u32(CONTROL + 8) != 0 {
                    AREA + 0x400
                } else {
                    0
                })
            });
            vec![]
        })
        .run()
        .assert_same();
}
