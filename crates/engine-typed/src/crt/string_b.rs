//! The runtime pieces of the translation's `units/crt/string.rs` (batch core-013):
//! `_strlwr_s_l_stat`, the lower-casing behind `_strlwr_s` and `__strlwr_s_l`, with `strnlen`,
//! `strcpy_s` and `strtok` (LIBCMT/MSVC 2008).
//!
//! `_strlwr_s_l_stat` takes its buffer as the exe does: up to 0x400 bytes (with the 8-byte mark) on
//! the stack, where its `_alloca` puts it, else from `malloc` (overridable, called by address); the
//! `_alloca` probe only moves `ESP` and is left out, and so is the `/GS` cookie check of it and of
//! `strtok`. `___crtLCMapStringA`, `_freea`, `_getptd` and the errno and report calls are this
//! family's. No floats.

use super::{signed, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `malloc` (`00ecd1c7`, overridable).
const MALLOC: u32 = 0x00ec_d1c7;
/// `LCMAP_LOWERCASE`.
const LCMAP_LOWERCASE: u32 = 0x100;
/// The locale info's code page (+4) and `LC_CTYPE` handle (+0x14).
const INFO_CODE_PAGE: u32 = 4;
const INFO_LC_CTYPE: u32 = 0x14;
/// The thread data's `_token` (+0x18), where `strtok` goes on from.
const PTD_TOKEN: u32 = 0x18;
/// `EINVAL`, `ERANGE`, `EILSEQ` and `ENOMEM`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;
const EILSEQ: u32 = 0x2a;
const ENOMEM: u32 = 0xc;

/// `errno` set to `code`, the invalid-parameter report with five zeros, and the code.
fn invalid(e: &mut Engine, code: u32) -> i32 {
    super::stdio::set_errno(e, code);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    signed(code)
}

/// `errno` set to `code`, then read back through `_errno`: the answer.
fn errno_answer(e: &mut Engine, code: u32) -> i32 {
    super::stdio::set_errno(e, code);
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    signed(e.mem.u32(slot.addr()))
}

/// `___crtLCMapStringA(locale, its LC_CTYPE handle, LCMAP_LOWERCASE, text, -1, buffer, count, its
/// code page, 1)`, the locale info read afresh.
fn map_lower(e: &mut Engine, text: u32, locale: u32, buffer: u32, count: u32) -> u32 {
    let info = e.mem.u32(locale);
    let handle = e.mem.u32(info.wrapping_add(INFO_LC_CTYPE));
    let code_page = e.mem.u32(info.wrapping_add(INFO_CODE_PAGE));
    typed_call!(
        FAMILY,
        0x00ed_0883,
        super::stat::crt_lc_map_string_a(
            e,
            locale,
            handle,
            LCMAP_LOWERCASE,
            text,
            0xffff_ffff,
            buffer,
            count,
            code_page,
            1
        )
    )
}

// Typed from 00ec8e34
/// `_strlwr_s_l_stat`, cdecl: string, size, the `_LocaleUpdate` object (whose first word is the
/// locale info). A null string, or one with no terminator within `size` bytes (the first byte then
/// cleared), is refused (`EINVAL`, the invalid-parameter report, `EINVAL`). In the C locale (no
/// `LC_CTYPE` handle) `A` to `Z` (signed byte compares) become lower case in place, answering 0.
/// Otherwise `___crtLCMapStringA` sizes the mapped string: 0 is `EILSEQ` (answering `errno`); more
/// than `size` clears the first byte and is `ERANGE` with the report. A buffer of that size and 8
/// is taken, on the stack up to 0x400 bytes (marked 0xcccc), else from `malloc` (marked 0xdddd),
/// the buffer after the mark; a size not positive or a failed `malloc` is `ENOMEM` (answering
/// `errno`). The string is mapped into it and copied back with `strcpy_s`, whose answer this is; a
/// failed mapping is `EILSEQ`. `_freea(buffer)` follows either way.
pub fn strlwr_s_l_stat(e: &mut Engine, string: Ptr, size: u32, locale: u32) -> i32 {
    let text = string.addr();
    if text == 0 {
        return invalid(e, EINVAL);
    }
    let length: u32 = typed_call!(FAMILY, 0x00ed_5d55, strnlen(e, string, size));
    if length >= size {
        e.mem.set_u8(text, 0);
        return invalid(e, EINVAL);
    }
    let info = e.mem.u32(locale);
    if e.mem.u32(info.wrapping_add(INFO_LC_CTYPE)) == 0 {
        let mut at = text;
        while e.mem.u8(at) != 0 {
            let c = e.mem.u8(at);
            if c.is_ascii_uppercase() {
                e.mem.set_u8(at, c + 0x20);
            }
            at = at.wrapping_add(1);
        }
        return 0;
    }
    let count = map_lower(e, text, locale, 0, 0);
    if count == 0 {
        return errno_answer(e, EILSEQ);
    }
    if size < count {
        e.mem.set_u8(text, 0);
        return invalid(e, ERANGE);
    }
    let fits = signed(count) > 0;
    let block_size = count.wrapping_add(8);
    if fits && block_size <= 0x400 {
        e.with_stack(block_size, |e, block| {
            let block = block.addr();
            e.mem.set_u32(block, 0xcccc);
            lower_into(e, text, size, locale, count, block + 8)
        })
    } else {
        let mut buffer = 0;
        if fits {
            let block = e.call(MALLOC, &args![block_size]).u32();
            if block != 0 {
                e.mem.set_u32(block, 0xdddd);
                buffer = block + 8;
            }
        }
        lower_into(e, text, size, locale, count, buffer)
    }
}

/// `_strlwr_s_l_stat` with its buffer chosen (0 for none).
fn lower_into(e: &mut Engine, text: u32, size: u32, locale: u32, count: u32, buffer: u32) -> i32 {
    if buffer == 0 {
        return errno_answer(e, ENOMEM);
    }
    let result = if map_lower(e, text, locale, buffer, count) != 0 {
        typed_call!(
            FAMILY,
            0x00ec_65a6,
            strcpy_s(e, Ptr::new(text), size, Ptr::new(buffer))
        )
    } else {
        super::stdio::set_errno(e, EILSEQ);
        signed(EILSEQ)
    };
    typed_call!(FAMILY, 0x00ec_8e14, super::crt_e::freea(e, buffer));
    result
}

// Typed from 00ed5d55
/// `strnlen`, cdecl: string, most: the bytes before the terminator, at most `most`; a `most` of 0
/// answers 0 without reading the string.
pub fn strnlen(e: &mut Engine, string: Ptr, most: u32) -> u32 {
    let mut length = 0u32;
    let mut at = string.addr();
    while length < most && e.mem.u8(at) != 0 {
        length += 1;
        at = at.wrapping_add(1);
    }
    length
}

// Typed from 00ec65a6
/// `strcpy_s`, cdecl: destination, size, source. A null destination or a size of 0 is refused
/// (`EINVAL`, the invalid-parameter report, `EINVAL`); a null source clears the destination's
/// first byte and is refused the same way. Otherwise the source is copied byte by byte through its
/// terminator, at most `size` bytes, answering 0; one that does not fit clears the destination's
/// first byte (the rest copied stays) and is `ERANGE` with the report.
pub fn strcpy_s(e: &mut Engine, destination: Ptr, size: u32, source: Ptr) -> i32 {
    let to = destination.addr();
    if to == 0 || size == 0 {
        return invalid(e, EINVAL);
    }
    let mut from = source.addr();
    if from == 0 {
        e.mem.set_u8(to, 0);
        return invalid(e, EINVAL);
    }
    let mut at = to;
    let mut left = size;
    loop {
        let c = e.mem.u8(from);
        e.mem.set_u8(at, c);
        at = at.wrapping_add(1);
        from = from.wrapping_add(1);
        if c == 0 {
            return 0;
        }
        left -= 1;
        if left == 0 {
            e.mem.set_u8(to, 0);
            return invalid(e, ERANGE);
        }
    }
}

// Typed from 00ecc6e6
/// `strtok`, cdecl: string, delimiters. The delimiters with their zero go into a 256-bit map; a
/// null string goes on from the thread's `_token` (`_getptd()` +0x18). Leading delimiters are
/// skipped; the token runs to the next delimiter, which becomes a zero and is stepped over, or to
/// the end. `_token` keeps where the scan stopped; the answer is the token's start, or null when it
/// is empty.
pub fn strtok(e: &mut Engine, string: Ptr, delimiters: Ptr) -> Ptr {
    let ptd: u32 = typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e));
    let mut map = [0u8; 32];
    let mut at = delimiters.addr();
    loop {
        let c = e.mem.u8(at);
        map[usize::from(c >> 3)] |= 1 << (c & 7);
        at = at.wrapping_add(1);
        if c == 0 {
            break;
        }
    }
    let delimiter = |c: u8| map[usize::from(c >> 3)] & (1 << (c & 7)) != 0;
    let mut p = string.addr();
    if p == 0 {
        p = e.mem.u32(ptd.wrapping_add(PTD_TOKEN));
    }
    loop {
        let c = e.mem.u8(p);
        if !delimiter(c) || c == 0 {
            break;
        }
        p = p.wrapping_add(1);
    }
    let start = p;
    while e.mem.u8(p) != 0 {
        if delimiter(e.mem.u8(p)) {
            e.mem.set_u8(p, 0);
            p = p.wrapping_add(1);
            break;
        }
        p = p.wrapping_add(1);
    }
    e.mem.set_u32(ptd.wrapping_add(PTD_TOKEN), p);
    Ptr::new(if start != p { start } else { 0 })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_65a6, strcpy_s(Ptr, u32, Ptr) -> i32),
        entry!(0x00ec_8e34, strlwr_s_l_stat(Ptr, u32, u32) -> i32),
        entry!(0x00ec_c6e6, strtok(Ptr, Ptr) -> Ptr),
        entry!(0x00ed_5d55, strnlen(Ptr, u32) -> u32),
    ]
}
