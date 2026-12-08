//! The file finder (`FileFinder`, `011f81dc`) and the file-name hash: `GetFile` (`00afdf00`,
//! `00afdf20`), the lookup of a path in the archives, the loose files and the search paths
//! (`00afe0d0`, `00afe1f0`, `00afe220`), the file lists (`00afe400`, `00afe420`, `00afe5b0`), the
//! 8-byte hash of a name and its extension (`00afd4e0`) with its two path splitters (`00afd270`,
//! `00afd390`), its three-bit extension index (`00afcfe0`) and print (`00afd860`), a reference
//! holder's constructor (`00afd230`) and the debug text's word array constructor (`00afcde0`).

use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `ArchiveManager`'s test of whether a path is in an archive (`00af6320`, cdecl: path, types).
const ARCHIVE_CONTAINS: u32 = 0x00af_6320;
/// The finder's two tests (thiscall: flags, types): the loose files, the search paths.
const LOOKS_IN_LOOSE_FILES: u32 = 0x00b0_1bc0;
const LOOKS_IN_SEARCH_PATHS: u32 = 0x00b0_1be0;
/// The CRT's `strstr` and `strrchr` (cdecl).
const STRSTR: u32 = 0x00ec_7750;
const STRRCHR: u32 = 0x00ec_6e30;
/// `NiFilename::Splitpath` (`_splitpath_s` order: path, drive, size, directory, size, name, size,
/// extension, size).
const SPLITPATH: u32 = 0x00ec_7f1e;
/// The search paths are used only while the first byte is set and the second clear.
const SEARCH_PATHS_ENABLED: u32 = 0x011a_cdf8;
const SEARCH_PATHS_DISABLED: u32 = 0x011a_cdf9;
/// `MAX_PATH`, the size of every path buffer here.
const PATH_SIZE: u32 = 0x104;
/// The `FileFinder`'s search-path array: `pBuffer` (+4), `iSize` (+8).
const SEARCH_PATHS: u32 = 4;
const SEARCH_PATH_COUNT: u32 = 8;
/// The type mask that means any archive.
const ANY_TYPE: u32 = 0xffff;
/// A drive path (`?:`) sets these flags: bit 0 skips the archives.
const DRIVE_FLAGS: u32 = 5;
/// A path starting `.\` sets this flag.
const DOT_FLAG: u32 = 4;
/// What `00afe220` answers.
const NOT_FOUND: u32 = 0;
const IN_ARCHIVE: u32 = 2;

/// The finder singleton.
const FILE_FINDER: u32 = 0x011f_81dc;
/// The memory manager and its allocate and free (thiscall).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const BSFILE_SIZE: u32 = 0x158;
/// `BSFile::Open`, vtable +0x20.
const OPEN_SLOT: u32 = 0x20;
/// The mode that makes a `BSFile` for the path without a lookup.
const MODE_DIRECT: u32 = 1;
/// `ArchiveManager::GetFile` (cdecl: path, passed, types).
const ARCHIVE_GET_FILE: u32 = 0x00af_5fa0;
/// The frame of `00afdf20` below its saved words: the found path lies at its start (0x32c below
/// EBP, 0x310 bytes up to the cookie and the exception frame).
const GET_FILE_FRAME: u32 = 0x310;

/// `"*"` and `"?"` in `.rdata`.
const PATTERN_STAR: u32 = 0x010a_46bc;
const PATTERN_QUESTION: u32 = 0x010a_46c0;
/// `00b01930` (cdecl: pattern, second, list): the loose files into a list.
const ADD_LOOSE_FILES: u32 = 0x00b0_1930;
/// `ArchiveManager::AddToFileList` (cdecl: list, pattern, second, types).
const ARCHIVE_ADD_TO_FILE_LIST: u32 = 0x00af_6ba0;
/// The 8-byte list's destructor (thiscall).
const LIST_DESTRUCTOR: u32 = 0x0047_0470;
const LIST_SIZE: u32 = 8;
/// `00b01af0` (cdecl: path): whether the loose file exists.
const LOOSE_FILE_EXISTS: u32 = 0x00b0_1af0;
/// The list's add (thiscall: the address of a name pointer).
const LIST_ADD_NAME: u32 = 0x005a_e3d0;
const BACKSLASH: u32 = b'\\' as u32;

/// The array's allocate, vtable +4 (thiscall: count).
const ARRAY_ALLOCATE_SLOT: u32 = 4;
/// The held object's reference count (+0x158 is its `NiRefObject`, the count 4 past it).
const HELD_REF_OBJECT: u32 = 0x158;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// The six 10-byte extension entries (`""`, `.nif`, `.kf`, `.dds`, `.wav`, `.adp`).
const EXTENSION_TABLE: u32 = 0x011a_cfbc;
const EXTENSION_ENTRY: u32 = 10;
const EXTENSIONS: u32 = 6;
/// `00afd4e0`'s frame (0x40) and its extension buffer, 0x34 below EBP.
const HASH_FRAME: u32 = 0x40;
const HASH_EXTENSION_BUFFER: u32 = HASH_FRAME - 0x34;
/// The print into a buffer (cdecl: buffer, size, format, values), its size and
/// `"%c%02X%c%c%08X"`.
const PRINT_TO_BUFFER: u32 = 0x0040_6d00;
const HASH_TEXT_SIZE: u32 = 0x20;
const HASH_TEXT_FORMAT: u32 = 0x010a_46ac;
/// `00afd390`'s mode that hashes the whole path, and the one that hashes the name.
const HASH_WHOLE_PATH: u32 = 2;
const HASH_NAME: u32 = 0;
/// The 0x240-byte frames of the two path hashes; offsets from its bottom (EBP - 0x240).
const SPLIT_FRAME: u32 = 0x240;

fn search_paths_on(e: &Engine) -> bool {
    e.global::<u8>(SEARCH_PATHS_ENABLED) != 0 && e.global::<u8>(SEARCH_PATHS_DISABLED) == 0
}

/// A new 8-byte list with both words cleared, or null when the allocation fails.
fn new_list(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, LIST_SIZE]).u32();
    if block != 0 {
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block.wrapping_add(4), 0);
    }
    block
}

/// The list answered: null, destroyed and freed, when both its words are still 0.
fn kept_list(e: &mut Engine, list: u32) -> u32 {
    if e.mem.u32(list.wrapping_add(4)) != 0 || e.mem.u32(list) != 0 {
        return list;
    }
    if list != 0 {
        e.call(LIST_DESTRUCTOR, &args![list]);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, list]);
    }
    0
}

/// A `BSFile` for `path` from the memory manager, null when that fails.
fn new_file(e: &mut Engine, path: u32, mode: u32, passed: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, BSFILE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00b0_0260,
        super::files::construct(e, Ptr::new(block), Ptr::new(path), mode, passed, 0)
    )
    .addr()
}

// Typed from 00afdf00
/// `FileFinder::GetFile` (cdecl: path, mode, passed): [`get_file_ov2`] for any archive type.
pub fn get_file(e: &mut Engine, path: Ptr, mode: u32, passed: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_df20,
        get_file_ov2(e, path, mode, passed, ANY_TYPE)
    )
}

// Typed from 00afdf20
/// `FileFinder::GetFile_ov2` (cdecl: path, mode, passed, types): a file object for `path`, or
/// null (also with no finder). Mode 1 makes a `BSFile` with no lookup and no open through vtable
/// +0x20 (its constructor still opens a short name); other modes look the path up ([`find`]):
/// from the archive manager for an archived one, a `BSFile` opened through vtable +0x20 for a loose one (the exe calls the slot even on a null file).
pub fn get_file_ov2(e: &mut Engine, path: Ptr, mode: u32, passed: u32, types: u32) -> u32 {
    let finder = e.global::<u32>(FILE_FINDER);
    if finder == 0 {
        return 0;
    }
    if mode == MODE_DIRECT {
        return new_file(e, path.addr(), mode, passed);
    }
    e.with_stack(GET_FILE_FRAME, |e, found| {
        let finder = Ptr::new(finder);
        let how = typed_call!(FAMILY, 0x00af_e0d0, find(e, finder, path, found, 0, types));
        match how {
            NOT_FOUND => 0,
            IN_ARCHIVE => e.call(ARCHIVE_GET_FILE, &args![found, passed, types]).u32(),
            _ => {
                let file = new_file(e, found.addr(), mode, passed);
                e.vcall(file, OPEN_SLOT, &args![0u32, 0u32]);
                file
            }
        }
    })
}

// Typed from 00afe0d0
/// Thiscall on the finder (path, out, flags, types, `RET 0x10`): [`look_up`] of a copy of `path`
/// (types -1 meaning any; a drive path adds flags 5, a `.\` one adds 4 and loses those two
/// characters; a leading `\` is dropped), the found path copied to a non-null `out` (emptied when
/// not found). Answers [`look_up`]'s answer.
pub fn find(e: &mut Engine, this: Ptr, path: Ptr, out: Ptr, flags: u32, types: u32) -> u32 {
    let types = if types == u32::MAX { ANY_TYPE } else { types };
    let mut flags = flags;
    let mut path = path.addr();
    if e.mem.u8(path.wrapping_add(1)) == b':' {
        flags |= DRIVE_FLAGS;
    } else if e.mem.u8(path) == b'.' && e.mem.u8(path.wrapping_add(1)) == b'\\' {
        flags |= DOT_FLAG;
        path = path.wrapping_add(2);
    }
    e.with_stack(PATH_SIZE, |e, local| {
        let source = if e.mem.u8(path) == b'\\' {
            path.wrapping_add(1)
        } else {
            path
        };
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, local, PATH_SIZE, Ptr::new(source))
        );
        let found = typed_call!(FAMILY, 0x00af_e220, look_up(e, this, local, flags, types));
        if !out.is_null() {
            if found == NOT_FOUND {
                e.mem.set_u8(out.addr(), 0);
            } else {
                typed_call!(
                    crt::FAMILY,
                    0x00ec_65a6,
                    crt::string_b::strcpy_s(e, out, PATH_SIZE, local)
                );
            }
        }
        found
    })
}

// Typed from 00afe1f0
/// Thiscall on the finder (path, flags, `RET 8`): [`look_up`] for any archive type.
pub fn look_up_any(e: &mut Engine, this: Ptr, path: Ptr, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x00af_e220, look_up(e, this, path, flags, ANY_TYPE))
}

// Typed from 00afe220
/// Thiscall on the finder (path, flags, types, `RET 0xc`; path a `char[0x104]`): 2 when an
/// archive holds it (not asked with flags bit 0), 1 when it exists as a loose file or under a
/// search path it does not already start with (the path then replaced by the prefixed one),
/// else 0. The flags are cleared unless the search paths are on.
pub fn look_up(e: &mut Engine, this: Ptr, path: Ptr, flags: u32, types: u32) -> u32 {
    let this = this.addr();
    if flags & 1 == 0 && e.call(ARCHIVE_CONTAINS, &args![path, types]).bool() {
        return IN_ARCHIVE;
    }
    let flags = if search_paths_on(e) { flags } else { 0 };
    if e.call(LOOKS_IN_LOOSE_FILES, &args![this, flags, types])
        .bool()
        && typed_call!(crt::FAMILY, 0x00ec_bf05, crt::stdio::access(e, path, 0)) != -1
    {
        return 1;
    }
    if !e
        .call(LOOKS_IN_SEARCH_PATHS, &args![this, flags, types])
        .bool()
    {
        return NOT_FOUND;
    }
    let count = e.mem.u32(this.wrapping_add(SEARCH_PATH_COUNT));
    for index in 0..count {
        let table = e.mem.u32(this.wrapping_add(SEARCH_PATHS));
        let prefix = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if prefix == 0 {
            continue;
        }
        let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, prefix));
        if typed_call!(
            crt::FAMILY,
            0x00ec_7ec0,
            crt::string::strnicmp(e, path.addr(), prefix, length)
        ) == 0
        {
            continue;
        }
        let found = e.with_stack(PATH_SIZE, |e, candidate| {
            typed_call!(
                crt::FAMILY,
                0x00ec_65a6,
                crt::string_b::strcpy_s(e, candidate, PATH_SIZE, Ptr::new(prefix))
            );
            typed_call!(
                crt::FAMILY,
                0x00ec_6bd2,
                crt::string::strcat_s(e, candidate.addr(), PATH_SIZE, path.addr())
            );
            if typed_call!(
                crt::FAMILY,
                0x00ec_bf05,
                crt::stdio::access(e, candidate, 0)
            ) == -1
            {
                return false;
            }
            typed_call!(
                crt::FAMILY,
                0x00ec_65a6,
                crt::string_b::strcpy_s(e, path, PATH_SIZE, candidate)
            );
            true
        });
        if found {
            return 1;
        }
    }
    NOT_FOUND
}

// Typed from 00afe400
/// Cdecl (pattern, second): [`build_file_list`] for any archive type into a new list.
pub fn build_new_file_list(e: &mut Engine, pattern: Ptr, second: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_e420,
        build_file_list(e, pattern, second, ANY_TYPE, 0)
    )
}

// Typed from 00afe420
/// `FileFinder::BuildFileList` (cdecl: pattern, second, types, list): null for a null pattern or
/// second; a pattern without `*` or `?` goes to [`plain_file_list`]. Otherwise the loose files
/// (unless the search paths are on) and the archives' go into `list` (made when null).
pub fn build_file_list(e: &mut Engine, pattern: Ptr, second: u32, types: u32, list: u32) -> u32 {
    if pattern.is_null() || second == 0 {
        return 0;
    }
    if e.call(STRSTR, &args![pattern, PATTERN_STAR]).u32() == 0
        && e.call(STRSTR, &args![pattern, PATTERN_QUESTION]).u32() == 0
    {
        return typed_call!(
            FAMILY,
            0x00af_e5b0,
            plain_file_list(e, pattern.addr(), second, types, list)
        );
    }
    let list = if list == 0 { new_list(e) } else { list };
    if !search_paths_on(e) {
        e.call(ADD_LOOSE_FILES, &args![pattern, second, list]);
    }
    e.call(
        ARCHIVE_ADD_TO_FILE_LIST,
        &args![list, pattern, second, types],
    );
    kept_list(e, list)
}

// Typed from 00afe5b0
/// Cdecl (pattern, second, types, list): the list (made when null) of a pattern without
/// wildcards. When it exists (a loose file unless the search paths are on, else in an archive)
/// and both `second` and `pattern` hold a `\`, it gets a name from the memory manager: `second`
/// up to its last `\`, then what follows the pattern's last `\`.
pub fn plain_file_list(e: &mut Engine, pattern: u32, second: u32, types: u32, list: u32) -> u32 {
    let list = if list == 0 { new_list(e) } else { list };
    let found = (!search_paths_on(e) && e.call(LOOSE_FILE_EXISTS, &args![pattern]).bool())
        || e.call(ARCHIVE_CONTAINS, &args![pattern, types]).bool();
    if found {
        let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, second));
        let second_slash = e.call(STRRCHR, &args![second, BACKSLASH]).u32();
        let pattern_slash = e.call(STRRCHR, &args![pattern, BACKSLASH]).u32();
        if second_slash != 0 && pattern_slash != 0 {
            let tail = typed_call!(
                crt::FAMILY,
                0x00ec_6130,
                crt::string::strlen(e, second_slash.wrapping_add(1))
            );
            let length = length.wrapping_sub(tail);
            let name = pattern_slash.wrapping_add(1);
            let name_length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, name));
            let size = length.wrapping_add(name_length).wrapping_add(1);
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, block, second, length)
            );
            e.mem.set_u8(block.wrapping_add(length), 0);
            typed_call!(
                crt::FAMILY,
                0x00ec_6bd2,
                crt::string::strcat_s(e, block, size, name)
            );
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), block);
                e.call(LIST_ADD_NAME, &args![list, local]);
            });
        }
    }
    kept_list(e, list)
}

// Typed from 00afcde0
/// The debug text's word array constructor (thiscall: capacity, count, `RET 8`): data (+4),
/// count (+8) and capacity (+0xc) cleared; the larger of capacity and count allocated through
/// its vtable +4 when not 0; a nonzero count stored after the elements' empty constructor
/// loop, which reads the data word once an element.
pub fn array_construct(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    let this = this.addr();
    e.mem.set_u32(this.wrapping_add(4), 0);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    let capacity = capacity.max(count);
    if capacity != 0 {
        let data = e.vcall(this, ARRAY_ALLOCATE_SLOT, &args![capacity]).u32();
        e.mem.set_u32(this.wrapping_add(4), data);
        e.mem.set_u32(this.wrapping_add(0xc), capacity);
    }
    if count != 0 {
        for _ in 0..count {
            e.mem.u32(this.wrapping_add(4));
        }
        e.mem.set_u32(this.wrapping_add(8), count);
    }
}

// Typed from 00afcfe0
/// Thiscall on an 8-byte hash: its extension index, from bit 7 of bytes 3, 0 and 1 (bits 2, 1, 0).
pub fn extension_index(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    let top = |e: &Engine, at: u32| u32::from(e.mem.u8(this.wrapping_add(at)) >> 7);
    (top(e, 3) << 2) + (top(e, 0) << 1) + top(e, 1)
}

// Typed from 00afd230
/// Thiscall: a reference holder's constructor. It stores null and then tests the stored word, so
/// its `InterlockedIncrement` of the held object's count never runs; kept as the exe has it.
pub fn holder_construct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    let held = e.mem.u32(this.addr());
    if held != 0 {
        let count = held.wrapping_add(HELD_REF_OBJECT).wrapping_add(4);
        e.call(INTERLOCKED_INCREMENT, &args![count]);
    }
}

fn lower(e: &mut Engine, at: u32) -> u32 {
    let c = e.mem.u8(at);
    typed_call!(
        crt::FAMILY,
        0x00ec_67aa,
        crt::string::tolower(e, u32::from(c))
    )
}

/// `h * 0x1003f + c`, as the exe's shifts and adds.
fn fold(hash: u32, character: u32) -> u32 {
    (hash << 6)
        .wrapping_add(character)
        .wrapping_add(hash << 16)
        .wrapping_sub(hash)
}

// Typed from 00afd4e0
/// Cdecl (name, extension or null, out): the 8-byte hash of a name. Byte 3 is the lower-cased
/// first character, byte 2 the length's low byte, bytes 1 and 0 the last two characters,
/// +4 the fold of the middle ones plus the extension's; bit 7 of bytes 3, 0 and 1 get the index
/// of the extension in the table at `011acfbc` (its first word compared). The exe's branch for
/// names of five or more characters ends in `XOR EAX,EAX; JZ` and never runs, so it is absent.
pub fn hash_name(e: &mut Engine, name: Ptr, extension: Ptr, out: Ptr) {
    let out = out.addr();
    let first = lower(e, name.addr()).to_le_bytes()[0];
    e.mem.set_u8(out.wrapping_add(3), first);
    e.mem.set_u32(out.wrapping_add(4), 0);
    if e.mem.u8(out.wrapping_add(3)) == 0 {
        e.mem.set_u8(out.wrapping_add(2), 0);
        e.mem.set_u8(out.wrapping_add(1), 0);
        e.mem.set_u8(out, 0);
        return;
    }
    let mut p = name.addr().wrapping_add(1);
    if e.mem.u8(p) != 0 && e.mem.u8(p.wrapping_add(1)) != 0 {
        let mut length = 3u32;
        let mut hash = 0u32;
        while e.mem.u8(p.wrapping_add(2)) != 0 {
            hash = fold(hash, lower(e, p));
            length = length.wrapping_add(1);
            p = p.wrapping_add(1);
        }
        e.mem.set_u8(out.wrapping_add(2), length.to_le_bytes()[0]);
        e.mem.set_u32(out.wrapping_add(4), hash);
        let c = lower(e, p).to_le_bytes()[0];
        e.mem.set_u8(out.wrapping_add(1), c);
        let c = lower(e, p.wrapping_add(1)).to_le_bytes()[0];
        e.mem.set_u8(out, c);
    } else {
        if e.mem.u8(p) != 0 {
            let c = lower(e, p).to_le_bytes()[0];
            e.mem.set_u8(out, c);
            e.mem.set_u8(out.wrapping_add(2), 2);
        } else {
            e.mem.set_u8(out.wrapping_add(2), 1);
            let c = e.mem.u8(out.wrapping_add(3));
            e.mem.set_u8(out, c);
        }
        e.mem.set_u8(out.wrapping_add(1), 0);
    }
    if extension.is_null() {
        return;
    }
    e.with_stack(HASH_FRAME, |e, frame| {
        let buffer = frame.addr().wrapping_add(HASH_EXTENSION_BUFFER);
        let mut write = buffer;
        let mut p = extension.addr();
        let mut hash = 0u32;
        while e.mem.u8(p) != 0 {
            let c = lower(e, p);
            e.mem.set_u8(write, c.to_le_bytes()[0]);
            write = write.wrapping_add(1);
            hash = fold(hash, c);
            p = p.wrapping_add(1);
        }
        e.mem.set_u8(write, 0);
        let total = e.mem.u32(out.wrapping_add(4)).wrapping_add(hash);
        e.mem.set_u32(out.wrapping_add(4), total);
        let word = e.mem.u32(buffer);
        let Some(index) =
            (0..EXTENSIONS).find(|i| e.mem.u32(EXTENSION_TABLE + i * EXTENSION_ENTRY) == word)
        else {
            return;
        };
        for (at, shift) in [(3u32, 5u32), (0, 6), (1, 7)] {
            let byte = e.mem.u8(out.wrapping_add(at));
            let bit = ((index << shift) & 0x80).to_le_bytes()[0];
            e.mem.set_u8(out.wrapping_add(at), byte.wrapping_add(bit));
        }
    });
}

/// Clears the four buffers (drive, directory, name, extension) and splits `path` into them.
fn split(e: &mut Engine, path: u32, drive: u32, directory: u32, name: u32, extension: u32) {
    for at in [drive, directory, name, extension] {
        e.mem.set_u8(at, 0);
    }
    e.call(
        SPLITPATH,
        &args![path, drive, 0x10u32, directory, PATH_SIZE, name, PATH_SIZE, extension, 0x10u32],
    );
}

/// Drive and directory into `buffer` (`"."` when empty), one trailing `\` dropped; the length
/// kept in the frame's word at `length`.
fn directory_of(e: &mut Engine, buffer: u32, drive: u32, directory: u32, length: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(buffer), PATH_SIZE, Ptr::new(drive))
    );
    typed_call!(
        crt::FAMILY,
        0x00ec_6bd2,
        crt::string::strcat_s(e, buffer, PATH_SIZE, directory)
    );
    if e.mem.u8(buffer) == 0 {
        e.mem.set_u8(buffer, b'.');
        e.mem.set_u8(buffer.wrapping_add(1), 0);
    }
    let len = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, buffer));
    e.mem.set_u32(length, len);
    let last = buffer.wrapping_add(len).wrapping_sub(1);
    if e.mem.u8(last) == b'\\' {
        e.mem.set_u8(last, 0);
    }
}

// Typed from 00afd270
/// Cdecl (path, directory hash, name hash): [`hash_name`] of the split path's name and extension,
/// then of its directory (drive and directory, `"."` when empty, one trailing `\` dropped).
pub fn hash_path(e: &mut Engine, path: Ptr, directory_hash: Ptr, name_hash: Ptr) {
    e.with_stack(SPLIT_FRAME, |e, frame| {
        let base = frame.addr();
        let (name, drive, length, directory, extension) =
            (base, base + 0x10c, base + 0x11c, base + 0x120, base + 0x22c);
        split(e, path.addr(), drive, directory, name, extension);
        typed_call!(
            FAMILY,
            0x00af_d4e0,
            hash_name(e, Ptr::new(name), Ptr::new(extension), name_hash)
        );
        directory_of(e, name, drive, directory, length);
        typed_call!(
            FAMILY,
            0x00af_d4e0,
            hash_name(e, Ptr::new(name), Ptr::new(0), directory_hash)
        );
    });
}

// Typed from 00afd390
/// Thiscall on an 8-byte hash (path, mode, `RET 8`): [`hash_name`] of the whole path (mode 2),
/// of the split name and extension (mode 0) or of the split directory (any other). Answers `this`.
pub fn hash_path_by_mode(e: &mut Engine, this: Ptr, path: Ptr, mode: u32) -> Ptr {
    e.with_stack(SPLIT_FRAME, |e, frame| {
        let base = frame.addr();
        let (length, name, drive, directory, extension) =
            (base + 4, base + 8, base + 0x110, base + 0x120, base + 0x228);
        e.mem.set_u32(base, this.addr());
        let (hashed, hashed_extension) = if mode == HASH_WHOLE_PATH {
            (path.addr(), 0)
        } else {
            split(e, path.addr(), drive, directory, name, extension);
            if mode == HASH_NAME {
                (name, extension)
            } else {
                directory_of(e, name, drive, directory, length);
                (name, 0)
            }
        };
        typed_call!(
            FAMILY,
            0x00af_d4e0,
            hash_name(e, Ptr::new(hashed), Ptr::new(hashed_extension), this)
        );
    });
    this
}

// Typed from 00afd860
/// Thiscall on an 8-byte hash (out, `RET 4`): into a non-null `out`, the hash as text (bytes 3,
/// 2, 1 and 0, then the word at +4).
pub fn print_hash(e: &mut Engine, this: Ptr, out: u32) {
    if out == 0 {
        return;
    }
    let at = this.addr();
    let word = e.mem.u32(at.wrapping_add(4));
    let [b3, b2, b1, b0] = [3u32, 2, 1, 0].map(|i| u32::from(e.mem.u8(at.wrapping_add(i))));
    e.call(
        PRINT_TO_BUFFER,
        &args![out, HASH_TEXT_SIZE, HASH_TEXT_FORMAT, b3, b2, b1, b0, word],
    );
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_df00, get_file(Ptr, u32, u32) -> u32),
        entry!(0x00af_df20, get_file_ov2(Ptr, u32, u32, u32) -> u32),
        entry!(0x00af_e0d0, find(Ptr, Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00af_e1f0, look_up_any(Ptr, Ptr, u32) -> u32),
        entry!(0x00af_e220, look_up(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00af_e400, build_new_file_list(Ptr, u32) -> u32),
        entry!(0x00af_e420, build_file_list(Ptr, u32, u32, u32) -> u32),
        entry!(0x00af_e5b0, plain_file_list(u32, u32, u32, u32) -> u32),
        entry!(0x00af_cde0, array_construct(Ptr, u32, u32)),
        entry!(0x00af_cfe0, extension_index(Ptr) -> u32),
        entry!(0x00af_d230, holder_construct(Ptr)),
        entry!(0x00af_d270, hash_path(Ptr, Ptr, Ptr)),
        entry!(0x00af_d390, hash_path_by_mode(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00af_d4e0, hash_name(Ptr, Ptr, Ptr)),
        entry!(0x00af_d860, print_hash(Ptr, u32)),
    ]
}
