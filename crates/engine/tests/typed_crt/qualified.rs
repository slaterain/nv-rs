//! The locale-name search and the number-to-text pair (`engine_typed::crt::qualified`), each against
//! its translation.
//!
//! The locales are the test's own ([`LOCALES`]), answered by a `GetLocaleInfoA` that fails for the
//! `LCTYPE` the case names; `EnumSystemLocalesA` calls the callback it is given by address with
//! each of [`ENUMERATED`] (one an unknown `LCID`) until it answers 0. The name tables, the default
//! countries and the texts the search compares with are written where the exe has them. What stands
//! in, besides the family's [`world`], each logging its words: those two, `GetACP`,
//! `GetUserDefaultLCID`, `IsValidCodePage` (all but 437) and `IsValidLocale` (all but Spanish);
//! where the code page's number or the copy is reached, `atol` and `strcpy_s` too, by address
//! ([`number_and_copy`]). `_getptd`, `errno`, the invalid-parameter report and the string routines
//! run as the family's; the search state is the world's thread block's.

use super::*;
use engine_typed::crt::qualified;

/// This file's page: the control words, the texts, the tables' names and the `LC_STRINGS` and
/// `LC_ID` the search reads and fills.
const OWN: u32 = 0x050f_0000;
/// The `LCTYPE` `GetLocaleInfoA` fails for (0 none), what `GetUserDefaultLCID` and `strcpy_s`
/// answer.
const FAIL_KIND: u32 = OWN;
const USER_LCID: u32 = OWN + 4;
const COPY_ANSWER: u32 = OWN + 8;
/// The texts a case points at, 0x40 bytes each.
const TEXTS: u32 = OWN + 0x100;
/// The tables' names, 0x20 bytes each.
const NAMES: u32 = OWN + 0x800;
/// `___get_qualified_locale`'s input `LC_STRINGS`, `LC_ID` and output `LC_STRINGS`.
const INPUT: u32 = OWN + 0x1400;
const ID: u32 = OWN + 0x1500;
const OUTPUT: u32 = OWN + 0x1600;
/// The search state: the world's thread block's `_setloc_struct`.
const STATE: u32 = PTD + 0x9c;

/// The language and country name tables, the default countries and the texts.
const LANGUAGE_TABLE: u32 = 0x010f_e608;
const COUNTRY_TABLE: u32 = 0x010f_e810;
const DEFAULT_COUNTRIES: u32 = 0x010f_e8c8;

/// The test's locales: `LCID`, English language name and abbreviation, English country name and
/// abbreviation, ANSI and OEM code pages.
const LOCALES: &[(u32, &str, &str, &str, &str, &str, &str)] = &[
    (
        0x0409,
        "English",
        "ENU",
        "United States",
        "USA",
        "1252",
        "437",
    ),
    (
        0x0809,
        "English",
        "ENG",
        "United Kingdom",
        "GBR",
        "1252",
        "850",
    ),
    (0x0c0a, "Spanish", "ESN", "Spain", "ESP", "1252", "850"),
    (0x0814, "Norwegian", "NON", "Norway", "NOR", "0", "865"),
    (0x0416, "Portuguese", "PTB", "Brazil", "BRA", "65001", "850"),
];

/// The locales `EnumSystemLocalesA` offers, as their texts: one unknown among them.
const ENUMERATED: &[&str] = &[
    "00000409", "00000809", "00001234", "00000c0a", "00000814", "00000416",
];

/// The default countries' `LANGID`s.
const DEFAULTS: [u16; 10] = [
    0x0409, 0x0c0a, 0x0416, 0x0407, 0x040c, 0x0410, 0x0411, 0x0412, 0x0413, 0x041d,
];

/// The name tables' entries that matter (the rest are names sorted after them).
const LANGUAGE_NAMES: &[(&str, &str)] = &[
    ("american", "ENU"),
    ("english-uk", "ENG"),
    ("norwegian-nynorsk", "NON"),
    ("spanish", "ESN"),
];
const COUNTRY_NAMES: &[(&str, &str)] = &[
    ("america", "USA"),
    ("britain", "GBR"),
    ("great britain", "GBR"),
    ("spain", "ESP"),
];

/// `text` and its terminator at `at`.
fn put(e: &mut Engine, at: u32, text: &str) -> u32 {
    e.mem.write(at, text.as_bytes());
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// A text of the case in its slot.
fn text(e: &mut Engine, slot: u32, text: &str) -> u32 {
    put(e, TEXTS + 0x40 * slot, text)
}

/// A name table at `at` with `count` entries: `named`, then names sorted after them.
fn table(e: &mut Engine, at: u32, count: u32, named: &[(&str, &str)], first_name: u32) {
    for i in 0..count {
        let name_at = NAMES + 0x20 * (first_name + i);
        let (name, short) = named
            .get(i as usize)
            .map_or((format!("zz{i:02}"), "ZZZ".to_string()), |(n, s)| {
                (n.to_string(), s.to_string())
            });
        put(e, name_at, &name);
        e.mem.set_u32(at + 8 * i, name_at);
        put(e, at + 8 * i + 4, &short);
    }
}

/// What `GetLocaleInfoA` answers for a locale and an `LCTYPE`.
fn locale_info(lcid: u32, kind: u32) -> Option<String> {
    if kind == 1 {
        return [9, 0xa, 0x14, 0x16]
            .contains(&(lcid & 0x3ff))
            .then(|| format!("{lcid:04x}"));
    }
    let l = LOCALES.iter().find(|l| l.0 == lcid)?;
    Some(
        match kind {
            0x1001 => l.1,
            3 => l.2,
            0x1002 => l.3,
            7 => l.4,
            0x1004 => l.5,
            0xb => l.6,
            _ => return None,
        }
        .to_string(),
    )
}

/// The family's world, this file's pages, the tables and texts the exe has, and the stand-ins.
fn locale_world(e: &mut Engine) {
    world(e);
    e.map(OWN, 0x2000);
    e.map(0x010f_e000, 0x1000);
    e.map(0x0102_0000, 0x1000);
    table(e, LANGUAGE_TABLE, 0x41, LANGUAGE_NAMES, 0);
    table(e, COUNTRY_TABLE, 0x17, COUNTRY_NAMES, 0x41);
    for (i, id) in DEFAULTS.iter().enumerate() {
        e.mem.set_u16(DEFAULT_COUNTRIES + 2 * i as u32, *id);
    }
    put(e, 0x010f_e8dc, "OCP");
    put(e, 0x010f_e8e0, "ACP");
    put(e, 0x010f_e8e4, "norwegian-nynorsk");
    put(e, 0x0102_0760, "0");
    for (i, t) in ENUMERATED.iter().enumerate() {
        text(e, 0x10 + i as u32, t);
    }
    e.register(0x00fd_f268, |e, a| {
        log(e, 0xf268, a[0]);
        log(e, 0xf268, a[1]);
        let answer = locale_info(a[0], a[1]).filter(|_| a[1] != e.mem.u32(FAIL_KIND));
        let Some(answer) = answer else {
            return ret(0);
        };
        let bytes = &answer.as_bytes()[..answer.len().min((a[3] as usize).saturating_sub(1))];
        e.mem.write(a[2], bytes);
        e.mem.set_u8(a[2] + bytes.len() as u32, 0);
        ret(bytes.len() as u32 + 1)
    });
    e.register(0x00fd_f25c, |e, a| {
        log(e, 0xf25c, a[0]);
        log(e, 0xf25c, a[1]);
        for i in 0..ENUMERATED.len() as u32 {
            if e.call(a[0], &[TEXTS + 0x40 * (0x10 + i)]).u32() == 0 {
                break;
            }
        }
        ret(1)
    });
    e.register(0x00fd_f1e4, |e, _| {
        log(e, 0xf1e4, 0);
        ret(1252)
    });
    e.register(0x00fd_f264, |e, _| {
        log(e, 0xf264, 0);
        ret(e.mem.u32(USER_LCID))
    });
    e.register(0x00fd_f1f0, |e, a| {
        log(e, 0xf1f0, a[0]);
        ret(u32::from(a[0] != 437))
    });
    e.register(0x00fd_f238, |e, a| {
        log(e, 0xf238, a[0]);
        log(e, 0xf238, a[1]);
        ret(u32::from(a[0] != 0x0c0a))
    });
}

/// `atol` (decimal digits) and `strcpy_s` (answering [`COPY_ANSWER`]) standing in. They are the
/// family's, so the tests that stand them in go by address.
fn number_and_copy(e: &mut Engine) {
    e.register(0x00ec_a6bd, |e, a| {
        log(e, 0xa6bd, a[0]);
        let mut value = 0u32;
        let mut at = a[0];
        while e.mem.u8(at).is_ascii_digit() {
            value = value
                .wrapping_mul(10)
                .wrapping_add(u32::from(e.mem.u8(at) - b'0'));
            at += 1;
        }
        ret(value)
    });
    e.register(0x00ec_65a6, |e, a| {
        for w in a {
            log(e, 0x65a6, *w);
        }
        ret(e.mem.u32(COPY_ANSWER))
    });
}

/// The leading ASCII letters of a text.
fn primary_len(text: &str) -> u32 {
    text.bytes().take_while(u8::is_ascii_alphabetic).count() as u32
}

/// The search state over a language and a country text (either may be empty), as the lookups set
/// it: abbreviations of three letters, the primary length (2 for an abbreviation), the flags given.
fn search_state(e: &mut Engine, language: &str, country: &str, flags: u32) {
    let language_at = text(e, 0, language);
    let country_at = text(e, 1, country);
    let short = u32::from(language.len() == 3);
    e.mem.set_u32(STATE, language_at);
    e.mem.set_u32(STATE + 4, country_at);
    e.mem.set_u32(STATE + 8, flags);
    e.mem.set_u32(
        STATE + 0xc,
        if short == 1 { 2 } else { primary_len(language) },
    );
    e.mem.set_u32(STATE + 0x10, short);
    e.mem.set_u32(STATE + 0x14, u32::from(country.len() == 3));
}

/// The language and country texts the searches are given: matching a locale's names or
/// abbreviations, the language in part only, the country unknown, no language, and a language with
/// no primary length.
const PAIRS: &[(&str, &str)] = &[
    ("English", "United States"),
    ("ENU", "USA"),
    ("Eng", "United Kingdom"),
    ("English", "United Kingdom"),
    ("Spanish", "Atlantis"),
    ("Norw3gian", "NOR"),
    ("Portuguese", "Brazil"),
    ("Eng", "Atlantis"),
    ("ENG", "GBR"),
    ("", "USA"),
    ("3n", "USA"),
];

/// The language texts the language-only searches are given.
const LANGUAGES: &[&str] = &[
    "English",
    "ENU",
    "Eng",
    "Spanish",
    "Norw3gian",
    "Portuguese",
    "3n",
    "",
];

const PAIR: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const LANGUAGE: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
const LOCALE: &[u32] = &[0, 1, 2, 3, 4, 5];

/// No target, no room, room for only a sign, every radix from below 2 to above 36, negative or not,
/// and values that don't fit.
#[test]
fn xtoa_s() {
    Diff::new(entry!(0x00ed_0e10, qualified::xtoa_s(u32, u32, u32, u32, u32) -> u32))
        .common()
        .max_cases(400)
        .inputs(&[
            Input::Of(&[0x1234, 0, 7, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[OUT, 0]),
            Input::Of(&[0x21, 0, 1, 2, 3, 5]),
            Input::Of(&[10, 0, 2, 16, 36, 37]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// Negative values in radix 10 and in others.
#[test]
fn itoa_s() {
    Diff::new(entry!(0x00ed_0eed, qualified::itoa_s(u32, u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 5, 0xffff_fff6, 0x8000_0000]),
            Input::Of(&[OUT]),
            Input::Of(&[0x10, 2, 3]),
            Input::Of(&[10, 2, 16]),
        ])
        .setup(|e, case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// Both tables, cut short or with no entries, and names found, not found, before and after every
/// entry.
#[test]
fn translate_name() {
    Diff::new(entry!(0x00ee_0a3d, qualified::translate_name(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[LANGUAGE_TABLE, COUNTRY_TABLE]),
            Input::Of(&[0x40, 0x16, 2, 0, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .setup(|e, case| {
            locale_world(e);
            let names = [
                "american",
                "SPANISH",
                "britain",
                "zz05",
                "a",
                "zzzz",
                "english-uk",
            ];
            let name = text(e, 0, names[case.word(2) as usize]);
            let slot = TEXTS + 0x3c0;
            e.mem.set_u32(slot, name);
            vec![case.word(0), case.word(1), slot]
        })
        .run()
        .assert_same();
}

/// No text, an empty one, `ACP`, `OCP` and a number, for a locale whose code pages are known, one
/// whose ANSI page is 0, and an unknown one, each with the lookups failing or not.
#[test]
fn process_code_page() {
    Diff::new(entry!(0x00ee_0a9f, qualified::process_code_page(u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x0409, 0x0814, 0x1234]),
            Input::Of(&[0, 0x1004, 0xb]),
        ])
        .setup(|e, case| {
            locale_world(e);
            number_and_copy(e);
            e.mem.set_u32(FAIL_KIND, case.word(2));
            e.mem.set_u32(STATE + 0x1c, case.word(1));
            let code_page = match case.word(0) {
                0 => 0,
                i => text(e, 0, ["", "ACP", "OCP", "437"][i as usize - 1]),
            };
            vec![code_page, STATE]
        })
        .run()
        .assert_same();
}

/// Default countries, others, and a high word that doesn't count.
#[test]
fn test_default_country() {
    Diff::new(entry!(0x00ee_0b43, qualified::test_default_country(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[
            0x0409, 0x0809, 0x1_0409, 0x041d, 0, 0x0c0a, 0x0814,
        ])])
        .setup(|e, case| {
            locale_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// Digits, both cases of `a` to `f`, other bytes and an empty text.
#[test]
fn lcid_from_hex_string() {
    Diff::new(entry!(0x00ee_0b67, qualified::lcid_from_hex_string(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            locale_world(e);
            let texts = [
                "409",
                "0C0A",
                "abcdef",
                "ABCDEF",
                "xyz!",
                "",
                "00000814",
                "g@`G\u{7f}",
            ];
            vec![text(e, 0, texts[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// Letters of both cases, the bytes around them, and none.
#[test]
fn get_primary_len() {
    Diff::new(entry!(0x00ee_0b9b, qualified::get_primary_len(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            locale_world(e);
            let texts = ["English", "En-us", "Z@[`az{", "", "3n", "abcXYZ1"];
            vec![text(e, 0, texts[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// Each locale against each country text (as a name or an abbreviation), found before or not, with
/// the name's lookup failing or not.
#[test]
fn country_enum_proc() {
    Diff::new(entry!(0x00ee_0bb6, qualified::country_enum_proc(u32) -> u32))
        .common()
        .max_cases(500)
        .inputs(&[
            Input::Of(LOCALE),
            Input::Of(PAIR),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 0x1002, 7]),
        ])
        .setup(|e, case| {
            locale_world(e);
            let (language, country) = PAIRS[case.word(1) as usize];
            search_state(e, language, country, case.word(2));
            e.mem.set_u32(FAIL_KIND, case.word(3));
            vec![TEXTS + 0x40 * (0x10 + case.word(0))]
        })
        .run()
        .assert_same();
}

/// Each `LCID`, with and without the primary-length check, for each language text, the default
/// language's lookup failing or not.
#[test]
fn test_default_language() {
    Diff::new(entry!(
        0x00ee_0c4e,
        qualified::test_default_language(u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0x0409, 0x0809, 0x0814, 0x1234]),
        Input::Flag,
        Input::Of(LANGUAGE),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        locale_world(e);
        search_state(e, LANGUAGES[case.word(2) as usize], "", 0);
        e.mem.set_u32(FAIL_KIND, case.word(3));
        vec![STATE, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// Each locale against each language and country pair, from each state of the flags, with the
/// country name's, the language name's or the default language's lookup failing.
#[test]
fn lang_country_enum_proc() {
    Diff::new(entry!(0x00ee_0cc2, qualified::lang_country_enum_proc(u32) -> u32))
        .common()
        .max_cases(1100)
        .inputs(&[
            Input::Of(LOCALE),
            Input::Of(PAIR),
            Input::Of(&[0, 2, 1, 0x300]),
            Input::Of(&[0, 0x1001, 1, 7]),
        ])
        .setup(|e, case| {
            locale_world(e);
            let (language, country) = PAIRS[case.word(1) as usize];
            search_state(e, language, country, case.word(2));
            e.mem.set_u32(FAIL_KIND, case.word(3));
            vec![TEXTS + 0x40 * (0x10 + case.word(0))]
        })
        .run()
        .assert_same();
}

/// Each locale against each language text, found before or not, with the name's or the default
/// language's lookup failing.
#[test]
fn language_enum_proc() {
    Diff::new(entry!(0x00ee_0e94, qualified::language_enum_proc(u32) -> u32))
        .common()
        .max_cases(400)
        .inputs(&[
            Input::Of(LOCALE),
            Input::Of(LANGUAGE),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 0x1001, 3, 1]),
        ])
        .setup(|e, case| {
            locale_world(e);
            search_state(e, LANGUAGES[case.word(1) as usize], "", case.word(2));
            e.mem.set_u32(FAIL_KIND, case.word(3));
            vec![TEXTS + 0x40 * (0x10 + case.word(0))]
        })
        .run()
        .assert_same();
}

/// Each language and country pair over every locale, with a lookup failing or not.
#[test]
fn get_lcid_from_lang_country() {
    Diff::new(entry!(
        0x00ee_0f55,
        qualified::get_lcid_from_lang_country(u32)
    ))
    .common()
    .inputs(&[Input::Of(PAIR), Input::Of(&[0, 0x1001, 1, 7])])
    .setup(|e, case| {
        locale_world(e);
        let (language, country) = PAIRS[case.word(0) as usize];
        search_state(e, language, country, 0x55);
        e.mem.set_u32(STATE + 0x18, 0x77);
        e.mem.set_u32(FAIL_KIND, case.word(1));
        vec![STATE]
    })
    .run()
    .assert_same();
}

/// Each language text over every locale, with a lookup failing or not.
#[test]
fn get_lcid_from_language() {
    Diff::new(entry!(0x00ee_0fbc, qualified::get_lcid_from_language(u32)))
        .common()
        .inputs(&[Input::Of(LANGUAGE), Input::Of(&[0, 0x1001, 3, 1])])
        .setup(|e, case| {
            locale_world(e);
            search_state(e, LANGUAGES[case.word(0) as usize], "", 0x55);
            e.mem.set_u32(FAIL_KIND, case.word(1));
            vec![STATE]
        })
        .run()
        .assert_same();
}

/// No input (the user's default, English or Norwegian-Nynorsk), and inputs with each language text
/// (a locale's name, a table's name, an abbreviation, an unknown one, none), each country text, and
/// each code-page text (UTF-8 and an invalid page among them), with no `LC_ID`, no output, both,
/// and `strcpy_s` failing, and with the language's or the country's English name failing.
#[test]
fn get_qualified_locale() {
    Diff::new(entry!(
        0x00ee_0ff8,
        qualified::get_qualified_locale(u32, u32, u32) -> u32
    ))
    .by_address()
    .max_cases(700)
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[2, 0, 1, 3]),
        Input::Of(&[0x0409, 0x0814]),
        Input::Of(&[0, 0x1001, 0x1002]),
    ])
    .setup(|e, case| {
        locale_world(e);
        number_and_copy(e);
        e.mem.set_u32(FAIL_KIND, case.word(6));
        let languages = [
            "",
            "English",
            "american",
            "norwegian-nynorsk",
            "spanish",
            "Klingon",
            "ENU",
        ];
        let countries = [
            "",
            "United States",
            "america",
            "britain",
            "Norway",
            "Atlantis",
        ];
        let code_pages = ["", "ACP", "OCP", "437", "65001", "850"];
        put(e, INPUT, languages[case.word(1) as usize]);
        put(e, INPUT + 0x40, countries[case.word(2) as usize]);
        put(e, INPUT + 0x80, code_pages[case.word(3) as usize]);
        e.mem.set_u32(USER_LCID, case.word(5));
        e.mem
            .set_u32(COPY_ANSWER, u32::from(case.word(4) == 3) * 0x22);
        let input = if case.word(0) == 0 { 0 } else { INPUT };
        let (id, output) = match case.word(4) {
            0 => (0, 0),
            1 => (ID, 0),
            _ => (ID, OUTPUT),
        };
        vec![input, id, output]
    })
    .run()
    .assert_same();
}
