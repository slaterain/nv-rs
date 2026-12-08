//! Gamebryo's `NiFile` and its neighbours in `NiSystem` (`00aa1380` to `00aa1b30`, and
//! `NiBinaryStream`'s scalar deleting destructor `00aa1db0`): the path normaliser, the allocator's
//! small allocate and free wrappers, the `NiFile` buffered read, write, flush and destructors, the
//! stream functions `00aa1b30` installs, the `NiFile::GetFile` and `NiFile::Access` thunks with
//! the access test behind the second, and the processor facts block (`011f6078`).
//!
//! **Native.** The exe's order of reads, stores and calls stays. The `NiFile` constructor
//! (`00aa14d0`), its file size (`00aa15f0`) and its seek (`00aa16d0`) stay translated: a fix
//! replaces them (`overridable.tsv`), and a family on by default holds no such address; the
//! access test calls the constructor by address. The allocator's methods stay virtual; the CRT's
//! file calls, `memcpy`, the memory manager and the imports are called by address.
//!
//! **Which thread.** The main thread and the loaders' threads, which read files. Integers, but for
//! the performance counter frequency, which the exe loads with `FILD` and stores with `FSTP` as a
//! float: one rounding from the exact 64-bit integer under the thread's control word, which
//! `fild64(..).store32()` gives.

use super::FAMILY;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The Gamebryo allocator reference (`011f6080`): a word pointing to the word holding the
/// allocator; its allocate and deallocate methods (vtable +4, +8).
const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
const ALLOCATE_SLOT: u32 = 0x4;
const DEALLOCATE_SLOT: u32 = 0x8;
/// The memory manager (`011f6238`) with its allocate (`00aa3e40`) and deallocate (`00aa4060`),
/// thiscall, one word each.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// The import slots of `GetSystemInfo`, `QueryPerformanceFrequency`, `CreateDirectoryA` and
/// `GetFileAttributesA` (stdcall).
const IMPORT_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
const IMPORT_QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
const IMPORT_CREATE_DIRECTORY: u32 = 0x00fd_f0b8;
const IMPORT_GET_FILE_ATTRIBUTES: u32 = 0x00fd_f160;
/// Where `00aa1920` keeps its 8-byte block: the processor count, then the counter frequency.
const SYSTEM_FACTS: u32 = 0x011f_6078;
/// `00aa1920`'s frame: `SYSTEM_INFO` at +0xc (its `dwNumberOfProcessors` at +0x14 of it) and the
/// frequency's quadword at +4.
const FACTS_FRAME: u32 = 0x30;
const FACTS_SYSTEM_INFO: u32 = 0xc;
const SYSTEM_INFO_PROCESSORS: u32 = 0x14;
const FACTS_FREQUENCY: u32 = 0x4;

/// The `NiFile` vtable (`010a2490`) and the `NiBinaryStream` vtable (`010a24b8`).
const NI_FILE_VTABLE: u32 = 0x010a_2490;
const BINARY_STREAM_VTABLE: u32 = 0x010a_24b8;
/// The `NiFile` fields (PC offsets): the stream's read and write functions (+8, +0xc),
/// `m_uiBufferAllocSize`, `m_uiBufferReadSize`, `m_uiPos`, `m_uiCurrentFilePos`, `m_pBuffer`, `m_pFile` (the CRT `FILE`), `m_eMode` (0 reads) and `m_bGood`.
const READ_FUNCTION: u32 = 0x8;
const WRITE_FUNCTION: u32 = 0xc;
const BUFFER_ALLOC_SIZE: u32 = 0x10;
const BUFFER_READ_SIZE: u32 = 0x14;
const POS: u32 = 0x18;
const CURRENT_FILE_POS: u32 = 0x1c;
const BUFFER: u32 = 0x20;
const FILE: u32 = 0x24;
const MODE: u32 = 0x28;
const GOOD: u32 = 0x2c;
/// The size of an `NiFile` on PC.
const NI_FILE_SIZE: u32 = 0x30;
/// `NiBinaryStream`'s constructor (`00aa1d10`) and destructor (`00aa1d30`), thiscall.
const BINARY_STREAM_CONSTRUCTOR: u32 = 0x00aa_1d10;
const BINARY_STREAM_DESTRUCTOR: u32 = 0x00aa_1d30;
/// The `NiFile` constructor (`00aa14d0`, thiscall: path, mode, buffer size; overridable).
const NI_FILE_CONSTRUCTOR: u32 = 0x00aa_14d0;
/// The file read (`00aa8610`) and write (`00aa8660`), cdecl in `fread`'s order: buffer, element
/// size, count, `FILE`.
const FILE_READ: u32 = 0x00aa_8610;
const FILE_WRITE: u32 = 0x00aa_8660;
/// `fclose` (`00ec9907`) and `memcpy` (`00ec44d0`: destination, source, size), cdecl.
const FCLOSE: u32 = 0x00ec_9907;
/// `00aa10f0` (cdecl, one word): frees a buffer.
const FREE_BUFFER: u32 = 0x00aa_10f0;
/// The cells `NiFile::GetFile` (`011ac224`) and `NiFile::Access` (`011ac228`) jump through.
const GET_FILE_CELL: u32 = 0x011a_c224;
const ACCESS_CELL: u32 = 0x011a_c228;
/// The read and write functions `00aa1b30` installs: byte-swapping, then plain.
const SWAPPING_READ: u32 = 0x00aa_19e0;
const SWAPPING_WRITE: u32 = 0x00aa_1ad0;
const PLAIN_READ: u32 = 0x00aa_19a0;
const PLAIN_WRITE: u32 = 0x00aa_19c0;
/// `GetFileAttributesA`'s failure and `FILE_ATTRIBUTE_DIRECTORY`'s bit.
const INVALID_FILE_ATTRIBUTES: u32 = 0xffff_ffff;
const DIRECTORY_BIT: u32 = 4;

/// The file's functions, by exe address.
#[rustfmt::skip]
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_1380, normalize_path(u32)),
        entry!(0x00aa_13e0, allocate(u32) -> u32),
        entry!(0x00aa_1420, allocate_kind_2(u32) -> u32),
        entry!(0x00aa_1460, free_sized(u32, u32)),
        entry!(0x00aa_1490, free(u32)),
        entry!(0x00aa_14b0, construct_closed(u32) -> u32),
        entry!(0x00aa_1570, read_direct(u32, u32, u32) -> u32),
        entry!(0x00aa_15a0, flush(u32) -> bool),
        entry!(0x00aa_1650, create_directory(u32) -> bool),
        entry!(0x00aa_1670, is_directory(u32) -> bool),
        entry!(0x00aa_1690, destruct(u32)),
        entry!(0x00aa_1750, read(u32, u32, u32) -> u32),
        entry!(0x00aa_1810, write(u32, u32, u32) -> u32),
        entry!(0x00aa_18c0, scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x00aa_1920, keep_system_facts()),
        entry!(0x00aa_1980, free_system_facts()),
        entry!(0x00aa_19a0, stream_read(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_19c0, stream_write(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_19e0, stream_read_swapped(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_1a20, get_file(u32, u32, u32) -> u32),
        entry!(0x00aa_1a30, access(u32, u32) -> bool),
        entry!(0x00aa_1a40, access_by_opening(u32, u32) -> u8),
        entry!(0x00aa_1b30, set_endian_swap(u32, u8)),
        entry!(0x00aa_1db0, binary_stream_scalar_deleting_destructor(u32, u8) -> u32),
    ]
}

// Typed from 00aa1380
/// Normalises a path in place (cdecl, one word): `/` becomes `\`, and a `\` after a written `\`
/// is dropped from index 2 on, so a leading `\\` survives. A null path does nothing.
pub fn normalize_path(e: &mut Engine, path: u32) {
    if path == 0 {
        return;
    }
    let mut length = 0u32;
    while e.mem.u8(path.wrapping_add(length)) != 0 {
        length += 1;
    }
    let mut written = 0u32;
    let mut after_backslash = false;
    for index in 0..length {
        let mut byte = e.mem.u8(path.wrapping_add(index));
        if byte == b'/' {
            byte = b'\\';
        }
        let backslash = byte == b'\\';
        if !(backslash && after_backslash && index > 1) {
            e.mem.set_u8(path.wrapping_add(written), byte);
            after_backslash = backslash;
            written += 1;
        }
    }
    e.mem.set_u8(path.wrapping_add(written), 0);
}

/// The allocator behind [`ALLOCATOR_REFERENCE`].
fn allocator(e: &Engine) -> u32 {
    let reference = e.mem.u32(ALLOCATOR_REFERENCE);
    e.mem.u32(reference)
}

/// The allocator's allocate (vtable +4) with the size (0 asked as 1) and a word holding 4 passed
/// by address as locals, then the two words that tell the kinds apart, 0, -1 and 0.
fn allocate_as(e: &mut Engine, size: u32, kind: [u32; 2]) -> u32 {
    let size = if size == 0 { 1 } else { size };
    let allocator = allocator(e);
    e.with_stack(8, |e, locals| {
        let locals = locals.addr();
        e.mem.set_u32(locals, size);
        e.mem.set_u32(locals + 4, 4);
        e.vcall(
            allocator,
            ALLOCATE_SLOT,
            &args![
                locals,
                locals + 4,
                kind[0],
                kind[1],
                0u32,
                0xffff_ffffu32,
                0u32
            ],
        )
        .u32()
    })
}

// Typed from 00aa13e0
/// Allocates through the Gamebryo allocator (cdecl, the size), passing 1, 1 as the kind.
pub fn allocate(e: &mut Engine, size: u32) -> u32 {
    allocate_as(e, size, [1, 1])
}

// Typed from 00aa1420
/// Allocates through the Gamebryo allocator (cdecl, the size), passing 2, 0 as the kind.
pub fn allocate_kind_2(e: &mut Engine, size: u32) -> u32 {
    allocate_as(e, size, [2, 0])
}

// Typed from 00aa1460
/// Frees a block of known size (cdecl: block, size) through the allocator's vtable +8 with
/// `(block, 3, size)`; a null block does nothing.
pub fn free_sized(e: &mut Engine, block: u32, size: u32) {
    if block == 0 {
        return;
    }
    let allocator = allocator(e);
    e.vcall(allocator, DEALLOCATE_SLOT, &args![block, 3u32, size]);
}

// Typed from 00aa1490
/// Frees a block (cdecl, one word) through the allocator's vtable +8 with `(block, 4, -1)`; a
/// null block does nothing.
pub fn free(e: &mut Engine, block: u32) {
    if block == 0 {
        return;
    }
    let allocator = allocator(e);
    e.vcall(
        allocator,
        DEALLOCATE_SLOT,
        &args![block, 4u32, 0xffff_ffffu32],
    );
}

// Typed from 00aa14b0
/// An `NiFile` constructor with no file (thiscall): the base constructor, then `m_pBuffer`,
/// `m_pFile` and `m_uiCurrentFilePos` cleared and the `NiFile` vtable. Answers `this`.
pub fn construct_closed(e: &mut Engine, this: u32) -> u32 {
    e.call(BINARY_STREAM_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this + BUFFER, 0);
    e.mem.set_u32(this + FILE, 0);
    e.mem.set_u32(this + CURRENT_FILE_POS, 0);
    e.mem.set_u32(this, NI_FILE_VTABLE);
    this
}

// Typed from 00aa1570
/// Reads straight from the file into a buffer (thiscall, `RET 8`: buffer, count), counting what
/// was read in `m_uiCurrentFilePos`; answers it.
pub fn read_direct(e: &mut Engine, this: u32, buffer: u32, count: u32) -> u32 {
    let file = e.mem.u32(this + FILE);
    let read = e.call(FILE_READ, &args![buffer, 1u32, count, file]).u32();
    let position = e.mem.u32(this + CURRENT_FILE_POS);
    e.mem
        .set_u32(this + CURRENT_FILE_POS, position.wrapping_add(read));
    read
}

// Typed from 00aa15a0
/// The `NiFile` buffer flush (thiscall). A short write clears `m_bGood` and answers false.
pub fn flush(e: &mut Engine, this: u32) -> bool {
    if e.mem.u32(this + MODE) == 0 {
        e.mem.set_u32(this + BUFFER_READ_SIZE, 0);
    } else {
        let pending = e.mem.u32(this + POS);
        if pending != 0 {
            let buffer = e.mem.u32(this + BUFFER);
            let file = e.mem.u32(this + FILE);
            let written = e
                .call(FILE_WRITE, &args![buffer, 1u32, pending, file])
                .u32();
            if written != e.mem.u32(this + POS) {
                e.mem.set_u8(this + GOOD, 0);
                return false;
            }
        }
    }
    e.mem.set_u32(this + POS, 0);
    true
}

// Typed from 00aa1650
/// `CreateDirectoryA(path, null)` (cdecl, the path), answering whether it succeeded.
pub fn create_directory(e: &mut Engine, path: u32) -> bool {
    e.call(IMPORT_CREATE_DIRECTORY, &args![path, 0u32]).u32() != 0
}

// Typed from 00aa1670
/// Whether a path is a directory (cdecl, the path), by `GetFileAttributesA`; a failed call
/// answers false.
pub fn is_directory(e: &mut Engine, path: u32) -> bool {
    let attributes = e.call(IMPORT_GET_FILE_ATTRIBUTES, &args![path]).u32();
    if attributes == INVALID_FILE_ATTRIBUTES {
        return false;
    }
    (attributes >> DIRECTORY_BIT) & 1 != 0
}

/// The `NiFile` destructor body shared by `00aa1690` and `00aa18c0`: the vtable, then a good open
/// file flushed and closed, the buffer freed and the base destructor run.
fn destroy(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, NI_FILE_VTABLE);
    if e.mem.u8(this + GOOD) != 0 && e.mem.u32(this + FILE) != 0 {
        typed_call!(FAMILY, 0x00aa_15a0, flush(e, this));
        let file = e.mem.u32(this + FILE);
        e.call(FCLOSE, &args![file]);
    }
    let buffer = e.mem.u32(this + BUFFER);
    e.call(FREE_BUFFER, &args![buffer]);
    e.call(BINARY_STREAM_DESTRUCTOR, &args![this]);
}

// Typed from 00aa1690
/// The `NiFile` destructor (thiscall); it ends in a jump to the base destructor.
pub fn destruct(e: &mut Engine, this: u32) {
    destroy(e, this);
}

// Typed from 00aa1750
/// The buffered `NiFile` read (thiscall, `RET 8`: buffer, count); answers the bytes delivered,
/// 0 when the file is not good. A remainder larger than `m_uiBufferAllocSize` after the flush is
/// read straight into the caller's buffer; a smaller one refills `m_pBuffer`.
pub fn read(e: &mut Engine, this: u32, buffer: u32, count: u32) -> u32 {
    if e.mem.u8(this + GOOD) == 0 {
        return 0;
    }
    let mut destination = buffer;
    let mut count = count;
    let position = e.mem.u32(this + POS);
    let available = e.mem.u32(this + BUFFER_READ_SIZE).wrapping_sub(position);
    let mut delivered = 0u32;
    if count > available {
        if available != 0 {
            let source = e.mem.u32(this + BUFFER).wrapping_add(position);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, destination, source, available)
            );
            destination = destination.wrapping_add(available);
            count = count.wrapping_sub(available);
            delivered = available;
        }
        typed_call!(FAMILY, 0x00aa_15a0, flush(e, this));
        let alloc_size = e.mem.u32(this + BUFFER_ALLOC_SIZE);
        let file = e.mem.u32(this + FILE);
        if count > alloc_size {
            let read = e
                .call(FILE_READ, &args![destination, 1u32, count, file])
                .u32();
            let file_position = e.mem.u32(this + CURRENT_FILE_POS);
            e.mem
                .set_u32(this + CURRENT_FILE_POS, file_position.wrapping_add(read));
            return read.wrapping_add(delivered);
        }
        let own = e.mem.u32(this + BUFFER);
        let read = e.call(FILE_READ, &args![own, 1u32, alloc_size, file]).u32();
        let file_position = e.mem.u32(this + CURRENT_FILE_POS);
        e.mem
            .set_u32(this + CURRENT_FILE_POS, file_position.wrapping_add(read));
        e.mem.set_u32(this + BUFFER_READ_SIZE, read);
        if read < count {
            count = read;
        }
    }
    let source = e.mem.u32(this + BUFFER).wrapping_add(e.mem.u32(this + POS));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, destination, source, count)
    );
    let position = e.mem.u32(this + POS);
    e.mem.set_u32(this + POS, position.wrapping_add(count));
    delivered.wrapping_add(count)
}

// Typed from 00aa1810
/// The buffered `NiFile` write (thiscall, `RET 8`: buffer, count); answers the bytes taken, 0 when
/// the file is not good or the flush fails. A remainder of at least `m_uiBufferAllocSize` after
/// the flush goes straight to the file, not counted in `m_uiCurrentFilePos`.
pub fn write(e: &mut Engine, this: u32, buffer: u32, count: u32) -> u32 {
    if e.mem.u8(this + GOOD) == 0 {
        return 0;
    }
    let mut source = buffer;
    let mut count = count;
    let position = e.mem.u32(this + POS);
    let room = e.mem.u32(this + BUFFER_ALLOC_SIZE).wrapping_sub(position);
    let mut taken = 0u32;
    if count > room {
        if room != 0 {
            let destination = e.mem.u32(this + BUFFER).wrapping_add(position);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, destination, source, room)
            );
            let alloc_size = e.mem.u32(this + BUFFER_ALLOC_SIZE);
            source = source.wrapping_add(room);
            count = count.wrapping_sub(room);
            taken = room;
            e.mem.set_u32(this + POS, alloc_size);
        }
        if !typed_call!(FAMILY, 0x00aa_15a0, flush(e, this)) {
            return 0;
        }
        if count >= e.mem.u32(this + BUFFER_ALLOC_SIZE) {
            let file = e.mem.u32(this + FILE);
            let written = e.call(FILE_WRITE, &args![source, 1u32, count, file]).u32();
            return written.wrapping_add(taken);
        }
    }
    let destination = e.mem.u32(this + BUFFER).wrapping_add(e.mem.u32(this + POS));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, destination, source, count)
    );
    let position = e.mem.u32(this + POS);
    e.mem.set_u32(this + POS, position.wrapping_add(count));
    taken.wrapping_add(count)
}

// Typed from 00aa18c0
/// The `NiFile` scalar deleting destructor (thiscall, `RET 4`: the flags): the destructor body
/// inlined, then with bit 0 of the flags `this` given back to the memory manager. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    destroy(e, this);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa1920
/// Builds the 8-byte facts block (cdecl, no arguments): the processor count from
/// `GetSystemInfo` and the performance counter frequency as a float, kept in `011f6078` (null
/// when the memory manager gives no block).
pub fn keep_system_facts(e: &mut Engine) {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 8u32])
        .u32();
    if block == 0 {
        e.mem.set_u32(SYSTEM_FACTS, 0);
        return;
    }
    e.with_stack(FACTS_FRAME, |e, frame| {
        let frame = frame.addr();
        e.call(IMPORT_GET_SYSTEM_INFO, &args![frame + FACTS_SYSTEM_INFO]);
        let processors = e
            .mem
            .u32(frame + FACTS_SYSTEM_INFO + SYSTEM_INFO_PROCESSORS);
        e.mem.set_u32(block, processors);
        e.call(
            IMPORT_QUERY_PERFORMANCE_FREQUENCY,
            &args![frame + FACTS_FREQUENCY],
        );
        let low = u64::from(e.mem.u32(frame + FACTS_FREQUENCY));
        let high = u64::from(e.mem.u32(frame + FACTS_FREQUENCY + 4));
        let frequency = (high << 32 | low) as i64;
        let stored = engine_core::units::crt::cvt::fild64(frequency).store32();
        e.mem.set_u32(block + 4, stored);
    });
    e.mem.set_u32(SYSTEM_FACTS, block);
}

// Typed from 00aa1980
/// Frees the facts block (cdecl, no arguments) through the memory manager; `011f6078` keeps its
/// value.
pub fn free_system_facts(e: &mut Engine) {
    let block = e.mem.u32(SYSTEM_FACTS);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00aa19a0
/// The plain stream read `00aa1b30` installs (cdecl: file, buffer, count, and the component sizes
/// and their count, not read): `00aa1750`'s answer.
pub fn stream_read(
    e: &mut Engine,
    file: u32,
    buffer: u32,
    count: u32,
    _sizes: u32,
    _size_count: u32,
) -> u32 {
    typed_call!(FAMILY, 0x00aa_1750, read(e, file, buffer, count))
}

// Typed from 00aa19c0
/// The plain stream write `00aa1b30` installs (cdecl: file, buffer, count, and two words not
/// read): `00aa1810`'s answer.
pub fn stream_write(
    e: &mut Engine,
    file: u32,
    buffer: u32,
    count: u32,
    _sizes: u32,
    _size_count: u32,
) -> u32 {
    typed_call!(FAMILY, 0x00aa_1810, write(e, file, buffer, count))
}

// Typed from 00aa19e0
/// The byte-swapping stream read (cdecl: file, buffer, count, component sizes, their count): a
/// count of 0 answers 0; otherwise reads through `00aa1750`, swaps the `count` bytes asked for
/// (`00aa1de0`) and answers what the read gave.
pub fn stream_read_swapped(
    e: &mut Engine,
    file: u32,
    buffer: u32,
    count: u32,
    sizes: u32,
    size_count: u32,
) -> u32 {
    if count == 0 {
        return 0;
    }
    let read = typed_call!(FAMILY, 0x00aa_1750, read(e, file, buffer, count));
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1de0,
        crate::crt::ni_system::swap_components(
            e,
            Ptr::new(buffer),
            count,
            Ptr::new(sizes),
            size_count
        )
    );
    read
}

// Typed from 00aa1a20
/// `NiFile::GetFile` (cdecl: name, mode, buffer size): a jump through `011ac224`.
pub fn get_file(e: &mut Engine, name: u32, mode: u32, buffer_size: u32) -> u32 {
    let target = e.mem.u32(GET_FILE_CELL);
    e.call(target, &args![name, mode, buffer_size]).u32()
}

// Typed from 00aa1a30
/// `NiFile::Access` (cdecl: path, mode): a jump through `011ac228`.
pub fn access(e: &mut Engine, path: u32, mode: u32) -> bool {
    let target = e.mem.u32(ACCESS_CELL);
    e.call(target, &args![path, mode]).bool()
}

// Typed from 00aa1a40
/// The access test `011ac228` starts out holding (cdecl: path, mode): an `NiFile` on its stack
/// opened with no buffer, its `m_bGood` taken, then destroyed.
pub fn access_by_opening(e: &mut Engine, path: u32, mode: u32) -> u8 {
    e.with_stack(NI_FILE_SIZE, |e, file| {
        let file = file.addr();
        e.call(NI_FILE_CONSTRUCTOR, &args![file, path, mode, 0u32]);
        let good = e.mem.u8(file + GOOD);
        typed_call!(FAMILY, 0x00aa_1690, destruct(e, file));
        good
    })
}

// Typed from 00aa1b30
/// Installs a stream's read and write functions (thiscall, `RET 4`: whether to swap bytes).
pub fn set_endian_swap(e: &mut Engine, this: u32, swap: u8) {
    let (read, write) = if swap != 0 {
        (SWAPPING_READ, SWAPPING_WRITE)
    } else {
        (PLAIN_READ, PLAIN_WRITE)
    };
    e.mem.set_u32(this + READ_FUNCTION, read);
    e.mem.set_u32(this + WRITE_FUNCTION, write);
}

// Typed from 00aa1db0
/// `NiBinaryStream`'s scalar deleting destructor (thiscall, `RET 4`: the flags): the vtable, then
/// with bit 0 `this` given back to the memory manager. Answers `this`.
pub fn binary_stream_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u8) -> u32 {
    e.mem.set_u32(this, BINARY_STREAM_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}
