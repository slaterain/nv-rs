//! The cell's records in the master files and its temp data (`00550280` to `005510b0`): the master
//! file positioned at the cell's record, `TESObjectCELL::LoadAllTempData` and the load of one file's
//! temp children group, the data handler's byte the load sets, the unload of the temp references,
//! the leveled creatures' original bases restored after a load, the search of a cell group for a
//! form id, `TESObjectCELL::FindLandDataInFile` and the cell forgotten by the unit's two cell
//! pointers.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Done in place: the file's record
//! (`00462270`, the file plus 0x240), its record's form id (`008d8ac0`, the word at +0x24c), its
//! master list (`00464df0`, the file plus 0x3ec), the cell's list of references (`009604f0`, the
//! cell plus 0xac), a reference's extra data list (`005d43c0`, the reference plus 0x44) and a
//! form's type (`00401170`, the byte at +4). Called with `typed_call!`: the leaves, the cell's lock,
//! interior test and grid (the game update family's), the form's files and the lookup by id (the
//! forms family's), the save object's flag and its setter (the draw and dispatch families'), the
//! loader's flag (the extra data family's) and the functions of the other families the unload and
//! the restore reach. Virtual calls stay virtual, but for the actor test (slot 0x100), which is the
//! family's [`super::is_actor`].
//!
//! **Which thread.** Main, and the loader threads that load a cell. Integers only.

use super::{
    base_form, is_actor, node_item, node_next, refr_members, CELL_REFERENCES, FAMILY, FORM_TYPE_23,
    GAME_LOADER_POINTER, REFERENCE_EXTRA_LIST, SAVE_GAME_POINTER,
};
use crate::{ai, dispatch, draw, extra_data, forms, game_update, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0055_0280, find_in_master_file(u32, u32) -> bool),
        entry!(0x0055_0340, load_all_temp_data(u32) -> bool),
        entry!(0x0055_04e0, file_count(u32) -> i32),
        entry!(0x0055_0500, load_temp_data_from_file(u32, u32) -> bool),
        entry!(0x0055_0890, set_loading_temp_data(u32, u8)),
        entry!(0x0055_08b0, unload_temp_data(u32)),
        entry!(0x0055_0c60, restore_leveled_bases(u32, u32)),
        entry!(0x0055_0e10, group_holds_form_id(u32, u32) -> bool),
        entry!(0x0055_0f60, find_land_data_in_file(u32) -> bool),
        entry!(0x0055_10b0, forget_cell(u32)),
    ]
}

/// `TESFile`'s fields: the record header it stands at (+0x240: the tag, the size at +4, the flags
/// or a group's label at +8, a group's type at +0xc), the record's form id (+0x24c) and its master
/// list (+0x3ec).
const FILE_RECORD: u32 = 0x240;
const FILE_FORM_ID: u32 = 0x24c;
const FILE_MASTER_LIST: u32 = 0x3ec;
const RECORD_SIZE: u32 = 4;
const RECORD_FLAGS: u32 = 8;
const GROUP_LABEL: u32 = 8;
const GROUP_TYPE: u32 = 0xc;
/// A group header's size, which a group's size counts in.
const GROUP_HEADER_SIZE: u32 = 0x18;
/// The record flag the load skips a record of a file with masters for.
const RECORD_FLAG_20: u32 = 0x20;
/// The group types: the cell's children, its persistent children, its temp children.
const GROUP_CELL_CHILDREN: u32 = 6;
const GROUP_PERSISTENT_CHILDREN: u32 = 8;
const GROUP_TEMP_CHILDREN: u32 = 9;
/// The tags (globals): `CELL` and `GRUP`.
const CELL_TAG: u32 = 0x0118_72b4;
const GROUP_TAG: u32 = 0x0118_7020;
/// The low 24 bits of a form id (the file's index is the top byte).
const FORM_ID_IN_FILE: u32 = 0x00ff_ffff;
/// A form's type byte (`00401170`), and the types: a cell and land.
const FORM_TYPE: u32 = 4;
const FORM_TYPE_CELL: u32 = 0x39;
const FORM_TYPE_LAND: u32 = 0x42;

/// `TESFile`'s calls: whether it is a master (`GetMaster`'s flag), `SetOffset(offset)`,
/// `NextForm(1)`, the skip of a group, the current form's type, `FindForm(form)` and the file a
/// thread may read (`(file)`).
const FILE_IS_MASTER: u32 = 0x0047_1c20;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const FILE_NEXT_FORM: u32 = 0x0047_2150;
const FILE_SKIP_GROUP: u32 = 0x0047_3660;
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FILE_FIND_FORM: u32 = 0x0047_34d0;
const FILE_THREAD_SAFE_FILE: u32 = 0x0047_39b0;
/// `cdecl(form id, file)`: whether the file asks for the form.
const FILE_FORM_WANTED: u32 = 0x0047_3ff0;
/// `TESWorldSpace::FindCellInFile` (Xbox PDB) `(world space, file, x, y)`: overridable.
const WORLD_SPACE_FIND_CELL_IN_FILE: u32 = 0x0058_54f0;
/// `TESObjectCELL::IsFormCellChild` (Xbox PDB) `cdecl(record)`, and the cdecl test of a form type
/// the cell holds under it.
const IS_FORM_CELL_CHILD: u32 = 0x0055_4810;
const CELL_CHILD_TYPE_TEST: u32 = 0x0055_48a0;
/// The cell's state and the slot it runs once its temp data is in (0x88).
const CELL_STATE: u32 = 0x0045_0fd0;
const CELL_SLOT_AFTER_TEMP_DATA: u32 = 0x88;
/// The cell's state from which a file that cannot be read does not fail the load.
const CELL_STATE_LOADED: i32 = 2;
/// The count of a list's non-null items (`(list)`).
const LIST_COUNT_NON_NULL: u32 = 0x005a_e380;
/// The data handler (a global), the cell whose temp data it loads (a global), its byte at +0x61a,
/// and its load of a form `(handler, file, 0, form, 0)`.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const TEMP_DATA_CELL: u32 = 0x011c_3f30;
const DATA_HANDLER_LOADING_TEMP_DATA: u32 = 0x61a;
const DATA_HANDLER_LOAD_FORM: u32 = 0x0046_7bd0;
/// The game loader's flag setter (`(loader, flag)`, the old flag back), its test of a form id and
/// `BGSSaveLoadGame::UnloadForm` (Xbox PDB) `(loader, form, 0)`, its test of a reference with a
/// flags word (`(loader, reference, flags)`, the flags built with 8).
const LOADER_SET_FLAG: u32 = 0x0046_23f0;
const LOADER_TEST_FORM: u32 = 0x0084_9cc0;
const LOADER_UNLOAD_FORM: u32 = 0x0084_9730;
const LOADER_TEST_REFERENCE: u32 = 0x0084_a700;
const CHANGE_FLAGS_8: u32 = 8;

/// The cell's two counts of references with visible distant 3D (16-bit words).
const CELL_VISIBLE_DISTANT: u32 = 0xa8;
const CELL_LOADED_VISIBLE_DISTANT: u32 = 0xaa;
/// The cell's step before the unload, its land and the land's setter, the step for a base form of
/// type 0x23 with the flag `0x40000000` (`00452440`).
const CELL_BEFORE_UNLOAD: u32 = 0x0055_76c0;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const CELL_SET_LAND: u32 = 0x0054_70a0;
const CELL_DROP_TYPE_23: u32 = 0x0055_8ba0;
const FORM_FLAG_40000000_TEST: u32 = 0x0045_2440;
/// The list's removal of an item (`(node, &item)`) and of its head.
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
/// `TESObjectREFR::GetRefPersists` (Xbox PDB).
const GET_REF_PERSISTS: u32 = 0x0056_53d0;
/// The loaded references (a global) and their removal of one.
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const LOADED_REFERENCES_REMOVE: u32 = 0x0052_70b0;
/// The actor's leave of its process.
const ACTOR_LEAVE_PROCESS: u32 = 0x0088_1d10;
/// `TESObjectREFR::MoveToEditorLocation` (Xbox PDB) `(reference, cell)`.
const MOVE_TO_EDITOR_LOCATION: u32 = 0x0056_1ef0;
/// The player (a global) and the garbage collector's add (`cdecl(reference)`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const GARBAGE_COLLECTOR_ADD: u32 = 0x0086_7f90;
/// The array's element into a `NiPointer` `(array, pointer, index)` and the pointer's object.
const NAV_MESH_ARRAY_GET: u32 = 0x0046_4f60;
const NAV_POINTER_GET: u32 = 0x0045_8b50;
/// The profile scope around the nav meshes' walk: its kind, mode, source file and line.
const SCOPE_KIND: u32 = 0x2e;
const SCOPE_MODE: u8 = 1;
const SCOPE_SOURCE_FILE: u32 = 0x0102_ed68;
const SCOPE_LINE: u32 = 0x2769;
/// The size of a stack word the exe hands a callee.
const WORD: u32 = 4;
/// "Any file" for `TESForm::GetFile`.
const ANY_FILE: i32 = -1;

/// The game's time object and its time now (`(object)`), and the actor's check of it
/// (`(actor, time)`).
const GAME_TIME_OBJECT: u32 = 0x011d_e7b8;
const GAME_TIME_NOW: u32 = 0x0086_7e30;
const ACTOR_TIME_CHECK: u32 = 0x0088_1c90;
/// The base form's slot 0xf8 (whether it is an actor base) and slot 0x10 (`(1)`), the reference's
/// slot 0x22c (`(0)`) and its 3D's setter (slot 0x1cc, `(0, 0)`).
const SLOT_BASE_TEST: u32 = 0xf8;
const SLOT_BASE_10: u32 = 0x10;
const SLOT_REFERENCE_22C: u32 = 0x22c;
const SLOT_SET_3D: u32 = 0x1cc;
/// `TESObjectREFR::SetObjectReference` (Xbox PDB) `(reference, base form)`.
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
/// The base form's `TESActorBaseData` (+0x30).
const ACTOR_BASE_DATA: u32 = 0x30;

/// The unit's cell pointer (a global).
const CLEARED_CELL_POINTER: u32 = 0x011c_a080;

/// The record header the file stands at (`00462270`).
#[inline]
fn record_of(file: u32) -> u32 {
    file.wrapping_add(FILE_RECORD)
}

/// The form id of the record the file stands at (`008d8ac0`).
#[inline]
fn record_form_id(e: &Engine, file: u32) -> u32 {
    e.mem.u32(file.wrapping_add(FILE_FORM_ID))
}

/// Whether the record header is the tag at the global `tag`.
#[inline]
fn has_tag(e: &Engine, record: u32, tag: u32) -> bool {
    e.mem.u32(record) == e.mem.u32(tag)
}

/// `NextForm(1)`, its answer.
#[inline]
fn next_form(e: &mut Engine, file: u32) -> bool {
    e.call(FILE_NEXT_FORM, &args![file, 1u32]).bool()
}

/// `NextForm(1)` and the record it then stands at, or 0 when it failed.
#[inline]
fn next_record(e: &mut Engine, file: u32) -> u32 {
    if next_form(e, file) {
        record_of(file)
    } else {
        0
    }
}

/// Whether the file is a master (`00471c20`).
#[inline]
fn is_master(e: &mut Engine, file: u32) -> bool {
    e.call(FILE_IS_MASTER, &args![file]).bool()
}

/// Whether the file's master list is empty (`008256d0` on the list at +0x3ec).
#[inline]
fn no_masters(e: &mut Engine, file: u32) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, file.wrapping_add(FILE_MASTER_LIST))
    )
}

/// A form's id (`0084e3a0`).
#[inline]
pub(super) fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

#[inline]
fn is_cell_child(e: &mut Engine, record: u32) -> bool {
    e.call(IS_FORM_CELL_CHILD, &args![record]).bool()
}

/// Whether the cell is interior (`00425fd0`).
#[inline]
pub(super) fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

#[inline]
fn get_file(e: &mut Engine, form: u32, index: i32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0048_4e60,
        forms::tesform::get_file(e, form, index)
    )
}

/// The cell's reference lock taken and given back (`00541ac0`, `00541ae0`).
#[inline]
pub(super) fn lock_enter(e: &mut Engine, cell: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0054_1ac0,
        game_update::cells::cell_lock_enter(e, cell)
    );
}

#[inline]
pub(super) fn lock_leave(e: &mut Engine, cell: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0054_1ae0,
        game_update::cells::cell_lock_leave(e, cell)
    );
}

/// Whether a walk of the cell's list goes on at `node`: not null, and not an empty list's head
/// (`008256d0`).
#[inline]
fn live_node(e: &mut Engine, node: u32) -> bool {
    node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The game loader's flag setter (`(loader, flag)`): the flag it held.
#[inline]
fn set_loader_flag(e: &mut Engine, flag: u8) -> u8 {
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    e.call(LOADER_SET_FLAG, &args![loader, flag]).u8()
}

/// The game loader's flag 2 of its word at +0x244 (`0042ce10`).
#[inline]
fn loader_flag_2(e: &mut Engine) -> bool {
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, loader)
    )
}

// Typed from 00550280
/// `thiscall(cell, file)`, `ret 4`: positions the master `file` at the cell's record (an interior
/// cell at its offset, an exterior one through `TESWorldSpace::FindCellInFile` with its grid) and
/// tells whether the form there is a cell (type 0x39) with the cell's form id. False for a null or
/// non-master file.
pub fn find_in_master_file(e: &mut Engine, this: u32, file: u32) -> bool {
    if file == 0 || !is_master(e, file) {
        return false;
    }
    if is_interior(e, this) {
        let offset = typed_call!(
            FAMILY,
            0x0054_deb0,
            super::cell_members::interior_data_word_28(e, this)
        );
        if offset != 0 {
            e.call(FILE_SET_OFFSET, &args![file, offset]);
        }
    } else {
        let world = typed_call!(
            FAMILY,
            0x0054_ddd0,
            super::cell_members::world_space(e, this)
        );
        if world != 0 {
            let y = typed_call!(
                game_update::FAMILY,
                0x0054_4c60,
                game_update::frame::cell_grid_y(e, this)
            );
            let x = typed_call!(
                game_update::FAMILY,
                0x0054_4c30,
                game_update::frame::cell_grid_x(e, this)
            );
            e.call(WORLD_SPACE_FIND_CELL_IN_FILE, &args![world, file, x, y]);
        }
    }
    if e.call(FILE_FORM_TYPE, &args![file]).u32() != FORM_TYPE_CELL {
        return false;
    }
    let found = record_form_id(e, file);
    found == form_id(e, this)
}

// Typed from 00550340
/// `TESObjectCELL::LoadAllTempData` (Xbox PDB), `thiscall(cell)`: unless the cell has its temp
/// data, loads it from each of the cell form's files ([`file_count`]): a master file positioned at
/// the cell (its offset when the file has no masters and the cell one, `FindForm` otherwise) is read
/// by [`load_temp_data_from_file`]; a file that cannot be used fails the load unless the cell's
/// state is above 2 or the cell is interior. When all loaded, the cell's flag is set and its slot
/// 0x88 runs with the save object's flag toggled around it. Whether all loaded.
pub fn load_all_temp_data(e: &mut Engine, this: u32) -> bool {
    if typed_call!(
        FAMILY,
        0x0055_1420,
        super::cell_members::has_temp_data(e, this)
    ) {
        return true;
    }
    let mut all_loaded = true;
    let count = typed_call!(FAMILY, 0x0055_04e0, file_count(e, this)) as u32;
    let mut index = 0u32;
    while index < count {
        let form_file = get_file(e, this, index as i32);
        let file = e.call(FILE_THREAD_SAFE_FILE, &args![form_file]).u32();
        if file != 0 && is_master(e, file) {
            let mut positioned = false;
            let offset = if no_masters(e, file) {
                typed_call!(
                    FAMILY,
                    0x0054_de40,
                    super::cell_members::interior_word_c0(e, this)
                )
            } else {
                0
            };
            if offset != 0 {
                if e.call(FILE_SET_OFFSET, &args![file, offset]).bool() {
                    positioned = true;
                }
            } else if e.call(FILE_FIND_FORM, &args![file, this]).bool() {
                positioned = true;
            }
            if !positioned
                || !typed_call!(FAMILY, 0x0055_0500, load_temp_data_from_file(e, this, file))
            {
                all_loaded = false;
            }
        } else if e.call(CELL_STATE, &args![this]).i32() <= CELL_STATE_LOADED
            && !is_interior(e, this)
        {
            all_loaded = false;
        }
        index += 1;
    }
    if !all_loaded {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0055_1440,
        super::cell_members::set_has_temp_data(e, this, 1)
    );
    let save = e.global::<u32>(SAVE_GAME_POINTER);
    let flag = typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save)
    );
    let save = e.global::<u32>(SAVE_GAME_POINTER);
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, save, u32::from(!flag))
    );
    e.vcall(this, CELL_SLOT_AFTER_TEMP_DATA, &args![]);
    let save = e.global::<u32>(SAVE_GAME_POINTER);
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, save, u32::from(flag))
    );
    true
}

// Typed from 005504e0
/// `thiscall(cell)`: the number of the cell form's files, the non-null items of its file list
/// (`TESForm`'s list at +0x10).
pub fn file_count(e: &mut Engine, this: u32) -> i32 {
    let list = typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(this))
    );
    e.call(LIST_COUNT_NON_NULL, &args![list]).i32()
}

// Typed from 00550500
/// `TESObjectCELL::LoadTempDataFromFile` (Xbox PDB), `thiscall(cell, file)`, `ret 4`: reads the
/// cell's temp children group (type 9) from `file`, positioned at the cell's record or at the
/// group. False for a null file, true for a file that is not a master. It steps over the cell's
/// record (checking its form id), its children group (type 6) and its persistent children (type 8);
/// then, with the cell as the data handler's (`011c3f30`, its byte at +0x61a set) and the game
/// loader's flag cleared, each record of a type the cell holds that the file asks for and the form
/// table lacks is loaded by the data handler, unless the game loader knows its id or a file with
/// masters flags it 0x20. A further temp children group of the cell is stepped over. Whether every
/// load succeeded.
pub fn load_temp_data_from_file(e: &mut Engine, this: u32, file: u32) -> bool {
    if file == 0 {
        return false;
    }
    if !is_master(e, file) {
        return true;
    }
    let mut record = record_of(file);
    if has_tag(e, record, CELL_TAG) {
        let found = record_form_id(e, file);
        if found != form_id(e, this) {
            return false;
        }
        next_form(e, file);
        record = record_of(file);
        if !is_cell_child(e, record) {
            return true;
        }
        if !has_tag(e, record, GROUP_TAG)
            || e.mem.u32(record.wrapping_add(GROUP_TYPE)) != GROUP_CELL_CHILDREN
        {
            return false;
        }
        next_form(e, file);
        record = record_of(file);
        if !has_tag(e, record, GROUP_TAG) {
            return false;
        }
        if e.mem.u32(record.wrapping_add(GROUP_TYPE)) == GROUP_PERSISTENT_CHILDREN {
            e.call(FILE_SKIP_GROUP, &args![file]);
            record = record_of(file);
            if !is_cell_child(e, record) {
                return true;
            }
        }
    }
    if !has_tag(e, record, GROUP_TAG)
        || e.mem.u32(record.wrapping_add(GROUP_TYPE)) != GROUP_TEMP_CHILDREN
    {
        return false;
    }
    record = next_record(e, file);
    e.set_global(TEMP_DATA_CELL, this);
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    typed_call!(FAMILY, 0x0055_0890, set_loading_temp_data(e, handler, 1));
    if record != 0
        && has_tag(e, record, GROUP_TAG)
        && e.mem.u32(record.wrapping_add(GROUP_TYPE)) == GROUP_TEMP_CHILDREN
    {
        record = next_record(e, file);
    }
    typed_call!(
        FAMILY,
        0x0055_16a0,
        super::cell_members::set_thread_byte_25d(e, 1)
    );
    let saved = set_loader_flag(e, 0);
    let mut loaded = true;
    while record != 0 {
        let tag = e.mem.u32(record);
        let kind = typed_call!(
            forms::FAMILY,
            0x0048_6890,
            forms::tesform::form_type_from_string(e, tag)
        );
        if !e.call(CELL_CHILD_TYPE_TEST, &args![kind]).bool() {
            break;
        }
        let id = record_form_id(e, file);
        if e.call(FILE_FORM_WANTED, &args![id, file]).bool() {
            let form = typed_call!(
                forms::FAMILY,
                0x0048_39c0,
                forms::tesform::form_by_id(e, id)
            );
            let known = !loader_flag_2(e) && {
                let loader = e.global::<u32>(GAME_LOADER_POINTER);
                e.call(LOADER_TEST_FORM, &args![loader, id]).bool()
            };
            let flagged = is_master(e, file)
                && !no_masters(e, file)
                && e.mem.u32(record_of(file).wrapping_add(RECORD_FLAGS)) & RECORD_FLAG_20 != 0;
            if form == 0 && !known && !flagged {
                let handler = e.global::<u32>(DATA_HANDLER_POINTER);
                if !e
                    .call(
                        DATA_HANDLER_LOAD_FORM,
                        &args![handler, file, 0u32, form, 0u32],
                    )
                    .bool()
                {
                    loaded = false;
                }
            }
        }
        record = next_record(e, file);
        if record != 0
            && has_tag(e, record, GROUP_TAG)
            && e.mem.u32(record.wrapping_add(GROUP_TYPE)) == GROUP_TEMP_CHILDREN
            && e.mem.u32(record.wrapping_add(GROUP_LABEL)) == form_id(e, this)
        {
            record = next_record(e, file);
        }
    }
    typed_call!(
        FAMILY,
        0x0055_16a0,
        super::cell_members::set_thread_byte_25d(e, 0)
    );
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    e.call(LOADER_SET_FLAG, &args![loader, saved]);
    e.set_global(TEMP_DATA_CELL, 0u32);
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    typed_call!(FAMILY, 0x0055_0890, set_loading_temp_data(e, handler, 0));
    loaded
}

// Typed from 00550890
/// `thiscall(data handler, value)`, `ret 4`: the data handler's byte at +0x61a, set while it loads
/// a cell's temp data.
pub fn set_loading_temp_data(e: &mut Engine, this: u32, value: u8) {
    e.mem
        .set_u8(this.wrapping_add(DATA_HANDLER_LOADING_TEMP_DATA), value);
}

// Typed from 005508b0
/// `thiscall(cell)`: unloads the cell's temp data. Under the cell's lock, with its counts of
/// visible distant references cleared and the game loader's flag cleared, each reference that does
/// not persist and whose file is none or a master leaves the list and the loaded references, an
/// actor whose process type is 0 leaves its process, the save object and the loader drop it
/// (`UnloadForm`), it moves to its editor location when the loader's flag 2 and its test allow, a
/// base form of type 0x23 with the flag `0x40000000` hands it to `00558ba0`, and the garbage
/// collector takes it unless it moved or is the player. Then the cell's land goes when its file is
/// none or a master, so do the nav meshes of such files (in a profile scope), and the cell's temp
/// data flag is cleared.
///
/// The exe's exception frame is not kept: the `NiPointer`s it guards are released on every path.
pub fn unload_temp_data(e: &mut Engine, this: u32) {
    lock_enter(e, this);
    e.mem.set_u16(this.wrapping_add(CELL_VISIBLE_DISTANT), 0);
    e.mem
        .set_u16(this.wrapping_add(CELL_LOADED_VISIBLE_DISTANT), 0);
    let saved = set_loader_flag(e, 0);
    e.call(CELL_BEFORE_UNLOAD, &args![this]);
    let mut node = this.wrapping_add(CELL_REFERENCES);
    let mut previous = 0u32;
    while live_node(e, node) {
        let reference = node_item(e, node);
        let mut keep = e.call(GET_REF_PERSISTS, &args![reference]).bool();
        if !keep && get_file(e, reference, ANY_FILE) != 0 {
            let file = get_file(e, reference, ANY_FILE);
            keep = !is_master(e, file);
        }
        if keep {
            previous = node;
            node = node_next(e, node);
            continue;
        }
        if previous != 0 {
            e.with_stack(WORD, |e, slot| {
                e.mem.set_u32(slot.addr(), reference);
                e.call(LIST_REMOVE_ITEM, &args![previous, slot]);
            });
            node = node_next(e, previous);
        } else {
            e.call(LIST_POP_FRONT, &args![node]);
        }
        unload_reference(e, this, reference);
    }
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    e.call(LOADER_SET_FLAG, &args![loader, saved]);
    lock_leave(e, this);

    let land = e.call(CELL_GET_LAND, &args![this]).u32();
    if land != 0 {
        let file = get_file(e, land, ANY_FILE);
        if file == 0 || is_master(e, file) {
            e.call(CELL_SET_LAND, &args![this, 0u32]);
        }
    }
    let nav_meshes = typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, Ptr::new(this))
    );
    if nav_meshes != 0 {
        unload_nav_meshes(e, nav_meshes);
    }
    typed_call!(
        FAMILY,
        0x0055_1440,
        super::cell_members::set_has_temp_data(e, this, 0)
    );
}

/// One reference of [`unload_temp_data`]'s walk, once it left the cell's list.
fn unload_reference(e: &mut Engine, cell: u32, reference: u32) {
    let loaded = e.global::<u32>(LOADED_REFERENCES);
    e.call(LOADED_REFERENCES_REMOVE, &args![loaded, reference]);
    if is_actor(e, reference)
        && typed_call!(
            ai::FAMILY,
            0x0093_1850,
            ai::mobile_object::current_process_type(e, Ptr::new(reference))
        ) == 0
    {
        e.call(ACTOR_LEAVE_PROCESS, &args![reference]);
    }
    let save = e.global::<u32>(SAVE_GAME_POINTER);
    typed_call!(
        ai::FAMILY,
        0x008d_0370,
        ai::base_process::false_1(e, Ptr::new(save), reference)
    );
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    e.call(LOADER_UNLOAD_FORM, &args![loader, reference, 0u32]);
    let mut collect = true;
    if loader_flag_2(e) {
        // The flags word is built in the argument's own stack slot.
        let flags = e.with_stack(WORD, |e, slot| {
            typed_call!(
                dispatch::FAMILY,
                0x008c_71b0,
                dispatch::refs::store_word(e, slot, CHANGE_FLAGS_8)
            );
            e.mem.u32(slot.addr())
        });
        let loader = e.global::<u32>(GAME_LOADER_POINTER);
        if e.call(LOADER_TEST_REFERENCE, &args![loader, reference, flags])
            .bool()
            && e.call(MOVE_TO_EDITOR_LOCATION, &args![reference, cell])
                .bool()
        {
            collect = false;
        }
    }
    if base_form(e, reference) != 0 {
        let base = base_form(e, reference);
        if e.mem.u8(base.wrapping_add(FORM_TYPE)) == FORM_TYPE_23 {
            let base = base_form(e, reference);
            if e.call(FORM_FLAG_40000000_TEST, &args![base]).bool() {
                e.call(CELL_DROP_TYPE_23, &args![cell, reference]);
            }
        }
    }
    if collect && reference != e.global::<u32>(PLAYER_POINTER) {
        e.call(GARBAGE_COLLECTOR_ADD, &args![reference]);
    }
}

/// [`unload_temp_data`]'s walk of the cell's nav meshes (a `BSSimpleArray` of `NiPointer`s): each
/// whose file is none or a master is unloaded and removed, the index then stepping back over it.
fn unload_nav_meshes(e: &mut Engine, nav_meshes: u32) {
    e.with_stack(WORD, |e, scope| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(
                e,
                scope,
                SCOPE_KIND,
                SCOPE_MODE,
                SCOPE_SOURCE_FILE,
                SCOPE_LINE
            )
        );
        let mut index = 0u32;
        while index
            < typed_call!(
                dispatch::FAMILY,
                0x0062_0b80,
                dispatch::scene::word_8(e, nav_meshes)
            )
        {
            let file = e.with_stack(WORD, |e, element| {
                let slot = e
                    .call(NAV_MESH_ARRAY_GET, &args![nav_meshes, element, index])
                    .u32();
                let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let file = get_file(e, nav_mesh, ANY_FILE);
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, element.addr())
                );
                file
            });
            if file == 0 || is_master(e, file) {
                e.with_stack(WORD, |e, element| {
                    e.call(NAV_MESH_ARRAY_GET, &args![nav_meshes, element, index]);
                    let nav_mesh = e.call(NAV_POINTER_GET, &args![element]).u32();
                    let loader = e.global::<u32>(GAME_LOADER_POINTER);
                    e.call(LOADER_UNLOAD_FORM, &args![loader, nav_mesh, 0u32]);
                    typed_call!(
                        pathing::FAMILY,
                        0x0069_bc50,
                        pathing::navmesh_arrays::remove_at(e, Ptr::new(nav_meshes), index)
                    );
                    index = index.wrapping_sub(1);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0042_fa40,
                        extra_data::arrays::navmesh_ptr_drop(e, element.addr())
                    );
                });
            }
            index = index.wrapping_add(1);
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}

// Typed from 00550c60
/// `thiscall(cell, unused)`, `ret 4`: under the cell's lock, with the game's time now
/// (`00867e30`), each reference whose base form is an actor base (slot 0xf8), that is not flagged
/// 0x20 and whose slot 0x22c(0) answers false: when its extra data's leveled creature original base
/// is set and differs from its base form, and the actor's time check allows, its 3D goes (slot
/// 0x1cc), the original base becomes its base form, its leveled creature is cleared and the old base
/// form's slot 0x10(1) runs; then the base form's `TESActorBaseData` (+0x30) applies its template to
/// the reference when it has one.
pub fn restore_leveled_bases(e: &mut Engine, this: u32, _unused: u32) {
    lock_enter(e, this);
    let time = e.call(GAME_TIME_NOW, &args![GAME_TIME_OBJECT]).u32();
    let mut node = this.wrapping_add(CELL_REFERENCES);
    while live_node(e, node) {
        let reference = node_item(e, node);
        node = node_next(e, node);
        let base = base_form(e, reference);
        if !e.vcall(base, SLOT_BASE_TEST, &args![]).bool()
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
            || e.vcall(reference, SLOT_REFERENCE_22C, &args![0u32]).bool()
        {
            continue;
        }
        let mut base = base_form(e, reference);
        let list = reference.wrapping_add(REFERENCE_EXTRA_LIST);
        let original = typed_call!(
            extra_data::FAMILY,
            0x0042_16f0,
            extra_data::followers::lev_crea_original_base(e, list)
        );
        if original != 0 && original != base {
            if !e.call(ACTOR_TIME_CHECK, &args![reference, time]).bool() {
                continue;
            }
            e.vcall(reference, SLOT_SET_3D, &args![0u32, 0u32]);
            e.call(SET_OBJECT_REFERENCE, &args![reference, original]);
            typed_call!(
                FAMILY,
                0x0056_b020,
                refr_members::set_leveled_creature(e, reference, 0, 0)
            );
            if base != 0 {
                e.vcall(base, SLOT_BASE_10, &args![1u32]);
            }
            base = original;
        }
        let actor_base = base.wrapping_add(ACTOR_BASE_DATA);
        if typed_call!(
            forms::FAMILY,
            0x0047_cdb0,
            forms::actor_base_data::has_actor_template_again(e, actor_base)
        ) {
            let actor_base = base.wrapping_add(ACTOR_BASE_DATA);
            typed_call!(
                forms::FAMILY,
                0x0047_ce10,
                forms::actor_base_data::apply_template(e, actor_base, reference)
            );
        }
    }
    lock_leave(e, this);
}

// Typed from 00550e10
/// `cdecl(file, key)`: whether the cell group after the cell record the master `file` stands at
/// holds, within the group's size, a record whose form id has the low 24 bits of `key`. False for a
/// null file, a file not at a cell record, a cell record not followed by a group, and when
/// `NextForm` fails.
pub fn group_holds_form_id(e: &mut Engine, file: u32, key: u32) -> bool {
    if file == 0 {
        return false;
    }
    if !has_tag(e, record_of(file), CELL_TAG) || !next_form(e, file) {
        return false;
    }
    let record = record_of(file);
    if !has_tag(e, record, GROUP_TAG) {
        return false;
    }
    let size = e
        .mem
        .u32(record.wrapping_add(RECORD_SIZE))
        .wrapping_sub(GROUP_HEADER_SIZE);
    if !next_form(e, file) {
        return false;
    }
    let mut record = record_of(file);
    let key = key & FORM_ID_IN_FILE;
    let mut position = 0u32;
    while position < size {
        if has_tag(e, record, GROUP_TAG) {
            position = position.wrapping_add(GROUP_HEADER_SIZE);
        } else if record_form_id(e, file) & FORM_ID_IN_FILE == key {
            return true;
        } else {
            position = position
                .wrapping_add(e.mem.u32(record.wrapping_add(RECORD_SIZE)))
                .wrapping_add(GROUP_HEADER_SIZE);
        }
        if !next_form(e, file) {
            return false;
        }
        record = record_of(file);
    }
    false
}

// Typed from 00550f60
/// `TESObjectCELL::FindLandDataInFile` (Xbox PDB), `cdecl(file)`: whether the cell the master `file`
/// stands at has land (a form of type 0x42) in its temp children group. It steps over the cell's
/// record, its children group and its persistent children (type 8), each a record the cell holds,
/// into the temp children group (type 9), then reads forms while their type is one the cell holds.
pub fn find_land_data_in_file(e: &mut Engine, file: u32) -> bool {
    if file == 0 {
        return false;
    }
    if !has_tag(e, record_of(file), CELL_TAG) || !next_form(e, file) {
        return false;
    }
    if !is_cell_child(e, record_of(file)) || !next_form(e, file) {
        return false;
    }
    let record = record_of(file);
    if !is_cell_child(e, record) || !has_tag(e, record, GROUP_TAG) {
        return false;
    }
    if e.mem.u32(record.wrapping_add(GROUP_TYPE)) == GROUP_PERSISTENT_CHILDREN {
        e.call(FILE_SKIP_GROUP, &args![file]);
        if !is_cell_child(e, record_of(file)) {
            return false;
        }
    }
    if e.mem.u32(record_of(file).wrapping_add(GROUP_TYPE)) != GROUP_TEMP_CHILDREN {
        return false;
    }
    next_form(e, file);
    loop {
        let kind = e.call(FILE_FORM_TYPE, &args![file]).u32();
        if !e.call(CELL_CHILD_TYPE_TEST, &args![kind]).bool() {
            return false;
        }
        if e.call(FILE_FORM_TYPE, &args![file]).u32() == FORM_TYPE_LAND {
            return true;
        }
        next_form(e, file);
    }
}

// Typed from 005510b0
/// `cdecl(cell)`: a cell forgotten: the unit's cell pointer (`011ca080`) and the tracked cell
/// (`005510f0`, set through `00551100`) are cleared when they hold it.
pub fn forget_cell(e: &mut Engine, cell: u32) {
    if cell == 0 {
        return;
    }
    if cell == e.global::<u32>(CLEARED_CELL_POINTER) {
        e.set_global(CLEARED_CELL_POINTER, 0u32);
    }
    if typed_call!(FAMILY, 0x0055_10f0, super::cell_members::tracked_cell(e)) == cell {
        typed_call!(
            FAMILY,
            0x0055_1100,
            super::cell_members::set_tracked_cell(e, 0)
        );
    }
}
