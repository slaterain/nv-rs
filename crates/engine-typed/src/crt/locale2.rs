//! `setlocale`'s machinery, the translation's `units/crt/locale2.rs` (batch core-009):
//! `__copytlocinfo_nolock`, `sync_legacy_variables_lk`, `_free_locale` with its two `__finally`
//! blocks, `__strcats`, `___lc_strtolc`, `___lc_lctostr`, `__setlocale_get_all`, `__expandlocale`,
//! `__setlocale_set_cat`, `__setlocale_nolock`, and the `LC_TIME` and `LC_NUMERIC` init callbacks
//! `___init_time` and `___init_numeric`.
//!
//! The locale information (`threadlocinfo`, 0xD8 bytes) is addressed by offset: the reference
//! count (+0x0), the code page (+0x4), the collation code page (+0x8), the `lc_handle` words
//! (+0xC), the `LC_ID` triples (+0x24, six bytes each), the category records (+0x48, 0x10 bytes
//! each: name, wide name, reference count, wide reference count), `mb_cur_max` (+0xA8).
//!
//! `_free_locale`'s SEH frame is not kept: its `__finally` blocks run on the way out of each guarded
//! part, as the exe runs them. The `/GS` cookie checks are left out, as in the translations. The
//! `InterlockedDecrement` the exe calls through the word it read from the slot into a register is
//! called at the slot, the word the loader leaves there. `malloc`'s, `free`'s and the CRT
//! allocators' addresses are overridable (HeapReplacer) and called by address.

use super::{
    crt_a, crt_d, locale, locale3, mem, signed, string, thread_data, threads, unsigned, FAMILY,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

/// `_malloc_crt` (`00ed0cdf`), `__calloc_crt` (`00ed0d24`: count, size) and `free` (`00ecd291`),
/// which a heap replacer may override.
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const FREE: u32 = 0x00ec_d291;
/// `__invoke_watson` (`00ec7b08`, five words), `strcpy_s` (`00ec65a6`), `strpbrk` (`00ecbf20`),
/// `___get_qualified_locale` (`00ee0ff8`) and `__get_lc_time` (`00edfeae`: the locale information,
/// the block), all cdecl.
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRPBRK: u32 = 0x00ec_bf20;
const GET_QUALIFIED_LOCALE: u32 = 0x00ee_0ff8;
const GET_LC_TIME: u32 = 0x00ed_feae;
/// The import slot of `InterlockedDecrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The global locale (`__ptlocinfo`) and the legacy copies `sync_legacy_variables_lk` writes:
/// `__lc_codepage`, `__lc_collate_cp`, `__mb_cur_max`, `_pctype`, `_pwctype`, the `ctype1` word and
/// `__lc_time_curr`.
const PTLOCINFO: u32 = 0x011c_23f8;
const LEGACY_CODEPAGE: u32 = 0x0127_049c;
const LEGACY_COLLATE_CP: u32 = 0x0127_04a0;
const LEGACY_MB_CUR_MAX: u32 = 0x011c_23fc;
const LEGACY_PCTYPE: u32 = 0x011c_2b50;
const LEGACY_PWCTYPE: u32 = 0x011c_1a04;
const LEGACY_CTYPE1: u32 = 0x011c_1cb4;
const LEGACY_TIME_CURR: u32 = 0x011c_2b54;
/// The initial multibyte and locale information (never freed) and the C locale's static name.
const INITIAL_MBC: u32 = 0x011c_1df0;
const INITIAL_INFO: u32 = 0x011c_2320;
const C_NAME_STATIC: u32 = 0x011c_2318;
/// The category table (0xC bytes each: the init callback, then the category's name; category 1's
/// name at `010f210c`, the last at `010f213c`).
const CATEGORY_TABLE: u32 = 0x010f_2108;
const CATEGORY_NAMES: u32 = 0x010f_210c;
const CATEGORY_NAMES_LAST: u32 = 0x010f_213c;
/// Texts: `"_.,"`, `"=;"`, `";"`, `"="`, `"_"`, `"."`, `"C"` and `""`; the characters 1..0x7F; the
/// word holding the C locale's character types.
const LOCALE_SEPARATORS: u32 = 0x010f_21c8;
const CATEGORY_SEPARATORS: u32 = 0x010f_21cc;
const SEMICOLON: u32 = 0x0106_3d7c;
const EQUALS: u32 = 0x0106_3ec8;
const UNDERSCORE: u32 = 0x0106_3a04;
const DOT: u32 = 0x0104_4c28;
const C_TEXT: u32 = 0x0106_3d10;
const EMPTY_TEXT: u32 = 0x0101_1584;
const ASCII_CHARS: u32 = 0x010f_2148;
const C_CTYPE_WORD: u32 = 0x011c_1cb0;
/// The C locale's time block (`__lc_time_c`) and `lconv` (`__lconv_c`).
const C_LC_TIME: u32 = 0x011c_2a98;
const C_LCONV: u32 = 0x011c_19d4;

/// `__invoke_watson(0, 0, 0, 0, 0)`: a failed bounded copy.
fn watson(e: &mut Engine) {
    e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
}

/// `InterlockedDecrement(word)`.
fn interlocked_decrement(e: &mut Engine, word: u32) -> u32 {
    e.call(INTERLOCKED_DECREMENT, &args![word]).u32()
}

/// `strcpy_s(target, size, text)`, a failure reported with `__invoke_watson`.
fn copy_or_watson(e: &mut Engine, target: u32, size: u32, text: u32) {
    if e.call(STRCPY_S, &args![target, size, text]).u32() != 0 {
        watson(e);
    }
}

/// `strncpy_s(target, size, text, count)`, a failure reported with `__invoke_watson`.
fn copy_n_or_watson(e: &mut Engine, target: u32, size: u32, text: u32, count: u32) {
    let failed: u32 = typed_call!(
        FAMILY,
        0x00ec_8d5f,
        string::strncpy_s(e, target, size, text, count)
    );
    if failed != 0 {
        watson(e);
    }
}

// Typed from 00ecf6de
/// `__copytlocinfo_nolock`: `EAX` the new information, `ECX` the one to copy. When both are set and
/// differ, its 0x36 words are copied (`REP MOVSD`, upwards a word at a time), the copy's reference
/// count cleared and `__addlocaleref` run on it.
pub fn copytlocinfo_nolock(e: &mut Engine, target: u32, source: u32) {
    if source == 0 || target == 0 || target == source {
        return;
    }
    for i in 0..0x36u32 {
        let word = e.mem.u32(source.wrapping_add(i * 4));
        e.mem.set_u32(target.wrapping_add(i * 4), word);
    }
    e.mem.set_u32(target, 0);
    typed_call!(FAMILY, 0x00ec_f5b6, crt_a::addlocaleref(e, target));
}

// Typed from 00ecf7b8
/// `sync_legacy_variables_lk`, no arguments: the global locale's code page (+0x4), collation code
/// page (+0x8), `mb_cur_max` (+0xA8), `pctype` (+0xD4), `pwctype` (+0xBC), `ctype1` (+0xC8) and
/// `lc_time_curr` (+0xAC) copied to the legacy words, in that order.
pub fn sync_legacy_variables_lk(e: &mut Engine) {
    let info = e.mem.u32(PTLOCINFO);
    for (offset, legacy) in [
        (0x4, LEGACY_CODEPAGE),
        (0x8, LEGACY_COLLATE_CP),
        (0xa8, LEGACY_MB_CUR_MAX),
        (0xd4, LEGACY_PCTYPE),
        (0xbc, LEGACY_PWCTYPE),
        (0xc8, LEGACY_CTYPE1),
        (0xac, LEGACY_TIME_CURR),
    ] {
        let word = e.mem.u32(info.wrapping_add(offset));
        e.mem.set_u32(legacy, word);
    }
}

// Typed from 00ecf80b
/// `_free_locale`, cdecl, a `_locale_t` (two words: the locale information, the multibyte
/// information). Null does nothing. Under lock 0xD the multibyte information loses a reference
/// (`InterlockedDecrement`) and, at none left and not the initial one, is freed. Under lock 0xC a
/// set locale information loses a reference (`__removelocaleref`) and, at none left and not the
/// initial one, is freed (`__freetlocinfo`). Both words become 0xBAADF00D and the pair is freed.
pub fn free_locale(e: &mut Engine, locale: u32) {
    if locale == 0 {
        return;
    }
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 0xdu32));
    let mbc = e.mem.u32(locale.wrapping_add(4));
    if mbc != 0 && interlocked_decrement(e, mbc) == 0 {
        let mbc = e.mem.u32(locale.wrapping_add(4));
        if mbc != INITIAL_MBC {
            e.call(FREE, &args![mbc]);
        }
    }
    typed_call!(FAMILY, 0x00ec_f8b8, free_locale_finally_mbc(e));
    if e.mem.u32(locale) != 0 {
        typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, 0xcu32));
        let info = e.mem.u32(locale);
        let _: u32 = typed_call!(FAMILY, 0x00ec_f645, crt_d::removelocaleref(e, info));
        let info = e.mem.u32(locale);
        if info != 0 && e.mem.u32(info) == 0 && info != INITIAL_INFO {
            typed_call!(FAMILY, 0x00ec_f46d, thread_data::freetlocinfo(e, info));
        }
        typed_call!(FAMILY, 0x00ec_f8c4, free_locale_finally_info(e));
    }
    e.mem.set_u32(locale, 0xbaad_f00d);
    e.mem.set_u32(locale.wrapping_add(4), 0xbaad_f00d);
    e.call(FREE, &args![locale]);
}

// Typed from 00ecf8b8
/// `_free_locale`'s first `__finally` block: `_unlock(0xD)`.
pub fn free_locale_finally_mbc(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xdu32));
}

// Typed from 00ecf8c4
/// `_free_locale`'s second `__finally` block: `_unlock(0xC)`.
pub fn free_locale_finally_info(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, 0xcu32));
}

/// `__strcats`: each text appended with `strcat_s`, a failure reported with `__invoke_watson`.
pub fn strcats(e: &mut Engine, target: u32, size: u32, texts: &[u32]) {
    for &text in texts {
        let failed: u32 = typed_call!(FAMILY, 0x00ec_6bd2, string::strcat_s(e, target, size, text));
        if failed != 0 {
            watson(e);
        }
    }
}

// Typed from 00ecf8cd
/// `__strcats`, cdecl with a variable list: target, its size, a count, then that many texts
/// ([`strcats`]). A count of 0 or below (signed) appends nothing.
pub fn strcats_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let count = usize::try_from(signed(words[2])).unwrap_or(0);
    strcats(e, words[0], words[1], &words[3..3 + count]);
    Ret::default()
}

/// [`strcats`] as the exe calls it with two texts (`count` is 2).
fn strcats_two(e: &mut Engine, target: u32, size: u32, _count: u32, first: u32, second: u32) {
    strcats(e, target, size, &[first, second]);
}

/// [`strcats`] as the exe calls it with three texts (`count` is 3).
fn strcats_three(
    e: &mut Engine,
    target: u32,
    size: u32,
    _count: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    strcats(e, target, size, &[first, second, third]);
}

// Typed from 00ecf90d
/// `___lc_strtolc`, cdecl: a `LC_STRINGS` (0x90 bytes: language at +0, country at +0x40, code page
/// at +0x80) and a locale text. The strings are cleared (`memset`); an empty text answers 0.
/// `".cp"` copies the code page alone (at most 0xF characters, the last byte cleared) and answers
/// 0. Otherwise the text is split at `"_.,"` (`strcspn`): the language (shorter than 0x40, not ended
/// by `.`), the country (shorter than 0x40, not ended by `_`) and the code page (shorter than 0x10,
/// ended by the end or `,`), each copied with `strncpy_s`; an end or `,` after a piece answers 0,
/// an empty piece or one that breaks the rules answers -1.
pub fn lc_strtolc(e: &mut Engine, names: u32, text: u32) -> i32 {
    let _: u32 = typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, names, 0, 0x90u32));
    let first = e.mem.u8(text);
    if first == 0 {
        return 0;
    }
    if first == b'.' && e.mem.u8(text.wrapping_add(1)) != 0 {
        copy_n_or_watson(e, names.wrapping_add(0x80), 0x10, text.wrapping_add(1), 0xf);
        e.mem.set_u8(names.wrapping_add(0x8f), 0);
        return 0;
    }
    let mut field = 0u32;
    let mut piece = text;
    let mut len: u32 = typed_call!(
        FAMILY,
        0x00ec_dbb0,
        string::strcspn(e, piece, LOCALE_SEPARATORS)
    );
    while len != 0 {
        let end = e.mem.u8(len.wrapping_add(piece));
        let (target, size) = match field {
            0 if len < 0x40 && end != b'.' => (names, 0x40u32),
            1 if len < 0x40 && end != b'_' => (names.wrapping_add(0x40), 0x40),
            2 if len < 0x10 && (end == 0 || end == b',') => (names.wrapping_add(0x80), 0x10),
            _ => return -1,
        };
        copy_n_or_watson(e, target, size, piece, len);
        if end == b',' || end == 0 {
            return 0;
        }
        field += 1;
        piece = len.wrapping_add(piece).wrapping_add(1);
        len = typed_call!(
            FAMILY,
            0x00ec_dbb0,
            string::strcspn(e, piece, LOCALE_SEPARATORS)
        );
    }
    -1
}

// Typed from 00ecfa36
/// `___lc_lctostr`, cdecl: target, its size, a `LC_STRINGS`. The language is copied (`strcpy_s`),
/// then `"_"` and the country and `"."` and the code page appended (`__strcats`) when set; a failed
/// copy calls `__invoke_watson`.
pub fn lc_lctostr(e: &mut Engine, target: u32, size: u32, names: u32) {
    copy_or_watson(e, target, size, names);
    let country = names.wrapping_add(0x40);
    if e.mem.u8(country) != 0 {
        typed_call!(
            FAMILY,
            0x00ec_f8cd,
            strcats_two(e, target, size, 2u32, UNDERSCORE, country)
        );
    }
    let code_page = names.wrapping_add(0x80);
    if e.mem.u8(code_page) != 0 {
        typed_call!(
            FAMILY,
            0x00ec_f8cd,
            strcats_two(e, target, size, 2u32, DOT, code_page)
        );
    }
}

/// A category record's reference-counted word (at `info + offset`) released: when set and its
/// count falls to 0 (`InterlockedDecrement`), it is freed.
fn release_word(e: &mut Engine, info: u32, offset: u32) {
    let word = e.mem.u32(info.wrapping_add(offset));
    if word != 0 && interlocked_decrement(e, word) == 0 {
        let word = e.mem.u32(info.wrapping_add(offset));
        e.call(FREE, &args![word]);
    }
}

// Typed from 00ecfaa3
/// `__setlocale_get_all`, `ESI` the locale information. A 0x355-byte block from `_malloc_crt`
/// (none: 0) gets a reference count of 1 and, after it, the text `"LC_COLLATE=..;LC_CTYPE=..;..."`
/// of categories 1..5 (`__strcats`, `strcat_s` for each `";"`, size 0x351). When the names differ
/// (`strcmp` of each with the next) the old `LC_ALL` name and wide name counts (+0x50, +0x54) are
/// released, the block becomes the `LC_ALL` record (name +0x48, count +0x50; +0x4C and +0x54
/// cleared) and its text is answered. When all agree the block is freed, the old words released the
/// same way, the record cleared and category 1's name (+0x68) answered.
pub fn setlocale_get_all(e: &mut Engine, info: u32) -> u32 {
    let mut same = true;
    let block = e.call(MALLOC_CRT, &args![0x355u32]).u32();
    if block == 0 {
        return 0;
    }
    let text = block.wrapping_add(4);
    e.mem.set_u8(text, 0);
    e.mem.set_u32(block, 1);
    let mut category = 1u32;
    let mut name_slot = info.wrapping_add(0x58);
    let first = e.mem.u32(name_slot);
    let label = e.mem.u32(CATEGORY_NAMES);
    typed_call!(
        FAMILY,
        0x00ec_f8cd,
        strcats_three(e, text, 0x351u32, 3u32, label, EQUALS, first)
    );
    let mut entry = CATEGORY_NAMES;
    loop {
        let failed: u32 = typed_call!(
            FAMILY,
            0x00ec_6bd2,
            string::strcat_s(e, text, 0x351u32, SEMICOLON)
        );
        if failed != 0 {
            watson(e);
        }
        let this = e.mem.u32(name_slot);
        let next = e.mem.u32(
            category
                .wrapping_mul(0x10)
                .wrapping_add(info)
                .wrapping_add(0x58),
        );
        let order: i32 = typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, this, next));
        if order != 0 {
            same = false;
        }
        category += 1;
        entry = entry.wrapping_add(0xc);
        name_slot = category
            .wrapping_mul(0x10)
            .wrapping_add(info)
            .wrapping_add(0x48);
        let name = e.mem.u32(name_slot);
        let label = e.mem.u32(entry);
        typed_call!(
            FAMILY,
            0x00ec_f8cd,
            strcats_three(e, text, 0x351u32, 3u32, label, EQUALS, name)
        );
        if signed(entry) >= signed(CATEGORY_NAMES_LAST) {
            break;
        }
    }
    if !same {
        release_word(e, info, 0x50);
        release_word(e, info, 0x54);
        e.mem.set_u32(info.wrapping_add(0x54), 0);
        e.mem.set_u32(info.wrapping_add(0x4c), 0);
        e.mem.set_u32(info.wrapping_add(0x50), block);
        e.mem.set_u32(info.wrapping_add(0x48), text);
        return text;
    }
    e.call(FREE, &args![block]);
    release_word(e, info, 0x50);
    release_word(e, info, 0x54);
    let answer = e.mem.u32(info.wrapping_add(0x68));
    for offset in [0x54, 0x4c, 0x50, 0x48] {
        e.mem.set_u32(info.wrapping_add(offset), 0);
    }
    answer
}

// Typed from 00ecfc20
/// `__expandlocale`, cdecl: a locale text, the target, its size, an `LC_ID` out (six bytes, may be
/// null), a code page out (may be null), and a sixth word callers push that it does not read. The
/// thread's cache (`_getptd` + 0x9C: the `LC_ID` at +0x20, the code page at +0x28, the last text at
/// +0x2C, its expansion at +0xAF) answers repeated texts. Null text, target or size: 0. `"C"`
/// copies `"C"` (`strcpy_s`), clears the outs and answers the target. A text shorter than 0x83 that
/// equals the cached expansion or text is taken from the cache; otherwise it is split
/// (`___lc_strtolc`), qualified (`___get_qualified_locale`; either failing answers 0), the cache's
/// code page set from the `LC_ID`'s third word, its expansion rebuilt (`___lc_lctostr`) and the text
/// remembered (`strncpy_s`; an empty or too long text as `""`). The outs are copied from the cache,
/// the expansion copied to the target, and the cache's expansion answered.
pub fn expandlocale(
    e: &mut Engine,
    locale: u32,
    target: u32,
    size: u32,
    id_out: u32,
    code_page_out: u32,
    _unread: u32,
) -> u32 {
    let ptd: u32 = typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e));
    let cache = ptd.wrapping_add(0x9c);
    let code_page = cache.wrapping_add(0x28);
    let last_text = cache.wrapping_add(0x2c);
    let id = cache.wrapping_add(0x20);
    let expansion = cache.wrapping_add(0xaf);
    if locale == 0 || target == 0 || size == 0 {
        return 0;
    }
    if e.mem.u8(locale) == b'C' && e.mem.u8(locale.wrapping_add(1)) == 0 {
        copy_or_watson(e, target, size, C_TEXT);
        if id_out != 0 {
            e.mem.set_u16(id_out, 0);
            e.mem.set_u16(id_out.wrapping_add(2), 0);
            e.mem.set_u16(id_out.wrapping_add(4), 0);
        }
        if code_page_out != 0 {
            e.mem.set_u32(code_page_out, 0);
        }
        return target;
    }
    let len: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, locale));
    let cached = len < 0x83 && {
        let by_expansion: i32 =
            typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, expansion, locale));
        by_expansion == 0 || {
            let by_text: i32 =
                typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, last_text, locale));
            by_text == 0
        }
    };
    if !cached {
        let ok = e.with_stack(0x90, |e, names| {
            let names = names.addr();
            let split: i32 = typed_call!(FAMILY, 0x00ec_f90d, lc_strtolc(e, names, locale));
            if split != 0 {
                return false;
            }
            if e.call(GET_QUALIFIED_LOCALE, &args![names, id, names]).u32() == 0 {
                return false;
            }
            let wide = u32::from(e.mem.u16(id.wrapping_add(4)));
            e.mem.set_u32(code_page, wide);
            typed_call!(
                FAMILY,
                0x00ec_fa36,
                lc_lctostr(e, expansion, 0x83u32, names)
            );
            true
        });
        if !ok {
            return 0;
        }
        let (text, count) = if e.mem.u8(locale) == 0 || len >= 0x83 {
            (EMPTY_TEXT, 1u32)
        } else {
            (locale, len.wrapping_add(1))
        };
        copy_n_or_watson(e, last_text, 0x83, text, count);
    }
    if id_out != 0 {
        let _: u32 = typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, id_out, id, 6u32));
    }
    if code_page_out != 0 {
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_44d0,
            mem::memcpy(e, code_page_out, code_page, 4u32)
        );
    }
    copy_or_watson(e, target, size, expansion);
    expansion
}

// Typed from 00ecfe51
/// `__setlocale_set_cat`, `ESI` the locale information, `ECX` the locale text, the category on the
/// stack. The text is expanded (`__expandlocale`, with its `LC_ID` and code page; failing answers
/// 0); the category's current name unchanged answers it. Otherwise a block of its length + 5
/// (`_malloc_crt`; none answers 0) takes the new name after a reference count; the old name,
/// `lc_handle` word (+0xC + 4 * category), `LC_ID` and code page are kept, the new name, handle
/// (the language word) and `LC_ID` set. For `LC_CTYPE` the code page is set and looked up in the
/// thread's five-entry cache ([`ctype_cache`]), whose front flag becomes `mb_cur_max`'s word
/// (+0xA8). For `LC_COLLATE` the code page becomes +0x8. The category's init callback (`010f2108` +
/// 0xC * category) runs: failing restores the name, frees the block, restores the handle and code
/// page (not the `LC_ID`) and answers 0. Succeeding releases the old name's count (unless the static
/// `"C"`: at 0 the count block and wide name are freed and the wide count cleared), counts the
/// block once, stores it and answers the new name.
pub fn setlocale_set_cat(e: &mut Engine, info: u32, locale: u32, category: u32) -> u32 {
    let ptd: u32 = typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e));
    let cache = ptd.wrapping_add(0x1d0);
    // The frame from `EBP-0x1C4` up: the saved `LC_ID`, the new `LC_ID` (+0x14), its code page
    // (+0x2C), the character types (+0x3C) and the expanded name (+0x13C).
    e.with_stack(0x1c4, |e, frame| {
        let f = frame.addr();
        let saved_id = f;
        let new_id = f.wrapping_add(0x14);
        let new_code_page = f.wrapping_add(0x2c);
        let types = f.wrapping_add(0x3c);
        let name = f.wrapping_add(0x13c);
        let expanded: u32 = typed_call!(
            FAMILY,
            0x00ec_fc20,
            expandlocale(e, locale, name, 0x83u32, new_id, new_code_page, category)
        );
        if expanded == 0 {
            return 0;
        }
        let record = category.wrapping_shl(4).wrapping_add(info);
        let current = e.mem.u32(record.wrapping_add(0x48));
        let order: i32 = typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, name, current));
        if order == 0 {
            return e.mem.u32(record.wrapping_add(0x48));
        }
        let length: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, name));
        let size = length.wrapping_add(5);
        let block = e.call(MALLOC_CRT, &args![size]).u32();
        if block == 0 {
            return 0;
        }
        let old_name = e.mem.u32(record.wrapping_add(0x48));
        let handle_slot = info
            .wrapping_add(category.wrapping_mul(4))
            .wrapping_add(0xc);
        let old_handle = e.mem.u32(handle_slot);
        let id_slot = category.wrapping_add(6).wrapping_mul(6).wrapping_add(info);
        let _: u32 = typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, saved_id, id_slot, 6u32));
        let old_code_page = e.mem.u32(info.wrapping_add(4));
        copy_or_watson(e, block.wrapping_add(4), size.wrapping_sub(4), name);
        e.mem
            .set_u32(record.wrapping_add(0x48), block.wrapping_add(4));
        let language = u32::from(e.mem.u16(new_id));
        e.mem.set_u32(handle_slot, language);
        let _: u32 = typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, id_slot, new_id, 6u32));
        if category == 2 {
            let code_page = e.mem.u32(new_code_page);
            e.mem.set_u32(info.wrapping_add(4), code_page);
            ctype_cache(e, info, cache, types);
            let flag = e.mem.u32(cache.wrapping_add(4));
            e.mem.set_u32(info.wrapping_add(0xa8), flag);
        }
        if category == 1 {
            let code_page = e.mem.u32(new_code_page);
            e.mem.set_u32(info.wrapping_add(8), code_page);
        }
        let callback = e
            .mem
            .u32(category.wrapping_mul(0xc).wrapping_add(CATEGORY_TABLE));
        if e.call(callback, &args![info]).u32() != 0 {
            e.mem.set_u32(record.wrapping_add(0x48), old_name);
            e.call(FREE, &args![block]);
            e.mem.set_u32(handle_slot, old_handle);
            e.mem.set_u32(info.wrapping_add(4), old_code_page);
            return 0;
        }
        let count_slot = category.wrapping_add(5).wrapping_shl(4).wrapping_add(info);
        if old_name != C_NAME_STATIC {
            let count = e.mem.u32(count_slot);
            if interlocked_decrement(e, count) == 0 {
                let count = e.mem.u32(count_slot);
                e.call(FREE, &args![count]);
                let wide = e.mem.u32(record.wrapping_add(0x54));
                e.call(FREE, &args![wide]);
                e.mem.set_u32(record.wrapping_add(0x4c), 0);
            }
        }
        e.mem.set_u32(block, 1);
        e.mem.set_u32(count_slot, block);
        e.mem.u32(record.wrapping_add(0x48))
    })
}

/// `__setlocale_set_cat`'s `LC_CTYPE` code-page cache (`00ecffa8`..`00ed0095`): five pairs of
/// (code page, flag) at `cache`, searched for the locale's code page (+0x4) while the pairs before
/// it shift up one place; a hit is swapped to the front, a miss (all five passed) fills the front:
/// the flag says whether the code page's types of 1..0x7F (`___crtGetStringTypeA`, masked to
/// 0x1FF) are the C locale's (`memcmp`, 0xFE bytes), 0 when the types can't be had.
fn ctype_cache(e: &mut Engine, info: u32, cache: u32, types: u32) {
    let mut passed = 0u32;
    let mut carry_page = e.mem.u32(cache.wrapping_add(0x20));
    let mut carry_flag = e.mem.u32(cache.wrapping_add(0x24));
    let mut slot = cache;
    loop {
        if e.mem.u32(info.wrapping_add(4)) == e.mem.u32(slot) {
            if passed != 0 {
                let hit = cache.wrapping_add(passed.wrapping_mul(8));
                let page = e.mem.u32(hit);
                e.mem.set_u32(cache, page);
                let flag = e.mem.u32(hit.wrapping_add(4));
                e.mem.set_u32(cache.wrapping_add(4), flag);
                e.mem.set_u32(hit, carry_page);
                e.mem.set_u32(hit.wrapping_add(4), carry_flag);
            }
            return;
        }
        let page = e.mem.u32(slot);
        passed += 1;
        e.mem.set_u32(slot, carry_page);
        let flag = e.mem.u32(slot.wrapping_add(4));
        e.mem.set_u32(slot.wrapping_add(4), carry_flag);
        carry_page = page;
        carry_flag = flag;
        slot = slot.wrapping_add(8);
        if passed >= 5 {
            break;
        }
    }
    let code_page = e.mem.u32(info.wrapping_add(4));
    let lcid = e.mem.u32(info.wrapping_add(0x14));
    let ok: u32 = typed_call!(
        FAMILY,
        0x00ee_13a3,
        locale::crt_get_string_type_a(
            e,
            0u32,
            1u32,
            ASCII_CHARS,
            0x7fu32,
            types,
            code_page,
            lcid,
            1u32
        )
    );
    let flag = if ok != 0 {
        for i in 0..0x7fu32 {
            let at = types.wrapping_add(i * 2);
            let word = e.mem.u16(at);
            e.mem.set_u16(at, word & 0x1ff);
        }
        let c_types = e.mem.u32(C_CTYPE_WORD);
        let differ: i32 = typed_call!(FAMILY, 0x00ec_4835, mem::memcmp(e, types, c_types, 0xfeu32));
        u32::from(differ == 0)
    } else {
        0
    };
    e.mem.set_u32(cache.wrapping_add(4), flag);
    let code_page = e.mem.u32(info.wrapping_add(4));
    e.mem.set_u32(cache, code_page);
}

// Typed from 00ed0153
/// `__setlocale_nolock`, `EDX` the locale information, `ECX` the locale text, the category on the
/// stack. A single category with a text sets it (`__setlocale_set_cat`); without one its name
/// (+0x48 + 0x10 * category) is answered. `LC_ALL` without a text answers the combined name
/// (`__setlocale_get_all`). An `"LC_..."` text is taken apart at `"=;"` ([`set_each_named`]). Any
/// other text is expanded (`__expandlocale`; failing answers 0) and set for each category 1..5
/// whose name differs (`strcmp`); one failing clears the "all agree" flag, each set or unchanged
/// one counts. The combined name is answered unless the flag is clear and none counted (0).
pub fn setlocale_nolock(e: &mut Engine, info: u32, locale: u32, category: u32) -> u32 {
    if category != 0 {
        if locale != 0 {
            return typed_call!(
                FAMILY,
                0x00ec_fe51,
                setlocale_set_cat(e, info, locale, category)
            );
        }
        return e.mem.u32(
            category
                .wrapping_shl(4)
                .wrapping_add(info)
                .wrapping_add(0x48),
        );
    }
    if locale == 0 {
        return typed_call!(FAMILY, 0x00ec_faa3, setlocale_get_all(e, info));
    }
    // The frame's name buffer (`EBP-0x88`, 0x83 bytes).
    e.with_stack(0x84, |e, buffer| {
        let buffer = buffer.addr();
        if e.mem.u8(locale) == b'L'
            && e.mem.u8(locale.wrapping_add(1)) == b'C'
            && e.mem.u8(locale.wrapping_add(2)) == b'_'
        {
            return set_each_named(e, info, locale, buffer);
        }
        let expanded: u32 = typed_call!(
            FAMILY,
            0x00ec_fc20,
            expandlocale(e, locale, buffer, 0x83u32, 0u32, 0u32, 0u32)
        );
        if expanded == 0 {
            return 0;
        }
        let mut all = true;
        let mut counted = 0u32;
        for index in 1..=5u32 {
            let name = e
                .mem
                .u32(index.wrapping_shl(4).wrapping_add(info).wrapping_add(0x48));
            let order: i32 = typed_call!(FAMILY, 0x00ec_6da0, string::strcmp(e, buffer, name));
            if order != 0 {
                let set: u32 = typed_call!(
                    FAMILY,
                    0x00ec_fe51,
                    setlocale_set_cat(e, info, buffer, index)
                );
                if set == 0 {
                    all = false;
                } else {
                    counted += 1;
                }
            } else {
                counted += 1;
            }
        }
        if !all && counted == 0 {
            return 0;
        }
        typed_call!(FAMILY, 0x00ec_faa3, setlocale_get_all(e, info))
    })
}

/// `__setlocale_nolock`'s `"LC_..."` text (`00ed01b5`..`00ed02b6`): each `NAME=value` names a
/// category (`strncmp` and `strlen` against the table's names; no `=` or `;` found, an empty name
/// or a `;` there answers 0) and its value (to `;`, `strcspn`; an empty one not ended by `;`
/// answers 0) is copied into `buffer` (`strncpy_s`, 0x83) and set when the name is a category's
/// (1..5). With no category set it answers 0, otherwise the combined name.
fn set_each_named(e: &mut Engine, info: u32, locale: u32, buffer: u32) -> u32 {
    let mut counted = 0u32;
    let mut at = locale;
    loop {
        let mark = e.call(STRPBRK, &args![at, CATEGORY_SEPARATORS]).u32();
        if mark == 0 {
            return 0;
        }
        let len = mark.wrapping_sub(at);
        if len == 0 || e.mem.u8(mark) == b';' {
            return 0;
        }
        let mut index = 1u32;
        let mut entry = CATEGORY_NAMES;
        loop {
            let label = e.mem.u32(entry);
            let order: i32 = typed_call!(FAMILY, 0x00ec_8a19, string::strncmp(e, label, at, len));
            if order == 0 {
                let label = e.mem.u32(entry);
                let label_len: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, label));
                if label_len == len {
                    break;
                }
            }
            index += 1;
            entry = entry.wrapping_add(0xc);
            if signed(entry) > signed(CATEGORY_NAMES_LAST) {
                break;
            }
        }
        let value = mark.wrapping_add(1);
        let value_len: u32 = typed_call!(FAMILY, 0x00ec_dbb0, string::strcspn(e, value, SEMICOLON));
        if value_len == 0 && e.mem.u8(value) != b';' {
            return 0;
        }
        if signed(index) <= 5 {
            copy_n_or_watson(e, buffer, 0x83, value, value_len);
            e.mem.set_u8(buffer.wrapping_add(value_len), 0);
            let set: u32 = typed_call!(
                FAMILY,
                0x00ec_fe51,
                setlocale_set_cat(e, info, buffer, index)
            );
            if set != 0 {
                counted += 1;
            }
        }
        at = value_len.wrapping_add(value);
        if e.mem.u8(at) == 0 {
            break;
        }
        at = at.wrapping_add(1);
        if e.mem.u8(at) == 0 {
            break;
        }
    }
    if counted == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00ec_faa3, setlocale_get_all(e, info))
}

// Typed from 00ee045e
/// `___init_time` (`LC_TIME`'s init callback), cdecl, the locale information. With a `LC_TIME`
/// handle (+0x20) a 0xB8-byte block (`__calloc_crt`; none answers 1) is filled (`__get_lc_time`;
/// failing frees its strings with `___free_lc_time` and the block, and answers 1) and counted once
/// (+0xB4); without one the C locale's block is used. The old block (+0xD4) loses a reference
/// unless it is the C one, the new one is stored and 0 answered.
pub fn init_time(e: &mut Engine, info: u32) -> u32 {
    let block = if e.mem.u32(info.wrapping_add(0x20)) != 0 {
        let block = e.call(CALLOC_CRT, &args![1u32, 0xb8u32]).u32();
        if block == 0 {
            return 1;
        }
        if e.call(GET_LC_TIME, &args![info, block]).u32() != 0 {
            typed_call!(FAMILY, 0x00ee_02c9, locale3::free_lc_time(e, block));
            e.call(FREE, &args![block]);
            return 1;
        }
        e.mem.set_u32(block.wrapping_add(0xb4), 1);
        block
    } else {
        C_LC_TIME
    };
    let old = e.mem.u32(info.wrapping_add(0xd4));
    if old != C_LC_TIME {
        interlocked_decrement(e, old.wrapping_add(0xb4));
    }
    e.mem.set_u32(info.wrapping_add(0xd4), block);
    0
}

// Typed from 00ee051c
/// `___init_numeric` (`LC_NUMERIC`'s init callback), cdecl, the locale information. Without
/// `LC_MONETARY` and `LC_NUMERIC` handles (+0x18, +0x1C) the C locale's `lconv` is taken with no
/// counts. Otherwise a copy of the current `lconv` (+0xBC, 0x30 bytes, `__calloc_crt`) with a
/// reference count (`_malloc_crt`) is made (either failing answers 1). With a `LC_NUMERIC` handle a
/// second count is made and the decimal point, thousands separator and grouping read
/// ([`read_numeric`]); without the handle the C locale's three words are copied. The counts start at
/// 1; the old counts lose a reference (the old `lconv` and its count freed at 0) and the new `lconv`
/// and counts are stored. 0 is answered.
pub fn init_numeric(e: &mut Engine, info: u32) -> u32 {
    let (lconv, count, numeric_count) =
        if e.mem.u32(info.wrapping_add(0x1c)) == 0 && e.mem.u32(info.wrapping_add(0x18)) == 0 {
            (C_LCONV, 0, 0)
        } else {
            let lconv = e.call(CALLOC_CRT, &args![1u32, 0x30u32]).u32();
            if lconv == 0 {
                return 1;
            }
            let current = e.mem.u32(info.wrapping_add(0xbc));
            for i in 0..0xcu32 {
                let word = e.mem.u32(current.wrapping_add(i * 4));
                e.mem.set_u32(lconv.wrapping_add(i * 4), word);
            }
            let count = e.call(MALLOC_CRT, &args![4u32]).u32();
            if count == 0 {
                e.call(FREE, &args![lconv]);
                return 1;
            }
            e.mem.set_u32(count, 0);
            let numeric_count = if e.mem.u32(info.wrapping_add(0x1c)) != 0 {
                match read_numeric(e, info, lconv, count) {
                    Ok(numeric_count) => numeric_count,
                    Err(answer) => return answer,
                }
            } else {
                for i in 0..3u32 {
                    let word = e.mem.u32(C_LCONV.wrapping_add(i * 4));
                    e.mem.set_u32(lconv.wrapping_add(i * 4), word);
                }
                0
            };
            e.mem.set_u32(count, 1);
            if numeric_count != 0 {
                e.mem.set_u32(numeric_count, 1);
            }
            (lconv, count, numeric_count)
        };
    let old_numeric = e.mem.u32(info.wrapping_add(0xb4));
    if old_numeric != 0 {
        interlocked_decrement(e, old_numeric);
    }
    let old_count = e.mem.u32(info.wrapping_add(0xb0));
    if old_count != 0 && interlocked_decrement(e, old_count) == 0 {
        let old_count = e.mem.u32(info.wrapping_add(0xb0));
        e.call(FREE, &args![old_count]);
        let old_lconv = e.mem.u32(info.wrapping_add(0xbc));
        e.call(FREE, &args![old_lconv]);
    }
    e.mem.set_u32(info.wrapping_add(0xb4), numeric_count);
    e.mem.set_u32(info.wrapping_add(0xb0), count);
    e.mem.set_u32(info.wrapping_add(0xbc), lconv);
    0
}

/// `___init_numeric`'s `LC_NUMERIC` part: a second count (`_malloc_crt`; none frees the copy and
/// the first count and answers 1) and the decimal point, thousands separator and grouping read with
/// `__getlocaleinfo` (the category's language, `LOCALE_SDECIMAL`/`STHOUSAND`/`SGROUPING`, through a
/// locale object of this information and no multibyte information). Any failure frees them
/// (`__free_lconv_num`), the copy and the first count and answers -1. The grouping's digits become
/// numbers and its `;`s are removed. `Err` holds the early answer.
fn read_numeric(e: &mut Engine, info: u32, lconv: u32, count: u32) -> Result<u32, u32> {
    let numeric_count = e.call(MALLOC_CRT, &args![4u32]).u32();
    if numeric_count == 0 {
        e.call(FREE, &args![lconv]);
        e.call(FREE, &args![count]);
        return Err(1);
    }
    e.mem.set_u32(numeric_count, 0);
    let lcid = u32::from(e.mem.u16(info.wrapping_add(0x3e)));
    let failed = e.with_stack(8, |e, object| {
        let object = object.addr();
        e.mem.set_u32(object, info);
        e.mem.set_u32(object + 4, 0);
        let mut failed = 0;
        for (field, offset) in [(0xeu32, 0u32), (0xf, 4), (0x10, 8)] {
            let out = lconv.wrapping_add(offset);
            let answer: i32 = typed_call!(
                FAMILY,
                0x00ed_2af0,
                locale3::getlocaleinfo(e, object, 1u32, lcid, field, out)
            );
            failed |= unsigned(answer);
        }
        failed
    });
    if failed != 0 {
        typed_call!(FAMILY, 0x00ee_04d7, locale3::free_lconv_num(e, lconv));
        e.call(FREE, &args![lconv]);
        e.call(FREE, &args![count]);
        return Err(u32::MAX);
    }
    let mut at = e.mem.u32(lconv.wrapping_add(8));
    while e.mem.u8(at) != 0 {
        let c = e.mem.u8(at);
        if c.wrapping_sub(b'0') <= 9 {
            e.mem.set_u8(at, c - b'0');
            at = at.wrapping_add(1);
        } else if c == b';' {
            let mut to = at;
            loop {
                let next = e.mem.u8(to.wrapping_add(1));
                e.mem.set_u8(to, next);
                to = to.wrapping_add(1);
                if e.mem.u8(to) == 0 {
                    break;
                }
            }
        } else {
            at = at.wrapping_add(1);
        }
    }
    Ok(numeric_count)
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_f6de, copytlocinfo_nolock(u32, u32)),
        entry!(0x00ec_f7b8, sync_legacy_variables_lk()),
        entry!(0x00ec_f80b, free_locale(u32)),
        entry!(0x00ec_f8b8, free_locale_finally_mbc()),
        entry!(0x00ec_f8c4, free_locale_finally_info()),
        (0x00ec_f8cd, strcats_entry as AbiFn),
        entry!(0x00ec_f90d, lc_strtolc(u32, u32) -> i32),
        entry!(0x00ec_fa36, lc_lctostr(u32, u32, u32)),
        entry!(0x00ec_faa3, setlocale_get_all(u32) -> u32),
        entry!(
            0x00ec_fc20,
            expandlocale(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_fe51, setlocale_set_cat(u32, u32, u32) -> u32),
        entry!(0x00ed_0153, setlocale_nolock(u32, u32, u32) -> u32),
        entry!(0x00ee_045e, init_time(u32) -> u32),
        entry!(0x00ee_051c, init_numeric(u32) -> u32),
    ]
}
