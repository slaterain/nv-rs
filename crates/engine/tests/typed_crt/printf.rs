//! The string `printf` family and the floating-point helpers (`engine_typed::crt::printf`), each
//! against its translation.
//!
//! The cores stand in ([`writer`]): `_output_l`, `_output_s_l` and an output function of the
//! test's own write the format's bytes through the stream they are given, as a core writes, and log
//! the locale, the list's first word and the stream's room and flags; `_flsbuf` runs as it is. The
//! conversions `__cfltcvt_l` picks between, `__cftog_l`'s helpers, `__fassign_l` and `isdigit` stand
//! in too, each logging its words. The cores are the family's and the others another batch's, so
//! these tests name no family ([`Common::by_address`]).

use super::*;
use engine_typed::crt::printf;

const AREA: u32 = 0x0509_0000;
const CONTROL: u32 = AREA + 0xff0;
/// The formats: a text, an empty one.
const TEXT: u32 = AREA + 0x10;
const EMPTY: u32 = AREA + 0x20;
/// The argument list the `v` functions are given.
const LIST: u32 = AREA + 0x40;
/// An output function of the test's own, for `_vsnprintf_helper`.
const OUTPUT: u32 = 0x0400_0100;
/// The buffer the text goes to.
const BUFFER: u32 = OUT + 0x100;

/// A core: the format's bytes through the stream (`_cnt` counted down, a byte at `_ptr` while it
/// is not negative, -1 once it is), then the count written.
fn writer(e: &mut Engine, a: &[u32]) -> Ret {
    let (file, format) = (a[0], a[1]);
    log(e, 0x2f21, a[2]);
    log(e, 0x2f22, e.mem.u32(a[3]));
    log(e, 0x2f23, e.mem.u32(file + 4));
    log(e, 0x2f24, e.mem.u32(file + 0xc));
    let mut n = 0u32;
    loop {
        let c = e.mem.u8(format + n);
        if c == 0 {
            return ret(n);
        }
        let left = e.mem.i32(file + 4) - 1;
        e.mem.set_i32(file + 4, left);
        if left < 0 {
            return ret(u32::MAX);
        }
        let at = e.mem.u32(file);
        e.mem.set_u8(at, c);
        e.mem.set_u32(file, at + 1);
        n += 1;
    }
}

fn printf_world(e: &mut Engine) {
    world(e);
    e.map(AREA, 0x1000);
    e.mem.write(TEXT, b"Hello\0");
    e.mem.set_u8(EMPTY, 0);
    for i in 0..4 {
        e.mem.set_u32(LIST + 4 * i, 0x0a00_0000 + i);
    }
    for i in 0..0x20 {
        e.mem.set_u8(BUFFER + i, 0x7e);
    }
    for at in [0x00ed_2f21, 0x00ed_4685, OUTPUT] {
        e.register(at, writer);
    }
}

const BUFFERS: &[u32] = &[BUFFER, 0];
const FORMATS: &[u32] = &[TEXT, 0, EMPTY];
/// Counts and sizes: room to spare, none, the text's length, one more, and no limit.
const COUNTS: &[u32] = &[0x10, 0, 5, 6, 0xffff_ffff, 0x8000_0000];

#[test]
fn sprintf() {
    Diff::new((0x00ec_623a, printf::sprintf_entry as AbiFn))
        .by_address()
        .inputs(&[
            Input::Of(BUFFERS),
            Input::Of(FORMATS),
            Input::Of(&[2, 0, 1]),
        ])
        .setup(|e, case| {
            printf_world(e);
            let mut words = vec![case.word(0), case.word(1)];
            words.extend((0..case.word(2)).map(|i| 0x0b00_0000 + i));
            words
        })
        .run()
        .assert_same();
}

#[test]
fn vsprintf_l() {
    Diff::new(entry!(0x00ec_6c46, printf::vsprintf_l(u32, u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(BUFFERS),
            Input::Of(FORMATS),
            Input::Of(&[0, 0x1234]),
        ])
        .setup(|e, case| {
            printf_world(e);
            vec![case.word(0), case.word(1), case.word(2), LIST]
        })
        .run()
        .assert_same();
}

#[test]
fn vsprintf() {
    Diff::new(entry!(0x00ec_6cc4, printf::vsprintf(u32, u32, u32) -> i32))
        .by_address()
        .inputs(&[Input::Of(BUFFERS), Input::Of(FORMATS)])
        .setup(|e, case| {
            printf_world(e);
            vec![case.word(0), case.word(1), LIST]
        })
        .run()
        .assert_same();
}

#[test]
fn vsnprintf_helper() {
    Diff::new(entry!(
        0x00ec_6a61,
        printf::vsnprintf_helper(u32, u32, u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(BUFFERS),
        Input::Of(COUNTS),
        Input::Of(FORMATS),
        Input::Of(&[0, 0x1234]),
    ])
    .setup(|e, case| {
        printf_world(e);
        vec![
            OUTPUT,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            LIST,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn vsprintf_s_l() {
    Diff::new(entry!(
        0x00ec_6b2d,
        printf::vsprintf_s_l(u32, u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(BUFFERS),
        Input::Of(COUNTS),
        Input::Of(FORMATS),
        Input::Of(&[0, 0x1234]),
    ])
    .setup(|e, case| {
        printf_world(e);
        vec![case.word(0), case.word(1), case.word(2), case.word(3), LIST]
    })
    .run()
    .assert_same();
}

#[test]
fn vsprintf_s() {
    Diff::new(entry!(
        0x00ec_6bb5,
        printf::vsprintf_s(u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[Input::Of(BUFFERS), Input::Of(COUNTS), Input::Of(FORMATS)])
    .setup(|e, case| {
        printf_world(e);
        vec![case.word(0), case.word(1), case.word(2), LIST]
    })
    .run()
    .assert_same();
}

#[test]
fn snprintf() {
    Diff::new((0x00ec_a38d, printf::snprintf_entry as AbiFn))
        .by_address()
        .inputs(&[
            Input::Of(BUFFERS),
            Input::Of(COUNTS),
            Input::Of(FORMATS),
            Input::Of(&[2, 0]),
        ])
        .setup(|e, case| {
            printf_world(e);
            let mut words = vec![case.word(0), case.word(1), case.word(2)];
            words.extend((0..case.word(3)).map(|i| 0x0b00_0000 + i));
            words
        })
        .run()
        .assert_same();
}

#[test]
fn vsnprintf_l() {
    Diff::new(entry!(
        0x00ec_dd3e,
        printf::vsnprintf_l(u32, u32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(BUFFERS),
        Input::Of(COUNTS),
        Input::Of(FORMATS),
        Input::Of(&[0, 0x1234]),
    ])
    .setup(|e, case| {
        printf_world(e);
        vec![case.word(0), case.word(1), case.word(2), case.word(3), LIST]
    })
    .run()
    .assert_same();
}

/// The conversions, each logging its words under its own tag and answering it.
fn conversions(e: &mut Engine) {
    for at in [0x00ed_1cb7u32, 0x00ed_2211, 0x00ed_1da7, 0x00ed_22e9] {
        e.register_double(at, move |e, a| {
            for w in a.iter().take(7) {
                log(e, at & 0xffff, *w);
            }
            ret(at & 0xff)
        });
    }
}

const FORMAT_CHARACTERS: &[u32] = &[
    0x65,
    0x45,
    0x66,
    0x46,
    0x61,
    0x41,
    0x67,
    0x47,
    0,
    0xffff_ff65,
];

#[test]
fn cfltcvt_l() {
    Diff::new(entry!(
        0x00ed_23e3,
        printf::cfltcvt_l(u32, u32, u32, i32, u32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(FORMAT_CHARACTERS),
        Input::Of(&[6, 0]),
        Input::Flag,
    ])
    .setup(|e, case| {
        printf_world(e);
        conversions(e);
        vec![
            AREA + 0x100,
            BUFFER,
            0x20,
            case.word(0),
            case.word(1),
            case.word(2),
            0x1234,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn cfltcvt() {
    Diff::new(entry!(
        0x00ed_246b,
        printf::cfltcvt(u32, u32, u32, i32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[Input::Of(FORMAT_CHARACTERS), Input::Flag])
    .setup(|e, case| {
        printf_world(e);
        conversions(e);
        vec![AREA + 0x100, BUFFER, 0x20, case.word(0), 3, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `__cftog_l`'s helpers, from the case's control word: bit 0 the sign is `-`, bits 4-7 the
/// decimal point's exponent (`decpt`, sign-extended from 4 bits), bit 8 `__fptostr` rounds it up by
/// one, bit 9 it fails (`ERANGE`). `__fltout2` logs the double's words and fills the `_strflt`;
/// `__fptostr` writes three digits; `__cftof2_l` and `__cftoe2_l` log their words but the `_strflt`
/// address and answer their tags.
fn cftog_helpers(e: &mut Engine, control: u32) {
    e.mem.set_u32(CONTROL, control);
    e.register(0x00ed_f36b, |e, a| {
        log(e, 0xf36b, a[0]);
        log(e, 0xf36c, a[1]);
        log(e, 0xf36d, a[4]);
        let control = e.mem.u32(CONTROL);
        let flt = a[2];
        e.mem
            .set_u32(flt, if control & 1 != 0 { 0x2d } else { 0x20 });
        let decpt = ((control >> 4 & 0xf) as i32) << 28 >> 28;
        e.mem.set_i32(flt + 4, decpt);
        e.mem.set_u32(flt + 8, 1);
        e.mem.set_u32(flt + 0xc, a[3]);
        e.mem.write(a[3], b"123456\0");
        ret(flt)
    });
    e.register(0x00ee_18cb, |e, a| {
        log(e, 0x18cb, a[0]);
        log(e, 0x18cc, a[1]);
        log(e, 0x18cd, a[2]);
        let control = e.mem.u32(CONTROL);
        if control & 0x200 != 0 {
            return ret(0x22);
        }
        if a[1] != 0 && a[0] != 0 {
            e.mem.write(a[0], b"123\0");
        }
        if control & 0x100 != 0 {
            let flt = a[3];
            let decpt = e.mem.i32(flt + 4);
            e.mem.set_i32(flt + 4, decpt + 1);
        }
        ret(0)
    });
    e.register(0x00ed_211a, |e, a| {
        for w in &a[1..6] {
            log(e, 0x211a, *w);
        }
        ret(0x211a)
    });
    e.register(0x00ed_1b48, |e, a| {
        for w in &a[..4] {
            log(e, 0x1b48, *w);
        }
        log(e, 0x1b49, a[5]);
        log(e, 0x1b4a, a[6]);
        ret(0x1b48)
    });
}

/// The magnitudes around `%f`'s range (`decpt` 1, -3, -4, 6, 7 against precisions 6, 0, 1), the
/// sign, the rounding raising the magnitude or failing, and a null buffer, no size or no limit.
#[test]
fn cftog_l() {
    Diff::new(entry!(
        0x00ed_22e9,
        printf::cftog_l(u32, u32, u32, i32, u32, u32) -> i32
    ))
    .by_address()
    .inputs(&[
        Input::Of(&[
            0x10, 0xd0, 0xc0, 0x60, 0x70, 0x11, 0x110, 0x200, 0x160, 0x1c0, 0,
        ]),
        Input::Of(&[6, 0, 1, 0xffff_ffff]),
        Input::Of(&[0x20, 0, 0xffff_ffff, 1]),
        Input::Of(BUFFERS),
        Input::Flag,
    ])
    .setup(|e, case| {
        printf_world(e);
        cftog_helpers(e, case.word(0));
        e.mem.set_u64(AREA + 0x100, 1234.5f64.to_bits());
        vec![
            AREA + 0x100,
            case.word(3),
            case.word(2),
            case.word(1),
            case.word(4),
            0x1234,
        ]
    })
    .run()
    .assert_same();
}

/// The locale for the point helpers: the thread's (the global one, its decimal point `.`) or an
/// object of its own (point `,`); the thread's own-locale bit clear or set. `isdigit` stands in.
fn points(e: &mut Engine, own: u32) -> u32 {
    let (info, object, lconv, ours, our_lconv) = (
        AREA + 0x200,
        AREA + 0x280,
        AREA + 0x2c0,
        AREA + 0x300,
        AREA + 0x340,
    );
    e.mem.set_u32(info + 0xbc, lconv);
    e.mem.set_u32(lconv, AREA + 0x2f0);
    e.mem.write(AREA + 0x2f0, b".\0");
    e.mem.set_u32(ours + 0xbc, our_lconv);
    e.mem.set_u32(our_lconv, AREA + 0x370);
    e.mem.write(AREA + 0x370, b",\0");
    e.mem.set_u32(object, ours);
    e.mem.set_u32(PTD + 0x6c, info);
    e.mem.set_u32(0x011c_23f8, info);
    e.mem.set_u32(PTD + 0x70, own);
    e.register(0x00ec_8860, |e, a| {
        log(e, 0x8860, a[0]);
        ret(u32::from((0x30..=0x39).contains(&a[0])) * 4)
    });
    object
}

/// The texts the point helpers are given.
const NUMBERS: &[&[u8]] = &[
    b"123",
    b"1e+05",
    b"e12",
    b"12x34",
    b"0x1p3",
    b"",
    b"1.2300",
    b"1.000e+05",
    b"100",
    b"1.",
    b"1.0",
    b"0.000E-07",
    b"1,500",
    b"2,0",
    b"Ex",
];
const NUMBER_INDEX: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

fn number(e: &mut Engine, n: u32) -> u32 {
    let at = AREA + 0x400;
    let text = NUMBERS[n as usize];
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    e.mem.set_u32(at + text.len() as u32 + 1, 0x5a5a_5a5a);
    at
}

#[test]
fn forcdecpt_l() {
    Diff::new(entry!(0x00ed_1996, printf::forcdecpt_l(u32, u32)))
        .by_address()
        .inputs(&[Input::Of(NUMBER_INDEX), Input::Flag, Input::Of(&[0, 2])])
        .setup(|e, case| {
            printf_world(e);
            let object = points(e, case.word(2));
            let text = number(e, case.word(0));
            vec![text, if case.word(1) != 0 { object } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn cropzeros_l() {
    Diff::new(entry!(0x00ed_1a09, printf::cropzeros_l(u32, u32)))
        .by_address()
        .inputs(&[Input::Of(NUMBER_INDEX), Input::Flag, Input::Of(&[0, 2])])
        .setup(|e, case| {
            printf_world(e);
            let object = points(e, case.word(2));
            let text = number(e, case.word(0));
            vec![text, if case.word(1) != 0 { object } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn forcdecpt() {
    Diff::new(entry!(0x00ed_1b22, printf::forcdecpt(u32)))
        .by_address()
        .inputs(&[Input::Of(NUMBER_INDEX)])
        .setup(|e, case| {
            printf_world(e);
            points(e, 0);
            vec![number(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn cropzeros() {
    Diff::new(entry!(0x00ed_1b35, printf::cropzeros(u32)))
        .by_address()
        .inputs(&[Input::Of(NUMBER_INDEX)])
        .setup(|e, case| {
            printf_world(e);
            points(e, 0);
            vec![number(e, case.word(0))]
        })
        .run()
        .assert_same();
}

/// Zeros, numbers either side, infinities and NaNs.
#[test]
fn positive() {
    Diff::new(entry!(0x00ed_1a8b, printf::positive(u32) -> u32))
        .common()
        .inputs(&[Input::F64])
        .setup(|e, case| {
            world(e);
            e.map(AREA, 0x1000);
            e.mem.set_u64(AREA + 0x100, case.f64(0).to_bits());
            vec![AREA + 0x100]
        })
        .run()
        .assert_same();
}

#[test]
fn fassign() {
    Diff::new(entry!(0x00ed_1ae9, printf::fassign(u32, u32, u32)))
        .by_address()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            printf_world(e);
            e.register(0x00ed_1aa7, |e, a| {
                for w in &a[..4] {
                    log(e, 0x1aa7, *w);
                }
                ret(0)
            });
            vec![case.word(0), AREA + 0x100, TEXT]
        })
        .run()
        .assert_same();
}
