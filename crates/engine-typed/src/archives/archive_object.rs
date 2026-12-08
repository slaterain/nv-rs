//! The `Archive` constructor (`00af7eb0`): its base parts, its header read from the file, its
//! directory and name tables, its file time, and the per-file steps it may run.

use super::file_list::{allocate, free};
use super::file_queries::{ARCHIVE_FLAGS, ARCHIVE_LOCK, ARCHIVE_TYPE, DIRECTORIES, STRLEN};
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::{sync_direct, typed_call};

/// The `BSArchiveHeader` (+0x160) and its fields: `iTag`, `iVersion`, `oFlags`,
/// `iDirectories`, `iDirectoryNamesLength`, `iFileNamesLength`; the header's size in the file.
const HEADER: u32 = 0x160;
const TAG: u32 = 0x160;
const VERSION: u32 = 0x164;
const HEADER_FLAGS: u32 = 0x16c;
const DIRECTORY_COUNT: u32 = 0x170;
const DIRECTORY_NAMES_LENGTH: u32 = 0x178;
const FILE_NAMES_LENGTH: u32 = 0x17c;
const HEADER_SIZE: u32 = 0x24;
/// `oFlags` bits: directory names stored, file names stored, and the one a version below the
/// newest clears.
const DIRECTORY_NAMES_STORED: u32 = 1;
const FILE_NAMES_STORED: u32 = 2;
const OLD_VERSION_CLEARS: u32 = 0x100;
/// The tag (the bytes `BSA` and a zero) and the newest version read.
const BSA_TAG: u32 = 0x0041_5342;
const BSA_VERSION: u32 = 0x68;
/// `Archive` fields past the header: `ArchiveFileTime`, `iFileNameArrayOffset`,
/// `iLastDirectoryIndex`, `iLastFileIndex`, `pDirectoryStringArray`, `pDirectoryStringOffsets`,
/// `pFileNameStringArray`, `pFileNameStringOffsets`, `m_iRuntimeID`.
const FILE_TIME: u32 = 0x188;
const FILE_NAME_ARRAY_OFFSET: u32 = 0x190;
const LAST_DIRECTORY: u32 = 0x194;
const LAST_FILE: u32 = 0x198;
const DIRECTORY_STRINGS: u32 = 0x1b8;
const DIRECTORY_STRING_OFFSETS: u32 = 0x1bc;
const FILE_NAME_STRINGS: u32 = 0x1c0;
const FILE_NAME_STRING_OFFSETS: u32 = 0x1c4;
const RUNTIME_ID: u32 = 0x1c8;
/// `cArchiveFlags` bits: invalid, headers only, directory names kept, file names kept.
const INVALID: u8 = 1;
const HEADERS_ONLY: u8 = 8;
const DIRECTORY_NAMES_KEPT: u8 = 0x10;
const FILE_NAMES_KEPT: u8 = 0x20;
/// The `NiFile` part: `m_pfnRead` (+8), `m_uiAbsoluteCurrentPos` (+4), `m_bGood` (+0x2c); the
/// `BSFile` part: the word +0x38 read as the file position (-1: `iTrueFilePos`, +0x150 holds it)
/// and `pFileName` (+0x44).
const READ: u32 = 8;
const ABSOLUTE_POSITION: u32 = 4;
const GOOD: u32 = 0x2c;
const POSITION_OVERRIDE: u32 = 0x38;
const TRUE_FILE_POS: u32 = 0x150;
const FILE_NAME: u32 = 0x44;
/// The `NiRefObject` part (+0x158): its vtable and count; `NiRefObject`'s vtable and object
/// count; the `Archive` vtables of both parts.
const REF_OBJECT: u32 = 0x158;
const REF_COUNT: u32 = 0x15c;
const REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const ARCHIVE_VTABLE: u32 = 0x010a_45ac;
const ARCHIVE_REF_OBJECT_VTABLE: u32 = 0x010a_459c;
/// The run-time id counter (`011f81d8`) and the byte that turns the invalidation on (`011acdf9`).
const NEXT_RUNTIME_ID: u32 = 0x011f_81d8;
const INVALIDATE_ON_OPEN: u32 = 0x011a_cdf9;
/// Callees by address: the header's constructor, `Open` (overridable), whether the name tables are
/// kept, the invalidation, `_stat64i32`, `InitializeCriticalSection`, `GetTickCount`; `GetSize`'s
/// slot. `BSFile`'s constructor, `SetEndianSwap` and `SetBufferSize` are the family's.
const HEADER_CONSTRUCTOR: u32 = 0x00af_d8b0;
const BSFILE_OPEN: u32 = 0x00af_f300;
const KEEPS_NAMES: u32 = 0x00af_d020;
const INVALIDATE_AT_OPEN: u32 = 0x00af_ad00;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const GET_TICK_COUNT: u32 = 0x00fd_f060;
const GET_SIZE_SLOT: u32 = 0x28;
/// The buffer size set at the end.
const OPEN_BUFFER_SIZE: u32 = 0x4000;
/// `_stat64i32`'s buffer and its `st_mtime` (8 bytes).
const STAT_SIZE: u32 = 0x30;
const STAT_MTIME: u32 = 0x20;
/// A directory or file entry's size, the shift to it, and its count (+8) and table (+0xc).
const ENTRY_SIZE: u32 = 0x10;
const ENTRY_SHIFT: u32 = 4;
const ENTRY_COUNT: u32 = 8;
const ENTRY_TABLE: u32 = 0xc;
/// The name loop's frame: the length byte (+0) and a scratch name (+4).
const NAME_FRAME: u32 = 0x108;
const NAME_SCRATCH: u32 = 4;

/// `count * size` with the exe's all-ones on overflow.
fn bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size)
}

/// A read through `m_pfnRead` (cdecl: file, buffer, size, &components, 1; components 1), its
/// answer added to `m_uiAbsoluteCurrentPos`.
fn read(e: &mut Engine, this: u32, buffer: u32, size: u32) {
    let done = e.with_stack(4, |e, components| {
        e.mem.set_u32(components.addr(), 1);
        let function = e.mem.u32(this.wrapping_add(READ));
        e.call(function, &args![this, buffer, size, components, 1u32])
            .u32()
    });
    let position = e
        .mem
        .u32(this.wrapping_add(ABSOLUTE_POSITION))
        .wrapping_add(done);
    e.mem
        .set_u32(this.wrapping_add(ABSOLUTE_POSITION), position);
}

/// `count` 16-byte entries with their count and table words cleared; null when none is given.
fn allocate_entries(e: &mut Engine, count: u32) -> u32 {
    let block = allocate(e, bytes(count, ENTRY_SIZE));
    if block == 0 {
        return 0;
    }
    let mut entry = block;
    let mut left = count;
    loop {
        left = left.wrapping_sub(1);
        #[allow(clippy::cast_possible_wrap)]
        if (left as i32) < 0 {
            break;
        }
        e.mem.set_u32(entry.wrapping_add(ENTRY_COUNT), 0);
        e.mem.set_u32(entry.wrapping_add(ENTRY_TABLE), 0);
        entry = entry.wrapping_add(ENTRY_SIZE);
    }
    block
}

fn set_flag(e: &mut Engine, this: u32, bit: u8) {
    let at = this.wrapping_add(ARCHIVE_FLAGS);
    let flags = e.mem.u8(at);
    e.mem.set_u8(at, flags | bit);
}

fn keeps_names(e: &mut Engine, this: u32) -> bool {
    e.call(KEEPS_NAMES, &args![this]).bool()
}

/// The `iDirectories` word and directory `index`'s entry.
fn directory_count(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(DIRECTORY_COUNT))
}

fn directory(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(DIRECTORIES))
        .wrapping_add(index << ENTRY_SHIFT)
}

/// The directory table, the name tables and every directory's file entries, read from the file.
fn read_tables(e: &mut Engine, this: u32) {
    e.call(GET_TICK_COUNT, &args![]);
    let old = e.mem.u32(this.wrapping_add(DIRECTORIES));
    free(e, old);
    let directories = allocate_entries(e, directory_count(e, this));
    e.mem.set_u32(this.wrapping_add(DIRECTORIES), directories);
    let count = directory_count(e, this);
    let directories = e.mem.u32(this.wrapping_add(DIRECTORIES));
    read(e, this, directories, count << ENTRY_SHIFT);
    let header_flags = |e: &Engine| e.mem.u32(this.wrapping_add(HEADER_FLAGS));
    if header_flags(e) & DIRECTORY_NAMES_STORED != 0 && keeps_names(e, this) {
        set_flag(e, this, DIRECTORY_NAMES_KEPT);
        let old = e.mem.u32(this.wrapping_add(DIRECTORY_STRINGS));
        free(e, old);
        let old = e.mem.u32(this.wrapping_add(DIRECTORY_STRING_OFFSETS));
        free(e, old);
        let length = e.mem.u32(this.wrapping_add(DIRECTORY_NAMES_LENGTH));
        let block = allocate(e, length);
        e.mem.set_u32(this.wrapping_add(DIRECTORY_STRINGS), block);
        let block = allocate(e, bytes(directory_count(e, this), 4));
        e.mem
            .set_u32(this.wrapping_add(DIRECTORY_STRING_OFFSETS), block);
    }
    if header_flags(e) & FILE_NAMES_STORED != 0 && keeps_names(e, this) {
        set_flag(e, this, FILE_NAMES_KEPT);
        let old = e.mem.u32(this.wrapping_add(FILE_NAME_STRINGS));
        free(e, old);
        if e.mem.u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS)) != 0 {
            let mut index = 0u32;
            while index < directory_count(e, this) {
                let offsets = e.mem.u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS));
                let row = e.mem.u32(offsets.wrapping_add(index.wrapping_mul(4)));
                free(e, row);
                index += 1;
            }
            let offsets = e.mem.u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS));
            free(e, offsets);
        }
        let length = e.mem.u32(this.wrapping_add(FILE_NAMES_LENGTH));
        let block = allocate(e, length);
        e.mem.set_u32(this.wrapping_add(FILE_NAME_STRINGS), block);
        let block = allocate(e, bytes(directory_count(e, this), 4));
        e.mem
            .set_u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS), block);
    }
    e.with_stack(NAME_FRAME, |e, frame| {
        let length_byte = frame.addr();
        let mut name_offset = 0u32;
        let mut index = 0u32;
        while index < directory_count(e, this) {
            if header_flags(e) & DIRECTORY_NAMES_STORED != 0 {
                read(e, this, length_byte, 1);
                let length = u32::from(e.mem.u8(length_byte));
                if keeps_names(e, this) {
                    let target = e
                        .mem
                        .u32(this.wrapping_add(DIRECTORY_STRINGS))
                        .wrapping_add(name_offset);
                    read(e, this, target, length);
                    let offsets = e.mem.u32(this.wrapping_add(DIRECTORY_STRING_OFFSETS));
                    e.mem
                        .set_u32(offsets.wrapping_add(index.wrapping_mul(4)), name_offset);
                    name_offset = length.wrapping_add(name_offset);
                } else {
                    read(e, this, length_byte + NAME_SCRATCH, length);
                }
            }
            let count = e
                .mem
                .u32(directory(e, this, index).wrapping_add(ENTRY_COUNT));
            let files = allocate_entries(e, count);
            let count = e
                .mem
                .u32(directory(e, this, index).wrapping_add(ENTRY_COUNT));
            read(e, this, files, count << ENTRY_SHIFT);
            let entry = directory(e, this, index);
            e.mem.set_u32(entry.wrapping_add(ENTRY_TABLE), files);
            index += 1;
        }
    });
    let mut file_name_offset = 0u32;
    if header_flags(e) & FILE_NAMES_STORED != 0 {
        let position = e.mem.u32(this.wrapping_add(POSITION_OVERRIDE));
        let start = if position != u32::MAX {
            position
        } else {
            e.mem.u32(this.wrapping_add(TRUE_FILE_POS))
        };
        e.mem
            .set_u32(this.wrapping_add(FILE_NAME_ARRAY_OFFSET), start);
        if keeps_names(e, this) {
            let strings = e.mem.u32(this.wrapping_add(FILE_NAME_STRINGS));
            let length = e.mem.u32(this.wrapping_add(FILE_NAMES_LENGTH));
            read(e, this, strings, length);
            let mut index = 0u32;
            while index < directory_count(e, this) {
                let count = e
                    .mem
                    .u32(directory(e, this, index).wrapping_add(ENTRY_COUNT));
                let row = allocate(e, bytes(count, 4));
                let offsets = e.mem.u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS));
                e.mem
                    .set_u32(offsets.wrapping_add(index.wrapping_mul(4)), row);
                let mut file = 0u32;
                while file
                    < e.mem
                        .u32(directory(e, this, index).wrapping_add(ENTRY_COUNT))
                {
                    let offsets = e.mem.u32(this.wrapping_add(FILE_NAME_STRING_OFFSETS));
                    let row = e.mem.u32(offsets.wrapping_add(index.wrapping_mul(4)));
                    e.mem
                        .set_u32(row.wrapping_add(file.wrapping_mul(4)), file_name_offset);
                    let name = e
                        .mem
                        .u32(this.wrapping_add(FILE_NAME_STRINGS))
                        .wrapping_add(file_name_offset);
                    let length = e.call(STRLEN, &args![name]).u32();
                    file_name_offset = file_name_offset.wrapping_add(length).wrapping_add(1);
                    file += 1;
                }
                index += 1;
            }
        }
    }
    e.call(GET_TICK_COUNT, &args![]);
}

// Typed from 00af7eb0
/// `thiscall(this, name, buffer_size, headers_only, per_file)`, `RET 0x10`: the `Archive`
/// constructor. Builds the `BSArchiveHeader`, `BSFile` and `NiRefObject` parts, the
/// `ArchiveCriticalSection` and `m_iRuntimeID`, opens the file and, when `m_bGood`, reads the
/// header (`cArchiveFlags` bit 0 when it is no BSA it can read), the tables unless headers only,
/// `ArchiveFileTime` from `_stat64i32`, then the invalidation and with `per_file` `00af7c40` for
/// every file. Answers `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    buffer_size: u32,
    headers_only: u8,
    per_file: u8,
) -> Ptr {
    let this = this.addr();
    let header = this.wrapping_add(HEADER);
    e.call(HEADER_CONSTRUCTOR, &args![header]);
    e.mem.set_u32(this.wrapping_add(DIRECTORIES), 0);
    typed_call!(
        FAMILY,
        0x00b0_0260,
        super::files::construct(e, Ptr::new(this), name, 0, buffer_size, 0)
    );
    e.mem
        .set_u32(this.wrapping_add(REF_OBJECT), REF_OBJECT_VTABLE);
    e.mem.set_u32(this.wrapping_add(REF_COUNT), 0);
    sync_direct::interlocked_increment(e, REF_OBJECT_COUNT);
    e.mem.set_u32(this, ARCHIVE_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(REF_OBJECT), ARCHIVE_REF_OBJECT_VTABLE);
    e.call(
        INITIALIZE_CRITICAL_SECTION,
        &args![this.wrapping_add(ARCHIVE_LOCK)],
    );
    let id = e.mem.u32(NEXT_RUNTIME_ID);
    e.mem.set_u32(this.wrapping_add(RUNTIME_ID), id);
    let next = e.mem.u32(NEXT_RUNTIME_ID).wrapping_add(1);
    e.mem.set_u32(NEXT_RUNTIME_ID, next);
    e.mem.set_u32(this.wrapping_add(LAST_DIRECTORY), u32::MAX);
    e.mem.set_u32(this.wrapping_add(LAST_FILE), u32::MAX);
    for field in [
        DIRECTORIES,
        DIRECTORY_STRINGS,
        DIRECTORY_STRING_OFFSETS,
        FILE_NAME_STRINGS,
        FILE_NAME_STRING_OFFSETS,
    ] {
        e.mem.set_u32(this.wrapping_add(field), 0);
    }
    e.mem.set_u8(this.wrapping_add(ARCHIVE_FLAGS), 0);
    e.mem.set_u32(this.wrapping_add(FILE_NAME_ARRAY_OFFSET), 0);
    e.call(BSFILE_OPEN, &args![this, 0u32, 0u32]);
    if e.mem.u8(this.wrapping_add(GOOD)) == 0 {
        return Ptr::new(this);
    }
    if headers_only != 0 {
        set_flag(e, this, HEADERS_ONLY);
    }
    typed_call!(
        FAMILY,
        0x00af_f990,
        super::files::set_endian_swap(e, Ptr::new(this), false)
    );
    let target = if this == 0 { 0 } else { header };
    read(e, this, target, HEADER_SIZE);
    let version = |e: &Engine| e.mem.u32(this.wrapping_add(VERSION));
    if e.mem.u32(this.wrapping_add(TAG)) != BSA_TAG || version(e) > BSA_VERSION {
        set_flag(e, this, INVALID);
        return Ptr::new(this);
    }
    if version(e) < BSA_VERSION {
        let at = this.wrapping_add(HEADER_FLAGS);
        let flags = e.mem.u32(at);
        e.mem.set_u32(at, flags & !OLD_VERSION_CLEARS);
    }
    let headers_only = |e: &Engine| e.mem.u8(this.wrapping_add(ARCHIVE_FLAGS)) & HEADERS_ONLY != 0;
    if !headers_only(e) {
        read_tables(e, this);
    }
    e.with_stack(STAT_SIZE, |e, stat| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_923c,
            crate::crt::stat::stat64i32(e, Ptr::new(this.wrapping_add(FILE_NAME)), stat)
        );
        let low = e.mem.u32(stat.addr() + STAT_MTIME);
        let high = e.mem.u32(stat.addr() + STAT_MTIME + 4);
        e.mem.set_u32(this.wrapping_add(FILE_TIME), low);
        e.mem.set_u32(this.wrapping_add(FILE_TIME + 4), high);
    });
    if !headers_only(e) {
        if e.mem.u8(INVALIDATE_ON_OPEN) != 0 {
            e.call(GET_TICK_COUNT, &args![]);
            e.call(INVALIDATE_AT_OPEN, &args![this]);
            e.call(GET_TICK_COUNT, &args![]);
        }
        if per_file != 0 {
            let mut index = 0u32;
            while index < directory_count(e, this) {
                let mut file = 0u32;
                loop {
                    let entry = directory(e, this, index);
                    if file >= e.mem.u32(entry.wrapping_add(ENTRY_COUNT)) {
                        break;
                    }
                    let types = u32::from(e.mem.u16(this.wrapping_add(ARCHIVE_TYPE)));
                    let file_entry = (file << ENTRY_SHIFT)
                        .wrapping_add(e.mem.u32(entry.wrapping_add(ENTRY_TABLE)));
                    typed_call!(
                        FAMILY,
                        0x00af_7c40,
                        super::file_queries::each_archive_per_file(e, entry, file_entry, types)
                    );
                    file += 1;
                }
                index += 1;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00af_fd80,
        super::files::set_buffer_size(e, Ptr::new(this), OPEN_BUFFER_SIZE)
    );
    e.vcall(this, GET_SIZE_SLOT, &args![]);
    Ptr::new(this)
}
