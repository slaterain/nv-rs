//! Archive invalidation: reading the invalidation file into the file and directory hash arrays
//! (`00af5ab0`) and invalidating one file in the listed archives
//! (`ArchiveManager::InvalidateFile`, `00af5e40`).

use super::find_file::{HASH_PATH, TRIM_FILE_NAME};
use super::lookup::{add_ref, release};
use super::registry::{
    ARCHIVE_LIST, DELETING_DESTRUCTOR, DIRECTORY_HASHES, FILE_HASHES, MEMORY_MANAGER, NODE_NEXT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `FileFinder::GetFile` (`00afdf00`, cdecl: path, mode, buffer size).
const FILE_FINDER_GET_FILE: u32 = 0x00af_df00;
const GET_FILE_MODE: u32 = 0;
const GET_FILE_BUFFER_SIZE: u32 = 0x4000;
/// The `BSFile` slots `Open` (two words) and `GetLine` (buffer, size, end character).
const OPEN_SLOT: u32 = 0x20;
const GET_LINE_SLOT: u32 = 0x34;
/// `NiFile`'s `m_uiPos` (+4) and `m_pfnRead` (+8, cdecl: file, buffer, size, count words,
/// count).
const FILE_POSITION: u32 = 4;
const FILE_READ: u32 = 8;
/// The line buffer's size and the end character `GetLine` stops at (`\r`).
const LINE_SIZE: u32 = 0x104;
const CARRIAGE_RETURN: u32 = 0xd;
/// The frame as the translation lays it out: the line (+0), the byte read after it (+0x104), the
/// read's count word (+0x108) and the array element (+0x10c).
const LINE_FRAME: u32 = 0x114;
const EXTRA_BYTE: u32 = 0x104;
const COUNT_WORD: u32 = 0x108;
const ELEMENT: u32 = 0x10c;
/// `strstr` and the `"\\"` it looks for.
const STRSTR: u32 = 0x00ec_7750;
const TEXT_BACKSLASH: u32 = 0x010a_445c;
/// The memory manager's `Allocate` (thiscall, one word).
const ALLOCATE: u32 = 0x00aa_3e40;
/// A hash array (0x10 bytes, constructor `00afcce0`), a name hash (8 bytes, constructor
/// `00afd390`: name, directory flag) and the array's append (`00a11d20`, the element's address).
const HASH_ARRAY_SIZE: u32 = 0x10;
const HASH_ARRAY_CONSTRUCTOR: u32 = 0x00af_cce0;
const HASH_SIZE: u32 = 8;
const HASH_CONSTRUCTOR: u32 = 0x00af_d390;
const ARRAY_ADD: u32 = 0x00a1_1d20;
/// `00afac20` (thiscall on an `Archive`: directory hash, file hash, path): invalidates the file.
/// Overridable.
const ARCHIVE_INVALIDATE_FILE: u32 = 0x00af_ac20;
/// The hash frame: the directory hash (+0) and the file hash (+8).
const HASH_FRAME: u32 = 0x10;
const FILE_HASH: u32 = 8;

/// A new object of `size` bytes from `constructor` (thiscall, then `words`), or null when the
/// allocation fails.
fn construct(e: &mut Engine, size: u32, constructor: u32, words: &[u32]) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    if block == 0 {
        return 0;
    }
    let mut all = vec![block];
    all.extend_from_slice(words);
    e.call(constructor, &all).u32()
}

// Typed from 00af5ab0
/// `cdecl(path)`: reads the archive invalidation file `path` line by line (`\r` ends a line, the
/// `\n` after it read through `m_pfnRead`). A line holding a `\` names a directory, hashed (a
/// leading `\` skipped) into the array at `011f816c`; any other a file, into `011f8168`. Each
/// array is made when first needed. The file comes from `FileFinder::GetFile` and is deleted
/// after; nothing happens for a null path, a missing file or a failed open.
pub fn read_file(e: &mut Engine, path: Ptr) {
    if path.is_null() {
        return;
    }
    let file = e
        .call(
            FILE_FINDER_GET_FILE,
            &args![path.addr(), GET_FILE_MODE, GET_FILE_BUFFER_SIZE],
        )
        .u32();
    if file == 0 || !e.vcall(file, OPEN_SLOT, &args![0u32, 0u32]).bool() {
        if file != 0 {
            e.vcall(file, DELETING_DESTRUCTOR, &args![1u32]);
        }
        return;
    }
    e.with_stack(LINE_FRAME, |e, frame| {
        let line = frame.addr();
        while e
            .vcall(
                file,
                GET_LINE_SLOT,
                &args![line, LINE_SIZE, CARRIAGE_RETURN],
            )
            .u32()
            != 0
        {
            e.mem.set_u32(line.wrapping_add(COUNT_WORD), 1);
            let read = e.mem.u32(file.wrapping_add(FILE_READ));
            let got = e
                .call(
                    read,
                    &args![
                        file,
                        line.wrapping_add(EXTRA_BYTE),
                        1u32,
                        line.wrapping_add(COUNT_WORD),
                        1u32
                    ],
                )
                .u32();
            let position = e
                .mem
                .u32(file.wrapping_add(FILE_POSITION))
                .wrapping_add(got);
            e.mem.set_u32(file.wrapping_add(FILE_POSITION), position);
            let directory = e.call(STRSTR, &args![line, TEXT_BACKSLASH]).u32() != 0;
            let holder = if directory {
                DIRECTORY_HASHES
            } else {
                FILE_HASHES
            };
            if e.mem.u32(holder) == 0 {
                let array = construct(e, HASH_ARRAY_SIZE, HASH_ARRAY_CONSTRUCTOR, &[]);
                e.mem.set_u32(holder, array);
            }
            let name = if directory && e.mem.u8(line) == b'\\' {
                line.wrapping_add(1)
            } else {
                line
            };
            let hash = construct(
                e,
                HASH_SIZE,
                HASH_CONSTRUCTOR,
                &[name, u32::from(directory)],
            );
            e.mem.set_u32(line.wrapping_add(ELEMENT), hash);
            let array = e.mem.u32(holder);
            e.call(ARRAY_ADD, &args![array, line.wrapping_add(ELEMENT)]);
        }
    });
    e.vcall(file, DELETING_DESTRUCTOR, &args![1u32]);
}

// Typed from 00af5e40
/// `ArchiveManager::InvalidateFile` (Xbox PDB; `cdecl(path)`): whether a listed archive, asked in
/// turn with a reference held, invalidated the trimmed and hashed `path` (`00afac20`); false
/// without a list.
pub fn invalidate_file(e: &mut Engine, path: u32) -> bool {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return false;
    }
    let path = e.call(TRIM_FILE_NAME, &args![path]).u32();
    e.with_stack(HASH_FRAME, |e, hashes| {
        let directory = hashes.addr();
        let file = directory.wrapping_add(FILE_HASH);
        e.call(HASH_PATH, &args![path, directory, file]);
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            if archive != 0 {
                add_ref(e, archive);
            }
            if archive != 0
                && e.call(
                    ARCHIVE_INVALIDATE_FILE,
                    &args![archive, directory, file, path],
                )
                .bool()
            {
                release(e, archive);
                return true;
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            if archive != 0 {
                release(e, archive);
            }
        }
        false
    })
}
