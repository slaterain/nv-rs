//! Questions asked of the listed archives about one file or directory: the first file entry
//! of a directory and name (`00af6690`), the name of a file entry (`00af67d0`), a random file
//! of a directory (`00af7400`) or its first-stored one (`00af7800`), the per-file step run on
//! every archive of some types (`00af7c40`) and whether a name hashes to a given hash
//! (`00af7e80`). The same reads, writes and calls in the same order as the exe.

use super::lookup::{add_ref, release, type_matches};
use super::opening::{strcpy_s, strlen};
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::{sync_direct, typed_call};

/// The archive list (`011f8160`): its first node; each node is `(archive, next)`.
pub(super) const ARCHIVE_LIST: u32 = 0x011f_8160;
/// The archive list's critical section (`011f8170`).
const ARCHIVE_LIST_LOCK: u32 = 0x011f_8170;
/// A list node's next pointer.
pub(super) const NODE_NEXT: u32 = 4;
/// `iArchiveType` (+0x180), the type bits a mask is tested against.
pub(super) const ARCHIVE_TYPE: u32 = 0x180;
/// `pDirectories` (+0x184): the 16-byte directory entries.
pub(super) const DIRECTORIES: u32 = 0x184;
/// `ArchiveCriticalSection` (+0x19c), the archive's own lock.
pub(super) const ARCHIVE_LOCK: u32 = 0x19c;
/// `cArchiveFlags` (+0x1b4) and its bit for file names kept in a table, which reads need no
/// lock for.
pub(super) const ARCHIVE_FLAGS: u32 = 0x1b4;
const FILE_NAMES_KEPT: u8 = 0x20;
/// A directory entry's file count (+8) and its 16-byte file entries (+0xc), and the shift from
/// an index to an entry's offset.
pub(super) const ENTRY_FILES: u32 = 8;
pub(super) const ENTRY_FILE_TABLE: u32 = 0xc;
pub(super) const ENTRY_SHIFT: u32 = 4;
/// A file entry's word +8: its size, the low 30 bits of it.
const FILE_SIZE: u32 = 8;
const FILE_SIZE_MASK: u32 = 0x3fff_ffff;
/// A file entry's word +0xc and its bit 31, which picks the second row of archive pointers.
const FILE_OFFSET: u32 = 0xc;
const SECOND_ROW: u32 = 0x8000_0000;
/// The two rows of `NiPointer<Archive>` at `011f8190`, 0x24 bytes each.
const ARCHIVE_POINTER_ROWS: u32 = 0x011f_8190;
const ARCHIVE_POINTER_ROW_SIZE: u32 = 0x24;
/// The type mask that means: take the type from the path's extension.
pub(super) const ANY_TYPE: u32 = 0xffff;
/// The size of the path buffers (`MAX_PATH`).
pub(super) const PATH_SIZE: u32 = 0x104;
/// `\`.
pub(super) const BACKSLASH: u8 = b'\\';
/// `BSRandom` (`011c4180`), its construction guard word (bit 0 at `011c4b4c`), its constructor
/// (`00aa5140`, thiscall) and `BSRandom::UnsignedInt` (`00aa5230`, thiscall: the bound).
const RANDOM_GENERATOR: u32 = 0x011c_4180;
const RANDOM_GENERATOR_GUARD: u32 = 0x011c_4b4c;
const RANDOM_CONSTRUCTED: u32 = 1;
const BS_RANDOM_CONSTRUCTOR: u32 = 0x00aa_5140;
const BS_RANDOM_UNSIGNED_INT: u32 = 0x00aa_5230;
/// `ArchiveManager::TrimFileName` (`00b014b0`, cdecl: path).
pub(super) const TRIM_FILE_NAME: u32 = 0x00b0_14b0;
/// The 8-byte name hash's constructor (`00afd390`, thiscall: name, whether it is a directory).
pub(super) const HASH_CONSTRUCTOR: u32 = 0x00af_d390;
/// The hash comparison (`00afcf00`, thiscall: the other hash): 0 when equal.
pub(super) const HASH_COMPARE: u32 = 0x00af_cf00;
/// `NiPointer<Archive>` assignment from another (`00afc770`, thiscall: the other).
const POINTER_ASSIGN: u32 = 0x00af_c770;
/// What `00af7c40` runs on each archive (`00afac20`, thiscall, three words).
const ARCHIVE_PER_FILE: u32 = 0x00af_ac20;
/// CRT: `strlen`, `strcpy_s`, `strrchr`.
pub(super) const STRLEN: u32 = 0x00ec_6130;
pub(super) const STRCPY_S: u32 = 0x00ec_65a6;
pub(super) const STRRCHR: u32 = 0x00ec_6e30;

// Typed from 00af6690
/// `cdecl(types, directory, file, name)`: the first file entry `00afa6e0` answers in a listed
/// archive whose `iArchiveType` meets `types`, each archive held by a reference while asked;
/// 0 when none has it.
pub fn first_file_entry(e: &mut Engine, types: u32, directory: u32, file: u32, name: u32) -> u32 {
    let mut node = e.mem.u32(ARCHIVE_LIST);
    while node != 0 {
        let archive = e.mem.u32(node);
        if archive != 0 {
            add_ref(e, archive);
        }
        if archive != 0 && type_matches(e, archive, types) {
            let entry = typed_call!(
                FAMILY,
                0x00af_a6e0,
                super::find::find_entry(
                    e,
                    Ptr::new(archive),
                    Ptr::new(directory),
                    Ptr::new(file),
                    Ptr::new(name)
                )
            );
            if entry != 0 {
                release(e, archive);
                return entry;
            }
        }
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        if archive != 0 {
            release(e, archive);
        }
    }
    0
}

// Typed from 00af67d0
/// `cdecl(index, entry, out)`: copies into `out` (`strcpy_s`, `MAX_PATH`) the name `00af9ba0`
/// gives for the file entry in the archive of pointer `index` of the row its `iOffset` bit 31
/// picks, under the archive's `ArchiveCriticalSection`, the archive held by a reference;
/// answers whether there was one.
pub fn entry_name(e: &mut Engine, index: u32, entry: u32, out: u32) -> bool {
    let mut found = false;
    let row = u32::from(e.mem.u32(entry.wrapping_add(FILE_OFFSET)) & SECOND_ROW != 0);
    let slot = ARCHIVE_POINTER_ROWS
        .wrapping_add(row.wrapping_mul(ARCHIVE_POINTER_ROW_SIZE))
        .wrapping_add(index.wrapping_mul(4));
    let archive = e.mem.u32(slot);
    if archive != 0 {
        add_ref(e, archive);
        let lock = archive.wrapping_add(ARCHIVE_LOCK);
        sync_direct::enter_critical_section(e, lock);
        let name = typed_call!(
            FAMILY,
            0x00af_9ba0,
            super::find::name_of(e, Ptr::new(archive), entry)
        );
        if name != 0 {
            strcpy_s(e, out, PATH_SIZE, name);
            found = true;
        }
        sync_direct::leave_critical_section(e, lock);
        release(e, archive);
    }
    found
}

/// What `00af7400` and `00af7800` share: the trimmed path's directory found by hash in the
/// first listed archive of a matching type, then `choose` picks one of its files, whose name
/// replaces what follows the path's last `\` in `out`. The stack locals are the hash (+0), the
/// directory index (+8), the found `NiPointer` (+0xc) and the one being asked (+0x10).
fn pick_file(
    e: &mut Engine,
    path: u32,
    out: u32,
    types: u32,
    choose: fn(&mut Engine, u32) -> u32,
) -> bool {
    let path = e.call(TRIM_FILE_NAME, &args![path]).u32();
    let length = strlen(e, path);
    let mut types = types;
    if types == ANY_TYPE && e.mem.u8(path.wrapping_add(length).wrapping_sub(1)) != BACKSLASH {
        types = typed_call!(
            FAMILY,
            0x00af_7d80,
            super::extension::type_of_name(e, Ptr::new(path))
        );
    }
    e.with_stack(0x14, |e, locals| {
        let hash = locals.addr();
        let index = hash + 8;
        let found = hash + 0xc;
        let current = hash + 0x10;
        e.mem.set_u32(index, 0);
        e.call(HASH_CONSTRUCTOR, &args![hash, path, 1u32]);
        let mut entry = 0u32;
        e.mem.set_u32(found, 0);
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            e.mem.set_u32(current, archive);
            if archive != 0 {
                add_ref(e, archive);
            }
            if archive != 0
                && type_matches(e, archive, types)
                && typed_call!(
                    FAMILY,
                    0x00af_9c50,
                    super::find::find_directory(
                        e,
                        Ptr::new(archive),
                        Ptr::new(hash),
                        Ptr::new(index),
                        Ptr::NULL
                    )
                )
            {
                e.call(POINTER_ASSIGN, &args![found, current]);
                let directories = e.mem.u32(e.mem.u32(found).wrapping_add(DIRECTORIES));
                entry = (e.mem.u32(index) << ENTRY_SHIFT).wrapping_add(directories);
                let held = e.mem.u32(current);
                if held != 0 {
                    release(e, held);
                }
                break;
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            let held = e.mem.u32(current);
            if held != 0 {
                release(e, held);
            }
        }
        let release_found = |e: &mut Engine| {
            let held = e.mem.u32(found);
            if held != 0 {
                release(e, held);
            }
        };
        let archive = e.mem.u32(found);
        if archive == 0 || entry == 0 || e.mem.u32(entry.wrapping_add(ENTRY_FILES)) == 0 {
            release_found(e);
            return false;
        }
        let lock = e.mem.u8(archive.wrapping_add(ARCHIVE_FLAGS)) & FILE_NAMES_KEPT == 0;
        if lock {
            sync_direct::enter_critical_section(e, archive.wrapping_add(ARCHIVE_LOCK));
        }
        let file = choose(e, entry);
        let directory = e.mem.u32(index);
        let name = typed_call!(
            FAMILY,
            0x00af_96d0,
            super::tables::file_name(e, Ptr::new(archive), directory, file)
        );
        strcpy_s(e, out, PATH_SIZE, path);
        let slash = e.call(STRRCHR, &args![out, u32::from(BACKSLASH)]).u32();
        if slash == 0 {
            release_found(e);
            return false;
        }
        let room = PATH_SIZE
            .wrapping_sub(slash.wrapping_sub(out))
            .wrapping_sub(1);
        strcpy_s(e, slash.wrapping_add(1), room, name);
        if lock {
            let archive = e.mem.u32(found);
            sync_direct::leave_critical_section(e, archive.wrapping_add(ARCHIVE_LOCK));
        }
        release_found(e);
        true
    })
}

/// `00af7400`'s pick: `BSRandom::UnsignedInt` of the directory entry's file count, the
/// generator constructed on first use.
fn random_file(e: &mut Engine, entry: u32) -> u32 {
    let count = e.mem.u32(entry.wrapping_add(ENTRY_FILES));
    let guard = e.mem.u32(RANDOM_GENERATOR_GUARD);
    if guard & RANDOM_CONSTRUCTED == 0 {
        e.mem
            .set_u32(RANDOM_GENERATOR_GUARD, guard | RANDOM_CONSTRUCTED);
        e.call(BS_RANDOM_CONSTRUCTOR, &args![RANDOM_GENERATOR]);
    }
    e.call(BS_RANDOM_UNSIGNED_INT, &args![RANDOM_GENERATOR, count])
        .u32()
}

/// `00af7800`'s pick: the first file of the directory entry with the smallest size.
fn smallest_file(e: &mut Engine, entry: u32) -> u32 {
    let mut chosen = 0u32;
    let mut smallest = u32::MAX;
    let mut i = 0u32;
    while i < e.mem.u32(entry.wrapping_add(ENTRY_FILES)) {
        let file = (i << ENTRY_SHIFT).wrapping_add(e.mem.u32(entry.wrapping_add(ENTRY_FILE_TABLE)));
        let size = e.mem.u32(file.wrapping_add(FILE_SIZE)) & FILE_SIZE_MASK;
        if size < smallest {
            smallest = size;
            chosen = i;
        }
        i += 1;
    }
    chosen
}

// Typed from 00af7400
/// `cdecl(path, out, types)`: writes into `out` the path of a random file of the archived
/// directory `path` names; answers whether it did. Without a `\` in the path it answers false
/// with the archive's `ArchiveCriticalSection` still held, as the exe does.
pub fn random_file_in_directory(e: &mut Engine, path: u32, out: u32, types: u32) -> bool {
    pick_file(e, path, out, types, random_file)
}

// Typed from 00af7800
/// `cdecl(path, out, types)`: as `00af7400`, the file picked being the first with the
/// smallest size (the low 30 bits of the file entry's word +8).
pub fn smallest_file_in_directory(e: &mut Engine, path: u32, out: u32, types: u32) -> bool {
    pick_file(e, path, out, types, smallest_file)
}

// Typed from 00af7c40
/// `cdecl(first, second, types)`: under the archive list's critical section, runs `00afac20`
/// with `first`, `second` and 0 on each listed archive whose type bits meet `types`, holding a
/// reference while it does. The walk stops at a node whose archive and next are both null; a
/// null archive in any other node still has its type bits read, as the exe does.
pub fn each_archive_per_file(e: &mut Engine, first: u32, second: u32, types: u32) {
    sync_direct::enter_critical_section(e, ARCHIVE_LIST_LOCK);
    let mut node = e.mem.u32(ARCHIVE_LIST);
    while node != 0 {
        if e.mem.u32(node.wrapping_add(NODE_NEXT)) == 0 && e.mem.u32(node) == 0 {
            break;
        }
        let archive = e.mem.u32(node);
        if archive != 0 {
            add_ref(e, archive);
        }
        if type_matches(e, archive, types) {
            e.call(ARCHIVE_PER_FILE, &args![archive, first, second, 0u32]);
        }
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        if archive != 0 {
            release(e, archive);
        }
    }
    sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
}

// Typed from 00af7e80
/// `cdecl(name, hash)`: whether the file hash of `name` compares equal with the hash at `hash`.
pub fn name_has_hash(e: &mut Engine, name: u32, hash: u32) -> bool {
    e.with_stack(8, |e, local| {
        e.call(HASH_CONSTRUCTOR, &args![local, name, 0u32]);
        e.call(HASH_COMPARE, &args![hash, local]).i32() == 0
    })
}
