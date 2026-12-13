//! `BGSSaveLoadManager`'s small accessors and setters (`fallout_misc/bgssaveloadmanager.rs`):
//! the play-time clock, the queued-save bytes, the save file entry's loaded words, the game-data
//! utility, the save-data buffer's string fields and the queued words.
//!
//! Integer and pointer work only: every function is exact.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, Engine};

/// `cQueuedAutosave`.
const QUEUED_AUTOSAVE: u32 = 0x0f;
/// `cQueuedForceSave`.
const QUEUED_FORCE: u32 = 0x10;
/// `cQueuedSystemSave`.
const QUEUED_SYSTEM: u32 = 0x11;
/// The tick count at the last play-time mark.
const PLAY_TIME_MARK: u32 = 0x78c;
/// The accumulated play time.
const PLAY_TIME_ACCUMULATED: u32 = 0x790;

/// The tick count (`00457fe0`).
const TICK_COUNT: u32 = 0x0045_7fe0;
/// `BGSSaveLoadFileEntry::LoadData` (`00846900`).
const FILE_ENTRY_LOAD_DATA: u32 = 0x0084_6900;
/// The game-data utility `00af2e50` creates on first use.
const GAME_DATA_UTILITY: u32 = 0x00af_2e50;
/// `strcpy_s(dest, size, src)`.
const STRING_COPY: u32 = 0x0040_6d30;
/// `strlen` (`0044a670`).
const STRING_LENGTH: u32 = 0x0044_a670;
/// Compares the first `n` characters (`004564f0`).
const STRING_COMPARE_PREFIX: u32 = 0x0045_64f0;
/// The open list-box menu pointer (its list is at +0x40).
const LIST_MENU: u32 = 0x011d_a4f0;
/// `ListBox<int>::NumUnfiltered` (`00765340`).
const LIST_MENU_COUNT: u32 = 0x0076_5340;
/// The I/O manager the save routines pause and resume.
const IO_MANAGER: u32 = 0x0120_2d98;
/// The path manager getter (`0047d0b0`).
const PATH_MANAGER: u32 = 0x0047_d0b0;
/// `"autosave"`.
const AUTOSAVE_NAME: u32 = 0x0107_fae0;
/// `"quicksave"`.
const QUICKSAVE_NAME: u32 = 0x0107_fad4;
/// `"systemsave"`.
const SYSTEMSAVE_NAME: u32 = 0x0107_faec;
/// The minor save version.
const SAVE_MINOR_VERSION: u32 = 0x1b;
/// `pMostRecentSaveGame`.
const MOST_RECENT_SAVE: u32 = 0x14;

fn copy_string(e: &mut Engine, destination: u32, size: u32, source: u32) {
    e.call(STRING_COPY, &args![destination, size, source]);
}

// Typed from 00850bf0
pub fn fn_00850bf0(e: &mut Engine, _unused_this: Ptr) {
    let io_manager = e.global::<u32>(IO_MANAGER);
    e.call(0x00c3_e340, &args![io_manager]);
    let path_manager = e.call(PATH_MANAGER, &args![]).u32();
    e.call(0x006e_bcd0, &args![path_manager]);
}

// Typed from 008510e0
pub fn fn_008510e0(e: &mut Engine) -> u32 {
    let menu = e.global::<u32>(LIST_MENU);
    if menu == 0 {
        return 0;
    }
    e.call(LIST_MENU_COUNT, &args![menu + 0x40]).u32()
}

// Typed from 00851110
pub fn fn_00851110(_e: &mut Engine, _unused_this: u32) -> u32 {
    SAVE_MINOR_VERSION
}

// Typed from 00851230
pub fn fn_00851230(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + MOST_RECENT_SAVE) != 0
}

fn name_starts_with(e: &mut Engine, name: Ptr, constant: u32) -> bool {
    if name.is_null() {
        return false;
    }
    let length = e.call(STRING_LENGTH, &args![constant]).u32();
    e.call(STRING_COMPARE_PREFIX, &args![name, constant, length])
        .u32()
        == 0
}

// Typed from 00851a20
pub fn fn_00851a20(e: &mut Engine, _unused_this: Ptr, name: Ptr) -> bool {
    name_starts_with(e, name, AUTOSAVE_NAME)
}

// Typed from 00851a60
pub fn fn_00851a60(e: &mut Engine, _unused_this: Ptr, name: Ptr) -> bool {
    name_starts_with(e, name, QUICKSAVE_NAME)
}

// Typed from 00851b00
pub fn fn_00851b00(e: &mut Engine, _unused_this: Ptr, name: Ptr) -> bool {
    name_starts_with(e, name, SYSTEMSAVE_NAME)
}

// Typed from 00851cb0
pub fn fn_00851cb0(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0085_1cd0, fn_00851cd0(e, this));
    e.mem.u32(this.addr() + PLAY_TIME_ACCUMULATED)
}

// Typed from 00851cd0
pub fn fn_00851cd0(e: &mut Engine, this: Ptr) {
    let now = e.call(TICK_COUNT, &args![]).u32();
    let since = now.wrapping_sub(e.mem.u32(this.addr() + PLAY_TIME_MARK));
    let total = since.wrapping_add(e.mem.u32(this.addr() + PLAY_TIME_ACCUMULATED));
    e.mem.set_u32(this.addr() + PLAY_TIME_ACCUMULATED, total);
    typed_call!(FAMILY, 0x0085_1d10, fn_00851d10(e, this));
}

// Typed from 00851d10
pub fn fn_00851d10(e: &mut Engine, this: Ptr) {
    let now = e.call(TICK_COUNT, &args![]).u32();
    e.mem.set_u32(this.addr() + PLAY_TIME_MARK, now);
}

// Typed from 00851d30
pub fn fn_00851d30(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + QUEUED_AUTOSAVE, 1);
}

// Typed from 00851d50
pub fn fn_00851d50(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + QUEUED_FORCE, 1);
}

// Typed from 00851d70
pub fn fn_00851d70(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + QUEUED_SYSTEM, 1);
}

// Typed from 00851ef0
pub fn fn_00851ef0(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FILE_ENTRY_LOAD_DATA, &args![this]);
    e.mem.u32(this.addr() + 0x20)
}

// Typed from 00851f10
pub fn fn_00851f10(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FILE_ENTRY_LOAD_DATA, &args![this]);
    e.mem.u32(this.addr() + 0x24)
}

// Typed from 00851f30
pub fn fn_00851f30(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FILE_ENTRY_LOAD_DATA, &args![this]);
    e.mem.u32(this.addr() + 0x28)
}

// Typed from 00851f50
pub fn fn_00851f50(e: &mut Engine, _unused_this: u32) -> u32 {
    e.call(GAME_DATA_UTILITY, &args![]).u32()
}

// Typed from 00851f60
pub fn fn_00851f60(e: &mut Engine, this: Ptr, text: Ptr) {
    copy_string(e, this.addr() + 0x164, 0x100, text.addr());
}

// Typed from 00851f90
pub fn fn_00851f90(e: &mut Engine, this: Ptr, text: Ptr) {
    copy_string(e, this.addr() + 0x265, 0x80, text.addr());
}

// Typed from 00851fc0
pub fn fn_00851fc0(e: &mut Engine, this: Ptr, text: Ptr) {
    copy_string(e, this.addr() + 0x2e5, 0x400, text.addr());
}

// Typed from 00851ff0
pub fn fn_00851ff0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0x7e8, first);
    e.mem.set_u32(this.addr() + 0x7ec, second);
    e.mem.set_u32(this.addr() + 0x7f0, third);
}

// Typed from 00852030
pub fn fn_00852030(e: &mut Engine, this: Ptr, text: Ptr) {
    copy_string(e, this.addr() + 0x8f4, 0x100, text.addr());
}

// Typed from 00852060
pub fn fn_00852060(e: &mut Engine, this: Ptr, callback: u32) {
    e.mem.set_u32(this.addr() + 0x9f4, callback);
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0085_0bf0, fn_00850bf0(Ptr)),
        entry!(0x0085_10e0, fn_008510e0() -> u32),
        entry!(0x0085_1110, fn_00851110(u32) -> u32),
        entry!(0x0085_1230, fn_00851230(Ptr) -> bool),
        entry!(0x0085_1a20, fn_00851a20(Ptr, Ptr) -> bool),
        entry!(0x0085_1a60, fn_00851a60(Ptr, Ptr) -> bool),
        entry!(0x0085_1b00, fn_00851b00(Ptr, Ptr) -> bool),
        entry!(0x0085_1cb0, fn_00851cb0(Ptr) -> u32),
        entry!(0x0085_1cd0, fn_00851cd0(Ptr)),
        entry!(0x0085_1d10, fn_00851d10(Ptr)),
        entry!(0x0085_1d30, fn_00851d30(Ptr)),
        entry!(0x0085_1d50, fn_00851d50(Ptr)),
        entry!(0x0085_1d70, fn_00851d70(Ptr)),
        entry!(0x0085_1ef0, fn_00851ef0(Ptr) -> u32),
        entry!(0x0085_1f10, fn_00851f10(Ptr) -> u32),
        entry!(0x0085_1f30, fn_00851f30(Ptr) -> u32),
        entry!(0x0085_1f50, fn_00851f50(u32) -> u32),
        entry!(0x0085_1f60, fn_00851f60(Ptr, Ptr)),
        entry!(0x0085_1f90, fn_00851f90(Ptr, Ptr)),
        entry!(0x0085_1fc0, fn_00851fc0(Ptr, Ptr)),
        entry!(0x0085_1ff0, fn_00851ff0(Ptr, u32, u32, u32)),
        entry!(0x0085_2030, fn_00852030(Ptr, Ptr)),
        entry!(0x0085_2060, fn_00852060(Ptr, u32)),
    ]
}
