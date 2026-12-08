//! The archive manager's list of opened archives: adding (`00af5480`) and taking out
//! (`00af5550`, `00af56d0`, `00af5700`) an archive, finding one by file name (`00af5320`),
//! building every archive's file name tables (`00af59f0`), the shut-down (`00af5820`) and the
//! empty `CleanupArchiveStringsAfterStartup` (`00af59e0`).

use super::lookup::{add_ref, release};
use super::opening::strcpy_s;
use super::{finder, search_paths, tables, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, sync_direct, typed_call, Engine};

/// The archive list (`011f8160`): its head node; each node is `(archive, next)`.
pub(super) const ARCHIVE_LIST: u32 = 0x011f_8160;
/// The archive list's critical section.
pub(super) const ARCHIVE_LIST_LOCK: u32 = 0x011f_8170;
/// A node's `next` word.
pub(super) const NODE_NEXT: u32 = 4;
/// The two rows of nine `NiPointer<Archive>` (`011f8190`, the second 0x24 after it) and the
/// single one at `011f8188`.
pub(super) const ARCHIVE_POINTER_ROWS: u32 = 0x011f_8190;
const ARCHIVE_POINTER_ROW_SIZE: u32 = 0x24;
const ARCHIVE_POINTERS_PER_ROW: u32 = ARCHIVE_POINTER_ROW_SIZE / 4;
const ARCHIVE_POINTER_SINGLE: u32 = 0x011f_8188;
/// The hash arrays the invalidation file fills: files (`011f8168`) and directories (`011f816c`).
/// Each holds its buffer at +4 and its count at +8.
pub(super) const FILE_HASHES: u32 = 0x011f_8168;
pub(super) const DIRECTORY_HASHES: u32 = 0x011f_816c;
const ARRAY_BUFFER: u32 = 4;
const ARRAY_COUNT: u32 = 8;
/// The hash arrays' deleting destructor slot.
pub(super) const DELETING_DESTRUCTOR: u32 = 0;
/// The memory manager and its `Deallocate` (thiscall, one word).
pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
/// `NiTPointerList<NiPointer<Archive>>`: append (`00afcc10`), remove (`00afc960`), empty
/// (`00afcaf0`) and destroy (`00afc7f0`), each thiscall on the list.
const LIST_ADD_TAIL: u32 = 0x00af_cc10;
const LIST_REMOVE: u32 = 0x00af_c960;
const LIST_REMOVE_ALL: u32 = 0x00af_caf0;
const LIST_DESTRUCTOR: u32 = 0x00af_c7f0;
/// `NiPointer<Archive>::operator=` (`00afd1b0`, thiscall on the pointer, one word).
const POINTER_ASSIGN: u32 = 0x00af_d1b0;
/// The archive's file name (`Archive` vtable +0x18).
const FILE_NAME_SLOT: u32 = 0x18;
/// The `FileFinder` pointer; its lookup is `00afe0d0`.
const FILE_FINDER: u32 = 0x011f_81dc;
/// `00afe0d0`'s last two words as `00af5700` passes them.
const LOOKUP_FLAG: u32 = 1;
const LOOKUP_ANY: u32 = u32::MAX;
/// `00af5700`'s frame: the `char[0x104]` name local, as the translation lays it out.
const NAME_FRAME: u32 = 0x10c;
const NAME_SIZE: u32 = 0x104;
/// The state word (+0x5c) of the file cache singleton (`00aff100`), which `00af59f0` raises and
/// lowers.
const STATE: u32 = 0x5c;
const STATE_IDLE: u32 = 1;
const STATE_BUILDING: u32 = 2;
const STATE_BUSY: u32 = 3;

/// The `index`th `NiPointer<Archive>` of `row` (0 or 1) at `011f8190`.
pub(super) fn archive_pointer(row: u32, index: u32) -> u32 {
    ARCHIVE_POINTER_ROWS
        .wrapping_add(row.wrapping_mul(ARCHIVE_POINTER_ROW_SIZE))
        .wrapping_add(index.wrapping_mul(4))
}

fn assign_null(e: &mut Engine, pointer: u32) {
    e.call(POINTER_ASSIGN, &args![pointer, 0u32]);
}

/// `archive` in an `NiPointer` temporary (a reference held) handed to the list's `method`.
fn with_held(e: &mut Engine, archive: u32, method: u32) {
    e.with_stack(4, |e, temporary| {
        let temporary = temporary.addr();
        e.mem.set_u32(temporary, archive);
        let held = e.mem.u32(temporary);
        if held != 0 {
            add_ref(e, held);
        }
        let head = e.mem.u32(ARCHIVE_LIST);
        e.call(method, &args![head, temporary]);
        let held = e.mem.u32(temporary);
        if held != 0 {
            release(e, held);
        }
    });
}

// Typed from 00af5320
/// `cdecl(name)`: the listed archive whose file name (vtable +0x18) equals `name` (`_stricmp`),
/// under the list's critical section; null without one.
pub fn find_by_name(e: &mut Engine, name: Ptr) -> u32 {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return 0;
    }
    sync_direct::enter_critical_section(e, ARCHIVE_LIST_LOCK);
    let mut node = e.mem.u32(ARCHIVE_LIST);
    while node != 0 {
        let archive = e.mem.u32(node);
        if archive != 0 {
            add_ref(e, archive);
            let own = e.vcall(archive, FILE_NAME_SLOT, &[]).u32();
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_68e4,
                crate::crt::string::stricmp(e, own, name.addr())
            ) == 0
            {
                sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
                release(e, archive);
                return archive;
            }
        }
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        if archive != 0 {
            release(e, archive);
        }
    }
    sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
    0
}

// Typed from 00af5480
/// `cdecl(archive)`: under the list's critical section, appends `archive` to the list when there
/// is one.
pub fn add(e: &mut Engine, archive: u32) {
    sync_direct::enter_critical_section(e, ARCHIVE_LIST_LOCK);
    if e.mem.u32(ARCHIVE_LIST) != 0 {
        with_held(e, archive, LIST_ADD_TAIL);
    }
    sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
}

// Typed from 00af5550
/// `cdecl(archive)`: under the list's critical section, removes `archive` from the list and
/// clears every `NiPointer` to it at `011f8190` (both rows) and `011f8188`; false without a list
/// or an archive.
pub fn remove(e: &mut Engine, archive: u32) -> bool {
    if e.mem.u32(ARCHIVE_LIST) == 0 || archive == 0 {
        return false;
    }
    sync_direct::enter_critical_section(e, ARCHIVE_LIST_LOCK);
    with_held(e, archive, LIST_REMOVE);
    for index in 0..ARCHIVE_POINTERS_PER_ROW {
        for row in 0..2 {
            let pointer = archive_pointer(row, index);
            if e.mem.u32(pointer) == archive {
                assign_null(e, pointer);
            }
        }
    }
    if e.mem.u32(ARCHIVE_POINTER_SINGLE) == archive {
        assign_null(e, ARCHIVE_POINTER_SINGLE);
    }
    sync_direct::leave_critical_section(e, ARCHIVE_LIST_LOCK);
    true
}

// Typed from 00af56d0
/// `cdecl(archive)`: [`remove`] when there is a list and an archive.
pub fn remove_if_listed(e: &mut Engine, archive: u32) -> bool {
    if e.mem.u32(ARCHIVE_LIST) == 0 || archive == 0 {
        return false;
    }
    typed_call!(FAMILY, 0x00af_5550, remove(e, archive));
    true
}

// Typed from 00af5700
/// `cdecl(name)`: [`remove`]s the first listed archive whose file name (vtable +0x18) equals
/// `name` as the `FileFinder` lookup rewrites it into a `char[0x104]` (`_stricmp`); false
/// without a list, a finder, a lookup answer or such an archive. No references are held.
pub fn remove_by_name(e: &mut Engine, name: u32) -> bool {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return false;
    }
    e.with_stack(NAME_FRAME, |e, local| {
        let local = local.addr();
        strcpy_s(e, local, NAME_SIZE, name);
        let finder = e.mem.u32(FILE_FINDER);
        let found = finder != 0
            && typed_call!(
                FAMILY,
                0x00af_e0d0,
                finder::find(
                    e,
                    Ptr::new(finder),
                    Ptr::new(name),
                    Ptr::new(local),
                    LOOKUP_FLAG,
                    LOOKUP_ANY
                )
            ) != 0;
        if !found {
            return false;
        }
        let mut node = e.mem.u32(ARCHIVE_LIST);
        while node != 0 {
            let archive = e.mem.u32(node);
            if archive != 0 {
                let own = e.vcall(archive, FILE_NAME_SLOT, &[]).u32();
                if typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_68e4,
                    crate::crt::string::stricmp(e, own, local)
                ) == 0
                {
                    typed_call!(FAMILY, 0x00af_5550, remove(e, archive));
                    return true;
                }
            }
            node = e.mem.u32(node.wrapping_add(NODE_NEXT));
        }
        false
    })
}

/// Frees every block of the hash array at `holder` and deletes the array.
fn free_hash_array(e: &mut Engine, holder: u32) {
    let mut index = 0u32;
    while index < e.mem.u32(e.mem.u32(holder).wrapping_add(ARRAY_COUNT)) {
        let blocks = e.mem.u32(e.mem.u32(holder).wrapping_add(ARRAY_BUFFER));
        let block = e.mem.u32(blocks.wrapping_add(index.wrapping_mul(4)));
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
        index += 1;
    }
    let array = e.mem.u32(holder);
    if array != 0 {
        e.vcall(array, DELETING_DESTRUCTOR, &args![1u32]);
    }
}

// Typed from 00af5820
/// No arguments: the archive shut-down. Empties, destroys and frees the list and clears
/// `011f8160`; frees the hash arrays `011f8168` and `011f816c` with their blocks; clears the two
/// rows of `NiPointer<Archive>` at `011f8190`.
pub fn shut_down(e: &mut Engine) {
    if e.mem.u32(ARCHIVE_LIST) != 0 {
        let list = e.mem.u32(ARCHIVE_LIST);
        e.call(LIST_REMOVE_ALL, &args![list]);
        let list = e.mem.u32(ARCHIVE_LIST);
        if list != 0 {
            e.call(LIST_DESTRUCTOR, &args![list]);
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, list]);
        }
        e.mem.set_u32(ARCHIVE_LIST, 0);
    }
    for holder in [FILE_HASHES, DIRECTORY_HASHES] {
        if e.mem.u32(holder) != 0 {
            free_hash_array(e, holder);
        }
    }
    for index in 0..ARCHIVE_POINTERS_PER_ROW {
        assign_null(e, archive_pointer(0, index));
        assign_null(e, archive_pointer(1, index));
    }
}

// Typed from 00af59e0
/// No arguments, no answer: the exe's body is only the frame's push and pop of `ebp` and `ret`.
pub fn cleanup_strings_after_startup(_e: &mut Engine) {}

// Typed from 00af59f0
/// No arguments: builds the file name tables of every listed archive (`00af8f10`), with the
/// state word (+0x5c) of `00aff100`'s object raised from 1 to 2 around the walk unless it was
/// 2 or 3 already.
pub fn build_name_tables(e: &mut Engine) {
    if e.mem.u32(ARCHIVE_LIST) == 0 {
        return;
    }
    let owner = state_owner(e);
    let busy = e.mem.u32(owner.wrapping_add(STATE)) == STATE_BUILDING
        || e.mem.u32(owner.wrapping_add(STATE)) == STATE_BUSY;
    if !busy {
        set_state_from(e, STATE_IDLE, STATE_BUILDING);
    }
    let mut node = e.mem.u32(ARCHIVE_LIST);
    while node != 0 {
        let archive = e.mem.u32(node);
        typed_call!(
            FAMILY,
            0x00af_8f10,
            tables::build_file_names(e, Ptr::new(archive))
        );
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
    }
    if !busy {
        set_state_from(e, STATE_BUILDING, STATE_IDLE);
    }
}

/// The file cache singleton (`00aff100`), the object whose state word the name tables' build
/// raises and lowers.
fn state_owner(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00af_f100, search_paths::file_cache_singleton(e))
}

/// `00aff100`'s object's state set to `to` when it is `from`.
fn set_state_from(e: &mut Engine, from: u32, to: u32) {
    let owner = state_owner(e);
    if e.mem.u32(owner.wrapping_add(STATE)) == from {
        e.mem.set_u32(owner.wrapping_add(STATE), to);
    }
}
