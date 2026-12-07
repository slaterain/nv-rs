//! `__crtGetLocaleInfoA_stat`, `__iswctype_l`, `___crtGetStringTypeW` and `___crtLCMapStringW`
//! (`engine_typed::crt::io2`), each against its translation, under each way the locale is given
//! ([`text_arith::locales`]). `_ftelli64_nolock` and `_fseeki64_nolock` are tested with the
//! low-level handles, in `typed_crt_lowio.rs`.
//!
//! What stands in, beyond the family's world and the locales: `GetLocaleInfoW` (the probe, the
//! size and the text answering what the case chose), `GetLocaleInfoA`, `GetLastError`,
//! `WideCharToMultiByte`, `GetStringTypeW` and `LCMapStringW`, each logging its words; `malloc` and
//! `free`, which `_freea` reaches.

use super::text_arith::{locales, INFO, LOCALE_KINDS, MB_INFO};
use super::*;
use engine_typed::crt::io2;

/// `__crtGetLocaleInfoA_stat`'s choice of API.
const LOCALE_INFO_API: u32 = 0x0127_0818;
/// `_pwctype` and the table it points at here.
const PWCTYPE: u32 = 0x011c_1cb8;
const WCTYPE_TABLE: u32 = OUT + 0x400;
/// What the stand-ins answer: the probe, the last error, the size, the text call, `malloc`,
/// `GetStringTypeW`.
const CHOICE: u32 = OUT + 0x3e0;
/// The import slots.
const GET_LOCALE_INFO_W: u32 = 0x00fd_f22c;
const GET_LOCALE_INFO_A: u32 = 0x00fd_f268;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_STRING_TYPE_W: u32 = 0x00fd_f230;
const LC_MAP_STRING_W: u32 = 0x00fd_f1d4;
/// `malloc` and `free` (overridable), and the block `malloc` answers.
const MALLOC: u32 = 0x00ec_d1c7;
const FREE: u32 = 0x00ec_d291;
const HEAP: u32 = 0x0e45_0000;
/// Wide texts: one ending after three characters, one of eight.
const SHORT_TEXT: u32 = OUT + 0x600;
const LONG_TEXT: u32 = OUT + 0x640;

/// The locales and the stand-ins; both locale infos with a code page and an `LC_CTYPE` handle.
fn io2_world(e: &mut Engine, kind: u32) -> u32 {
    world(e);
    let locale = locales(e, kind);
    for (info, code_page, handle) in [(INFO, 1252, 0x409), (MB_INFO, 932, 0x411)] {
        e.mem.set_u32(info + 4, code_page);
        e.mem.set_u32(info + 0x14, handle);
    }
    e.map(HEAP, 0x1000);
    e.register(GET_LOCALE_INFO_W, |e, a| {
        for w in a {
            log(e, 0xf22c, *w);
        }
        if a[0] == 0 && a[2] == 0 {
            return ret(e.mem.u32(CHOICE));
        }
        if a[2] == 0 {
            return ret(e.mem.u32(CHOICE + 8));
        }
        for i in 0..a[3].min(4) {
            e.mem.set_u16(a[2] + 2 * i, 0x41 + i as u16);
        }
        ret(e.mem.u32(CHOICE + 0xc))
    });
    e.register(GET_LAST_ERROR, |e, _| ret(e.mem.u32(CHOICE + 4)));
    e.register(GET_LOCALE_INFO_A, |e, a| {
        for w in a {
            log(e, 0xf268, *w);
        }
        ret(9)
    });
    e.register(WIDE_CHAR_TO_MULTI_BYTE, |e, a| {
        for w in a {
            log(e, 0xf170, *w);
        }
        log(e, 0xf171, e.mem.u32(a[2]));
        ret(3)
    });
    e.register(MALLOC, |e, a| {
        log(e, 0xd1c7, a[0]);
        ret(e.mem.u32(CHOICE + 0x10))
    });
    e.register(FREE, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    e.register(GET_STRING_TYPE_W, |e, a| {
        for w in a {
            log(e, 0xf230, *w);
        }
        let c = e.mem.u16(a[1]);
        e.mem.set_u16(a[3], c.wrapping_mul(3) ^ 0x5a);
        ret(e.mem.u32(CHOICE + 0x14))
    });
    e.register(LC_MAP_STRING_W, |e, a| {
        for w in a {
            log(e, 0xf1d4, *w);
        }
        ret(a[3])
    });
    locale
}

/// `__crtGetLocaleInfoA_stat`: the API unknown (the probe working, failing as not implemented or
/// otherwise), wide, narrow or another value; sizes none, on the stack (to its limit), from `malloc`
/// (which fails or not), negative and too large; the text call failing or not; a buffer size of 0;
/// the locale's code page or one given.
#[test]
fn crt_get_locale_info_a_stat() {
    Diff::new(entry!(
        0x00ee_1e2b,
        io2::crt_get_locale_info_a_stat(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0, 2, 3]),
        Input::Of(&[1, 0x78, 5]),
        Input::Of(&[0x10, 0, 0x1fc, 0x1fd, 0x8000_0000, 0x7fff_fff8]),
        Input::Of(&[HEAP, 0]),
        Input::Flag,
        Input::Of(&[0x20, 0]),
        Input::Of(&[0, 437]),
        Input::Of(LOCALE_KINDS),
    ])
    .max_cases(300)
    .setup(|e, case| {
        let locale = io2_world(e, case.word(7));
        e.mem.set_u32(LOCALE_INFO_API, case.word(0));
        let probe = case.word(1);
        put_choice(
            e,
            &[
                u32::from(probe == 1),
                probe,
                case.word(2),
                case.word(4),
                case.word(3),
            ],
        );
        let update = if locale != 0 { locale } else { OUT + 0x3c0 };
        e.mem.set_u32(OUT + 0x3c0, MB_INFO);
        vec![
            update,
            0x409,
            0x1004,
            OUT + 0x100,
            case.word(5),
            case.word(6),
        ]
    })
    .run()
    .assert_same();
}

/// The stand-ins' answers from [`CHOICE`] on.
fn put_choice(e: &mut Engine, answers: &[u32]) {
    for (i, w) in (0u32..).zip(answers) {
        e.mem.set_u32(CHOICE + 4 * i, *w);
    }
}

/// `__iswctype_l`: `WEOF`, characters from the table and above it (high bits ignored), the type
/// call failing or not, masks of 16 bits and wider, each locale.
#[test]
fn iswctype_l() {
    Diff::new(entry!(0x00ee_2332, io2::iswctype_l(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x41, 0xffff, 0xff, 0x100, 0x3a9, 0x1_0041, 0x1_ffff]),
            Input::Of(&[0xffff, 0x103, 0x1_0001]),
            Input::Flag,
            Input::Of(LOCALE_KINDS),
        ])
        .setup(|e, case| {
            let locale = io2_world(e, case.word(3));
            e.mem.set_u32(PWCTYPE, WCTYPE_TABLE);
            for c in 0..0x100u32 {
                e.mem.set_u16(WCTYPE_TABLE + 2 * c, (c * 0x1f3) as u16);
            }
            put_choice(e, &[0, 0, 0, 0, 0, case.word(2)]);
            vec![case.word(0), case.word(1), locale]
        })
        .run()
        .assert_same();
}

/// `___crtGetStringTypeW`: counts of one, several, -1 and below it; the call failing or not; each
/// locale.
#[test]
fn crt_get_string_type_w() {
    Diff::new(entry!(
        0x00ee_5eff,
        io2::crt_get_string_type_w(u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 3, 0xffff_ffff, 0xffff_fffe, 0x8000_0000]),
        Input::Flag,
        Input::Of(LOCALE_KINDS),
    ])
    .setup(|e, case| {
        let locale = io2_world(e, case.word(2));
        e.mem.set_u16(SHORT_TEXT, 0x3a9);
        put_choice(e, &[0, 0, 0, 0, 0, case.word(1)]);
        vec![
            locale,
            1,
            SHORT_TEXT,
            case.word(0),
            OUT + 0x180,
            1252,
            0x409,
        ]
    })
    .run()
    .assert_same();
}

/// `___crtLCMapStringW`: lengths 0, within the text, at and past its end, -1 and negative; a text
/// ending early and one without an end in reach; each locale.
#[test]
fn crt_lcmap_string_w() {
    Diff::new(entry!(
        0x00ee_4774,
        io2::crt_lcmap_string_w(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[SHORT_TEXT, LONG_TEXT]),
        Input::Of(&[0, 1, 2, 3, 4, 8, 0xffff_ffff, 0x8000_0000]),
        Input::Of(LOCALE_KINDS),
    ])
    .setup(|e, case| {
        let locale = io2_world(e, case.word(2));
        for (i, c) in (0u32..).zip(b"AbC\0xyz\0") {
            e.mem.set_u16(SHORT_TEXT + 2 * i, u16::from(*c));
        }
        for (i, c) in (0u32..).zip(b"ABCDEFGHI\0") {
            e.mem.set_u16(LONG_TEXT + 2 * i, u16::from(*c));
        }
        vec![
            locale,
            0x409,
            0x200,
            case.word(0),
            case.word(1),
            OUT + 0x180,
            0x20,
            0,
        ]
    })
    .run()
    .assert_same();
}
