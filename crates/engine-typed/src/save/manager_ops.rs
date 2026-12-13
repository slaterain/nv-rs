//! `BGSSaveLoadManager`'s save and load operations (`fallout_misc/bgssaveloadmanager.rs`):
//! removing a save, closing and rotating its file, `SaveGame`, the load with its retry, quick
//! save and load, the queued saves, the name and version texts, the save folder's list, and the
//! Xbox copy of saves from the host.
//!
//! Each function keeps the translation's body. Its calls of a function of this family go through
//! `typed_call!`; the rest by address with `e.call`, as the translation has them. Integer and
//! pointer work only: every function is exact.

use super::{manager, structs, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, Engine};

// ---- Globals -------------------------------------------------------------

/// `BGSSaveLoadManager` singleton pointer.
const MANAGER_INSTANCE: u32 = 0x011d_e134;
/// The `BGSSaveLoadGame` object pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// The player character pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// `Main` pointer.
const MAIN: u32 = 0x011d_ea0c;
/// The `TES` world object pointer.
const WORLD: u32 = 0x011d_ea10;
/// The interface manager pointer.
const INTERFACE_MANAGER: u32 = 0x011d_ea24;
/// The model loader pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `ExteriorCellLoader` pointer.
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
/// `FaderManager` pointer.
const FADER_MANAGER: u32 = 0x011d_8804;
/// The `VATS` object (its address, not a pointer to it).
const VATS: u32 = 0x011f_2250;
/// The `BSTimer` object (its address).
const TIMER: u32 = 0x011f_6394;
/// The `ProcessLists` object (its address).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// A float game setting the post-load code uses as the fade time.
const FADE_SETTING: u32 = 0x011c_3e7c;
/// An integer game setting; `CloseSaveFile` uses its value as the `.bak` generations.
const BACKUP_COUNT_SETTING: u32 = 0x011d_e2c8;
/// Pointer to the I/O manager the save routines pause and resume.
const IO_MANAGER: u32 = 0x0120_2d98;
/// An object whose first byte `LoadGame` tests (zero makes the load quiet).
const QUIET_LOAD_SETTING: u32 = 0x011d_e248;
/// The retry message box's save name (260 bytes), device id and statistics flag.
const RETRY_NAME: u32 = 0x011d_e138;
const RETRY_DEVICE_ID: u32 = 0x011a_224c;
const RETRY_FLAG: u32 = 0x011d_e23c;

// ---- Settings and strings --------------------------------------------------

/// `Setting` value getter: `this == 0 ? 0 : *(this + 4)`.
const SETTING_VALUE: u32 = 0x0040_3df0;
/// A second copy of the same code.
const SETTING_VALUE_COPY: u32 = 0x004c_69f0;
/// The float setting getter (`eax` is the value's address).
const SETTING_FLOAT: u32 = 0x0040_3e20;
/// The integer setting getter (`eax` is the value's address).
const SETTING_INT: u32 = 0x0043_d4d0;
const MESSAGE_SETTING_CANNOT_SAVE: u32 = 0x011d_2364;
const MESSAGE_SETTING_SAVING: u32 = 0x011d_4930;
const MESSAGE_SETTING_SAVE_FAILED: u32 = 0x011d_4f0c;
const MESSAGE_SETTING_QUICKSAVING: u32 = 0x011d_3600;
const MESSAGE_SETTING_QUICKLOADING: u32 = 0x011d_35ac;
const MESSAGE_SETTING_LOAD_FAILED: u32 = 0x011d_2100;
const MESSAGE_SETTING_BUTTON_YES: u32 = 0x011d_34f8;
const MESSAGE_SETTING_BUTTON_NO: u32 = 0x011d_3684;
const MESSAGE_SETTING_BUTTON_OK: u32 = 0x011d_38b8;
const MESSAGE_SETTING_CORRUPT_SAVE: u32 = 0x011d_3d0c;
const NAME_PREFIX_ALTERNATE: u32 = 0x011d_3ed4;
const NAME_PREFIX_GENERATED: u32 = 0x011d_4060;
const ICON_SAD: u32 = 0x0102_08a0;
const ICON_NEUTRAL: u32 = 0x0102_08e0;
/// The seconds a notice stays up.
const NOTICE_SECONDS: u32 = 0x0101_62c0;
const BACKUP_EXTENSION: u32 = 0x0107_facc;
const SAVE_EXTENSION: u32 = 0x0107_6e74;
const WILDCARD: u32 = 0x0101_ffbc;
const SPACE: u32 = 0x0102_0770;
const EMPTY_STRING: u32 = 0x0101_1584;
const QUICKSAVE_NAME: u32 = 0x0107_fad4;
const AUTOSAVE_NAME: u32 = 0x0107_fae0;
const SYSTEMSAVE_NAME: u32 = 0x0107_faec;
const NEWER_VERSION_MESSAGE: u32 = 0x0107_faf8;
const OUTDATED_VERSION_MESSAGE: u32 = 0x0107_fb78;
const VERSION_INFO_FORMAT: u32 = 0x0107_fbe0;
const LOCAL_TIME_FORMAT: u32 = 0x0107_fc10;
const SAVE_NAME_FORMAT: u32 = 0x0107_fc2c;
const FORBIDDEN_NAME_CHARACTERS: u32 = 0x0107_fc40;
const PLAY_TIME_FORMAT: u32 = 0x0107_fc54;
const PLAY_TIME_FORMAT_LONG: u32 = 0x0107_fc64;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const EXE_VERSION: u32 = 0x0107_6e68;
/// The major save version this build writes and reads.
const SAVE_VERSION: i32 = 0x30;
/// The oldest major save version it can read.
const OLDEST_LOADABLE_VERSION: i32 = 0x2f;
/// The minor save version.
const SAVE_MINOR_VERSION: u32 = 0x1b;
/// The longest system save name.
const SYSTEM_NAME_LIMIT: u32 = 0x1b;
/// The size of a path buffer.
const PATH_SIZE: u32 = 0x104;

// ---- Functions of other units ---------------------------------------------

const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_LENGTH: u32 = 0x0044_a670;
const FORMAT: u32 = 0x0040_6d00;
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const STRING_COMPARE: u32 = 0x0040_8b20;
const STRING_COMPARE_IGNORE_CASE: u32 = 0x0040_4dc0;
const STRING_COMPARE_PREFIX: u32 = 0x0045_64f0;
const STRING_FIND_CHARACTER: u32 = 0x00ec_7690;
const MEMORY_SET: u32 = 0x00ec_61c0;
const FILE_ACCESS: u32 = 0x00ec_bf05;
const FILE_RENAME: u32 = 0x00ec_862c;
const BSSTRING_CONSTRUCT: u32 = 0x0040_37b0;
const BSSTRING_DESTRUCT: u32 = 0x0040_37d0;
const BSSTRING_SET: u32 = 0x0040_37f0;
const BSSTRING_LENGTH: u32 = 0x0040_48e0;
const DELETE_FILE: u32 = 0x00fd_f0d4;
const GET_USER_NAME: u32 = 0x00fd_f014;
const GET_LOCAL_TIME: u32 = 0x00fd_f0d8;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_NEXT_FILE: u32 = 0x00fd_f068;
const FIND_CLOSE: u32 = 0x00fd_f064;
const CONTENT_CLOSE: u32 = 0x0084_ff90;
const SAVE_FOLDER_PATH: u32 = 0x0084_ff30;
const OPEN_SAVE_FILE: u32 = 0x0085_0030;
const SAVE_FILE_DESTRUCT: u32 = 0x0084_62c0;
const SAVE_FILE_IS_OPEN: u32 = 0x0084_63c0;
const FILE_ENTRY_CONSTRUCT: u32 = 0x0084_65b0;
const FILE_ENTRY_DESTRUCT: u32 = 0x0084_6690;
const FILE_ENTRY_LOAD: u32 = 0x0084_6a20;
const FILE_ENTRY_TEST_A: u32 = 0x0084_6ad0;
const FILE_ENTRY_IS_AUTOSAVE: u32 = 0x0084_6af0;
const FILE_ENTRY_TEST_B: u32 = 0x0084_6b10;
const FILE_ENTRY_SAVE_NUMBER: u32 = 0x007d_6950;
const FILE_ENTRY_COMPARE: u32 = 0x0084_fbe0;
const LIST_SORT: u32 = 0x0083_fd60;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_COUNT: u32 = 0x005a_e380;
const GAME_SAVE: u32 = 0x0084_7850;
const GAME_LOAD: u32 = 0x0084_7df0;
const GAME_CLEANUP_EXPIRED_DATA: u32 = 0x0084_ab20;
const GAME_SET_FLAG: u32 = 0x0084_7d00;
const GAME_FLAG_IS_SET: u32 = 0x0056_21d0;
const GAME_HISTORY: u32 = 0x0044_1110;
const HISTORY_SIZE: u32 = 0x0062_0b80;
const HISTORY_REWIND: u32 = 0x0084_e250;
const SAVE_HEADER: u32 = 0x0084_d4b0;
const LOAD_HEADER: u32 = 0x0084_d8c0;
const SHOW_NOTICE: u32 = 0x0070_52f0;
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
const MESSAGE_BOX_RESULT: u32 = 0x0070_3fa0;
const CONSOLE_IS_VISIBLE: u32 = 0x0070_3d50;
const CONSOLE_OPEN: u32 = 0x0070_3e10;
const CONSOLE_REFRESH: u32 = 0x0071_4d70;
const INTERFACE_GET: u32 = 0x004b_7210;
const KILL_MENU_BG_TEXTURE: u32 = 0x0087_7430;
const MENU_COUNT: u32 = 0x0070_2440;
const MENU_ID_AT: u32 = 0x0070_2400;
const PLAYER_STATE: u32 = 0x004f_8960;
const PLAYER_CANNOT_SAVE: u32 = 0x0093_a740;
const VATS_ACTIVE: u32 = 0x0052_5430;
const PLAYER_NAME: u32 = 0x0055_d520;
const PLAYER_LOCATION_NAME: u32 = 0x0057_8870;
const FRAME_SECONDS: u32 = 0x0045_3850;
const SKY_UPDATE: u32 = 0x0063_ac70;
const PATH_MANAGER: u32 = 0x0047_d0b0;
const AUDIO: u32 = 0x0045_3a70;
const FADER_ACTIVE: u32 = 0x0070_1450;
const LOADING_MENU_OPEN: u32 = 0x0070_5ea0;
const SYSTEM_UTILITY_INSTANCE: u32 = 0x00af_2640;
const MSG_DIALOG_INSTANCE: u32 = 0x0085_26c0;
const DIRECTORY_CONSTRUCT: u32 = 0x00b0_0820;
const DIRECTORY_NEXT: u32 = 0x00b0_0720;
const DIRECTORY_DESTRUCT: u32 = 0x00b0_0860;
const DIRECTORY_IS_FILE: u32 = 0x0085_2700;
const DIRECTORY_FILE_NAME: u32 = 0x0043_6aa0;
const FILE_CONSTRUCT: u32 = 0x00b0_0900;
const FILE_DESTRUCT: u32 = 0x00b0_0950;
const FILE_GET_SIZE: u32 = 0x0065_c290;
const FILE_READ: u32 = 0x0085_26d0;
const SAVE_LOAD_FILE_CONSTRUCT: u32 = 0x0084_61e0;
const SAVE_FILE_BUFFER: u32 = 0x0068_efb0;
const BUFFER_DATA: u32 = 0x008d_85e0;
const FILE_ENTRY_FILL: u32 = 0x0084_dab0;
const FILE_ENTRY_MARK: u32 = 0x006e_a330;
const ENTRY_LOCATION: u32 = 0x007d_6970;
const ENTRY_PLAYER_NAME: u32 = 0x007d_5180;
const ENTRY_LEVEL_NAME: u32 = 0x007d_5140;
const ENTRY_CELL_NAME: u32 = 0x0075_f8c0;
const ENTRY_LEVEL: u32 = 0x007d_5160;
const COPY_DONE_CALLBACK: u32 = 0x0085_2740;
const SET_WORD_AT_20: u32 = 0x0050_f9c0;
const GAME_DATA_BUSY: u32 = 0x004f_1540;
const SLEEP: u32 = 0x0040_fca0;
const DEBUG_PRINT: u32 = 0x0084_cbd0;
const COPY_GUARD_OBJECT: u32 = 0x011d_e308;
const GUARD_DATA: u32 = 0x0040_8d60;
const GUARD_SET: u32 = 0x004d_e2d0;
const SETTING_PLAYER_NAME: u32 = 0x011d_3954;
const SETTING_CELL_NAME: u32 = 0x011d_4f78;
const SETTING_LEVEL_LABEL: u32 = 0x011d_3b2c;
const COPY_FOLDER: u32 = 0x0107_fd90;
const COPY_SLASH: u32 = 0x0106_3cbc;
const COPY_PATH_FORMAT: u32 = 0x0101_996c;
const COPY_BUFFER_NAME: u32 = 0x0107_fca4;
const COPY_TITLE: u32 = 0x0107_fabc;
const COPY_LOCATION: u32 = 0x0104_47cc;
const COPY_DASH: u32 = 0x0103_45e0;
const COPY_TEXT_FORMAT: u32 = 0x0107_fc90;
const COPY_IMAGE: u32 = 0x0107_fc74;
const COPY_PROGRESS: u32 = 0x0107_fd60;
const COPY_READ_FAILED: u32 = 0x0107_fd08;
const COPY_OPEN_FAILED: u32 = 0x0107_fcb0;

// ---- Offsets ---------------------------------------------------------------

/// The size the directory walker object takes.
const DIRECTORY_SIZE: u32 = 0x258;
/// The size of a file object.
const FILE_OBJECT_SIZE: u32 = 0x20;
/// `BGSSaveLoadFileEntry`: file name at +0, device id at +0x34, size 0x7c.
const FILE_ENTRY_FILE_NAME: u32 = 0x00;
const FILE_ENTRY_DEVICE_ID: u32 = 0x34;
const FILE_ENTRY_SIZE: u32 = 0x7c;
/// `WIN32_FIND_DATAA`: size, `nFileSizeLow` +0x20, `cFileName` +0x2c.
const FIND_DATA_SIZE: u32 = 0x140;
const FIND_DATA_FILE_SIZE_LOW: u32 = 0x20;
const FIND_DATA_FILE_NAME: u32 = 0x2c;

// `BGSSaveLoadManager` fields (the translation's layout): pSaveGameList +0x00,
// iSaveGameCount +0x04, iCurrentSaveGameNumber +0x08, bSimulatedMode +0x0c,
// bAutosaveDisabledForDiskspace +0x0d, bhandledCorrupt +0x0e, cQueuedAutosave
// +0x0f, cQueuedForceSave +0x10, cQueuedSystemSave +0x11, pMostRecentSaveGame
// +0x14, iMostRecentSaveGameDeviceID +0x18, pSaveLoadFile +0x20,
// bStartMenuLoading +0x26, SystemSaveName (a BSString) +0x30.

// ---- Small helpers ---------------------------------------------------------

fn copy_string(e: &mut Engine, destination: u32, size: u32, source: u32) {
    e.call(STRING_COPY, &args![destination, size, source]);
}

fn append_string(e: &mut Engine, destination: u32, size: u32, source: u32) {
    e.call(STRING_APPEND, &args![destination, size, source]);
}

fn string_length(e: &mut Engine, text: u32) -> u32 {
    e.call(STRING_LENGTH, &args![text]).u32()
}

/// Shows an on-screen notice: the text of `setting` (read with `getter`), the icon and the flag.
fn show_notice(e: &mut Engine, getter: u32, setting: u32, icon: u32, flag: u32) {
    let seconds: f32 = e.global(NOTICE_SECONDS);
    let text = e.call(getter, &args![setting]).u32();
    e.call(SHOW_NOTICE, &args![text, 0u32, icon, 0u32, seconds, flag]);
}

/// Opens a message box with `text` and a single button (the version errors).
fn show_error_box(e: &mut Engine, text: u32) {
    let ok = e
        .call(SETTING_VALUE, &args![MESSAGE_SETTING_BUTTON_OK])
        .u32();
    e.call(
        SHOW_MESSAGE_BOX,
        &args![text, 0u32, 0u32, 0u32, 0u32, 0x17u32, 0.0f32, 0.0f32, ok, 0u32],
    );
}

/// True while the fader (kinds 1 and 2) or the in-game loading menu stops a queued save.
fn queued_save_blocked(e: &mut Engine) -> bool {
    let faders = e.global::<u32>(FADER_MANAGER);
    if e.call(FADER_ACTIVE, &args![faders, 1u32]).bool() {
        return true;
    }
    let faders = e.global::<u32>(FADER_MANAGER);
    if e.call(FADER_ACTIVE, &args![faders, 2u32]).bool() {
        return true;
    }
    e.call(LOADING_MENU_OPEN, &args![]).bool()
}

/// Hands the frame time (`00453850`, in ST0) to `Sky::Update`, on the object `008d8520` returns
/// for the world object.
fn update_sky_for_save(e: &mut Engine) {
    let seconds = e.call(FRAME_SECONDS, &args![]).f32();
    let world = e.global::<u32>(WORLD);
    let owner = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, world));
    e.call(SKY_UPDATE, &args![owner, seconds]);
}

// Typed from 008467e0
/// `BGSSaveLoadManager::RemoveSaveGame` (Xbox PDB): deletes the save file of a list entry and
/// takes the entry out of the manager's list. The body treats `entry` as the
/// `BGSSaveLoadFileEntry`: file name at +0, device id at +0x34.
pub fn bgssaveloadmanager_remove_save_game(e: &mut Engine, entry: Ptr) {
    let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
    let file_name = Ptr::new(e.mem.u32(entry.addr() + FILE_ENTRY_FILE_NAME));
    let device_id = e.mem.u32(entry.addr() + FILE_ENTRY_DEVICE_ID);
    typed_call!(
        FAMILY,
        0x0085_0360,
        fn_00850360(e, manager, file_name, device_id)
    );
    typed_call!(FAMILY, 0x0085_1620, fn_00851620(e, manager, entry));
}

// Typed from 00847dd0
/// The engine map names this `BGSSaveLoadManager::GetMinorVersion`, but the body only runs
/// `BGSSaveGameBuffer::~BGSSaveGameBuffer` (`00865c10`) on its `this` (identical-code folding).
pub fn fn_00847dd0(e: &mut Engine, this: Ptr) {
    e.call(0x0086_5c10, &args![this]);
}

// Typed from 00850100
/// `BGSSaveLoadManager::CloseSaveFile` (Xbox PDB): deletes `file` (a `BGSSaveLoadFile`, whose
/// first member is its path) and, when `rotate` is set, moves the temporary file it wrote into
/// place: `XContentClose` gives the temporary name, the final name is that without its
/// 4-character suffix, the older copies are shifted to `.bak` names first (as many generations
/// as the integer setting at `0x011de2c8` says), and the temporary file is renamed to the final
/// name.
pub fn bgssaveloadmanager_close_save_file(e: &mut Engine, this: Ptr, file: Ptr, rotate: bool) {
    e.with_stack(5 * PATH_SIZE, |e, base| {
        let file_name = base.addr();
        let temp_name = file_name + PATH_SIZE;
        let final_name = temp_name + PATH_SIZE;
        let older = final_name + PATH_SIZE;
        let newer = older + PATH_SIZE;

        let path = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
        copy_string(e, file_name, PATH_SIZE, path);
        if !file.is_null() {
            typed_call!(FAMILY, 0x0085_0330, fn_00850330(e, file, 1));
        }
        if rotate {
            e.call(CONTENT_CLOSE, &args![this, file_name, temp_name, rotate]);
            copy_string(e, final_name, PATH_SIZE, temp_name);
            let length = string_length(e, final_name);
            e.mem
                .set_u8(final_name.wrapping_add(length).wrapping_sub(4), 0);
            let counter = e.call(SETTING_INT, &args![BACKUP_COUNT_SETTING]).u32();
            let mut generation = e.mem.i32(counter).wrapping_sub(1);
            while generation >= 0 {
                copy_string(e, older, PATH_SIZE, final_name);
                for _ in 0..generation {
                    append_string(e, older, PATH_SIZE, BACKUP_EXTENSION);
                }
                copy_string(e, newer, PATH_SIZE, older);
                append_string(e, newer, PATH_SIZE, BACKUP_EXTENSION);
                if e.call(FILE_ACCESS, &args![older, 0u32]).i32() != -1 {
                    if e.call(FILE_ACCESS, &args![newer, 0u32]).i32() != -1 {
                        e.call(DELETE_FILE, &args![newer]);
                    }
                    e.call(FILE_RENAME, &args![older, newer]);
                }
                generation -= 1;
            }
            e.call(FILE_RENAME, &args![temp_name, final_name]);
            copy_string(e, temp_name, PATH_SIZE, final_name);
        }
    });
}

// Typed from 00850330
/// `BGSSaveLoadFile` scalar deleting destructor: runs the destructor body (`008462c0`), and
/// frees the object when bit 0 of `flags` is set. Returns `this`.
pub fn fn_00850330(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SAVE_FILE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00850360
/// Deletes the save file called `name` from disk: builds its path with `XContentClose` and
/// calls `DeleteFileA`. The second stack word is never read.
pub fn fn_00850360(e: &mut Engine, this: Ptr, name: Ptr, _unused_1: u32) {
    e.with_stack(PATH_SIZE, |e, path| {
        e.call(CONTENT_CLOSE, &args![this, name, path, 0u32]);
        // The seam at this call (`0x00850398`, ADR-0016): the script extender deletes the
        // save's co-save first (xNVSE's `DeleteGameHook`); words: the path.
        e.site(0x0085_0398, &[path.addr()]);
        e.call(DELETE_FILE, &args![path]);
    });
}

// Typed from 008503b0
/// `BGSSaveLoadManager::SaveGame` (Xbox PDB): saves the game under `name` (a generated name
/// when null). Returns whether a save was written.
///
/// Autosaves, forced saves and system saves report nothing when they cannot run. A failed save
/// raises the sad-face notice and leaves the counter alone; a good one rotates the files
/// (`CloseSaveFile`), trims the history back to its size at the start, adds the entry to the
/// list, counts a manual save, and remembers the name. `dump_statistics` also writes and opens
/// the statistics file.
///
/// The translation's "cell borders in steps" call (the fix row's `grid_steps_finish`, a helper
/// of `engine-fallout-cell`, above this crate) has no native call; with the row on, the cells
/// it left pending come up at the next grid update instead.
pub fn bgssaveloadmanager_save_game(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    device_id: u32,
    dump_statistics: bool,
) -> bool {
    engine_core::hitch::one(engine_core::hitch::Count::Saves);
    engine_core::draw_thread::save_or_load(e, 0x0085_03b0);
    let is_autosave = typed_call!(FAMILY, 0x0085_1a20, manager::fn_00851a20(e, this, name));
    let is_quicksave = typed_call!(FAMILY, 0x0085_1a60, manager::fn_00851a60(e, this, name));
    let is_system_save = typed_call!(FAMILY, 0x0085_1b00, manager::fn_00851b00(e, this, name));
    let quiet = is_autosave || e.mem.u8(this.addr() + 0x10) != 0 || is_system_save;

    if !typed_call!(FAMILY, 0x0085_0fe0, fn_00850fe0(e, this, is_autosave)) {
        if !quiet {
            show_notice(e, SETTING_VALUE, MESSAGE_SETTING_CANNOT_SAVE, ICON_SAD, 0);
        }
        return false;
    }

    if e.mem.u32(this.addr() + 0x08) == 0 {
        typed_call!(FAMILY, 0x0085_1330, fn_00851330(e, this));
        typed_call!(FAMILY, 0x0085_1540, fn_00851540(e, this));
    }

    e.with_stack(3 * PATH_SIZE + 0x40, |e, base| {
        let generated = base.addr();
        let name_copy = generated + PATH_SIZE + 0x10;
        let statistics = name_copy + PATH_SIZE + 0x10;

        let mut name = name;
        if name.is_null() {
            typed_call!(
                FAMILY,
                0x0085_17c0,
                bgssaveloadmanager_generate_save_file_name(
                    e,
                    this,
                    Ptr::new(generated),
                    false,
                    false
                )
            );
            name = Ptr::new(generated);
        }
        copy_string(e, name_copy, PATH_SIZE, name.addr());
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(GAME_CLEANUP_EXPIRED_DATA, &args![game]);
        let history = e.call(GAME_HISTORY, &args![game]).u32();
        let history_size = e.call(HISTORY_SIZE, &args![history]).u32();
        typed_call!(FAMILY, 0x0085_0ba0, fn_00850ba0(e, this));

        let open_file = e.mem.u32(this.addr() + 0x20);
        let file = if open_file != 0 {
            Ptr::new(open_file)
        } else {
            e.call(OPEN_SAVE_FILE, &args![this, name, 1u32, 2u32, device_id])
                .ptr::<()>()
        };
        if file.is_null() {
            typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));
            return false;
        }

        if quiet {
            e.mem.set_u8(this.addr() + 0x0d, 0);
            show_notice(
                e,
                SETTING_VALUE_COPY,
                MESSAGE_SETTING_SAVING,
                ICON_NEUTRAL,
                1,
            );
        }
        typed_call!(FAMILY, 0x0085_0ea0, fn_00850ea0(e, this, file));
        e.call(GAME_SAVE, &args![game, file]);
        if e.call(GAME_FLAG_IS_SET, &args![game]).bool() {
            e.call(GAME_SET_FLAG, &args![game, 0u32]);
            show_notice(
                e,
                SETTING_VALUE_COPY,
                MESSAGE_SETTING_SAVE_FAILED,
                ICON_SAD,
                0,
            );
            typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));
            return false;
        }
        typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));

        let open_file = e.mem.u32(this.addr() + 0x20);
        if file.addr() != open_file {
            typed_call!(
                FAMILY,
                0x0085_0100,
                bgssaveloadmanager_close_save_file(e, this, file, true)
            );
        }
        if dump_statistics {
            e.call(CONTENT_CLOSE, &args![this, name, statistics, 0u32]);
            typed_call!(
                FAMILY,
                0x0085_3a30,
                structs::fn_00853a30(e, Ptr::new(statistics))
            );
        }
        let history = e.call(GAME_HISTORY, &args![game]).u32();
        e.call(HISTORY_REWIND, &args![history, history_size]);

        let open_file = e.mem.u32(this.addr() + 0x20);
        if file.addr() != open_file && e.mem.u32(this.addr()) != 0 {
            let number = e.mem.u32(this.addr() + 0x08);
            typed_call!(
                FAMILY,
                0x0085_1680,
                fn_00851680(e, this, Ptr::new(name_copy), device_id, number)
            );
        }
        if !is_quicksave && !is_autosave {
            let number = e.mem.u32(this.addr() + 0x08);
            e.mem.set_u32(this.addr() + 0x08, number.wrapping_add(1));
        }
        typed_call!(
            FAMILY,
            0x0085_1250,
            fn_00851250(e, this, Ptr::new(name_copy), device_id as i32)
        );
        true
    })
}

// Typed from 00850720
/// Callback of the "load failed, try again?" message box: when the player answered yes
/// (result 1), loads the remembered save again.
pub fn fn_00850720(e: &mut Engine) {
    let answer = e.call(MESSAGE_BOX_RESULT, &args![]).u8() as i8;
    if answer == 1 {
        let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
        let device_id: u32 = e.global(RETRY_DEVICE_ID);
        let flag: u8 = e.global(RETRY_FLAG);
        typed_call!(
            FAMILY,
            0x0085_0760,
            fn_00850760(e, manager, Ptr::new(RETRY_NAME), device_id, flag, 1)
        );
    }
}

// Typed from 00850760
/// Loads the save called `name` (the manager's `LoadGame`). Returns whether it loaded.
///
/// Opens the file (or uses the open simulated one), checks the header, and lets
/// `BGSSaveLoadGame::LoadGame` read it. On success the world is brought back up
/// (`00850d60`). On failure the name is kept for the retry message box. `do_stats` writes and
/// opens the statistics file after a good load. `quiet_load` is forced to 1 when the byte
/// behind `0x011de248` is zero.
pub fn fn_00850760(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    device_id: u32,
    do_stats: u8,
    quiet_load: u8,
) -> bool {
    e.with_stack(2 * PATH_SIZE + 0x10, |e, base| {
        let name_copy = base.addr();
        let statistics = name_copy + PATH_SIZE + 0x10;
        let mut quiet_load = quiet_load;
        if !name.is_null() {
            copy_string(e, name_copy, PATH_SIZE, name.addr());
        }
        let open_file = e.mem.u32(this.addr() + 0x20);
        let file = if open_file != 0 {
            Ptr::new(open_file)
        } else {
            e.call(OPEN_SAVE_FILE, &args![this, name, 0u32, 1u32, device_id])
                .ptr::<()>()
        };
        let mut loaded = false;
        if !file.is_null() {
            let console_was_visible = e.call(CONSOLE_IS_VISIBLE, &args![]).bool();
            let setting = e.call(0x0040_8d60, &args![QUIET_LOAD_SETTING]).u32();
            if e.mem.u8(setting) == 0 {
                quiet_load = 1;
            }
            if e.call(SAVE_FILE_IS_OPEN, &args![file]).bool()
                && typed_call!(
                    FAMILY,
                    0x0085_0ed0,
                    bgssaveloadmanager_load_game_header(e, this, file)
                )
            {
                e.mem.set_u8(this.addr() + 0x26, 1);
                let game = e.global::<u32>(SAVE_LOAD_GAME);
                loaded = e.call(GAME_LOAD, &args![game, file, quiet_load]).bool();
                e.mem.set_u8(this.addr() + 0x26, 0);
                if loaded {
                    typed_call!(FAMILY, 0x0085_0d60, fn_00850d60(e, this));
                } else {
                    copy_string(e, RETRY_NAME, PATH_SIZE, name.addr());
                    e.set_global(RETRY_DEVICE_ID, device_id);
                    e.set_global(RETRY_FLAG, do_stats);
                    let text = e
                        .call(SETTING_VALUE, &args![MESSAGE_SETTING_LOAD_FAILED])
                        .u32();
                    let yes = e
                        .call(SETTING_VALUE, &args![MESSAGE_SETTING_BUTTON_YES])
                        .u32();
                    let no = e
                        .call(SETTING_VALUE, &args![MESSAGE_SETTING_BUTTON_NO])
                        .u32();
                    e.call(
                        SHOW_MESSAGE_BOX,
                        &args![
                            text,
                            0u32,
                            0u32,
                            0x0085_0720u32,
                            1u32,
                            0x17u32,
                            0.0f32,
                            0.0f32,
                            yes,
                            no,
                            0u32
                        ],
                    );
                }
            }
            let open_file = e.mem.u32(this.addr() + 0x20);
            if file.addr() != open_file {
                typed_call!(
                    FAMILY,
                    0x0085_0100,
                    bgssaveloadmanager_close_save_file(e, this, file, false)
                );
            }
            if loaded && do_stats != 0 {
                e.call(CONTENT_CLOSE, &args![this, name, statistics, 0u32]);
                typed_call!(
                    FAMILY,
                    0x0085_3a30,
                    structs::fn_00853a30(e, Ptr::new(statistics))
                );
            }
            if console_was_visible {
                e.call(CONSOLE_OPEN, &args![]);
                let interface = e.global::<u32>(INTERFACE_MANAGER);
                let manager = e.call(INTERFACE_GET, &args![]).u32();
                e.call(CONSOLE_REFRESH, &args![manager, interface]);
            }
            if loaded {
                typed_call!(
                    FAMILY,
                    0x0085_1250,
                    fn_00851250(e, this, Ptr::new(name_copy), device_id as i32)
                );
            }
        }
        let main = e.global::<u32>(MAIN);
        e.call(KILL_MENU_BG_TEXTURE, &args![main]);
        loaded
    })
}

// Typed from 008509a0
/// Quick save: shows the "quick saving" notice and saves as `quicksave`.
pub fn fn_008509a0(e: &mut Engine, this: Ptr) {
    show_notice(
        e,
        SETTING_VALUE,
        MESSAGE_SETTING_QUICKSAVING,
        ICON_NEUTRAL,
        0,
    );
    typed_call!(
        FAMILY,
        0x0085_03b0,
        bgssaveloadmanager_save_game(e, this, Ptr::new(QUICKSAVE_NAME), u32::MAX, false)
    );
}

// Typed from 008509f0
/// Quick load: shows the "quick loading" notice and loads `quicksave`, answering whether the
/// load succeeded (the exe ends on the `00850760` call and leaves its `EAX`; the caller tests
/// `AL`).
pub fn fn_008509f0(e: &mut Engine, this: Ptr) -> bool {
    show_notice(
        e,
        SETTING_VALUE,
        MESSAGE_SETTING_QUICKLOADING,
        ICON_NEUTRAL,
        0,
    );
    typed_call!(
        FAMILY,
        0x0085_0760,
        fn_00850760(e, this, Ptr::new(QUICKSAVE_NAME), u32::MAX, 0, 1)
    )
}

// Typed from 00850a40
/// Runs a queued autosave: clears the autosave queue byte and the "handled corrupt" flag,
/// updates the sky for the frame time, saves as `autosave`.
pub fn fn_00850a40(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x0f, 0);
    e.mem.set_u8(this.addr() + 0x0e, 0);
    update_sky_for_save(e);
    typed_call!(
        FAMILY,
        0x0085_03b0,
        bgssaveloadmanager_save_game(e, this, Ptr::new(AUTOSAVE_NAME), u32::MAX, false)
    );
}

// Typed from 00850a90
/// Runs a queued system save: clears its queue byte (+0x11) and the "handled corrupt" flag,
/// updates the sky, makes the system save name (stored in the manager's `BSString` at +0x30
/// when that is still empty) and saves under it.
pub fn fn_00850a90(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x11, 0);
    e.mem.set_u8(this.addr() + 0x0e, 0);
    update_sky_for_save(e);
    e.with_stack(PATH_SIZE, |e, name| {
        typed_call!(FAMILY, 0x0085_0b40, fn_00850b40(e, name));
        let stored = this.addr() + 0x30;
        if e.call(BSSTRING_LENGTH, &args![stored]).u32() == 0 {
            e.call(BSSTRING_SET, &args![stored, name, 0u32]);
        }
        typed_call!(
            FAMILY,
            0x0085_03b0,
            bgssaveloadmanager_save_game(e, this, name, u32::MAX, false)
        );
    });
}

// Typed from 00850b40
/// Writes the system save name into `buffer`: `"systemsave <player name>"` cut to 0x1b
/// characters and scrubbed of characters a file name cannot hold (`ScrubFileName` on the
/// singleton manager).
pub fn fn_00850b40(e: &mut Engine, buffer: Ptr) {
    let player = e.global::<u32>(PLAYER);
    let player_name = e.call(PLAYER_NAME, &args![player]).u32();
    e.call(
        FORMAT,
        &args![
            buffer,
            PATH_SIZE,
            TWO_STRINGS_FORMAT,
            SYSTEMSAVE_NAME,
            player_name
        ],
    );
    if string_length(e, buffer.addr()) > SYSTEM_NAME_LIMIT {
        e.mem.set_u8(buffer.addr() + SYSTEM_NAME_LIMIT, 0);
    }
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    typed_call!(
        FAMILY,
        0x0085_18d0,
        bgssaveloadmanager_scrub_file_name(e, Ptr::new(manager), buffer)
    );
}

// Typed from 00850ba0
/// Pauses background work before a save: asks the path manager to stop (`006ebc70`), pauses
/// the I/O manager (`00c3e310`), and then waits until the path manager reports it has stopped
/// (`006ebc90`), nudging it (`006ebc50`) each time round.
pub fn fn_00850ba0(e: &mut Engine, _unused_this: Ptr) {
    let path_manager = e.call(PATH_MANAGER, &args![]).u32();
    e.call(0x006e_bc70, &args![path_manager]);
    let io_manager = e.global::<u32>(IO_MANAGER);
    e.call(0x00c3_e310, &args![io_manager]);
    loop {
        let path_manager = e.call(PATH_MANAGER, &args![]).u32();
        if e.call(0x006e_bc90, &args![path_manager]).bool() {
            break;
        }
        let path_manager = e.call(PATH_MANAGER, &args![]).u32();
        e.call(0x006e_bc50, &args![path_manager]);
    }
}

// Typed from 00850c20
/// Tears the running game down before a load: clears the exterior cell loader and the world's
/// caches, silences and flushes the audio, ends VATS, resets the global time multiplier to 1.0,
/// makes the player's world update, and then runs the path manager until it is idle. `this` is
/// not used.
pub fn fn_00850c20(e: &mut Engine, _unused_this: Ptr) {
    let loader = e.global::<u32>(EXTERIOR_CELL_LOADER);
    e.call(0x0052_7fc0, &args![loader]);
    let model_loader = e.global::<u32>(MODEL_LOADER);
    e.call(0x0044_8420, &args![model_loader]);
    e.call(0x005b_4940, &args![]);
    e.call(0x005a_e270, &args![]);
    e.call(0x005a_9d60, &args![]);
    // `BSAudio::KillAllOfType(-1, 0)`.
    let audio = e.call(AUDIO, &args![]).u32();
    e.call(0x00ad_84e0, &args![audio, u32::MAX, 0u32]);
    let audio = e.call(AUDIO, &args![]).u32();
    let multithreaded = e.call(0x005b_b4d0, &args![audio]).u8();
    // `BSAudio::SetMultiThreaded(0)`, ten flushes, then the old setting back.
    let audio = e.call(AUDIO, &args![]).u32();
    e.call(0x00ad_7230, &args![audio, 0u32]);
    for _ in 0..10u32 {
        let audio = e.call(AUDIO, &args![]).u32();
        e.call(0x00ad_7740, &args![audio, 0u32]);
    }
    let audio = e.call(AUDIO, &args![]).u32();
    e.call(0x00ad_7230, &args![audio, multithreaded]);
    if e.call(VATS_ACTIVE, &args![VATS]).bool() {
        // `VATS::QuitVATSPlayback(1, 0)` and `VATS::SetMode(0, 0)`.
        e.call(0x009c_8950, &args![VATS, 1u32, 0u32]);
        e.call(0x009c_6c30, &args![VATS, 0u32, 0u32]);
    }
    // `BSTimer::SetGlobalTimeMultiplier(1.0, true)`.
    e.call(0x00aa_4db0, &args![TIMER, 1.0f32, 1u32]);
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        e.call(0x0093_e770, &args![player, 2u32, 1u32]);
    }
    let world = e.global::<u32>(WORLD);
    e.call(0x0045_7d70, &args![world, 1u32, 0u32, 0u32]);
    loop {
        let path_manager = e.call(PATH_MANAGER, &args![]).u32();
        if e.call(0x006e_bcb0, &args![path_manager]).bool() {
            break;
        }
        let path_manager = e.call(PATH_MANAGER, &args![]).u32();
        e.call(0x006e_bc50, &args![path_manager]);
        let obstacles = e.call(0x006c_0720, &args![]).u32();
        e.call(0x006c_3640, &args![obstacles]);
    }
    let path_manager = e.call(PATH_MANAGER, &args![]).u32();
    e.call(0x006e_bcf0, &args![path_manager]);
}

// Typed from 00850d60
/// Brings the world back up after a successful load: rebuilds AI tasks and caches, updates
/// the terrain around the player, fades the screen in, resumes the loading thread, and lets
/// the path manager run again. `this` is not used.
pub fn fn_00850d60(e: &mut Engine, _unused_this: Ptr) {
    e.call(0x005f_5880, &args![]);
    let main = e.global::<u32>(MAIN);
    e.call(0x0086_f6a0, &args![main]);
    e.call(0x0086_f670, &args![main]);
    let model_loader = e.global::<u32>(MODEL_LOADER);
    e.call(0x0044_8620, &args![model_loader, 0u32]);
    let world = e.global::<u32>(WORLD);
    e.call(0x0045_9a00, &args![world]);
    e.call(0x0048_3710, &args![main]);
    let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
    e.call(0x004b_a8d0, &args![grid]);
    e.call(0x009c_a410, &args![VATS]);

    let player = e.global::<u32>(PLAYER);
    let world_space = e.call(0x0057_5d70, &args![player]).u32();
    if world_space != 0 {
        // Virtual slot 0x1f4 of the player (`Actor::GetLocationOnReference` in the player's
        // vtable) returns a position.
        let position = e.vcall(player, 0x1f4, &args![]).u32();
        let terrain = e.call(0x0058_6170, &args![world_space]).u32();
        e.call(0x006f_ca90, &args![terrain, position, 0xfu32]);
    }
    let start_menu = e.call(0x00a2_5920, &args![]).u32();
    if start_menu != 0 {
        let start_menu = e.call(0x00a2_5920, &args![]).u32();
        e.call(0x007d_0bd0, &args![start_menu, 1u32]);
        let start_menu = e.call(0x00a2_5920, &args![]).u32();
        e.call(0x007d_0bb0, &args![start_menu]);
    }
    let fade = e.call(SETTING_FLOAT, &args![FADE_SETTING]).u32();
    let fade_seconds = e.mem.f32(fade);
    let faders = e.global::<u32>(FADER_MANAGER);
    e.call(0x0070_0960, &args![faders, 1u32, fade_seconds, 1u32]);
    e.call(0x0078_cfc0, &args![]);
    e.call(0x0045_7d70, &args![world, 0u32, 0u32, 0u32]);
    let audio = e.call(AUDIO, &args![]).u32();
    e.call(0x00ad_8740, &args![audio]);
    e.call(0x0083_0660, &args![]);
    e.call(0x0097_7660, &args![PROCESS_LISTS]);
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    e.call(0x0084_cc40, &args![game, 0u32]);
    let obstacles = e.call(0x006c_0720, &args![]).u32();
    e.call(0x006c_39c0, &args![obstacles]);
    let path_manager = e.call(PATH_MANAGER, &args![]).u32();
    e.call(0x006e_bcd0, &args![path_manager]);
}

// Typed from 00850ea0
/// Writes the save header of `file`: sets flag mask 4 of the game object (`00847d00(on)`;
/// the save is treated as failed when it is still set afterwards, see `SaveGame`) and calls
/// `BGSSaveLoadHeader::SaveHeader`.
pub fn fn_00850ea0(e: &mut Engine, _unused_this: Ptr, file: Ptr) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    e.call(GAME_SET_FLAG, &args![game, 1u32]);
    e.call(SAVE_HEADER, &args![file]);
}

// Typed from 00850ed0
/// `BGSSaveLoadManager::LoadGameHeader` (Xbox PDB): reads the header of `file` and accepts
/// versions 0x2f and 0x30. Anything else raises a message box (no version for 0 or less,
/// "outdated" below 0x2f, "newer" above 0x30) and returns false.
pub fn bgssaveloadmanager_load_game_header(e: &mut Engine, _unused_this: Ptr, file: Ptr) -> bool {
    let version = e.call(LOAD_HEADER, &args![file]).i32();
    if (OLDEST_LOADABLE_VERSION..=SAVE_VERSION).contains(&version) {
        return true;
    }
    if version <= 0 {
        let text = e
            .call(SETTING_VALUE_COPY, &args![MESSAGE_SETTING_CORRUPT_SAVE])
            .u32();
        show_error_box(e, text);
    } else {
        e.with_stack(PATH_SIZE, |e, message| {
            let format = if version < SAVE_VERSION {
                OUTDATED_VERSION_MESSAGE
            } else {
                NEWER_VERSION_MESSAGE
            };
            e.call(
                FORMAT,
                &args![message, PATH_SIZE, format, version, SAVE_VERSION],
            );
            show_error_box(e, message.addr());
        });
    }
    false
}

// Typed from 00850fe0
/// Whether the game may save now. No when the player's state is 1 or 2 or the player cannot
/// save, or when VATS is active. Unless `is_autosave`, also no when a menu other than these is
/// open: ids 0, 3 and 0x3f5 are fine, 0x3e9 only while the open list-box menu has no entries.
pub fn fn_00850fe0(e: &mut Engine, _unused_this: Ptr, is_autosave: bool) -> bool {
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        if e.call(PLAYER_STATE, &args![player]).i32() == 2
            || e.call(PLAYER_STATE, &args![player]).i32() == 1
        {
            return false;
        }
        if e.call(PLAYER_CANNOT_SAVE, &args![player]).bool() {
            return false;
        }
    }
    if e.call(VATS_ACTIVE, &args![VATS]).bool() {
        return false;
    }
    if !is_autosave {
        let count = e.call(MENU_COUNT, &args![]).u32();
        for index in 0..count {
            let menu = e.call(MENU_ID_AT, &args![index]).i32();
            if menu > 0x3e9 {
                if menu != 0x3f5 {
                    return false;
                }
            } else if menu == 0x3e9 {
                if typed_call!(FAMILY, 0x0085_10e0, manager::fn_008510e0(e)) > 0 {
                    return false;
                }
            } else if menu != 0 && menu != 3 {
                return false;
            }
        }
    }
    true
}

// Typed from 00851120
/// `BGSSaveLoadManager::GetVersionInfo` (Xbox PDB): writes
/// `"<user> - <m/d/yy h:m:s>, EXE Version: 1.4.0.525, Save Version 48.27"` into `buffer`
/// (`size` characters).
pub fn bgssaveloadmanager_get_version_info(
    e: &mut Engine,
    _unused_this: Ptr,
    buffer: Ptr,
    size: u32,
) {
    e.with_stack(2 * PATH_SIZE + 4 + 16, |e, base| {
        let user = base.addr();
        let time_text = user + PATH_SIZE;
        let name_size = time_text + PATH_SIZE;
        let system_time = name_size + 4;
        let empty = e.mem.u8(EMPTY_STRING);
        e.mem.set_u8(user, empty);
        e.call(MEMORY_SET, &args![user + 1, 0u32, 0x103u32]);
        e.mem.set_u8(time_text, empty);
        e.call(MEMORY_SET, &args![time_text + 1, 0u32, 0x103u32]);
        e.mem.set_u32(name_size, PATH_SIZE);
        e.call(GET_USER_NAME, &args![user, name_size]);
        e.call(GET_LOCAL_TIME, &args![system_time]);
        // SYSTEMTIME: wYear +0, wMonth +2, wDay +6, wHour +8, wMinute +10, wSecond +12.
        let year = e.mem.u16(system_time) as u32;
        let month = e.mem.u16(system_time + 2) as u32;
        let day = e.mem.u16(system_time + 6) as u32;
        let hour = e.mem.u16(system_time + 8) as u32;
        let minute = e.mem.u16(system_time + 10) as u32;
        let second = e.mem.u16(system_time + 12) as u32;
        e.call(
            FORMAT,
            &args![
                time_text,
                PATH_SIZE,
                LOCAL_TIME_FORMAT,
                month,
                day,
                year,
                hour,
                minute,
                second
            ],
        );
        e.call(
            FORMAT,
            &args![
                buffer,
                size,
                VERSION_INFO_FORMAT,
                user,
                time_text,
                EXE_VERSION,
                SAVE_VERSION,
                SAVE_MINOR_VERSION
            ],
        );
    });
}

// Typed from 00851250
/// Remembers `name` and `device_id` as the most recent save. Does nothing for a null name or
/// when the same name is already remembered.
pub fn fn_00851250(e: &mut Engine, this: Ptr, name: Ptr, device_id: i32) {
    if name.is_null() {
        return;
    }
    let current = e.mem.u32(this.addr() + 0x14);
    if current != 0 && e.call(STRING_COMPARE, &args![current, name]).i32() == 0 {
        return;
    }
    e.call(FREE, &args![current]);
    let size = string_length(e, name.addr()).wrapping_add(1);
    let copy = e.call(ALLOCATE, &args![size]).ptr::<()>();
    e.mem.set_u32(this.addr() + 0x14, copy.addr());
    copy_string(e, copy.addr(), size, name.addr());
    e.mem.set_u32(this.addr() + 0x18, device_id as u32);
}

// Typed from 008512f0
/// `BGSSaveLoadManager::LoadMostRecentSaveGame` (Xbox PDB): loads the remembered most recent
/// save (name and device id), quietly and without the statistics file. Returns false when no
/// save is remembered.
pub fn bgssaveloadmanager_load_most_recent_save_game(e: &mut Engine, this: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x0085_1230, manager::fn_00851230(e, this)) {
        return false;
    }
    let name = Ptr::new(e.mem.u32(this.addr() + 0x14));
    let device_id = e.mem.i32(this.addr() + 0x18);
    typed_call!(
        FAMILY,
        0x0085_0760,
        fn_00850760(e, this, name, device_id as u32, 0, 1)
    )
}

// Typed from 00851330
/// Reads the save folder: rebuilds the list of save files from every `*.fos` file with a size
/// (`00851680` for each), sorts it, and sets the next save number from the first entry (its
/// number, plus 1 unless that entry is an autosave or one of the two other kinds `00846ad0`
/// and `00846b10` test). The C++ exception frame is not translated.
pub fn fn_00851330(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) != 0 {
        typed_call!(FAMILY, 0x0085_1540, fn_00851540(e, this));
    }
    let node = e.call(ALLOCATE, &args![8u32]).u32();
    let list = if node != 0 {
        e.call(LIST_CONSTRUCT, &args![node]).u32()
    } else {
        0
    };
    e.mem.set_u32(this.addr(), list);
    e.mem.set_u32(this.addr() + 0x08, 1);

    e.with_stack(PATH_SIZE + FIND_DATA_SIZE, |e, base| {
        let pattern = base.addr();
        let find_data = pattern + PATH_SIZE;
        e.call(SAVE_FOLDER_PATH, &args![this, pattern]);
        append_string(e, pattern, PATH_SIZE, WILDCARD);
        append_string(e, pattern, PATH_SIZE, SAVE_EXTENSION);
        let handle = e.call(FIND_FIRST_FILE, &args![pattern, find_data]).u32();
        if handle == u32::MAX {
            return;
        }
        loop {
            if e.mem.u32(find_data + FIND_DATA_FILE_SIZE_LOW) != 0 {
                typed_call!(
                    FAMILY,
                    0x0085_1680,
                    fn_00851680(
                        e,
                        this,
                        Ptr::new(find_data + FIND_DATA_FILE_NAME),
                        u32::MAX,
                        0
                    )
                );
            }
            if e.call(FIND_NEXT_FILE, &args![handle, find_data]).u32() == 0 {
                break;
            }
        }
        e.call(FIND_CLOSE, &args![handle]);
        let list = e.mem.u32(this.addr());
        e.call(LIST_SORT, &args![list, FILE_ENTRY_COMPARE]);
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let first = e.mem.u32(head);
        if first != 0 && e.mem.u32(this.addr() + 0x08) <= 1 {
            let number = e.call(FILE_ENTRY_SAVE_NUMBER, &args![first]).u32();
            e.mem.set_u32(this.addr() + 0x08, number);
            if !e.call(FILE_ENTRY_TEST_A, &args![first]).bool()
                && !e.call(FILE_ENTRY_IS_AUTOSAVE, &args![first]).bool()
                && !e.call(FILE_ENTRY_TEST_B, &args![first]).bool()
            {
                e.mem.set_u32(this.addr() + 0x08, number.wrapping_add(1));
            }
        }
    });
}

// Typed from 00851540
/// Empties the save file list: deletes every entry, then the list itself, and zeroes the
/// count. The next-save number is left alone.
pub fn fn_00851540(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(head);
        if entry != 0 {
            typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(entry), 1));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.mem.u32(this.addr());
    if list != 0 {
        e.call(LIST_CLEAR, &args![list]);
        let list = e.mem.u32(this.addr());
        if list != 0 {
            e.call(LIST_DELETE, &args![list, 1u32]);
        }
        e.mem.set_u32(this.addr(), 0);
    }
    e.mem.set_u32(this.addr() + 0x04, 0);
}

// Typed from 008515f0
/// `BGSSaveLoadFileEntry` scalar deleting destructor: runs the destructor body (`00846690`),
/// then frees the object when bit 0 of `flags` is set. Returns `this`.
pub fn fn_008515f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(FILE_ENTRY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00851620
/// Removes `entry` from the list and deletes it, then refreshes the count. The list's remove
/// routine (`00905330`) takes the entry by address and may replace it, so the entry deleted is
/// what it leaves there.
pub fn fn_00851620(e: &mut Engine, this: Ptr, entry: Ptr) {
    let list = e.mem.u32(this.addr());
    if list == 0 {
        return;
    }
    let removed = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry.addr());
        e.call(LIST_REMOVE, &args![list, slot]);
        e.mem.u32(slot.addr())
    });
    if removed != 0 {
        typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(removed), 1));
    }
    let list = e.mem.u32(this.addr());
    let count = e.call(LIST_COUNT, &args![list]).u32();
    e.mem.set_u32(this.addr() + 0x04, count);
}

// Typed from 00851680
/// Adds a list entry for the save file `name` (without its `.fos` suffix): builds the
/// `BGSSaveLoadFileEntry`, loads its details, puts it at the head of the list and counts it.
/// The third word is never read. The C++ exception frame is not translated.
pub fn fn_00851680(e: &mut Engine, this: Ptr, name: Ptr, device_id: u32, _unused_2: u32) {
    e.with_stack(PATH_SIZE + 4, |e, base| {
        let buffer = base.addr();
        let entry_slot = buffer + PATH_SIZE;
        copy_string(e, buffer, PATH_SIZE, name.addr());
        let length = string_length(e, buffer);
        if length > 4 {
            let suffix = buffer + length - 4;
            if e.call(STRING_COMPARE_IGNORE_CASE, &args![suffix, SAVE_EXTENSION])
                .i32()
                == 0
            {
                e.mem.set_u8(suffix, 0);
            }
        }
        let block = e.call(ALLOCATE, &args![FILE_ENTRY_SIZE]).u32();
        let entry = if block != 0 {
            e.call(FILE_ENTRY_CONSTRUCT, &args![block, buffer, device_id])
                .u32()
        } else {
            0
        };
        e.mem.set_u32(entry_slot, entry);
        e.call(FILE_ENTRY_LOAD, &args![entry]);
        let list = e.mem.u32(this.addr());
        e.call(LIST_ADD_HEAD, &args![list, entry_slot]);
        let count = e.mem.u32(this.addr() + 0x04);
        e.mem.set_u32(this.addr() + 0x04, count.wrapping_add(1));
    });
}

// Typed from 008517c0
/// `BGSSaveLoadManager::GenerateSaveFileName` (Xbox PDB): writes
/// `"<prefix> <save number> - <player>, <location>, <play time>"` into `buffer`. `long_hours`
/// gives the play time three-digit hours; unless it is set the name is cut to 0xff characters
/// and scrubbed of characters a file name cannot hold. `alternate_prefix` picks the second
/// prefix text.
pub fn bgssaveloadmanager_generate_save_file_name(
    e: &mut Engine,
    this: Ptr,
    buffer: Ptr,
    long_hours: bool,
    alternate_prefix: bool,
) {
    e.with_stack(2 * PATH_SIZE, |e, base| {
        let location = base.addr();
        let play_time = location + PATH_SIZE;
        let player = e.global::<u32>(PLAYER);
        let player_name = e.call(PLAYER_NAME, &args![player]).u32();
        typed_call!(
            FAMILY,
            0x0085_1b40,
            bgssaveloadmanager_get_player_location_name(e, this, Ptr::new(location))
        );
        typed_call!(
            FAMILY,
            0x0085_1bf0,
            bgssaveloadmanager_get_play_time_string(e, this, Ptr::new(play_time), long_hours)
        );
        let prefix_setting = if alternate_prefix {
            NAME_PREFIX_ALTERNATE
        } else {
            NAME_PREFIX_GENERATED
        };
        let prefix = e.call(SETTING_VALUE, &args![prefix_setting]).u32();
        let number = e.mem.u32(this.addr() + 0x08);
        e.call(
            FORMAT,
            &args![
                buffer,
                PATH_SIZE,
                SAVE_NAME_FORMAT,
                prefix,
                number,
                player_name,
                location,
                play_time
            ],
        );
        if !long_hours {
            if string_length(e, buffer.addr()) > PATH_SIZE - 5 {
                e.mem.set_u8(buffer.addr() + PATH_SIZE - 5, 0);
            }
            typed_call!(
                FAMILY,
                0x0085_18d0,
                bgssaveloadmanager_scrub_file_name(e, this, buffer)
            );
        }
    });
}

// Typed from 008518d0
/// `BGSSaveLoadManager::ScrubFileName` (Xbox PDB): replaces characters a file name cannot
/// hold by spaces, in place. Characters below `'0'` (compared as signed bytes, so every byte
/// of 0x80 and up too) and above `'z'` become spaces; a character found in the forbidden set
/// (`\t \ / : * < > ? | " + = @ ^ [ ] \` ;`) becomes a space as well, except a double quote,
/// which would become `'`. The quote test runs after the first replacement, and `'"'` is below
/// `'0'`, so that case never happens; this is what the code does.
pub fn bgssaveloadmanager_scrub_file_name(e: &mut Engine, _unused_this: Ptr, text: Ptr) {
    let length = string_length(e, text.addr());
    for index in 0..length {
        let at = text.addr() + index;
        if (e.mem.u8(at) as i8) < 0x30 {
            e.mem.set_u8(at, 0x20);
        }
        let character = e.mem.u8(at) as i8;
        if character > 0x7a {
            e.mem.set_u8(at, 0x20);
        } else if e
            .call(
                STRING_FIND_CHARACTER,
                &args![FORBIDDEN_NAME_CHARACTERS, character as i32],
            )
            .u32()
            != 0
        {
            if character == 0x22 {
                e.mem.set_u8(at, 0x27);
            } else {
                e.mem.set_u8(at, 0x20);
            }
        }
    }
}

// Typed from 00851980
/// `BGSSaveLoadManager::IsSaveFileNameGenerated` (Xbox PDB): whether `name` starts with the
/// generated-name prefix text followed by a space.
pub fn bgssaveloadmanager_is_save_file_name_generated(
    e: &mut Engine,
    _unused_this: Ptr,
    name: Ptr,
) -> bool {
    e.with_stack(PATH_SIZE, |e, prefix| {
        let text = e.call(SETTING_VALUE, &args![NAME_PREFIX_GENERATED]).u32();
        copy_string(e, prefix.addr(), PATH_SIZE, text);
        append_string(e, prefix.addr(), PATH_SIZE, SPACE);
        if name.is_null() {
            return false;
        }
        let length = string_length(e, prefix.addr());
        e.call(STRING_COMPARE_PREFIX, &args![name, prefix, length])
            .u32()
            == 0
    })
}

// Typed from 00851aa0
/// Whether `name` is a name the player chose: not a generated name and not an autosave,
/// quicksave or system save name.
pub fn fn_00851aa0(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
    !(typed_call!(
        FAMILY,
        0x0085_1980,
        bgssaveloadmanager_is_save_file_name_generated(e, this, name)
    ) || typed_call!(FAMILY, 0x0085_1a20, manager::fn_00851a20(e, this, name))
        || typed_call!(FAMILY, 0x0085_1a60, manager::fn_00851a60(e, this, name))
        || typed_call!(FAMILY, 0x0085_1b00, manager::fn_00851b00(e, this, name)))
}

// Typed from 00851b40
/// `BGSSaveLoadManager::GetPlayerLocationName` (Xbox PDB): copies the player's current
/// location name into `buffer`, or an empty string when there is none.
pub fn bgssaveloadmanager_get_player_location_name(e: &mut Engine, _unused_this: Ptr, buffer: Ptr) {
    e.with_stack(8, |e, text| {
        e.call(BSSTRING_CONSTRUCT, &args![text]);
        let player = e.global::<u32>(PLAYER);
        e.call(PLAYER_LOCATION_NAME, &args![player, text]);
        let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        if data != 0 {
            let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            copy_string(e, buffer.addr(), PATH_SIZE, data);
        } else {
            copy_string(e, buffer.addr(), PATH_SIZE, EMPTY_STRING);
        }
        e.call(BSSTRING_DESTRUCT, &args![text]);
    });
}

// Typed from 00851bf0
/// `BGSSaveLoadManager::GetPlayTimeString` (Xbox PDB): writes the player's play time
/// (milliseconds, from `00851cb0`) as `HH.MM.SS` into `buffer`; with `long_hours` the hours
/// get three digits.
pub fn bgssaveloadmanager_get_play_time_string(
    e: &mut Engine,
    _unused_this: Ptr,
    buffer: Ptr,
    long_hours: bool,
) {
    let player = e.global::<u32>(PLAYER);
    let mut time = typed_call!(
        FAMILY,
        0x0085_1cb0,
        manager::fn_00851cb0(e, Ptr::new(player))
    );
    let hours = time / 3_600_000;
    time -= hours * 3_600_000;
    let minutes = time / 60_000;
    time -= minutes * 60_000;
    let seconds = time / 1000;
    let format = if long_hours {
        PLAY_TIME_FORMAT_LONG
    } else {
        PLAY_TIME_FORMAT
    };
    e.call(
        FORMAT,
        &args![buffer, PATH_SIZE, format, hours, minutes, seconds],
    );
}

// Typed from 00851d90
/// `BGSSaveLoadManager::UpdateQueuedSaves` (Xbox PDB): each frame, counts a queued autosave,
/// forced save or system save down; at 1 it runs once neither fader kind nor the in-game
/// loading menu is active (an autosave through `00850a40`, a forced save as `SaveGame(0, -1,
/// 0)` followed by clearing its byte, a system save through `00850a90`). Only the first queue
/// that is set is looked at. The saves run on the singleton manager.
pub fn bgssaveloadmanager_update_queued_saves(e: &mut Engine, this: Ptr) {
    let autosave = e.mem.u8(this.addr() + 0x0f);
    if autosave != 0 {
        if autosave > 1 {
            e.mem.set_u8(this.addr() + 0x0f, autosave - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(FAMILY, 0x0085_0a40, fn_00850a40(e, manager));
        }
        return;
    }
    let forced = e.mem.u8(this.addr() + 0x10);
    if forced != 0 {
        if forced > 1 {
            e.mem.set_u8(this.addr() + 0x10, forced - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(
                FAMILY,
                0x0085_03b0,
                bgssaveloadmanager_save_game(e, manager, Ptr::NULL, u32::MAX, false)
            );
            e.mem.set_u8(this.addr() + 0x10, 0);
        }
        return;
    }
    let system = e.mem.u8(this.addr() + 0x11);
    if system != 0 {
        if system > 1 {
            e.mem.set_u8(this.addr() + 0x11, system - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(FAMILY, 0x0085_0a90, fn_00850a90(e, manager));
        }
    }
}

// Typed from 00852080
/// `BGSSaveLoadManager::CopySaveGames` (Xbox PDB): the Xbox "copy saves from the host"
/// routine. It saves the data byte of the guard object (`0x011de308`) and clears it, then
/// walks the `Saves/` folder; for every plain file ending in `.fos` it opens it, reads it whole
/// into a new `BGSSaveLoadFile`, builds a list entry for it, fills the save-data buffer object
/// (title `-SAVE-`, location, a description made of the player name, level and cell texts,
/// sizes, the `SAVEBACK.PNG` image and the completion callback `00852740`), parks the file in
/// the manager (`+0x20`), starts the operation through the game-data utility (`00851f50`, slot
/// 0x20) and polls until its busy byte clears, sleeping 10 ms between polls. A file that
/// cannot be opened or read is reported with the debug print and skipped. At the end the guard
/// byte is restored.
///
/// The path buffer is never initialised by the game before the two appends (its stack contents
/// are whatever was there; here it starts empty). The stack-protector check and the exception
/// frame are not translated, and the stack parameter is never read.
pub fn bgssaveloadmanager_copy_save_games(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let guard_data = e.call(GUARD_DATA, &args![COPY_GUARD_OBJECT]).u32();
    let saved_byte = e.mem.u8(guard_data);
    e.call(GUARD_SET, &args![COPY_GUARD_OBJECT, 0u32]);

    e.with_stack(0x6a0, |e, block| {
        let walker = block.addr();
        let folder = walker + DIRECTORY_SIZE;
        let path = folder + PATH_SIZE;
        let message = path + PATH_SIZE;
        let description = message + PATH_SIZE;
        let file = description + 0x100;
        let size = file + FILE_OBJECT_SIZE;
        let bytes_read = size + 8;
        let finished = bytes_read + 8;

        append_string(e, folder, PATH_SIZE, COPY_FOLDER);
        append_string(e, folder, PATH_SIZE, COPY_SLASH);
        e.call(DIRECTORY_CONSTRUCT, &args![walker, folder]);
        e.mem.set_u8(finished, 0);
        loop {
            e.call(DIRECTORY_NEXT, &args![walker, finished]);
            if e.mem.u8(finished) != 0 {
                break;
            }
            if e.call(DIRECTORY_IS_FILE, &args![walker]).u32() & 0xff != 1 {
                continue;
            }
            let name = e.call(DIRECTORY_FILE_NAME, &args![walker]).u32();
            let length = string_length(e, name);
            let name_end = name.wrapping_add(length).wrapping_sub(4);
            let differs = e
                .call(
                    STRING_COMPARE_PREFIX,
                    &args![name_end, SAVE_EXTENSION, 4u32],
                )
                .u32();
            if differs != 0 {
                continue;
            }
            let name = e.call(DIRECTORY_FILE_NAME, &args![walker]).u32();
            e.call(
                FORMAT,
                &args![path, PATH_SIZE, COPY_PATH_FORMAT, folder, name],
            );
            e.call(FILE_CONSTRUCT, &args![file, path, 0u32, 0u32, 0u32]);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file)) != 0 {
                e.call(DEBUG_PRINT, &args![COPY_OPEN_FAILED, path]);
            } else {
                let places = CopyPlaces {
                    file,
                    path,
                    message,
                    description,
                    size,
                    bytes_read,
                };
                copy_one_save(e, this, &places);
            }
            e.call(FILE_DESTRUCT, &args![file]);
        }
        e.call(GUARD_SET, &args![COPY_GUARD_OBJECT, saved_byte as u32]);
        e.call(DIRECTORY_DESTRUCT, &args![walker]);
    });
}

/// The stack locals `CopySaveGames` hands to the per-file part.
struct CopyPlaces {
    file: u32,
    path: u32,
    message: u32,
    description: u32,
    size: u32,
    bytes_read: u32,
}

/// The body of `CopySaveGames` for one opened file: read it, make the entry and the buffer, and
/// start the copy.
fn copy_one_save(e: &mut Engine, this: Ptr, at: &CopyPlaces) {
    let CopyPlaces {
        file,
        path,
        message,
        description,
        size,
        bytes_read,
    } = *at;
    e.mem.set_u32(size, 0);
    e.mem.set_u32(size + 4, 0);
    e.call(FILE_GET_SIZE, &args![file, size]);
    let size_low = e.mem.u32(size);
    let size_high = e.mem.u32(size + 4);
    let memory = e.call(ALLOCATE, &args![0x110u32]).u32();
    let save_file = if memory != 0 {
        e.call(
            SAVE_LOAD_FILE_CONSTRUCT,
            &args![memory, COPY_BUFFER_NAME, 0u32, size_low],
        )
        .u32()
    } else {
        0
    };
    let buffer = e.call(SAVE_FILE_BUFFER, &args![save_file]).u32();
    e.mem.set_u32(bytes_read, 0);
    e.mem.set_u32(bytes_read + 4, 0);
    let data = e.call(BUFFER_DATA, &args![buffer]).u32();
    e.call(
        FILE_READ,
        &args![file, data, size_low, size_high, bytes_read],
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file)) != 0 {
        e.call(DEBUG_PRINT, &args![COPY_READ_FAILED, path]);
        return;
    }

    e.call(FORMAT, &args![message, PATH_SIZE, COPY_PROGRESS]);
    append_string(e, message, PATH_SIZE, path);
    let utility = e.call(SYSTEM_UTILITY_INSTANCE, &args![]).u32();
    let dialog = e.call(MSG_DIALOG_INSTANCE, &args![utility]).u32();
    e.vcall(dialog, 8, &args![message, 1000u32]);

    let memory = e.call(ALLOCATE, &args![FILE_ENTRY_SIZE]).u32();
    let entry = if memory != 0 {
        e.call(FILE_ENTRY_CONSTRUCT, &args![memory, path, 0u32])
            .u32()
    } else {
        0
    };
    e.call(FILE_ENTRY_FILL, &args![save_file, entry]);
    e.call(FILE_ENTRY_MARK, &args![entry]);
    typed_call!(
        FAMILY,
        0x0085_1f60,
        manager::fn_00851f60(e, Ptr::new(buffer), Ptr::new(COPY_TITLE))
    );

    let location = e.call(ENTRY_LOCATION, &args![entry]).u32();
    let location_length = if location != 0 {
        let location = e.call(ENTRY_LOCATION, &args![entry]).u32();
        string_length(e, location)
    } else {
        0
    };
    if location != 0 && location_length != 0 {
        let location = e.call(ENTRY_LOCATION, &args![entry]).u32();
        typed_call!(
            FAMILY,
            0x0085_1f90,
            manager::fn_00851f90(e, Ptr::new(buffer), Ptr::new(location))
        );
    } else {
        typed_call!(
            FAMILY,
            0x0085_1f90,
            manager::fn_00851f90(e, Ptr::new(buffer), Ptr::new(COPY_LOCATION))
        );
    }

    let player_name = if e.call(ENTRY_PLAYER_NAME, &args![entry]).u32() != 0 {
        e.call(ENTRY_PLAYER_NAME, &args![entry]).u32()
    } else {
        e.call(SETTING_VALUE, &args![SETTING_PLAYER_NAME]).u32()
    };
    let level_name = if e.call(ENTRY_LEVEL_NAME, &args![entry]).u32() != 0 {
        e.call(ENTRY_LEVEL_NAME, &args![entry]).u32()
    } else {
        COPY_DASH
    };
    let cell_name = if e.call(ENTRY_CELL_NAME, &args![entry]).u32() != 0 {
        e.call(ENTRY_CELL_NAME, &args![entry]).u32()
    } else {
        e.call(SETTING_VALUE, &args![SETTING_CELL_NAME]).u32()
    };
    let player_label = e.call(SETTING_VALUE, &args![SETTING_PLAYER_NAME]).u32();
    let level = e.call(ENTRY_LEVEL, &args![entry]).u32();
    let level_label = e.call(SETTING_VALUE, &args![SETTING_LEVEL_LABEL]).u32();
    e.call(
        FORMAT,
        &args![
            description,
            0x100u32,
            COPY_TEXT_FORMAT,
            cell_name,
            level_label,
            level,
            level_name,
            player_label,
            player_name
        ],
    );
    typed_call!(
        FAMILY,
        0x0085_1fc0,
        manager::fn_00851fc0(e, Ptr::new(buffer), Ptr::new(description))
    );

    let data = e.call(BUFFER_DATA, &args![buffer]).u32();
    let third = data.wrapping_add(typed_call!(
        FAMILY,
        0x0085_1f30,
        manager::fn_00851f30(e, Ptr::new(entry))
    ));
    let second = typed_call!(
        FAMILY,
        0x0085_1f10,
        manager::fn_00851f10(e, Ptr::new(entry))
    );
    let first = typed_call!(
        FAMILY,
        0x0085_1ef0,
        manager::fn_00851ef0(e, Ptr::new(entry))
    );
    typed_call!(
        FAMILY,
        0x0085_1ff0,
        manager::fn_00851ff0(e, Ptr::new(buffer), first, second, third)
    );
    typed_call!(
        FAMILY,
        0x0085_2030,
        manager::fn_00852030(e, Ptr::new(buffer), Ptr::new(COPY_IMAGE))
    );
    typed_call!(
        FAMILY,
        0x0085_2060,
        manager::fn_00852060(e, Ptr::new(buffer), COPY_DONE_CALLBACK)
    );

    if entry != 0 {
        typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(entry), 1));
    }
    e.call(SET_WORD_AT_20, &args![this, save_file]);
    let utility = e.call(SYSTEM_UTILITY_INSTANCE, &args![]).u32();
    let operations = typed_call!(FAMILY, 0x0085_1f50, manager::fn_00851f50(e, utility));
    e.vcall(operations, 0x20, &args![buffer]);
    loop {
        let utility = e.call(SYSTEM_UTILITY_INSTANCE, &args![]).u32();
        let operations = typed_call!(FAMILY, 0x0085_1f50, manager::fn_00851f50(e, utility));
        if e.call(GAME_DATA_BUSY, &args![operations]).u32() & 0xff != 1 {
            break;
        }
        e.call(SLEEP, &args![10u32]);
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0084_67e0, bgssaveloadmanager_remove_save_game(Ptr)),
        entry!(0x0084_7dd0, fn_00847dd0(Ptr)),
        entry!(
            0x0085_0100,
            bgssaveloadmanager_close_save_file(Ptr, Ptr, bool)
        ),
        entry!(0x0085_0330, fn_00850330(Ptr, u32) -> Ptr),
        entry!(0x0085_0360, fn_00850360(Ptr, Ptr, u32)),
        entry!(0x0085_03b0, bgssaveloadmanager_save_game(Ptr, Ptr, u32, bool) -> bool),
        entry!(0x0085_0720, fn_00850720()),
        entry!(0x0085_0760, fn_00850760(Ptr, Ptr, u32, u8, u8) -> bool),
        entry!(0x0085_09a0, fn_008509a0(Ptr)),
        entry!(0x0085_09f0, fn_008509f0(Ptr) -> bool),
        entry!(0x0085_0a40, fn_00850a40(Ptr)),
        entry!(0x0085_0a90, fn_00850a90(Ptr)),
        entry!(0x0085_0b40, fn_00850b40(Ptr)),
        entry!(0x0085_0ba0, fn_00850ba0(Ptr)),
        entry!(0x0085_0c20, fn_00850c20(Ptr)),
        entry!(0x0085_0d60, fn_00850d60(Ptr)),
        entry!(0x0085_0ea0, fn_00850ea0(Ptr, Ptr)),
        entry!(0x0085_0ed0, bgssaveloadmanager_load_game_header(Ptr, Ptr) -> bool),
        entry!(0x0085_0fe0, fn_00850fe0(Ptr, bool) -> bool),
        entry!(
            0x0085_1120,
            bgssaveloadmanager_get_version_info(Ptr, Ptr, u32)
        ),
        entry!(0x0085_1250, fn_00851250(Ptr, Ptr, i32)),
        entry!(0x0085_12f0, bgssaveloadmanager_load_most_recent_save_game(Ptr) -> bool),
        entry!(0x0085_1330, fn_00851330(Ptr)),
        entry!(0x0085_1540, fn_00851540(Ptr)),
        entry!(0x0085_15f0, fn_008515f0(Ptr, u32) -> Ptr),
        entry!(0x0085_1620, fn_00851620(Ptr, Ptr)),
        entry!(0x0085_1680, fn_00851680(Ptr, Ptr, u32, u32)),
        entry!(
            0x0085_17c0,
            bgssaveloadmanager_generate_save_file_name(Ptr, Ptr, bool, bool)
        ),
        entry!(0x0085_18d0, bgssaveloadmanager_scrub_file_name(Ptr, Ptr)),
        entry!(0x0085_1980, bgssaveloadmanager_is_save_file_name_generated(Ptr, Ptr) -> bool),
        entry!(0x0085_1aa0, fn_00851aa0(Ptr, Ptr) -> bool),
        entry!(
            0x0085_1b40,
            bgssaveloadmanager_get_player_location_name(Ptr, Ptr)
        ),
        entry!(
            0x0085_1bf0,
            bgssaveloadmanager_get_play_time_string(Ptr, Ptr, bool)
        ),
        entry!(0x0085_1d90, bgssaveloadmanager_update_queued_saves(Ptr)),
        entry!(0x0085_2080, bgssaveloadmanager_copy_save_games(Ptr, u32)),
    ]
}
