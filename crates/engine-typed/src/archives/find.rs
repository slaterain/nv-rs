//! Finding a file in an archive: by its directory and file name hashes (`00af9c50`, `00afa120`,
//! `00af9bf0`, `00afa6e0`), by a file entry's address (`00af9ad0`, `00af9b60`, `00af9ba0`), and
//! the file object for a directory and file index (`00afa550`).

use super::file_list::{allocate, free};
use super::opening::{strcpy_s, strtok_s};
use super::tables::{
    self, archive_flags, directory_entry, word, DIRECTORY_COUNT, DIRECTORY_FILES,
    DIRECTORY_FILE_COUNT, DIRECTORY_SIZE_SHIFT, HAS_DIRECTORY_NAMES, HAS_FILE_NAMES, HEADER_FLAGS,
    STRLEN,
};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `cArchiveFlags` bit 0: the archive is closed to lookups.
const LOOKUPS_OFF: u8 = 0x1;
/// `iLastDirectoryIndex` (+0x194) and `iLastFileIndex` (+0x198).
const LAST_DIRECTORY: u32 = 0x194;
const LAST_FILE: u32 = 0x198;
/// The byte that turns on the hash collision checks (`011f8154`).
const COLLISION_CHECKS: u32 = 0x011f_8154;
/// `00afce90` (thiscall on an 8-byte hash, one word): -1, 0 or 1.
const COMPARE_HASHES: u32 = 0x00af_ce90;
/// `00afb2a0` (whether a file entry has data) and `00afb190` (whether it is on disk instead):
/// overridable, so called by address.
const HAS_DATA: u32 = 0x00af_b2a0;
const ON_DISK: u32 = 0x00af_b190;
/// The CRT calls of the collision checks and the warning they print.
const SPLITPATH_S: u32 = 0x00ec_7f1e;
const WARNING: u32 = 0x005b_5e40;
/// The `"."` separators and the two copies of the collision warning's format.
const TEXT_DOT_FIRST: u32 = 0x010a_4548;
const TEXT_DOT_SECOND: u32 = 0x010a_454c;
const TEXT_DIRECTORY_COLLISION: u32 = 0x010a_4518;
const TEXT_FILE_COLLISION: u32 = 0x010a_4550;
/// `_MAX_PATH`, the split path's buffer.
const PATH_SIZE: u32 = 0x104;
/// A file entry: its size word (+8; bit 30 compressed, low 30 bits the size) and its offset word
/// (+0xc; low 31 bits).
const ENTRY_SIZE: u32 = 0x8;
const ENTRY_OFFSET: u32 = 0xc;
const COMPRESSED_BIT: u32 = 0x4000_0000;
const SIZE_MASK: u32 = 0x3fff_ffff;
const OFFSET_MASK: u32 = 0x7fff_ffff;
/// `oFlags` bit 2: the archive's files compressed by default.
const COMPRESSED_BY_DEFAULT: u32 = 0x4;
/// `ArchiveFile` and `CompressedArchiveFile`: their sizes and constructors.
const ARCHIVE_FILE_SIZE: u32 = 0x160;
const COMPRESSED_ARCHIVE_FILE_SIZE: u32 = 0x178;
const ARCHIVE_FILE_CONSTRUCTOR: u32 = 0x00af_b300;
const COMPRESSED_ARCHIVE_FILE_CONSTRUCTOR: u32 = 0x00af_c430;
/// No directory.
const NONE: u32 = u32::MAX;

/// The exe's inlined 64-bit compare (high words, then low, unsigned): -1, 0 or 1.
fn compare_inline(e: &Engine, hash: u32, other: u32) -> i32 {
    let a = (e.mem.u32(hash.wrapping_add(4)), e.mem.u32(hash));
    let b = (e.mem.u32(other.wrapping_add(4)), e.mem.u32(other));
    match a.cmp(&b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// The halving search both lookups inline over `count` 16-byte entries (`entries` asked again
/// for each step): the last index tried and the last comparison.
fn halve(
    e: &mut Engine,
    count: u32,
    entries: impl Fn(&Engine) -> u32,
    mut compare: impl FnMut(&mut Engine, u32) -> i32,
) -> (u32, i32) {
    let (mut low, mut high, mut middle, mut step, mut compared) = (0u32, count, 0u32, 1u32, 0i32);
    while step != 0 {
        step = high.wrapping_sub(low) >> 1;
        middle = low.wrapping_add(step);
        let entry = (middle << DIRECTORY_SIZE_SHIFT).wrapping_add(entries(e));
        compared = compare(e, entry);
        if compared > 0 {
            low = middle;
        } else if compared < 0 {
            high = middle;
        } else {
            break;
        }
    }
    (middle, compared)
}

/// A memory-manager copy of `text` (`strlen + 1` bytes, measured again for the `strcpy_s`).
fn copy_into(e: &mut Engine, block: u32, text: u32) {
    let size = e.call(STRLEN, &args![text]).u32().wrapping_add(1);
    strcpy_s(e, block, size, text);
}

fn upper(e: &mut Engine, text: u32) {
    let size = e.call(STRLEN, &args![text]).u32().wrapping_add(1);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_bc5b,
        crate::crt::glue::strupr_s(e, text, size)
    );
}

// Typed from 00af9c50
/// `thiscall(archive, hash, index_out, name)` (`RET 0xc`): finds the directory whose 8-byte hash
/// is `*hash` (`iLastDirectoryIndex` first, else by halving, which resets `iLastFileIndex`) into
/// `*index_out`. With `name`, the byte `011f8154` and directory names in the archive, a found
/// directory whose name (`00af94c0`) differs from `name`'s directory part prints the collision
/// warning and answers false.
pub fn find_directory(e: &mut Engine, this: Ptr, hash: Ptr, index_out: Ptr, name: Ptr) -> bool {
    let this = this.addr();
    let hash = hash.addr();
    if archive_flags(e, this) & LOOKUPS_OFF != 0 {
        return false;
    }
    let last = word(e, this, LAST_DIRECTORY);
    if last < word(e, this, DIRECTORY_COUNT) {
        let entry = directory_entry(e, this, last);
        if compare_inline(e, hash, entry) == 0 {
            e.mem.set_u32(index_out.addr(), last);
            return true;
        }
    }
    e.mem.set_u32(this.wrapping_add(LAST_FILE), NONE);
    if word(e, this, DIRECTORY_COUNT) == 0 {
        return false;
    }
    let count = word(e, this, DIRECTORY_COUNT);
    let (index, compared) = halve(
        e,
        count,
        |e| word(e, this, tables::DIRECTORIES),
        |e, entry| compare_inline(e, hash, entry),
    );
    if compared != 0 {
        return false;
    }
    e.mem.set_u32(index_out.addr(), index);
    e.mem.set_u32(this.wrapping_add(LAST_DIRECTORY), index);
    if name.is_null()
        || e.global::<u8>(COLLISION_CHECKS) == 0
        || word(e, this, HEADER_FLAGS) & HAS_DIRECTORY_NAMES == 0
    {
        return true;
    }
    e.with_stack(PATH_SIZE, |e, directory| {
        let directory = directory.addr();
        e.call(
            SPLITPATH_S,
            &args![name, 0u32, 0u32, directory, PATH_SIZE, 0u32, 0u32, 0u32, 0u32],
        );
        let stored = typed_call!(
            FAMILY,
            0x00af_94c0,
            tables::directory_name(e, Ptr::new(this), index)
        );
        let size = e.call(STRLEN, &args![stored]).u32().wrapping_add(1);
        let first = allocate(e, size);
        let size = e.call(STRLEN, &args![directory]).u32().wrapping_add(1);
        let second = allocate(e, size);
        copy_into(e, first, stored);
        copy_into(e, second, directory);
        let length = e.call(STRLEN, &args![second]).u32();
        e.mem.set_u8(second.wrapping_add(length).wrapping_sub(1), 0);
        upper(e, first);
        upper(e, second);
        let mut found = true;
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_68e4,
            crate::crt::string::stricmp(e, first, second)
        ) != 0
        {
            e.call(WARNING, &args![TEXT_DIRECTORY_COLLISION, stored, directory]);
            found = false;
        }
        free(e, first);
        free(e, second);
        found
    })
}

// Typed from 00afa120
/// `thiscall(archive, directory, hash, index_out, name, any)` (`RET 0x14`): finds the file of
/// directory `directory` whose 8-byte hash is `*hash` (`iLastFileIndex` first, else by halving)
/// and that has data (`00afb2a0` with `any`) into `*index_out`; one on disk (`00afb190`) answers
/// false. With `name`, the byte `011f8154` and file names in the archive, a found file whose name
/// (`00af96d0`) differs from `name`'s file name (both cut at the first `.`) prints the collision
/// warning and answers false.
pub fn find_file(
    e: &mut Engine,
    this: Ptr,
    directory: u32,
    hash: Ptr,
    index_out: Ptr,
    name: Ptr,
    any: bool,
) -> bool {
    let this = this.addr();
    let hash = hash.addr();
    if archive_flags(e, this) & LOOKUPS_OFF != 0 {
        return false;
    }
    let record = directory_entry(e, this, directory);
    let last = word(e, this, LAST_FILE);
    if last < word(e, record, DIRECTORY_FILE_COUNT) {
        let file = (last << DIRECTORY_SIZE_SHIFT).wrapping_add(word(e, record, DIRECTORY_FILES));
        if e.call(HAS_DATA, &args![this, file, any]).bool()
            && e.call(COMPARE_HASHES, &args![hash, file]).i32() == 0
        {
            if e.call(ON_DISK, &args![this, file, name]).bool() {
                return false;
            }
            e.mem.set_u32(index_out.addr(), last);
            return true;
        }
    }
    if word(e, record, DIRECTORY_FILE_COUNT) == 0 {
        return false;
    }
    let count = word(e, record, DIRECTORY_FILE_COUNT);
    let mut file = 0u32;
    let (index, compared) = halve(
        e,
        count,
        |e| word(e, record, DIRECTORY_FILES),
        |e, entry| {
            file = entry;
            e.call(COMPARE_HASHES, &args![hash, entry]).i32()
        },
    );
    if compared != 0
        || !e.call(HAS_DATA, &args![this, file, any]).bool()
        || e.call(ON_DISK, &args![this, file, name]).bool()
    {
        return false;
    }
    e.mem.set_u32(index_out.addr(), index);
    e.mem.set_u32(this.wrapping_add(LAST_FILE), index);
    if name.is_null()
        || e.global::<u8>(COLLISION_CHECKS) == 0
        || word(e, this, HEADER_FLAGS) & HAS_FILE_NAMES == 0
    {
        return true;
    }
    e.with_stack(PATH_SIZE + 4, |e, frame| {
        let file_name = frame.addr();
        let context = file_name.wrapping_add(PATH_SIZE);
        e.call(
            SPLITPATH_S,
            &args![name, 0u32, 0u32, 0u32, 0u32, file_name, PATH_SIZE, 0u32, 0u32],
        );
        let stored = typed_call!(
            FAMILY,
            0x00af_96d0,
            tables::file_name(e, Ptr::new(this), directory, index)
        );
        let size = e.call(STRLEN, &args![stored]).u32().wrapping_add(1);
        let first = allocate(e, size);
        let size = e.call(STRLEN, &args![file_name]).u32().wrapping_add(1);
        let second = allocate(e, size);
        copy_into(e, first, stored);
        copy_into(e, second, file_name);
        strtok_s(e, first, TEXT_DOT_FIRST, context);
        strtok_s(e, second, TEXT_DOT_SECOND, context);
        upper(e, first);
        upper(e, second);
        let mut found = true;
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_68e4,
            crate::crt::string::stricmp(e, first, second)
        ) != 0
        {
            e.call(WARNING, &args![TEXT_FILE_COLLISION, stored, file_name]);
            found = false;
        }
        free(e, first);
        free(e, second);
        found
    })
}

// Typed from 00af9bf0
/// `thiscall(archive, directory_hash, file_hash, index_out, file_index_out, name)` (`RET 0x14`):
/// [`find_directory`], then [`find_file`] in it with `any` clear.
pub fn find(
    e: &mut Engine,
    this: Ptr,
    directory: Ptr,
    file: Ptr,
    index_out: Ptr,
    file_index_out: Ptr,
    name: Ptr,
) -> bool {
    if !typed_call!(
        FAMILY,
        0x00af_9c50,
        find_directory(e, this, directory, index_out, name)
    ) {
        return false;
    }
    let index = e.mem.u32(index_out.addr());
    typed_call!(
        FAMILY,
        0x00af_a120,
        find_file(e, this, index, file, file_index_out, name, false)
    )
}

// Typed from 00afa6e0
/// `thiscall(archive, directory_hash, file_hash, name)` (`RET 0xc`): the address of the file
/// entry the hashes find ([`find_directory`], then [`find_file`] with `any`), null when either
/// fails.
pub fn find_entry(e: &mut Engine, this: Ptr, directory: Ptr, file: Ptr, name: Ptr) -> u32 {
    e.with_stack(8, |e, locals| {
        let file_index = locals.addr();
        let directory_index = file_index.wrapping_add(4);
        if !typed_call!(
            FAMILY,
            0x00af_9c50,
            find_directory(e, this, directory, Ptr::new(directory_index), name)
        ) {
            return 0;
        }
        let index = e.mem.u32(directory_index);
        if !typed_call!(
            FAMILY,
            0x00af_a120,
            find_file(e, this, index, file, Ptr::new(file_index), name, true)
        ) {
            return 0;
        }
        let record = directory_entry(e, this.addr(), e.mem.u32(directory_index));
        (e.mem.u32(file_index) << DIRECTORY_SIZE_SHIFT).wrapping_add(word(
            e,
            record,
            DIRECTORY_FILES,
        ))
    })
}

// Typed from 00af9ad0
/// `thiscall(archive, entry)` (`RET 4`): the directory whose file entries hold the address
/// `entry`; -1 when none does.
pub fn directory_of(e: &mut Engine, this: Ptr, entry: u32) -> u32 {
    let this = this.addr();
    let mut index = 0u32;
    while index < word(e, this, DIRECTORY_COUNT) {
        let record = directory_entry(e, this, index);
        let first = word(e, record, DIRECTORY_FILES);
        let size = word(e, record, DIRECTORY_FILE_COUNT) << DIRECTORY_SIZE_SHIFT;
        if entry >= first && entry < first.wrapping_add(size) {
            return index;
        }
        index += 1;
    }
    NONE
}

// Typed from 00af9b60
/// `thiscall(archive, directory, entry)` (`RET 8`): `entry`'s index among the directory's files.
pub fn file_of(e: &mut Engine, this: Ptr, directory: u32, entry: u32) -> u32 {
    let record = directory_entry(e, this.addr(), directory);
    entry.wrapping_sub(word(e, record, DIRECTORY_FILES)) >> DIRECTORY_SIZE_SHIFT
}

// Typed from 00af9ba0
/// `thiscall(archive, entry)` (`RET 4`): the name of the file of `entry`, null when no directory
/// holds it.
pub fn name_of(e: &mut Engine, this: Ptr, entry: u32) -> u32 {
    let directory = typed_call!(FAMILY, 0x00af_9ad0, directory_of(e, this, entry));
    if directory == NONE {
        return 0;
    }
    let file = typed_call!(FAMILY, 0x00af_9b60, file_of(e, this, directory, entry));
    typed_call!(
        FAMILY,
        0x00af_96d0,
        tables::file_name(e, this, directory, file)
    )
}

// Typed from 00afa550
/// `thiscall(archive, directory, file, passed, path)` (`RET 0x10`): the file object of file
/// `file` of directory `directory`, an `ArchiveFile` or, when the entry's compressed bit differs
/// from `oFlags`', a `CompressedArchiveFile`; null for a null entry, one without data
/// (`00afb2a0`) or a failed allocation.
pub fn open_file(
    e: &mut Engine,
    this: Ptr,
    directory: u32,
    file: u32,
    passed: u32,
    path: u32,
) -> u32 {
    let this = this.addr();
    let record = directory_entry(e, this, directory);
    let entry = (file << DIRECTORY_SIZE_SHIFT).wrapping_add(word(e, record, DIRECTORY_FILES));
    if entry == 0 || !e.call(HAS_DATA, &args![this, entry, false]).bool() {
        return 0;
    }
    let offset = word(e, entry, ENTRY_OFFSET) & OFFSET_MASK;
    let archive_bit = word(e, this, HEADER_FLAGS) & COMPRESSED_BY_DEFAULT != 0;
    let entry_bit = word(e, entry, ENTRY_SIZE) & COMPRESSED_BIT != 0;
    let (size, constructor) = if archive_bit == entry_bit {
        (ARCHIVE_FILE_SIZE, ARCHIVE_FILE_CONSTRUCTOR)
    } else {
        (
            COMPRESSED_ARCHIVE_FILE_SIZE,
            COMPRESSED_ARCHIVE_FILE_CONSTRUCTOR,
        )
    };
    let block = allocate(e, size);
    if block == 0 {
        return 0;
    }
    let size = word(e, entry, ENTRY_SIZE) & SIZE_MASK;
    e.call(constructor, &args![block, path, this, offset, size, passed])
        .u32()
}
