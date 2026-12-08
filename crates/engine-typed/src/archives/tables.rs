//! An archive's directory and file name tables: building the file name table (`00af8f10`), reading
//! one directory's or one file's name (`00af94c0`, `00af96d0`), freeing the tables (`00af9230`,
//! `00af92f0`, `00af9410`) and the `Archive` destructor body that frees them all (`00af8e60`).

use super::file_list::{allocate, free};
use super::opening::{strcpy_s, strlen};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BSFile` (+4): `m_uiAbsoluteCurrentPos`, the stream's position; +8: `m_pfnRead`, its read
/// function (cdecl: stream, buffer, size, component counts, component count).
const ABSOLUTE_POSITION: u32 = 0x4;
const READ_FUNCTION: u32 = 0x8;
/// The `BSFile` seek (vtable +0x14, thiscall: offset, origin).
const SEEK_SLOT: u32 = 0x14;
/// `NiFile`'s seek origins, globals the code reads: from the start, from the current position.
const SEEK_SET: u32 = 0x010a_2480;
const SEEK_CURRENT: u32 = 0x010a_2484;
/// `Archive`'s vtables: its `BSFile` part (+0) and its `NiRefObject` part (+0x158).
const ARCHIVE_VTABLE: u32 = 0x010a_45ac;
const ARCHIVE_REF_OBJECT_VTABLE: u32 = 0x010a_459c;
/// `NiRefObject`'s vtable and its live object count (`011f4400`).
const REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;

/// `Archive` (PC offsets): the `NiRefObject` part's vtable, the `BSArchiveHeader` fields
/// `oFlags`, `iDirectories`, `iFiles`, `iFileNamesLength`, then `pDirectories`,
/// `iFileNameArrayOffset`, `ArchiveCriticalSection`, `cArchiveFlags` and the four name tables.
pub(super) const REF_OBJECT: u32 = 0x158;
pub(super) const HEADER_FLAGS: u32 = 0x16c;
pub(super) const DIRECTORY_COUNT: u32 = 0x170;
const FILE_COUNT: u32 = 0x174;
const FILE_NAMES_LENGTH: u32 = 0x17c;
pub(super) const DIRECTORIES: u32 = 0x184;
const FILE_NAME_ARRAY_OFFSET: u32 = 0x190;
const CRITICAL_SECTION: u32 = 0x19c;
pub(super) const ARCHIVE_FLAGS: u32 = 0x1b4;
const DIRECTORY_STRINGS: u32 = 0x1b8;
const DIRECTORY_STRING_OFFSETS: u32 = 0x1bc;
const FILE_NAME_STRINGS: u32 = 0x1c0;
const FILE_NAME_STRING_OFFSETS: u32 = 0x1c4;

/// A directory entry: 16 bytes, its file count at +8 and its 16-byte file entries at +0xc.
pub(super) const DIRECTORY_SIZE_SHIFT: u32 = 4;
pub(super) const DIRECTORY_FILE_COUNT: u32 = 0x8;
pub(super) const DIRECTORY_FILES: u32 = 0xc;

/// `oFlags` bits: directory names in the archive, file names in it, the names' table mode.
pub(super) const HAS_DIRECTORY_NAMES: u32 = 0x1;
pub(super) const HAS_FILE_NAMES: u32 = 0x2;
const NAMES_TABLE_FLAG: u32 = 0x20;
/// `cArchiveFlags` bits: the tables are not the archive's to free, directory names kept, file
/// names kept.
const TABLES_BORROWED: u8 = 0x4;
const DIRECTORY_NAMES_KEPT: u8 = 0x10;
const FILE_NAMES_KEPT: u8 = 0x20;

/// The header's size on disk before the directory entries: `iDirectories` entries of 16 bytes
/// follow it, then each directory's name (a length byte first) and its 16-byte file entries.
const HEADER_ON_DISK: u32 = 0x24;
/// The block `00af96d0` reads a file name into.
const NAME_BLOCK_SIZE: u32 = 0x100;
/// The word `00af96d0` hands `00afb170` (the third word `00af4470` sets).
const NAME_TABLE_MODE: u32 = 0x011a_ce04;
/// `00afb170` (thiscall on an `Archive`: a flag byte, a mode word): whether to read a name byte
/// by byte.
const READ_NAMES_SINGLY: u32 = 0x00af_b170;

/// `strlen`, `DeleteCriticalSection`, `InterlockedDecrement`.
pub(super) const STRLEN: u32 = 0x00ec_6130;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

pub(super) fn word(e: &Engine, this: u32, offset: u32) -> u32 {
    e.mem.u32(this.wrapping_add(offset))
}

fn set_word(e: &mut Engine, this: u32, offset: u32, value: u32) {
    e.mem.set_u32(this.wrapping_add(offset), value);
}

pub(super) fn archive_flags(e: &Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(ARCHIVE_FLAGS))
}

fn set_archive_flags(e: &mut Engine, this: u32, flags: u8) {
    e.mem.set_u8(this.wrapping_add(ARCHIVE_FLAGS), flags);
}

/// Directory `index`'s 16-byte entry.
pub(super) fn directory_entry(e: &Engine, this: u32, index: u32) -> u32 {
    (index << DIRECTORY_SIZE_SHIFT).wrapping_add(word(e, this, DIRECTORIES))
}

/// `pFileNameStringOffsets[directory][file]`.
fn file_name_offset(e: &Engine, this: u32, directory: u32, file: u32) -> u32 {
    let row = e
        .mem
        .u32(word(e, this, FILE_NAME_STRING_OFFSETS).wrapping_add(directory.wrapping_mul(4)));
    e.mem.u32(row.wrapping_add(file.wrapping_mul(4)))
}

/// A count of 4-byte words as a size: all ones when it overflows (the exe's `MUL`, `SETO`, `NEG`,
/// `OR`).
fn words_size(count: u32) -> u32 {
    count.saturating_mul(4)
}

fn seek(e: &mut Engine, this: u32, offset: u32, origin_global: u32) {
    let origin = e.global::<u32>(origin_global);
    e.vcall(this, SEEK_SLOT, &args![offset, origin]);
}

/// `size` bytes into `buffer` through the stream's `m_pfnRead`, one component (its count a local
/// holding 1), the answer added to the stream's position.
fn read(e: &mut Engine, this: u32, buffer: u32, size: u32) {
    let read = e.with_stack(4, |e, component| {
        e.mem.set_u32(component.addr(), 1);
        let function = word(e, this, READ_FUNCTION);
        e.call(function, &args![this, buffer, size, component, 1u32])
            .u32()
    });
    let position = word(e, this, ABSOLUTE_POSITION).wrapping_add(read);
    set_word(e, this, ABSOLUTE_POSITION, position);
}

/// Frees `pFileNameStringOffsets`' per-directory arrays (`iDirectories` of them, both read again
/// for each) and the array itself.
fn free_file_name_offsets(e: &mut Engine, this: u32) {
    let mut index = 0u32;
    while index < word(e, this, DIRECTORY_COUNT) {
        let row = e
            .mem
            .u32(word(e, this, FILE_NAME_STRING_OFFSETS).wrapping_add(index.wrapping_mul(4)));
        free(e, row);
        index += 1;
    }
    let offsets = word(e, this, FILE_NAME_STRING_OFFSETS);
    free(e, offsets);
}

// Typed from 00af8e60
/// `thiscall(archive)`: the `Archive` destructor body. Installs `Archive`'s two vtables, frees
/// the name tables and the directories ([`free_directory_names`], [`free_file_names`],
/// [`free_directories`]), deletes `ArchiveCriticalSection`, installs `NiRefObject`'s vtable at
/// +0x158, lowers `NiRefObject`'s object count and ends in `BSFile::~BSFile`.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, ARCHIVE_VTABLE);
    set_word(e, this, REF_OBJECT, ARCHIVE_REF_OBJECT_VTABLE);
    typed_call!(FAMILY, 0x00af_9230, free_directory_names(e, Ptr::new(this)));
    typed_call!(
        FAMILY,
        0x00af_92f0,
        free_file_names(e, Ptr::new(this), false)
    );
    typed_call!(FAMILY, 0x00af_9410, free_directories(e, Ptr::new(this)));
    e.call(
        DELETE_CRITICAL_SECTION,
        &args![this.wrapping_add(CRITICAL_SECTION)],
    );
    set_word(e, this, REF_OBJECT, REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    typed_call!(
        FAMILY,
        0x00af_f240,
        super::files::destruct(e, Ptr::new(this))
    );
}

// Typed from 00af8f10
/// `thiscall(archive)`: builds `pFileNameStringArray` (`iFileNamesLength` bytes read from
/// `iFileNameArrayOffset` when `oFlags` says the archive has file names) and
/// `pFileNameStringOffsets` (per directory, each file's name offset), when the archive has files
/// (`iFiles`) and either table is missing; the old tables are freed first, and the file names
/// kept bit of `cArchiveFlags` is clear while they are built.
pub fn build_file_names(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if word(e, this, FILE_COUNT) == 0
        || (word(e, this, FILE_NAME_STRINGS) != 0 && word(e, this, FILE_NAME_STRING_OFFSETS) != 0)
    {
        return;
    }
    let flags = archive_flags(e, this);
    set_archive_flags(e, this, flags & !FILE_NAMES_KEPT);
    if word(e, this, FILE_NAME_STRING_OFFSETS) != 0 {
        free_file_name_offsets(e, this);
    }
    let strings = word(e, this, FILE_NAME_STRINGS);
    free(e, strings);
    let length = word(e, this, FILE_NAMES_LENGTH);
    let block = allocate(e, length);
    set_word(e, this, FILE_NAME_STRINGS, block);
    let size = words_size(word(e, this, DIRECTORY_COUNT));
    let block = allocate(e, size);
    set_word(e, this, FILE_NAME_STRING_OFFSETS, block);
    if word(e, this, HEADER_FLAGS) & HAS_FILE_NAMES != 0 {
        let start = word(e, this, FILE_NAME_ARRAY_OFFSET);
        seek(e, this, start, SEEK_SET);
        let length = word(e, this, FILE_NAMES_LENGTH);
        let strings = word(e, this, FILE_NAME_STRINGS);
        read(e, this, strings, length);
        let mut offset = 0u32;
        let mut directory = 0u32;
        while directory < word(e, this, DIRECTORY_COUNT) {
            let count_of =
                |e: &Engine| word(e, directory_entry(e, this, directory), DIRECTORY_FILE_COUNT);
            let row = allocate(e, words_size(count_of(e)));
            let row_slot =
                word(e, this, FILE_NAME_STRING_OFFSETS).wrapping_add(directory.wrapping_mul(4));
            e.mem.set_u32(row_slot, row);
            let mut file = 0u32;
            while file < count_of(e) {
                let row = e.mem.u32(
                    word(e, this, FILE_NAME_STRING_OFFSETS).wrapping_add(directory.wrapping_mul(4)),
                );
                e.mem
                    .set_u32(row.wrapping_add(file.wrapping_mul(4)), offset);
                let name = word(e, this, FILE_NAME_STRINGS).wrapping_add(offset);
                let length = strlen(e, name);
                offset = offset.wrapping_add(length).wrapping_add(1);
                file += 1;
            }
            directory += 1;
        }
    }
    let flags = archive_flags(e, this);
    set_archive_flags(e, this, flags | FILE_NAMES_KEPT);
}

// Typed from 00af9230
/// `thiscall(archive)`: unless the tables are borrowed (`cArchiveFlags`), frees
/// `pDirectoryStringArray` and `pDirectoryStringOffsets` and clears both; then clears the
/// directory names kept bit.
pub fn free_directory_names(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if archive_flags(e, this) & TABLES_BORROWED == 0 {
        for table in [DIRECTORY_STRINGS, DIRECTORY_STRING_OFFSETS] {
            let block = word(e, this, table);
            if block != 0 {
                free(e, block);
            }
        }
        set_word(e, this, DIRECTORY_STRINGS, 0);
        set_word(e, this, DIRECTORY_STRING_OFFSETS, 0);
    }
    let flags = archive_flags(e, this);
    set_archive_flags(e, this, flags & !DIRECTORY_NAMES_KEPT);
}

// Typed from 00af92f0
/// `thiscall(archive, keep_offsets)` (`RET 4`): unless the tables are borrowed, frees
/// `pFileNameStringArray` and clears it, and unless `keep_offsets` frees
/// `pFileNameStringOffsets` with its per-directory arrays and clears it; then clears the file
/// names kept bit.
pub fn free_file_names(e: &mut Engine, this: Ptr, keep_offsets: bool) {
    let this = this.addr();
    if archive_flags(e, this) & TABLES_BORROWED == 0 {
        let strings = word(e, this, FILE_NAME_STRINGS);
        if strings != 0 {
            free(e, strings);
        }
        set_word(e, this, FILE_NAME_STRINGS, 0);
        if word(e, this, FILE_NAME_STRING_OFFSETS) != 0 && !keep_offsets {
            free_file_name_offsets(e, this);
            set_word(e, this, FILE_NAME_STRING_OFFSETS, 0);
        }
    }
    let flags = archive_flags(e, this);
    set_archive_flags(e, this, flags & !FILE_NAMES_KEPT);
}

// Typed from 00af9410
/// `thiscall(archive)`: unless the tables are borrowed, frees each directory's file entries and
/// `pDirectories` (when there is one), then clears `pDirectories`.
pub fn free_directories(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if archive_flags(e, this) & TABLES_BORROWED != 0 {
        return;
    }
    if word(e, this, DIRECTORIES) != 0 {
        let mut index = 0u32;
        while index < word(e, this, DIRECTORY_COUNT) {
            let files = word(e, directory_entry(e, this, index), DIRECTORY_FILES);
            free(e, files);
            index += 1;
        }
        let directories = word(e, this, DIRECTORIES);
        free(e, directories);
    }
    set_word(e, this, DIRECTORIES, 0);
}

// Typed from 00af94c0
/// `thiscall(archive, directory)` (`RET 4`): directory `directory`'s name: from the kept tables
/// (`pDirectoryStringArray`, `pDirectoryStringOffsets`), else null without directory names in
/// the archive, else read from the file into a fresh `pDirectoryStringArray` (each name on disk a
/// length byte, then the name, then the directory's file entries).
pub fn directory_name(e: &mut Engine, this: Ptr, directory: u32) -> u32 {
    let this = this.addr();
    if archive_flags(e, this) & DIRECTORY_NAMES_KEPT != 0 {
        let offset = e
            .mem
            .u32(word(e, this, DIRECTORY_STRING_OFFSETS).wrapping_add(directory.wrapping_mul(4)));
        return word(e, this, DIRECTORY_STRINGS).wrapping_add(offset);
    }
    if word(e, this, HEADER_FLAGS) & HAS_DIRECTORY_NAMES == 0 {
        return 0;
    }
    let entries_end =
        (word(e, this, DIRECTORY_COUNT) << DIRECTORY_SIZE_SHIFT).wrapping_add(HEADER_ON_DISK);
    seek(e, this, entries_end, SEEK_SET);
    e.with_stack(4, |e, length| {
        let length = length.addr();
        let mut index = 0u32;
        while index < directory {
            read(e, this, length, 1);
            let files = word(e, directory_entry(e, this, index), DIRECTORY_FILE_COUNT);
            let skip = u32::from(e.mem.u8(length)).wrapping_add(files << DIRECTORY_SIZE_SHIFT);
            seek(e, this, skip, SEEK_CURRENT);
            index += 1;
        }
        read(e, this, length, 1);
        if word(e, this, DIRECTORY_STRINGS) != 0 {
            let old = word(e, this, DIRECTORY_STRINGS);
            free(e, old);
            set_word(e, this, DIRECTORY_STRINGS, 0);
        }
        let size = u32::from(e.mem.u8(length));
        let block = allocate(e, size);
        set_word(e, this, DIRECTORY_STRINGS, block);
        let size = u32::from(e.mem.u8(length));
        let block = word(e, this, DIRECTORY_STRINGS);
        read(e, this, block, size);
        word(e, this, DIRECTORY_STRINGS)
    })
}

// Typed from 00af96d0
/// `thiscall(archive, directory, file)` (`RET 8`): the name of file `file` of directory
/// `directory`: from the kept tables (`pFileNameStringArray`, `pFileNameStringOffsets`), else
/// null without file names in the archive, else read from the file into a fresh 0x100-byte
/// `pFileNameStringArray`: byte by byte at its offset when `00afb170` says so, otherwise found
/// by walking the whole name table (`iFileNamesLength` bytes at `iFileNameArrayOffset`, read into
/// a temporary block); walking off its end leaves an empty name.
pub fn file_name(e: &mut Engine, this: Ptr, directory: u32, file: u32) -> u32 {
    let this = this.addr();
    if archive_flags(e, this) & FILE_NAMES_KEPT != 0 {
        let offset = file_name_offset(e, this, directory, file);
        return word(e, this, FILE_NAME_STRINGS).wrapping_add(offset);
    }
    if word(e, this, HEADER_FLAGS) & HAS_FILE_NAMES == 0 {
        return 0;
    }
    if word(e, this, FILE_NAME_STRINGS) != 0 {
        let old = word(e, this, FILE_NAME_STRINGS);
        free(e, old);
        set_word(e, this, FILE_NAME_STRINGS, 0);
    }
    let block = allocate(e, NAME_BLOCK_SIZE);
    set_word(e, this, FILE_NAME_STRINGS, block);
    let mode = e.global::<u32>(NAME_TABLE_MODE);
    let names_flag = u8::from(word(e, this, HEADER_FLAGS) & NAMES_TABLE_FLAG != 0);
    if e.call(READ_NAMES_SINGLY, &args![this, names_flag, mode])
        .u8()
        != 0
    {
        read_name_singly(e, this, directory, file);
    } else {
        read_name_from_table(e, this, directory, file);
    }
    word(e, this, FILE_NAME_STRINGS)
}

/// [`file_name`]'s byte-by-byte read: from its offset in the name table, up to and including the
/// name's 0.
fn read_name_singly(e: &mut Engine, this: u32, directory: u32, file: u32) {
    let position = word(e, this, FILE_NAME_ARRAY_OFFSET)
        .wrapping_add(file_name_offset(e, this, directory, file));
    seek(e, this, position, SEEK_SET);
    let mut index = 0u32;
    loop {
        let target = word(e, this, FILE_NAME_STRINGS).wrapping_add(index);
        read(e, this, target, 1);
        let byte = e
            .mem
            .u8(word(e, this, FILE_NAME_STRINGS).wrapping_add(index));
        index = index.wrapping_add(1);
        if byte == 0 {
            break;
        }
    }
}

/// [`file_name`]'s walk over the whole name table: past every file of the directories before
/// `directory` and the first `file` of it, then `strcpy_s` of the name there.
fn read_name_from_table(e: &mut Engine, this: u32, directory: u32, file: u32) {
    let size = word(e, this, FILE_NAMES_LENGTH).wrapping_add(1);
    let table = allocate(e, size);
    let start = word(e, this, FILE_NAME_ARRAY_OFFSET);
    seek(e, this, start, SEEK_SET);
    let length = word(e, this, FILE_NAMES_LENGTH);
    read(e, this, table, length);
    let length = word(e, this, FILE_NAMES_LENGTH);
    e.mem.set_u8(table.wrapping_add(length), 0);
    let mut cursor = table;
    // Past one name: false when that walks off the table's end.
    let mut step = |e: &mut Engine| {
        let length = strlen(e, cursor);
        cursor = cursor.wrapping_add(length).wrapping_add(1);
        cursor < table.wrapping_add(word(e, this, FILE_NAMES_LENGTH))
    };
    let mut walked = true;
    let mut index = 0u32;
    'directories: while index < directory {
        let mut skipped = 0u32;
        while skipped < word(e, directory_entry(e, this, index), DIRECTORY_FILE_COUNT) {
            if !step(e) {
                walked = false;
                break 'directories;
            }
            skipped += 1;
        }
        index += 1;
    }
    let mut skipped = 0u32;
    while walked && skipped < file {
        if !step(e) {
            walked = false;
        }
        skipped += 1;
    }
    if walked {
        let names = word(e, this, FILE_NAME_STRINGS);
        strcpy_s(e, names, NAME_BLOCK_SIZE, cursor);
    } else {
        let names = word(e, this, FILE_NAME_STRINGS);
        e.mem.set_u8(names, 0);
    }
    free(e, table);
}
