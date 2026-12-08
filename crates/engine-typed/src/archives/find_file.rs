//! Finding a file in the listed archives: by path (`00af6160`, `00af6320`, and
//! `ArchiveManager::GetFile`, `00af5fa0`), by file entry (`00af6340`), and by hashed directory,
//! file and name in the archive of a slot (`00af6430`) or of a type (`00af6540`).

use super::lookup::{add_ref, release, type_matches};
use super::registry::{archive_pointer, ARCHIVE_LIST, ARCHIVE_LIST_LOCK, NODE_NEXT};
use super::{extension, find, finder, lookup, search_paths, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, sync_direct, typed_call, Engine};

/// `TrimFileName` (`00b014b0`, cdecl, one word): the path as the archives store it.
pub(super) fn trimmed(e: &mut Engine, path: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b0_14b0,
        search_paths::archive_trim_file_name(e, Ptr::new(path))
    )
    .addr()
}

/// `00afd270` (cdecl: path, directory hash, file hash): hashes a path's two parts.
pub(super) fn hash_path_parts(e: &mut Engine, path: u32, directory: u32, file: u32) {
    typed_call!(
        FAMILY,
        0x00af_d270,
        finder::hash_path(e, Ptr::new(path), Ptr::new(directory), Ptr::new(file))
    );
}

/// The 8-byte name hash's constructor (`00afd390`, thiscall: name, mode): `this` made the hash of
/// `path`'s name and extension (mode 0) or of its directory (1). Answers `this`.
pub(super) fn construct_hash(e: &mut Engine, this: u32, path: u32, mode: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_d390,
        finder::hash_path_by_mode(e, Ptr::new(this), Ptr::new(path), mode)
    )
    .addr()
}

/// `00afa550` (thiscall on an `Archive`: directory index, file index, passed word, path) and
/// `00afa750` (thiscall on an `Archive`: entry, passed word, path): the file object. Both
/// overridable.
const FILE_BY_INDICES: u32 = 0x00af_a550;
const FILE_BY_ENTRY: u32 = 0x00af_a750;
/// The type mask that means "the path's extension's type" here and "any archive" to `00af6910`.
const ANY_TYPE: u32 = 0xffff;
/// The lookup frame, as the translation lays it out: the directory hash (+0), the file hash
/// (+8), the found directory index (+0x10) and file index (+0x14).
const LOOKUP_FRAME: u32 = 0x18;
const FILE_HASH: u32 = 8;
const DIRECTORY_INDEX: u32 = 0x10;
const FILE_INDEX: u32 = 0x14;

/// The path's archive type when `types` asks for it.
fn resolve_types(e: &mut Engine, path: u32, types: u32) -> u32 {
    if types == ANY_TYPE {
        typed_call!(
            FAMILY,
            0x00af_7d80,
            extension::type_of_name(e, Ptr::new(path))
        )
    } else {
        types
    }
}

/// Whether `archive` (non-null, its type bits meeting `types`) has the hashed file at `base`.
fn archive_has(e: &mut Engine, archive: u32, types: u32, base: u32, path: u32) -> bool {
    type_matches(e, archive, types)
        && typed_call!(
            FAMILY,
            0x00af_9bf0,
            find::find(
                e,
                Ptr::new(archive),
                Ptr::new(base),
                Ptr::new(base.wrapping_add(FILE_HASH)),
                Ptr::new(base.wrapping_add(DIRECTORY_INDEX)),
                Ptr::new(base.wrapping_add(FILE_INDEX)),
                Ptr::new(path),
            )
        )
}

/// `00afa6e0` on `archive`: the file entry the hashes find, or null.
fn entry_by_hashes(e: &mut Engine, archive: u32, directory: u32, file: u32, name: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_a6e0,
        find::find_entry(
            e,
            Ptr::new(archive),
            Ptr::new(directory),
            Ptr::new(file),
            Ptr::new(name)
        )
    )
}

// Typed from 00af6160
/// `cdecl(path, types)`: the first listed archive whose type bits meet `types` (0xffff: the
/// path's extension's) and that has the trimmed `path`, under the list's critical section; null
/// without one or without a list.
pub fn archive_of(e: &mut Engine, path: Ptr, types: u32) -> u32 {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return 0;
    }
    let path = trimmed(e, path.addr());
    let types = resolve_types(e, path, types);
    e.with_stack(LOOKUP_FRAME, |e, locals| {
        let base = locals.addr();
        hash_path_parts(e, path, base, base.wrapping_add(FILE_HASH));
        sync_direct::enter_critical_section(e, ARCHIVE_LIST_LOCK);
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            if archive != 0 {
                add_ref(e, archive);
            }
            if archive != 0 && archive_has(e, archive, types, base, path) {
                sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
                release(e, archive);
                return archive;
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            if archive != 0 {
                release(e, archive);
            }
        }
        sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
        0
    })
}

// Typed from 00af6320
/// `cdecl(path, types)`: whether [`archive_of`] finds an archive.
pub fn has_file(e: &mut Engine, path: Ptr, types: u32) -> bool {
    typed_call!(FAMILY, 0x00af_6160, archive_of(e, path, types)) != 0
}

// Typed from 00af5fa0
/// `ArchiveManager::GetFile` (Xbox PDB; `cdecl(path, passed, types)`): the file object
/// `00afa550` makes for `path` from the first listed archive that has it, as [`archive_of`] finds
/// it but without the list's critical section; null without one.
pub fn get_file(e: &mut Engine, path: Ptr, passed: u32, types: u32) -> u32 {
    e.with_stack(LOOKUP_FRAME, |e, locals| {
        let base = locals.addr();
        e.mem.set_u32(base.wrapping_add(DIRECTORY_INDEX), 0);
        e.mem.set_u32(base.wrapping_add(FILE_INDEX), 0);
        let path = trimmed(e, path.addr());
        let types = resolve_types(e, path, types);
        hash_path_parts(e, path, base, base.wrapping_add(FILE_HASH));
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            if archive != 0 {
                add_ref(e, archive);
            }
            if archive != 0 && archive_has(e, archive, types, base, path) {
                let directory = e.mem.u32(base.wrapping_add(DIRECTORY_INDEX));
                let file = e.mem.u32(base.wrapping_add(FILE_INDEX));
                let made = e
                    .call(
                        FILE_BY_INDICES,
                        &args![archive, directory, file, passed, path],
                    )
                    .u32();
                release(e, archive);
                return made;
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            if archive != 0 {
                release(e, archive);
            }
        }
        0
    })
}

// Typed from 00af6340
/// `cdecl(unused, entry, passed, path)`: the file object `00afa750` makes for the 16-byte file
/// `entry` from the archive that holds it (`00af6910` with any type), a reference held around
/// it; null without one. The exe also tests bit 31 of the entry's offset word (+0xc) into a local
/// it never reads.
pub fn file_of_entry(e: &mut Engine, _unused: u32, entry: Ptr, passed: u32, path: u32) -> u32 {
    const ENTRY_OFFSET: u32 = 0xc;
    let _ = e.mem.u32(entry.addr().wrapping_add(ENTRY_OFFSET));
    let archive = typed_call!(FAMILY, 0x00af_6910, lookup::owner_of(e, entry, ANY_TYPE));
    if archive == 0 {
        return 0;
    }
    add_ref(e, archive);
    let made = e
        .call(FILE_BY_ENTRY, &args![archive, entry.addr(), passed, path])
        .u32();
    release(e, archive);
    made
}

// Typed from 00af6430
/// `cdecl(index, directory, file, name)`: the file entry `00afa6e0` finds in the archive of slot
/// `index`, the first row's at `011f8190` when set, else the second's; a reference held around
/// it; null without an archive.
pub fn entry_in_slot(e: &mut Engine, index: u32, directory: u32, file: u32, name: u32) -> u32 {
    let pointer = if e.mem.u32(archive_pointer(0, index)) != 0 {
        archive_pointer(0, index)
    } else {
        archive_pointer(1, index)
    };
    let archive = e.mem.u32(pointer);
    if archive == 0 {
        return 0;
    }
    add_ref(e, archive);
    let found = entry_by_hashes(e, archive, directory, file, name);
    release(e, archive);
    found
}

// Typed from 00af6540
/// `cdecl(type_index, directory, file, name)`: the first file entry `00afa6e0` finds in a
/// listed archive whose type bits hold bit `type_index` (the CPU's shift, by its low 5 bits);
/// each archive held by a reference while asked; null without one.
pub fn entry_of_type(e: &mut Engine, type_index: u8, directory: u32, file: u32, name: u32) -> u32 {
    let bit = 1u32 << (u32::from(type_index) & 0x1f);
    let mut node = e.mem.u32(ARCHIVE_LIST);
    while node != 0 {
        let archive = e.mem.u32(node);
        if archive != 0 {
            add_ref(e, archive);
            if type_matches(e, archive, bit) {
                let found = entry_by_hashes(e, archive, directory, file, name);
                if found != 0 {
                    release(e, archive);
                    return found;
                }
            }
        }
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        if archive != 0 {
            release(e, archive);
        }
    }
    0
}
