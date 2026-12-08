//! `BSFile`, the stream over one file on disk that the archives and loose files are read through:
//! its construction and destruction, `Open` and `CheckIsGood` (the `FILE` and its buffer), the
//! buffered read, write and seek, the size, the line and string reads and writes, the plain and
//! byte-swapping read and write functions it installs, the buffer resize (`00affd80`), the last
//! write time (`00b003c0`) and the `BSStringT<wchar_t>` set and append its wide reads use. The same
//! reads, writes and calls in the same order as the exe. `Open` (`00aff300`) and the size
//! (`00b004e0`) stay translated: the direct file access and ModLimitFix override them, so they are
//! called by address.

use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, AbiFn, Engine};

/// `NiBinaryStream::m_uiAbsoluteCurrentPos` (+4), `m_pfnRead` (+8) and `m_pfnWrite` (+0xc).
const ABSOLUTE_POS: u32 = 0x04;
const READ_FN: u32 = 0x08;
const WRITE_FN: u32 = 0x0c;
/// `NiFile`'s `m_uiBufferAllocSize` (+0x10), `m_uiBufferReadSize` (+0x14), `m_uiPos` (+0x18),
/// `m_pBuffer` (+0x20), `m_pFile` (+0x24), `m_eMode` (+0x28) and `m_bGood` (+0x2c).
const BUFFER_SIZE: u32 = 0x10;
const BUFFER_READ_SIZE: u32 = 0x14;
const BUFFER_POS: u32 = 0x18;
const BUFFER: u32 = 0x20;
const FILE: u32 = 0x24;
const MODE: u32 = 0x28;
const GOOD: u32 = 0x2c;
/// `BSFile`'s `pFileName` (+0x44, 0x104 bytes), `iTrueFilePos` (+0x150), `iFileSize` (+0x154).
const FILE_NAME: u32 = 0x44;
const FILE_NAME_SIZE: u32 = 0x104;
const TRUE_POS: u32 = 0x150;
const FILE_SIZE: u32 = 0x154;
/// `BSStringT`'s `pString` (+0), `sLen` (+4) and `sMaxLen` (+6); a length of 0xffff means "measure".
const STRING_TEXT: u32 = 0;
const STRING_LEN: u32 = 4;
const STRING_MAX: u32 = 6;
const MEASURE: u32 = 0xffff;

/// The `BSFile` vtable (`010a4764`) and the slots called: +0x18 the name, +0x1c `GetFileSize`,
/// +0x20 `Open`, +0x28 the size, +0x44 `ReadF`, +0x48 `WriteF`.
const BSFILE_VTABLE: u32 = 0x010a_4764;
const SLOT_NAME: u32 = 0x18;
const SLOT_GET_FILE_SIZE: u32 = 0x1c;
const SLOT_OPEN: u32 = 0x20;
const SLOT_SIZE: u32 = 0x28;
const SLOT_READ_F: u32 = 0x44;
const SLOT_WRITE_F: u32 = 0x48;

/// The read and write pairs `00aff990` installs.
const PLAIN_READ: u32 = 0x00af_f9d0;
const PLAIN_WRITE: u32 = 0x00af_f9f0;
const SWAPPING_READ: u32 = 0x00af_fa10;
const SWAPPING_WRITE: u32 = 0x00af_fa60;

/// `BSFile::Open`, overridable.
const OPEN: u32 = 0x00af_f300;

/// The C runtime's `fclose`, `strlen` and `wcslen` (cdecl).
const FCLOSE: u32 = 0x00ec_9907;
const STRLEN: u32 = 0x00ec_6130;
const WCSLEN: u32 = 0x00ec_db00;
/// The KERNEL32 imports `FindFirstFileA`, `FindClose`, `FileTimeToSystemTime`,
/// `SystemTimeToTzSpecificLocalTime`.
const FIND_FIRST_FILE_A: u32 = 0x00fd_f070;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FILE_TIME_TO_SYSTEM_TIME: u32 = 0x00fd_f098;
const SYSTEM_TIME_TO_LOCAL: u32 = 0x00fd_f134;
const INVALID_HANDLE: u32 = u32::MAX;

/// `NiFile`'s constructor, destructor body, flush, direct read, buffered read, buffered write and
/// seek (thiscall).
const NI_FILE_CONSTRUCT: u32 = 0x00aa_14b0;
const NI_FILE_DESTRUCT: u32 = 0x00aa_1690;
const NI_FILE_FLUSH: u32 = 0x00aa_15a0;
const NI_FILE_READ_DIRECT: u32 = 0x00aa_1570;
const NI_FILE_READ: u32 = 0x00aa_1750;
const NI_FILE_WRITE: u32 = 0x00aa_1810;
const NI_FILE_SEEK: u32 = 0x00aa_16d0;
/// The component byte swap (`00aa1de0`, cdecl: buffer, size, sizes, count).
const SWAP_COMPONENTS: u32 = 0x00aa_1de0;
/// `BSStringT<char>`'s set (`004037f0`, text, size) and append (`00404820`, text).
const STRING_SET: u32 = 0x0040_37f0;
const STRING_APPEND: u32 = 0x0040_4820;

/// The memory manager (`011f6238`), its allocate and deallocate (thiscall, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The thread block's allocation context word (+0x2b4), 0x17 while a file buffer is allocated.
const ALLOCATION_CONTEXT: u32 = 0x2b4;
const FILE_BUFFER_CONTEXT: u32 = 0x17;
/// The smallest buffer `00affd80` caps to, and the size it falls back to (`011acff8`).
const MIN_BUFFER_SIZE: u32 = 0x4000;
const FALLBACK_BUFFER_SIZE: u32 = 0x011a_cff8;

/// `NiFile`'s seek origins (`010a2480` set, `010a2484` current, `010a2488` end).
const SEEK_SET_WORD: u32 = 0x010a_2480;
const SEEK_CUR_WORD: u32 = 0x010a_2484;
const SEEK_END_WORD: u32 = 0x010a_2488;

/// `m_eMode`: 0 reads, 1 reads and writes.
const READ_MODE: u32 = 0;
const UPDATE_MODE: u32 = 1;

/// The wide read's local: 0x104 characters; the narrow one's: 0x103 characters and a terminator.
const WIDE_PART: u32 = 0x104;
const NARROW_PART: u32 = 0x103;
/// `00aff640`'s frame from `EBP - 0x21c` to `EBP - 4`: the character, the local (+4), the /GS
/// cookie (+0x20c, `EBP - 0x10`), the characters already handed off (+0x210), the bytes read
/// (+0x214) and the local's index (+0x218). A full local has no terminator, so the string
/// handed off runs on into the cookie and the count.
const WIDE_FRAME: u32 = 0x21c;
const WIDE_COOKIE: u32 = 0x20c;
const WIDE_HANDED: u32 = 0x210;
const WIDE_READ: u32 = 0x214;
const WIDE_INDEX: u32 = 0x218;
/// `__security_cookie`, which the frame's cookie holds XORed with `EBP`.
const SECURITY_COOKIE: u32 = 0x011c_16bc;

/// `00b003c0`'s frame, a block for `EBP - 0x174`: the `WIN32_FIND_DATAA` (+4, `ftLastWriteTime`
/// at +0x18), the local `SYSTEMTIME` (+0x148), the UTC one (+0x158) and the `FILETIME` (+0x16c).
const TIME_FRAME: u32 = 0x174;
const FIND_DATA: u32 = 0x4;
const FIND_LAST_WRITE: u32 = 0x18;
const LOCAL_TIME: u32 = 0x148;
const UTC_TIME: u32 = 0x158;
const FILE_TIME: u32 = 0x16c;
const SYSTEM_TIME_SIZE: u32 = 0x10;

/// A word's low 16 bits, clamped: 0xffff from 0x10000 on.
fn length_word(count: u32) -> u16 {
    u16::try_from(count).unwrap_or(0xffff)
}

fn add_to(e: &mut Engine, at: u32, n: u32) {
    let v = e.mem.u32(at).wrapping_add(n);
    e.mem.set_u32(at, v);
}

/// Opens the file through the vtable's `Open` with `(0, 0)` when it has no `FILE`.
fn open_if_closed(e: &mut Engine, this: u32) {
    if e.mem.u32(this + FILE) == 0 {
        e.vcall(this, SLOT_OPEN, &args![0u32, 0u32]);
    }
}

// Typed from 00aff990
/// `thiscall(this, swap)`, vtable +0x10: installs the byte-swapping read and write functions in
/// `m_pfnRead` / `m_pfnWrite` with `swap`, the plain ones without.
pub fn set_endian_swap(e: &mut Engine, this: Ptr, swap: bool) {
    let (read, write) = if swap {
        (SWAPPING_READ, SWAPPING_WRITE)
    } else {
        (PLAIN_READ, PLAIN_WRITE)
    };
    e.mem.set_u32(this.addr() + READ_FN, read);
    e.mem.set_u32(this.addr() + WRITE_FN, write);
}

// Typed from 00aff9d0
/// `cdecl(stream, buffer, size)`: the plain `m_pfnRead`, the stream's `ReadF`.
pub fn plain_read(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> u32 {
    e.vcall(stream.addr(), SLOT_READ_F, &args![buffer, size])
        .u32()
}

// Typed from 00aff9f0
/// `cdecl(stream, buffer, size)`: the plain `m_pfnWrite`, the stream's `WriteF`.
pub fn plain_write(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> u32 {
    e.vcall(stream.addr(), SLOT_WRITE_F, &args![buffer, size])
        .u32()
}

// Typed from 00affa10
/// `cdecl(stream, buffer, size, sizes, count)`: the byte-swapping `m_pfnRead`.
pub fn swapping_read(
    e: &mut Engine,
    stream: Ptr,
    buffer: u32,
    size: u32,
    sizes: u32,
    count: u32,
) -> u32 {
    if size == 0 {
        return 0;
    }
    let read = e
        .vcall(stream.addr(), SLOT_READ_F, &args![buffer, size])
        .u32();
    if sizes != 0 {
        e.call(SWAP_COMPONENTS, &args![buffer, size, sizes, count]);
    }
    read
}

// Typed from 00affa60
/// `cdecl(stream, buffer, size, sizes, count)`: the byte-swapping `m_pfnWrite`, which swaps a
/// copy from the memory manager and writes that.
pub fn swapping_write(
    e: &mut Engine,
    stream: Ptr,
    buffer: u32,
    size: u32,
    sizes: u32,
    count: u32,
) -> u32 {
    if size == 0 {
        return 0;
    }
    let copy = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, copy, buffer, size)
    );
    if sizes != 0 {
        e.call(SWAP_COMPONENTS, &args![copy, size, sizes, count]);
    }
    let written = e
        .vcall(stream.addr(), SLOT_WRITE_F, &args![copy, size])
        .u32();
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, copy]);
    written
}

// Typed from 00aff610
/// `thiscall(this)`, vtable +0x1c `GetFileSize`: `iFileSize`, asked of the size slot first when 0.
pub fn get_file_size(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    if e.mem.u32(t + FILE_SIZE) == 0 {
        e.vcall(t, SLOT_SIZE, &args![]);
    }
    e.mem.u32(t + FILE_SIZE)
}

// Typed from 00aff950
/// `thiscall(this, buffer, count)`, vtable +0x48 `WriteF`: `NiFile`'s buffered write, its answer
/// added to `iTrueFilePos`.
pub fn write_f(e: &mut Engine, this: Ptr, buffer: Ptr, count: u32) -> u32 {
    let t = this.addr();
    let written = e.call(NI_FILE_WRITE, &args![t, buffer, count]).u32();
    add_to(e, t + TRUE_POS, written);
    written
}

// Typed from 00affc60
/// `thiscall(this)`, vtable +0x40 `Exist`: whether `_access(pFileName, 0)` is not -1.
pub fn exist(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        crt::FAMILY,
        0x00ec_bf05,
        crt::stdio::access(e, Ptr::new(this.addr() + FILE_NAME), 0)
    ) != -1
}

// Typed from 00affc90
/// `thiscall(this, buffer, size, terminator)`, vtable +0x34 `GetLine`, `RET 0xc`: byte reads
/// through `ReadF` into `buffer` until a short read, the terminator (a sign-extended byte against
/// the zero-extended 16-bit word) or `size - 1` bytes; terminates the buffer and answers the sum of
/// the reads.
pub fn get_line(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32, terminator: u16) -> u32 {
    let t = this.addr();
    let mut total = 0u32;
    let mut index = 0u32;
    e.with_stack(4, |e, byte| {
        while index.wrapping_add(1) < size {
            let read = e.vcall(t, SLOT_READ_F, &args![byte, 1u32]).u32();
            total = total.wrapping_add(read);
            let value = e.mem.u8(byte.addr());
            if read != 1 || i32::from(i8::from_ne_bytes([value])) == i32::from(terminator) {
                break;
            }
            e.mem.set_u8(buffer.addr().wrapping_add(index), value);
            index += 1;
        }
    });
    e.mem.set_u8(buffer.addr().wrapping_add(index), 0);
    total
}

// Typed from 00affd10
/// `thiscall(this)`, `BSFile::Close`: a good open file flushed and `fclose`d; the buffer freed,
/// `m_pBuffer` and `m_pFile` cleared.
pub fn close(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u8(t + GOOD) != 0 && e.mem.u32(t + FILE) != 0 {
        e.call(NI_FILE_FLUSH, &args![t]);
        let handle = e.mem.u32(t + FILE);
        e.call(FCLOSE, &args![handle]);
    }
    let buffer = e.mem.u32(t + BUFFER);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    e.mem.set_u32(t + BUFFER, 0);
    e.mem.set_u32(t + FILE, 0);
}

// Typed from 00aff240
/// `thiscall(this)`, `BSFile::~BSFile`: the vtable, [`close`], `NiFile`'s destructor body.
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BSFILE_VTABLE);
    typed_call!(FAMILY, 0x00af_fd10, close(e, this));
    e.call(NI_FILE_DESTRUCT, &args![this]);
}

// Typed from 00afff20
/// `thiscall(this, flags)`, vtable +0: the scalar deleting destructor; frees `this` with bit 0.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00af_f240, destruct(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aff490
/// `thiscall(this)`, `BSFile::CheckIsGood`: `m_bGood` is whether a `FILE` is open. An open file
/// with a buffer size and no buffer gets one under allocation context 0x17; a size of -1 is the
/// whole file (`GetFileSize`), read into the buffer at once, a short read clearing `m_bGood`.
pub fn check_is_good(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + FILE) == 0 {
        e.mem.set_u8(t + GOOD, 0);
        return;
    }
    e.mem.set_u8(t + GOOD, 1);
    if e.mem.u32(t + BUFFER_SIZE) == 0 || e.mem.u32(t + BUFFER) != 0 {
        return;
    }
    let context = e.tls() + ALLOCATION_CONTEXT;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, FILE_BUFFER_CONTEXT);
    let whole = e.mem.u32(t + BUFFER_SIZE) == u32::MAX;
    if whole {
        let size = e.vcall(t, SLOT_GET_FILE_SIZE, &args![]).u32();
        e.mem.set_u32(t + BUFFER_SIZE, size);
    }
    let size = e.mem.u32(t + BUFFER_SIZE);
    let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.mem.set_u32(t + BUFFER, buffer);
    if whole {
        let size = e.mem.u32(t + BUFFER_SIZE);
        e.mem.set_u32(t + BUFFER_READ_SIZE, size);
        e.mem.set_u32(t + BUFFER_POS, 0);
        let buffer = e.mem.u32(t + BUFFER);
        let size = e.mem.u32(t + BUFFER_SIZE);
        let read = e.call(NI_FILE_READ_DIRECT, &args![t, buffer, size]).u32();
        if read != e.mem.u32(t + BUFFER_SIZE) {
            e.mem.set_u8(t + GOOD, 0);
        }
    }
    let context = e.tls() + ALLOCATION_CONTEXT;
    e.mem.set_u32(context, saved);
}

// Typed from 00aff2a0
/// `thiscall(this, file)`, `RET 4`: true at once with a `FILE`; else takes `file` as its `FILE`,
/// [`check_is_good`], and answers `m_bGood`.
pub fn open_with(e: &mut Engine, this: Ptr, file: u32) -> u8 {
    let t = this.addr();
    if e.mem.u32(t + FILE) != 0 {
        return 1;
    }
    e.mem.set_u32(t + BUFFER_POS, 0);
    e.mem.set_u32(t + BUFFER_READ_SIZE, 0);
    e.mem.set_u32(t + BUFFER, 0);
    e.mem.set_u32(t + FILE, file);
    typed_call!(FAMILY, 0x00af_f490, check_is_good(e, this));
    e.mem.u8(t + GOOD)
}

/// `m_pfnRead` with `(this, buffer, size, &count, 1)`, the count local 1; its answer added to
/// `m_uiAbsoluteCurrentPos`.
fn read_through_pointer(e: &mut Engine, t: u32, buffer: u32, size: u32) -> u32 {
    let read = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        let function = e.mem.u32(t + READ_FN);
        e.call(function, &args![t, buffer, size, count, 1u32]).u32()
    });
    add_to(e, t + ABSOLUTE_POS, read);
    read
}

/// `m_pfnWrite` the same way, its answer added to `m_uiAbsoluteCurrentPos` and `iTrueFilePos`.
fn write_through_pointer(e: &mut Engine, t: u32, buffer: u32, size: u32) -> u32 {
    let written = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        let function = e.mem.u32(t + WRITE_FN);
        e.call(function, &args![t, buffer, size, count, 1u32]).u32()
    });
    add_to(e, t + ABSOLUTE_POS, written);
    add_to(e, t + TRUE_POS, written);
    written
}

// Typed from 00aff640
/// `thiscall(this, string, limit)`, `RET 8`: a wide string read 2 bytes at a time through
/// `m_pfnRead` into the `BSStringT<wchar_t>` `string`, a short read or more than `limit` bytes
/// ending it; each full local of 0x104 characters or the end is set (`00afff50`) or appended
/// ([`wide_append`]). Answers the bytes read over 2.
pub fn read_wide(e: &mut Engine, this: Ptr, string: u32, limit: u32) -> u32 {
    let t = this.addr();
    open_if_closed(e, t);
    e.with_stack(WIDE_FRAME, |e, locals| {
        let character = locals.addr();
        let text = character + 4;
        // `EBP` is taken as the guest frame's `character + 0x21c`; the exe's own `EBP` differs.
        let cookie = e.mem.u32(SECURITY_COOKIE) ^ character.wrapping_add(0x21c);
        e.mem.set_u32(character + WIDE_COOKIE, cookie);
        let index_at = character + WIDE_INDEX;
        let handed_at = character + WIDE_HANDED;
        let read_at = character + WIDE_READ;
        e.mem.set_u32(index_at, 0);
        e.mem.set_u32(handed_at, 0);
        e.mem.set_u32(read_at, 0);
        loop {
            let got = read_through_pointer(e, t, character, 2);
            let read = e.mem.u32(read_at).wrapping_add(got);
            e.mem.set_u32(read_at, read);
            if got != 2 {
                e.mem.set_u16(character, 0);
            }
            if read > limit {
                e.mem.set_u16(character, 0);
            }
            let c = e.mem.u16(character);
            let index = e.mem.u32(index_at);
            e.mem.set_u16(text.wrapping_add(index.wrapping_mul(2)), c);
            let index = index.wrapping_add(1);
            e.mem.set_u32(index_at, index);
            if index == WIDE_PART || c == 0 {
                if e.mem.u32(handed_at) != 0 {
                    typed_call!(FAMILY, 0x00b0_0120, wide_append(e, Ptr::new(string), text));
                } else {
                    typed_call!(
                        FAMILY,
                        0x00af_ff50,
                        wide_set(e, Ptr::new(string), text, 0u32)
                    );
                }
                let handed = e.mem.u32(handed_at).wrapping_add(e.mem.u32(index_at));
                e.mem.set_u32(handed_at, handed);
                if e.mem.u16(character) == 0 {
                    break;
                }
                e.mem.set_u32(index_at, 0);
            }
        }
        e.mem.u32(read_at) >> 1
    })
}

// Typed from 00aff7c0
/// `thiscall(this, string, limit)`, `BSFile::Read`, `RET 8`: as [`read_wide`] a byte at a time
/// into the `BSStringT<char>` `string`, parts of 0x103 characters terminated, set (`004037f0`) or
/// appended (`00404820`). Answers the bytes read.
pub fn read(e: &mut Engine, this: Ptr, string: u32, limit: u32) -> u32 {
    let t = this.addr();
    open_if_closed(e, t);
    e.with_stack(0x108, |e, locals| {
        let character = locals.addr();
        let text = character + 1;
        let mut index = 0u32;
        let mut handed = 0u32;
        let mut read = 0u32;
        loop {
            let got = read_through_pointer(e, t, character, 1);
            read = read.wrapping_add(got);
            if got != 1 {
                e.mem.set_u8(character, 0);
            }
            if read > limit {
                e.mem.set_u8(character, 0);
            }
            let c = e.mem.u8(character);
            e.mem.set_u8(text.wrapping_add(index), c);
            index = index.wrapping_add(1);
            if index == NARROW_PART || c == 0 {
                e.mem.set_u8(text.wrapping_add(index), 0);
                if handed != 0 {
                    e.call(STRING_APPEND, &args![string, text]);
                } else {
                    e.call(STRING_SET, &args![string, text, 0u32]);
                }
                handed = handed.wrapping_add(index);
                if e.mem.u8(character) == 0 {
                    break;
                }
                index = 0;
            }
        }
        read
    })
}

/// A `BSStringT`'s length: `sLen`, or `measure` of its text when that is 0xffff.
fn string_length(e: &mut Engine, string: u32, measure: u32) -> u32 {
    let length = u32::from(e.mem.u16(string + STRING_LEN));
    if length == MEASURE {
        let text = e.mem.u32(string + STRING_TEXT);
        e.call(measure, &args![text]).u32()
    } else {
        length
    }
}

// Typed from 00affaf0
/// `thiscall(this, string, terminator)`, `RET 8`: the `BSStringT<wchar_t>`'s text (and its
/// terminator with `terminator`) written through `m_pfnWrite`; answers the characters written.
pub fn write_wide(e: &mut Engine, this: Ptr, string: Ptr, terminator: u8) -> u32 {
    let s = string.addr();
    let length = string_length(e, s, WCSLEN);
    let text = e.mem.u32(s + STRING_TEXT);
    let size = u32::from(terminator != 0).wrapping_add(length) << 1;
    write_through_pointer(e, this.addr(), text, size) >> 1
}

// Typed from 00affbb0
/// `thiscall(this, string, terminator)`, `RET 8`: the `BSStringT<char>`'s text (and its
/// terminator with `terminator`) written through `m_pfnWrite`; answers the bytes written.
pub fn write(e: &mut Engine, this: Ptr, string: Ptr, terminator: u8) -> u32 {
    let s = string.addr();
    let length = string_length(e, s, STRLEN);
    let text = e.mem.u32(s + STRING_TEXT);
    let size = u32::from(terminator != 0).wrapping_add(length);
    write_through_pointer(e, this.addr(), text, size)
}

// Typed from 00afff50
/// `thiscall(this, text, size)`, `RET 8`: the `BSStringT<wchar_t>` set to `text` with room for at
/// least `size` characters: a new block of `(n + 1) * 2` bytes (all ones on overflow) when the room
/// passes `sMaxLen`, the old one freed; in place otherwise; with no room the block freed and the
/// pointer cleared. Answers whether `text` is not empty.
pub fn wide_set(e: &mut Engine, this: Ptr, text: u32, size: u32) -> bool {
    let s = this.addr();
    let length = if text != 0 {
        typed_call!(crt::FAMILY, 0x00ec_db00, crt::misc2::wcslen(e, text))
    } else {
        0
    };
    let room = length.max(size);
    if room > u32::from(e.mem.u16(s + STRING_MAX)) {
        let old = e.mem.u32(s + STRING_TEXT);
        let request = room.wrapping_add(1).saturating_mul(2);
        let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, request]).u32();
        e.mem.set_u32(s + STRING_TEXT, buffer);
        let buffer = e.mem.u32(s + STRING_TEXT);
        if text != 0 {
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, buffer, text, length.wrapping_mul(2).wrapping_add(2))
            );
        } else {
            e.mem.set_u16(buffer, 0);
        }
        if old != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
        }
        e.mem.set_u16(s + STRING_MAX, length_word(room));
    } else if room != 0 {
        let buffer = e.mem.u32(s + STRING_TEXT);
        if text != 0 {
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, buffer, text, length.wrapping_mul(2).wrapping_add(2))
            );
        } else {
            e.mem.set_u16(buffer, 0);
        }
    } else {
        let old = e.mem.u32(s + STRING_TEXT);
        if old != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
        }
        e.mem.set_u32(s + STRING_TEXT, 0);
        e.mem.set_u16(s + STRING_MAX, 0);
    }
    e.mem.set_u16(s + STRING_LEN, length_word(length));
    length != 0
}

// Typed from 00b00120
/// `thiscall(this, text)`, `RET 4`: the `BSStringT<wchar_t>` append: nothing for a null `text`, an
/// empty string set to it ([`wide_set`]); else grown when the new length passes `sMaxLen`, `text`
/// and its terminator copied after the current text, `sLen` the new length. Answers `this`.
pub fn wide_append(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    let s = this.addr();
    if text == 0 {
        return this;
    }
    if e.mem.u32(s + STRING_TEXT) == 0 {
        typed_call!(FAMILY, 0x00af_ff50, wide_set(e, this, text, 0u32));
        return this;
    }
    let added = typed_call!(crt::FAMILY, 0x00ec_db00, crt::misc2::wcslen(e, text));
    let total = string_length(e, s, WCSLEN).wrapping_add(added);
    if total > u32::from(e.mem.u16(s + STRING_MAX)) {
        let own = e.mem.u32(s + STRING_TEXT);
        typed_call!(FAMILY, 0x00af_ff50, wide_set(e, this, own, total));
    }
    let length = string_length(e, s, WCSLEN);
    let end = e
        .mem
        .u32(s + STRING_TEXT)
        .wrapping_add(length.wrapping_mul(2));
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, end, text, added.wrapping_mul(2).wrapping_add(2))
    );
    e.mem.set_u16(s + STRING_LEN, length_word(total));
    this
}

// Typed from 00b00260
/// `thiscall(this, path, mode, buffer size, open byte)`, `BSFile::BSFile`, `RET 0x10`: `NiFile`'s
/// constructor, the vtable, the plain read and write pair, the mode (+0x28) and buffer size
/// (+0x10), the other fields cleared (+0x38 to -1); a path shorter than 0x104 copied into
/// `pFileName` and, in mode 1, opened; in mode 0 `m_bGood` set to whether it exists.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    path: Ptr,
    mode: u32,
    buffer_size: u32,
    open_byte: u8,
) -> Ptr {
    let t = this.addr();
    e.call(NI_FILE_CONSTRUCT, &args![t]);
    e.mem.set_u32(t, BSFILE_VTABLE);
    typed_call!(FAMILY, 0x00af_f990, set_endian_swap(e, this, false));
    e.mem.set_u32(t + MODE, mode);
    e.mem.set_u32(t + BUFFER_SIZE, buffer_size);
    for offset in [
        BUFFER_READ_SIZE,
        BUFFER_POS,
        BUFFER,
        FILE,
        TRUE_POS,
        0x14c,
        0x148,
        FILE_SIZE,
    ] {
        e.mem.set_u32(t + offset, 0);
    }
    e.mem.set_u8(t + 0x30, 0);
    e.mem.set_u32(t + 0x34, 0);
    e.mem.set_u32(t + 0x38, u32::MAX);
    e.mem.set_u32(t + 0x3c, 0);
    e.mem.set_u32(t + 0x40, 0);
    let length = typed_call!(
        crt::FAMILY,
        0x00ec_6130,
        crt::string::strlen(e, path.addr())
    );
    if length >= FILE_NAME_SIZE {
        e.mem.set_u8(t + FILE_NAME, 0);
    } else {
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(t + FILE_NAME), FILE_NAME_SIZE, path)
        );
        if mode == UPDATE_MODE {
            e.call(OPEN, &args![t, 0u32, u32::from(open_byte)]);
        }
    }
    if mode == READ_MODE {
        let exists = typed_call!(FAMILY, 0x00af_fc60, exist(e, this));
        e.mem.set_u8(t + GOOD, u8::from(exists));
    }
    this
}

// Typed from 00b00650
/// `thiscall(this, buffer, size)`, vtable +0x44 `BSFile::ReadF`, `RET 8`: opened first without a
/// `FILE`; `NiFile`'s buffered read, its answer added to `iTrueFilePos`.
pub fn read_f(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32) -> u32 {
    let t = this.addr();
    open_if_closed(e, t);
    let read = e.call(NI_FILE_READ, &args![t, buffer, size]).u32();
    add_to(e, t + TRUE_POS, read);
    read
}

// Typed from 00b00590
/// `thiscall(this, offset, origin)`, vtable +0x14, `RET 8`: the seek. The target is the offset
/// (set; in mode 0 seeking by the distance from `iTrueFilePos` from the current origin),
/// `iTrueFilePos` plus it (current), the size slot less it (end), else `iTrueFilePos`; only a new
/// target runs `NiFile`'s seek and becomes `iTrueFilePos`.
pub fn seek(e: &mut Engine, this: Ptr, offset: u32, origin: u32) {
    let t = this.addr();
    let (mut offset, mut origin) = (offset, origin);
    let target = if origin == e.mem.u32(SEEK_SET_WORD) {
        if e.mem.u32(t + MODE) == READ_MODE {
            let target = offset;
            origin = e.mem.u32(SEEK_CUR_WORD);
            offset = offset.wrapping_sub(e.mem.u32(t + TRUE_POS));
            target
        } else {
            offset
        }
    } else if origin == e.mem.u32(SEEK_CUR_WORD) {
        e.mem.u32(t + TRUE_POS).wrapping_add(offset)
    } else if origin == e.mem.u32(SEEK_END_WORD) {
        e.vcall(t, SLOT_SIZE, &args![]).u32().wrapping_sub(offset)
    } else {
        e.mem.u32(t + TRUE_POS)
    };
    if target != e.mem.u32(t + TRUE_POS) {
        e.call(NI_FILE_SEEK, &args![t, offset, origin]);
        e.mem.set_u32(t + TRUE_POS, target);
    }
}

// Typed from 00affd80
/// `thiscall(this, size)`, `RET 4`: the buffer resized to `size`, capped at the larger of 0x4000
/// and the size slot; the same size answers true at once. Else under allocation context 0x17: a
/// seek to the start, a flush, the old buffer freed, the new one allocated; a failed allocation
/// falls back to the size at `011acff8` and answers false. `iTrueFilePos` is cleared.
pub fn set_buffer_size(e: &mut Engine, this: Ptr, size: u32) -> bool {
    let t = this.addr();
    let mut result = true;
    let limit = e.vcall(t, SLOT_SIZE, &args![]).u32().max(MIN_BUFFER_SIZE);
    let size = size.min(limit);
    if size == e.mem.u32(t + BUFFER_SIZE) {
        return result;
    }
    let context = e.tls() + ALLOCATION_CONTEXT;
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, FILE_BUFFER_CONTEXT);
    let origin = e.mem.u32(SEEK_SET_WORD);
    e.call(NI_FILE_SEEK, &args![t, 0u32, origin]);
    e.call(NI_FILE_FLUSH, &args![t]);
    let old = e.mem.u32(t + BUFFER);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(t + BUFFER_SIZE, size);
    let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.mem.set_u32(t + BUFFER, buffer);
    if e.mem.u32(t + BUFFER) == 0 {
        let fallback = e.mem.u32(FALLBACK_BUFFER_SIZE);
        e.mem.set_u32(t + BUFFER_SIZE, fallback);
        let fallback = e.mem.u32(t + BUFFER_SIZE);
        let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, fallback]).u32();
        e.mem.set_u32(t + BUFFER, buffer);
        result = false;
    }
    e.mem.set_u32(t + TRUE_POS, 0);
    let context = e.tls() + ALLOCATION_CONTEXT;
    e.mem.set_u32(context, saved);
    result
}

// Typed from 00b003c0
/// `thiscall(this, out)`, `RET 4`: the file's last write time as local time into the 16-byte
/// `SYSTEMTIME` `out`. Without a `FILE` a zeroed local (`memset`); else `FindFirstFileA` on the
/// name (slot +0x18), its `ftLastWriteTime` kept when the handle is not -1, `FindClose` whatever
/// it is, then `FileTimeToSystemTime` and `SystemTimeToTzSpecificLocalTime`, their answers
/// unchecked. Answers `out`.
pub fn last_write_time(e: &mut Engine, this: u32, out: u32) -> u32 {
    e.with_stack(TIME_FRAME, |e, frame| {
        let frame = frame.addr();
        let local = frame + LOCAL_TIME;
        if e.mem.u32(this.wrapping_add(FILE)) == 0 {
            typed_call!(
                crt::FAMILY,
                0x00ec_61c0,
                crt::mem::memset(e, local, 0, SYSTEM_TIME_SIZE)
            );
        } else {
            let name = e.vcall(this, SLOT_NAME, &args![]).u32();
            let handle = e
                .call(FIND_FIRST_FILE_A, &args![name, frame + FIND_DATA])
                .u32();
            if handle != INVALID_HANDLE {
                let low = e.mem.u32(frame + FIND_LAST_WRITE);
                let high = e.mem.u32(frame + FIND_LAST_WRITE + 4);
                e.mem.set_u32(frame + FILE_TIME, low);
                e.mem.set_u32(frame + FILE_TIME + 4, high);
            }
            e.call(FIND_CLOSE, &args![handle]);
            e.call(
                FILE_TIME_TO_SYSTEM_TIME,
                &args![frame + FILE_TIME, frame + UTC_TIME],
            );
            e.call(SYSTEM_TIME_TO_LOCAL, &args![0u32, frame + UTC_TIME, local]);
        }
        for i in 0..SYSTEM_TIME_SIZE / 4 {
            let word = e.mem.u32(local + 4 * i);
            e.mem.set_u32(out.wrapping_add(4 * i), word);
        }
    });
    out
}

// Typed from 00b004c0
/// `thiscall(this, two words)`, `RET 8`: answers 1.
pub fn answers_one(_e: &mut Engine, _this: u32, _first: u32, _second: u32) -> u8 {
    1
}

// Typed from 00b004d0
/// `thiscall(this)`: does nothing.
pub fn does_nothing(_e: &mut Engine, _this: u32) {}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x00af_f240, destruct(Ptr)),
        entry!(0x00af_f2a0, open_with(Ptr, u32) -> u8),
        entry!(0x00af_f490, check_is_good(Ptr)),
        entry!(0x00af_f610, get_file_size(Ptr) -> u32),
        entry!(0x00af_f640, read_wide(Ptr, u32, u32) -> u32),
        entry!(0x00af_f7c0, read(Ptr, u32, u32) -> u32),
        entry!(0x00af_f950, write_f(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_f990, set_endian_swap(Ptr, bool)),
        entry!(0x00af_f9d0, plain_read(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_f9f0, plain_write(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_fa10, swapping_read(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00af_fa60, swapping_write(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00af_faf0, write_wide(Ptr, Ptr, u8) -> u32),
        entry!(0x00af_fbb0, write(Ptr, Ptr, u8) -> u32),
        entry!(0x00af_fc60, exist(Ptr) -> bool),
        entry!(0x00af_fc90, get_line(Ptr, Ptr, u32, u16) -> u32),
        entry!(0x00af_fd10, close(Ptr)),
        entry!(0x00af_fd80, set_buffer_size(Ptr, u32) -> bool),
        entry!(0x00af_ff20, delete(Ptr, u32) -> Ptr),
        entry!(0x00af_ff50, wide_set(Ptr, u32, u32) -> bool),
        entry!(0x00b0_0120, wide_append(Ptr, u32) -> Ptr),
        entry!(0x00b0_0260, construct(Ptr, Ptr, u32, u32, u8) -> Ptr),
        entry!(0x00b0_03c0, last_write_time(u32, u32) -> u32),
        entry!(0x00b0_04c0, answers_one(u32, u32, u32) -> u8),
        entry!(0x00b0_04d0, does_nothing(u32)),
        entry!(0x00b0_0590, seek(Ptr, u32, u32)),
        entry!(0x00b0_0650, read_f(Ptr, Ptr, u32) -> u32),
    ]
}
