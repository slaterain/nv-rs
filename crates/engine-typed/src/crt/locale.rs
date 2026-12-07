//! The locale's multibyte and character-type helpers: the thread's multibyte info
//! (`__updatetmbcinfo`), `_isleadbyte_l` and `_isctype_l` on the locale's ctype table, the string
//! types through the system (`__crtGetStringTypeA` and its body), the ANSI code page of a locale id
//! (`___ansicp`), the code-page conversion (`___convertcp`) and `wctomb_s`.
//!
//! The locale object (`_LocaleUpdate`) stays a 0x10-byte stack block filled by its constructor
//! (`00ec660e`), and its inlined destructor clears bit 1 of the thread's `_ownlocale` when the
//! constructor set it. The `_alloca` blocks are stack blocks of the same size and marker; the `/GS`
//! cookie checks and the SEH frames are left out, as in the translations.

use super::{low_byte, mem, signed, string, unsigned, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

/// `free` (`00ecd291`), `_malloc`'s body (`00ecd1c7`) and `__calloc_crt` (`00ed0d24`).
const FREE: u32 = 0x00ec_d291;
const MALLOC: u32 = 0x00ec_d1c7;
const CALLOC_CRT: u32 = 0x00ed_0d24;

/// Import slots: `InterlockedIncrement`, `InterlockedDecrement`, `GetLastError`,
/// `GetStringTypeW`, `GetStringTypeA`, `MultiByteToWideChar`, `WideCharToMultiByte`, `GetCPInfo`
/// and `GetLocaleInfoA`. The exe calls `MultiByteToWideChar` and `GetCPInfo` through the word it
/// read from the import table first (`MOV ESI, [slot]` then `CALL ESI`), and
/// `WideCharToMultiByte` too when `___convertcp` makes a new block: those read the word and call
/// it, the others call the slot.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const GET_STRING_TYPE_W: u32 = 0x00fd_f230;
const GET_STRING_TYPE_A: u32 = 0x00fd_f234;
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_CP_INFO: u32 = 0x00fd_f1d8;
const GET_LOCALE_INFO_A: u32 = 0x00fd_f268;

/// `__globallocalestatus`, `__ptmbcinfo` and the static initial multibyte info (never freed).
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
/// Which string-type API works (0 not probed, 1 wide, 2 ANSI) and the empty wide string the probe
/// passes.
const STRING_TYPE_MODE: u32 = 0x0127_07c0;
const EMPTY_WIDE_STRING: u32 = 0x0101_1d78;

/// The thread data's multibyte info, locale info and `_ownlocale`.
const PTD_MBC_INFO: u32 = 0x68;
const PTD_LOCALE_INFO: u32 = 0x6c;
const PTD_OWN_LOCALE: u32 = 0x70;
/// The locale info's code page, locale id and ctype table.
const INFO_CODE_PAGE: u32 = 0x4;
const INFO_LCID: u32 = 0x14;
const INFO_CTYPE: u32 = 0xc8;

/// The `_alloca` markers of a stack block and a heap block, and the largest stack one.
const STACK_MARK: u32 = 0xcccc;
const HEAP_MARK: u32 = 0xdddd;
const ALLOCA_MAX: u32 = 0x400;

/// `_LocaleUpdate`'s inlined destructor: when the constructor set the "updated" byte (+0x0C),
/// clears bit 1 of the thread data's (+0x08) `_ownlocale`.
#[inline(always)]
pub(super) fn release(e: &Engine, update: u32) {
    if e.mem.u8(update + 0xc) != 0 {
        let thread = e.mem.u32(update + 8);
        let own = e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE));
        e.mem
            .set_u32(thread.wrapping_add(PTD_OWN_LOCALE), own & 0xffff_fffd);
    }
}

/// The ctype table entry of `index` (a character from -1 up) in the locale object's info.
#[inline(always)]
fn ctype(e: &Engine, update: u32, index: u32) -> u32 {
    let info = e.mem.u32(update);
    let table = e.mem.u32(info.wrapping_add(INFO_CTYPE));
    u32::from(e.mem.u16(table.wrapping_add(index.wrapping_mul(2))))
}

/// The locale object's info word at `offset`.
#[inline(always)]
fn info_word(e: &Engine, update: u32, offset: u32) -> u32 {
    let info = e.mem.u32(update);
    e.mem.u32(info.wrapping_add(offset))
}

/// The `_alloca` count's test: above 0 (signed) and at most 0x7FFFFFF0.
#[inline(always)]
fn alloca_fits(count: u32) -> bool {
    signed(count) > 0 && count <= 0x7fff_fff0
}

/// A `_malloca` block of `size` bytes from the heap, marked: its usable start, or 0.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let block = e.call(MALLOC, &args![size]).u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, HEAP_MARK);
    block + 8
}

// Typed from 00ed3cdf
/// `__updatetmbcinfo`, cdecl: the thread's multibyte info (+0x68). A thread keeping its own locale
/// (`_ownlocale` with a bit of `__globallocalestatus`, and a locale info) keeps its own; otherwise,
/// under lock 0xD, a block other than `__ptmbcinfo` is released (`InterlockedDecrement`, freed at
/// zero unless it is the static initial one) and replaced by `__ptmbcinfo`, whose count goes up,
/// and the `__finally` block (`00ed3d7a`) unlocks it. A null result ends the program
/// (`_amsg_exit(0x20)`).
pub fn update_tmbcinfo(e: &mut Engine) -> u32 {
    let thread: u32 = typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e));
    let status = e.mem.u32(GLOBAL_LOCALE_STATUS);
    let own = e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE));
    let info = if own & status != 0 && e.mem.u32(thread.wrapping_add(PTD_LOCALE_INFO)) != 0 {
        e.mem.u32(thread.wrapping_add(PTD_MBC_INFO))
    } else {
        typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 0xd));
        let mut info = e.mem.u32(thread.wrapping_add(PTD_MBC_INFO));
        if info != e.mem.u32(GLOBAL_MBC_INFO) {
            if info != 0
                && e.call(INTERLOCKED_DECREMENT, &args![info]).u32() == 0
                && info != INITIAL_MBC_INFO
            {
                e.call(FREE, &args![info]);
            }
            let global = e.mem.u32(GLOBAL_MBC_INFO);
            e.mem.set_u32(thread.wrapping_add(PTD_MBC_INFO), global);
            info = e.mem.u32(GLOBAL_MBC_INFO);
            e.call(INTERLOCKED_INCREMENT, &args![info]);
        }
        typed_call!(FAMILY, 0x00ed_3d7a, super::glue::updatetmbcinfo_finally(e));
        info
    };
    if info == 0 {
        typed_call!(FAMILY, 0x00ec_cc55, super::runtime::amsg_exit(e, 0x20u32));
    }
    info
}

// Typed from 00ed419c
/// `_isleadbyte_l`, cdecl: character, locale: bit 0x8000 (`_LEADBYTE`) of the low byte's entry in
/// the locale's ctype table.
pub fn isleadbyte_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let kind = ctype(e, update, c & 0xff) & 0x8000;
        release(e, update);
        kind
    })
}

// Typed from 00ed41e7
/// `_isctype_l`, cdecl: character, mask, locale: for -1 to 255 the character's entry in the
/// locale's ctype table; otherwise the `CT_CTYPE1` type `__crtGetStringTypeA` gives for its one or
/// two bytes (two when bits 8 to 15 are a lead byte), and 0 when that fails. The type masked by
/// `mask`.
pub fn isctype_l(e: &mut Engine, c: i32, mask: u32, locale: u32) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let text = update + 0x10;
        let kind_slot = update + 0x14;
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let word = unsigned(c);
        let kind = if word.wrapping_add(1) <= 0x100 {
            ctype(e, update, word)
        } else {
            let high = unsigned(c >> 8);
            let lead: u32 = typed_call!(FAMILY, 0x00ed_419c, isleadbyte_l(e, high & 0xff, update));
            let length = if lead != 0 {
                e.mem.write(text, &[low_byte(high), low_byte(word), 0]);
                2u32
            } else {
                e.mem.write(text, &[low_byte(word), 0]);
                1
            };
            let code_page = info_word(e, update, INFO_CODE_PAGE);
            let lcid = info_word(e, update, INFO_LCID);
            let ok: u32 = typed_call!(
                FAMILY,
                0x00ee_13a3,
                crt_get_string_type_a(e, update, 1, text, length, kind_slot, code_page, lcid, 1)
            );
            if ok == 0 {
                release(e, update);
                return 0;
            }
            u32::from(e.mem.u16(kind_slot))
        };
        let result = kind & mask;
        release(e, update);
        result
    })
}

// Typed from 00ee13a3
/// `__crtGetStringTypeA`, cdecl, eight words: takes the locale and passes the seven others to
/// `__crtGetStringTypeA_stat` with the locale object, answering its result.
#[allow(clippy::too_many_arguments)]
pub fn crt_get_string_type_a(
    e: &mut Engine,
    locale: u32,
    info_type: u32,
    text: u32,
    length: u32,
    types: u32,
    code_page: u32,
    lcid: u32,
    error: u32,
) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        let result: u32 = typed_call!(
            FAMILY,
            0x00ee_11e9,
            crt_get_string_type_a_stat(
                e, update, info_type, text, length, types, code_page, lcid, error
            )
        );
        release(e, update);
        result
    })
}

// Typed from 00ee11e9
/// `__crtGetStringTypeA_stat`: the locale object (ECX), then seven cdecl words: info type, text,
/// length, types, code page, locale id, error flag. Probes once which API works (`GetStringTypeW` on
/// an empty wide string; `ERROR_CALL_NOT_IMPLEMENTED` picks the ANSI one). Wide: the text through
/// `MultiByteToWideChar` (the locale's code page for 0; `MB_ERR_INVALID_CHARS` with the error flag
/// for the count) into a zeroed `_malloca` buffer, and `GetStringTypeW`'s result, 0 on any failure.
/// ANSI: with the locale's id and code page for 0, the text converted to the id's ANSI code page
/// when that differs (`___convertcp`, the length by address), and `GetStringTypeA`'s result.
#[allow(clippy::too_many_arguments)]
pub fn crt_get_string_type_a_stat(
    e: &mut Engine,
    locale: u32,
    info_type: u32,
    text: u32,
    length: u32,
    types: u32,
    code_page: u32,
    lcid: u32,
    error: u32,
) -> u32 {
    e.with_stack(4, |e, result_slot| {
        let result_slot = result_slot.addr();
        let mut mode = e.mem.u32(STRING_TYPE_MODE);
        let mut wide = false;
        if mode == 0 {
            let probed = e
                .call(
                    GET_STRING_TYPE_W,
                    &args![1u32, EMPTY_WIDE_STRING, 1u32, result_slot],
                )
                .u32();
            if probed != 0 {
                e.mem.set_u32(STRING_TYPE_MODE, 1);
                wide = true;
            } else if e.call(GET_LAST_ERROR, &[]).u32() == 0x78 {
                mode = 2;
                e.mem.set_u32(STRING_TYPE_MODE, 2);
            } else {
                mode = e.mem.u32(STRING_TYPE_MODE);
            }
        }
        if !wide {
            if mode == 2 || mode == 0 {
                return string_type_ansi(
                    e, locale, info_type, text, length, types, code_page, lcid,
                );
            }
            if mode != 1 {
                return 0;
            }
        }
        e.mem.set_u32(result_slot, 0);
        let code_page = if code_page == 0 {
            info_word(e, locale, INFO_CODE_PAGE)
        } else {
            code_page
        };
        let to_wide = e.mem.u32(MULTI_BYTE_TO_WIDE_CHAR);
        let flags = u32::from(error != 0) * 8 + 1;
        let count = e
            .call(to_wide, &args![code_page, flags, text, length, 0u32, 0u32])
            .u32();
        if count == 0 {
            return 0;
        }
        let wide_text = StringTypeWide {
            info_type,
            text,
            length,
            types,
            code_page,
            count,
            result_slot,
            to_wide,
        };
        let size = count.wrapping_mul(2).wrapping_add(8);
        let fits = alloca_fits(count);
        if fits && size <= ALLOCA_MAX {
            e.with_stack(size, |e, block| {
                let block = block.addr();
                e.mem.set_u32(block, STACK_MARK);
                string_type_wide(e, block + 8, &wide_text)
            })
        } else {
            let buffer = if fits { heap_block(e, size) } else { 0 };
            if buffer == 0 {
                return 0;
            }
            string_type_wide(e, buffer, &wide_text)
        }
    })
}

/// What the wide path of [`crt_get_string_type_a_stat`] works with.
struct StringTypeWide {
    info_type: u32,
    text: u32,
    length: u32,
    types: u32,
    code_page: u32,
    count: u32,
    result_slot: u32,
    /// The `MultiByteToWideChar` word read from the import table.
    to_wide: u32,
}

/// The wide path's tail: clears the buffer, converts into it, asks `GetStringTypeW`, releases the
/// buffer (`__freea`) and answers the result word.
fn string_type_wide(e: &mut Engine, buffer: u32, a: &StringTypeWide) -> u32 {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_61c0,
        mem::memset(e, buffer, 0, a.count.wrapping_mul(2))
    );
    let converted = e
        .call(
            a.to_wide,
            &args![a.code_page, 1u32, a.text, a.length, buffer, a.count],
        )
        .u32();
    if converted != 0 {
        let result = e
            .call(
                GET_STRING_TYPE_W,
                &args![a.info_type, buffer, converted, a.types],
            )
            .u32();
        e.mem.set_u32(a.result_slot, result);
    }
    typed_call!(FAMILY, 0x00ec_8e14, super::crt_e::freea(e, buffer));
    e.mem.u32(a.result_slot)
}

/// The ANSI path of [`crt_get_string_type_a_stat`].
#[allow(clippy::too_many_arguments)]
fn string_type_ansi(
    e: &mut Engine,
    locale: u32,
    info_type: u32,
    text: u32,
    length: u32,
    types: u32,
    code_page: u32,
    lcid: u32,
) -> u32 {
    let lcid = if lcid == 0 {
        info_word(e, locale, INFO_LCID)
    } else {
        lcid
    };
    let code_page = if code_page == 0 {
        info_word(e, locale, INFO_CODE_PAGE)
    } else {
        code_page
    };
    let ansi: u32 = typed_call!(FAMILY, 0x00ee_13e5, ansicp(e, lcid));
    if ansi == u32::MAX {
        return 0;
    }
    e.with_stack(4, |e, length_slot| {
        let length_slot = length_slot.addr();
        e.mem.set_u32(length_slot, length);
        let mut source = text;
        let mut converted = 0;
        if ansi != code_page {
            converted = typed_call!(
                FAMILY,
                0x00ee_142e,
                convertcp(e, code_page, ansi, text, length_slot, 0, 0)
            );
            if converted == 0 {
                return 0;
            }
            source = converted;
        }
        let length = e.mem.u32(length_slot);
        let result = e
            .call(
                GET_STRING_TYPE_A,
                &args![lcid, info_type, source, length, types],
            )
            .u32();
        if converted != 0 {
            e.call(FREE, &args![converted]);
        }
        result
    })
}

// Typed from 00ee13e5
/// `___ansicp`, cdecl: locale id: the locale's ANSI code page (`GetLocaleInfoA(lcid,
/// LOCALE_IDEFAULTANSICODEPAGE, buffer, 6)` read with `atol`), -1 when that fails.
pub fn ansicp(e: &mut Engine, lcid: u32) -> u32 {
    e.with_stack(8, |e, buffer| {
        let buffer = buffer.addr();
        e.mem.set_u8(buffer + 6, 0);
        let found = e
            .call(GET_LOCALE_INFO_A, &args![lcid, 0x1004u32, buffer, 6u32])
            .u32();
        if found == 0 {
            u32::MAX
        } else {
            let value: i32 = typed_call!(
                FAMILY,
                0x00ec_a6bd,
                super::str2::atol_body(e, Ptr::new(buffer))
            );
            unsigned(value)
        }
    })
}

// Typed from 00ee142e
/// `___convertcp`, cdecl: from code page, to code page, text, length by address, output, output
/// size. Converts through wide characters (`MultiByteToWideChar`, `WideCharToMultiByte`; a length
/// of -1 runs to the terminator) in a `_malloca` buffer. With an output buffer the answer is that
/// buffer; without one a new block (`__calloc_crt`) sized by the conversion, or by the wide count
/// between two single-byte code pages, whose length is stored back unless it was -1. 0 for the same
/// code page or any failure.
pub fn convertcp(
    e: &mut Engine,
    from: u32,
    to: u32,
    text: u32,
    length_slot: u32,
    output: u32,
    output_size: u32,
) -> u32 {
    let length = e.mem.u32(length_slot);
    if from == to {
        return 0;
    }
    let cp_info = e.mem.u32(GET_CP_INFO);
    let (single_byte, to_wide) = e.with_stack(0x14, |e, info| {
        let info = info.addr();
        let first = e.call(cp_info, &args![from, info]).u32();
        let to_wide = e.mem.u32(MULTI_BYTE_TO_WIDE_CHAR);
        let single_byte = first != 0
            && e.mem.u32(info) == 1
            && e.call(cp_info, &args![to, info]).u32() != 0
            && e.mem.u32(info) == 1;
        (single_byte, to_wide)
    });
    let count = if single_byte {
        if length == u32::MAX {
            let n: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text));
            n.wrapping_add(1)
        } else {
            length
        }
    } else {
        let count = e
            .call(to_wide, &args![from, 1u32, text, length, 0u32, 0u32])
            .u32();
        if count == 0 {
            return 0;
        }
        count
    };
    let job = Convert {
        from,
        to,
        text,
        length,
        length_slot,
        output,
        output_size,
        count,
        single_byte,
        to_wide,
    };
    let fits = alloca_fits(count);
    let size = count.wrapping_mul(2).wrapping_add(8);
    if fits && size <= ALLOCA_MAX {
        e.with_stack(size, |e, block| {
            let block = block.addr();
            e.mem.set_u32(block, STACK_MARK);
            convert_wide(e, block + 8, &job)
        })
    } else {
        let wide = if fits { heap_block(e, size) } else { 0 };
        if wide == 0 {
            return 0;
        }
        convert_wide(e, wide, &job)
    }
}

/// What [`convertcp`]'s second half works with.
struct Convert {
    from: u32,
    to: u32,
    text: u32,
    length: u32,
    length_slot: u32,
    output: u32,
    output_size: u32,
    count: u32,
    single_byte: bool,
    /// The `MultiByteToWideChar` word read from the import table.
    to_wide: u32,
}

/// The second half of [`convertcp`]: into wide characters at `wide`, out to the target code page,
/// then the wide buffer released (`__freea`).
fn convert_wide(e: &mut Engine, wide: u32, a: &Convert) -> u32 {
    let mut result = 0;
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_61c0,
        mem::memset(e, wide, 0, a.count.wrapping_mul(2))
    );
    let converted = e
        .call(
            a.to_wide,
            &args![a.from, 1u32, a.text, a.length, wide, a.count],
        )
        .u32();
    if converted != 0 {
        if a.output != 0 {
            let written = e
                .call(
                    WIDE_CHAR_TO_MULTI_BYTE,
                    &args![
                        a.to,
                        0u32,
                        wide,
                        a.count,
                        a.output,
                        a.output_size,
                        0u32,
                        0u32
                    ],
                )
                .u32();
            if written != 0 {
                result = a.output;
            }
        } else {
            let to_multi = e.mem.u32(WIDE_CHAR_TO_MULTI_BYTE);
            let size = if a.single_byte {
                a.count
            } else {
                e.call(
                    to_multi,
                    &args![a.to, 0u32, wide, a.count, 0u32, 0u32, 0u32, 0u32],
                )
                .u32()
            };
            if size != 0 {
                result = e.call(CALLOC_CRT, &args![1u32, size]).u32();
                if result != 0 {
                    let written = e
                        .call(
                            to_multi,
                            &args![a.to, 0u32, wide, size, result, size, 0u32, 0u32],
                        )
                        .u32();
                    if written == 0 {
                        e.call(FREE, &args![result]);
                        result = 0;
                    } else if a.length != u32::MAX {
                        e.mem.set_u32(a.length_slot, written);
                    }
                }
            }
        }
    }
    typed_call!(FAMILY, 0x00ec_8e14, super::crt_e::freea(e, wide));
    result
}

// Typed from 00ee2315
/// `wctomb_s`, cdecl: size out, buffer, buffer size, wide character: `_wctomb_s_l` with a null
/// locale.
pub fn wctomb_s(e: &mut Engine, size_out: Ptr, buffer: Ptr, size: u32, character: u32) -> i32 {
    signed(typed_call!(
        FAMILY,
        0x00ee_21a9,
        super::wide::wctomb_s_l(e, size_out.addr(), buffer.addr(), size, character, 0u32)
    ))
}
