//! The archive manager's settings, as the game's start-up hands them over from its INI settings
//! (`00af43a0`, `00af4460`, `00af4470`, `00af4490`, `00af4540`), the release of the two strings
//! kept (`00af44f0`), and the profiling question compiled out of this build (`00af4390`).

use super::opening::{allocate, strcpy_s};
use engine_core::{args, typed_call, Engine, Ptr};

use crate::crt;

/// The memory manager (`011f6238`) and its deallocate (`00aa4060`, thiscall: block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Whether archives are opened at all (`011acdf8`, a byte), and whether the invalidation file is
/// applied (`011acdf9`, a byte).
const ARCHIVES_ON: u32 = 0x011a_cdf8;
const INVALIDATION_ON: u32 = 0x011a_cdf9;
/// Three words `00af4470` sets (`011acdfc`), the second and third at +4 and +8.
const THREE_WORDS: u32 = 0x011a_cdfc;
/// The byte that turns on the hash collision checks of the finds (`011f8154`), set by `00af4460`.
const COLLISION_CHECKS: u32 = 0x011f_8154;
/// The invalidation file's name (`011f8158`) and the master archive list (`011f815c`), each a
/// copy in a block of the memory manager's.
pub const INVALIDATION_FILE: u32 = 0x011f_8158;
pub const MASTER_LIST: u32 = 0x011f_815c;
/// The archive folder path (`011f8050`, `char[0x104]`).
const ARCHIVE_PATH: u32 = 0x011f_8050;
const ARCHIVE_PATH_SIZE: u32 = 0x104;
/// `ArchiveFile`'s buffer size cap (`011f8164`) and the size `00af4540` sets.
const BUFFER_SIZE_CAP: u32 = 0x011f_8164;
const DEFAULT_BUFFER_SIZE: u32 = 0x20000;
/// `""` in the exe's `.rdata`.
const TEXT_EMPTY: u32 = 0x010a_433a;

/// A copy of `text` in a new block, its address stored in `global` and read back from there.
fn keep_copy(e: &mut Engine, global: u32, text: u32) {
    let size = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text)).wrapping_add(1);
    let block = allocate(e, size);
    e.mem.set_u32(global, block);
    let copy = e.mem.u32(global);
    strcpy_s(e, copy, size, text);
}

// Typed from 00af4390
/// No arguments: whether archive profiling is on; always false in this build.
pub fn profiling(_e: &mut Engine) -> bool {
    false
}

// Typed from 00af43a0
/// cdecl(archives on, archive path, master list, buffer size cap): the archive settings; a null
/// list is kept as an empty string in a 0-byte block, a null path as `""`.
pub fn set_archive_settings(e: &mut Engine, on: u8, path: Ptr, list: Ptr, size: u32) {
    e.mem.set_u8(ARCHIVES_ON, on);
    if list.is_null() {
        let block = allocate(e, 0);
        e.mem.set_u32(MASTER_LIST, block);
        let copy = e.mem.u32(MASTER_LIST);
        e.mem.set_u8(copy, 0);
    } else {
        keep_copy(e, MASTER_LIST, list.addr());
    }
    let source = if path.is_null() {
        TEXT_EMPTY
    } else {
        path.addr()
    };
    strcpy_s(e, ARCHIVE_PATH, ARCHIVE_PATH_SIZE, source);
    e.mem.set_u32(BUFFER_SIZE_CAP, size);
}

// Typed from 00af4460
/// cdecl(value): turns the finds' hash collision checks on or off.
pub fn set_collision_checks(e: &mut Engine, value: u8) {
    e.mem.set_u8(COLLISION_CHECKS, value);
}

// Typed from 00af4470
/// cdecl(first, second, third): sets the three words at `011acdfc`.
pub fn set_three_words(e: &mut Engine, first: u32, second: u32, third: u32) {
    e.mem.set_u32(THREE_WORDS, first);
    e.mem.set_u32(THREE_WORDS.wrapping_add(4), second);
    e.mem.set_u32(THREE_WORDS.wrapping_add(8), third);
}

// Typed from 00af4490
/// cdecl(invalidation on, invalidation file): the invalidation settings; a null name keeps the
/// copy there was.
pub fn set_invalidation(e: &mut Engine, on: u8, file: Ptr) {
    e.mem.set_u8(INVALIDATION_ON, on);
    if !file.is_null() {
        keep_copy(e, INVALIDATION_FILE, file.addr());
    }
}

// Typed from 00af44f0
/// No arguments: gives the invalidation file's name and the master list back to the memory
/// manager, leaving both words as they are.
pub fn free_strings(e: &mut Engine) {
    for global in [INVALIDATION_FILE, MASTER_LIST] {
        if e.mem.u32(global) != 0 {
            let block = e.mem.u32(global);
            e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
        }
    }
}

// Typed from 00af4540
/// No arguments: sets `ArchiveFile`'s buffer size cap to 0x20000.
pub fn default_buffer_size(e: &mut Engine) {
    e.mem.set_u32(BUFFER_SIZE_CAP, DEFAULT_BUFFER_SIZE);
}
