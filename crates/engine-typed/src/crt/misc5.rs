//! The C runtime pieces of `units/crt/misc5.rs` (batch core-008): the character classes `isalpha`,
//! `_isupper` and `_islower`; the exception classes' copy constructors and destructors
//! (`std::bad_cast`, `std::bad_typeid`, `std::__non_rtti_object`, `std::bad_exception`),
//! `type_info`'s destructors with `type_info::_Type_info_dtor`, and `std::locale::_Locimp`'s; the
//! streams' `fputc`, `ungetc`, `fgetc`, `fgetpos`, `fsetpos`, `setvbuf`, `vprintf` and
//! `mbstowcs_s`; `_c_exit`, `_fptrap`, `__RTDynamicCast`'s exception filter and five `__finally`
//! blocks that give the heap lock or the handle lock back (LIBCMT's `_ctype.c`, `fputc.c`,
//! `ungetc.c`, `fgetc.c`, `fgetpos.c`, `fsetpos.c`, `setvbuf.c`, `vprintf.c`, `mbstowcs.c`,
//! `crt0dat.c`, `crt0fp.c`, `rtti.cpp`, `typinfo.cpp`, `stdexcpt.cpp`).
//!
//! `isalnum` (`00ec89e9`) stays translated: it is overridable (`data/overridable.tsv`:
//! ImprovedConsole), and a family on by default may not hold an overridable address.
//!
//! The SEH frames of `fputc`, `ungetc`, `fgetc`, `setvbuf` and `_Type_info_dtor` are not modelled,
//! as in the translations: each calls its `__finally` block by address on the way out.
//! `_errno`, the invalid-parameter report, `_lock_file`, `_fileno`, `_flush`, `doexit`,
//! `_amsg_exit` and this file's own callees are this family's, called through `typed_call!`;
//! everything else by address: `free` (`00ecd291`) and `_malloc_crt` (`00ed0cdf`) are
//! overridable. Every thread may run these; no floats.

use super::{low_byte, math, runtime, signed, unsigned, words, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__locale_changed` (`0126fdf4`) and the C ctype table pointer `_pctype` (`011c23e8`).
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const PCTYPE: u32 = 0x011c_23e8;
/// `operator delete` (`00401030`, cdecl).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `std::exception`'s copy constructor (`00ec7944`, thiscall, one word) and destructor
/// (`00ec79a1`, thiscall).
const EXCEPTION_COPY: u32 = 0x00ec_7944;
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;
/// `std::bad_typeid::bad_typeid(const char*)` (`00ec7a0a`) and its copy constructor
/// (`00ec7a28`), thiscall, one word.
const BAD_TYPEID_FROM_TEXT: u32 = 0x00ec_7a0a;
const BAD_TYPEID_COPY: u32 = 0x00ec_7a28;
/// The vtables of `std::bad_cast`, `std::bad_typeid`, `std::__non_rtti_object`,
/// `std::bad_exception`, `type_info`, `std::locale::_Locimp` and `std::locale::facet`.
const BAD_CAST_VTABLE: u32 = 0x010f_1fc4;
const BAD_TYPEID_VTABLE: u32 = 0x010f_1fd0;
const NON_RTTI_OBJECT_VTABLE: u32 = 0x010f_1fdc;
const BAD_EXCEPTION_VTABLE: u32 = 0x010f_20a8;
const TYPE_INFO_VTABLE: u32 = 0x010f_1ee0;
const LOCIMP_VTABLE: u32 = 0x010f_1ed8;
const FACET_VTABLE: u32 = 0x010a_31fc;
/// The cdecl `00ec3504` `~_Locimp` calls with `this`, and `std::string::_Tidy` (`0044a730`,
/// thiscall: built, new length), which it calls on `this + 0x18`.
const LOCIMP_RELEASE: u32 = 0x00ec_3504;
const STRING_TIDY: u32 = 0x0044_a730;
/// `_lock` (`00eddf39`) and `_unlock` (`00edde5f`), cdecl, the lock's number; `free`
/// (`00ecd291`, overridable).
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
const FREE: u32 = 0x00ec_d291;
/// `_Type_info_dtor`'s `__finally` block (`00ed1709`, no arguments).
const TYPE_INFO_DTOR_FINALLY: u32 = 0x00ed_1709;
/// `__type_info_root_node` (`0127013c`): its `_Next` word is at +4.
const TYPE_INFO_ROOT: u32 = 0x0127_013c;
/// `_filbuf` (`00edc81f`), `_freebuf` (`00ed8207`) and `_malloc_crt` (`00ed0cdf`, overridable),
/// cdecl, one word; `_flsbuf` (`00ed2d64`) and `_ungetc_nolock` (`00ecd4ce`), cdecl: character,
/// stream.
const FILBUF: u32 = 0x00ed_c81f;
const FREEBUF: u32 = 0x00ed_8207;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FLSBUF: u32 = 0x00ed_2d64;
const UNGETC_NOLOCK: u32 = 0x00ec_d4ce;
/// `_ftelli64` (`00edf08c`, cdecl, the stream; `EDX:EAX`) and `_fseeki64` (`00edf172`, cdecl:
/// stream, offset's low and high words, origin).
const FTELLI64: u32 = 0x00ed_f08c;
const FSEEKI64: u32 = 0x00ed_f172;
/// The `__finally` blocks of `fputc`, `ungetc`, `fgetc` and `setvbuf`, cdecl, the stream.
const FPUTC_FINALLY: u32 = 0x00ec_d4c6;
const UNGETC_FINALLY: u32 = 0x00ec_d627;
const FGETC_FINALLY: u32 = 0x00ec_d72d;
const SETVBUF_FINALLY: u32 = 0x00ec_d8dc;
/// `__pioinfo` (pointers to blocks of 32 `ioinfo` entries of 0x40 bytes), `__badioinfo` and
/// `_cflush`.
const PIOINFO: u32 = 0x0127_0960;
const BAD_IOINFO: u32 = 0x011c_26f0;
const CFLUSH: u32 = 0x0126_fdf0;
/// `vprintf_helper` (`00ecbdd0`, cdecl: output function, format, locale, arguments) and
/// `_output_l` (`00ed2f21`), the output function `vprintf` hands it.
const VPRINTF_HELPER: u32 = 0x00ec_bdd0;
const OUTPUT_L: u32 = 0x00ed_2f21;
/// `_mbstowcs_s_l` (`00ecf205`, cdecl, six words).
const MBSTOWCS_S_L: u32 = 0x00ec_f205;
/// The stream's flags (`_flag`, +0xc).
const FLAGS: u32 = 0xc;
/// `EINVAL`.
const EINVAL: u32 = 0x16;

/// `errno` set to `EINVAL` and the invalid-parameter report with five zeros, as each refusal does.
fn refuse(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// The plain class forms: while `__locale_changed` is 0 the C table `_pctype` masked, else the
/// `_l` form at `with_locale` with a null locale, whose answer is theirs.
fn class(e: &mut Engine, c: u32, mask: u32, with_locale: u32) -> u32 {
    if e.mem.u32(LOCALE_CHANGED) == 0 {
        let table = e.mem.u32(PCTYPE);
        return u32::from(e.mem.u16(table.wrapping_add(c.wrapping_mul(2)))) & mask;
    }
    e.call(with_locale, &args![c, 0u32]).u32()
}

/// The `ioinfo` entry of a handle as the stream checks inline it: `__badioinfo` for -1 and -2,
/// else the block (`SAR` by 5) and the low five bits times 0x40 in it, unchecked.
fn ioinfo(e: &Engine, handle: u32) -> u32 {
    if handle == 0xffff_ffff || handle == 0xffff_fffe {
        return BAD_IOINFO;
    }
    let block = e
        .mem
        .u32(PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4)));
    block.wrapping_add((handle & 0x1f) << 6)
}

/// `_VALIDATE_STREAM_ANSI` with the stream locked: a stream that is not a string stream (no 0x40
/// in its flags) whose handle's entry has a text mode (+0x24 & 0x7f) or is unicode (& 0x80) is
/// refused, -1; else 0. The entry is found twice, as the exe does.
fn ansi_check(e: &mut Engine, stream: u32) -> u32 {
    if e.mem.u8(stream.wrapping_add(FLAGS)) & 0x40 != 0 {
        return 0;
    }
    let handle: u32 = typed_call!(
        FAMILY,
        0x00ed_806c,
        super::crt_e::fileno(e, Ptr::new(stream))
    );
    if e.mem.u8(ioinfo(e, handle).wrapping_add(0x24)) & 0x7f != 0
        || e.mem.u8(ioinfo(e, handle).wrapping_add(0x24)) & 0x80 != 0
    {
        refuse(e);
        return 0xffff_ffff;
    }
    0
}

/// `_lock_file` on the stream.
fn lock(e: &mut Engine, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ec_e01b,
        super::stdio::lock_file(e, Ptr::new(stream))
    );
}

// Typed from 00ec3648
/// `std::locale::_Locimp::~_Locimp` (thiscall): the `_Locimp` vtable, the cdecl `00ec3504(this)`,
/// `_Tidy(1, 0)` on the string at `this + 0x18`, then the `facet` vtable.
pub fn locimp_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, LOCIMP_VTABLE);
    e.call(LOCIMP_RELEASE, &args![this]);
    e.call(STRING_TIDY, &args![this.wrapping_add(0x18), 1u32, 0u32]);
    e.mem.set_u32(this, FACET_VTABLE);
}

// Typed from 00ec3685
/// `_Locimp`'s scalar deleting destructor (thiscall, the flags): `~_Locimp`, then `operator
/// delete` when bit 0 of the flags is set. Answers `this`.
pub fn locimp_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_3648, locimp_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ec409b
/// `type_info::~type_info` (thiscall): the `type_info` vtable, then `_Type_info_dtor(this)`.
pub fn type_info_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, TYPE_INFO_VTABLE);
    typed_call!(FAMILY, 0x00ed_16a2, type_info_dtor_helper(e, this));
}

// Typed from 00ec40ab
/// `type_info`'s scalar deleting destructor (thiscall, the flags): `~type_info`, then `operator
/// delete` when bit 0 of the flags is set. Answers `this`.
pub fn type_info_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_409b, type_info_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ec44a1
/// `__RTDynamicCast`'s `__except` filter, its frame's `EXCEPTION_POINTERS` the argument: 1 for an
/// access violation (0xC0000005), else 0.
pub fn rt_dynamic_cast_filter(e: &mut Engine, pointers: u32) -> u32 {
    let record = e.mem.u32(pointers);
    u32::from(e.mem.u32(record) == 0xc000_0005)
}

// Typed from 00ec79e2
/// `std::bad_cast`'s copy constructor (thiscall, the other): the exception copy constructor, then
/// the `bad_cast` vtable. Answers `this`.
pub fn bad_cast_copy(e: &mut Engine, this: u32, other: u32) -> u32 {
    e.call(EXCEPTION_COPY, &args![this, other]);
    e.mem.set_u32(this, BAD_CAST_VTABLE);
    this
}

// Typed from 00ec79ff
/// `std::bad_cast::~bad_cast` (thiscall): the `bad_cast` vtable, then the exception destructor,
/// whose answer is its own.
pub fn bad_cast_destructor(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, BAD_CAST_VTABLE);
    e.call(EXCEPTION_DTOR, &args![this]).u32()
}

// Typed from 00ec7a45
/// `std::__non_rtti_object::__non_rtti_object(const char*)` (thiscall, the text):
/// `bad_typeid(text)`, then the `__non_rtti_object` vtable. Answers `this`.
pub fn non_rtti_object_from_text(e: &mut Engine, this: u32, text: u32) -> u32 {
    e.call(BAD_TYPEID_FROM_TEXT, &args![this, text]);
    e.mem.set_u32(this, NON_RTTI_OBJECT_VTABLE);
    this
}

// Typed from 00ec7a62
/// `std::__non_rtti_object`'s copy constructor (thiscall, the other): `bad_typeid`'s copy
/// constructor, then the `__non_rtti_object` vtable. Answers `this`.
pub fn non_rtti_object_copy(e: &mut Engine, this: u32, other: u32) -> u32 {
    e.call(BAD_TYPEID_COPY, &args![this, other]);
    e.mem.set_u32(this, NON_RTTI_OBJECT_VTABLE);
    this
}

// Typed from 00ec7a7f
/// `std::bad_typeid::~bad_typeid` (thiscall): the `bad_typeid` vtable, then the exception
/// destructor, whose answer is its own.
pub fn bad_typeid_destructor(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, BAD_TYPEID_VTABLE);
    e.call(EXCEPTION_DTOR, &args![this]).u32()
}

// Typed from 00ec86e1
/// `isalpha`, cdecl: `_pctype[c] & (_UPPER | _LOWER | _ALPHA)`, or `_isalpha_l(c, NULL)`
/// (`00ec868b`) once the locale has changed.
pub fn isalpha(e: &mut Engine, c: u32) -> u32 {
    class(e, c, 0x103, 0x00ec_868b)
}

// Typed from 00ec8762
/// `_isupper`, cdecl: `_pctype[c] & _UPPER`, or `_isupper_l(c, NULL)` (`00ec8711`) once the
/// locale has changed.
pub fn isupper(e: &mut Engine, c: u32) -> u32 {
    class(e, c, 1, 0x00ec_8711)
}

// Typed from 00ec87e1
/// `_islower`, cdecl: `_pctype[c] & _LOWER`, or `_islower_l(c, NULL)` (`00ec8790`) once the
/// locale has changed.
pub fn islower(e: &mut Engine, c: u32) -> u32 {
    class(e, c, 2, 0x00ec_8790)
}

// Typed from 00ecbe60
/// `vprintf`, cdecl (format, argument list): `vprintf_helper(_output_l, format, NULL, list)`.
pub fn vprintf(e: &mut Engine, format: u32, list: u32) -> u32 {
    e.call(VPRINTF_HELPER, &args![OUTPUT_L, format, 0u32, list])
        .u32()
}

// Typed from 00eccf00
/// `_c_exit`, cdecl: `doexit(0, 1, 1)`, the C termination that neither runs the `atexit` table
/// nor leaves the process.
pub fn c_exit(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ec_cd99, runtime::doexit(e, 0i32, 1i32, 1i32));
}

// Typed from 00ecd0a1
/// `_realloc`'s `__finally` block: `_unlock(4)`, the heap lock.
pub fn realloc_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![4u32]);
}

// Typed from 00ecd2e7
/// `_free`'s `__finally` block: `_unlock(4)`, the heap lock.
pub fn free_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![4u32]);
}

// Typed from 00ecd3b9
/// `_msize`'s `__finally` block: `_unlock(4)`, the heap lock.
pub fn msize_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![4u32]);
}

// Typed from 00ecd3c2
/// `fputc`, cdecl (character, stream). A null stream is refused, -1. Otherwise, with the stream
/// locked and unless [`ansi_check`] refuses it (-1): the count (+4) less one; while it stays
/// non-negative the character's low byte is stored at the pointer (+0), the pointer word moves
/// on and the byte is the answer, else `_flsbuf(c, stream)`'s. Then the `__finally` block.
pub fn fputc(e: &mut Engine, c: u32, stream: u32) -> i32 {
    if stream == 0 {
        refuse(e);
        return -1;
    }
    lock(e, stream);
    let mut result = ansi_check(e, stream);
    if result == 0 {
        let count = e.mem.u32(stream.wrapping_add(4)).wrapping_sub(1);
        e.mem.set_u32(stream.wrapping_add(4), count);
        result = if signed(count) < 0 {
            e.call(FLSBUF, &args![c, stream]).u32()
        } else {
            let at = e.mem.u32(stream);
            e.mem.set_u8(at, low_byte(c));
            let next = e.mem.u32(stream).wrapping_add(1);
            e.mem.set_u32(stream, next);
            u32::from(low_byte(c))
        };
    }
    e.call(FPUTC_FINALLY, &args![stream]);
    signed(result)
}

// Typed from 00ecd5bf
/// `ungetc`, cdecl (character, stream): a null stream is refused, -1; else `_ungetc_nolock` with
/// the stream locked, then the `__finally` block.
pub fn ungetc(e: &mut Engine, c: u32, stream: u32) -> i32 {
    if stream == 0 {
        refuse(e);
        return -1;
    }
    lock(e, stream);
    let result = e.call(UNGETC_NOLOCK, &args![c, stream]).u32();
    e.call(UNGETC_FINALLY, &args![stream]);
    signed(result)
}

// Typed from 00ecd631
/// `fgetc`, cdecl (the stream). A null stream is refused, -1. Otherwise, with the stream locked
/// and unless [`ansi_check`] refuses it (-1): the count (+4) less one; while it stays
/// non-negative the byte at the pointer (+0) is the answer and the pointer moves on, else
/// `_filbuf(stream)`'s. Then the `__finally` block.
pub fn fgetc(e: &mut Engine, stream: u32) -> i32 {
    if stream == 0 {
        refuse(e);
        return -1;
    }
    lock(e, stream);
    let mut result = ansi_check(e, stream);
    if result == 0 {
        let count = e.mem.u32(stream.wrapping_add(4)).wrapping_sub(1);
        e.mem.set_u32(stream.wrapping_add(4), count);
        result = if signed(count) < 0 {
            e.call(FILBUF, &args![stream]).u32()
        } else {
            let at = e.mem.u32(stream);
            let byte = u32::from(e.mem.u8(at));
            e.mem.set_u32(stream, at.wrapping_add(1));
            byte
        };
    }
    e.call(FGETC_FINALLY, &args![stream]);
    signed(result)
}

// Typed from 00ecd735
/// `fgetpos`, cdecl (stream, position): a null stream or position is refused, -1. Otherwise
/// `_ftelli64(stream)` is stored at the position (low word, high word), and the answer is -1 when
/// both words are -1, else 0.
pub fn fgetpos(e: &mut Engine, stream: u32, position: u32) -> i32 {
    if stream == 0 || position == 0 {
        refuse(e);
        return -1;
    }
    let (low, high) = words(e.call(FTELLI64, &args![stream]).u64());
    e.mem.set_u32(position, low);
    e.mem.set_u32(position.wrapping_add(4), high);
    if low & high == 0xffff_ffff {
        -1
    } else {
        0
    }
}

// Typed from 00ecd7a3
/// `fsetpos`, cdecl (stream, position): a null stream or position is refused, -1; else
/// `_fseeki64(stream, *position, SEEK_SET)`.
pub fn fsetpos(e: &mut Engine, stream: u32, position: u32) -> i32 {
    if stream == 0 || position == 0 {
        refuse(e);
        return -1;
    }
    let low = e.mem.u32(position);
    let high = e.mem.u32(position.wrapping_add(4));
    signed(e.call(FSEEKI64, &args![stream, low, high, 0u32]).u32())
}

// Typed from 00ecd7e8
/// `setvbuf`, cdecl (stream, buffer, mode, size). Refused (-1): a null stream, a mode other than
/// `_IONBF` (4), `_IOFBF` (0) and `_IOLBF` (0x40), and for the last two a size outside
/// 2..=0x7FFFFFFF. The size is made even. With the stream locked: `_flush`, `_freebuf`, the flags
/// lose 0x3D0C; `_IONBF` takes the stream's own two-byte buffer (+0x14, flag 4), a given buffer
/// flag 0x500, and with none `_malloc_crt(size)` makes one (flags 0x408); when that fails
/// `_cflush` counts up and -1 is the answer, the buffer words untouched. A buffer taken is the
/// base (+8) and pointer (+0), its size +0x18, the count (+4) 0. Then the `__finally` block.
pub fn setvbuf(e: &mut Engine, stream: u32, buffer: u32, mode: u32, size: u32) -> i32 {
    if stream == 0
        || !matches!(mode, 0 | 4 | 0x40)
        || (mode != 4 && size.wrapping_sub(2) > 0x7fff_fffd)
    {
        refuse(e);
        return -1;
    }
    let mut size = size & 0xffff_fffe;
    let mut result = 0;
    lock(e, stream);
    typed_call!(
        FAMILY,
        0x00ec_d8e6,
        super::stdio::flush(e, Ptr::new(stream))
    );
    e.call(FREEBUF, &args![stream]);
    let flags_at = stream.wrapping_add(FLAGS);
    let flags = e.mem.u32(flags_at) & 0xffff_c2f3;
    e.mem.set_u32(flags_at, flags);
    let base = if mode & 4 != 0 {
        e.mem.set_u32(flags_at, flags | 4);
        size = 2;
        Some(stream.wrapping_add(0x14))
    } else if buffer != 0 {
        e.mem.set_u32(flags_at, flags | 0x500);
        Some(buffer)
    } else {
        let block = e.call(MALLOC_CRT, &args![size]).u32();
        if block == 0 {
            let flushes = e.mem.u32(CFLUSH).wrapping_add(1);
            e.mem.set_u32(CFLUSH, flushes);
            result = -1;
            None
        } else {
            let flags = e.mem.u32(flags_at) | 0x408;
            e.mem.set_u32(flags_at, flags);
            Some(block)
        }
    };
    if let Some(base) = base {
        e.mem.set_u32(stream.wrapping_add(0x18), size);
        e.mem.set_u32(stream.wrapping_add(8), base);
        e.mem.set_u32(stream, base);
        e.mem.set_u32(stream.wrapping_add(4), 0);
    }
    e.call(SETVBUF_FINALLY, &args![stream]);
    result
}

// Typed from 00ece2f0
/// `std::bad_exception::~bad_exception` (thiscall): the `bad_exception` vtable, then the
/// exception destructor, whose answer is its own.
pub fn bad_exception_destructor(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, BAD_EXCEPTION_VTABLE);
    e.call(EXCEPTION_DTOR, &args![this]).u32()
}

// Typed from 00ecf315
/// `mbstowcs_s`, cdecl (count out, destination, size, source, count): `_mbstowcs_s_l` with the
/// same five words and a null locale.
pub fn mbstowcs_s(e: &mut Engine, out: u32, dest: u32, size: u32, source: u32, count: u32) -> u32 {
    e.call(MBSTOWCS_S_L, &args![out, dest, size, source, count, 0u32])
        .u32()
}

// Typed from 00ed16a2
/// `type_info::_Type_info_dtor`, cdecl (the `type_info`): under `_lock(0xE)`, when its name word
/// (+4) is set, the first node of `__type_info_root_node`'s list holding that name is unlinked and
/// freed, then the name is freed and cleared; then the `__finally` block.
///
/// The exe's search never moves on: a node that does not match becomes the previous one and the
/// same node is compared again (`00ed1705: MOV EDX,EAX; JMP 00ed16ce`), so a first node that does
/// not match spins forever, as here and in the translation.
pub fn type_info_dtor_helper(e: &mut Engine, info: u32) {
    e.call(LOCK, &args![0xeu32]);
    let name = e.mem.u32(info.wrapping_add(4));
    if name != 0 {
        let node = e.mem.u32(TYPE_INFO_ROOT.wrapping_add(4));
        let mut prev = TYPE_INFO_ROOT;
        if node != 0 {
            loop {
                if e.mem.u32(node) == name {
                    let next = e.mem.u32(node.wrapping_add(4));
                    e.mem.set_u32(prev.wrapping_add(4), next);
                    e.call(FREE, &args![node]);
                    break;
                }
                prev = node;
            }
        }
        let name = e.mem.u32(info.wrapping_add(4));
        e.call(FREE, &args![name]);
        e.mem.set_u32(info.wrapping_add(4), 0);
    }
    e.call(TYPE_INFO_DTOR_FINALLY, &args![]);
}

// Typed from 00ee16de
/// `__calloc_impl`'s `__finally` block: `_unlock(4)`, the heap lock.
pub fn calloc_impl_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![4u32]);
}

// Typed from 00ee1a8f
/// `_fptrap`, cdecl: `_amsg_exit(_RT_FLOAT)` (2), "floating point support not loaded".
pub fn fptrap(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ec_cc55, runtime::amsg_exit(e, 2u32));
}

// Typed from 00ee3114
/// `_alloc_osfhnd`'s outer `__finally` block: `_unlock(0xB)`, the handle table's lock.
pub fn alloc_osfhnd_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![0xbu32]);
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_3648, locimp_destructor(u32)),
        entry!(0x00ec_3685, locimp_deleting_destructor(u32, u32) -> u32),
        entry!(0x00ec_409b, type_info_destructor(u32)),
        entry!(0x00ec_40ab, type_info_deleting_destructor(u32, u32) -> u32),
        entry!(0x00ec_44a1, rt_dynamic_cast_filter(u32) -> u32),
        entry!(0x00ec_79e2, bad_cast_copy(u32, u32) -> u32),
        entry!(0x00ec_79ff, bad_cast_destructor(u32) -> u32),
        entry!(0x00ec_7a45, non_rtti_object_from_text(u32, u32) -> u32),
        entry!(0x00ec_7a62, non_rtti_object_copy(u32, u32) -> u32),
        entry!(0x00ec_7a7f, bad_typeid_destructor(u32) -> u32),
        entry!(0x00ec_86e1, isalpha(u32) -> u32),
        entry!(0x00ec_8762, isupper(u32) -> u32),
        entry!(0x00ec_87e1, islower(u32) -> u32),
        entry!(0x00ec_be60, vprintf(u32, u32) -> u32),
        entry!(0x00ec_cf00, c_exit()),
        entry!(0x00ec_d0a1, realloc_finally()),
        entry!(0x00ec_d2e7, free_finally()),
        entry!(0x00ec_d3b9, msize_finally()),
        entry!(0x00ec_d3c2, fputc(u32, u32) -> i32),
        entry!(0x00ec_d5bf, ungetc(u32, u32) -> i32),
        entry!(0x00ec_d631, fgetc(u32) -> i32),
        entry!(0x00ec_d735, fgetpos(u32, u32) -> i32),
        entry!(0x00ec_d7a3, fsetpos(u32, u32) -> i32),
        entry!(0x00ec_d7e8, setvbuf(u32, u32, u32, u32) -> i32),
        entry!(0x00ec_e2f0, bad_exception_destructor(u32) -> u32),
        entry!(
            0x00ec_f315,
            mbstowcs_s(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ed_16a2, type_info_dtor_helper(u32)),
        entry!(0x00ee_16de, calloc_impl_finally()),
        entry!(0x00ee_1a8f, fptrap()),
        entry!(0x00ee_3114, alloc_osfhnd_finally()),
    ]
}
