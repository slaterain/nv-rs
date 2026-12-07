//! The C runtime's formatted input (batch core-010, the translation's `units/crt/scanf.rs`):
//! `sscanf` on a string stream (`_vscan_fn`), the scan core `_input_l` with its character helpers
//! (`_inc`, `_un_inc`, `_whiteout`, `_hextodec`, `__check_float_string`, `_filbuf`,
//! `_ungetc_nolock`), the character classes (`isdigit`, `isspace`, `isxdigit` and their `_l`
//! forms, `_isalpha_l`, `_isupper_l`, `_islower_l`, `_isalnum_l`, `isleadbyte`, `_mbtowc_l`), the
//! `_cfltcvt_tab` set-up (`_cfltcvt_init`, `__initp_misc_cfltcvt_tab`), and the text-to-float
//! conversion `%e`/`%f`/`%g` reach through that table: `_fassign_l`, `_atodbl_l`, `_atoflt_l`,
//! `__strgtold12_l`, `__mtold12`, `_ld12tod` and `_ld12tof` (LIBCMT of MSVC 2008).
//!
//! `__recalloc_crt` (`00ed0dbe`) of the same file stays translated: it is overridable
//! (HeapReplacer), and is called by address, as are `__calloc_crt`, `free`, the
//! `MultiByteToWideChar` import, the input routine `_vscan_fn` is handed and the decoded
//! `_cfltcvt_tab` slot. `_allmul`, `memcpy`, `memset`, `strlen`, `_fileno`, `_getbuf`, `_read`,
//! `_LocaleUpdate`, `_isleadbyte_l`, `_isctype_l`, the pointer codings and the error routines are
//! this family's.
//!
//! The functions that take a register in the exe (`_inc`: the stream in `EDX`; `_whiteout`: the
//! counter in `ESI`; `__check_float_string`: the size and buffer slots in `ESI` and `EDI`;
//! `_vscan_fn`: the string in `ESI`) take it as their first word, as their translations do. The
//! locals the exe passes by address (`_input_l`'s counter, locale object, float buffer and wide
//! character; the string stream; the `_LDBL12`s) sit in stack frames of the exe's size at the
//! exe's offsets. `_input_l`, `_atodbl_l`, `_atoflt_l`, `__strgtold12_l` and `__mtold12` leave out
//! the stack cookie check (`00ec408c`), as their translations do.
//!
//! **Floats.** None: the conversion is integer arithmetic on the CRT's 12-byte `_LDBL12` (16 extra
//! mantissa bits below an 80-bit extended value), step by step as the exe does it (an exact half
//! rounds down; a denormal is rounded one bit too low and then cut). The powers of ten are read
//! from the exe's `_pow10pos` (`011c2cb0`) and `_pow10neg` (`011c2e10`), and the target formats
//! from its `FpFormatDescriptor`s (`011c2c80` double, `011c2c98` float).

use super::{
    crt_b, crt_e, locale, low_byte, low_half, low_word, math, mem, runtime, signed, stream, string,
    thread_data, unsigned, FAMILY,
};
use engine_core::abi::{Ret, RetVal};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `_input_l` (`sscanf`'s input routine), `__calloc_crt`, `__recalloc_crt` (overridable) and
/// `free` (overridable).
const INPUT_L: u32 = 0x00ed_a11e;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const RECALLOC_CRT: u32 = 0x00ed_0dbe;
const FREE: u32 = 0x00ec_d291;
/// The `MultiByteToWideChar` import slot.
const MULTI_BYTE_TO_WIDE_CHAR: u32 = 0x00fd_f128;
/// `_pctype` (the C locale's class table) and `__locale_changed`.
const PCTYPE: u32 = 0x011c_23e8;
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
/// `__pioinfo` and `__badioinfo`.
const PIOINFO: u32 = 0x0127_0960;
const BAD_IOINFO: u32 = 0x011c_26f0;
/// `_cfltcvt_tab` (ten slots) and its slot 7, `_fassign_l`.
const CFLTCVT_TAB: u32 = 0x011c_1cd4;
const CFLTCVT_FASSIGN: u32 = 0x011c_1cf0;
/// The `FpFormatDescriptor`s: max exponent, min exponent, precision, exponent width, format width,
/// bias.
const DOUBLE_FORMAT: u32 = 0x011c_2c80;
const FLOAT_FORMAT: u32 = 0x011c_2c98;
/// `_pow10pos` and `_pow10neg`: twelve-byte `_LDBL12` entries (10^1..10^7, 10^8..10^56 by 8,
/// 10^64..10^448 by 64, 10^512..10^3584 by 512, 10^4096; and their reciprocals).
const POW10_POS: u32 = 0x011c_2cb0;
const POW10_NEG: u32 = 0x011c_2e10;

/// `EINVAL` and `EILSEQ`.
const EINVAL: u32 = 0x16;
const EILSEQ: u32 = 0x2a;
/// `EOF`.
const EOF: u32 = 0xffff_ffff;

/// The locale info's `mb_cur_max`, `LC_CTYPE` handle, code page, ctype table and `lconv`.
const INFO_MB_CUR_MAX: u32 = 0xac;
const INFO_CTYPE_HANDLE: u32 = 0x14;
const INFO_CODE_PAGE: u32 = 0x4;
const INFO_CTYPE: u32 = 0xc8;
const INFO_LCONV: u32 = 0xbc;

/// A byte sign-extended to a word (`MOVSX`).
#[inline(always)]
fn sign_extend(byte: u8) -> u32 {
    unsigned(i32::from(i8::from_ne_bytes([byte])))
}

/// `errno` `EINVAL` and the invalid-parameter report with five zeros.
fn invalid(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// `_LocaleUpdate`'s constructor on the 0x10-byte object at `update`.
#[inline(always)]
fn locale_update(e: &mut Engine, update: u32, locale: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_660e,
        thread_data::locale_update(e, update, locale)
    );
}

/// `_LocaleUpdate`'s inlined destructor: when the constructor set the "updated" byte (+0x0C),
/// clears bit 1 of the thread data's (+0x08) `_ownlocale` (+0x70).
#[inline(always)]
fn release(e: &Engine, update: u32) {
    if e.mem.u8(update + 0xc) != 0 {
        let thread = e.mem.u32(update + 8);
        let own = e.mem.u32(thread.wrapping_add(0x70));
        e.mem.set_u32(thread.wrapping_add(0x70), own & 0xffff_fffd);
    }
}

/// The locale object's info word at `offset`.
#[inline(always)]
fn info_word(e: &Engine, update: u32, offset: u32) -> u32 {
    let info = e.mem.u32(update);
    e.mem.u32(info.wrapping_add(offset))
}

/// `_fileno` of the stream.
#[inline(always)]
fn fileno(e: &mut Engine, stream: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_806c, crt_e::fileno(e, Ptr::new(stream)))
}

/// The `ioinfo` entry of a handle: `__badioinfo` for -1 and -2, else its block (`SAR` by 5) and the
/// low five bits times 0x40 in it.
fn ioinfo(e: &Engine, handle: u32) -> u32 {
    if handle == EOF || handle == 0xffff_fffe {
        return BAD_IOINFO;
    }
    let block = e
        .mem
        .u32(PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4)));
    block.wrapping_add((handle & 0x1f) << 6)
}

/// A stream that is no string stream (`_flag` 0x40 clear) whose handle's `ioinfo` entry has a
/// text-mode bit (+0x24 & 0x7f) or the unicode bit (& 0x80): `_fileno` once, the entry read once
/// for each test.
fn refused(e: &mut Engine, stream: u32) -> bool {
    if e.mem.u8(stream + 0xc) & 0x40 != 0 {
        return false;
    }
    let handle = fileno(e, stream);
    e.mem.u8(ioinfo(e, handle) + 0x24) & 0x7f != 0 || e.mem.u8(ioinfo(e, handle) + 0x24) & 0x80 != 0
}

// ---- sscanf and the string stream ----------------------------------------------------------

// Typed from 00eca4a6
/// `sscanf` (LIBCMT/sscanf.c), cdecl and variadic: string, format, then however many argument
/// words the caller pushed, which go to the stack as the argument list. `_vscan_fn(_input_l,
/// format, NULL, the list)` with the string; its answer.
pub fn sscanf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let rest = &words[2..];
    let size = 4 * u32::try_from(rest.len().max(1)).expect("sscanf: too many words");
    e.with_stack(size, |e, list| {
        let list = list.addr();
        for (at, word) in (list..).step_by(4).zip(rest) {
            e.mem.set_u32(at, *word);
        }
        let result: i32 = typed_call!(
            FAMILY,
            0x00ec_a43c,
            vscan_fn(e, words[0], INPUT_L, words[1], 0u32, list)
        );
        result
    })
    .into_ret()
}

// Typed from 00eca43c
/// `_vscan_fn` (LIBCMT/sscanf.c; cdecl, the string in `ESI`: passed first): measures the string
/// (`strlen`, before the null test, as the exe does); a null string or format sets `errno` to
/// `EINVAL`, reports an invalid parameter and answers -1. Otherwise builds the string stream on its
/// stack (`_ptr` = `_base` = the string, `_cnt` = the length capped at 0x7fffffff, `_flag` =
/// `_IOREAD | _IOSTRG | _IOMYBUF` 0x49) and answers `input(stream, format, locale, args)`.
pub fn vscan_fn(
    e: &mut Engine,
    string: u32,
    input: u32,
    format: u32,
    locale: u32,
    args: u32,
) -> i32 {
    let length: u32 = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, string));
    if string == 0 || format == 0 {
        invalid(e);
        return -1;
    }
    e.with_stack(0x20, |e, stream| {
        let stream = stream.addr();
        e.mem.set_u32(stream + 0xc, 0x49);
        e.mem.set_u32(stream + 8, string);
        e.mem.set_u32(stream, string);
        e.mem.set_u32(stream + 4, length.min(0x7fff_ffff));
        signed(e.call(input, &args![stream, format, locale, args]).u32())
    })
}

// ---- Getting and ungetting characters ------------------------------------------------------

// Typed from 00eda0cb
/// `_inc` (LIBCMT/input.c; the stream in `EDX`): `_getc_nolock`: the next byte of the stream's
/// buffer (`--_cnt >= 0`), else `_filbuf`.
pub fn inc(e: &mut Engine, stream: u32) -> u32 {
    let count = e.mem.u32(stream + 4).wrapping_sub(1);
    e.mem.set_u32(stream + 4, count);
    if signed(count) < 0 {
        let c: i32 = typed_call!(FAMILY, 0x00ed_c81f, filbuf(e, Ptr::new(stream)));
        return unsigned(c);
    }
    let at = e.mem.u32(stream);
    let c = u32::from(e.mem.u8(at));
    e.mem.set_u32(stream, at.wrapping_add(1));
    c
}

// Typed from 00eda0e1
/// `_un_inc` (LIBCMT/input.c; cdecl: character, stream): `_ungetc_nolock` unless the character is
/// `EOF`. The exe leaves `EAX` as `_ungetc_nolock` (a tail jump) or untouched; no caller reads it.
pub fn un_inc(e: &mut Engine, c: u32, stream: u32) {
    if c != EOF {
        let _: i32 = typed_call!(FAMILY, 0x00ec_d4ce, ungetc_nolock(e, c, Ptr::new(stream)));
    }
}

// Typed from 00eda0f4
/// `_whiteout` (LIBCMT/input.c; the character counter's address in `ESI`, passed first, and the
/// stream): reads characters, counting each, until one is `EOF` or not white space (`isspace` of
/// its low byte), and answers it.
pub fn whiteout(e: &mut Engine, counter: u32, stream: u32) -> u32 {
    loop {
        let n = e.mem.u32(counter).wrapping_add(1);
        e.mem.set_u32(counter, n);
        let c: u32 = typed_call!(FAMILY, 0x00ed_a0cb, inc(e, stream));
        if c == EOF {
            return c;
        }
        let space: u32 = typed_call!(FAMILY, 0x00ec_8965, isspace(e, c & 0xff));
        if space == 0 {
            return c;
        }
    }
}

// Typed from 00eda0ab
/// `_hextodec` (LIBCMT/input.c; cdecl: the character, its low byte read): a digit as it is
/// (sign-extended), a letter as `(c & ~0x20) - 7`, so that `- '0'` gives its value.
pub fn hextodec(e: &mut Engine, c: u32) -> u32 {
    let byte = low_byte(c);
    let digit: u32 = typed_call!(FAMILY, 0x00ec_8860, isdigit(e, u32::from(byte)));
    let value = sign_extend(byte);
    if digit != 0 {
        value
    } else {
        (value & 0xffff_ffdf).wrapping_sub(7)
    }
}

// Typed from 00eda054
/// `__check_float_string` (LIBCMT/input.c; the buffer size's address in `ESI` and the buffer
/// pointer's address in `EDI`, passed first, then cdecl: characters used, the initial stack buffer,
/// the "allocated" flag's address): when the buffer is full, the initial buffer is replaced by a
/// zeroed heap block twice its size (`__calloc_crt(size, 2)`, the flag set to 1, the old contents
/// copied), a heap buffer is grown (`__recalloc_crt(buffer, size, 2)`), and the size doubles.
/// Answers 0 when the allocation failed (the pointer is then null only in the first case), else 1.
pub fn check_float_string(
    e: &mut Engine,
    size_at: u32,
    buffer_at: u32,
    used: u32,
    initial: u32,
    allocated_at: u32,
) -> u32 {
    let size = e.mem.u32(size_at);
    if used != size {
        return 1;
    }
    let buffer = e.mem.u32(buffer_at);
    if buffer == initial {
        let block = e.call(CALLOC_CRT, &args![size, 2u32]).u32();
        e.mem.set_u32(buffer_at, block);
        if block == 0 {
            return 0;
        }
        e.mem.set_u32(allocated_at, 1);
        let size = e.mem.u32(size_at);
        let block = e.mem.u32(buffer_at);
        let _: u32 = typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, block, initial, size));
    } else {
        let block = e.call(RECALLOC_CRT, &args![buffer, size, 2u32]).u32();
        if block == 0 {
            return 0;
        }
        e.mem.set_u32(buffer_at, block);
    }
    let size = e.mem.u32(size_at);
    e.mem.set_u32(size_at, size << 1);
    1
}

// Typed from 00edc81f
/// `_filbuf` (LIBCMT/_filbuf.c; cdecl: stream): refills a read stream's buffer and answers its
/// first byte. A null stream is an invalid parameter (`EINVAL`, -1); a stream not open for reading
/// (`_IOREAD | _IOWRT | _IORW` clear) or a string stream (`_IOSTRG`) gives `EOF`; one open for
/// writing only (`_IOWRT`) gets `_IOERR` and `EOF`. Otherwise it is marked `_IOREAD`, gets a buffer
/// (`_getbuf` unless it has one: `_IOMYBUF | _IONBF | _IOYOURBUF`, else its pointer goes back to its
/// base), and `_read`s up to `_bufsiz` bytes into it; none read sets `_IOEOF` (an error `_IOERR`),
/// clears the count and gives `EOF`. A read on a stream neither writing nor read-write whose
/// handle's `ioinfo` flags (+4) have 0x82 both set marks the stream `_IOCTRLZ`; a default-sized
/// 0x200 buffer of the stream's own (`_IOMYBUF` without `_IOSETVBUF`) grows to 0x1000 for the next
/// read. `_fileno` is called as often as the exe calls it.
pub fn filbuf(e: &mut Engine, stream: Ptr) -> i32 {
    let stream = stream.addr();
    if stream == 0 {
        invalid(e);
        return -1;
    }
    let flags = e.mem.u32(stream + 0xc);
    if flags & 0x83 == 0 || flags & 0x40 != 0 {
        return -1;
    }
    if flags & 2 != 0 {
        e.mem.set_u32(stream + 0xc, flags | 0x20);
        return -1;
    }
    let flags = flags | 1;
    e.mem.set_u32(stream + 0xc, flags);
    if flags & 0x10c == 0 {
        typed_call!(FAMILY, 0x00ed_ecf7, stream::getbuf(e, Ptr::new(stream)));
    } else {
        let base = e.mem.u32(stream + 8);
        e.mem.set_u32(stream, base);
    }
    let size = e.mem.u32(stream + 0x18);
    let base = e.mem.u32(stream + 8);
    let handle = fileno(e, stream);
    let count: i32 = typed_call!(
        FAMILY,
        0x00ed_cf0c,
        super::stdio_b::read(e, handle, Ptr::new(base), size)
    );
    let count = unsigned(count);
    e.mem.set_u32(stream + 4, count);
    if count == 0 || count == EOF {
        let bits = if count != 0 { 0x20 } else { 0x10 };
        let flags = e.mem.u32(stream + 0xc) | bits;
        e.mem.set_u32(stream + 0xc, flags);
        e.mem.set_u32(stream + 4, 0);
        return -1;
    }
    if e.mem.u32(stream + 0xc) & 0x82 == 0 {
        let entry = if fileno(e, stream) == EOF || fileno(e, stream) == 0xffff_fffe {
            BAD_IOINFO
        } else {
            let block = fileno(e, stream);
            let low = fileno(e, stream);
            e.mem
                .u32(PIOINFO.wrapping_add(unsigned(signed(block) >> 5).wrapping_mul(4)))
                .wrapping_add((low & 0x1f) << 6)
        };
        if e.mem.u8(entry.wrapping_add(4)) & 0x82 == 0x82 {
            let flags = e.mem.u32(stream + 0xc) | 0x2000;
            e.mem.set_u32(stream + 0xc, flags);
        }
    }
    if e.mem.u32(stream + 0x18) == 0x200 {
        let flags = e.mem.u32(stream + 0xc);
        if flags & 8 != 0 && flags & 0x400 == 0 {
            e.mem.set_u32(stream + 0x18, 0x1000);
        }
    }
    let at = e.mem.u32(stream);
    let count = e.mem.u32(stream + 4).wrapping_sub(1);
    e.mem.set_u32(stream + 4, count);
    let c = e.mem.u8(at);
    e.mem.set_u32(stream, at.wrapping_add(1));
    i32::from(c)
}

// Typed from 00ecd4ce
/// `_ungetc_nolock` (LIBCMT/ungetc.c; cdecl: character, stream): pushes a character back. A stream
/// that is not a string stream must not be open on a handle in a Unicode text mode (`ioinfo` +0x24:
/// the 0x7f bits or bit 0x80), else `EINVAL`, invalid parameter, `EOF`. `EOF`, or a stream neither
/// reading (`_IOREAD`) nor read-write (`_IORW`) without writing (`_IOWRT`), gives `EOF`. The stream
/// gets a buffer if it has none (`_getbuf`); at the start of the buffer with characters still
/// counted nothing can go back (`EOF`), otherwise the pointer moves back. A string stream only
/// accepts the character already there (otherwise the pointer moves forward again and `EOF`); any
/// other stream gets the character written. Then the count goes up, `_IOEOF` is cleared and
/// `_IOREAD` set, and the character's low byte is answered.
pub fn ungetc_nolock(e: &mut Engine, c: u32, stream: Ptr) -> i32 {
    let stream = stream.addr();
    if refused(e, stream) {
        invalid(e);
        return -1;
    }
    if c == EOF {
        return -1;
    }
    let low = e.mem.u8(stream + 0xc);
    if low & 1 == 0 && (low & 0x80 == 0 || low & 2 != 0) {
        return -1;
    }
    if e.mem.u32(stream + 8) == 0 {
        typed_call!(FAMILY, 0x00ed_ecf7, stream::getbuf(e, Ptr::new(stream)));
    }
    let at = e.mem.u32(stream);
    if at == e.mem.u32(stream + 8) {
        if e.mem.u32(stream + 4) != 0 {
            return -1;
        }
        e.mem.set_u32(stream, at.wrapping_add(1));
    }
    let at = e.mem.u32(stream).wrapping_sub(1);
    e.mem.set_u32(stream, at);
    if e.mem.u8(stream + 0xc) & 0x40 == 0 {
        e.mem.set_u8(at, low_byte(c));
    } else if e.mem.u8(at) != low_byte(c) {
        e.mem.set_u32(stream, at.wrapping_add(1));
        return -1;
    }
    let flags = e.mem.u32(stream + 0xc);
    let count = e.mem.u32(stream + 4).wrapping_add(1);
    e.mem.set_u32(stream + 4, count);
    e.mem.set_u32(stream + 0xc, (flags & 0xffff_ffef) | 1);
    signed(c & 0xff)
}

// ---- Character classes -----------------------------------------------------------------------

/// The `_l` forms' class test: with the locale object, `_isctype_l(c, mask, object)` for a
/// multibyte locale (`mb_cur_max` above 1), else the locale's ctype table entry masked.
fn class_l(e: &mut Engine, c: u32, locale: u32, mask: u32) -> u32 {
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        locale_update(e, update, locale);
        let result = if signed(info_word(e, update, INFO_MB_CUR_MAX)) > 1 {
            typed_call!(
                FAMILY,
                0x00ed_41e7,
                locale::isctype_l(e, signed(c), mask, update)
            )
        } else {
            let table = info_word(e, update, INFO_CTYPE);
            u32::from(e.mem.u16(table.wrapping_add(c.wrapping_mul(2)))) & mask
        };
        release(e, update);
        result
    })
}

/// The plain forms' test: while `__locale_changed` is 0, the C table `_pctype` masked; else `None`,
/// for the `_l` form with a null locale.
#[inline(always)]
fn class_c(e: &Engine, c: u32, mask: u32) -> Option<u32> {
    (e.mem.u32(LOCALE_CHANGED) == 0).then(|| {
        let table = e.mem.u32(PCTYPE);
        u32::from(e.mem.u16(table.wrapping_add(c.wrapping_mul(2)))) & mask
    })
}

// Typed from 00ec880f
/// `_isdigit_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bit 4 (`_DIGIT`).
pub fn isdigit_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 4)
}

// Typed from 00ec8860
/// `isdigit` (LIBCMT/_ctype.c; cdecl): `_pctype[c] & _DIGIT`, or `_isdigit_l(c, NULL)` once the
/// locale has changed.
pub fn isdigit(e: &mut Engine, c: u32) -> u32 {
    class_c(e, c, 4).unwrap_or_else(|| typed_call!(FAMILY, 0x00ec_880f, isdigit_l(e, c, 0u32)))
}

// Typed from 00ec8914
/// `_isspace_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bit 8 (`_SPACE`).
pub fn isspace_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 8)
}

// Typed from 00ec8965
/// `isspace` (LIBCMT/_ctype.c; cdecl): `_pctype[c] & _SPACE`, or `_isspace_l(c, NULL)` once the
/// locale has changed.
pub fn isspace(e: &mut Engine, c: u32) -> u32 {
    class_c(e, c, 8).unwrap_or_else(|| typed_call!(FAMILY, 0x00ec_8914, isspace_l(e, c, 0u32)))
}

// Typed from 00ec888e
/// `_isxdigit_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bit 0x80 (`_HEX`).
pub fn isxdigit_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 0x80)
}

// Typed from 00ec88e4
/// `isxdigit` (LIBCMT/_ctype.c; cdecl): `_pctype[c] & _HEX`, or `_isxdigit_l(c, NULL)` once the
/// locale has changed.
pub fn isxdigit(e: &mut Engine, c: u32) -> u32 {
    class_c(e, c, 0x80).unwrap_or_else(|| typed_call!(FAMILY, 0x00ec_888e, isxdigit_l(e, c, 0u32)))
}

// Typed from 00ec868b
/// `_isalpha_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bits 0x103 (`_ALPHA`).
pub fn isalpha_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 0x103)
}

// Typed from 00ec8711
/// `_isupper_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bit 1 (`_UPPER`).
pub fn isupper_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 1)
}

// Typed from 00ec8790
/// `_islower_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bit 2 (`_LOWER`).
pub fn islower_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 2)
}

// Typed from 00ec8993
/// `_isalnum_l` (LIBCMT/_ctype.c; cdecl: character, locale): class bits 0x107 (`_ALPHA |
/// _DIGIT`).
pub fn isalnum_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    class_l(e, c, locale, 0x107)
}

// Typed from 00ed41d4
/// `isleadbyte` (LIBCMT/_wctype.c; cdecl): `_isleadbyte_l(c, NULL)`.
pub fn isleadbyte(e: &mut Engine, c: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_419c, locale::isleadbyte_l(e, c, 0u32))
}

/// `errno` `EILSEQ`, -1: `_mbtowc_l`'s failure.
fn eilseq(e: &mut Engine) -> i32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EILSEQ);
    -1
}

/// `MultiByteToWideChar(code page, MB_PRECOMPOSED | MB_ERR_INVALID_CHARS, text, count, out, out
/// given)`'s answer, the code page the locale object's.
fn to_wide(e: &mut Engine, update: u32, text: u32, count: u32, out: u32) -> u32 {
    let page = info_word(e, update, INFO_CODE_PAGE);
    e.call(
        MULTI_BYTE_TO_WIDE_CHAR,
        &args![page, 9u32, text, count, out, u32::from(out != 0)],
    )
    .u32()
}

// Typed from 00ee3928
/// `_mbtowc_l` (LIBCMT/mbtowc.c; cdecl: wide out, text, size, locale): 0 for a null text, a zero
/// size or an empty text (storing a wide 0 when the text is empty). In the "C" locale (no
/// `LC_CTYPE` handle, locale info +0x14) the byte widened, 1. Otherwise a lead byte converts
/// `mb_cur_max` bytes (`MultiByteToWideChar`, when `mb_cur_max` is above 1 and the size allows) and
/// answers `mb_cur_max` (also when that fails but the size allows and a second byte is there);
/// anything else converts one byte, 1. A failure sets `errno` to `EILSEQ` and answers -1.
pub fn mbtowc_l(e: &mut Engine, out: u32, text: u32, size: u32, locale: u32) -> i32 {
    if text == 0 || size == 0 {
        return 0;
    }
    if e.mem.u8(text) == 0 {
        if out != 0 {
            e.mem.set_u16(out, 0);
        }
        return 0;
    }
    e.with_stack(0x10, |e, update| {
        let update = update.addr();
        locale_update(e, update, locale);
        let result = if info_word(e, update, INFO_CTYPE_HANDLE) == 0 {
            if out != 0 {
                let byte = e.mem.u8(text);
                e.mem.set_u16(out, u16::from(byte));
            }
            1
        } else {
            let first = u32::from(e.mem.u8(text));
            let lead: u32 =
                typed_call!(FAMILY, 0x00ed_419c, locale::isleadbyte_l(e, first, update));
            if lead != 0 {
                let max = info_word(e, update, INFO_MB_CUR_MAX);
                let converted = signed(max) > 1
                    && signed(size) >= signed(max)
                    && to_wide(e, update, text, max, out) != 0;
                if converted
                    || (size >= info_word(e, update, INFO_MB_CUR_MAX) && e.mem.u8(text + 1) != 0)
                {
                    signed(info_word(e, update, INFO_MB_CUR_MAX))
                } else {
                    eilseq(e)
                }
            } else if to_wide(e, update, text, 1, out) != 0 {
                1
            } else {
                eilseq(e)
            }
        };
        release(e, update);
        result
    })
}

// ---- _input_l ------------------------------------------------------------------------------

/// `_input_l`'s frame (`SUB ESP,0x1fc`) and the locals it passes by address, by their offset below
/// `EBP`: the `_LocaleUpdate` object, the wide character `_mbtowc_l` stores and the two bytes it
/// converts, the float text buffer's size, its "allocated on the heap" flag, its pointer, the
/// character count, the initial 0x15E-byte buffer, and the scan set's 32-byte bit table.
const IN_FRAME: u32 = 0x1fc;
const IN_LOCALE: u32 = 0x1f8;
const IN_WIDE: u32 = 0x1e8;
const IN_MULTIBYTE: u32 = 0x1e0;
const IN_FLOAT_SIZE: u32 = 0x1dc;
const IN_FLOAT_ALLOCATED: u32 = 0x1d0;
const IN_FLOAT_BUFFER: u32 = 0x1ac;
const IN_COUNT: u32 = 0x18c;
const IN_FLOAT_INITIAL: u32 = 0x184;
const IN_SCANSET: u32 = 0x24;

/// Where `_input_l` goes after a step (its labels).
#[derive(Clone, Copy, PartialEq, Debug)]
enum In {
    /// `00eda248`: the next format character (not 0).
    Format,
    /// `00edafa4`: a directive done: count it and step past its conversion character.
    Done,
    /// `00edb019`: stop at the end of the input unless `%n` follows.
    AtEnd,
    /// `00edb035`: go on unless the format has ended.
    More,
    /// `00edb041`: push the current character back and stop.
    Unget,
    /// `00edb06b`: stop.
    Stop,
}

/// `_input_l`'s state across directives.
struct Input {
    stream: u32,
    ebp: u32,
    /// The format pointer (`EDI`) and its saved copy (`EBP-0x1b8`).
    fmt: u32,
    fmt_saved: u32,
    /// The current character (`EBP-0x188`), `EOF` as 0xffffffff.
    ch: u32,
    /// Fields assigned (`EBP-0x1c4`) and directives matched (byte `EBP-0x19d`).
    assigned: u32,
    matched: u8,
    /// The argument list cursor and the one before the last argument was taken.
    args: u32,
    args_before: u32,
    /// The 64-bit number (`EBP-0x1cc`): only cleared by `ll`/`I64`, as in the exe.
    number64: u64,
}

impl Input {
    /// The character counter's address.
    fn counter(&self) -> u32 {
        self.ebp - IN_COUNT
    }

    fn count_add(&self, e: &Engine, delta: u32) {
        let at = self.counter();
        let n = e.mem.u32(at).wrapping_add(delta);
        e.mem.set_u32(at, n);
    }

    /// `INC count; _inc(stream)` into the current character.
    fn next(&mut self, e: &mut Engine) {
        self.count_add(e, 1);
        let stream = self.stream;
        self.ch = typed_call!(FAMILY, 0x00ed_a0cb, inc(e, stream));
    }

    /// `DEC count; _un_inc(ch, stream)`.
    fn back(&self, e: &mut Engine) {
        self.count_add(e, EOF);
        un_inc_call(e, self.ch, self.stream);
    }
}

/// `_un_inc(c, stream)`.
#[inline(always)]
fn un_inc_call(e: &mut Engine, c: u32, stream: u32) {
    typed_call!(FAMILY, 0x00ed_a0e1, un_inc(e, c, stream));
}

/// `isspace`, `isdigit`, `isxdigit` and `isleadbyte` of a character.
#[inline(always)]
fn is_space(e: &mut Engine, c: u32) -> bool {
    let r: u32 = typed_call!(FAMILY, 0x00ec_8965, isspace(e, c));
    r != 0
}

#[inline(always)]
fn is_digit(e: &mut Engine, c: u32) -> bool {
    let r: u32 = typed_call!(FAMILY, 0x00ec_8860, isdigit(e, c));
    r != 0
}

#[inline(always)]
fn is_xdigit(e: &mut Engine, c: u32) -> bool {
    let r: u32 = typed_call!(FAMILY, 0x00ec_88e4, isxdigit(e, c));
    r != 0
}

#[inline(always)]
fn is_leadbyte(e: &mut Engine, c: u32) -> bool {
    let r: u32 = typed_call!(FAMILY, 0x00ed_41d4, isleadbyte(e, c));
    r != 0
}

// Typed from 00eda11e
/// `_input_l` (LIBCMT/input.c; cdecl: stream, format, locale, argument list): the scan core of
/// `scanf`, `fscanf` and `sscanf`. A null format or stream, or a non-string stream open on a
/// handle in a Unicode text mode, sets `EINVAL`, reports an invalid parameter and answers -1.
///
/// White space in the format skips white space in the input (`_whiteout`, then the character
/// pushed back); other characters, and `%%`, must match the next input character (both bytes of a
/// lead byte pair), else the scan stops. A directive takes `*` (suppress), a width, and the sizes
/// `h`, `l`, `ll`, `L`, `w`, `I64`, `I32`, `I` (`N` and `F` are read and ignored); its argument is
/// taken unless suppressed. Except for `%c`, `%[` and `%n` the input's white space is skipped
/// first. Conversions:
/// - `d`, `u`, `o`, `x`, `p`, `i`: a sign, then digits (octal below '8'; hex through
///   `isxdigit`/`_hextodec`; `i` reads a `0x` prefix as hex and a leading 0 as octal, `x` skips a
///   `0x` prefix), within the width; stored as 16, 32 (`l`, `p`) or 64 bits (`ll`, `I64`,
///   multiplied through `_allmul`);
/// - `e`, `f`, `g`: a sign, digits, the locale's decimal point, digits, then `e`/`E` with a sign
///   and digits, copied to a text buffer (`__check_float_string` grows it) and converted by the
///   decoded `_cfltcvt_tab` slot `011c1cf0` (`_fassign_l`: `float`, or `double` with `l`/`L`/`h`);
/// - `c` (width 1 by default), `s` (up to white space 9..13 or ' '), `[` (a scan set, `^` negates,
///   `]` first is a member, `a-b` a range): bytes, or with `l`/`w`/`C`/`S` wide characters through
///   `_mbtowc_l`; `s` and `[` add a terminating 0;
/// - `n`: the characters read so far (16 or 32 bits; 64 bits are the cleared number);
/// - anything else must match the input character literally.
///
/// A heap float buffer is freed at the end. Answers the number of fields assigned; -1 when the
/// input ended before any directive matched.
pub fn input_l(e: &mut Engine, stream: u32, format: u32, locale: u32, args: u32) -> i32 {
    e.with_stack(IN_FRAME, |e, frame| {
        let ebp = frame.addr() + IN_FRAME;
        e.mem.set_u32(ebp - IN_FLOAT_BUFFER, ebp - IN_FLOAT_INITIAL);
        e.mem.set_u32(ebp - IN_FLOAT_SIZE, 0x15e);
        e.mem.set_u32(ebp - IN_FLOAT_ALLOCATED, 0);
        e.mem.set_u32(ebp - IN_WIDE, 0);
        if format == 0 || stream == 0 || refused(e, stream) {
            invalid(e);
            return -1;
        }
        let update = ebp - IN_LOCALE;
        locale_update(e, update, locale);
        let mut s = Input {
            stream,
            ebp,
            fmt: format,
            fmt_saved: format,
            ch: 0,
            assigned: 0,
            matched: 0,
            args,
            args_before: 0,
            number64: 0,
        };
        e.mem.set_u32(s.counter(), 0);
        if e.mem.u8(format) == 0 {
            release(e, update);
            return 0;
        }
        let mut step = In::Format;
        loop {
            step = match step {
                In::Format => input_format(e, &mut s),
                In::Done => {
                    s.matched = s.matched.wrapping_add(1);
                    s.fmt_saved = s.fmt_saved.wrapping_add(1);
                    s.fmt = s.fmt_saved;
                    In::AtEnd
                }
                In::AtEnd => {
                    if s.ch != EOF {
                        In::More
                    } else if e.mem.u8(s.fmt) != b'%'
                        || e.mem.u8(s.fmt_saved.wrapping_add(1)) != b'n'
                    {
                        In::Stop
                    } else {
                        s.fmt = s.fmt_saved;
                        In::More
                    }
                }
                In::More => {
                    if e.mem.u8(s.fmt) != 0 {
                        In::Format
                    } else {
                        In::Stop
                    }
                }
                In::Unget => {
                    un_inc_call(e, s.ch, s.stream);
                    In::Stop
                }
                In::Stop => break,
            };
        }
        if e.mem.u32(ebp - IN_FLOAT_ALLOCATED) == 1 {
            let buffer = e.mem.u32(ebp - IN_FLOAT_BUFFER);
            e.call(FREE, &args![buffer]);
        }
        let result = if s.ch == EOF && s.assigned == 0 && s.matched == 0 {
            EOF
        } else {
            s.assigned
        };
        release(e, update);
        signed(result)
    })
}

/// `00eda248`: one format character: white space, a literal, or a directive.
fn input_format(e: &mut Engine, s: &mut Input) -> In {
    let c = e.mem.u8(s.fmt);
    if is_space(e, u32::from(c)) {
        s.count_add(e, EOF);
        let counter = s.counter();
        let stream = s.stream;
        let r: u32 = typed_call!(FAMILY, 0x00ed_a0f4, whiteout(e, counter, stream));
        un_inc_call(e, r, stream);
        loop {
            s.fmt = s.fmt.wrapping_add(1);
            let next = e.mem.u8(s.fmt);
            if !is_space(e, u32::from(next)) {
                break;
            }
        }
        return In::More;
    }
    let c = e.mem.u8(s.fmt);
    if c == b'%' {
        if e.mem.u8(s.fmt.wrapping_add(1)) != b'%' {
            return input_directive(e, s);
        }
        s.fmt = s.fmt.wrapping_add(1);
    }
    // 00edafc7: a literal character.
    s.count_add(e, 1);
    let stream = s.stream;
    let first: u32 = typed_call!(FAMILY, 0x00ed_a0cb, inc(e, stream));
    let want = u32::from(e.mem.u8(s.fmt));
    s.fmt = s.fmt.wrapping_add(1);
    s.ch = first;
    s.fmt_saved = s.fmt;
    if want != first {
        un_inc_call(e, first, stream);
        return In::Stop;
    }
    if is_leadbyte(e, first & 0xff) {
        s.count_add(e, 1);
        let second: u32 = typed_call!(FAMILY, 0x00ed_a0cb, inc(e, stream));
        let want = u32::from(e.mem.u8(s.fmt));
        s.fmt = s.fmt.wrapping_add(1);
        s.fmt_saved = s.fmt;
        if want != second {
            un_inc_call(e, second, stream);
            un_inc_call(e, first, stream);
            return In::Stop;
        }
        s.count_add(e, EOF);
    }
    In::AtEnd
}

/// One directive's flags (the locals `_input_l` clears at `00eda29f`).
struct Directive {
    suppress: i8,
    long_one: i8,
    wide_char: i8,
    wide: bool,
    negative: bool,
    reject: u8,
    started: u32,
    width_set: u32,
    width: i32,
    i64: u32,
    start: u32,
    arg: u32,
    kind: u32,
    /// `BL`: the width ran out while reading a prefix.
    ended: u8,
}

/// `00eda29f`: a `%` directive: its flags, width and sizes, its argument, the white space before
/// it, and its conversion.
fn input_directive(e: &mut Engine, s: &mut Input) -> In {
    let mut d = Directive {
        suppress: 0,
        long_one: 1,
        wide_char: 0,
        wide: false,
        negative: false,
        reject: 0,
        started: 0,
        width_set: 0,
        width: 0,
        i64: 0,
        start: 0,
        arg: 0,
        kind: 0,
        ended: 0,
    };
    loop {
        s.fmt = s.fmt.wrapping_add(1);
        let c = u32::from(e.mem.u8(s.fmt));
        let done = if is_digit(e, c) {
            d.width_set = d.width_set.wrapping_add(1);
            d.width = d
                .width
                .wrapping_mul(10)
                .wrapping_add(signed(c).wrapping_sub(0x30));
            false
        } else {
            match c {
                0x68 => {
                    d.long_one = d.long_one.wrapping_sub(1);
                    d.wide_char = d.wide_char.wrapping_sub(1);
                    false
                }
                0x6c => {
                    if e.mem.u8(s.fmt.wrapping_add(1)) == b'l' {
                        d.i64 = d.i64.wrapping_add(1);
                        s.fmt = s.fmt.wrapping_add(1);
                        s.number64 = 0;
                    } else {
                        d.long_one = d.long_one.wrapping_add(1);
                        d.wide_char = d.wide_char.wrapping_add(1);
                    }
                    false
                }
                0x77 => {
                    d.wide_char = d.wide_char.wrapping_add(1);
                    false
                }
                0x4e | 0x46 => false,
                0x2a => {
                    d.suppress = d.suppress.wrapping_add(1);
                    false
                }
                0x49 => {
                    let next = e.mem.u8(s.fmt.wrapping_add(1));
                    let after = |e: &Engine| e.mem.u8(s.fmt.wrapping_add(2));
                    if next == b'6' && after(e) == b'4' {
                        d.i64 = d.i64.wrapping_add(1);
                        s.fmt = s.fmt.wrapping_add(2);
                        s.number64 = 0;
                        false
                    } else if next == b'3' && after(e) == b'2' {
                        s.fmt = s.fmt.wrapping_add(2);
                        false
                    } else {
                        !matches!(next, b'd' | b'i' | b'o' | b'x' | b'X')
                    }
                }
                0x4c => {
                    d.long_one = d.long_one.wrapping_add(1);
                    false
                }
                _ => true,
            }
        };
        if done {
            break;
        }
    }
    s.fmt_saved = s.fmt;
    if d.suppress == 0 {
        d.arg = e.mem.u32(s.args);
        s.args_before = s.args;
        s.args = s.args.wrapping_add(4);
    }
    if d.wide_char == 0 {
        let c = e.mem.u8(s.fmt);
        d.wide_char = if c == b'S' || c == b'C' { 1 } else { -1 };
    }
    d.kind = u32::from(e.mem.u8(s.fmt)) | 0x20;
    if d.kind != 0x6e {
        if d.kind == 0x63 || d.kind == 0x7b {
            s.next(e);
        } else {
            let counter = s.counter();
            let stream = s.stream;
            s.ch = typed_call!(FAMILY, 0x00ed_a0f4, whiteout(e, counter, stream));
        }
        if s.ch == EOF {
            return In::Stop;
        }
    }
    if d.width_set != 0 && d.width == 0 {
        return In::Unget;
    }
    match d.kind {
        0x70 => {
            d.long_one = 1;
            input_integer(e, s, &mut d, true)
        }
        0x73 => input_chars(e, s, &mut d, false),
        0x75 | 0x6f | 0x64 => input_integer(e, s, &mut d, true),
        0x78 => input_integer(e, s, &mut d, false),
        0x7b => input_scanset(e, s, &mut d),
        0x63 => {
            if d.width_set == 0 {
                d.width = d.width.wrapping_add(1);
                d.width_set = 1;
            }
            input_chars(e, s, &mut d, false)
        }
        0x65..=0x67 => input_float(e, s, &mut d),
        0x69 => {
            d.kind = 0x64;
            input_integer(e, s, &mut d, false)
        }
        0x6e => {
            if d.suppress != 0 {
                return In::Done;
            }
            let count = e.mem.u32(s.counter());
            input_store(e, s, &d, count)
        }
        _ => {
            // 00edaa66: the conversion character must match the input.
            if u32::from(e.mem.u8(s.fmt_saved)) != s.ch {
                return In::Unget;
            }
            s.matched = s.matched.wrapping_sub(1);
            if d.suppress == 0 {
                s.args = s.args_before;
            }
            In::Done
        }
    }
}

/// `00edaa99`: `%[`: the scan set's bit table (`memset` to zeros, `^` negates, `]` first is a
/// member, `a-b` a range in either order), then [`input_chars`].
fn input_scanset(e: &mut Engine, s: &mut Input, d: &mut Directive) -> In {
    if d.wide_char > 0 {
        d.wide = true;
    }
    let mut at = s.fmt.wrapping_add(1);
    if e.mem.u8(at) == b'^' {
        at = at.wrapping_add(1);
        d.reject = 0xff;
    }
    let table = s.ebp - IN_SCANSET;
    let _: u32 = typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, table, 0u32, 0x20u32));
    let set = |e: &Engine, bit: u32| {
        let byte = table.wrapping_add(bit >> 3);
        let v = e.mem.u8(byte) | (1u8 << (bit & 7));
        e.mem.set_u8(byte, v);
    };
    // The previous character (`DL`): a `]` taken first, else `EBP-0x1d1`, cleared and never set.
    let mut last = if e.mem.u8(at) == b']' {
        at = at.wrapping_add(1);
        e.mem.set_u8(table + 0xb, 0x20);
        b']'
    } else {
        0
    };
    loop {
        let c = e.mem.u8(at);
        if c == b']' {
            break;
        }
        at = at.wrapping_add(1);
        if c == b'-' && last != 0 && e.mem.u8(at) != b']' {
            let upper = e.mem.u8(at);
            at = at.wrapping_add(1);
            let (low, high) = if last >= upper {
                (upper, last)
            } else {
                (last, upper)
            };
            // `SUB AL,DL; INC AL`: the count is a byte, so 0x00-0xff counts 0 and runs on.
            let mut bit = u32::from(low);
            let mut n = u32::from(high.wrapping_sub(low).wrapping_add(1));
            loop {
                set(e, bit);
                bit = bit.wrapping_add(1);
                n = n.wrapping_sub(1);
                if n == 0 {
                    break;
                }
            }
            last = 0;
        } else {
            set(e, u32::from(c));
            last = c;
        }
    }
    // The exe tests the ']' it stopped on for 0 (never true): nothing to do here.
    s.fmt_saved = at;
    input_chars(e, s, d, true)
}

/// `00edaf78`: stores an integer result (the 64-bit number, the 32-bit `value`, or its low 16
/// bits).
fn input_store(e: &mut Engine, s: &Input, d: &Directive, value: u32) -> In {
    if d.i64 != 0 {
        e.mem.set_u32(d.arg, low_word(s.number64));
        e.mem
            .set_u32(d.arg.wrapping_add(4), low_word(s.number64 >> 32));
    } else if d.long_one != 0 {
        e.mem.set_u32(d.arg, value);
    } else {
        e.mem.set_u16(d.arg, low_half(value));
    }
    In::Done
}

/// `00eda909`: `%c`, `%s` and `%[` (`scanset` true for `%[`, whose table [`input_scanset`] built).
fn input_chars(e: &mut Engine, s: &mut Input, d: &mut Directive, scanset: bool) -> In {
    // 00eda8f9 (`%c`, `%s`; `%[` set its own at 00edaa99).
    if !scanset && d.wide_char > 0 {
        d.wide = true;
    }
    s.back(e);
    let mut out = d.arg;
    d.start = out;
    let finished = loop {
        if d.width_set != 0 {
            let w = d.width;
            d.width = d.width.wrapping_sub(1);
            if w == 0 {
                break false;
            }
        }
        s.next(e);
        let c = s.ch;
        if c == EOF {
            break true;
        }
        let take = match d.kind {
            0x63 => true,
            0x73 => !(9..=0xd).contains(&signed(c)) && c != 0x20,
            0x7b => {
                let byte = e
                    .mem
                    .u8((s.ebp - IN_SCANSET).wrapping_add(unsigned(signed(c) >> 3)));
                let bits = sign_extend(byte) ^ sign_extend(d.reject);
                bits & (1u32 << (c & 7)) != 0
            }
            _ => false,
        };
        if !take {
            break true;
        }
        if d.suppress != 0 {
            d.start = d.start.wrapping_add(1);
        } else if d.wide {
            let multibyte = s.ebp - IN_MULTIBYTE;
            e.mem.set_u8(multibyte, low_byte(c));
            if is_leadbyte(e, c & 0xff) {
                s.count_add(e, 1);
                let stream = s.stream;
                let second: u32 = typed_call!(FAMILY, 0x00ed_a0cb, inc(e, stream));
                e.mem.set_u8(multibyte + 1, low_byte(second));
            }
            let wide = s.ebp - IN_WIDE;
            e.mem.set_u32(wide, 0x3f);
            let update = s.ebp - IN_LOCALE;
            let max = info_word(e, update, INFO_MB_CUR_MAX);
            let _: i32 = typed_call!(
                FAMILY,
                0x00ee_3928,
                mbtowc_l(e, wide, multibyte, max, update)
            );
            let w = e.mem.u16(wide);
            e.mem.set_u16(out, w);
            out = out.wrapping_add(2);
            d.arg = out;
        } else {
            e.mem.set_u8(out, low_byte(c));
            out = out.wrapping_add(1);
            d.arg = out;
        }
    };
    if finished {
        // 00edac6a
        s.back(e);
    }
    // 00edac79
    if d.start == out {
        return In::Stop;
    }
    if d.suppress != 0 {
        return In::Done;
    }
    s.assigned = s.assigned.wrapping_add(1);
    if d.kind == 0x63 {
        return In::Done;
    }
    if d.wide {
        e.mem.set_u16(d.arg, 0);
    } else {
        e.mem.set_u8(d.arg, 0);
    }
    In::Done
}

/// `00edacd3` (`signed_entry`: `d`, `o`, `u`, `p`) and `00eda51d` (`x`, and `i` as `d`): the sign,
/// a prefix, the digits and the store.
fn input_integer(e: &mut Engine, s: &mut Input, d: &mut Directive, signed_entry: bool) -> In {
    let sign = s.ch == 0x2d || s.ch == 0x2b;
    if s.ch == 0x2d {
        d.negative = true;
    }
    if sign {
        d.width = d.width.wrapping_sub(1);
        if d.width == 0 && d.width_set != 0 {
            d.ended = 1;
        } else {
            s.next(e);
        }
    }
    if !signed_entry && s.ch == 0x30 {
        // 00edab9d: a 0 prefix.
        s.next(e);
        let c = low_byte(s.ch);
        if c == b'x' || c == b'X' {
            s.next(e);
            if d.width_set != 0 {
                d.width = d.width.wrapping_sub(2);
                if d.width < 1 {
                    d.ended = d.ended.wrapping_add(1);
                }
            }
            d.kind = 0x78;
        } else {
            d.started = 1;
            if d.kind == 0x78 {
                s.back(e);
                s.ch = 0x30;
            } else {
                if d.width_set != 0 {
                    d.width = d.width.wrapping_sub(1);
                    if d.width == 0 {
                        d.ended = d.ended.wrapping_add(1);
                    }
                }
                d.kind = 0x6f;
            }
        }
    }
    // 00edad15: the digits, into the 64-bit number or a word.
    let hex = d.kind == 0x78 || d.kind == 0x70;
    let mut value = d.start;
    if d.ended == 0 {
        let mut unget = true;
        loop {
            if hex {
                if !is_xdigit(e, s.ch & 0xff) {
                    break;
                }
                if d.i64 != 0 {
                    s.number64 <<= 4;
                } else {
                    value <<= 4;
                }
                s.ch = typed_call!(FAMILY, 0x00ed_a0ab, hextodec(e, s.ch));
            } else {
                if !is_digit(e, s.ch & 0xff) {
                    break;
                }
                if d.kind == 0x6f {
                    if signed(s.ch) >= 0x38 {
                        break;
                    }
                    if d.i64 != 0 {
                        s.number64 <<= 3;
                    } else {
                        value <<= 3;
                    }
                } else if d.i64 != 0 {
                    let number = s.number64;
                    s.number64 = typed_call!(FAMILY, 0x00ec_c300, math::allmul(e, number, 10u64));
                } else {
                    value = value.wrapping_mul(10);
                }
            }
            d.started = d.started.wrapping_add(1);
            if d.i64 != 0 {
                let digit = sign_extend_word(s.ch.wrapping_sub(0x30));
                s.number64 = s.number64.wrapping_add(digit);
            } else {
                value = value.wrapping_add(s.ch).wrapping_sub(0x30);
            }
            if d.width_set != 0 {
                d.width = d.width.wrapping_sub(1);
                if d.width == 0 {
                    unget = false;
                    break;
                }
            }
            s.next(e);
        }
        if unget {
            s.back(e);
        }
    }
    if d.negative {
        if d.i64 != 0 {
            s.number64 = s.number64.wrapping_neg();
        } else {
            value = value.wrapping_neg();
        }
    }
    // 00edaf46 ('F' cannot come here: the conversion character was OR'd with 0x20).
    if d.started == 0 {
        return In::Stop;
    }
    if d.suppress != 0 {
        return In::Done;
    }
    s.assigned = s.assigned.wrapping_add(1);
    input_store(e, s, d, value)
}

/// A word sign-extended to 64 bits (`CDQ`), as the 64-bit digit loop adds a digit.
#[inline(always)]
fn sign_extend_word(word: u32) -> u64 {
    u64::from_ne_bytes(i64::from(signed(word)).to_ne_bytes())
}

/// `00eda536`: `%e`, `%f`, `%g`: the text into the float buffer, then `_fassign_l` through the
/// decoded `_cfltcvt_tab` slot.
fn input_float(e: &mut Engine, s: &mut Input, d: &mut Directive) -> In {
    let ebp = s.ebp;
    let size_at = ebp - IN_FLOAT_SIZE;
    let buffer_at = ebp - IN_FLOAT_BUFFER;
    let initial = ebp - IN_FLOAT_INITIAL;
    let allocated_at = ebp - IN_FLOAT_ALLOCATED;
    let put = |e: &Engine, at: u32, c: u8| {
        let buffer = e.mem.u32(buffer_at);
        e.mem.set_u8(buffer.wrapping_add(at), c);
    };
    let check = |e: &mut Engine, used: u32| -> bool {
        let ok: u32 = typed_call!(
            FAMILY,
            0x00ed_a054,
            check_float_string(e, size_at, buffer_at, used, initial, allocated_at)
        );
        ok != 0
    };
    // A width step: true while the width (before the step) was not 0.
    let width_left = |d: &mut Directive| {
        let w = d.width;
        d.width = d.width.wrapping_sub(1);
        w != 0
    };
    let mut used = 0u32;
    if s.ch == 0x2d {
        put(e, 0, b'-');
        used = 1;
    }
    if s.ch == 0x2d || s.ch == 0x2b {
        d.width = d.width.wrapping_sub(1);
        s.next(e);
    }
    if d.width_set == 0 {
        d.width = -1;
    }
    // The digit loops at 00eda58c, 00eda693 and 00eda7ff.
    let digits = |e: &mut Engine, s: &mut Input, d: &mut Directive, used: &mut u32| -> bool {
        while is_digit(e, s.ch & 0xff) && width_left(d) {
            d.started = d.started.wrapping_add(1);
            put(e, *used, low_byte(s.ch));
            *used += 1;
            if !check(e, *used) {
                return false;
            }
            s.next(e);
        }
        true
    };
    if !digits(e, s, d, &mut used) {
        return In::Stop;
    }
    let lconv = info_word(e, ebp - IN_LOCALE, INFO_LCONV);
    let point = e.mem.u8(e.mem.u32(lconv));
    d.reject = point;
    if point == low_byte(s.ch) && width_left(d) {
        s.next(e);
        put(e, used, point);
        used += 1;
        if !check(e, used) || !digits(e, s, d, &mut used) {
            return In::Stop;
        }
    }
    if d.started != 0 && (s.ch == 0x65 || s.ch == 0x45) && width_left(d) {
        put(e, used, b'e');
        used += 1;
        if !check(e, used) {
            return In::Stop;
        }
        s.next(e);
        let sign = s.ch == 0x2d || s.ch == 0x2b;
        if s.ch == 0x2d {
            put(e, used, b'-');
            used += 1;
            if !check(e, used) {
                return In::Stop;
            }
        }
        if sign {
            if width_left(d) {
                s.next(e);
            } else {
                d.width = 0;
            }
        }
        if !digits(e, s, d, &mut used) {
            return In::Stop;
        }
    }
    // 00eda875
    s.back(e);
    if d.started == 0 {
        return In::Stop;
    }
    if d.suppress != 0 {
        return In::Done;
    }
    s.assigned = s.assigned.wrapping_add(1);
    put(e, used, 0);
    let buffer = e.mem.u32(buffer_at);
    let flag = unsigned(i32::from(d.long_one) - 1);
    let encoded = e.mem.u32(CFLTCVT_FASSIGN);
    let fassign: u32 = typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded));
    e.call(fassign, &args![flag, d.arg, buffer, ebp - IN_LOCALE]);
    In::Done
}

// ---- The float conversion table ------------------------------------------------------------

// Typed from 00ec5eed
/// `_cfltcvt_init` (LIBCMT/cmiscdat.c; called by `_fpmath`): fills `_cfltcvt_tab` with the
/// floating-point helpers (`_cfltcvt` twice, `_cropzeros`, `_fassign`, `_forcdecpt`, `_positive`,
/// `_cldcvt`, `_fassign_l`, `_cropzeros_l`, `_forcdecpt_l`), plain; `__initp_misc_cfltcvt_tab`
/// encodes them afterwards.
pub fn cfltcvt_init(e: &mut Engine) {
    const HELPERS: [u32; 10] = [
        0x00ed_246b,
        0x00ed_1b35,
        0x00ed_1ae9,
        0x00ed_1b22,
        0x00ed_1a8b,
        0x00ed_246b,
        0x00ed_23e3,
        0x00ed_1aa7,
        0x00ed_1a09,
        0x00ed_1996,
    ];
    for (slot, helper) in (CFLTCVT_TAB..).step_by(4).zip(HELPERS) {
        e.mem.set_u32(slot, helper);
    }
}

// Typed from 00ed248e
/// `__initp_misc_cfltcvt_tab` (LIBCMT/cmiscdat.c; `__cinit` calls it after `_fpmath`): each of the
/// ten `_cfltcvt_tab` slots replaced by `__encode_pointer` of itself, in order.
pub fn initp_misc_cfltcvt_tab(e: &mut Engine) {
    for slot in (CFLTCVT_TAB..CFLTCVT_TAB + 0x28).step_by(4) {
        let value = e.mem.u32(slot);
        let encoded: u32 = typed_call!(FAMILY, 0x00ed_0f17, crt_b::encode_pointer(e, value));
        e.mem.set_u32(slot, encoded);
    }
}

// ---- Text to float -------------------------------------------------------------------------

// Typed from 00ed1aa7
/// `_fassign_l` (LIBCMT/cvt.c; cdecl: flag, argument, text, locale): with a flag the text as a
/// `double` (`_atodbl_l`, into an 8-byte local) stored at `argument`, else as a `float`
/// (`_atoflt_l`, into the flag's own stack slot) stored there. The conversion's status is not
/// looked at.
pub fn fassign_l(e: &mut Engine, flag: u32, argument: u32, text: u32, locale: u32) {
    if flag != 0 {
        e.with_stack(8, |e, value| {
            let value = value.addr();
            let _: u32 = typed_call!(FAMILY, 0x00ee_177b, atodbl_l(e, value, text, locale));
            let low = e.mem.u32(value);
            e.mem.set_u32(argument, low);
            let high = e.mem.u32(value + 4);
            e.mem.set_u32(argument.wrapping_add(4), high);
        });
    } else {
        e.with_stack(4, |e, value| {
            let value = value.addr();
            let _: u32 = typed_call!(FAMILY, 0x00ee_1823, atoflt_l(e, value, text, locale));
            let bits = e.mem.u32(value);
            e.mem.set_u32(argument, bits);
        });
    }
}

/// `_atodbl_l` and `_atoflt_l` (the same code with `_ld12tod` or `_ld12tof`): the text to
/// `_LDBL12` (`__strgtold12_l` with no scale, decimal point or implicit exponent and the low word
/// dropped before scaling), then to the result. Answers `_UNDERFLOW` 4 when the text's exponent was
/// below the range or the conversion underflowed, `_OVERFLOW` 3 when above it or the conversion
/// overflowed, else 0. Frame: the `_LocaleUpdate` object at `EBP-0x24`, the end pointer at
/// `EBP-0x28`, the `_LDBL12` at `EBP-0x10`.
fn ato_l(e: &mut Engine, result: u32, text: u32, locale: u32, double: bool) -> u32 {
    e.with_stack(0x28, |e, frame| {
        let ebp = frame.addr() + 0x28;
        let update = ebp - 0x24;
        locale_update(e, update, locale);
        let value = ebp - 0x10;
        let end = ebp - 0x28;
        let flags: u32 = typed_call!(
            FAMILY,
            0x00ed_b182,
            strgtold12_l(e, value, end, text, 0u32, 0i32, 0i32, 0u32, update)
        );
        let status: u32 = if double {
            typed_call!(FAMILY, 0x00ee_3a59, ld12tod(e, value, result))
        } else {
            typed_call!(FAMILY, 0x00ee_3f9d, ld12tof(e, value, result))
        };
        let answer = if flags & 1 != 0 {
            4
        } else if flags & 2 != 0 || status == 1 {
            3
        } else if status == 2 {
            4
        } else {
            0
        };
        release(e, update);
        answer
    })
}

// Typed from 00ee177b
/// `_atodbl_l` (LIBCMT/atodbl.c; cdecl: result, text, locale): the text as a `double` (see
/// [`ato_l`]).
pub fn atodbl_l(e: &mut Engine, result: u32, text: u32, locale: u32) -> u32 {
    ato_l(e, result, text, locale, true)
}

// Typed from 00ee1823
/// `_atoflt_l` (LIBCMT/atodbl.c; cdecl: result, text, locale): the text as a `float` (see
/// [`ato_l`]).
pub fn atoflt_l(e: &mut Engine, result: u32, text: u32, locale: u32) -> u32 {
    ato_l(e, result, text, locale, false)
}

/// `__strgtold12_l`'s frame: its size and the digits (up to 25 bytes from `EBP-0x20`) and the
/// mantissa `_LDBL12` (`EBP-0x3c`), by their offset below `EBP`.
const ST_FRAME: u32 = 0x7c;
const ST_DIGITS: u32 = 0x20;
const ST_VALUE: u32 = 0x3c;

/// A `_LDBL12` in a local: its low word (+0), its middle words (+2, +6) and its sign and exponent
/// word (+0xa), as bytes, read and written at the byte offsets the exe uses. Two bytes more: the
/// product's last partial sum carries into the word after it (+0xc), which the exe has there (the
/// first digits, no longer read) and nothing reads.
#[derive(Clone, Copy)]
struct Ld12([u8; 14]);

impl Ld12 {
    fn read(e: &Engine, at: u32) -> Ld12 {
        let mut bytes = [0u8; 14];
        e.mem.read(at, &mut bytes[..12]);
        Ld12(bytes)
    }

    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.0[at], self.0[at + 1]])
    }

    fn u32(&self, at: usize) -> u32 {
        u32::from_le_bytes([self.0[at], self.0[at + 1], self.0[at + 2], self.0[at + 3]])
    }

    fn set_u16(&mut self, at: usize, value: u16) {
        self.0[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn set_u32(&mut self, at: usize, value: u32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// Where `__strgtold12_l`'s state machine goes after a character.
#[derive(Clone, Copy)]
enum StGo {
    /// 00edb209: read the next character.
    Read,
    /// 00edb228: step back onto the character and read it again in the new state.
    Back,
    /// 00edb3e2: the number ends at the character just read.
    EndBack,
    /// 00edb40d: the number ends at the current pointer.
    End,
    /// 00edb2f1: the number ends at the saved pointer (the start, or the exponent letter).
    EndSaved,
}

/// 00edb29e: `D`, `E`, `d`, `e` start the exponent (state 6); anything else ends the number at the
/// character just read.
fn exponent_letter(c: u8, state: &mut u32) -> StGo {
    if matches!(c, b'D' | b'E' | b'd' | b'e') {
        *state = 6;
        StGo::Read
    } else {
        StGo::EndBack
    }
}

/// 00edb331: a sign starts an implicit exponent (state 11, stepping back onto it); otherwise
/// [`exponent_letter`].
fn sign_or_letter(c: u8, p: &mut u32, state: &mut u32) -> StGo {
    if c == b'+' || c == b'-' {
        *p = p.wrapping_sub(1);
        *state = 0xb;
        return StGo::Read;
    }
    exponent_letter(c, state)
}

/// The decimal point character: `*locale->locinfo->lconv->decimal_point`.
fn decimal_point(e: &Engine, locale: u32) -> u8 {
    let lconv = info_word(e, locale, INFO_LCONV);
    e.mem.u8(e.mem.u32(lconv))
}

// Typed from 00edb182
/// `__strgtold12_l` (LIBCMT/strgtold.c; cdecl: result, end, text, mult12, scale, decpt, implicit_E,
/// locale): parses a decimal floating-point number into a `_LDBL12`. A null locale is an invalid
/// parameter (`EINVAL`) and answers 0 with nothing stored.
///
/// Skips ' ', '\t', '\n', '\r', then a state machine reads a sign, digits, the locale's decimal
/// point (locale info +0xBC), digits, and an exponent (`D`, `d`, `E`, `e`, or a bare sign with
/// `implicit_E`) with up to 0x1451 as its value; the end pointer is the first character not taken
/// (the start of the text when nothing was taken, the exponent letter when its digits are missing).
/// The first 25 significant digits are kept: with more than 24 the 24th is rounded up when it is 5
/// or more (it looks at itself, as the exe does) and the rest dropped; trailing zeros are dropped.
/// `__mtold12` makes the mantissa; the decimal exponent (plus `scale` without an exponent, minus
/// `decpt` without a decimal point) above 0x1450 gives infinity and flag 2, below -0x1450 zero and
/// flag 1; no digits zero and flag 4. Otherwise the mantissa is multiplied by the powers of ten of
/// the exponent's octal digits (`_pow10pos`/`_pow10neg`; an entry whose low word is 0x8000 or more
/// is one less in its middle words; `mult12` 0 clears the low word first), each product rounded to
/// 80 bits (half rounds up only with the last kept bit set or a lower bit set) and turned into
/// infinity or zero when out of range. The sign is or'd in last. Answers the flags.
#[allow(clippy::too_many_arguments)]
pub fn strgtold12_l(
    e: &mut Engine,
    result: u32,
    end: u32,
    text: u32,
    mult12: u32,
    scale: i32,
    decpt: i32,
    implicit_e: u32,
    locale: u32,
) -> u32 {
    e.with_stack(ST_FRAME, |e, frame| {
        if locale == 0 {
            invalid(e);
            return 0;
        }
        let ebp = frame.addr() + ST_FRAME;
        let digits = ebp - ST_DIGITS;
        let value = ebp - ST_VALUE;
        let scan = scan_number(e, digits, text, implicit_e, locale);
        e.mem.set_u32(end, scan.end);
        let mut count = scan.count;
        let mut adjust = scan.adjust;
        let mut digit_at = digits.wrapping_add(count);
        let mut flags = 0;
        let (word0, middle_low, middle_high, top) = 'value: {
            if !scan.found {
                flags = 4;
                break 'value (0, 0, 0, 0);
            }
            if count > 0x18 {
                let last = digits + 0x17;
                let v = e.mem.u8(last);
                if signed(sign_extend(v)) >= 5 {
                    e.mem.set_u8(last, v.wrapping_add(1));
                }
                digit_at = digit_at.wrapping_sub(1);
                adjust = adjust.wrapping_add(1);
                count = 0x18;
            }
            if count == 0 {
                break 'value (0, 0, 0, 0);
            }
            loop {
                digit_at = digit_at.wrapping_sub(1);
                if e.mem.u8(digit_at) != 0 {
                    break;
                }
                count = count.wrapping_sub(1);
                adjust = adjust.wrapping_add(1);
            }
            typed_call!(FAMILY, 0x00ee_44e1, mtold12(e, digits, count, value));
            let mut power = if scan.exponent_sign < 0 {
                scan.exponent.wrapping_neg()
            } else {
                scan.exponent
            };
            power = power.wrapping_add(adjust);
            if !scan.exponent_seen {
                power = power.wrapping_add(scale);
            }
            if !scan.point_seen {
                power = power.wrapping_sub(decpt);
            }
            if power > 0x1450 {
                flags = 2;
                break 'value (0, 0, 0x8000_0000, 0x7fff);
            }
            if power < -0x1450 {
                flags = 1;
                break 'value (0, 0, 0, 0);
            }
            let mut v = Ld12::read(e, value);
            let mut table = POW10_POS - 0x60;
            if power != 0 {
                if power < 0 {
                    power = power.wrapping_neg();
                    table = POW10_NEG - 0x60;
                }
                if mult12 == 0 {
                    v.set_u16(0, 0);
                }
                while power != 0 {
                    let index = unsigned(power & 7);
                    power >>= 3;
                    table = table.wrapping_add(0x54);
                    if index != 0 {
                        let factor = Ld12::read(e, table.wrapping_add(index * 12));
                        multiply_power(&mut v, factor);
                    }
                }
            }
            // 00edb7e3
            (
                u32::from(v.u16(0)),
                v.u32(2),
                v.u32(6),
                u32::from(v.u16(0xa)),
            )
        };
        // 00edb824
        e.mem.set_u16(result, low_half(word0));
        e.mem
            .set_u16(result.wrapping_add(0xa), low_half(top | scan.sign));
        e.mem.set_u32(result.wrapping_add(2), middle_low);
        e.mem.set_u32(result.wrapping_add(6), middle_high);
        flags
    })
}

/// What `__strgtold12_l`'s state machine read: the sign (0x8000 for '-'), the end pointer, whether
/// any digit was taken, the digits kept (stored from `EBP-0x20`), the power of ten they are off by,
/// whether a decimal point and an exponent were seen, and the exponent with its sign.
struct Scanned {
    sign: u32,
    end: u32,
    found: bool,
    count: u32,
    adjust: i32,
    point_seen: bool,
    exponent_seen: bool,
    exponent: i32,
    exponent_sign: i32,
}

/// 00edb1e5..00edb40d: the state machine of `__strgtold12_l`, the kept digits stored at `digits`.
fn scan_number(e: &mut Engine, digits: u32, text: u32, implicit_e: u32, locale: u32) -> Scanned {
    let mut r = Scanned {
        sign: 0,
        end: 0,
        found: false,
        count: 0,
        adjust: 0,
        point_seen: false,
        exponent_seen: false,
        exponent: 0,
        exponent_sign: 1,
    };
    let keep = |e: &Engine, r: &mut Scanned, c: u8| -> bool {
        if r.count < 0x19 {
            e.mem
                .set_u8(digits.wrapping_add(r.count), c.wrapping_sub(0x30));
            r.count += 1;
            true
        } else {
            false
        }
    };
    let mut saved = text;
    let mut p = text;
    while matches!(e.mem.u8(p), 0x20 | 9 | 0xa | 0xd) {
        p = p.wrapping_add(1);
    }
    let mut state: u32 = 0;
    let is_19 = |c: u8| c.wrapping_sub(0x31) <= 8;
    let is_digit = |c: u8| (0x30..=0x39).contains(&c);
    loop {
        // 00edb209: read a character and switch on the state.
        let mut c = e.mem.u8(p);
        p = p.wrapping_add(1);
        let go = match state {
            0 | 2 => {
                if is_19(c) {
                    state = 3;
                    StGo::Back
                } else if c == decimal_point(e, locale) {
                    state = 5;
                    StGo::Read
                } else if state == 0 && c == b'+' {
                    r.sign = 0;
                    state = 2;
                    StGo::Read
                } else if state == 0 && c == b'-' {
                    state = 2;
                    r.sign = 0x8000;
                    StGo::Read
                } else if c == b'0' {
                    state = 1;
                    StGo::Read
                } else if state == 0 {
                    StGo::EndBack
                } else {
                    StGo::EndSaved
                }
            }
            1 => {
                r.found = true;
                if is_19(c) {
                    state = 3;
                    StGo::Back
                } else if c == decimal_point(e, locale) {
                    state = 4;
                    StGo::Read
                } else if c == b'+' || c == b'-' {
                    p = p.wrapping_sub(1);
                    state = 0xb;
                    StGo::Read
                } else if c == b'0' {
                    state = 1;
                    StGo::Read
                } else {
                    exponent_letter(c, &mut state)
                }
            }
            3 => {
                r.found = true;
                while is_digit(c) {
                    if !keep(e, &mut r, c) {
                        r.adjust = r.adjust.wrapping_add(1);
                    }
                    c = e.mem.u8(p);
                    p = p.wrapping_add(1);
                }
                if c == decimal_point(e, locale) {
                    state = 4;
                    StGo::Read
                } else {
                    sign_or_letter(c, &mut p, &mut state)
                }
            }
            4 => {
                r.found = true;
                r.point_seen = true;
                if r.count == 0 {
                    while c == b'0' {
                        r.adjust = r.adjust.wrapping_sub(1);
                        c = e.mem.u8(p);
                        p = p.wrapping_add(1);
                    }
                }
                while is_digit(c) {
                    if keep(e, &mut r, c) {
                        r.adjust = r.adjust.wrapping_sub(1);
                    }
                    c = e.mem.u8(p);
                    p = p.wrapping_add(1);
                }
                // 00edb331 (no second decimal point).
                sign_or_letter(c, &mut p, &mut state)
            }
            5 => {
                r.point_seen = true;
                if c.wrapping_sub(0x30) > 9 {
                    StGo::EndSaved
                } else {
                    state = 4;
                    StGo::Back
                }
            }
            6 => {
                saved = p.wrapping_sub(2);
                if is_19(c) {
                    state = 9;
                    StGo::Back
                } else if c == b'+' {
                    state = 7;
                    StGo::Read
                } else if c == b'-' {
                    r.exponent_sign = -1;
                    state = 7;
                    StGo::Read
                } else if c == b'0' {
                    state = 8;
                    StGo::Read
                } else {
                    StGo::EndSaved
                }
            }
            7 => {
                if is_19(c) {
                    state = 9;
                    StGo::Back
                } else if c == b'0' {
                    state = 8;
                    StGo::Read
                } else {
                    StGo::EndSaved
                }
            }
            8 => {
                r.exponent_seen = true;
                while c == b'0' {
                    c = e.mem.u8(p);
                    p = p.wrapping_add(1);
                }
                if is_19(c) {
                    state = 9;
                    StGo::Back
                } else {
                    StGo::EndBack
                }
            }
            9 => {
                r.exponent_seen = true;
                let mut value: i32 = 0;
                while is_digit(c) {
                    value = value.wrapping_mul(10).wrapping_add(i32::from(c) - 0x30);
                    if value > 0x1450 {
                        value = 0x1451;
                        break;
                    }
                    c = e.mem.u8(p);
                    p = p.wrapping_add(1);
                }
                r.exponent = value;
                while is_digit(c) {
                    c = e.mem.u8(p);
                    p = p.wrapping_add(1);
                }
                StGo::EndBack
            }
            0xb => {
                if implicit_e == 0 {
                    // 00edb440: state 10, which ends at once.
                    p = p.wrapping_sub(1);
                    StGo::End
                } else {
                    saved = p.wrapping_sub(1);
                    if c == b'+' {
                        state = 7;
                        StGo::Read
                    } else if c == b'-' {
                        r.exponent_sign = -1;
                        state = 7;
                        StGo::Read
                    } else {
                        p = saved;
                        StGo::End
                    }
                }
            }
            // 00edb444 (the jump table's entry for 10, and anything above 11): state 10 ends; any
            // other state reads on (none is ever set).
            10 => StGo::End,
            _ => StGo::Read,
        };
        match go {
            StGo::Read => {}
            StGo::Back => p = p.wrapping_sub(1),
            StGo::EndBack => {
                p = p.wrapping_sub(1);
                break;
            }
            StGo::End => break,
            StGo::EndSaved => {
                p = saved;
                break;
            }
        }
    }
    r.end = p;
    r
}

/// The infinity a product out of range becomes: a zero mantissa below the explicit bit, and the
/// sign with all exponent bits.
fn ld12_infinity(value: &mut Ld12, sign: u32) {
    value.set_u32(4, 0);
    value.set_u32(0, 0);
    value.set_u32(8, if sign == 0 { 0x7fff_8000 } else { 0xffff_8000 });
}

/// 00edb524..00edb7d9: multiplies the mantissa `_LDBL12` by the power of ten `entry` (`__ld12mul`,
/// inlined): an entry whose low word is 0x8000 or more is used one less in its middle words.
fn multiply_power(value: &mut Ld12, entry: Ld12) {
    let mut factor = entry;
    if factor.u16(0) >= 0x8000 {
        let middle = factor.u32(2).wrapping_sub(1);
        factor.set_u32(2, middle);
    }
    let factor_exponent = u32::from(factor.u16(0xa));
    let value_exponent = u32::from(value.u16(0xa));
    let result_sign = (factor_exponent ^ value_exponent) & 0x8000;
    let a = value_exponent & 0x7fff;
    let b = factor_exponent & 0x7fff;
    let mut sum = (b + a) & 0xffff;
    if a >= 0x7fff || b >= 0x7fff || sum > 0xbffd {
        // 00edb7bb
        ld12_infinity(value, result_sign);
        return;
    }
    if sum <= 0x3fbf {
        *value = Ld12([0; 14]);
        return;
    }
    if a == 0 {
        sum += 1;
        if value.u32(8) & 0x7fff_ffff == 0 && value.u32(4) == 0 && value.u32(0) == 0 {
            value.set_u16(0xa, 0);
            return;
        }
    }
    if b == 0 {
        sum += 1;
        if factor.u32(8) & 0x7fff_ffff == 0 && factor.u32(4) == 0 && factor.u32(0) == 0 {
            value.set_u32(8, 0);
            value.set_u32(4, 0);
            value.set_u32(0, 0);
            return;
        }
    }
    // 00edb614: the partial products of the five words, top half kept.
    let mut product = Ld12([0; 14]);
    for i in 0..5usize {
        let at = 4 + 2 * i;
        for k in 0..5 - i {
            let term = u32::from(factor.u16(8 - 2 * k)) * u32::from(value.u16(2 * (i + k)));
            let old = product.u32(at - 4);
            let new = old.wrapping_add(term);
            product.set_u32(at - 4, new);
            if new < old || new < term {
                let w = product.u16(at).wrapping_add(1);
                product.set_u16(at, w);
            }
        }
    }
    let mut dx = low_half(sum.wrapping_add(0xc002));
    let shift_left = |p: &mut Ld12| {
        let (low, middle, high) = (p.u32(0), p.u32(4), p.u32(8));
        p.set_u32(0, low << 1);
        p.set_u32(4, (middle << 1) | (low >> 31));
        p.set_u32(8, (high << 1) | (middle >> 31));
    };
    let positive = |dx: u16| i16::from_ne_bytes(dx.to_ne_bytes()) > 0;
    let mut normal = false;
    if positive(dx) {
        while signed(product.u32(8)) >= 0 {
            shift_left(&mut product);
            dx = dx.wrapping_sub(1);
            if !positive(dx) {
                break;
            }
        }
        normal = positive(dx);
    }
    if !normal {
        // 00edb6d2
        dx = dx.wrapping_sub(1);
        if i16::from_ne_bytes(dx.to_ne_bytes()) < 0 {
            let n = dx.wrapping_neg();
            dx = dx.wrapping_add(n);
            let mut sticky = false;
            for _ in 0..n {
                if product.0[0] & 1 != 0 {
                    sticky = true;
                }
                let (low, middle, high) = (product.u32(0), product.u32(4), product.u32(8));
                product.set_u32(8, high >> 1);
                product.set_u32(4, (middle >> 1) | (high << 31));
                product.set_u32(0, (low >> 1) | (middle << 31));
            }
            if sticky {
                let w = product.u16(0) | 1;
                product.set_u16(0, w);
            }
        }
    }
    // 00edb71f: round to the 80 bits above the low word.
    if product.u16(0) > 0x8000 || product.u32(0) & 0x1_ffff == 0x1_8000 {
        if product.u32(2) == u32::MAX {
            product.set_u32(2, 0);
            if product.u32(6) == u32::MAX {
                product.set_u32(6, 0);
                if product.u16(0xa) == 0xffff {
                    product.set_u16(0xa, 0x8000);
                    dx = dx.wrapping_add(1);
                } else {
                    let w = product.u16(0xa).wrapping_add(1);
                    product.set_u16(0xa, w);
                }
            } else {
                let w = product.u32(6).wrapping_add(1);
                product.set_u32(6, w);
            }
        } else {
            let w = product.u32(2).wrapping_add(1);
            product.set_u32(2, w);
        }
    }
    // 00edb771
    if dx >= 0x7fff {
        ld12_infinity(value, result_sign);
    } else {
        value.set_u16(0, product.u16(2));
        value.set_u32(2, product.u32(4));
        value.set_u32(6, product.u32(8));
        value.set_u16(0xa, dx | low_half(result_sign));
    }
}

// Typed from 00ee44e1
/// `__mtold12` (LIBCMT/mantold.c; cdecl: digits, count, result): the decimal digits (bytes 0..9,
/// read sign-extended) as a 96-bit integer (`x*4 + x` doubled, plus the digit, for each), then
/// normalised (16 bits at a time while the top word is zero, then one bit at a time until bit 15 of
/// the top word is set), the exponent starting at 0x404E. The count is unsigned; a zero result
/// would never finish normalising (no caller passes one).
pub fn mtold12(e: &mut Engine, digits: u32, count: u32, result: u32) {
    e.mem.set_u32(result, 0);
    e.mem.set_u32(result.wrapping_add(4), 0);
    e.mem.set_u32(result.wrapping_add(8), 0);
    let mask = (1u128 << 96) - 1;
    let mut m: u128 = 0;
    for at in (0..count).map(|i| digits.wrapping_add(i)) {
        let digit = u128::from(sign_extend(e.mem.u8(at)));
        m = (((m * 5) & mask) * 2 + digit) & mask;
    }
    let mut exponent: u32 = 0x404e;
    while m >> 64 == 0 {
        m = (m << 16) & mask;
        exponent = exponent.wrapping_add(0xfff0);
    }
    while m >> 64 & 0x8000 == 0 {
        exponent = exponent.wrapping_add(0xffff);
        m = (m << 1) & mask;
    }
    e.mem.set_u32(result, word_of(m, 0));
    e.mem.set_u32(result.wrapping_add(4), word_of(m, 32));
    e.mem.set_u32(result.wrapping_add(8), word_of(m, 64));
    e.mem.set_u16(result.wrapping_add(0xa), low_half(exponent));
}

/// The 32 bits of a 96-bit mantissa from bit `shift`.
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn word_of(m: u128, shift: u32) -> u32 {
    (m >> shift) as u32
}

/// `CDQ; AND EDX,0x1f; ADD; SAR 5`: a signed bit count's word (rounded toward zero).
fn bit_word(n: i32) -> i32 {
    n.wrapping_add((n >> 31) & 0x1f) >> 5
}

/// `AND 0x8000001f` with the negative fix-up: a signed bit count's bit within its word.
fn bit_in_word(n: i32) -> i32 {
    let r = signed(unsigned(n) & 0x8000_001f);
    if r < 0 {
        (r.wrapping_sub(1) | -32).wrapping_add(1)
    } else {
        r
    }
}

/// A word index from 0 to 2.
#[inline(always)]
fn index(n: i32) -> usize {
    usize::try_from(n).expect("a word of the three")
}

/// `_ld12cvt`'s rounding (`_RoundMan`, inlined twice): when the bit after `precision` bits is set
/// and any bit below it is set, adds one at the last kept bit, carrying upward; then clears
/// everything below the bit after the precision (that bit itself is kept). An exact half is not
/// rounded. Answers the carry out of the top word (0 when not rounded or the carry stopped).
fn ld12_round(man: &mut [u32; 3], precision: i32) -> u32 {
    let last = precision.wrapping_sub(1);
    let word = bit_word(precision);
    let shift = unsigned(31 - bit_in_word(precision));
    let w = index(word);
    let mut carry_out = 0;
    if man[w] & 1u32.wrapping_shl(shift) != 0 {
        let rest = man[w] & !u32::MAX.wrapping_shl(shift);
        if rest != 0 || man[w + 1..].iter().any(|v| *v != 0) {
            let mut at = bit_word(last);
            let add = 1u32.wrapping_shl(unsigned(31 - bit_in_word(last)));
            let (mut v, mut carry) = man[index(at)].overflowing_add(add);
            loop {
                man[index(at)] = v;
                at -= 1;
                if at < 0 {
                    carry_out = u32::from(carry);
                    break;
                }
                if !carry {
                    break;
                }
                (v, carry) = man[index(at)].overflowing_add(1);
            }
        }
    }
    man[w] &= u32::MAX.wrapping_shl(shift);
    for word in man.iter_mut().skip(w + 1) {
        *word = 0;
    }
    carry_out
}

/// `_ShrMan` (inlined): the three words shifted right by `n` bits (bits, then whole words).
fn ld12_shift_right(man: &mut [u32; 3], n: i32) {
    let words = bit_word(n);
    let bits = unsigned(bit_in_word(n));
    let mask = !u32::MAX.wrapping_shl(bits);
    let mut carry = 0u32;
    for word in man.iter_mut() {
        let v = *word;
        let low = v & mask;
        *word = v.wrapping_shr(bits) | carry;
        carry = low.wrapping_shl(32u32.wrapping_sub(bits));
    }
    for i in (0..3).rev() {
        man[index(i)] = if i < words { 0 } else { man[index(i - words)] };
    }
}

/// `_ld12cvt` (LIBCMT/strgtold.c, inlined into `_ld12tod` and `_ld12tof`, which differ only in the
/// `FpFormatDescriptor` at `format`): the `_LDBL12` at `value` rounded to the format's precision
/// and stored as a 64-bit (`double`) or 32-bit (`float`) value at `out`. A zero exponent gives zero
/// (status 2 when the mantissa was not zero); below the denormal range zero, status 2; at or below
/// the minimum exponent a denormal from the unrounded mantissa shifted down, rounded, and shifted
/// down one more bit than a normal number (status 2); at or above the maximum exponent infinity
/// (status 1); otherwise the rounded mantissa (status 0). The sign is kept in every case.
fn ld12cvt(e: &mut Engine, value: u32, out: u32, format: u32) -> u32 {
    let field = |i: u32| e.mem.u32(format + 4 * i);
    let max_exp = signed(field(0));
    let min_exp = signed(field(1));
    let precision = signed(field(2));
    let exp_width = signed(field(3));
    let format_width = field(4);
    let bias = signed(field(5));
    let top = u32::from(e.mem.u16(value.wrapping_add(0xa)));
    let sign = top & 0x8000;
    let mut man = [
        e.mem.u32(value.wrapping_add(6)),
        e.mem.u32(value.wrapping_add(2)),
        u32::from(e.mem.u16(value)) << 16,
    ];
    let mut exponent = signed(top & 0x7fff) - 0x3fff;
    let status;
    if exponent == -0x3fff {
        exponent = 0;
        if man.iter().any(|w| *w != 0) {
            man = [0; 3];
            status = 2;
        } else {
            status = 0;
        }
    } else {
        let saved = man;
        let unrounded = exponent;
        if ld12_round(&mut man, precision) != 0 {
            exponent += 1;
        }
        if exponent < min_exp.wrapping_sub(precision) {
            man = [0; 3];
            exponent = 0;
            status = 2;
        } else if exponent <= min_exp {
            man = saved;
            ld12_shift_right(&mut man, min_exp.wrapping_sub(unrounded));
            ld12_round(&mut man, precision);
            ld12_shift_right(&mut man, exp_width + 1);
            exponent = 0;
            status = 2;
        } else if exponent >= max_exp {
            man = [0x8000_0000, 0, 0];
            ld12_shift_right(&mut man, exp_width);
            exponent = max_exp.wrapping_add(bias);
            status = 1;
        } else {
            man[0] &= 0x7fff_ffff;
            exponent = exponent.wrapping_add(bias);
            ld12_shift_right(&mut man, exp_width);
            status = 0;
        }
    }
    // 00ee3f5a
    let high = unsigned(exponent).wrapping_shl(unsigned(31 - exp_width))
        | if sign != 0 { 0x8000_0000 } else { 0 }
        | man[0];
    if format_width == 0x40 {
        e.mem.set_u32(out.wrapping_add(4), high);
        e.mem.set_u32(out, man[1]);
    } else if format_width == 0x20 {
        e.mem.set_u32(out, high);
    }
    status
}

// Typed from 00ee3a59
/// `_ld12tod` (LIBCMT/strgtold.c; cdecl: `_LDBL12`, double out): [`ld12cvt`] with the double
/// format (`011c2c80`). Answers `INTRNCVT_OK` 0, `INTRNCVT_OVERFLOW` 1 or `INTRNCVT_UNDERFLOW` 2.
pub fn ld12tod(e: &mut Engine, value: u32, out: u32) -> u32 {
    ld12cvt(e, value, out, DOUBLE_FORMAT)
}

// Typed from 00ee3f9d
/// `_ld12tof` (LIBCMT/strgtold.c; cdecl: `_LDBL12`, float out): [`ld12cvt`] with the float format
/// (`011c2c98`). Answers as [`ld12tod`].
pub fn ld12tof(e: &mut Engine, value: u32, out: u32) -> u32 {
    ld12cvt(e, value, out, FLOAT_FORMAT)
}

/// This file's registrations (added to the family's list).
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00ec_a4a6, sscanf_entry as AbiFn),
        entry!(0x00ec_a43c, vscan_fn(u32, u32, u32, u32, u32) -> i32),
        entry!(0x00ed_a11e, input_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ed_a0cb, inc(u32) -> u32),
        entry!(0x00ed_a0e1, un_inc(u32, u32)),
        entry!(0x00ed_a0f4, whiteout(u32, u32) -> u32),
        entry!(0x00ed_a0ab, hextodec(u32) -> u32),
        entry!(0x00ed_a054, check_float_string(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ed_c81f, filbuf(Ptr) -> i32),
        entry!(0x00ec_d4ce, ungetc_nolock(u32, Ptr) -> i32),
        entry!(0x00ec_880f, isdigit_l(u32, u32) -> u32),
        entry!(0x00ec_8860, isdigit(u32) -> u32),
        entry!(0x00ec_8914, isspace_l(u32, u32) -> u32),
        entry!(0x00ec_8965, isspace(u32) -> u32),
        entry!(0x00ec_888e, isxdigit_l(u32, u32) -> u32),
        entry!(0x00ec_88e4, isxdigit(u32) -> u32),
        entry!(0x00ec_868b, isalpha_l(u32, u32) -> u32),
        entry!(0x00ec_8711, isupper_l(u32, u32) -> u32),
        entry!(0x00ec_8790, islower_l(u32, u32) -> u32),
        entry!(0x00ec_8993, isalnum_l(u32, u32) -> u32),
        entry!(0x00ed_41d4, isleadbyte(u32) -> u32),
        entry!(0x00ee_3928, mbtowc_l(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_5eed, cfltcvt_init()),
        entry!(0x00ed_248e, initp_misc_cfltcvt_tab()),
        entry!(0x00ed_1aa7, fassign_l(u32, u32, u32, u32)),
        entry!(0x00ee_177b, atodbl_l(u32, u32, u32) -> u32),
        entry!(0x00ee_1823, atoflt_l(u32, u32, u32) -> u32),
        entry!(0x00ed_b182, strgtold12_l(u32, u32, u32, u32, i32, i32, u32, u32) -> u32),
        entry!(0x00ee_44e1, mtold12(u32, u32, u32)),
        entry!(0x00ee_3a59, ld12tod(u32, u32) -> u32),
        entry!(0x00ee_3f9d, ld12tof(u32, u32) -> u32),
    ]
}
