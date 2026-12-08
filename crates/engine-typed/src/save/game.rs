//! `BGSSaveLoadGame` (`fallout_misc/bgssaveloadgame.rs`): the object (`[0x011ddf38]`) that writes and
//! reads the body of a save file - its constructor and destructor, the plugin list, the header,
//! `SaveGame`, `LoadGame`, the unload pass, the changed-form bookkeeping and the small map classes it
//! owns.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! with a plain Rust call is called plainly here, one it calls by address with `e.call`, one of the
//! leaf family with `typed_call!`. The objects stay in guest memory, as in the translation.
//! Integer and pointer work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---- Globals -------------------------------------------------------------

/// The `BGSSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// The `BGSSaveLoadManager` singleton pointer.
const MANAGER_INSTANCE: u32 = 0x011d_e134;
/// The `TESDataHandler` pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The player character pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The `TES` world object pointer.
const WORLD: u32 = 0x011d_ea10;
/// Pointer to the I/O manager.
const IO_MANAGER: u32 = 0x0120_2d98;
/// Pointer to the object `00848e40` forwards to (null when there is none).
const MENU_OBJECT: u32 = 0x011d_aac0;
/// The `Calendar` object (its address, not a pointer to it).
const CALENDAR: u32 = 0x011d_e7b8;

// ---- Texts -----------------------------------------------------------------

const MISSING_PLUGIN_WARNING: u32 = 0x0107_eec8;
const FINISHED_SAVING_NOTE: u32 = 0x0107_ef18;
const SAVE_FORM_MISSING_WARNING: u32 = 0x0107_ef38;
const SAVING_NOTE: u32 = 0x0107_ef98;
const FINISHED_LOADING_NOTE: u32 = 0x0107_efb0;
const FORM_TYPE_MISMATCH_WARNING: u32 = 0x0107_efd0;
const LOADING_NOTE: u32 = 0x0107_f048;
const LOAD_ERROR_TYPE_MISMATCH_WARNING: u32 = 0x0107_f068;
const UNLOAD_NO_PLACE_WARNING: u32 = 0x0107_f0f0;
const UNLOAD_HAS_BUFFER_WARNING: u32 = 0x0107_f148;
const SOURCE_PATH: u32 = 0x0107_f1b0;
const MISSING_PLACE_WARNING: u32 = 0x0107_f200;
const TEXT_MOVED: u32 = 0x0107_f270;
const TEXT_CREATED: u32 = 0x0107_f278;
const REVERT_LOCATION_WARNING: u32 = 0x0107_f280;
const RENUMBERED_WARNING: u32 = 0x0107_f2e0;
const CHANGED_ID_CONFLICT_WARNING: u32 = 0x0107_f338;

// ---- Callees outside this file ---------------------------------------------

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MEMORY_SET: u32 = 0x0040_3d30;
const STRING_COMPARE_IGNORE_CASE: u32 = 0x0040_4dc0;
const BSSTRING_SET: u32 = 0x0040_37f0;
const FORM_GET_TYPE: u32 = 0x0040_1170;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const DATA_HANDLER_COMPILED_FILE_COUNT: u32 = 0x0051_f550;
const DATA_HANDLER_GET_COMPILED_FILE: u32 = 0x0046_5010;
const COMPILED_FILE_NAME: u32 = 0x0089_1170;
const GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const IS_DYNAMIC_FORM_ID: u32 = 0x0046_9860;
const SET_THREAD_FLAG: u32 = 0x0046_23f0;
const FORM_MARK_LOADED: u32 = 0x0046_a010;
const FORM_TYPE_NAME: u32 = 0x0044_0e30;
const TYPE_NAME_FOR: u32 = 0x0046_12b0;
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
const SAVE_DATA_TO_FILE: u32 = 0x0084_5d00;
const LOAD_DATA_FROM_FILE: u32 = 0x0084_5d20;
const FILE_READ: u32 = 0x0084_6300;
const FILE_WRITE: u32 = 0x0084_6330;
const FILE_GET_POSITION: u32 = 0x0084_6400;
const FILE_SEEK_SET: u32 = 0x0084_6440;
const FILE_SEEK_CURRENT: u32 = 0x0084_6490;
const FORM_ID_MAP_SAVE: u32 = 0x0084_6e00;
const FORM_ID_MAP_LOAD: u32 = 0x0084_6e70;
const CHANGES_MAP_CONSTRUCT: u32 = 0x0084_5550;
const FORM_ID_MAP_CONSTRUCT: u32 = 0x0084_6b60;
const REFERENCES_MAP_CONSTRUCT: u32 = 0x0085_2a70;
const QUEUED_SUB_BUFFERS_MAP_CONSTRUCT: u32 = 0x0086_51d0;
const CHANGED_FORM_ID_MAP_CONSTRUCT: u32 = 0x006e_2080;
const HISTORY_CONSTRUCT: u32 = 0x0084_ded0;
const RECONSTRUCT_FORMS_CONSTRUCT: u32 = 0x0084_33d0;
const FORM_ID_MAP_DESTRUCT: u32 = 0x0084_6be0;
const REFERENCES_MAP_DESTRUCT: u32 = 0x0085_2ae0;
const QUEUED_SUB_BUFFERS_MAP_DESTRUCT: u32 = 0x0086_5220;
const HISTORY_DESTRUCT: u32 = 0x0084_df30;
const GAME_SET_FLAG_ONE: u32 = 0x007d_6bd0;
const GAME_SET_SAVING_FLAG: u32 = 0x0084_7d00;
const SAVE_GAME_BUFFER_CONSTRUCT: u32 = 0x0086_5bd0;
const SAVE_GAME_BUFFER_DESTRUCT: u32 = 0x0086_5c10;
const SAVE_GAME_BUFFER_SAVE: u32 = 0x0086_5c40;
const SAVE_GAME_BUFFER_SAVE_BYTES: u32 = 0x0086_5e50;
const SAVE_GAME_BUFFER_SAVE_STRING: u32 = 0x0086_5e70;
const LOAD_GAME_BUFFER_CONSTRUCT: u32 = 0x0086_46b0;
const LOAD_GAME_BUFFER_LOAD: u32 = 0x0086_4740;
const LOAD_GAME_BUFFER_LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_GAME_BUFFER_LOAD_STRING: u32 = 0x0086_49a0;
const LOAD_GAME_BUFFER_DESTRUCT: u32 = 0x0086_46f0;
const SAVE_FORM_BUFFER_CONSTRUCT: u32 = 0x0086_59c0;
const SAVE_FORM_BUFFER_SAVE: u32 = 0x0086_5a30;
const SAVE_FORM_BUFFER_SET_HEADER: u32 = 0x0086_5ad0;
const SAVE_FORM_BUFFER_SET_FORM: u32 = 0x0050_f9c0;
const SAVE_FORM_BUFFER_RESET: u32 = 0x0084_7db0;
const SAVE_FORM_BUFFER_DESTRUCT: u32 = 0x0084_7dd0;
const FORM_BUFFER_HEADER_FLAGS: u32 = 0x0042_8110;
const LOAD_FORM_BUFFER_CONSTRUCT: u32 = 0x0086_43b0;
const LOAD_FORM_BUFFER_LOAD_HEADER: u32 = 0x0086_44b0;
const LOAD_FORM_BUFFER_HEADER_TYPE: u32 = 0x0086_65b0;
const LOAD_FORM_BUFFER_LOAD_DATA: u32 = 0x0086_4540;
const LOAD_FORM_BUFFER_SKIP_DATA: u32 = 0x0086_4580;
const LOAD_FORM_BUFFER_SET_HEADER_FLAGS: u32 = 0x0042_8130;
const LOAD_FORM_BUFFER_SET_OLD_FLAGS: u32 = 0x0086_cf00;
const LOAD_FORM_BUFFER_SET_FORM: u32 = 0x0070_37c0;
const LOAD_FORM_BUFFER_OLD_FLAGS: u32 = 0x0042_ce30;
const LOAD_FORM_BUFFER_SET_LOADED: u32 = 0x0042_ce50;
const LOAD_FORM_BUFFER_DELETE: u32 = 0x0081_db60;
const LOAD_FORM_BUFFER_DESTRUCT: u32 = 0x0081_db90;
const BUFFER_FORM_ID: u32 = 0x0044_edb0;
const UNLOADED_FORM_BUFFER_CONSTRUCT: u32 = 0x0044_dee0;
const UNLOADED_FORM_BUFFER_SAVE: u32 = 0x0086_6200;
const UNLOADED_FORM_BUFFER_LOAD: u32 = 0x0086_62c0;
const UNLOADED_FORM_BUFFER_CREATE_LOAD_BUFFER: u32 = 0x0086_6480;
const UNLOADED_FORM_BUFFER_RELEASE: u32 = 0x0086_6570;
const UNLOADED_FORM_BUFFER_ADVANCED: u32 = 0x0086_6390;
const UNLOADED_FORM_BUFFER_CLEAR: u32 = 0x0066_65a0;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_NEXT: u32 = 0x006b_7f20;
const CHANGES_MAP_GET_FLAGS: u32 = 0x0084_56e0;
const CHANGES_MAP_SET_FLAGS: u32 = 0x0084_58b0;
const CHANGES_MAP_ADD_FLAGS: u32 = 0x0084_57b0;
const CHANGES_MAP_REMOVE: u32 = 0x0084_5a20;
const CHANGES_MAP_CLEAR_FLAGS: u32 = 0x0084_5a80;
const CHANGES_MAP_GET_ENTRY: u32 = 0x0084_5760;
const CHANGES_MAP_STORE_BUFFER: u32 = 0x0084_5960;
const CHANGES_MAP_ENTRY_FOR: u32 = 0x009a_4250;
const SAVE_INITIAL_DATA: u32 = 0x0084_eb80;
const LOAD_INITIAL_DATA: u32 = 0x0084_f330;
const INITIAL_DATA_KIND: u32 = 0x0084_e730;
const LOAD_INITIAL_DATA_STRUCT: u32 = 0x0084_e930;
const GET_ORIGINAL_LOCATION: u32 = 0x0084_e6a0;
const HISTORY_ADD_NOTE: u32 = 0x0084_dff0;
const HISTORY_SAVE: u32 = 0x0084_e0d0;
const HISTORY_LOAD: u32 = 0x0084_e190;
const HISTORY_ADD_HISTORY: u32 = 0x0084_e2c0;
const SAVE_GLOBAL_DATA: u32 = 0x0084_bb50;
const LOAD_GLOBAL_DATA_A: u32 = 0x0084_bfb0;
const LOAD_GLOBAL_DATA_B: u32 = 0x0084_c110;
const LOAD_GLOBAL_BLOCK: u32 = 0x0084_bc20;
const GLOBAL_DATA_RESET: u32 = 0x0084_c270;
const RECONSTRUCT_ADD_FORM: u32 = 0x0084_3630;
const RECONSTRUCT_ADD_REFERENCE: u32 = 0x0084_3750;
const RECONSTRUCT_FINISH_A: u32 = 0x0084_39e0;
const RECONSTRUCT_FINISH_B: u32 = 0x0084_35a0;
const MANAGER_GET_VERSION_INFO: u32 = 0x0085_1120;
const MANAGER_GET_MINOR_VERSION: u32 = 0x0085_1110;
const MANAGER_COPY_FILE_NAME: u32 = 0x0084_fec0;
const MANAGER_BUILD_SAVE_NAME: u32 = 0x0085_0b40;
const MANAGER_START_LOAD: u32 = 0x0085_0c20;
const REFERENCES_MAP_RESET: u32 = 0x0085_2b60;
const IO_MANAGER_PAUSE: u32 = 0x00c3_e310;
const IO_MANAGER_RESUME: u32 = 0x00c3_e340;
const IO_MANAGER_LOAD_QUEUED_PRIORITY: u32 = 0x0045_6520;
const AFTER_LOAD_FINISH: u32 = 0x00b6_0040;
const WORLD_PREPARE: u32 = 0x0045_9920;
const WORLD_FINISH: u32 = 0x0045_cda0;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
const CELL_PHYSICS_WORLD: u32 = 0x0045_43c0;
const PHYSICS_WORLD_DEACTIVATE_ALL_ISLANDS: u32 = 0x00c6_a870;
const QUEUED_SUB_BUFFERS_FLUSH: u32 = 0x0086_5360;
const CHANGED_FORM_ID_MAP_FLUSH: u32 = 0x0043_8af0;
const WORLD_IS_CELL_LOADED: u32 = 0x0045_11e0;
const CELL_REMOVE_REFERENCE: u32 = 0x0054_ca90;
const GARBAGE_COLLECTOR_ADD: u32 = 0x0086_7f90;
const DATA_HANDLER_GET_CLEARING_DATA: u32 = 0x0042_26e0;
const CELL_FLAG_ZERO_TEST: u32 = 0x0042_5fd0;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCES_MAP_ADD_UNLOADED: u32 = 0x0085_2c00;
const MAP_SET_AT: u32 = 0x0084_4700;
const REFERENCES_MAP_SETUP: u32 = 0x0085_2950;
const ARRAY_ELEMENT_ADDRESS: u32 = 0x006a_7ad0;
const ARRAY_SET_AT: u32 = 0x0047_a110;
const ARRAY_SET_RESERVED_SIZE: u32 = 0x0084_b5c0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const CALENDAR_MARK_STALE: u32 = 0x0086_7a20;
const MENU_OBJECT_FORWARD: u32 = 0x0075_f6f0;
const LIST_CLEAR: u32 = 0x0047_0470;
const CHANGE_FLAGS_STORE: u32 = 0x008c_71b0;
const CHANGE_FLAGS_OR: u32 = 0x0084_1100;
const ENTRY_TEST: u32 = 0x0084_0f70;
const COMBINE_CHANGE_FLAGS: u32 = 0x0084_1120;
const GAME_LOADING_FLAG_TEST: u32 = 0x0042_ce10;
const GAME_CREATE_FOLLOW_UP: u32 = 0x0085_35e0;
const STORED_BUFFER_TYPE: u32 = 0x0085_3640;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const THREAD_FLAGS_OFFSET: u32 = 0x294;
const ACTOR_PROCESS: u32 = 0x0041_81e0;
const ACTOR_INIT_PACKAGE_LOCATIONS: u32 = 0x0089_3340;
const DATA_HANDLER_GET_NEXT_ID: u32 = 0x0046_9800;
const FORM_FLAG_4000_TEST: u32 = 0x0040_77c0;
const GAME_RECORDING_TEST: u32 = 0x0057_0f00;
const CHANGES_MAP_HAS_FLAGS: u32 = 0x0084_5720;
const FLAGS_TEST: u32 = 0x0042_80f0;
const FLAGS_CLEAR: u32 = 0x0056_2210;
const REFERENCE_MOVE_TO_LOCATION: u32 = 0x0056_1ef0;
const REFERENCE_IS_PERSISTENT: u32 = 0x0056_53d0;
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
const REFERENCE_FULL_NAME: u32 = 0x0055_d520;
const MAP_GET_VALUE: u32 = 0x0085_3130;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const QUEUED_SUB_BUFFERS_QUEUE: u32 = 0x0086_52f0;
const HISTORY_ADD_NOTE_VA: u32 = 0x0084_e020;
const REFERENCES_MAP_REMOVE: u32 = 0x0085_2a10;
const LOAD_GLOBAL_DATA: u32 = 0x0084_be40;
/// Constructors and destructor bodies of the objects the game owns.
const FORM_BUFFER_ARRAY_CONSTRUCT: u32 = 0x0084_b570;
const PACKAGE_LOCATION_MAP_CONSTRUCT: u32 = 0x0084_b4b0;
const FORM_BUFFER_ARRAY_DESTRUCT: u32 = 0x0084_b5a0;
const PACKAGE_LOCATION_MAP_DESTRUCT: u32 = 0x0084_b6c0;
const EXPIRY_QUEUE_DESTRUCT: u32 = 0x0084_b9c0;

// ---- Callees of the load and unload passes ---------------------------------

/// `BGSSaveLoadGame` functions of this file, reached across each other.
const GAME_CHECK_INITIAL_DATA: u32 = 0x0084_9d00;
const HANDLE_UNREVERTIBLE_CHANGES: u32 = 0x0084_a3a0;
const ADD_CHANGE: u32 = 0x0084_a690;
const GAME_AFTER_LOAD_PASS: u32 = 0x0084_a5b0;
const GAME_CAN_UNLOAD_FORM: u32 = 0x0084_9a90;
/// `BGSSaveLoadInitialData` (cdecl): `LoadInitialDataFromFile(file, kind, struct)`, and
/// `(id, a, flags)` returning the kind.
const LOAD_INITIAL_DATA_FROM_FILE: u32 = 0x0084_e850;
const LOCATION_CELL_AND_WORLD: u32 = 0x0084_e610;
const CREATE_REFERENCE: u32 = 0x0084_f8e0;
const RECONSTRUCT_ADD_REFERENCE_AT: u32 = 0x0084_38b0;
const RECONSTRUCT_DESTRUCT: u32 = 0x0084_34d0;
const FORM_LIST_COUNT: u32 = 0x0084_3bb0;
const FORM_LIST_ELEMENT: u32 = 0x0084_3330;
const REFERENCES_MAP_LOAD_FOR_CELL: u32 = 0x0085_2d20;
const WORLD_SPACE_CELL_FROM_COORD: u32 = 0x0058_7550;
/// Three words in `.data` the game copies into the position and rotation it passes to reference
/// slot `0x138`.
const DEFAULT_POSITION: u32 = 0x011f_426c;

// ---- The map classes' vtables and helpers -----------------------------------

const PACKAGE_LOCATION_MAP_VTABLE: u32 = 0x0107_f474;
const EXPIRY_QUEUE_VTABLE: u32 = 0x0107_f494;
const FORM_BUFFER_ARRAY_VTABLE: u32 = 0x0107_f4b4;
const HASH_MAP_BASE_VTABLE: u32 = 0x0107_f4c8;
const EXPIRY_QUEUE_BASE_VTABLE: u32 = 0x0107_f4e8;
const EXPIRY_QUEUE_BASE_CONSTRUCT: u32 = 0x0084_b750;
const HASH_MAP_BASE_DESTRUCT: u32 = 0x0084_b720;
const MAP_CLEAR_ITEMS: u32 = 0x0043_8af0;
const ALLOCATE_BYTES: u32 = 0x00aa_1070;
const FREE_BYTES: u32 = 0x00aa_10f0;
const MAP_ITEM_FREE: u32 = 0x006b_8310;
const ARRAY_BASE_SETUP: u32 = 0x006b_3eb0;

// ---- BGSSaveLoadGame's fields ----------------------------------------------

const GAME_CHANGES_MAP: u32 = 0x000;
const GAME_OLD_CHANGES_MAP: u32 = 0x004;
const GAME_FORM_ID_MAP: u32 = 0x008;
const GAME_WORLDSPACE_FORM_ID_MAP: u32 = 0x00c;
const GAME_REFERENCES_MAP: u32 = 0x010;
const GAME_QUEUED_SUB_BUFFERS_MAP: u32 = 0x014;
const GAME_CHANGED_FORM_ID_MAP: u32 = 0x018;
const GAME_HISTORY: u32 = 0x01c;
const GAME_RECONSTRUCT_FORMS: u32 = 0x020;
const GAME_FORM_BUFFER_ARRAY: u32 = 0x024;
const GAME_PACKAGE_LOCATION_MAP: u32 = 0x034;
const GAME_FILE_INDEX_ARRAY: u32 = 0x044;
const GAME_REVERSE_FILE_INDEX_ARRAY: u32 = 0x143;
const GAME_GLOBAL_FLAGS: u32 = 0x244;
const GAME_CURRENT_MINOR_VERSION: u32 = 0x248;

// ---- The save body header's fields -----------------------------------------

const HEADER_FORMS_POSITION: u32 = 0x08;
const HEADER_FORM_COUNT: u32 = 0x1c;

// ---- Other classes' fields -------------------------------------------------

const LOAD_GAME_BUFFER_DATA: u32 = 0x004;
const LOAD_GAME_BUFFER_SIZE: u32 = 0x008;
const LOAD_GAME_BUFFER_POSITION: u32 = 0x00c;
const LOAD_FORM_BUFFER_FLAGS: u32 = 0x028;
const DATA_HANDLER_DONT_REMOVE_IDS: u32 = 0x621;
const HASH_MAP_SIZE: u32 = 0x004;
const HASH_MAP_TABLE: u32 = 0x008;
const HASH_MAP_COUNT: u32 = 0x00c;

// Virtual slots (byte offsets) the code uses.
const BUFFER_SLOT_GET_FORM: u32 = 0x04;
const BUFFER_SLOT_GET_REFERENCE: u32 = 0x08;
const FORM_SLOT_SAVE: u32 = 0x54;
const FORM_SLOT_LOAD: u32 = 0x5c;
const FORM_SLOT_INIT_LOAD_GAME: u32 = 0x64;
const FORM_SLOT_FINISH_LOAD_GAME: u32 = 0x84;
const FORM_SLOT_REVERT: u32 = 0x70;
const FORM_SLOT_CHECK_SAVE_GAME: u32 = 0x80;
const FORM_SLOT_IS_REFERENCE: u32 = 0xf0;
const FORM_SLOT_IS_ACTOR: u32 = 0x100;
const FORM_SLOT_NAME: u32 = 0x130;
const FORM_SLOT_DELETE: u32 = 0x10;
const FORM_SLOT_SET_NEW_ID: u32 = 0x128;
const REFERENCE_SLOT_PLACE: u32 = 0x1f4;
const REFERENCE_SLOT_RELEASE: u32 = 0x244;
const PLAYER_SLOT_RESET: u32 = 0x228;
const REFERENCE_SLOT_LOCATION: u32 = 0x138;
const REFERENCE_SLOT_UNLOAD_TEST_A: u32 = 0x224;
const REFERENCE_SLOT_UNLOAD_TEST_B: u32 = 0x324;
const PROCESS_SLOT_VALUE: u32 = 0x0c;

// ---- Helpers ---------------------------------------------------------------

/// The low byte of a word, as a byte store or compare of it sees it.
#[inline(always)]
fn low_byte(word: u32) -> u8 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u8
    }
}

/// `new` of `size` bytes, then the constructor at `constructor` with `extra` words after `this`,
/// when the allocation worked; null otherwise.
fn new_and_construct(e: &mut Engine, size: u32, constructor: u32, extra: &[u32]) -> Ptr {
    let block: Ptr = e.call(OPERATOR_NEW, &args![size]).ptr();
    if block.is_null() {
        return Ptr::NULL;
    }
    let mut words = vec![block.addr()];
    words.extend_from_slice(extra);
    e.call(constructor, &words).ptr()
}

/// A temporary `BGSChangeFlags` holding `value`: `008c71b0(temp, value)`. Returns the word.
fn change_flags(e: &mut Engine, value: u32) -> u32 {
    e.with_stack(4, |e, temp| {
        e.call(CHANGE_FLAGS_STORE, &args![temp, value]);
        e.mem.u32(temp.addr())
    })
}

/// Deletes an owned object through the scalar deleting destructor at `destructor` (`this`, 1),
/// when it is not null.
fn delete_with(e: &mut Engine, object: Ptr, destructor: u32) {
    if !object.is_null() {
        e.call(destructor, &args![object, 1u32]);
    }
}

/// Deletes an owned object through its virtual destructor (slot 0, flag 1).
fn delete_virtual(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.vcall(object.addr(), 0, &args![1u32]);
    }
}

/// Reads the `u32` at `address` through the game's getter `00559450`.
fn read_word(e: &mut Engine, address: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, address))
}

/// Sets or clears `mask` in the word at `address` (`on` set, otherwise clear).
fn update_flag(e: &mut Engine, address: u32, mask: u32, on: bool) {
    let flags = e.mem.u32(address);
    e.mem
        .set_u32(address, if on { flags | mask } else { flags & !mask });
}

/// The shape of the scalar deleting destructors: run the destructor body at `body` on `this`, then
/// free the block when bit 0 of `flags` is set.
fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32, body: u32) -> Ptr {
    e.call(body, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The warning for a form whose saved type differs from its current type.
fn warn_type_mismatch(e: &mut Engine, format: u32, form: u32, form_id: u32, saved_type: u32) {
    let current_type_name = e.call(FORM_TYPE_NAME, &args![form]).u32();
    let saved_type_name = e.call(TYPE_NAME_FOR, &args![saved_type & 0xff]).u32();
    let form_name = e.vcall(form, FORM_SLOT_NAME, &args![]).u32();
    e.call(
        SAVE_GAME_WARNING,
        &args![
            format,
            form_name,
            form_id,
            saved_type_name,
            current_type_name
        ],
    );
}

/// Releases a form buffer of the second pass of a load: deletes it when it is not null and clears
/// its slot in the form buffer array.
fn drop_form_buffer(e: &mut Engine, array: Ptr, index: u32, buffer: Ptr, zero_slot: u32) {
    if !buffer.is_null() {
        e.call(LOAD_FORM_BUFFER_DELETE, &args![buffer, 1u32]);
    }
    e.mem.set_u32(zero_slot, 0);
    e.call(ARRAY_SET_AT, &args![array, index, zero_slot]);
}

// ---- The game object: construction, destruction, small helpers -------------

/// The form id map's bucket count the constructor gives. JIP LN NVSE's G45 (the row
/// `NV_JIP_GAME_PATCHES`) makes it `0x7D63`: the seam answers the count. With the word's `FIXES`
/// bit clear: one load, then `0x13AF`.
#[inline]
fn form_id_map_buckets(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(count) = e.site(0x0084_6ffb, &[]) {
            return count;
        }
    }
    0x13af
}

// Typed from 00846f30
/// `BGSSaveLoadGame::BGSSaveLoadGame` (Xbox PDB): sets up the form buffer array and the package
/// location map, then allocates and constructs the eight owned objects (changes map, two form id
/// maps, references map, queued sub buffers map, changed form id map, history, reconstruct map)
/// and fills both plugin index arrays with `0xff`. Returns `this`.
pub fn bgssaveloadgame_bgssaveloadgame(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), 0);
    e.call(FORM_BUFFER_ARRAY_CONSTRUCT, &args![this.byte_add(0x24)]);
    e.call(
        PACKAGE_LOCATION_MAP_CONSTRUCT,
        &args![this.byte_add(0x34), 0x25u32],
    );
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
    e.call(GAME_SET_FLAG_ONE, &args![this, 0u32]);

    let changes_map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_CHANGES_MAP),
        changes_map.addr(),
    );
    let buckets = form_id_map_buckets(e);
    let form_id_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[buckets]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_FORM_ID_MAP),
        form_id_map.addr(),
    );
    let worldspace_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[0x25]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP),
        worldspace_map.addr(),
    );
    let references_map = new_and_construct(e, 0x30, REFERENCES_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_REFERENCES_MAP),
        references_map.addr(),
    );
    let sub_buffers_map = new_and_construct(e, 0x30, QUEUED_SUB_BUFFERS_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP),
        sub_buffers_map.addr(),
    );
    let changed_id_map = new_and_construct(e, 0x10, CHANGED_FORM_ID_MAP_CONSTRUCT, &[0x25]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP),
        changed_id_map.addr(),
    );
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let reconstruct = new_and_construct(e, 0x34, RECONSTRUCT_FORMS_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS),
        reconstruct.addr(),
    );

    e.call(
        MEMORY_SET,
        &args![this.byte_add(GAME_FILE_INDEX_ARRAY), 0xffu32, 0xffu32],
    );
    e.call(
        MEMORY_SET,
        &args![
            this.byte_add(GAME_REVERSE_FILE_INDEX_ARRAY),
            0xffu32,
            0xffu32
        ],
    );
    this
}

// Typed from 008471f0
/// `BGSSaveLoadGame::~BGSSaveLoadGame` body: deletes the changes map (through its virtual
/// destructor), the two form id maps, the references map, the queued sub buffers map, the changed
/// form id map (virtual), the history and the reconstruct map (virtual), then destroys the package
/// location map and the form buffer array. The old changes map at +4 is not deleted.
pub fn fn_008471f0(e: &mut Engine, this: Ptr) {
    let changes_map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    delete_virtual(e, Ptr::new(changes_map));
    let form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    delete_with(e, Ptr::new(form_id_map), 0x0084_73c0);
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    delete_with(e, Ptr::new(worldspace_map), 0x0084_73c0);
    let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    delete_with(e, Ptr::new(references_map), 0x0084_73f0);
    let sub_buffers_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP));
    delete_with(e, Ptr::new(sub_buffers_map), 0x0084_7420);
    let changed_id_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    delete_virtual(e, Ptr::new(changed_id_map));
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    delete_with(e, Ptr::new(history), 0x0084_7450);
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    delete_virtual(e, Ptr::new(reconstruct));
    e.call(
        PACKAGE_LOCATION_MAP_DESTRUCT,
        &args![this.byte_add(GAME_PACKAGE_LOCATION_MAP)],
    );
    e.call(
        FORM_BUFFER_ARRAY_DESTRUCT,
        &args![this.byte_add(GAME_FORM_BUFFER_ARRAY)],
    );
}

// Typed from 008473c0
/// Scalar deleting destructor of `BGSSaveLoadFormIDMap`: runs the body `00846be0`, then deletes
/// the block when `flags & 1`. Returns `this`.
pub fn fn_008473c0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, FORM_ID_MAP_DESTRUCT)
}

// Typed from 008473f0
/// Scalar deleting destructor of `BGSSaveLoadReferencesMap`: body `00852ae0`, then delete when
/// `flags & 1`. Returns `this`.
pub fn fn_008473f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, REFERENCES_MAP_DESTRUCT)
}

// Typed from 00847420
/// Scalar deleting destructor of the queued sub buffers map: body `00865220`, then delete when
/// `flags & 1`. Returns `this`.
pub fn fn_00847420(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, QUEUED_SUB_BUFFERS_MAP_DESTRUCT)
}

// Typed from 00847450
/// Scalar deleting destructor of `BGSSaveLoadHistory`: body `0084df30`, then delete when
/// `flags & 1`. Returns `this`.
pub fn fn_00847450(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, HISTORY_DESTRUCT)
}

// Typed from 00847480
/// `BGSSaveLoadGame::Create` (Xbox PDB): allocates and constructs the game object (null when the
/// allocation fails), stores it in `[0x011ddf38]`, and runs the follow-up initializer `008535e0`.
pub fn bgssaveloadgame_create(e: &mut Engine) {
    let game = new_and_construct(e, 0x24c, 0x0084_6f30, &[]);
    e.set_global(SAVE_LOAD_GAME, game.addr());
    e.call(GAME_CREATE_FOLLOW_UP, &args![]);
}

// Typed from 00847500
/// Deletes the game object in `[0x011ddf38]` through its scalar deleting destructor
/// (`00847540`) and clears the global.
pub fn fn_00847500(e: &mut Engine) {
    let game: Ptr = Ptr::new(e.global::<u32>(SAVE_LOAD_GAME));
    if !game.is_null() {
        fn_00847540(e, game, 1);
    }
    e.set_global(SAVE_LOAD_GAME, 0u32);
}

// Typed from 00847540
/// Scalar deleting destructor of `BGSSaveLoadGame`: runs `008471f0`, then deletes the block when
/// `flags & 1`. Returns `this`.
pub fn fn_00847540(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_008471f0(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00847570
/// `BGSSaveLoadGame::GetCurrentMinorVersion` (Xbox PDB): the minor version of the save being
/// loaded.
pub fn bgssaveloadgame_get_current_minor_version(e: &mut Engine, this: Ptr) -> u8 {
    e.mem
        .u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION))
}

// Typed from 00847590
/// `BGSSaveLoadGame::SavePluginList` (Xbox PDB): writes the number of compiled files (one byte)
/// and each file's name to `file` through a `BGSSaveGameBuffer`.
pub fn bgssaveloadgame_save_plugin_list(e: &mut Engine, _this: Ptr, file: Ptr) {
    let buffer = e.mem.alloc(0x14);
    e.call(SAVE_GAME_BUFFER_CONSTRUCT, &args![buffer]);
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let count = e
        .call(DATA_HANDLER_COMPILED_FILE_COUNT, &args![data_handler])
        .u8();
    let count_slot = e.mem.alloc(4);
    e.mem.set_u8(count_slot, count);
    e.call(
        SAVE_GAME_BUFFER_SAVE_BYTES,
        &args![buffer, count_slot, 1u32, 0u32],
    );
    for index in 0..u32::from(count) {
        let compiled = e
            .call(DATA_HANDLER_GET_COMPILED_FILE, &args![data_handler, index])
            .u32();
        let name = e.call(COMPILED_FILE_NAME, &args![compiled]).u32();
        e.call(SAVE_GAME_BUFFER_SAVE_STRING, &args![buffer, name, 0u32]);
    }
    e.call(SAVE_GAME_BUFFER_SAVE, &args![buffer, file]);
    e.call(SAVE_GAME_BUFFER_DESTRUCT, &args![buffer]);
    e.mem.free(count_slot);
    e.mem.free(buffer);
}

// Typed from 00847660
/// `BGSSaveLoadGame::LoadPluginList` (Xbox PDB): reads the plugin names of the save and matches
/// each, ignoring case, against the compiled files. It fills `cFileIndexArray` (save index to
/// loaded index, `0xff` for a missing plugin, which also gets a warning) and
/// `cReverseFileIndexArray`; both arrays are reset to `0xff` first. Returns false when any plugin
/// is missing.
pub fn bgssaveloadgame_load_plugin_list(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let loaded_count = u32::from(
        e.call(DATA_HANDLER_COMPILED_FILE_COUNT, &args![data_handler])
            .u8(),
    );
    let buffer = e.mem.alloc(0x10);
    e.call(LOAD_GAME_BUFFER_CONSTRUCT, &args![buffer]);
    e.call(LOAD_GAME_BUFFER_LOAD, &args![buffer, file]);
    let mut all_found = true;
    e.call(
        MEMORY_SET,
        &args![this.byte_add(GAME_FILE_INDEX_ARRAY), 0xffu32, 0xffu32],
    );
    e.call(
        MEMORY_SET,
        &args![
            this.byte_add(GAME_REVERSE_FILE_INDEX_ARRAY),
            0xffu32,
            0xffu32
        ],
    );
    let count_slot = e.mem.alloc(4);
    e.mem.set_u8(count_slot, 0);
    e.call(
        LOAD_GAME_BUFFER_LOAD_BYTES,
        &args![buffer, count_slot, 1u32],
    );
    let saved_count = u32::from(e.mem.u8(count_slot));
    let name = e.mem.alloc(0x108);
    for saved_index in 0..saved_count {
        e.call(LOAD_GAME_BUFFER_LOAD_STRING, &args![buffer, name]);
        let mut found = false;
        for loaded_index in 0..loaded_count {
            let compiled = e
                .call(
                    DATA_HANDLER_GET_COMPILED_FILE,
                    &args![data_handler, loaded_index],
                )
                .u32();
            let compiled_name = e.call(COMPILED_FILE_NAME, &args![compiled]).u32();
            let different = e
                .call(STRING_COMPARE_IGNORE_CASE, &args![name, compiled_name])
                .u32();
            if different == 0 {
                e.mem.set_u8(
                    this.addr()
                        .wrapping_add(GAME_FILE_INDEX_ARRAY + saved_index),
                    low_byte(loaded_index),
                );
                e.mem.set_u8(
                    this.addr()
                        .wrapping_add(GAME_REVERSE_FILE_INDEX_ARRAY + loaded_index),
                    low_byte(saved_index),
                );
                found = true;
                break;
            }
        }
        if !found {
            all_found = false;
            e.mem.set_u8(
                this.addr()
                    .wrapping_add(GAME_FILE_INDEX_ARRAY + saved_index),
                0xff,
            );
            e.call(SAVE_GAME_WARNING, &args![MISSING_PLUGIN_WARNING, name]);
        }
    }
    e.call(LOAD_GAME_BUFFER_DESTRUCT, &args![buffer]);
    e.mem.free(name);
    e.mem.free(count_slot);
    e.mem.free(buffer);
    all_found
}

// Typed from 00847850
/// `BGSSaveLoadGame::SaveGame` (Xbox PDB): writes the body of the save to `file`.
///
/// Order of the file: the minor version byte, the plugin list, the 0x6e byte header (cleared,
/// written here, rewritten at the end), the first global block, every changed form (an unloaded
/// form through its `BGSUnloadedFormBuffer`, a loaded one through a `BGSSaveFormBuffer`; a form
/// whose changes are all already known is skipped), the second global block, the two form id maps
/// and the history. The header then records the positions and the number of forms. The saving
/// flag (`00847d00`) is held for the duration.
pub fn bgssaveloadgame_save_game(e: &mut Engine, this: Ptr, file: Ptr) {
    e.call(GAME_SET_SAVING_FLAG, &args![this, 1u32]);
    let name = e.mem.alloc(0x104);
    let version = e.mem.alloc(0x104);
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let file_name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
    e.call(MANAGER_COPY_FILE_NAME, &args![manager, file_name, name]);
    e.call(MANAGER_GET_VERSION_INFO, &args![manager, version, 0x104u32]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, SAVING_NOTE, name, version],
    );
    let minor_version = e.call(MANAGER_GET_MINOR_VERSION, &args![manager]).u8();
    let minor_slot = e.mem.alloc(4);
    e.mem.set_u8(minor_slot, minor_version);
    e.call(SAVE_DATA_TO_FILE, &args![file, minor_slot, 1u32]);
    bgssaveloadgame_save_plugin_list(e, this, file);
    let header_position = e.call(FILE_GET_POSITION, &args![file]).u32();
    let header: Ptr = Ptr::new(e.mem.alloc(0x6e));
    fn_00847d50(e, header);
    e.call(FILE_WRITE, &args![file, header, 0x6eu32]);
    let forms_position = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.mem.set_u32(
        header.addr().wrapping_add(HEADER_FORMS_POSITION),
        forms_position,
    );
    let first_block = fn_00847d70(e, file);
    e.mem.set_u32(header.addr().wrapping_add(0x14), first_block);
    let after_first_block = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.mem
        .set_u32(header.addr().wrapping_add(0x0c), after_first_block);

    let buffer = e.mem.alloc(0x24);
    e.call(SAVE_FORM_BUFFER_CONSTRUCT, &args![buffer]);
    let position_slot = e.mem.alloc(4);
    let key_slot = e.mem.alloc(4);
    let value_slot = e.mem.alloc(4);
    let word_slot = e.mem.alloc(4);
    let old_flags_slot = e.mem.alloc(4);
    let known_flags_slot = e.mem.alloc(4);
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let first = e.call(MAP_FIRST_POSITION, &args![map]).u32();
    e.mem.set_u32(position_slot, first);
    while e.mem.u32(position_slot) != 0 {
        e.mem.set_u32(key_slot, 0);
        e.mem.set_u32(value_slot, 0);
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(MAP_NEXT, &args![map, position_slot, key_slot, value_slot]);
        let key = e.mem.u32(key_slot);
        let value = e.mem.u32(value_slot);

        // An entry with a stored buffer is an unloaded form.
        if read_word(e, value.wrapping_add(4)) != 0 {
            let flags = e.mem.u32(value);
            e.call(
                UNLOADED_FORM_BUFFER_SAVE,
                &args![value.wrapping_add(4), file, key, flags],
            );
            let count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
            e.mem
                .set_u32(header.addr().wrapping_add(HEADER_FORM_COUNT), count + 1);
            continue;
        }

        let form = e.call(LOOKUP_FORM, &args![key]).u32();
        if form == 0 {
            let flags = read_word(e, value);
            e.call(
                SAVE_GAME_WARNING,
                &args![SAVE_FORM_MISSING_WARNING, key, flags],
            );
            continue;
        }

        e.call(SAVE_FORM_BUFFER_RESET, &args![buffer]);
        let minor = e.call(MANAGER_GET_MINOR_VERSION, &args![manager]).u32();
        let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
        let flags = e.mem.u32(value);
        e.call(
            SAVE_FORM_BUFFER_SET_HEADER,
            &args![buffer, key, flags, form_type, minor],
        );
        e.call(SAVE_FORM_BUFFER_SET_FORM, &args![buffer, form]);
        e.vcall(form, FORM_SLOT_CHECK_SAVE_GAME, &args![buffer]);

        let value_flags = read_word(e, value);
        let header_flags = e
            .call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, word_slot])
            .u32();
        fn_00847cd0(
            e,
            Ptr::new(header_flags),
            Ptr::new(old_flags_slot),
            value_flags,
        );
        if read_word(e, old_flags_slot) != 0 {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            let flags = e.mem.u32(old_flags_slot);
            e.call(CHANGES_MAP_ADD_FLAGS, &args![map, key, flags]);
        }

        let header_flags = e
            .call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, word_slot])
            .u32();
        let header_flags = read_word(e, header_flags);
        fn_00847cd0(e, Ptr::new(value), Ptr::new(known_flags_slot), header_flags);
        if read_word(e, known_flags_slot) != 0 {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            let flags = e.mem.u32(known_flags_slot);
            let known = e
                .call(CHANGES_MAP_CLEAR_FLAGS, &args![map, key, flags])
                .bool();
            if known {
                continue;
            }
        }

        let flags = e.mem.u32(value);
        e.call(SAVE_INITIAL_DATA, &args![buffer, form, flags]);
        e.vcall(form, FORM_SLOT_SAVE, &args![buffer]);
        e.call(SAVE_FORM_BUFFER_SAVE, &args![buffer, file]);
        let count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
        e.mem
            .set_u32(header.addr().wrapping_add(HEADER_FORM_COUNT), count + 1);
    }

    let before_second_block = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.mem
        .set_u32(header.addr().wrapping_add(0x10), before_second_block);
    let second_block = fn_00847d90(e, file);
    e.mem
        .set_u32(header.addr().wrapping_add(0x18), second_block);
    let maps_position = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.mem.set_u32(header.addr(), maps_position);
    let form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    e.call(FORM_ID_MAP_SAVE, &args![form_id_map, file]);
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    e.call(FORM_ID_MAP_SAVE, &args![worldspace_map, file]);
    let after_maps = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.mem.set_u32(header.addr().wrapping_add(0x04), after_maps);
    // The seam here (`0x00847C45`, ADR-0016): the script extender writes its co-save (xNVSE's
    // `SaveGameHook`); words: the save's name.
    e.site(0x0084_7c45, &[name]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, FINISHED_SAVING_NOTE, name],
    );
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(HISTORY_SAVE, &args![history, file]);
    e.call(FILE_SEEK_SET, &args![file, header_position]);
    e.call(FILE_WRITE, &args![file, header, 0x6eu32]);
    e.call(GAME_SET_SAVING_FLAG, &args![this, 0u32]);
    e.call(SAVE_FORM_BUFFER_DESTRUCT, &args![buffer]);

    for block in [
        known_flags_slot,
        old_flags_slot,
        word_slot,
        value_slot,
        key_slot,
        position_slot,
        buffer,
        header.addr(),
        minor_slot,
        version,
        name,
    ] {
        e.mem.free(block);
    }
}

// Typed from 00847cd0
/// Builds in `out` the flags of `*this` without the bits of `mask`:
/// `008c71b0(out, ~mask & *this)`. Returns `out`.
pub fn fn_00847cd0(e: &mut Engine, this: Ptr, out: Ptr, mask: u32) -> Ptr {
    let flags = !mask & e.mem.u32(this.addr());
    e.call(CHANGE_FLAGS_STORE, &args![out, flags]);
    out
}

// Typed from 00847d50
/// Clears the 0x6e byte save body header at `this` (`memset(this, 0, 0x6e)`) and returns it.
pub fn fn_00847d50(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MEMORY_SET, &args![this, 0u32, 0x6eu32]);
    this
}

// Typed from 00847d70
/// Saves the first block of global data: `0084bb50(file, 0, 0xc)` (cdecl). Returns what it
/// returns.
pub fn fn_00847d70(e: &mut Engine, file: Ptr) -> u32 {
    e.call(SAVE_GLOBAL_DATA, &args![file, 0u32, 0xcu32]).u32()
}

// Typed from 00847d90
/// Saves the second block of global data: `0084bb50(file, 1000, 1001)` (cdecl). Returns what it
/// returns.
pub fn fn_00847d90(e: &mut Engine, file: Ptr) -> u32 {
    e.call(SAVE_GLOBAL_DATA, &args![file, 1000u32, 1001u32])
        .u32()
}

// ---- Loading ---------------------------------------------------------------

// Typed from 00847df0
/// `BGSSaveLoadGame::LoadGame` (Xbox PDB): reads the body of a save from `file`. Returns false
/// when it fails: a plugin of the save is missing and `quiet` is not set (nothing has been touched
/// but the history), or a form fails to load or the load was cancelled during the form pass (then
/// the load flag is cleared and the form buffers are released).
///
/// Order: a new history for the load; the file name and version note; the plugin list; the old
/// history is dropped and the references map reset; the header is read; the form id maps and the
/// history are loaded from the positions in the header; the global data are loaded with a fresh
/// changes map; every form header is read, matched with its live form and given its old change
/// flags (first pass, buffers kept in the form buffer array); the changes are applied
/// (`00848e70`); then the second pass loads each form's data (`0084f330`, then
/// `TESForm::LoadGame`); the trailing global block, the unload pass (`008492b0`) and the closing
/// notes follow.
///
/// The "cell borders in steps" row's `grid_steps_finish` (a helper of engine-fallout-cell, above
/// this crate) has no native call; with the row on, the cells it left pending come up at the next
/// grid update instead.
pub fn bgssaveloadgame_load_game(e: &mut Engine, this: Ptr, file: Ptr, quiet: bool) -> bool {
    engine_core::hitch::one(engine_core::hitch::Count::Loads);
    engine_core::draw_thread::save_or_load(e, 0x0084_7df0);
    let name = e.mem.alloc(0x104);
    let version = e.mem.alloc(0x104);
    let save_name = e.mem.alloc(0x104);
    let header: Ptr = Ptr::new(e.mem.alloc(0x6e));
    let slots = e.mem.alloc(0x40);
    let result = load_game_body(
        e, this, file, quiet, name, version, save_name, header, slots,
    );
    for block in [slots, header.addr(), save_name, version, name] {
        e.mem.free(block);
    }
    // The seam here (`0x00848C91`, ADR-0016): the epilogue every return passes, where the script
    // extender learns how the load went (xNVSE's `FinishLoadGameHook`); word: the result.
    e.site(0x0084_8c91, &[u32::from(result)]);
    result
}

/// The body of [`bgssaveloadgame_load_game`], with its stack locals passed in (`slots` is a
/// scratch block of 16 words).
#[allow(clippy::too_many_arguments)]
fn load_game_body(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    quiet: bool,
    name: u32,
    version: u32,
    save_name: u32,
    header: Ptr,
    slots: u32,
) -> bool {
    // Scratch words of the frame.
    let header_flags_slot = slots;
    let old_flags_slot = slots + 4;
    let new_flags_slot = slots + 8;
    let combined_flags_slot = slots + 12;
    let buffer_flags_slot = slots + 16;
    let form_slot = slots + 20;
    let unloaded_buffer_slot = slots + 24;
    let zero_slot = slots + 28;
    let buffer_slot = slots + 32;
    let array = this.byte_add(GAME_FORM_BUFFER_ARRAY);
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let player = e.global::<u32>(PLAYER);

    let previous_history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let file_name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
    e.call(MANAGER_COPY_FILE_NAME, &args![manager, file_name, name]);
    e.call(MANAGER_GET_VERSION_INFO, &args![manager, version, 0x104u32]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, LOADING_NOTE, name, version],
    );
    e.call(
        LOAD_DATA_FROM_FILE,
        &args![file, this.byte_add(GAME_CURRENT_MINOR_VERSION), 1u32],
    );
    let plugins_found = bgssaveloadgame_load_plugin_list(e, this, file);
    if !plugins_found && !quiet {
        let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
        if history != 0 {
            fn_00847450(e, Ptr::new(history), 1);
        }
        e.mem
            .set_u32(this.addr().wrapping_add(GAME_HISTORY), previous_history);
        e.mem
            .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
        fn_00848e40(e, 1);
        return false;
    }

    if previous_history != 0 {
        fn_00847450(e, Ptr::new(previous_history), 1);
    }
    let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    e.call(REFERENCES_MAP_RESET, &args![references_map]);
    // The seam after this call (`0x00847FD9`, ADR-0016): the script extender's pre-load (xNVSE's
    // `PreLoadGameHook`); words: the save's name.
    e.site(0x0084_7fd9, &[name]);
    e.call(MANAGER_START_LOAD, &args![manager]);
    let io_manager = e.global::<u32>(IO_MANAGER);
    e.call(IO_MANAGER_PAUSE, &args![io_manager]);
    fn_00848ca0(e, this, true);
    fn_00848e10(e, Ptr::new(player));
    fn_00847d50(e, header);
    e.call(FILE_READ, &args![file, header, 0x6eu32]);
    let forms_position = e.call(FILE_GET_POSITION, &args![file]).u32();
    let maps_position = e.mem.u32(header.addr());
    e.call(FILE_SEEK_SET, &args![file, maps_position]);

    let previous_form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    let form_id_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[0x13af]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_FORM_ID_MAP),
        form_id_map.addr(),
    );
    e.call(FORM_ID_MAP_LOAD, &args![form_id_map, file]);
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    e.call(FORM_ID_MAP_LOAD, &args![worldspace_map, file]);
    let previous_history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(HISTORY_LOAD, &args![history, file]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(HISTORY_ADD_HISTORY, &args![history, previous_history]);
    if previous_history != 0 {
        fn_00847450(e, Ptr::new(previous_history), 1);
    }

    e.call(FILE_SEEK_SET, &args![file, forms_position]);
    // The old changes map is parked at +4 while a new one is built; the new one stays current
    // only for the two global loads below.
    let current_map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), current_map);
    let new_map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), new_map.addr());
    e.call(GLOBAL_DATA_RESET, &args![0u32]);
    fn_00848df0(e, Ptr::new(data_handler), 1);
    let first_block = e.mem.u32(header.addr().wrapping_add(0x14));
    e.call(LOAD_GLOBAL_BLOCK, &args![file, first_block]);
    let old_map = e.mem.u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), old_map);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), 0);

    let before_forms_position = e.call(FILE_GET_POSITION, &args![file]).u32();
    e.call(ARRAY_CLEAR, &args![array, 0u32]);
    let form_count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
    e.call(ARRAY_SET_RESERVED_SIZE, &args![array, form_count]);
    e.call(GAME_SET_FLAG_ONE, &args![this, 0u32]);

    // First pass: read every form header and match it with the live form.
    let mut index = 0u32;
    while index < e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT)) {
        let buffer = new_and_construct(e, 0x30, LOAD_FORM_BUFFER_CONSTRUCT, &[]);
        e.mem.set_u32(buffer_slot, buffer.addr());
        e.call(LOAD_FORM_BUFFER_LOAD_HEADER, &args![buffer, file]);
        let saved_type = e.call(LOAD_FORM_BUFFER_HEADER_TYPE, &args![buffer]).u32();
        let form_id = e.call(BUFFER_FORM_ID, &args![buffer]).u32();
        e.call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, header_flags_slot]);
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(CHANGES_MAP_GET_FLAGS, &args![map, old_flags_slot, form_id]);
        e.call(
            CHANGES_MAP_GET_FLAGS,
            &args![new_map, new_flags_slot, form_id],
        );
        if read_word(e, new_flags_slot) != 0 {
            let flags = read_word(e, new_flags_slot);
            e.call(CHANGE_FLAGS_OR, &args![old_flags_slot, flags]);
            e.call(CHANGES_MAP_REMOVE, &args![new_map, form_id]);
        }
        let header_flags = e.mem.u32(header_flags_slot);
        e.call(
            CHANGES_MAP_SET_FLAGS,
            &args![new_map, form_id, header_flags],
        );
        let old_flags = e.mem.u32(old_flags_slot);
        e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, old_flags]);
        let form = e.call(LOOKUP_FORM, &args![form_id]).u32();
        e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, form]);
        let initial_size = e
            .call(
                GAME_CHECK_INITIAL_DATA,
                &args![this, file, buffer, previous_form_id_map],
            )
            .u32();
        e.call(
            LOAD_FORM_BUFFER_SKIP_DATA,
            &args![buffer, file, initial_size],
        );
        let form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
        e.mem.set_u32(form_slot, form);
        let flags_ptr = e
            .call(
                LOAD_FORM_BUFFER_OLD_FLAGS,
                &args![buffer, buffer_flags_slot],
            )
            .u32();
        let old_flags = e.mem.u32(flags_ptr);
        e.mem.set_u32(old_flags_slot, old_flags);

        let mut remove_changes = false;
        if form == 0 {
            remove_changes = true;
        } else {
            let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
            let mismatch = form_type != saved_type
                || (e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
                    && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0);
            if mismatch {
                if e.call(IS_DYNAMIC_FORM_ID, &args![data_handler, form_id])
                    .bool()
                {
                    bgssaveloadgame_clear_form(e, this, Ptr::new(form));
                    e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, 0u32]);
                    let none = change_flags(e, 0);
                    e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, none]);
                    remove_changes = true;
                } else {
                    if e.call(FORM_GET_TYPE, &args![form]).u32() != saved_type {
                        warn_type_mismatch(
                            e,
                            FORM_TYPE_MISMATCH_WARNING,
                            form,
                            form_id,
                            saved_type,
                        );
                    }
                    fn_00848d90(e, buffer, true);
                }
            } else {
                e.vcall(form, FORM_SLOT_REVERT, &args![buffer]);
                let old_flags = e.mem.u32(old_flags_slot);
                let header_flags = e.mem.u32(header_flags_slot);
                e.call(
                    COMBINE_CHANGE_FLAGS,
                    &args![
                        combined_flags_slot,
                        old_flags,
                        header_flags,
                        saved_type,
                        1u32
                    ],
                );
                if read_word(e, combined_flags_slot) != 0 {
                    e.mem.set_u32(form_slot, form);
                    let combined = e.mem.u32(combined_flags_slot);
                    let handled = e
                        .call(
                            HANDLE_UNREVERTIBLE_CHANGES,
                            &args![this, form_slot, combined, 0u32],
                        )
                        .bool();
                    if !handled {
                        let reconstruct =
                            e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                        let form = e.mem.u32(form_slot);
                        e.call(RECONSTRUCT_ADD_FORM, &args![reconstruct, form, 0u32]);
                        e.call(LOAD_FORM_BUFFER_SET_LOADED, &args![buffer, 1u32]);
                    }
                }
                remove_changes = true;
            }
        }
        if remove_changes {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            e.call(CHANGES_MAP_REMOVE, &args![map, form_id]);
        }
        e.call(ARRAY_ADD, &args![array, buffer_slot]);
        index += 1;
    }

    fn_00848e70(e, this, new_map, Ptr::new(previous_form_id_map));
    e.call(AFTER_LOAD_FINISH, &args![]);
    if previous_form_id_map != 0 {
        fn_008473c0(e, Ptr::new(previous_form_id_map), 1);
    }
    fn_00848df0(e, Ptr::new(data_handler), 0);
    e.call(GAME_AFTER_LOAD_PASS, &args![this]);
    e.call(FILE_SEEK_SET, &args![file, before_forms_position]);

    // Second pass: load the data of every form.
    let mut index = 0u32;
    while index < e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT)) {
        let element = e.call(ARRAY_ELEMENT_ADDRESS, &args![array, index]).u32();
        let buffer = Ptr::new(e.mem.u32(element));
        if fn_00848dd0(e, buffer) {
            let form_id = e.call(BUFFER_FORM_ID, &args![buffer]).u32();
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            e.call(CHANGES_MAP_REMOVE, &args![map, form_id]);
            e.call(LOAD_FORM_BUFFER_LOAD_HEADER, &args![buffer, file]);
            e.call(LOAD_FORM_BUFFER_SKIP_DATA, &args![buffer, file, 0u32]);
            drop_form_buffer(e, array, index, buffer, zero_slot);
            index += 1;
            continue;
        }
        let form_id = e.call(BUFFER_FORM_ID, &args![buffer]).u32();
        let form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
        if form == 0 {
            e.call(UNLOADED_FORM_BUFFER_CONSTRUCT, &args![unloaded_buffer_slot]);
            e.call(
                UNLOADED_FORM_BUFFER_LOAD,
                &args![unloaded_buffer_slot, file],
            );
            let word_ptr = e
                .call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, header_flags_slot])
                .u32();
            let header_flags = e.mem.u32(word_ptr);
            let unloaded = e.mem.u32(unloaded_buffer_slot);
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            e.call(
                CHANGES_MAP_STORE_BUFFER,
                &args![map, form_id, header_flags, unloaded],
            );
        } else {
            e.call(LOAD_FORM_BUFFER_LOAD_HEADER, &args![buffer, file]);
            let saved_type = e.call(LOAD_FORM_BUFFER_HEADER_TYPE, &args![buffer]).u32();
            let mut skip = false;
            if e.call(FORM_GET_TYPE, &args![form]).u32() != saved_type {
                warn_type_mismatch(e, FORM_TYPE_MISMATCH_WARNING, form, form_id, saved_type);
                skip = true;
            } else if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
                && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0
            {
                skip = true;
            }
            if skip {
                let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
                e.call(CHANGES_MAP_REMOVE, &args![map, form_id]);
                e.call(LOAD_FORM_BUFFER_SKIP_DATA, &args![buffer, file, 0u32]);
                drop_form_buffer(e, array, index, buffer, zero_slot);
                index += 1;
                continue;
            }
            let loaded = e
                .call(LOAD_FORM_BUFFER_LOAD_DATA, &args![buffer, file])
                .i32();
            if loaded < 0 || fn_00848cf0(e, this) {
                e.call(LOAD_FORM_BUFFER_SKIP_DATA, &args![buffer, file, 0u32]);
                drop_form_buffer(e, array, index, buffer, zero_slot);
                e.call(ARRAY_CLEAR, &args![array, 1u32]);
                e.vcall(player, PLAYER_SLOT_RESET, &args![0u32]);
                e.call(GAME_SET_FLAG_ONE, &args![this, 1u32]);
                fn_00848ca0(e, this, false);
                return false;
            }
            let word_ptr = e
                .call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, header_flags_slot])
                .u32();
            let header_flags = e.mem.u32(word_ptr);
            e.call(LOAD_INITIAL_DATA, &args![buffer, form, header_flags]);
            let loaded_form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
            if loaded_form != 0 && !fn_00848cf0(e, this) {
                e.call(FORM_MARK_LOADED, &args![form, 1u32]);
                e.vcall(form, FORM_SLOT_LOAD, &args![buffer]);
            }
        }
        bgsloadgamebuffer_delete_buffer(e, buffer);
        index += 1;
    }

    let trailer_offset = e.mem.u32(header.addr().wrapping_add(0x20));
    e.call(FILE_SEEK_CURRENT, &args![file, trailer_offset]);
    fn_00848d10(e);
    // By address: the half-loaded actor row (crates/host) wraps the second pass.
    e.call(0x0084_92b0, &args![this, 1u32]);
    fn_00848d30(e);
    let second_block = e.mem.u32(header.addr().wrapping_add(0x18));
    e.call(LOAD_GLOBAL_BLOCK, &args![file, second_block]);
    e.mem
        .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
    e.call(MANAGER_BUILD_SAVE_NAME, &args![save_name]);
    e.call(BSSTRING_SET, &args![manager + 0x30, save_name, 0u32]);
    // The seam here (`0x00848C3C`, ADR-0016): the script extender's load callbacks (xNVSE's
    // `LoadGameHook`); words: the save's name.
    e.site(0x0084_8c3c, &[name]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, FINISHED_LOADING_NOTE, name],
    );
    e.call(GAME_SET_FLAG_ONE, &args![this, 1u32]);
    e.call(CALENDAR_MARK_STALE, &args![CALENDAR]);
    fn_00848ca0(e, this, false);
    true
}

// ---- The load's flags, buffers and change passes ---------------------------

// Typed from 00848ca0
/// Sets (`on`) or clears bit 1 (mask 2) of `[+0x244]`: the load is running.
pub fn fn_00848ca0(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 2, on);
}

// Typed from 00848cf0
/// Tests bit 7 (mask 0x80) of `[+0x244]`.
pub fn fn_00848cf0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(GAME_GLOBAL_FLAGS)) & 0x80 != 0
}

// Typed from 00848d10
/// Runs the global data loader `0084bfb0(0, 0xc)` (cdecl).
pub fn fn_00848d10(e: &mut Engine) {
    e.call(LOAD_GLOBAL_DATA_A, &args![0u32, 0xcu32]);
}

// Typed from 00848d30
/// Runs the global data loader `0084c110(0, 0xc)` (cdecl).
pub fn fn_00848d30(e: &mut Engine) {
    e.call(LOAD_GLOBAL_DATA_B, &args![0u32, 0xcu32]);
}

// Typed from 00848d50
/// `BGSLoadGameBuffer::DeleteBuffer` (Xbox PDB): frees the data block and clears the pointer,
/// the size and the position.
pub fn bgsloadgamebuffer_delete_buffer(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_DATA));
    e.call(OPERATOR_DELETE, &args![data]);
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_DATA), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_SIZE), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_POSITION), 0);
}

// Typed from 00848d90
/// Sets (`on`) or clears bit 0 (mask 1) of a `BGSLoadFormBuffer`'s `iFlags`: the form is to be
/// skipped in the second pass.
pub fn fn_00848d90(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 1, on);
}

// Typed from 00848dd0
/// Tests bit 0 (mask 1) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00848dd0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS)) & 1 != 0
}

// Typed from 00848df0
/// Sets the byte at +0x621 of the data handler (`bDontRemoveIDs`).
pub fn fn_00848df0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(
        this.addr().wrapping_add(DATA_HANDLER_DONT_REMOVE_IDS),
        value,
    );
}

// Typed from 00848e10
/// Clears the word at +0xd68 of the player and the list at its +0x5fc (`00470470`).
pub fn fn_00848e10(e: &mut Engine, player: Ptr) {
    e.mem.set_u32(player.addr().wrapping_add(0xd68), 0);
    e.call(LIST_CLEAR, &args![player.byte_add(0x5fc)]);
}

// Typed from 00848e40
/// When the object at `[0x011daac0]` exists, forwards `(0x20000000, value)` to `0075f6f0` on it.
pub fn fn_00848e40(e: &mut Engine, value: u8) {
    let object = e.global::<u32>(MENU_OBJECT);
    if object != 0 {
        e.call(
            MENU_OBJECT_FORWARD,
            &args![object, 0x2000_0000u32, u32::from(value)],
        );
    }
}

// Typed from 00848e70
/// Applies the changes recorded by a load to the live forms and installs `changes_map` as the
/// current changes map (a new one is made when it is null). For every entry of the current map: a
/// live form with a dynamic id (`>= 0xff000000`) is cleared and its entry removed from
/// `changes_map`; another live form is captured into a temporary `BGSLoadFormBuffer`
/// (`HandleUnrevertibleChanges` and the reconstruct map get a chance), and the entry is added to
/// `changes_map` when `00840f70` says so. An entry without a live form and with a stored buffer
/// of kind 6 (when `form_id_map` is given, it is swapped in as `pFormIDMap` meanwhile) adds the
/// reference to the reconstruct map when its original cell is loaded. Afterwards both reconstruct
/// steps run, the old current map is deleted (virtual destructor) and `changes_map` takes its
/// place.
pub fn fn_00848e70(e: &mut Engine, this: Ptr, changes_map: Ptr, form_id_map: Ptr) {
    let mut map = changes_map;
    if map.is_null() {
        map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    }
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let world = e.global::<u32>(WORLD);
    let slots = e.mem.alloc(0x40);
    let position_slot = slots;
    let key_slot = slots + 4;
    let value_slot = slots + 8;
    let form_slot = slots + 12;
    let flags_slot = slots + 16;
    let entry_word_slot = slots + 20;
    let entry_out_slot = slots + 24;
    let cell_slot = slots + 28;
    let place_slot = slots + 32;
    let initial_data = e.mem.alloc(0x30);
    let buffer = e.mem.alloc(0x30);

    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let first = e.call(MAP_FIRST_POSITION, &args![current]).u32();
    e.mem.set_u32(position_slot, first);
    while e.mem.u32(position_slot) != 0 {
        e.mem.set_u32(key_slot, 0);
        e.mem.set_u32(value_slot, 0);
        let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(
            MAP_NEXT,
            &args![current, position_slot, key_slot, value_slot],
        );
        let key = e.mem.u32(key_slot);
        let value = e.mem.u32(value_slot);
        let form = e.call(LOOKUP_FORM, &args![key]).u32();
        e.mem.set_u32(form_slot, form);
        if form != 0 {
            if e.call(IS_DYNAMIC_FORM_ID, &args![data_handler, key]).bool() {
                bgssaveloadgame_clear_form(e, this, Ptr::new(form));
                e.call(CHANGES_MAP_REMOVE, &args![map, key]);
                continue;
            }
            e.call(LOAD_FORM_BUFFER_CONSTRUCT, &args![buffer]);
            e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, form]);
            let stored_flags = e.mem.u32(value);
            e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, stored_flags]);
            fn_00849240(e, Ptr::new(buffer), true);
            e.vcall(form, FORM_SLOT_REVERT, &args![buffer]);
            let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
            let none = change_flags(e, 0);
            let stored_flags = e.mem.u32(value);
            e.call(
                COMBINE_CHANGE_FLAGS,
                &args![flags_slot, stored_flags, none, form_type, 0u32],
            );
            if read_word(e, flags_slot) != 0 {
                let flags = e.mem.u32(flags_slot);
                let handled = e
                    .call(
                        HANDLE_UNREVERTIBLE_CHANGES,
                        &args![this, form_slot, flags, 1u32],
                    )
                    .bool();
                let form_now = e.mem.u32(form_slot);
                if !handled && form_now != 0 {
                    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                    e.call(RECONSTRUCT_ADD_FORM, &args![reconstruct, form_now, 8u32]);
                }
            }
            let form_now = e.mem.u32(form_slot);
            if form_now != 0 && e.call(ENTRY_TEST, &args![value, form_now]).bool() {
                let stored_flags = e.mem.u32(value);
                e.call(CHANGES_MAP_ADD_FLAGS, &args![map, key, stored_flags]);
            }
            e.call(LOAD_FORM_BUFFER_DESTRUCT, &args![buffer]);
        } else if !form_id_map.is_null() {
            let stored_buffer = e.mem.u32(value.wrapping_add(4));
            e.mem.set_u32(entry_word_slot, stored_buffer);
            if read_word(e, entry_word_slot) != 0 {
                let stored_flags = e.mem.u32(value);
                let inner = fn_00849220(e, Ptr::new(entry_word_slot));
                let kind = e
                    .call(INITIAL_DATA_KIND, &args![key, inner, stored_flags])
                    .u32();
                if kind == 6 {
                    let previous_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
                    e.mem.set_u32(
                        this.addr().wrapping_add(GAME_FORM_ID_MAP),
                        form_id_map.addr(),
                    );
                    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
                    e.call(CHANGES_MAP_GET_ENTRY, &args![current, entry_out_slot, key]);
                    fn_00849280(e, Ptr::new(initial_data));
                    let advanced = e
                        .call(UNLOADED_FORM_BUFFER_ADVANCED, &args![entry_out_slot])
                        .u32();
                    e.call(
                        LOAD_INITIAL_DATA_STRUCT,
                        &args![advanced, kind, initial_data],
                    );
                    e.mem.set_u32(cell_slot, 0);
                    e.mem.set_u32(place_slot, 0);
                    e.call(
                        GET_ORIGINAL_LOCATION,
                        &args![initial_data, cell_slot, place_slot],
                    );
                    let cell = e.mem.u32(cell_slot);
                    if cell != 0
                        && e.call(WORLD_IS_CELL_LOADED, &args![world, cell, 0u32])
                            .bool()
                    {
                        let reconstruct =
                            e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                        e.call(
                            RECONSTRUCT_ADD_REFERENCE,
                            &args![reconstruct, cell, key, 8u32],
                        );
                    }
                    e.mem
                        .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), previous_map);
                }
            }
        }
    }
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    e.call(RECONSTRUCT_FINISH_A, &args![reconstruct]);
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    e.call(RECONSTRUCT_FINISH_B, &args![reconstruct]);
    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    delete_virtual(e, Ptr::new(current));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), map.addr());
    for block in [buffer, initial_data, slots] {
        e.mem.free(block);
    }
}

// Typed from 00849220
/// Reads the pointer at `*this` and calls `00853640` on it (`this` is the address of a stored
/// buffer word); returns what it returns.
pub fn fn_00849220(e: &mut Engine, this: Ptr) -> u32 {
    let inner = e.mem.u32(this.addr());
    e.call(STORED_BUFFER_TYPE, &args![inner]).u32()
}

// Typed from 00849240
/// Sets (`on`) or clears bit 2 (mask 4) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00849240(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 4, on);
}

// Typed from 00849280
/// Runs the identity cast `006815c0` on the members at +0x14 and +0x20 of the 0x30 byte initial
/// data structure and returns `this` (the constructor of that structure, which has nothing else
/// to set up).
pub fn fn_00849280(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x14))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x20))
    );
    this
}

// Typed from 00849540
/// Sets (`on`) or clears bit 3 (mask 8) of `[+0x244]`: the unload pass is running.
pub fn fn_00849540(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 8, on);
}

// Typed from 00849590
/// Tests bit 4 (mask 0x10) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00849590(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS)) & 0x10 != 0
}

// Typed from 008495b0
/// Sets the word at +0x68 of the I/O manager to 5.
pub fn fn_008495b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x68), 5);
}

// Typed from 008495d0
/// `BGSSaveLoadGame::LoadForm` (Xbox PDB): loads one form's data from the buffer stored for its
/// id in the changes map, outside a load (it does nothing while the load flag, mask 2, is set).
/// When the form's type differs from the stored type a warning is logged and the entry removed.
/// Otherwise a load buffer is made from the stored buffer (the entry's stored buffer pointer is
/// cleared), given the entry's change flags as its header change flags, passed to
/// `LoadInitialData` and `TESForm::LoadGame`, then its data freed and added to the form buffer
/// array. The thread flag is lowered while this runs (`004623f0`).
pub fn bgssaveloadgame_load_form(e: &mut Engine, this: Ptr, form: Ptr) {
    if e.call(GAME_LOADING_FLAG_TEST, &args![this]).bool() {
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = e.call(CHANGES_MAP_ENTRY_FOR, &args![map, form_id]).u32();
    if entry == 0 || read_word(e, entry.wrapping_add(4)) == 0 {
        return;
    }
    let stored_type = fn_00849220(e, Ptr::new(entry + 4));
    if e.call(FORM_GET_TYPE, &args![form]).u32() != stored_type {
        warn_type_mismatch(
            e,
            LOAD_ERROR_TYPE_MISMATCH_WARNING,
            form.addr(),
            form_id,
            stored_type,
        );
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(CHANGES_MAP_REMOVE, &args![map, form_id]);
        return;
    }
    let previous_thread_flag = e.call(SET_THREAD_FLAG, &args![this, 0u32]).u8();
    let load_buffer = e
        .call(UNLOADED_FORM_BUFFER_CREATE_LOAD_BUFFER, &args![entry + 4])
        .u32();
    e.call(UNLOADED_FORM_BUFFER_CLEAR, &args![entry + 4]);
    e.call(LOAD_FORM_BUFFER_SET_FORM, &args![load_buffer, form]);
    let header_flags = e.mem.u32(entry);
    e.call(
        LOAD_FORM_BUFFER_SET_HEADER_FLAGS,
        &args![load_buffer, header_flags],
    );
    e.call(FORM_MARK_LOADED, &args![form, 1u32]);
    let header_flags = e.mem.u32(entry);
    e.call(LOAD_INITIAL_DATA, &args![load_buffer, form, header_flags]);
    e.vcall(form.addr(), FORM_SLOT_LOAD, &args![load_buffer]);
    bgsloadgamebuffer_delete_buffer(e, Ptr::new(load_buffer));
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, load_buffer);
    e.call(
        ARRAY_ADD,
        &args![this.byte_add(GAME_FORM_BUFFER_ARRAY), slot],
    );
    e.mem.free(slot);
    e.call(
        SET_THREAD_FLAG,
        &args![this, u32::from(previous_thread_flag)],
    );
}

// Typed from 00849730
/// `BGSSaveLoadGame::UnloadForm` (Xbox PDB): records a form that is being unloaded in the changes
/// map. Skipped while a load runs (mask 2 of `[+0x244]`) unless `force` is set, while the data
/// handler is clearing data (`004226e0`), or when `00849a90` says the form may not be unloaded.
/// An entry that already has a stored buffer logs a warning and stops. Otherwise a
/// `BGSSaveFormBuffer` captures the form (`CheckSaveGame`); when the remaining change flags are
/// all already known (`00845a80`) nothing more is done. Else the initial data is saved
/// (`SaveInitialData`), the form saves itself (`SaveGame`) and the buffer is stored in the entry.
/// For the kinds 5 and 6 the reference is also recorded with its cell (when the cell passes
/// `00425fd0`) in the references map, or with its worldspace, or a warning when it has neither;
/// kind 6 also adds the id to the references map.
///
/// The scope guard `(0x11, 1, file, 0x37e)` brackets the body; the compiler's exception frame is
/// not translated.
pub fn bgssaveloadgame_unload_form(e: &mut Engine, this: Ptr, form: Ptr, force: bool) {
    let guard = e.mem.alloc(8);
    e.call(
        GUARD_CONSTRUCT,
        &args![guard, 0x11u32, 1u32, SOURCE_PATH, 0x37eu32],
    );
    unload_form_body(e, this, form, force);
    e.call(GUARD_DESTRUCT, &args![guard]);
    e.mem.free(guard);
}

/// Whether `UnloadForm` goes on with `form`. JIP LN NVSE's G45 (the row `NV_JIP_GAME_PATCHES`)
/// replaces the call: a temporary form (and a projectile that says so) is not written. The seam
/// is asked with the game and the form and answers the byte. With the word's `FIXES` bit clear:
/// one load, then the exe's call.
#[inline]
fn should_save_unloaded_form(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(answer) = e.site(0x0084_97cd, &[this.addr(), form.addr()]) {
            return low_byte(answer) != 0;
        }
    }
    e.call(GAME_CAN_UNLOAD_FORM, &args![this, form]).bool()
}

/// The body of [`bgssaveloadgame_unload_form`] between the scope guard's construction and
/// destruction.
fn unload_form_body(e: &mut Engine, this: Ptr, form: Ptr, force: bool) {
    if e.call(GAME_LOADING_FLAG_TEST, &args![this]).bool() && !force {
        return;
    }
    let data_handler = e.global::<u32>(DATA_HANDLER);
    if e.call(DATA_HANDLER_GET_CLEARING_DATA, &args![data_handler])
        .bool()
    {
        return;
    }
    if !should_save_unloaded_form(e, this, form) {
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = e.call(CHANGES_MAP_ENTRY_FOR, &args![map, form_id]).u32();
    if entry == 0 {
        return;
    }
    if read_word(e, entry.wrapping_add(4)) != 0 {
        let name = e.vcall(form.addr(), FORM_SLOT_NAME, &args![]).u32();
        e.call(
            SAVE_GAME_WARNING,
            &args![UNLOAD_HAS_BUFFER_WARNING, name, form_id],
        );
        return;
    }
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let buffer = e.mem.alloc(0x24);
    let word_slot = e.mem.alloc(4);
    let flags_slot = e.mem.alloc(4);
    e.call(SAVE_FORM_BUFFER_CONSTRUCT, &args![buffer]);
    let minor = e.call(MANAGER_GET_MINOR_VERSION, &args![manager]).u32();
    let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
    let stored_flags = e.mem.u32(entry);
    e.call(
        SAVE_FORM_BUFFER_SET_HEADER,
        &args![buffer, form_id, stored_flags, form_type, minor],
    );
    e.call(SAVE_FORM_BUFFER_SET_FORM, &args![buffer, form]);
    e.vcall(form.addr(), FORM_SLOT_CHECK_SAVE_GAME, &args![buffer]);
    let header_flags = e
        .call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, word_slot])
        .u32();
    let header_flags = read_word(e, header_flags);
    fn_00847cd0(e, Ptr::new(entry), Ptr::new(flags_slot), header_flags);
    if read_word(e, flags_slot) != 0 {
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        let flags = e.mem.u32(flags_slot);
        if e.call(CHANGES_MAP_CLEAR_FLAGS, &args![map, form_id, flags])
            .bool()
        {
            e.call(SAVE_FORM_BUFFER_DESTRUCT, &args![buffer]);
            e.mem.free(flags_slot);
            e.mem.free(word_slot);
            e.mem.free(buffer);
            return;
        }
    }
    let stored_flags = e.mem.u32(entry);
    let kind = e
        .call(SAVE_INITIAL_DATA, &args![buffer, form, stored_flags])
        .i32();
    e.vcall(form.addr(), FORM_SLOT_SAVE, &args![buffer]);
    e.call(UNLOADED_FORM_BUFFER_RELEASE, &args![entry + 4, buffer]);
    if kind == 5 || kind == 6 {
        let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        let cell = e.call(REFERENCE_PARENT_CELL, &args![form]).u32();
        let world_space = e.call(REFERENCE_WORLD_SPACE, &args![form]).u32();
        if cell != 0 && e.call(CELL_FLAG_ZERO_TEST, &args![cell]).bool() {
            let cell_word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
            fn_00849a70(e, Ptr::new(references_map), cell_word, form_id);
            if kind == 6 {
                fn_00849a50(e, Ptr::new(references_map), form_id);
            }
        } else if world_space != 0 {
            let place = e.vcall(form.addr(), REFERENCE_SLOT_PLACE, &args![]).u32();
            let world_word =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world_space));
            e.call(
                REFERENCES_MAP_ADD_UNLOADED,
                &args![references_map, world_word, form_id, place],
            );
            if kind == 6 {
                fn_00849a50(e, Ptr::new(references_map), form_id);
            }
        } else {
            let name = e.vcall(form.addr(), FORM_SLOT_NAME, &args![]).u32();
            e.call(
                SAVE_GAME_WARNING,
                &args![UNLOAD_NO_PLACE_WARNING, name, form_id],
            );
        }
    }
    e.call(SAVE_FORM_BUFFER_DESTRUCT, &args![buffer]);
    e.mem.free(flags_slot);
    e.mem.free(word_slot);
    e.mem.free(buffer);
}

// Typed from 00849a50
/// `SetAt(this, id, id)` on the references map (`00844700`, the body of
/// `NiTMapBase::SetAt`): maps `id` to itself.
pub fn fn_00849a50(e: &mut Engine, this: Ptr, id: u32) {
    e.call(MAP_SET_AT, &args![this, id, id]);
}

// Typed from 00849a70
/// Runs `00852950` on the member at +0x10 of the references map with `(a, b)` (the engine map
/// names it `PathingLOSMap::Setup`: folded code).
pub fn fn_00849a70(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    e.call(REFERENCES_MAP_SETUP, &args![this.byte_add(0x10), a, b]);
}

// Typed from 00849a90
/// Whether `form` may be unloaded: not when bit 0x4000 of its form flags is set; and a reference
/// for which virtual slot `0x224` is true and slot `0x324` false is kept as well. `this` is not
/// read.
pub fn fn_00849a90(e: &mut Engine, _this: Ptr, form: Ptr) -> bool {
    if e.call(FORM_FLAG_4000_TEST, &args![form]).bool() {
        return false;
    }
    if e.vcall(form.addr(), FORM_SLOT_IS_REFERENCE, &args![])
        .bool()
        && e.vcall(form.addr(), REFERENCE_SLOT_UNLOAD_TEST_A, &args![])
            .bool()
        && !e
            .vcall(form.addr(), REFERENCE_SLOT_UNLOAD_TEST_B, &args![])
            .bool()
    {
        return false;
    }
    true
}

// Typed from 00849b10
/// `BGSSaveLoadGame::LoadCell` (Xbox PDB): unless a load is running, loads the cell's form, then
/// the references the references map holds for that cell: they are collected into a temporary
/// reconstruct map (0x34 bytes, built on the stack), its closing step runs with the thread flag
/// of mask 2 set, and each reference found is loaded with `LoadForm`. The C++ exception frame
/// around the temporary is not translated.
pub fn bgssaveloadgame_load_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    if e.call(GAME_LOADING_FLAG_TEST, &args![this]).bool() {
        return;
    }
    bgssaveloadgame_load_form(e, this, cell);
    e.with_stack(0x34, |e, pending| {
        e.call(RECONSTRUCT_FORMS_CONSTRUCT, &args![pending]);
        let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        e.call(
            REFERENCES_MAP_LOAD_FOR_CELL,
            &args![references, cell, pending],
        );
        fn_00849c00(e, this, true);
        e.call(RECONSTRUCT_FINISH_A, &args![pending]);
        fn_00849c00(e, this, false);
        let count = fn_00849c80(e, pending);
        for index in 0..count {
            let reference = fn_00849ca0(e, pending, index);
            bgssaveloadgame_load_form(e, this, Ptr::new(reference));
        }
        e.call(RECONSTRUCT_DESTRUCT, &args![pending]);
    });
}

// Typed from 00849c00
/// Sets (`on`) or clears bit 1 (mask 2) of the per-thread flag word at +0x294 of the TLS block.
/// `this` is not read.
pub fn fn_00849c00(e: &mut Engine, _this: Ptr, on: bool) {
    let word = e.tls() + THREAD_FLAGS_OFFSET;
    update_flag(e, word, 2, on);
}

// Typed from 00849c80
/// The number of references in a reconstruct map: `00843bb0` on its list at +0x10.
pub fn fn_00849c80(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FORM_LIST_COUNT, &args![this.byte_add(0x10)]).u32()
}

// Typed from 00849ca0
/// The reference at `index` of a reconstruct map: `00843330` on its list at +0x10.
pub fn fn_00849ca0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    e.call(FORM_LIST_ELEMENT, &args![this.byte_add(0x10), index])
        .u32()
}

// Typed from 00849cc0
/// `00849ce0` on the references map (`[+0x10]`).
pub fn fn_00849cc0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    fn_00849ce0(e, Ptr::new(references), id)
}

// Typed from 00849ce0
/// Looks `id` up in a map (`00853130(this, id, &out)`; the out slot is the parameter's own stack
/// slot) and returns whether it is there.
pub fn fn_00849ce0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        e.call(MAP_GET_VALUE, &args![this, id, slot]).bool()
    })
}

// ---- The initial data check ------------------------------------------------

/// The slots of `CheckInitialData`'s stack frame, as offsets into the block the entry point
/// allocates.
const CHECK_HEADER_FLAGS: u32 = 0x00;
const CHECK_OLD_FLAGS: u32 = 0x04;
const CHECK_CELL: u32 = 0x08;
const CHECK_WORLD: u32 = 0x0c;
const CHECK_COMBINED_FLAGS: u32 = 0x10;
const CHECK_ENTRY: u32 = 0x14;
const CHECK_LOCATION_FORM: u32 = 0x18;
const CHECK_POSITION: u32 = 0x20;
const CHECK_ROTATION: u32 = 0x30;
const CHECK_INITIAL_DATA: u32 = 0x40;
const CHECK_SECOND_INITIAL_DATA: u32 = 0x70;

// Typed from 00849d00
/// `BGSSaveLoadGame::CheckInitialData` (Xbox PDB): checks the initial data a saved reference
/// carries against what is loaded. `buffer` is the form's `BGSLoadFormBuffer`, `file` the save
/// file and `id_map` the form id map swapped in while a kind 6 entry is read. Returns what
/// `0084e850` returned for kind 5 and 6 (0 otherwise).
///
/// With the buffer's header kind (`0084e730`) 5 (created) or 6 (moved), the initial data is read
/// and the place it names is found. A form that cannot be the one saved (not a reference for kind
/// 5, another base form) is cleared and detached from the buffer. When the place is loaded or
/// flag 2 of the data is set, a kind 5 reference is created (`0084f8e0`) and handed to the buffer
/// (or the buffer is told to skip it), and a kind 6 reference without a live form is added to the
/// reconstruct map. Otherwise the reference is recorded in the references map, or a warning is
/// issued and the buffer skipped; a form that was loaded for it is removed from its cell and
/// deleted. With any other kind, a kind 6 entry (by the old change flags) with no live form has
/// its stored initial data read and its original place added to the reconstruct map when that
/// cell is loaded; a live reference that is not persistent and whose location is not loaded is
/// deleted.
pub fn bgssaveloadgame_check_initial_data(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    buffer: Ptr,
    id_map: Ptr,
) -> u32 {
    e.with_stack(0xe0, |e, frame| {
        check_initial_data_body(e, this, file, buffer, id_map, frame.addr())
    })
}

fn check_initial_data_body(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    buffer: Ptr,
    id_map: Ptr,
    frame: u32,
) -> u32 {
    let world = e.global::<u32>(WORLD);
    let player = e.global::<u32>(PLAYER);
    let header_flags_slot = frame + CHECK_HEADER_FLAGS;
    let old_flags_slot = frame + CHECK_OLD_FLAGS;
    let cell_slot = frame + CHECK_CELL;
    let world_slot = frame + CHECK_WORLD;
    let init = frame + CHECK_INITIAL_DATA;
    let mut result = 0u32;
    let form_type = e.call(LOAD_FORM_BUFFER_HEADER_TYPE, &args![buffer]).u32();
    e.call(FORM_BUFFER_HEADER_FLAGS, &args![buffer, header_flags_slot]);
    e.call(LOAD_FORM_BUFFER_OLD_FLAGS, &args![buffer, old_flags_slot]);
    let header_flags = e.mem.u32(header_flags_slot);
    let old_flags = e.mem.u32(old_flags_slot);
    let id = e.call(BUFFER_FORM_ID, &args![buffer]).u32();
    let mut form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
    let kind = e
        .call(INITIAL_DATA_KIND, &args![id, form_type, header_flags])
        .u32();
    if kind == 5 || kind == 6 {
        fn_00849280(e, Ptr::new(init));
        result = e
            .call(LOAD_INITIAL_DATA_FROM_FILE, &args![file, kind, init])
            .u32();
        let mut owner = 0u32;
        if form != 0 {
            let mut mismatch = false;
            if !e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool() {
                mismatch = kind == 5;
            } else {
                owner = form;
                if kind == 5 {
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, owner));
                    let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
                    if base_id != e.mem.u32(init.wrapping_add(4)) {
                        mismatch = true;
                    }
                }
            }
            if mismatch {
                bgssaveloadgame_clear_form(e, this, Ptr::new(form));
                e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, 0u32]);
                let none = change_flags(e, 0);
                e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, none]);
                form = 0;
                owner = 0;
            }
        }
        e.mem.set_u32(cell_slot, 0);
        e.mem.set_u32(world_slot, 0);
        e.call(LOCATION_CELL_AND_WORLD, &args![init, cell_slot, world_slot]);
        let cell = e.mem.u32(cell_slot);
        let place_loaded = cell != 0
            && e.call(WORLD_IS_CELL_LOADED, &args![world, cell, 0u32])
                .bool();
        let flag_two = e.mem.u8(init.wrapping_add(0x2c)) & 2 != 0;
        let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
        if place_loaded || flag_two {
            if kind == 5 {
                if form != 0 {
                    let combined = frame + CHECK_COMBINED_FLAGS;
                    e.call(
                        COMBINE_CHANGE_FLAGS,
                        &args![combined, old_flags, header_flags, form_type, 1u32],
                    );
                    if read_word(e, combined) != 0 {
                        bgssaveloadgame_delete_form(e, this, Ptr::new(form));
                        form = 0;
                        let none = change_flags(e, 0);
                        e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, none]);
                    }
                }
                form = e.call(CREATE_REFERENCE, &args![id, init, form]).u32();
                if form != 0 {
                    e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, form]);
                } else {
                    fn_00848d90(e, buffer, true);
                }
            } else if kind == 6 && form == 0 {
                // The slots are not cleared again, so `0084e6a0` starts from the cell and world
                // `0084e610` left in them (it writes nothing for a form that is not a cell or
                // worldspace).
                e.call(GET_ORIGINAL_LOCATION, &args![init, cell_slot, world_slot]);
                let original_cell = e.mem.u32(cell_slot);
                if original_cell != 0 {
                    e.call(
                        RECONSTRUCT_ADD_REFERENCE,
                        &args![reconstruct, original_cell, id, 0u32],
                    );
                } else {
                    let original_world = e.mem.u32(world_slot);
                    let x = e.mem.u32(init.wrapping_add(0xc));
                    let y = e.mem.u32(init.wrapping_add(0x10));
                    e.call(
                        RECONSTRUCT_ADD_REFERENCE_AT,
                        &args![reconstruct, original_world, x, y, id, 0u32],
                    );
                }
                e.call(LOAD_FORM_BUFFER_SET_LOADED, &args![buffer, 1u32]);
                fn_0084a360(e, buffer, true);
            }
            return result;
        }
        // The place is not loaded and the data does not insist on it.
        if owner != 0 && (e.call(REFERENCE_IS_PERSISTENT, &args![owner]).bool() || owner == player)
        {
            return result;
        }
        let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        let first_word = e.mem.u32(init);
        if cell != 0 && e.call(CELL_FLAG_ZERO_TEST, &args![cell]).bool() {
            fn_00849a70(e, Ptr::new(references), first_word, id);
            if kind == 6 {
                fn_00849a50(e, Ptr::new(references), id);
            }
        } else if e.mem.u32(world_slot) != 0 {
            e.call(
                REFERENCES_MAP_ADD_UNLOADED,
                &args![references, first_word, id, init + 0x14],
            );
            if kind == 6 {
                fn_00849a50(e, Ptr::new(references), id);
            }
        } else {
            let name = if kind == 5 { TEXT_CREATED } else { TEXT_MOVED };
            e.call(
                SAVE_GAME_WARNING,
                &args![MISSING_PLACE_WARNING, first_word, name],
            );
            fn_00848d90(e, buffer, true);
        }
        if owner != 0 {
            let parent = e.call(REFERENCE_PARENT_CELL, &args![owner]).u32();
            if parent != 0 {
                let parent = e.call(REFERENCE_PARENT_CELL, &args![owner]).u32();
                e.call(CELL_REMOVE_REFERENCE, &args![parent, owner]);
            }
            bgssaveloadgame_delete_form(e, this, Ptr::new(form));
            e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, 0u32]);
        }
        return result;
    }
    let second_kind = e
        .call(INITIAL_DATA_KIND, &args![id, form_type, old_flags])
        .u32();
    if second_kind != 6 {
        return result;
    }
    if form == 0 {
        let entry_slot = frame + CHECK_ENTRY;
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(CHANGES_MAP_GET_ENTRY, &args![changes, entry_slot, id]);
        if read_word(e, entry_slot) != 0 {
            let second_init = frame + CHECK_SECOND_INITIAL_DATA;
            let saved_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
            e.mem
                .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), id_map.addr());
            fn_00849280(e, Ptr::new(second_init));
            let advanced = e
                .call(UNLOADED_FORM_BUFFER_ADVANCED, &args![entry_slot])
                .u32();
            e.call(
                LOAD_INITIAL_DATA_STRUCT,
                &args![advanced, second_kind, second_init],
            );
            e.mem.set_u32(cell_slot, 0);
            e.mem.set_u32(world_slot, 0);
            e.call(
                GET_ORIGINAL_LOCATION,
                &args![second_init, cell_slot, world_slot],
            );
            let cell = e.mem.u32(cell_slot);
            if cell != 0
                && e.call(WORLD_IS_CELL_LOADED, &args![world, cell, 0u32])
                    .bool()
            {
                let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                e.call(
                    RECONSTRUCT_ADD_REFERENCE,
                    &args![reconstruct, cell, id, 0u32],
                );
                e.call(LOAD_FORM_BUFFER_SET_LOADED, &args![buffer, 1u32]);
                fn_0084a360(e, buffer, true);
            }
            e.mem
                .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), saved_map);
        }
    } else if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
        && !e.call(REFERENCE_IS_PERSISTENT, &args![form]).bool()
    {
        // The reference's own location (the three words at `DEFAULT_POSITION` are what the call
        // starts from) must be in a loaded cell.
        let location_slot = frame + CHECK_LOCATION_FORM;
        let position = frame + CHECK_POSITION;
        let rotation = frame + CHECK_ROTATION;
        e.mem.set_u32(location_slot, 0);
        for offset in [0u32, 4, 8] {
            let value = e.global::<u32>(DEFAULT_POSITION + offset);
            e.mem.set_u32(position + offset, value);
            e.mem.set_u32(rotation + offset, value);
        }
        let mut remove = false;
        if !e
            .vcall(
                form,
                REFERENCE_SLOT_LOCATION,
                &args![position, rotation, location_slot, 0u32],
            )
            .bool()
        {
            remove = true;
        } else {
            let location = e.mem.u32(location_slot);
            let place = if e.call(FORM_GET_TYPE, &args![location]).u32() == 0x41 {
                e.call(WORLD_SPACE_CELL_FROM_COORD, &args![location, position])
                    .u32()
            } else {
                location
            };
            if place == 0
                || !e
                    .call(WORLD_IS_CELL_LOADED, &args![world, place, 0u32])
                    .bool()
            {
                remove = true;
            }
        }
        if remove {
            bgssaveloadgame_delete_form(e, this, Ptr::new(form));
            e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, 0u32]);
            let none = change_flags(e, 0);
            e.call(LOAD_FORM_BUFFER_SET_OLD_FLAGS, &args![buffer, none]);
        }
    }
    result
}

// Typed from 0084a360
/// Sets (`on`) or clears bit 1 (mask 2) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_0084a360(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 2, on);
}

// Typed from 0084a3a0
/// `BGSSaveLoadGame::HandleUnrevertibleChanges` (Xbox PDB): `form_slot` is the address of the
/// pointer to the form (cleared when the form is deleted), `flags` a `BGSChangeFlags` passed by
/// value, and `delete_unpersistent` decides what happens to a reference whose location cannot be
/// restored. Returns true for the player and when no flags are left at the end.
///
/// For a reference with changes in mask 0xe: a dynamic form id or a successful move to its
/// location (`00561ef0`) clears those bits and queues an actor's package locations; otherwise a
/// non-persistent reference is deleted when `delete_unpersistent` is set, and the rest raise a
/// warning.
pub fn bgssaveloadgame_handle_unrevertible_changes(
    e: &mut Engine,
    this: Ptr,
    form_slot: Ptr,
    flags: u32,
    delete_unpersistent: bool,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    let form = e.mem.u32(form_slot.addr());
    if form == player {
        return true;
    }
    e.with_stack(4, |e, flag_slot| {
        e.mem.set_u32(flag_slot.addr(), flags);
        if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
            && e.call(FLAGS_TEST, &args![flag_slot, 0xeu32]).bool()
        {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let data_handler = e.global::<u32>(DATA_HANDLER);
            if e.call(IS_DYNAMIC_FORM_ID, &args![data_handler, id]).bool()
                || e.call(REFERENCE_MOVE_TO_LOCATION, &args![form, 0u32])
                    .bool()
            {
                e.call(FLAGS_CLEAR, &args![flag_slot, 0xeu32]);
                if read_word(e, flag_slot.addr()) == 0
                    && e.vcall(form, FORM_SLOT_IS_ACTOR, &args![]).bool()
                {
                    bgssaveloadgame_queue_init_package_locations(e, this, Ptr::new(form));
                }
            } else if !delete_unpersistent || e.call(REFERENCE_IS_PERSISTENT, &args![form]).bool() {
                let name = if e.call(FORM_NAME_LENGTH, &args![form]).u32() != 0 {
                    e.vcall(form, FORM_SLOT_NAME, &args![]).u32()
                } else {
                    e.call(REFERENCE_FULL_NAME, &args![form]).u32()
                };
                let flags_now = read_word(e, flag_slot.addr());
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form));
                let type_name = e.call(FORM_TYPE_NAME, &args![base]).u32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.call(
                    SAVE_GAME_WARNING,
                    &args![REVERT_LOCATION_WARNING, name, id, type_name, flags_now],
                );
            } else {
                bgssaveloadgame_delete_form(e, this, Ptr::new(form));
                e.mem.set_u32(form_slot.addr(), 0);
            }
        }
        read_word(e, flag_slot.addr()) == 0
    })
}

// Typed from 0084a520
/// `BGSSaveLoadGame::QueueInitPackageLocations` (Xbox PDB): when the value slot `0xc` of the
/// object at +0x100 of the actor's `004181e0` result gives (called with `0x10`, result in `ST0`)
/// is above 0.0, the actor is added to the package location map (`this + 0x34`) under its form id.
pub fn bgssaveloadgame_queue_init_package_locations(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = e.call(ACTOR_PROCESS, &args![actor]).u32();
    let value = e
        .vcall(process + 0x100, PROCESS_SLOT_VALUE, &args![0x10u32])
        .f64();
    if value > e.global::<f64>(ZERO_DOUBLE) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        e.call(MAP_SET_AT, &args![this.byte_add(0x34), id, actor]);
    }
}

// Typed from 0084a580
/// `BGSSaveLoadGame::CancelInitPackageLocations` (Xbox PDB): removes the actor's form id from
/// the package location map.
pub fn bgssaveloadgame_cancel_init_package_locations(e: &mut Engine, this: Ptr, actor: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    e.call(MAP_REMOVE_AT, &args![this.byte_add(0x34), id]);
}

// Typed from 0084a5b0
/// The pass after a load: every actor in the package location map that has a saved acquire object
/// (`008d8520`) gets `InitPackageLocations(1)`; then the map is flushed (`00438af0`).
pub fn fn_0084a5b0(e: &mut Engine, this: Ptr) {
    let map = this.byte_add(GAME_PACKAGE_LOCATION_MAP);
    e.with_stack(0xc, |e, slots| {
        let position = slots.addr();
        let key = position + 4;
        let value = position + 8;
        let first = e.call(MAP_FIRST_POSITION, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            e.call(MAP_NEXT, &args![map, position, key, value]);
            let actor = e.mem.u32(value);
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                e.call(ACTOR_INIT_PACKAGE_LOCATIONS, &args![actor, 1u32]);
            }
        }
    });
    e.call(CHANGED_FORM_ID_MAP_FLUSH, &args![map]);
}

// Typed from 0084a6d0
/// `BGSSaveLoadGame::GetChange` (Xbox PDB): whether the form's entry in the changes map has a bit
/// of `mask` (`00845720`).
pub fn bgssaveloadgame_get_change(e: &mut Engine, this: Ptr, form: Ptr, mask: u32) -> bool {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    e.call(CHANGES_MAP_HAS_FLAGS, &args![changes, id, mask])
        .bool()
}

// Typed from 0084a700
/// The same test on the old changes map (`[+4]`); false when there is none.
pub fn fn_0084a700(e: &mut Engine, this: Ptr, form: Ptr, mask: u32) -> bool {
    let old = e.mem.u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP));
    if old == 0 {
        return false;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.call(CHANGES_MAP_HAS_FLAGS, &args![old, id, mask]).bool()
}

// Typed from 0084a740
/// Whether changes to `form` are recorded: the game is recording (`00570f00`) and the form does
/// not have bit 0x4000 of its form flags.
pub fn fn_0084a740(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    e.call(GAME_RECORDING_TEST, &args![this]).bool()
        && !e.call(FORM_FLAG_4000_TEST, &args![form]).bool()
}

// Typed from 0084a780
/// When changes to `form` are recorded (`0084a740`), clears `flags` from its entry in the changes
/// map (`00845a80`).
pub fn fn_0084a780(e: &mut Engine, this: Ptr, form: Ptr, flags: u32) {
    if fn_0084a740(e, this, form) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(CHANGES_MAP_CLEAR_FLAGS, &args![changes, id, flags]);
    }
}

// Typed from 0084a7c0
/// `BGSSaveLoadGame::RemoveChanges` (Xbox PDB): removes the form's entry from the changes map
/// unless it has a stored unloaded buffer (the word at +4 of the entry).
pub fn bgssaveloadgame_remove_changes(e: &mut Engine, this: Ptr, form: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = e.call(CHANGES_MAP_ENTRY_FOR, &args![changes, id]).u32();
    if entry != 0 && read_word(e, entry.wrapping_add(4)) == 0 {
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        e.call(CHANGES_MAP_REMOVE, &args![changes, id]);
    }
}

// Typed from 0084a810
/// `BGSSaveLoadGame::QueueSubBuffer` (Xbox PDB): forwards its three words to `QueueSubBuffer` of
/// the queued sub buffers map (`[+0x14]`).
pub fn bgssaveloadgame_queue_sub_buffer(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) {
    let queue = e
        .mem
        .u32(this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP));
    e.call(QUEUED_SUB_BUFFERS_QUEUE, &args![queue, a, b, c]);
}

// Typed from 0084a840
/// Applies the changes of a load to the live forms: with the load flag set, the global data is
/// reset (`0084c270(1)`), `00848e70(0, 0)` runs, the package locations are initialised
/// (`0084a5b0`) and the load flag is cleared.
pub fn fn_0084a840(e: &mut Engine, this: Ptr) {
    fn_00848ca0(e, this, true);
    e.call(GLOBAL_DATA_RESET, &args![1u32]);
    fn_00848e70(e, this, Ptr::NULL, Ptr::NULL);
    fn_0084a5b0(e, this);
    fn_00848ca0(e, this, false);
}

// Typed from 0084a880
/// `BGSSaveLoadGame::ClearForm` (Xbox PDB): gives a form a new id from the data handler (form
/// slot `0x128`) or, for form types 0x3a to 0x40, 0x49 and 0x69, deletes it. Types 4, 0x11,
/// 0x12, 0x2a, 0x2b, 0x39, 0x42 and 0x43 are renumbered silently; every other type is
/// renumbered with a warning.
pub fn bgssaveloadgame_clear_form(e: &mut Engine, this: Ptr, form: Ptr) {
    if form.is_null() {
        return;
    }
    let form_type = e.call(FORM_GET_TYPE, &args![form]).u32();
    match form_type {
        0x3a..=0x40 | 0x49 | 0x69 => bgssaveloadgame_delete_form(e, this, form),
        0x04 | 0x11 | 0x12 | 0x2a | 0x2b | 0x39 | 0x42 | 0x43 => renumber_form(e, form),
        _ => {
            let type_name = e.call(TYPE_NAME_FOR, &args![form_type & 0xff]).u32();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.call(
                SAVE_GAME_WARNING,
                &args![RENUMBERED_WARNING, id, form_type, type_name],
            );
            renumber_form(e, form);
        }
    }
}

/// Gives `form` the next form id of the data handler (form slot `0x128`).
fn renumber_form(e: &mut Engine, form: Ptr) {
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let new_id = e.call(DATA_HANDLER_GET_NEXT_ID, &args![data_handler]).u32();
    // `00469800` takes no stack word (plain RET); the pushed 1 is the second word of the form's
    // +0x128 (`00485c10`, RET 8).
    e.vcall(form.addr(), FORM_SLOT_SET_NEW_ID, &args![new_id, 1u32]);
}

// Typed from 0084a9c0
/// `BGSSaveLoadGame::ClearFormID` (Xbox PDB): `ClearForm` of the form with this id (null when
/// there is none).
pub fn bgssaveloadgame_clear_form_id(e: &mut Engine, this: Ptr, id: u32) {
    let form: Ptr = e.call(LOOKUP_FORM, &args![id]).ptr();
    bgssaveloadgame_clear_form(e, this, form);
}

// Typed from 0084a9f0
/// `BGSSaveLoadGame::DeleteForm` (Xbox PDB): calls form slot `0x10` (the deleting destructor)
/// with `1` on a form that is not null.
pub fn bgssaveloadgame_delete_form(e: &mut Engine, _this: Ptr, form: Ptr) {
    if !form.is_null() {
        e.vcall(form.addr(), FORM_SLOT_DELETE, &args![1u32]);
    }
}

// Typed from 0084aa30
/// `BGSSaveLoadGame::AddChangedFormID` (Xbox PDB): maps `old_id` to `new_id` in the changed form
/// id map (`[+0x18]`), with a warning when `old_id` was already mapped (the new value replaces
/// the old one).
pub fn bgssaveloadgame_add_changed_form_id(e: &mut Engine, this: Ptr, old_id: u32, new_id: u32) {
    let map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    e.with_stack(4, |e, slot| {
        if e.call(MAP_GET_VALUE, &args![map, old_id, slot]).bool() {
            let existing = e.mem.u32(slot.addr());
            e.call(
                SAVE_GAME_WARNING,
                &args![CHANGED_ID_CONFLICT_WARNING, new_id, old_id, existing],
            );
        }
    });
    e.call(MAP_SET_AT, &args![map, old_id, new_id]);
}

// Typed from 0084aa90
/// The id `old_id` was changed to in the changed form id map, 0 when it was not.
pub fn fn_0084aa90(e: &mut Engine, this: Ptr, old_id: u32) -> u32 {
    let map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    e.with_stack(4, |e, slot| {
        if e.call(MAP_GET_VALUE, &args![map, old_id, slot]).bool() {
            e.mem.u32(slot.addr())
        } else {
            0
        }
    })
}

// Typed from 0084aad0
/// Whether the changes map has an entry for the id.
pub fn fn_0084aad0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    e.call(CHANGES_MAP_ENTRY_FOR, &args![changes, id]).u32() != 0
}

// Typed from 0084ab00
/// `BGSSaveLoadGame::SaveGameWarningFunction` (Xbox PDB): forwards the format and the `va_list`
/// to `AddNoteVarArgs` of the history (`[+0x1c]`).
pub fn bgssaveloadgame_save_game_warning_function(
    e: &mut Engine,
    this: Ptr,
    format: u32,
    arguments: u32,
) {
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(HISTORY_ADD_NOTE_VA, &args![history, format, arguments]);
}

// ---- The map classes the game owns ----------------------------------------

/// An item of the expiry queue (`NiTMapItem<__int64,int>`, 0x18 bytes): the next item at +0, the
/// 64 bit key as two words at +8 and +0xc, the value at +0x10.
const EXPIRY_ITEM_NEXT: u32 = 0x00;
const EXPIRY_ITEM_KEY_LOW: u32 = 0x08;
const EXPIRY_ITEM_KEY_HIGH: u32 = 0x0c;
const EXPIRY_ITEM_VALUE: u32 = 0x10;

/// Walks the bucket of the key (hash from virtual slot +4, comparison from slot +8) and returns
/// the bucket array address, the bucket index and the item with an equal key (0 when there is
/// none).
fn expiry_find_item(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32) -> (u32, u32, u32) {
    let index = e.vcall(this.addr(), 0x4, &args![key_low, key_high]).u32();
    let buckets = e.mem.u32(this.addr().wrapping_add(HASH_MAP_TABLE));
    let mut item = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
    while item != 0 {
        let item_low = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_KEY_LOW));
        let item_high = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_KEY_HIGH));
        let equal = e.vcall(
            this.addr(),
            0x8,
            &args![key_low, key_high, item_low, item_high],
        );
        if equal.bool() {
            break;
        }
        item = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_NEXT));
    }
    (buckets, index, item)
}

// Typed from 0084b450
/// The byte at +1 of the block `*this` points to (the unloaded form buffer's flag byte).
pub fn fn_0084b450(e: &mut Engine, this: Ptr) -> u8 {
    let block = e.mem.u32(this.addr());
    e.mem.u8(block.wrapping_add(1))
}

// Typed from 0084b470
/// `NiTMapBase<...>::RemoveAt(this, key)` (Xbox PDB name of the body, `00405430`).
pub fn fn_0084b470(e: &mut Engine, this: Ptr, key: u32) {
    e.call(MAP_REMOVE_AT, &args![this, key]);
}

// Typed from 0084b490
/// `BGSCellNumericIDArrayMap::RemoveReference(a, b)` (Xbox PDB) on the member at +0x10 of the
/// references map (`00852a10`).
pub fn fn_0084b490(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    e.call(REFERENCES_MAP_REMOVE, &args![this.byte_add(0x10), a, b]);
}

// Typed from 0084b4b0
/// The constructor of the package location map `NiTMap<unsigned int,Actor *>` (`this`, bucket
/// count): the base constructor `0084b650`, then its own vtable.
pub fn fn_0084b4b0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    fn_0084b650(e, this, size);
    e.mem.set_u32(this.addr(), PACKAGE_LOCATION_MAP_VTABLE);
    this
}

// Typed from 0084b4e0
/// The constructor of the expiry queue `NiTMap<__int64,int>` (`this`, bucket count): its base
/// constructor `0084b750`, then its own vtable.
pub fn fn_0084b4e0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.call(EXPIRY_QUEUE_BASE_CONSTRUCT, &args![this, size]);
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_VTABLE);
    this
}

// Typed from 0084b510
/// `NiTMap<unsigned int,Actor *>::scalar deleting destructor` (Xbox PDB): the destructor body
/// `0084b6c0`, then the block is freed when bit 0 of `flags` is set.
pub fn fn_0084b510(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, PACKAGE_LOCATION_MAP_DESTRUCT)
}

// Typed from 0084b540
/// `NiTMap<__int64,int>::scalar deleting destructor` (Xbox PDB): the destructor body `0084b9c0`,
/// then the block is freed when bit 0 of `flags` is set.
pub fn fn_0084b540(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, EXPIRY_QUEUE_DESTRUCT)
}

// Typed from 0084b570
/// The constructor of the form buffer array `BSSimpleArray<BGSLoadFormBuffer *, 1024>`: its
/// vtable, then the base setup `006b3eb0(0, 0)`.
pub fn fn_0084b570(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), FORM_BUFFER_ARRAY_VTABLE);
    e.call(ARRAY_BASE_SETUP, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0084b5a0
/// The destructor of the form buffer array: its vtable, then `Clear(1)` (`008454f0`).
pub fn fn_0084b5a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FORM_BUFFER_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 0084b650
/// The base constructor of the package location map (`this`, bucket count): the base vtable, the
/// bucket count at +4, a zero item count at +0xc and a zeroed bucket array of `size * 4` bytes at
/// +8 (`00aa1070`, `memset`).
pub fn fn_0084b650(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), HASH_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_SIZE), size);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_COUNT), 0);
    let buckets = e.call(ALLOCATE_BYTES, &args![size << 2]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(HASH_MAP_TABLE), buckets);
    e.call(MEMORY_SET, &args![buckets, 0u32, size << 2]);
    this
}

// Typed from 0084b6c0
/// Destructor body of the package location map `NiTMap<unsigned int,Actor *>`: its vtable,
/// `00438af0(this)`, then the base destructor body `0084b720`.
pub fn fn_0084b6c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PACKAGE_LOCATION_MAP_VTABLE);
    e.call(MAP_CLEAR_ITEMS, &args![this]);
    e.call(HASH_MAP_BASE_DESTRUCT, &args![this]);
}

// Typed from 0084b750
/// Base constructor of the expiry queue (`this`, bucket count): the base vtable
/// `0107f4e8`, the bucket count at +4, a zero item count at +0xc and a zeroed bucket array of
/// `size * 4` bytes at +8.
pub fn fn_0084b750(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_SIZE), size);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_COUNT), 0);
    let buckets = e.call(ALLOCATE_BYTES, &args![size << 2]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(HASH_MAP_TABLE), buckets);
    e.call(MEMORY_SET, &args![buckets, 0u32, size << 2]);
    this
}

// Typed from 0084b8b0
/// `NiTMapBase<...,__int64,int>::GetAt` shape: finds the item of the key in its bucket and stores
/// its value through `out`; false when there is none.
pub fn fn_0084b8b0(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32, out: u32) -> bool {
    let (_, _, item) = expiry_find_item(e, this, key_low, key_high);
    if item == 0 {
        return false;
    }
    let value = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_VALUE));
    e.mem.set_u32(out, value);
    true
}

// Typed from 0084b990
/// `NiTMapBase<DFALL<NiTMapItem<__int64,int>>,__int64,int>::SetValue` (Xbox PDB): stores the key
/// (two words) and the value in the item.
pub fn fn_0084b990(e: &mut Engine, _this: Ptr, item: u32, key_low: u32, key_high: u32, value: u32) {
    e.mem
        .set_u32(item.wrapping_add(EXPIRY_ITEM_KEY_LOW), key_low);
    e.mem
        .set_u32(item.wrapping_add(EXPIRY_ITEM_KEY_HIGH), key_high);
    e.mem.set_u32(item.wrapping_add(EXPIRY_ITEM_VALUE), value);
}

// Typed from 0084b9c0
/// Destructor body of the expiry queue `NiTMap<__int64,int>`: its vtable, `00438af0(this)`, then
/// the base destructor body `0084ba20`.
pub fn fn_0084b9c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_VTABLE);
    e.call(MAP_CLEAR_ITEMS, &args![this]);
    fn_0084ba20(e, this);
}

// Typed from 0084ba20
/// Destructor body of the expiry queue's base: the base vtable, `00438af0(this)`, then the
/// bucket array at +8 is freed (`00aa10f0`).
pub fn fn_0084ba20(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_BASE_VTABLE);
    e.call(MAP_CLEAR_ITEMS, &args![this]);
    let buckets = e.mem.u32(this.addr().wrapping_add(HASH_MAP_TABLE));
    e.call(FREE_BYTES, &args![buckets]);
}

// Typed from 0084ba50
/// `NiTMap<__int64,int>::NewItem` (Xbox PDB): a new item from the allocator member at +0xc
/// (`0084bb30`).
pub fn fn_0084ba50(e: &mut Engine, this: Ptr) -> u32 {
    fn_0084bb30(e, this.byte_add(0xc))
}

// Typed from 0084ba70
/// `NiTMap<__int64,int>::DeleteItem` (Xbox PDB): clears the value at +0x10, then frees the item
/// through the allocator member at +0xc (`006b8310`).
pub fn fn_0084ba70(e: &mut Engine, this: Ptr, item: u32) {
    e.mem.set_u32(item.wrapping_add(EXPIRY_ITEM_VALUE), 0);
    e.call(MAP_ITEM_FREE, &args![this.byte_add(0xc), item]);
}

// Typed from 0084baa0
/// `BSSimpleArray<BGSLoadFormBuffer *,1024>::scalar deleting destructor` (Xbox PDB): the
/// destructor `0084b5a0`, then the block is freed when bit 0 of `flags` is set.
pub fn fn_0084baa0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, FORM_BUFFER_ARRAY_DESTRUCT)
}

// Typed from 0084bad0
/// `NiTMapBase<DFALL<NiTMapItem<unsigned int,Actor *>>,unsigned int,Actor *>::scalar deleting
/// destructor` (Xbox PDB): the hash map base destructor body `0084b720`, then the block is freed
/// when bit 0 of `flags` is set.
pub fn fn_0084bad0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, HASH_MAP_BASE_DESTRUCT)
}

// Typed from 0084bb00
/// `NiTMapBase<DFALL<NiTMapItem<__int64,int>>,__int64,int>::scalar deleting destructor` (Xbox
/// PDB): the base destructor body `0084ba20`, then the block is freed when bit 0 of `flags` is
/// set.
pub fn fn_0084bb00(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_0084ba20(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0084bb30
/// The item allocator of the expiry queue (`this`, the allocator member at +0xc, is not read): a
/// new 0x18 byte block.
pub fn fn_0084bb30(e: &mut Engine, _this: Ptr) -> u32 {
    e.call(OPERATOR_NEW, &args![0x18u32]).u32()
}

// Typed from 0084bc20
/// Reads `count` global data records from `file` (cdecl `(file, count)`): for each, a
/// `BGSLoadGameBuffer` is constructed, the record type (4 bytes) is read from the file, the
/// buffer is loaded from the file, `LoadGlobalData(type, buffer)` (`0084be40`) consumes it and
/// the buffer is destroyed. The exception frame is not translated.
pub fn fn_0084bc20(e: &mut Engine, file: u32, count: u32) {
    for _ in 0..count {
        e.with_stack(0x14, |e, stack| {
            let buffer = stack.addr();
            let record_type = buffer + 0x10;
            e.call(LOAD_GAME_BUFFER_CONSTRUCT, &args![buffer]);
            e.mem.set_u32(record_type, 0);
            e.call(LOAD_DATA_FROM_FILE, &args![file, record_type, 4u32]);
            e.call(LOAD_GAME_BUFFER_LOAD, &args![buffer, file]);
            let kind = e.mem.u32(record_type);
            e.call(LOAD_GLOBAL_DATA, &args![kind, buffer]);
            e.call(LOAD_GAME_BUFFER_DESTRUCT, &args![buffer]);
        });
    }
}
