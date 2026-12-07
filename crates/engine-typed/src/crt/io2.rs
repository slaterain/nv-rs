//! The stream positions and wide locale calls of the translation's `units/crt/io2.rs` (batch
//! core-009): `_ftelli64_nolock`, `_fseeki64_nolock`, `__crtGetLocaleInfoA_stat`, `__iswctype_l`,
//! `___crtGetStringTypeW` and `___crtLCMapStringW` (LIBCMT of MSVC 2008).
//!
//! Every call the exe makes is made: `_fileno`, `_lseeki64`, `_flush`, `errno`, `_freea`,
//! `_LocaleUpdate`'s constructor and this file's own functions are this family's (`typed_call!`);
//! `malloc` (overridable) and the Windows imports go by address. The `_LocaleUpdate` destructor is
//! inlined in the exe, as in [`text`](super::text). The `/GS` cookie checks are not modelled, as in
//! the translation.

use super::{crt_e, low_half, lowio, math, signed, stdio, thread_data, words, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `malloc` (`00ecd1c7`, overridable).
const MALLOC: u32 = 0x00ec_d1c7;
/// Import slots (KERNEL32, stdcall): `ReadFile`, `GetLocaleInfoW`, `GetLocaleInfoA`,
/// `GetLastError`, `WideCharToMultiByte`, `GetStringTypeW`, `LCMapStringW`.
const API_READ_FILE: u32 = 0x00fd_f080;
const API_GET_LOCALE_INFO_W: u32 = 0x00fd_f22c;
const API_GET_LOCALE_INFO_A: u32 = 0x00fd_f268;
const API_GET_LAST_ERROR: u32 = 0x00fd_f094;
const API_WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const API_GET_STRING_TYPE_W: u32 = 0x00fd_f230;
const API_LC_MAP_STRING_W: u32 = 0x00fd_f1d4;
/// `__pioinfo` (`01270960`: blocks of 32 `ioinfo` records of 0x40 bytes), the UTF-8 trail byte
/// counts (`_lookuptrailbytes`, `011c2790`), the wide class table (`_pwctype`, `011c1cb8`) and
/// `__crtGetLocaleInfoA_stat`'s choice of API (`01270818`: 0 unknown, 1 the wide one, 2 the narrow
/// one).
const PIOINFO: u32 = 0x0127_0960;
const TRAIL_BYTES: u32 = 0x011c_2790;
const PWCTYPE: u32 = 0x011c_1cb8;
const LOCALE_INFO_API: u32 = 0x0127_0818;
/// `EINVAL` and `ERROR_CALL_NOT_IMPLEMENTED`.
const EINVAL: u32 = 0x16;
const ERROR_CALL_NOT_IMPLEMENTED: u32 = 0x78;

/// The `ioinfo` record of handle `fh`.
fn ioinfo(e: &Engine, fh: u32) -> u32 {
    let block = e
        .mem
        .u32(PIOINFO.wrapping_add(((signed(fh) >> 5) as u32).wrapping_mul(4)));
    block.wrapping_add((fh & 0x1f) << 6)
}

/// `_lseeki64(fh, offset, origin)`.
fn seek(e: &mut Engine, fh: u32, offset: u64, origin: u32) -> u64 {
    let (low, high) = words(offset);
    typed_call!(
        FAMILY,
        0x00ee_202c,
        lowio::lseeki64(e, fh, low, high, origin)
    )
}

/// The exe's failure test on a `_lseeki64` result: a negative high word.
fn failed(position: u64) -> bool {
    signed(words(position).1) < 0
}

/// The stream's handle (`_fileno`).
fn handle_of(e: &mut Engine, stream: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_806c, crt_e::fileno(e, Ptr::new(stream)))
}

/// `errno` set to `EINVAL`.
fn einval(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
}

/// The 64-bit start position an `ioinfo` record keeps (+0x28).
fn start_position(e: &Engine, info: u32) -> u64 {
    u64::from(e.mem.u32(info.wrapping_add(0x28)))
        | u64::from(e.mem.u32(info.wrapping_add(0x2c))) << 32
}

// Typed from 00eded40
/// `_ftelli64_nolock` (cdecl: the stream): the stream's 64-bit position. The handle's position
/// (`_lseeki64(.., 0, SEEK_CUR)`, -1 when negative) less the unread count for an unbuffered stream.
/// For a buffered one in a read or write mode: a UTF-8 text handle (`ioinfo` +0x24 text mode 1 with
/// translations at +0x30) re-reads up to 0x1000 bytes from its start position (+0x28) to count the
/// characters before the buffer pointer (CR LF as one, trail bytes skipped); otherwise the buffer
/// offset (each LF of a text file counting two) is added to the position, which for a read stream
/// first goes back by the buffered bytes (measured to the end of file for text files at the end,
/// else the buffer size, plus one for a CR LF pending). UTF-16 modes halve the byte counts. A
/// stream in no mode is `EINVAL`, -1.
pub fn ftelli64_nolock(e: &mut Engine, stream: u32) -> u64 {
    const FAIL: u64 = u64::MAX;
    let fh = handle_of(e, stream);
    if signed(e.mem.u32(stream.wrapping_add(4))) < 0 {
        e.mem.set_u32(stream.wrapping_add(4), 0);
    }
    let mut filepos = seek(e, fh, 0, 1);
    if failed(filepos) {
        return FAIL;
    }
    let info = ioinfo(e, fh);
    let tmode = ((e.mem.u8(info.wrapping_add(0x24)) << 1) as i8) >> 1;
    let flag = e.mem.u32(stream.wrapping_add(0xc));
    if flag & 0x108 == 0 {
        let count = i64::from(signed(e.mem.u32(stream.wrapping_add(4)))) as u64;
        return filepos.wrapping_sub(count);
    }
    let ptr = e.mem.u32(stream);
    let base = e.mem.u32(stream.wrapping_add(8));
    let mut offset = ptr.wrapping_sub(base);
    if flag & 3 != 0 {
        if tmode == 1 && e.mem.u32(info.wrapping_add(0x30)) != 0 {
            let mut skip = offset >> 1;
            if e.mem.u32(stream.wrapping_add(4)) == 0 {
                return filepos;
            }
            let start = start_position(e, info);
            let at = seek(e, fh, start, 0);
            let info = ioinfo(e, fh);
            if at != start_position(e, info) {
                return FAIL;
            }
            let handle = e.mem.u32(info);
            return e.with_stack(0x1004, |e, frame| {
                let read = frame.addr();
                let buffer = read.wrapping_add(4);
                let ok = e
                    .call(API_READ_FILE, &args![handle, buffer, 0x1000u32, read, 0u32])
                    .u32();
                if ok == 0 {
                    return FAIL;
                }
                if failed(seek(e, fh, filepos, 0)) {
                    return FAIL;
                }
                let read = e.mem.u32(read);
                if skip > read {
                    return FAIL;
                }
                let end = buffer.wrapping_add(read);
                let mut p = buffer;
                while skip != 0 {
                    skip -= 1;
                    if p >= end {
                        break;
                    }
                    let c = e.mem.u8(p);
                    if c == 0x0d {
                        if p < end.wrapping_sub(1) && e.mem.u8(p.wrapping_add(1)) == 0x0a {
                            p = p.wrapping_add(1);
                        }
                    } else {
                        let trail =
                            i32::from(e.mem.u8(TRAIL_BYTES.wrapping_add(u32::from(c))) as i8);
                        p = p.wrapping_add(trail as u32);
                    }
                    p = p.wrapping_add(1);
                }
                u64::from(p.wrapping_sub(buffer)).wrapping_add(at)
            });
        }
        if e.mem.u8(info.wrapping_add(4)) & 0x80 != 0 {
            for p in base..ptr {
                if e.mem.u8(p) == 0x0a {
                    offset = offset.wrapping_add(1);
                }
            }
        }
    } else if flag & 0x80 == 0 {
        einval(e);
        return FAIL;
    }
    if filepos == 0 {
        return u64::from(offset);
    }
    if flag & 1 != 0 {
        let count = e.mem.u32(stream.wrapping_add(4));
        if count == 0 {
            offset = 0;
        } else {
            let mut rdcnt = ptr.wrapping_sub(base).wrapping_add(count);
            if e.mem.u8(info.wrapping_add(4)) & 0x80 != 0 {
                let eof = seek(e, fh, 0, 2);
                if eof == filepos {
                    let base = e.mem.u32(stream.wrapping_add(8));
                    let end = base.wrapping_add(rdcnt);
                    for p in base..end {
                        if e.mem.u8(p) == 0x0a {
                            rdcnt = rdcnt.wrapping_add(1);
                        }
                    }
                    if e.mem.u32(stream.wrapping_add(0xc)) & 0x2000 != 0 {
                        rdcnt = rdcnt.wrapping_add(1);
                    }
                } else {
                    if failed(seek(e, fh, filepos, 0)) {
                        return FAIL;
                    }
                    let flag = e.mem.u32(stream.wrapping_add(0xc));
                    rdcnt = if rdcnt <= 0x200 && flag & 8 != 0 && flag & 0x400 == 0 {
                        0x200
                    } else {
                        e.mem.u32(stream.wrapping_add(0x18))
                    };
                    if e.mem.u8(ioinfo(e, fh).wrapping_add(4)) & 4 != 0 {
                        rdcnt = rdcnt.wrapping_add(1);
                    }
                }
            }
            if tmode == 1 {
                rdcnt >>= 1;
            }
            filepos = filepos.wrapping_sub(u64::from(rdcnt));
        }
    }
    if tmode == 1 {
        offset >>= 1;
    }
    u64::from(offset).wrapping_add(filepos)
}

// Typed from 00edf0d6
/// `_fseeki64_nolock` (cdecl: stream, 64-bit offset as two words, origin): a stream in no mode
/// (`_flag & 0x83` clear) or an origin other than 0 to 2 is `EINVAL`, -1. Otherwise the EOF flag
/// is cleared, `SEEK_CUR` becomes `SEEK_SET` from the current position (`_ftelli64_nolock`), the
/// stream is flushed (a read-write one drops its mode; a buffered read one without `setvbuf` gets
/// the 0x200 buffer size back) and the handle seeks. Answers 0, or -1 when the seek fails.
pub fn fseeki64_nolock(e: &mut Engine, stream: u32, low: u32, high: u32, origin: u32) -> i32 {
    let flag = e.mem.u32(stream.wrapping_add(0xc));
    if flag & 0x83 == 0 || origin > 2 {
        einval(e);
        return -1;
    }
    e.mem.set_u32(stream.wrapping_add(0xc), flag & !0x10);
    let mut offset = u64::from(low) | u64::from(high) << 32;
    let mut origin = origin;
    if origin == 1 {
        let position = typed_call!(FAMILY, 0x00ed_ed40, ftelli64_nolock(e, stream));
        offset = offset.wrapping_add(position);
        origin = 0;
    }
    typed_call!(FAMILY, 0x00ec_d8e6, stdio::flush(e, Ptr::new(stream)));
    let flag = e.mem.u32(stream.wrapping_add(0xc));
    if flag & 0x80 != 0 {
        e.mem.set_u32(stream.wrapping_add(0xc), flag & !3);
    } else if flag & 1 != 0 && flag & 8 != 0 && flag & 0x400 == 0 {
        e.mem.set_u32(stream.wrapping_add(0x18), 0x200);
    }
    let fh = handle_of(e, stream);
    let (low, high) = words(seek(e, fh, offset, origin));
    if low & high == 0xffff_ffff {
        -1
    } else {
        0
    }
}

// Typed from 00ee1e2b
/// `__crtGetLocaleInfoA_stat` (cdecl: `_LocaleUpdate` object, locale id, field, buffer, size, code
/// page). The first call finds out whether `GetLocaleInfoW` works (`GetLocaleInfoW(0, 1, 0, 0)`;
/// `ERROR_CALL_NOT_IMPLEMENTED` picks the narrow API). With the narrow API (or still unknown)
/// `GetLocaleInfoA` answers. With the wide one the field is read into a wide buffer of the size it
/// asks for (on the stack up to 0x400 bytes with its 0xCCCC mark, else `malloc` with 0xDDDD;
/// `_freea` after) and converted with `WideCharToMultiByte` in the code page (the locale's when 0);
/// answers its result, or 0.
pub fn crt_get_locale_info_a_stat(
    e: &mut Engine,
    update: u32,
    lcid: u32,
    field: u32,
    buffer: u32,
    size: u32,
    code_page: u32,
) -> u32 {
    let mut api = e.mem.u32(LOCALE_INFO_API);
    if api == 0 {
        if e.call(API_GET_LOCALE_INFO_W, &args![0u32, 1u32, 0u32, 0u32])
            .u32()
            != 0
        {
            e.mem.set_u32(LOCALE_INFO_API, 1);
            api = 1;
        } else if e.call(API_GET_LAST_ERROR, &args![]).u32() == ERROR_CALL_NOT_IMPLEMENTED {
            e.mem.set_u32(LOCALE_INFO_API, 2);
            api = 2;
        } else {
            api = e.mem.u32(LOCALE_INFO_API);
        }
    }
    if api == 2 || api == 0 {
        return e
            .call(API_GET_LOCALE_INFO_A, &args![lcid, field, buffer, size])
            .u32();
    }
    if api != 1 {
        return 0;
    }
    let code_page = if code_page == 0 {
        let info = e.mem.u32(update);
        e.mem.u32(info.wrapping_add(4))
    } else {
        code_page
    };
    let count = e
        .call(API_GET_LOCALE_INFO_W, &args![lcid, field, 0u32, 0u32])
        .u32();
    if count == 0 || signed(count) <= 0 || 0xffff_ffe0 / count < 2 {
        return 0;
    }
    let bytes = count.wrapping_mul(2).wrapping_add(8);
    let convert = |e: &mut Engine, wide: u32| -> u32 {
        let mut result = 0;
        if e.call(API_GET_LOCALE_INFO_W, &args![lcid, field, wide, count])
            .u32()
            != 0
        {
            let (out, out_size) = if size == 0 { (0, 0) } else { (buffer, size) };
            result = e
                .call(
                    API_WIDE_CHAR_TO_MULTI_BYTE,
                    &args![
                        code_page,
                        0u32,
                        wide,
                        0xffff_ffffu32,
                        out,
                        out_size,
                        0u32,
                        0u32
                    ],
                )
                .u32();
        }
        typed_call!(FAMILY, 0x00ec_8e14, crt_e::freea(e, wide));
        result
    };
    if bytes <= 0x400 {
        e.with_stack(bytes, |e, block| {
            let block = block.addr();
            e.mem.set_u32(block, 0xcccc);
            convert(e, block.wrapping_add(8))
        })
    } else {
        let block = e.call(MALLOC, &args![bytes]).u32();
        if block == 0 {
            return 0;
        }
        e.mem.set_u32(block, 0xdddd);
        convert(e, block.wrapping_add(8))
    }
}

/// A `_LocaleUpdate` of `locale` in `update`.
fn update_locale(e: &mut Engine, update: u32, locale: u32) {
    typed_call!(
        FAMILY,
        0x00ec_660e,
        thread_data::locale_update(e, update, locale)
    );
}

// Typed from 00ee2332
/// `__iswctype_l` (cdecl: wide character, mask, locale): `WEOF` (0xFFFF) is 0; below 0x100 the
/// class from `_pwctype`; above, `___crtGetStringTypeW` (`CT_CTYPE1`, one character, the locale's
/// code page and LC_CTYPE handle; 0 when it fails) inside a `_LocaleUpdate`. Answers the class and
/// the mask (16 bits).
pub fn iswctype_l(e: &mut Engine, c: u32, mask: u32, locale: u32) -> u32 {
    let c16 = low_half(c);
    let mask16 = low_half(mask);
    if c16 == 0xffff {
        return 0;
    }
    if c16 < 0x100 {
        let table = e.mem.u32(PWCTYPE);
        let class = e.mem.u16(table.wrapping_add(u32::from(c16) * 2)) & mask16;
        return u32::from(class);
    }
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let slot = update.wrapping_add(0x10);
        let class = update.wrapping_add(0x14);
        e.mem.set_u32(slot, c);
        update_locale(e, update, locale);
        let info = e.mem.u32(update);
        let code_page = e.mem.u32(info.wrapping_add(4));
        let handle = e.mem.u32(info.wrapping_add(0x14));
        let ok = typed_call!(
            FAMILY,
            0x00ee_5eff,
            crt_get_string_type_w(e, update, 1u32, slot, 1u32, class, code_page, handle)
        );
        if ok == 0 {
            e.mem.set_u32(class, 0);
        }
        super::text::locale_update_release(e, update);
        u32::from(e.mem.u16(class) & mask16)
    })
}

// Typed from 00ee5eff
/// `___crtGetStringTypeW` (cdecl: locale, info type, text, count, types out, code page, locale
/// id): `GetStringTypeW(info type, text, count, types)` inside a `_LocaleUpdate`; a count below -1
/// answers 0.
#[allow(clippy::too_many_arguments)]
pub fn crt_get_string_type_w(
    e: &mut Engine,
    locale: u32,
    kind: u32,
    text: u32,
    count: u32,
    types: u32,
    _code_page: u32,
    _lcid: u32,
) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        update_locale(e, update, locale);
        let result = if signed(count) < -1 {
            0
        } else {
            e.call(API_GET_STRING_TYPE_W, &args![kind, text, count, types])
                .u32()
        };
        super::text::locale_update_release(e, update);
        result
    })
}

// Typed from 00ee4774
/// `___crtLCMapStringW` (cdecl: locale, locale id, flags, text, length, out, out size, code page):
/// a positive length is cut at the text's terminator (`wcsncnt`); then `LCMapStringW(locale id,
/// flags, text, length, out, out size)` inside a `_LocaleUpdate`.
#[allow(clippy::too_many_arguments)]
pub fn crt_lcmap_string_w(
    e: &mut Engine,
    locale: u32,
    lcid: u32,
    flags: u32,
    text: u32,
    length: u32,
    out: u32,
    out_size: u32,
    _code_page: u32,
) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        update_locale(e, update, locale);
        let mut length = length;
        if signed(length) > 0 {
            let mut left = length;
            let mut p = text;
            let mut ended = false;
            loop {
                left = left.wrapping_sub(1);
                if e.mem.u16(p) == 0 {
                    ended = true;
                    break;
                }
                p = p.wrapping_add(2);
                if left == 0 {
                    break;
                }
            }
            if !ended {
                left = 0xffff_ffff;
            }
            length = length.wrapping_sub(left).wrapping_sub(1);
        }
        let result = e
            .call(
                API_LC_MAP_STRING_W,
                &args![lcid, flags, text, length, out, out_size],
            )
            .u32();
        super::text::locale_update_release(e, update);
        result
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_ed40, ftelli64_nolock(u32) -> u64),
        entry!(0x00ed_f0d6, fseeki64_nolock(u32, u32, u32, u32) -> i32),
        entry!(0x00ee_1e2b, crt_get_locale_info_a_stat(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ee_2332, iswctype_l(u32, u32, u32) -> u32),
        entry!(0x00ee_5eff, crt_get_string_type_w(u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ee_4774, crt_lcmap_string_w(u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
