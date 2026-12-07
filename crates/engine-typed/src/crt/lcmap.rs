//! `__crtLCMapStringA_stat` (`00ed04de`), the translation's `units/crt/lcmap.rs` (batch core-009):
//! a multibyte text mapped (case, sort key) through `LCMapStringW` when the system has it, else
//! through `LCMapStringA` with the text converted to the locale's ANSI code page.
//!
//! Its `_malloca` buffers are stack blocks up to 0x400 bytes (header included, marked 0xCCCC) and
//! `malloc` blocks above (marked 0xDDDD), each given back with `__freea`; [`with_malloca`] keeps a
//! stack block for as long as the exe's frame does. The `/GS` cookie check is left out, as in the
//! translation. The imports are called at their slots, also where the exe calls the word it read
//! from a slot into `ESI` (`MultiByteToWideChar`, and `LCMapStringW` and `LCMapStringA` for their
//! first calls): the loader leaves each slot's word the slot's own address.

use super::{crt_e, locale, mem, signed, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `malloc` (`00ecd1c7`) and `free` (`00ecd291`), which a heap replacer may override.
const MALLOC: u32 = 0x00ec_d1c7;
const FREE: u32 = 0x00ec_d291;
/// Import slots: `LCMapStringW`, `LCMapStringA`, `MultiByteToWideChar`, `WideCharToMultiByte` and
/// `GetLastError`.
const LC_MAP_STRING_W: u32 = 0x00fd_f1d4;
const LC_MAP_STRING_A: u32 = 0x00fd_f1ac;
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
const WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// Which `LCMapString` works (0 not known yet, 1 the wide one, 2 only the ANSI one) and the empty
/// wide text the first call probes it with.
const LC_MAP_MODE: u32 = 0x0126_fdf8;
const EMPTY_WIDE: u32 = 0x0101_1d78;
/// The locale information's code page and locale id.
const INFO_CODE_PAGE: u32 = 0x4;
const INFO_LCID: u32 = 0x14;
/// The `_malloca` markers and the largest stack block.
const STACK_MARK: u32 = 0xcccc;
const HEAP_MARK: u32 = 0xdddd;
const ALLOCA_MAX: u32 = 0x400;

/// A `_malloca` block of `size` bytes (its 8-byte header included): up to 0x400 bytes a stack block
/// for as long as `f` runs, above that a `malloc` block. `f` gets the buffer after the header;
/// `None` when the heap has none.
pub(super) fn with_malloca<R>(
    e: &mut Engine,
    size: u32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> Option<R> {
    if size <= ALLOCA_MAX {
        Some(e.with_stack(size, |e, block| {
            let block = block.addr();
            e.mem.set_u32(block, STACK_MARK);
            f(e, block + 8)
        }))
    } else {
        let block = e.call(MALLOC, &args![size]).u32();
        if block == 0 {
            return None;
        }
        e.mem.set_u32(block, HEAP_MARK);
        Some(f(e, block + 8))
    }
}

/// A `_malloca` buffer of `count` wide characters: none for a count of 0 or below (signed), or one
/// whose doubled size does not fit (`0xFFFFFFE0 / count < 2`).
fn with_wide_buffer<R>(
    e: &mut Engine,
    count: u32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> Option<R> {
    if signed(count) <= 0 || 0xffff_ffe0 / count < 2 {
        return None;
    }
    with_malloca(e, count.wrapping_mul(2).wrapping_add(8), f)
}

/// The locale object's information word at `offset`.
fn info_word(e: &Engine, locale: u32, offset: u32) -> u32 {
    let info = e.mem.u32(locale);
    e.mem.u32(info.wrapping_add(offset))
}

/// What both paths of [`crt_lc_map_string_a_stat`] work with.
struct Map {
    locale: u32,
    lcid: u32,
    flags: u32,
    source: u32,
    length: u32,
    target: u32,
    size: u32,
    code_page: u32,
}

// Typed from 00ed04de
/// `__crtLCMapStringA_stat`: `ECX` the locale object (its first word the locale information), then
/// eight cdecl words: locale id, flags, source, source length, target, target size, code page and
/// "fail on invalid characters". The first call probes `LCMapStringW` (works: mode 1;
/// `ERROR_CALL_NOT_IMPLEMENTED`: mode 2). A positive length is cut after the source's first zero
/// (counting it). Mode 1: the source becomes wide (`MultiByteToWideChar`, its length first, then
/// into a buffer), is mapped with `LCMapStringW` (a sort key straight into the target when it
/// fits, answering the key's size; otherwise into a second buffer and back with
/// `WideCharToMultiByte`), and the length answered (0 on any failure). Modes 0 and 2: when the
/// locale id's ANSI code page (`___ansicp`; -1 answers 0) is the code page, `LCMapStringA`
/// straight; otherwise the source is converted to that code page (`___convertcp`), mapped into a
/// cleared buffer and converted back into the target, freeing what was converted. Any other mode
/// answers 0.
#[allow(clippy::too_many_arguments)]
pub fn crt_lc_map_string_a_stat(
    e: &mut Engine,
    locale: u32,
    lcid: u32,
    flags: u32,
    source: u32,
    length: u32,
    target: u32,
    size: u32,
    code_page: u32,
    fail_invalid: u32,
) -> u32 {
    if e.mem.u32(LC_MAP_MODE) == 0 {
        let probed = e
            .call(
                LC_MAP_STRING_W,
                &args![0u32, 0x100u32, EMPTY_WIDE, 1u32, 0u32, 0u32],
            )
            .u32();
        if probed != 0 {
            e.mem.set_u32(LC_MAP_MODE, 1);
        } else if e.call(GET_LAST_ERROR, &args![]).u32() == 0x78 {
            e.mem.set_u32(LC_MAP_MODE, 2);
        }
    }
    let length = if signed(length) > 0 {
        cut_at_zero(e, source, length)
    } else {
        length
    };
    let map = Map {
        locale,
        lcid,
        flags,
        source,
        length,
        target,
        size,
        code_page,
    };
    match e.mem.u32(LC_MAP_MODE) {
        0 | 2 => map_ansi(e, &map),
        1 => map_wide(e, &map, fail_invalid),
        _ => 0,
    }
}

/// A positive length cut after the source's first zero (`00ed053d`..`00ed055b`): the bytes up to
/// and with the zero when there is one within the length, else the length.
fn cut_at_zero(e: &Engine, source: u32, length: u32) -> u32 {
    let mut left = length;
    let mut at = source;
    loop {
        left = left.wrapping_sub(1);
        if e.mem.u8(at) == 0 {
            break;
        }
        at = at.wrapping_add(1);
        if left == 0 {
            left = u32::MAX;
            break;
        }
    }
    let cut = length.wrapping_sub(left).wrapping_sub(1);
    if signed(cut) < signed(length) {
        cut.wrapping_add(1)
    } else {
        cut
    }
}

/// Mode 1 (`00ed057d`..`00ed0713`).
fn map_wide(e: &mut Engine, m: &Map, fail_invalid: u32) -> u32 {
    let code_page = if m.code_page == 0 {
        info_word(e, m.locale, INFO_CODE_PAGE)
    } else {
        m.code_page
    };
    let wide_flags = if fail_invalid != 0 { 9u32 } else { 1 };
    let count = e
        .call(
            MULTI_BYTE_TO_WIDE_CHAR,
            &args![code_page, wide_flags, m.source, m.length, 0u32, 0u32],
        )
        .u32();
    if count == 0 {
        return 0;
    }
    with_wide_buffer(e, count, |e, wide| {
        let mut result = 0;
        let converted = e
            .call(
                MULTI_BYTE_TO_WIDE_CHAR,
                &args![code_page, 1u32, m.source, m.length, wide, count],
            )
            .u32();
        if converted != 0 {
            let mapped = e
                .call(
                    LC_MAP_STRING_W,
                    &args![m.lcid, m.flags, wide, count, 0u32, 0u32],
                )
                .u32();
            result = mapped;
            if mapped != 0 {
                if m.flags & 0x400 != 0 {
                    if m.size != 0 && signed(mapped) <= signed(m.size) {
                        e.call(
                            LC_MAP_STRING_W,
                            &args![m.lcid, m.flags, wide, count, m.target, m.size],
                        );
                    }
                } else if let Some(back) = with_wide_buffer(e, mapped, |e, buffer| {
                    let mut back = mapped;
                    let done = e
                        .call(
                            LC_MAP_STRING_W,
                            &args![m.lcid, m.flags, wide, count, buffer, mapped],
                        )
                        .u32();
                    if done != 0 {
                        let (to, room) = if m.size == 0 {
                            (0, 0)
                        } else {
                            (m.target, m.size)
                        };
                        back = e
                            .call(
                                WIDE_CHAR_TO_MULTI_BYTE,
                                &args![code_page, 0u32, buffer, mapped, to, room, 0u32, 0u32],
                            )
                            .u32();
                    }
                    typed_call!(FAMILY, 0x00ec_8e14, crt_e::freea(e, buffer));
                    back
                }) {
                    result = back;
                }
            }
        }
        typed_call!(FAMILY, 0x00ec_8e14, crt_e::freea(e, wide));
        result
    })
    .unwrap_or(0)
}

/// Modes 0 and 2 (`00ed0718`..`00ed086f`).
fn map_ansi(e: &mut Engine, m: &Map) -> u32 {
    let lcid = if m.lcid == 0 {
        info_word(e, m.locale, INFO_LCID)
    } else {
        m.lcid
    };
    let code_page = if m.code_page == 0 {
        info_word(e, m.locale, INFO_CODE_PAGE)
    } else {
        m.code_page
    };
    let ansi: u32 = typed_call!(FAMILY, 0x00ee_13e5, locale::ansicp(e, lcid));
    if ansi == u32::MAX {
        return 0;
    }
    if ansi == code_page {
        return e
            .call(
                LC_MAP_STRING_A,
                &args![lcid, m.flags, m.source, m.length, m.target, m.size],
            )
            .u32();
    }
    // The frame words `___convertcp` writes through: the source length (the exe's argument slot)
    // and the mapped length.
    e.with_stack(8, |e, words| {
        let length_word = words.addr();
        let mapped_word = length_word + 4;
        e.mem.set_u32(length_word, m.length);
        let converted: u32 = typed_call!(
            FAMILY,
            0x00ee_142e,
            locale::convertcp(e, code_page, ansi, m.source, length_word, 0, 0)
        );
        if converted == 0 {
            return 0;
        }
        let mut output = 0;
        let count = e.mem.u32(length_word);
        let mapped = e
            .call(
                LC_MAP_STRING_A,
                &args![lcid, m.flags, converted, count, 0u32, 0u32],
            )
            .u32();
        let mut result = 0;
        if signed(mapped) > 0 {
            result = with_malloca(e, mapped.wrapping_add(8), |e, buffer| {
                let _: u32 = typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, buffer, 0, mapped));
                let count = e.mem.u32(length_word);
                let done = e
                    .call(
                        LC_MAP_STRING_A,
                        &args![lcid, m.flags, converted, count, buffer, mapped],
                    )
                    .u32();
                e.mem.set_u32(mapped_word, done);
                let mut result = 0;
                if done != 0 {
                    output = typed_call!(
                        FAMILY,
                        0x00ee_142e,
                        locale::convertcp(
                            e,
                            ansi,
                            code_page,
                            buffer,
                            mapped_word,
                            m.target,
                            m.size
                        )
                    );
                    if output != 0 {
                        result = e.mem.u32(mapped_word);
                    }
                }
                typed_call!(FAMILY, 0x00ec_8e14, crt_e::freea(e, buffer));
                result
            })
            .unwrap_or(0);
        }
        e.call(FREE, &args![converted]);
        if output != 0 && output != m.target {
            e.call(FREE, &args![output]);
        }
        result
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00ed_04de,
        crt_lc_map_string_a_stat(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    )]
}
