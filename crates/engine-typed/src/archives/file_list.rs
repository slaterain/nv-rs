//! The archived files matching a pattern added to a list of names: `ArchiveManager::AddToFileList`
//! (`00af6ba0`), its step for one archive (`00af7060`) and the sort of the hashes of the names
//! already listed (`00af6e50`). The exe inlines the 8-byte hash order (`00afce90`) in the last
//! two, and so does this.

use super::file_queries::{
    ANY_TYPE, ARCHIVE_LIST, ARCHIVE_LOCK, BACKSLASH, DIRECTORIES, ENTRY_FILES, ENTRY_FILE_TABLE,
    ENTRY_SHIFT, HASH_COMPARE, HASH_CONSTRUCTOR, NODE_NEXT, PATH_SIZE, STRCPY_S, STRLEN, STRRCHR,
    TRIM_FILE_NAME,
};
use super::lookup::{add_ref, release, type_matches};
use super::opening::strcat_s;
use super::FAMILY;
use core::cmp::Ordering;
use engine_core::prelude::*;
use engine_core::{sync_direct, typed_call};

/// The memory manager (`011f6238`), its allocate (`00aa3e40`, thiscall: size) and deallocate
/// (`00aa4060`, thiscall: block).
pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) const ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const DEALLOCATE: u32 = 0x00aa_4060;
/// `00afd270` (cdecl: path, directory hash out, file hash out).
const HASH_PATH: u32 = 0x00af_d270;
/// The valid-file test (`00afb2a0`, thiscall: file entry, 0).
const VALID_FILE: u32 = 0x00af_b2a0;
/// The list's add of a name block (`005ae3d0`, thiscall: the block's slot).
const LIST_ADD_NAME: u32 = 0x005a_e3d0;
/// A hash: its low word (+0) and high word (+4); its size.
const HASH_HIGH: u32 = 4;
const HASH_SIZE: u32 = 8;
/// `00af6ba0`'s frame: the directory prefix (`MAX_PATH`) and then the two hashes.
const ADD_FRAME: u32 = 0x114;

pub(super) fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

pub(super) fn free(e: &mut Engine, block: u32) {
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// The order of the hashes at `a` and `b`: high words first, unsigned.
fn hash_order(e: &Engine, a: u32, b: u32) -> Ordering {
    let key = |at: u32| (e.mem.u32(at.wrapping_add(HASH_HIGH)), e.mem.u32(at));
    key(a).cmp(&key(b))
}

// Typed from 00af6e50
/// `cdecl(array, low, high)`: sorts the hash pointers `array[low..=high]` by their hashes,
/// ascending: a quicksort on signed indices, the first element the pivot, recursing on both
/// sides.
pub fn sort_hashes(e: &mut Engine, array: Ptr, low: i32, high: i32) {
    let base = array.addr();
    #[allow(clippy::cast_sign_loss)]
    let slot = |index: i32| base.wrapping_add((index as u32).wrapping_mul(4));
    let (first, last) = (low, high);
    let (mut low, mut high) = (low, high);
    let pivot = e.mem.u32(slot(low));
    while low < high {
        while hash_order(e, e.mem.u32(slot(high)), pivot) != Ordering::Less && low < high {
            high -= 1;
        }
        if low != high {
            let value = e.mem.u32(slot(high));
            e.mem.set_u32(slot(low), value);
            low += 1;
        }
        while hash_order(e, e.mem.u32(slot(low)), pivot) != Ordering::Greater && low < high {
            low += 1;
        }
        if low != high {
            let value = e.mem.u32(slot(low));
            e.mem.set_u32(slot(high), value);
            high -= 1;
        }
    }
    e.mem.set_u32(slot(low), pivot);
    let middle = low;
    if first < middle {
        typed_call!(
            FAMILY,
            0x00af_6e50,
            sort_hashes(e, array, first, middle - 1)
        );
    }
    if last > middle {
        typed_call!(FAMILY, 0x00af_6e50, sort_hashes(e, array, middle + 1, last));
    }
}

/// Whether the sorted `names` (`count` hash pointers) hold the hash at `entry`: a halving search
/// until the step is 0.
fn listed(e: &Engine, names: u32, count: u32, entry: u32) -> bool {
    let mut low = 0u32;
    let mut high = count;
    loop {
        let step = high.wrapping_sub(low) >> 1;
        let middle = low.wrapping_add(step);
        let name = e.mem.u32(names.wrapping_add(middle.wrapping_mul(4)));
        match hash_order(e, entry, name) {
            Ordering::Greater => low = middle,
            Ordering::Less => high = middle,
            Ordering::Equal => return true,
        }
        if step == 0 {
            return false;
        }
    }
}

// Typed from 00af7060
/// `cdecl(archive, count, names, directory_hash, pattern_hash, list, prefix)`: under the
/// archive's `ArchiveCriticalSection`, adds to `list` a block holding `prefix` and the name of
/// each valid file of the directory `directory_hash` names whose hash matches `pattern_hash` (the
/// files are in hash order, so a smaller one ends the walk) and is not among the `count` sorted
/// hashes `names`, made here from the list when null. Answers `names`.
#[allow(clippy::too_many_arguments)]
pub fn add_archive_files(
    e: &mut Engine,
    archive: Ptr,
    count: u32,
    names: u32,
    directory_hash: u32,
    pattern_hash: u32,
    list: u32,
    prefix: u32,
) -> u32 {
    let archive = archive.addr();
    let mut names = names;
    let lock = archive.wrapping_add(ARCHIVE_LOCK);
    sync_direct::enter_critical_section(e, lock);
    e.with_stack(8, |e, locals| {
        let directory_index = locals.addr();
        let block_slot = directory_index + 4;
        if !typed_call!(
            FAMILY,
            0x00af_9c50,
            super::find::find_directory(
                e,
                Ptr::new(archive),
                Ptr::new(directory_hash),
                Ptr::new(directory_index),
                Ptr::NULL
            )
        ) {
            return;
        }
        if names == 0 && count != 0 {
            names = allocate(e, count.saturating_mul(4));
            let mut node = list;
            for index in 0..count {
                let item = e.mem.u32(node);
                let block = allocate(e, HASH_SIZE);
                let hash = if block == 0 {
                    0
                } else {
                    e.call(HASH_CONSTRUCTOR, &args![block, item, 0u32]).u32()
                };
                e.mem
                    .set_u32(names.wrapping_add(index.wrapping_mul(4)), hash);
                node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            }
            #[allow(clippy::cast_possible_wrap)]
            let last = count.wrapping_sub(1) as i32;
            typed_call!(
                FAMILY,
                0x00af_6e50,
                sort_hashes(e, Ptr::new(names), 0, last)
            );
        }
        let index = e.mem.u32(directory_index);
        let directory =
            (index << ENTRY_SHIFT).wrapping_add(e.mem.u32(archive.wrapping_add(DIRECTORIES)));
        let mut file = 0u32;
        while file < e.mem.u32(directory.wrapping_add(ENTRY_FILES)) {
            let entry = (file << ENTRY_SHIFT)
                .wrapping_add(e.mem.u32(directory.wrapping_add(ENTRY_FILE_TABLE)));
            if e.call(VALID_FILE, &args![archive, entry, 0u32]).bool() {
                let compared = e.call(HASH_COMPARE, &args![pattern_hash, entry]).i32();
                if compared == 0 {
                    if count == 0 || !listed(e, names, count, entry) {
                        let index = e.mem.u32(directory_index);
                        let name = typed_call!(
                            FAMILY,
                            0x00af_96d0,
                            super::tables::file_name(e, Ptr::new(archive), index, file)
                        );
                        let prefix_length = e.call(STRLEN, &args![prefix]).u32();
                        let name_length = e.call(STRLEN, &args![name]).u32();
                        let size = prefix_length.wrapping_add(name_length).wrapping_add(1);
                        let block = allocate(e, size);
                        e.mem.set_u32(block_slot, block);
                        e.call(STRCPY_S, &args![block, size, prefix]);
                        strcat_s(e, block, size, name);
                        e.call(LIST_ADD_NAME, &args![list, block_slot]);
                    }
                } else if compared < 0 {
                    break;
                }
            }
            file += 1;
        }
    });
    sync_direct::leave_critical_section(e, lock);
    names
}

// Typed from 00af6ba0
/// `cdecl(list, pattern, path, types)`: `ArchiveManager::AddToFileList` (Xbox PDB). Adds to
/// `list` the archived files matching the trimmed `pattern`, each prefixed with `path` up to its
/// last `\`, from every listed archive whose type bits meet `types` (0xffff: the pattern's
/// extension's), each held by a reference while asked; then frees the hashes of the names
/// listed before. Nothing without an archive list.
pub fn add_to_file_list(e: &mut Engine, list: u32, pattern: Ptr, path: Ptr, types: u32) {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return;
    }
    let pattern = e.call(TRIM_FILE_NAME, &args![pattern]).u32();
    e.with_stack(ADD_FRAME, |e, frame| {
        let prefix = frame.addr();
        let hashes = prefix + PATH_SIZE;
        e.call(STRCPY_S, &args![prefix, PATH_SIZE, path]);
        let last = e.call(STRRCHR, &args![prefix, u32::from(BACKSLASH)]).u32();
        if last != 0 {
            e.mem.set_u8(last.wrapping_add(1), 0);
        }
        let mut types = types;
        if types == ANY_TYPE {
            types = typed_call!(
                FAMILY,
                0x00af_7d80,
                super::extension::type_of_name(e, Ptr::new(pattern))
            );
        }
        let mut names = 0u32;
        e.call(HASH_PATH, &args![pattern, hashes, hashes + HASH_SIZE]);
        let mut count = 0u32;
        let mut node = list;
        while node != 0 {
            if e.mem.u32(node) != 0 {
                count += 1;
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        }
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            if archive != 0 {
                add_ref(e, archive);
            }
            if archive != 0 && type_matches(e, archive, types) {
                names = typed_call!(
                    FAMILY,
                    0x00af_7060,
                    add_archive_files(
                        e,
                        Ptr::new(archive),
                        count,
                        names,
                        hashes,
                        hashes + HASH_SIZE,
                        list,
                        prefix
                    )
                );
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            if archive != 0 {
                release(e, archive);
            }
        }
        if names != 0 {
            for index in 0..count {
                let hash = e.mem.u32(names.wrapping_add(index.wrapping_mul(4)));
                free(e, hash);
            }
            free(e, names);
        }
    });
}
