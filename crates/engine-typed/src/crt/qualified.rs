//! The locale-name search of the translation's `units/crt/qualified.rs` (batch core-012, LIBCMT's
//! `getqloc.c` and `xtoa.c` of MSVC 2008): `___get_qualified_locale` and its helpers
//! (`TranslateName`, `ProcessCodePage`, `TestDefaultCountry`, `LcidFromHexString`, `GetPrimaryLen`,
//! `TestDefaultLanguage`, `GetLcidFromLangCountry`, `GetLcidFromLanguage`), the three callbacks it
//! hands `EnumSystemLocalesA` (`CountryEnumProc`, `LangCountryEnumProc`, `LanguageEnumProc`), and the
//! number-to-text pair `xtoa_s` and `_itoa_s`.
//!
//! The search state is the thread's `_setloc_struct` (`_getptd` + 0x9c): the language text (+0x0),
//! the country text (+0x4), the flags (+0x8: 0x4 found, 0x1 and 0x2 partial country matches, 0x100
//! and 0x200 the language and country agree), the primary length (+0xc), whether the language and
//! country texts are three-letter abbreviations (+0x10, +0x14), and the language and country
//! `LCID`s (+0x18, +0x1c).
//!
//! Several helpers take registers: their register inputs come first, in the order the entry
//! documents, then the stack words. The callbacks keep their exe addresses as the values
//! `EnumSystemLocalesA` is given, so the system calls them by address. The `/GS` stack cookie check
//! of the callbacks, `ProcessCodePage` and `TestDefaultLanguage` is left out, as in the
//! translations: nothing here writes past a buffer. The KERNEL32 imports and `__invoke_watson` are
//! called by address; `_getptd`, `errno`, the invalid-parameter report, `atol`'s body, `strcpy_s`
//! and the string routines are this family's.

use super::{low_byte, low_half, math, runtime, signed, string, threads, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The KERNEL32 import slots: `GetLocaleInfoA` (`00fdf268`), `GetACP` (`00fdf1e4`),
/// `EnumSystemLocalesA` (`00fdf25c`), `GetUserDefaultLCID` (`00fdf264`), `IsValidCodePage`
/// (`00fdf1f0`) and `IsValidLocale` (`00fdf238`).
const GET_LOCALE_INFO_A: u32 = 0x00fd_f268;
const GET_ACP: u32 = 0x00fd_f1e4;
const ENUM_SYSTEM_LOCALES_A: u32 = 0x00fd_f25c;
const GET_USER_DEFAULT_LCID: u32 = 0x00fd_f264;
const IS_VALID_CODE_PAGE: u32 = 0x00fd_f1f0;
const IS_VALID_LOCALE: u32 = 0x00fd_f238;
/// `__invoke_watson` (`00ec7b08`), cdecl.
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// The callbacks, as `EnumSystemLocalesA` is given them.
const COUNTRY_ENUM_PROC: u32 = 0x00ee_0bb6;
const LANG_COUNTRY_ENUM_PROC: u32 = 0x00ee_0cc2;
const LANGUAGE_ENUM_PROC: u32 = 0x00ee_0e94;
/// The country-name table (`010fe810`, highest index 0x16) and language-name table (`010fe608`,
/// highest index 0x40), eight bytes an entry: the name, then a four-byte abbreviation.
const COUNTRY_TABLE: u32 = 0x010f_e810;
const LANGUAGE_TABLE: u32 = 0x010f_e608;
/// The ten default-country `LANGID`s (`010fe8c8`).
const DEFAULT_COUNTRIES: u32 = 0x010f_e8c8;
/// The texts `"ACP"` (`010fe8e0`) and `"OCP"` (`010fe8dc`), Norwegian-Nynorsk's language name
/// (`010fe8e4`) and the code-page text `ProcessCodePage` compares a default ANSI code page with
/// (`01020760`).
const ACP_TEXT: u32 = 0x010f_e8e0;
const OCP_TEXT: u32 = 0x010f_e8dc;
const NYNORSK_TEXT: u32 = 0x010f_e8e4;
const ZERO_CODE_PAGE_TEXT: u32 = 0x0102_0760;
/// `errno`'s `EINVAL` and `ERANGE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;

/// The thread's search state (`_getptd() + 0x9c`).
fn setloc(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e)).wrapping_add(0x9c)
}

/// `GetLocaleInfoA(lcid, kind, buffer, size)`.
fn get_locale_info(e: &mut Engine, lcid: u32, kind: u32, buffer: u32, size: u32) -> u32 {
    e.call(GET_LOCALE_INFO_A, &args![lcid, kind, buffer, size])
        .u32()
}

/// `errno` set to `code` and the invalid-parameter report with five zeros; answers `code`.
fn report(e: &mut Engine, code: u32) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    code
}

/// `_stricmp` (`00ec68e4`).
fn stricmp(e: &mut Engine, a: u32, b: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_68e4, string::stricmp(e, a, b))
}

/// `strlen` (`00ec6130`).
fn strlen(e: &mut Engine, text: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text))
}

/// `strcmp` (`00ec6da0`).
fn strcmp(e: &mut Engine, a: u32, b: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, a, b))
}

// Typed from 00ed0e10
/// `xtoa_s`, `EAX` the value and `ECX` the target, then the size, the radix and whether the value
/// is negative (`RET 0xc`). A null target or a size of 0 is `EINVAL`, reported and answered. The
/// target is emptied; a size not above the room for a sign and one digit is `ERANGE`, a radix
/// outside 2..36 `EINVAL`. A negative value gets `-` and is negated; the digits (`a` on above 9)
/// are written lowest first while the value is above 0 and the count below the size, then
/// reversed. Running out of room empties the target again and is `ERANGE`; otherwise 0.
pub fn xtoa_s(
    e: &mut Engine,
    value: u32,
    target: u32,
    size: u32,
    radix: u32,
    negative: u32,
) -> u32 {
    if target == 0 || size == 0 {
        return report(e, EINVAL);
    }
    e.mem.set_u8(target, 0);
    if size <= u32::from(negative != 0) + 1 {
        return report(e, ERANGE);
    }
    if radix.wrapping_sub(2) > 0x22 {
        return report(e, EINVAL);
    }
    let mut count = 0u32;
    let mut at = target;
    let mut value = value;
    if negative != 0 {
        e.mem.set_u8(target, b'-');
        at = target.wrapping_add(1);
        count = 1;
        value = value.wrapping_neg();
    }
    let first = at;
    loop {
        let digit = low_byte(value % radix);
        value /= radix;
        e.mem
            .set_u8(at, digit.wrapping_add(if digit > 9 { 0x57 } else { 0x30 }));
        at = at.wrapping_add(1);
        count += 1;
        if value == 0 || count >= size {
            break;
        }
    }
    if count >= size {
        e.mem.set_u8(target, 0);
        return report(e, ERANGE);
    }
    e.mem.set_u8(at, 0);
    let (mut low, mut high) = (first, at.wrapping_sub(1));
    loop {
        let a = e.mem.u8(low);
        let b = e.mem.u8(high);
        e.mem.set_u8(high, a);
        high = high.wrapping_sub(1);
        e.mem.set_u8(low, b);
        low = low.wrapping_add(1);
        if low >= high {
            break;
        }
    }
    0
}

// Typed from 00ed0eed
/// `_itoa_s`, cdecl: value, target, size, radix. A negative value in radix 10 is written with its
/// sign (`xtoa_s` with the flag set); everything else as unsigned.
pub fn itoa_s(e: &mut Engine, value: u32, target: u32, size: u32, radix: u32) -> u32 {
    let negative = u32::from(radix == 10 && signed(value) < 0);
    typed_call!(
        FAMILY,
        0x00ed_0e10,
        xtoa_s(e, value, target, size, radix, negative)
    )
}

// Typed from 00ee0a3d
/// `TranslateName`, cdecl: a sorted table of (name, four-byte abbreviation) entries, its highest
/// index, and the address of a text pointer. A binary search (`_stricmp` of the text against each
/// middle name, the middle halved toward zero) that on a match points the text at the entry's
/// abbreviation and answers 1; no match (or a negative highest index) answers 0.
pub fn translate_name(e: &mut Engine, table: u32, high: u32, name: u32) -> u32 {
    let mut low = 0i32;
    let mut high = signed(high);
    if high < 0 {
        return 0;
    }
    loop {
        let middle = high.wrapping_add(low) / 2;
        let entry = table.wrapping_add(unsigned(middle).wrapping_mul(8));
        let text = e.mem.u32(name);
        let label = e.mem.u32(entry);
        let order = stricmp(e, text, label);
        if order == 0 {
            e.mem.set_u32(name, entry.wrapping_add(4));
            return 1;
        }
        if order < 0 {
            high = middle.wrapping_sub(1);
        } else {
            low = middle.wrapping_add(1);
        }
        if low > high {
            return 0;
        }
    }
}

// Typed from 00ee0a9f
/// `ProcessCodePage`, `ECX` the code-page text and `EDI` the search state. No text, an empty one
/// or `"ACP"`: the country `LCID`'s default ANSI code page (`GetLocaleInfoA` 0x1004 into eight
/// bytes; failing answers 0), or `GetACP` when that text equals `01020760`'s. `"OCP"`: the default
/// OEM code page (0xb, the same way). Any other text is the number itself. The text is converted
/// with `atol`'s body.
pub fn process_code_page(e: &mut Engine, text: u32, state: u32) -> u32 {
    e.with_stack(8, |e, buffer| {
        let buffer = buffer.addr();
        let country = e.mem.u32(state.wrapping_add(0x1c));
        let ansi = text == 0 || e.mem.u8(text) == 0 || strcmp(e, text, ACP_TEXT) == 0;
        let number = if ansi {
            if get_locale_info(e, country, 0x1004, buffer, 8) == 0 {
                return 0;
            }
            if strcmp(e, buffer, ZERO_CODE_PAGE_TEXT) == 0 {
                return e.call(GET_ACP, &args![]).u32();
            }
            buffer
        } else if strcmp(e, text, OCP_TEXT) == 0 {
            if get_locale_info(e, country, 0xb, buffer, 8) == 0 {
                return 0;
            }
            buffer
        } else {
            text
        };
        let value: i32 = typed_call!(
            FAMILY,
            0x00ec_a6bd,
            super::str2::atol_body(e, Ptr::new(number))
        );
        unsigned(value)
    })
}

// Typed from 00ee0b43
/// `TestDefaultCountry`, cdecl, an `LCID`: 0 when its low word is one of the ten default-country
/// `LANGID`s (`010fe8c8`), 1 otherwise.
pub fn test_default_country(e: &mut Engine, lcid: u32) -> u32 {
    let word = low_half(lcid);
    let listed = (0..10u32).any(|i| e.mem.u16(DEFAULT_COUNTRIES + 2 * i) == word);
    u32::from(!listed)
}

// Typed from 00ee0b67
/// `LcidFromHexString`, `EDX` the text: its hexadecimal digits accumulated four bits at a time.
/// `a`-`f` and `A`-`F` are moved next to the decimal digits; every other byte is taken as one too,
/// sign-extended, less `'0'`.
pub fn lcid_from_hex_string(e: &mut Engine, text: u32) -> u32 {
    let mut value = 0u32;
    let mut at = text;
    loop {
        let mut byte = e.mem.u8(at);
        if byte == 0 {
            return value;
        }
        at = at.wrapping_add(1);
        if byte.wrapping_sub(b'a') <= 5 {
            byte = byte.wrapping_add(0xd9);
        } else if byte.wrapping_sub(b'A') <= 5 {
            byte = byte.wrapping_add(0xf9);
        }
        let digit = unsigned(i32::from(i8::from_ne_bytes([byte])));
        value = (value << 4).wrapping_add(digit).wrapping_sub(0x30);
    }
}

// Typed from 00ee0b9b
/// `GetPrimaryLen`, `EDX` the text: the number of leading ASCII letters (an upper-case letter
/// compared as a signed byte).
pub fn get_primary_len(e: &mut Engine, text: u32) -> u32 {
    let mut count = 0u32;
    loop {
        let byte = e.mem.u8(text.wrapping_add(count));
        let upper = (0x41..=0x5a).contains(&i8::from_ne_bytes([byte]));
        if !upper && byte.wrapping_sub(b'a') > 0x19 {
            return count;
        }
        count += 1;
    }
}

/// The `LCTYPE` of a name: `short` (the abbreviation) when `abbreviated` is set, else `long`.
fn name_kind(abbreviated: u32, short: u32, long: u32) -> u32 {
    if abbreviated != 0 {
        short
    } else {
        long
    }
}

/// The callbacks' answer: go on enumerating while "found" (0x4) is clear.
fn keep_going(e: &Engine, state: u32) -> u32 {
    !(e.mem.u32(state.wrapping_add(8)) >> 2) & 1
}

/// A flag set in the state's flags.
fn set_flags(e: &mut Engine, state: u32, bits: u32) {
    let at = state.wrapping_add(8);
    let flags = e.mem.u32(at);
    e.mem.set_u32(at, flags | bits);
}

/// The search state and the `LCID` of a callback's hexadecimal text.
fn callback_start(e: &mut Engine, text: u32) -> (u32, u32) {
    let state = setloc(e);
    let lcid = typed_call!(FAMILY, 0x00ee_0b67, lcid_from_hex_string(e, text));
    (state, lcid)
}

// Typed from 00ee0bb6
/// `CountryEnumProc`, stdcall, a locale's hexadecimal `LCID` text. Its country name (abbreviated (7)
/// or in English (0x1002), as the country text is, into 0x78 bytes) failing clears the flags and
/// answers 1. A name equal to the country text (`_stricmp`) of a country that is not a default one
/// sets "found" and both `LCID`s. Answers whether to go on.
pub fn country_enum_proc(e: &mut Engine, text: u32) -> u32 {
    let (state, lcid) = callback_start(e, text);
    e.with_stack(0x78, |e, buffer| {
        let buffer = buffer.addr();
        let kind = name_kind(e.mem.u32(state.wrapping_add(0x14)), 7, 0x1002);
        if get_locale_info(e, lcid, kind, buffer, 0x78) == 0 {
            e.mem.set_u32(state.wrapping_add(8), 0);
            return 1;
        }
        let country = e.mem.u32(state.wrapping_add(4));
        if stricmp(e, country, buffer) == 0
            && typed_call!(FAMILY, 0x00ee_0b43, test_default_country(e, lcid)) != 0
        {
            set_flags(e, state, 4);
            e.mem.set_u32(state.wrapping_add(0x1c), lcid);
            e.mem.set_u32(state.wrapping_add(0x18), lcid);
        }
        keep_going(e, state)
    })
}

// Typed from 00ee0c4e
/// `TestDefaultLanguage`, `ECX` the search state, then an `LCID` and whether to check the primary
/// length. The `LANGID` text of the `LCID`'s primary language with sublanguage 1 (`GetLocaleInfoA`,
/// `LOCALE_ILANGUAGE`; failing answers 0) naming this `LCID` answers 1, and so does no check.
/// Otherwise 0 when the language text is all letters (`GetPrimaryLen` equal to `strlen`), else 1.
pub fn test_default_language(e: &mut Engine, state: u32, lcid: u32, check_primary: u32) -> u32 {
    e.with_stack(0x78, |e, buffer| {
        let buffer = buffer.addr();
        let primary = (lcid & 0x3ff) | 0x400;
        if get_locale_info(e, primary, 1, buffer, 0x78) == 0 {
            return 0;
        }
        let named = typed_call!(FAMILY, 0x00ee_0b67, lcid_from_hex_string(e, buffer));
        if lcid == named || check_primary == 0 {
            return 1;
        }
        let language = e.mem.u32(state);
        let letters = typed_call!(FAMILY, 0x00ee_0b9b, get_primary_len(e, language));
        u32::from(letters != strlen(e, language))
    })
}

/// `TestDefaultLanguage` (`00ee0c4e`) on the state, an `LCID` and the check.
fn default_language(e: &mut Engine, state: u32, lcid: u32, check: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00ee_0c4e,
        test_default_language(e, state, lcid, check)
    ) != 0
}

// Typed from 00ee0cc2
/// `LangCountryEnumProc`, stdcall, a locale's hexadecimal `LCID` text. A failing `GetLocaleInfoA`
/// anywhere clears the flags and answers 1. When the locale's country name matches: a matching
/// language name sets 0x304 and both `LCID`s; otherwise, without 0x2, a primary-length match
/// (`_strnicmp`) sets 0x2 and the country `LCID` (and the language one when the text is exactly that
/// long); otherwise, without 0x1, a country that is not a default one sets 0x1 and the country
/// `LCID`. Then, unless 0x100 and 0x200 are both set, a matching language name sets 0x200 and, for
/// an abbreviation, a text with no primary length or not all letters, or one `TestDefaultLanguage`
/// (with the check) agrees on, 0x100 and the language `LCID` when there is none yet. A name that
/// doesn't match, for a text that is not an abbreviation and has a primary length, is compared
/// again (`_stricmp`) and, matching, tried with `TestDefaultLanguage` without the check. Answers
/// whether to go on.
pub fn lang_country_enum_proc(e: &mut Engine, text: u32) -> u32 {
    let (state, lcid) = callback_start(e, text);
    let flags_at = state.wrapping_add(8);
    e.with_stack(0x78, |e, buffer| {
        let buffer = buffer.addr();
        let kind = name_kind(e.mem.u32(state.wrapping_add(0x14)), 7, 0x1002);
        if get_locale_info(e, lcid, kind, buffer, 0x78) == 0 {
            e.mem.set_u32(flags_at, 0);
            return 1;
        }
        let country = e.mem.u32(state.wrapping_add(4));
        if stricmp(e, country, buffer) == 0 {
            let kind = name_kind(e.mem.u32(state.wrapping_add(0x10)), 3, 0x1001);
            if get_locale_info(e, lcid, kind, buffer, 0x78) == 0 {
                e.mem.set_u32(flags_at, 0);
                return 1;
            }
            let language = e.mem.u32(state);
            if stricmp(e, language, buffer) == 0 {
                set_flags(e, state, 0x304);
                e.mem.set_u32(state.wrapping_add(0x18), lcid);
                e.mem.set_u32(state.wrapping_add(0x1c), lcid);
            } else if e.mem.u8(flags_at) & 2 == 0 {
                let primary = e.mem.u32(state.wrapping_add(0xc));
                let partial = primary != 0
                    && typed_call!(
                        FAMILY,
                        0x00ec_7ec0,
                        string::strnicmp(e, language, buffer, primary)
                    ) == 0;
                if partial {
                    let language = e.mem.u32(state);
                    set_flags(e, state, 2);
                    e.mem.set_u32(state.wrapping_add(0x1c), lcid);
                    if strlen(e, language) == e.mem.u32(state.wrapping_add(0xc)) {
                        e.mem.set_u32(state.wrapping_add(0x18), lcid);
                    }
                } else {
                    let flags = e.mem.u32(flags_at);
                    if flags & 1 == 0
                        && typed_call!(FAMILY, 0x00ee_0b43, test_default_country(e, lcid)) != 0
                    {
                        e.mem.set_u32(flags_at, flags | 1);
                        e.mem.set_u32(state.wrapping_add(0x1c), lcid);
                    }
                }
            }
        }
        if e.mem.u32(flags_at) & 0x300 == 0x300 {
            return keep_going(e, state);
        }
        let kind = name_kind(e.mem.u32(state.wrapping_add(0x10)), 3, 0x1001);
        if get_locale_info(e, lcid, kind, buffer, 0x78) == 0 {
            e.mem.set_u32(flags_at, 0);
            return 1;
        }
        let language = e.mem.u32(state);
        let agrees = if stricmp(e, language, buffer) == 0 {
            set_flags(e, state, 0x200);
            if e.mem.u32(state.wrapping_add(0x10)) != 0 || e.mem.u32(state.wrapping_add(0xc)) == 0 {
                true
            } else {
                let language = e.mem.u32(state);
                strlen(e, language) != e.mem.u32(state.wrapping_add(0xc))
                    || default_language(e, state, lcid, 1)
            }
        } else {
            if e.mem.u32(state.wrapping_add(0x10)) != 0 || e.mem.u32(state.wrapping_add(0xc)) == 0 {
                return keep_going(e, state);
            }
            let language = e.mem.u32(state);
            if stricmp(e, language, buffer) != 0 {
                return keep_going(e, state);
            }
            default_language(e, state, lcid, 0)
        };
        if agrees {
            set_flags(e, state, 0x100);
            if e.mem.u32(state.wrapping_add(0x18)) == 0 {
                e.mem.set_u32(state.wrapping_add(0x18), lcid);
            }
        }
        keep_going(e, state)
    })
}

// Typed from 00ee0e94
/// `LanguageEnumProc`, stdcall, a locale's hexadecimal `LCID` text. Its language name (abbreviated
/// (3) or in English (0x1001)) failing clears the flags and answers 1. A matching name sets "found"
/// and both `LCID`s for an abbreviation, or when `TestDefaultLanguage` (with the check) agrees. A
/// name that doesn't match, for a text that is not an abbreviation and has a primary length, is
/// compared again (`_stricmp`) and, matching, tried with `TestDefaultLanguage` without the check.
/// Answers whether to go on.
pub fn language_enum_proc(e: &mut Engine, text: u32) -> u32 {
    let (state, lcid) = callback_start(e, text);
    e.with_stack(0x78, |e, buffer| {
        let buffer = buffer.addr();
        let kind = name_kind(e.mem.u32(state.wrapping_add(0x10)), 3, 0x1001);
        if get_locale_info(e, lcid, kind, buffer, 0x78) == 0 {
            e.mem.set_u32(state.wrapping_add(8), 0);
            return 1;
        }
        let language = e.mem.u32(state);
        let found = if stricmp(e, language, buffer) == 0 {
            e.mem.u32(state.wrapping_add(0x10)) != 0 || default_language(e, state, lcid, 1)
        } else {
            e.mem.u32(state.wrapping_add(0x10)) == 0
                && e.mem.u32(state.wrapping_add(0xc)) != 0
                && {
                    let language = e.mem.u32(state);
                    stricmp(e, language, buffer) == 0
                }
                && default_language(e, state, lcid, 0)
        };
        if found {
            set_flags(e, state, 4);
            e.mem.set_u32(state.wrapping_add(0x18), lcid);
            e.mem.set_u32(state.wrapping_add(0x1c), lcid);
        }
        keep_going(e, state)
    })
}

/// Whether the text at `at` is three bytes long (`strlen`).
fn three_letters(e: &mut Engine, at: u32) -> u32 {
    let text = e.mem.u32(at);
    u32::from(strlen(e, text) == 3)
}

/// The primary length a lookup searches with: 2 for an abbreviation, else `GetPrimaryLen` of the
/// language text.
fn primary_length(e: &mut Engine, state: u32) -> u32 {
    if e.mem.u32(state.wrapping_add(0x10)) != 0 {
        2
    } else {
        let language = e.mem.u32(state);
        typed_call!(FAMILY, 0x00ee_0b9b, get_primary_len(e, language))
    }
}

// Typed from 00ee0f55
/// `GetLcidFromLangCountry`, `ESI` the search state: whether the language and country texts are
/// abbreviations (`strlen` 3), no language `LCID` yet, the primary length, then `EnumSystemLocalesA`
/// with `LangCountryEnumProc` (`LCID_INSTALLED`). Unless 0x100, 0x200 and one of 0x7 are all set,
/// the flags are cleared.
pub fn get_lcid_from_lang_country(e: &mut Engine, state: u32) {
    let language = three_letters(e, state);
    e.mem.set_u32(state.wrapping_add(0x10), language);
    let country = three_letters(e, state.wrapping_add(4));
    e.mem.set_u32(state.wrapping_add(0x18), 0);
    e.mem.set_u32(state.wrapping_add(0x14), country);
    let primary = primary_length(e, state);
    e.mem.set_u32(state.wrapping_add(0xc), primary);
    e.call(ENUM_SYSTEM_LOCALES_A, &args![LANG_COUNTRY_ENUM_PROC, 1u32]);
    let flags = e.mem.u32(state.wrapping_add(8));
    if flags & 0x100 == 0 || flags & 0x200 == 0 || flags & 7 == 0 {
        e.mem.set_u32(state.wrapping_add(8), 0);
    }
}

// Typed from 00ee0fbc
/// `GetLcidFromLanguage`, `ESI` the search state: whether the language text is an abbreviation, the
/// primary length, then `EnumSystemLocalesA` with `LanguageEnumProc`; without "found" the flags are
/// cleared.
pub fn get_lcid_from_language(e: &mut Engine, state: u32) {
    let language = three_letters(e, state);
    e.mem.set_u32(state.wrapping_add(0x10), language);
    let primary = primary_length(e, state);
    e.mem.set_u32(state.wrapping_add(0xc), primary);
    e.call(ENUM_SYSTEM_LOCALES_A, &args![LANGUAGE_ENUM_PROC, 1u32]);
    if e.mem.u8(state.wrapping_add(8)) & 4 == 0 {
        e.mem.set_u32(state.wrapping_add(8), 0);
    }
}

/// Both `LCID`s from `GetUserDefaultLCID`.
fn user_default(e: &mut Engine, state: u32) {
    let lcid = e.call(GET_USER_DEFAULT_LCID, &args![]).u32();
    e.mem.set_u32(state.wrapping_add(0x18), lcid);
    e.mem.set_u32(state.wrapping_add(0x1c), lcid);
}

/// Whether the text the word at `slot` points at is there and not empty.
fn has_text(e: &Engine, slot: u32) -> bool {
    let text = e.mem.u32(slot);
    text != 0 && e.mem.u8(text) != 0
}

/// `GetLcidFromLangCountry` with a country text, else `GetLcidFromLanguage`.
fn lookup_language(e: &mut Engine, state: u32) {
    if has_text(e, state.wrapping_add(4)) {
        typed_call!(FAMILY, 0x00ee_0f55, get_lcid_from_lang_country(e, state));
    } else {
        typed_call!(FAMILY, 0x00ee_0fbc, get_lcid_from_language(e, state));
    }
}

// Typed from 00ee0ff8
/// `___get_qualified_locale`, cdecl: the input `LC_STRINGS` (may be null), the `LC_ID` out and the
/// output `LC_STRINGS`. A null input takes the user default `LCID` for both (flags 0x104).
/// Otherwise the country text (+0x40) is first translated through the country table; a language
/// text looks the `LCID` up (with the country, or by language alone) and, not found, is translated
/// through the language table and looked up again; a country alone enumerates with
/// `CountryEnumProc`; neither takes the user default. Nothing found answers 0. The code page
/// (`ProcessCodePage` on the input's code-page text, +0x80) must not be 0, UTF-7 or UTF-8 and must
/// be valid (`IsValidCodePage`), the language `LCID` valid (`IsValidLocale`, `LCID_INSTALLED`), or
/// 0 is answered. The `LC_ID` gets both `LCID`s' low words and the code page; the output gets the
/// English language name (Norwegian-Nynorsk's for `LANGID` 0x814, read from the `LC_ID`'s first
/// word whether one was given or not), the English country name and the code page in decimal
/// (`_itoa_s`); a failing name answers 0. Otherwise 1.
pub fn get_qualified_locale(e: &mut Engine, input: u32, id_out: u32, output: u32) -> u32 {
    let state = setloc(e);
    let flags_at = state.wrapping_add(8);
    if input == 0 {
        set_flags(e, state, 0x104);
        user_default(e, state);
    } else {
        let country_slot = state.wrapping_add(4);
        e.mem.set_u32(state, input);
        e.mem.set_u32(country_slot, input.wrapping_add(0x40));
        if has_text(e, country_slot) {
            typed_call!(
                FAMILY,
                0x00ee_0a3d,
                translate_name(e, COUNTRY_TABLE, 0x16u32, country_slot)
            );
        }
        e.mem.set_u32(flags_at, 0);
        if has_text(e, state) {
            lookup_language(e, state);
            if e.mem.u32(flags_at) == 0
                && typed_call!(
                    FAMILY,
                    0x00ee_0a3d,
                    translate_name(e, LANGUAGE_TABLE, 0x40u32, state)
                ) != 0
            {
                lookup_language(e, state);
            }
        } else if has_text(e, country_slot) {
            let country = three_letters(e, country_slot);
            e.mem.set_u32(state.wrapping_add(0x14), country);
            e.call(ENUM_SYSTEM_LOCALES_A, &args![COUNTRY_ENUM_PROC, 1u32]);
            if e.mem.u8(flags_at) & 4 == 0 {
                e.mem.set_u32(flags_at, 0);
            }
        } else {
            e.mem.set_u32(flags_at, 0x104);
            user_default(e, state);
        }
    }
    if e.mem.u32(flags_at) == 0 {
        return 0;
    }
    let code_page_text = if input != 0 {
        input.wrapping_add(0x80)
    } else {
        0
    };
    let code_page = typed_call!(
        FAMILY,
        0x00ee_0a9f,
        process_code_page(e, code_page_text, state)
    );
    if code_page == 0 || code_page == 0xfde8 || code_page == 0xfde9 {
        return 0;
    }
    if e.call(IS_VALID_CODE_PAGE, &args![code_page & 0xffff]).u32() == 0 {
        return 0;
    }
    let language_lcid = e.mem.u32(state.wrapping_add(0x18));
    if e.call(IS_VALID_LOCALE, &args![language_lcid, 1u32]).u32() == 0 {
        return 0;
    }
    if id_out != 0 {
        let language = e.mem.u16(state.wrapping_add(0x18));
        e.mem.set_u16(id_out, language);
        let country = e.mem.u16(state.wrapping_add(0x1c));
        e.mem.set_u16(id_out.wrapping_add(2), country);
        e.mem.set_u16(id_out.wrapping_add(4), low_half(code_page));
    }
    if output == 0 {
        return 1;
    }
    if e.mem.u16(id_out) == 0x814 {
        let copied: i32 = typed_call!(
            FAMILY,
            0x00ec_65a6,
            super::string_b::strcpy_s(e, Ptr::new(output), 0x40u32, Ptr::new(NYNORSK_TEXT))
        );
        if copied != 0 {
            e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
        }
    } else {
        let language_lcid = e.mem.u32(state.wrapping_add(0x18));
        if get_locale_info(e, language_lcid, 0x1001, output, 0x40) == 0 {
            return 0;
        }
    }
    let country_lcid = e.mem.u32(state.wrapping_add(0x1c));
    if get_locale_info(e, country_lcid, 0x1002, output.wrapping_add(0x40), 0x40) == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00ed_0eed,
        itoa_s(e, code_page, output.wrapping_add(0x80), 0x10u32, 10u32)
    );
    1
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_0e10, xtoa_s(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ed_0eed, itoa_s(u32, u32, u32, u32) -> u32),
        entry!(0x00ee_0a3d, translate_name(u32, u32, u32) -> u32),
        entry!(0x00ee_0a9f, process_code_page(u32, u32) -> u32),
        entry!(0x00ee_0b43, test_default_country(u32) -> u32),
        entry!(0x00ee_0b67, lcid_from_hex_string(u32) -> u32),
        entry!(0x00ee_0b9b, get_primary_len(u32) -> u32),
        entry!(0x00ee_0bb6, country_enum_proc(u32) -> u32),
        entry!(0x00ee_0c4e, test_default_language(u32, u32, u32) -> u32),
        entry!(0x00ee_0cc2, lang_country_enum_proc(u32) -> u32),
        entry!(0x00ee_0e94, language_enum_proc(u32) -> u32),
        entry!(0x00ee_0f55, get_lcid_from_lang_country(u32)),
        entry!(0x00ee_0fbc, get_lcid_from_language(u32)),
        entry!(0x00ee_0ff8, get_qualified_locale(u32, u32, u32) -> u32),
    ]
}
