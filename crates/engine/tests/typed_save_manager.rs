//! The differential tests of the save family's `BGSSaveLoadManager` functions
//! (`engine_typed::save::manager` and `manager_ops`) against their translations.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save;

const TICK_COUNT: u32 = 0x0045_7fe0;

/// `typed_call!` addresses the manager functions reach: a test that runs one with its family
/// off lists them so the direct branch is accounted for.
const MANAGER_BY_ADDRESS: &[u32] = &[
    0x0085_0100,
    0x0085_0330,
    0x0085_0360,
    0x0085_03b0,
    0x0085_0760,
    0x0085_0a40,
    0x0085_0a90,
    0x0085_0b40,
    0x0085_0ba0,
    0x0085_0bf0,
    0x0085_0d60,
    0x0085_0ea0,
    0x0085_0ed0,
    0x0085_0fe0,
    0x0085_10e0,
    0x0085_1230,
    0x0085_1250,
    0x0085_1330,
    0x0085_1540,
    0x0085_15f0,
    0x0085_1620,
    0x0085_1680,
    0x0085_17c0,
    0x0085_18d0,
    0x0085_1980,
    0x0085_1a20,
    0x0085_1a60,
    0x0085_1b00,
    0x0085_1b40,
    0x0085_1bf0,
    0x0085_1cb0,
    0x0085_1cd0,
    0x0085_1d10,
    0x0085_1ef0,
    0x0085_1f10,
    0x0085_1f30,
    0x0085_1f50,
    0x0085_1f60,
    0x0085_1f90,
    0x0085_1fc0,
    0x0085_1ff0,
    0x0085_2030,
    0x0085_2060,
    0x0085_3a30,
];
const GAME_DATA_UTILITY: u32 = 0x00af_2e50;
const STRING_COPY: u32 = 0x0040_6d30;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The string copy the buffer setters reach.
fn world(e: &mut Engine) {
    e.register(STRING_COPY, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        ret(a[0])
    });
}

#[test]
fn save_00851cb0() {
    Diff::new(entry!(0x00851cb0, save::manager::fn_00851cb0(Ptr) -> u32))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            e.register(TICK_COUNT, |_, _| ret(150));
            let this = e.mem.alloc(0x800);
            e.mem.set_u32(this + 0x78c, 100);
            e.mem.set_u32(this + 0x790, 500);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851cd0() {
    Diff::new(entry!(0x00851cd0, save::manager::fn_00851cd0(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            e.register(TICK_COUNT, |_, _| ret(150));
            let this = e.mem.alloc(0x800);
            e.mem.set_u32(this + 0x78c, 100);
            e.mem.set_u32(this + 0x790, 500);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851d10() {
    Diff::new(entry!(0x00851d10, save::manager::fn_00851d10(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            e.register(TICK_COUNT, |_, _| ret(150));
            let this = e.mem.alloc(0x800);
            e.mem.set_u32(this + 0x78c, 100);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851d30() {
    Diff::new(entry!(0x00851d30, save::manager::fn_00851d30(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x38);
            e.mem.set_u8(this + 0x0f, 7);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851d50() {
    Diff::new(entry!(0x00851d50, save::manager::fn_00851d50(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x38);
            e.mem.set_u8(this + 0x10, 7);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851d70() {
    Diff::new(entry!(0x00851d70, save::manager::fn_00851d70(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x38);
            e.mem.set_u8(this + 0x11, 7);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851ef0() {
    Diff::new(entry!(0x00851ef0, save::manager::fn_00851ef0(Ptr) -> u32))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            // 00846900 is native now: a loaded entry makes it return at once.
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + 4, 1);
            e.mem.set_u32(this + 0x20, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851f10() {
    Diff::new(entry!(0x00851f10, save::manager::fn_00851f10(Ptr) -> u32))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            // 00846900 is native now: a loaded entry makes it return at once.
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + 4, 1);
            e.mem.set_u32(this + 0x24, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851f30() {
    Diff::new(entry!(0x00851f30, save::manager::fn_00851f30(Ptr) -> u32))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            // 00846900 is native now: a loaded entry makes it return at once.
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + 4, 1);
            e.mem.set_u32(this + 0x28, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851f50() {
    Diff::new(entry!(0x00851f50, save::manager::fn_00851f50(u32) -> u32))
        .family(&save::SAVE)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(GAME_DATA_UTILITY, |_, _| ret(0x1234));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851f60() {
    Diff::new(entry!(0x00851f60, save::manager::fn_00851f60(Ptr, Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x1000);
            let text = e.mem.alloc(16);
            e.mem.set_cstr(text, b"Hello");
            vec![this, text]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851f90() {
    Diff::new(entry!(0x00851f90, save::manager::fn_00851f90(Ptr, Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x1000);
            let text = e.mem.alloc(16);
            e.mem.set_cstr(text, b"Hello");
            vec![this, text]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851fc0() {
    Diff::new(entry!(0x00851fc0, save::manager::fn_00851fc0(Ptr, Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x1000);
            let text = e.mem.alloc(16);
            e.mem.set_cstr(text, b"Hello");
            vec![this, text]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851ff0() {
    Diff::new(entry!(
        0x00851ff0,
        save::manager::fn_00851ff0(Ptr, u32, u32, u32)
    ))
    .family(&save::SAVE)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x800);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_00852030() {
    Diff::new(entry!(0x00852030, save::manager::fn_00852030(Ptr, Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x1000);
            let text = e.mem.alloc(16);
            e.mem.set_cstr(text, b"Hello");
            vec![this, text]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00852060() {
    Diff::new(entry!(0x00852060, save::manager::fn_00852060(Ptr, u32)))
        .family(&save::SAVE)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0xa00);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

fn text(e: &mut Engine, s: &str) -> u32 {
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, s.as_bytes());
    p
}

#[test]
fn save_00850bf0() {
    Diff::new(entry!(0x00850bf0, save::manager::fn_00850bf0(Ptr)))
        .family(&save::SAVE)
        .setup(|e, _| {
            e.map(0x0120_2d98, 4);
            e.mem.set_u32(0x0120_2d98, 0x5000);
            e.register(0x0047_d0b0, |_, _| ret(0x6000));
            e.register(0x00c3_e340, |_, _| Ret::default());
            e.register(0x006e_bcd0, |_, _| Ret::default());
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_008510e0() {
    Diff::new(entry!(0x008510e0, save::manager::fn_008510e0() -> u32))
        .family(&save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011d_a4f0, 4);
            e.mem
                .set_u32(0x011d_a4f0, if c.word(0) != 0 { 0x7000 } else { 0 });
            e.register(0x0076_5340, |_, a| ret(a[0] + 1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851110() {
    Diff::new(entry!(0x00851110, save::manager::fn_00851110(u32) -> u32))
        .family(&save::SAVE)
        .inputs(&[Input::Word])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn save_00851230() {
    Diff::new(entry!(0x00851230, save::manager::fn_00851230(Ptr) -> bool))
        .family(&save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x38);
            e.mem.set_u32(this + 0x14, c.word(0).wrapping_mul(0x1234));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The save-name constants and the string helpers the name checks reach.
fn names_world(e: &mut Engine) {
    e.map(0x0107_f000, 0x1000);
    e.mem.set_cstr(0x0107_fae0, b"autosave");
    e.mem.set_cstr(0x0107_fad4, b"quicksave");
    e.mem.set_cstr(0x0107_faec, b"systemsave");
    e.register(0x0044_a670, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(0x0045_64f0, |e, a| {
        let left = e.mem.cstr(a[0]);
        let right = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let order = left.iter().take(n).cmp(right.iter().take(n));
        ret(match order {
            core::cmp::Ordering::Less => (-1i32) as u32,
            core::cmp::Ordering::Equal => 0,
            core::cmp::Ordering::Greater => 1,
        })
    });
}

#[test]
fn save_00851a20() {
    Diff::new(entry!(0x00851a20, save::manager::fn_00851a20(Ptr, Ptr) -> bool))
        .family(&save::SAVE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            names_world(e);
            let name = match c.word(0) {
                0 => 0,
                1 => text(e, "autosave 1"),
                2 => text(e, "my save"),
                _ => text(e, "autosave"),
            };
            vec![e.mem.alloc(4), name]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851a60() {
    Diff::new(entry!(0x00851a60, save::manager::fn_00851a60(Ptr, Ptr) -> bool))
        .family(&save::SAVE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            names_world(e);
            let name = match c.word(0) {
                0 => 0,
                1 => text(e, "quicksave 1"),
                2 => text(e, "my save"),
                _ => text(e, "quicksave"),
            };
            vec![e.mem.alloc(4), name]
        })
        .run()
        .assert_same();
}

#[test]
fn save_00851b00() {
    Diff::new(entry!(0x00851b00, save::manager::fn_00851b00(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0085_1cd0, 0x0085_1d10])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            names_world(e);
            let name = match c.word(0) {
                0 => 0,
                1 => text(e, "systemsave 1"),
                2 => text(e, "my save"),
                _ => text(e, "systemsave"),
            };
            vec![e.mem.alloc(4), name]
        })
        .run()
        .assert_same();
}

// ---- The manager's save and load operations (misc-008, manager_ops) ----

/// Where the stand-ins keep their answers.
const OPS: u32 = 0x0300_0000;

const MANAGER_INSTANCE: u32 = 0x011d_e134;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const PLAYER: u32 = 0x011d_ea3c;
const MAIN: u32 = 0x011d_ea0c;
const WORLD: u32 = 0x011d_ea10;
const INTERFACE_MANAGER: u32 = 0x011d_ea24;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
const FADER_MANAGER: u32 = 0x011d_8804;
const FADE_SETTING: u32 = 0x011c_3e7c;
const IO_MANAGER: u32 = 0x0120_2d98;
const QUIET_LOAD_SETTING: u32 = 0x011d_e248;
const RETRY_NAME: u32 = 0x011d_e138;
const RETRY_DEVICE_ID: u32 = 0x011a_224c;
const RETRY_FLAG: u32 = 0x011d_e23c;
const BACKUP_COUNT_SETTING: u32 = 0x011d_e2c8;
const SETTING_PLAYER_NAME: u32 = 0x011d_3954;
const SETTING_CELL_NAME: u32 = 0x011d_4f78;
const SETTING_LEVEL_LABEL: u32 = 0x011d_3b2c;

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
const SETTING_VALUE: u32 = 0x0040_3df0;
const SETTING_VALUE_COPY: u32 = 0x004c_69f0;
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_INT: u32 = 0x0043_d4d0;
const MESSAGE_BOX_RESULT: u32 = 0x0070_3fa0;
const PATH_MANAGER: u32 = 0x0047_d0b0;
const AUDIO: u32 = 0x0045_3a70;
const FRAME_SECONDS: u32 = 0x0045_3850;
const SKY_UPDATE: u32 = 0x0063_ac70;
const PLAYER_NAME: u32 = 0x0055_d520;
const PLAYER_LOCATION_NAME: u32 = 0x0057_8870;
const PLAYER_STATE: u32 = 0x004f_8960;
const PLAYER_CANNOT_SAVE: u32 = 0x0093_a740;
const VATS_ACTIVE: u32 = 0x0052_5430;
const MENU_COUNT: u32 = 0x0070_2440;
const MENU_ID_AT: u32 = 0x0070_2400;
const LIST_MENU: u32 = 0x011d_a4f0;
const LIST_MENU_COUNT: u32 = 0x0076_5340;
const OPEN_SAVE_FILE: u32 = 0x0085_0030;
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
const CONSOLE_IS_VISIBLE: u32 = 0x0070_3d50;
const INTERFACE_GET: u32 = 0x004b_7210;
const BSSTRING_CONSTRUCT: u32 = 0x0040_37b0;
const BSSTRING_DESTRUCT: u32 = 0x0040_37d0;
const BSSTRING_SET: u32 = 0x0040_37f0;
const BSSTRING_LENGTH: u32 = 0x0040_48e0;
const CONTENT_CLOSE: u32 = 0x0084_ff90;
const SAVE_FOLDER_PATH: u32 = 0x0084_ff30;
const SAVE_FILE_DESTRUCT: u32 = 0x0084_62c0;
const SAVE_FILE_IS_OPEN: u32 = 0x0084_63c0;
const FILE_ENTRY_CONSTRUCT: u32 = 0x0084_65b0;
const FILE_ENTRY_DESTRUCT: u32 = 0x0084_6690;
const FILE_ENTRY_LOAD: u32 = 0x0084_6a20;
const FILE_ENTRY_TEST_A: u32 = 0x0084_6ad0;
const FILE_ENTRY_IS_AUTOSAVE: u32 = 0x0084_6af0;
const FILE_ENTRY_TEST_B: u32 = 0x0084_6b10;
const FILE_ENTRY_SAVE_NUMBER: u32 = 0x007d_6950;
const LIST_SORT: u32 = 0x0083_fd60;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_COUNT: u32 = 0x005a_e380;
const DELETE_FILE: u32 = 0x00fd_f0d4;
const GET_USER_NAME: u32 = 0x00fd_f014;
const GET_LOCAL_TIME: u32 = 0x00fd_f0d8;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_NEXT_FILE: u32 = 0x00fd_f068;
const FIND_CLOSE: u32 = 0x00fd_f064;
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
const SET_WORD_AT_20: u32 = 0x0050_f9c0;
const GAME_DATA_BUSY: u32 = 0x004f_1540;
const DEBUG_PRINT: u32 = 0x0084_cbd0;
const GUARD_DATA: u32 = 0x0040_8d60;
const GUARD_SET: u32 = 0x004d_e2d0;

const EMPTY_STRING: u32 = 0x0101_1584;
const NOTICE_SECONDS: u32 = 0x0101_62c0;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const WILDCARD: u32 = 0x0101_ffbc;
const SPACE: u32 = 0x0102_0770;
const COPY_DASH: u32 = 0x0103_45e0;
const COPY_LOCATION: u32 = 0x0104_47cc;
const COPY_SLASH: u32 = 0x0106_3cbc;
const BACKUP_EXTENSION: u32 = 0x0107_facc;
const SAVE_EXTENSION: u32 = 0x0107_6e74;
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
const EXE_VERSION: u32 = 0x0107_6e68;
const COPY_FOLDER: u32 = 0x0107_fd90;
const COPY_PATH_FORMAT: u32 = 0x0101_996c;
const COPY_BUFFER_NAME: u32 = 0x0107_fca4;
const COPY_TITLE: u32 = 0x0107_fabc;
const COPY_TEXT_FORMAT: u32 = 0x0107_fc90;
const COPY_IMAGE: u32 = 0x0107_fc74;
const COPY_PROGRESS: u32 = 0x0107_fd60;
const COPY_READ_FAILED: u32 = 0x0107_fd08;
const COPY_OPEN_FAILED: u32 = 0x0107_fcb0;
const NAME_PREFIX_ALTERNATE: u32 = 0x011d_3ed4;
const NAME_PREFIX_GENERATED: u32 = 0x011d_4060;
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

fn put(e: &mut Engine, at: u32, s: &str) {
    e.mem.set_cstr(at, s.as_bytes());
}

/// The addresses whose stand-in does nothing and answers 0.
const IDLE_CALLEES: &[u32] = &[
    0x0044_8420,
    0x0044_8620,
    0x0045_7d70,
    0x0045_9a00,
    0x0048_3710,
    0x004b_a8d0,
    0x0052_7fc0,
    0x005a_9d60,
    0x005a_e270,
    0x005b_4940,
    0x005f_5880,
    0x006c_0720,
    0x006c_3640,
    0x006c_39c0,
    0x006e_bc50,
    0x006e_bc70,
    0x006e_bcd0,
    0x006e_bcf0,
    0x006f_ca90,
    0x0070_0960,
    0x0070_3e10,
    0x0070_52f0,
    0x0071_4d70,
    0x0078_cfc0,
    0x007d_0bb0,
    0x007d_0bd0,
    0x0083_0660,
    0x0084_cc40,
    0x0086_5c10,
    0x0086_f670,
    0x0086_f6a0,
    0x0087_7430,
    0x0093_e770,
    0x0097_7660,
    0x009c_6c30,
    0x009c_8950,
    0x009c_a410,
    0x00aa_4db0,
    0x00ad_7230,
    0x00ad_7740,
    0x00ad_84e0,
    0x00ad_8740,
    0x00c3_e310,
    0x00c3_e340,
    0x0070_3fa0,
    0x0070_1450,
    0x0070_5ea0,
    0x0040_fca0,
];

/// The world of the manager's operations: its globals, the exe's constant strings and the default
/// stand-ins of every function they call. A test registers over the ones it wants different.
fn ops_world(e: &mut Engine) {
    e.map(OPS, 0x1000);
    for (at, len) in [
        (0x0101_0000, 0x7_0000),
        (0x011a_0000, 0x1_0000),
        (0x011c_0000, 0x1_0000),
        (0x011d_0000, 0x1_0000),
        (0x011e_0000, 0x1_0000),
        (0x011f_0000, 0x1_0000),
        (0x0120_0000, 0x1_0000),
    ] {
        e.map(at, len);
    }
    for (at, s) in [
        (EMPTY_STRING, ""),
        (TWO_STRINGS_FORMAT, "%s %s"),
        (WILDCARD, "*"),
        (SPACE, " "),
        (BACKUP_EXTENSION, ".bak"),
        (SAVE_EXTENSION, ".fos"),
        (QUICKSAVE_NAME, "quicksave"),
        (AUTOSAVE_NAME, "autosave"),
        (SYSTEMSAVE_NAME, "systemsave"),
        (NEWER_VERSION_MESSAGE, "newer %i %i"),
        (OUTDATED_VERSION_MESSAGE, "outdated %i %i"),
        (
            VERSION_INFO_FORMAT,
            "%s - %s, EXE Version: %s, Save Version %i.%i",
        ),
        (LOCAL_TIME_FORMAT, "%d/%d/%02d %02d:%02d:%02d"),
        (SAVE_NAME_FORMAT, "%s %i - %s, %s, %s"),
        (FORBIDDEN_NAME_CHARACTERS, "\t\\/:*<>?|\"+=@^[]`;"),
        (PLAY_TIME_FORMAT, "%02i.%02i.%02i"),
        (PLAY_TIME_FORMAT_LONG, "%03i.%02i.%02i"),
        (EXE_VERSION, "1.4.0.525"),
        (COPY_FOLDER, "Saves\\"),
        (COPY_SLASH, "\\"),
        (COPY_PATH_FORMAT, "%s%s"),
        (COPY_BUFFER_NAME, "SAVEBACK"),
        (COPY_TITLE, "-SAVE-"),
        (COPY_LOCATION, "Wasteland"),
        (COPY_DASH, "-"),
        (COPY_TEXT_FORMAT, "%s %s %i %s %s %s"),
        (COPY_IMAGE, "SAVEBACK.PNG"),
        (COPY_PROGRESS, "Copying "),
        (COPY_READ_FAILED, "read failed: "),
        (COPY_OPEN_FAILED, "open failed: "),
        (NAME_PREFIX_ALTERNATE, "Save"),
        (NAME_PREFIX_GENERATED, "Save"),
    ] {
        put(e, at, s);
    }
    e.mem.set_f32(NOTICE_SECONDS, 2.0);
    e.mem.set_f32(FADE_SETTING + 4, 1.5);

    e.register(STRING_COPY, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        ret(a[0])
    });
    // Bounded by the destination's size: a stack buffer the game never cleared starts
    // with whatever was there, and the walk must not leave the mapped stack.
    e.register(STRING_APPEND, |e, a| {
        let (destination, size) = (a[0], a[1]);
        let mut used = 0;
        while used < size && e.mem.u8(destination + used) != 0 {
            used += 1;
        }
        let source = e.mem.cstr(a[2]);
        let room = size.saturating_sub(used).saturating_sub(1);
        for (i, byte) in source.iter().take(room as usize).enumerate() {
            e.mem.set_u8(destination + used + i as u32, *byte);
        }
        ret(destination)
    });
    e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(FORMAT, |e, a| {
        e.mem.set_cstr(a[0], b"fmt");
        ret(3)
    });
    e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(FREE, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    e.register(STRING_COMPARE, |e, a| {
        let order = e.mem.cstr(a[0]).cmp(&e.mem.cstr(a[1]));
        ret(match order {
            core::cmp::Ordering::Less => (-1i32) as u32,
            core::cmp::Ordering::Equal => 0,
            core::cmp::Ordering::Greater => 1,
        })
    });
    e.register(STRING_COMPARE_IGNORE_CASE, |e, a| {
        let (x, y) = (
            String::from_utf8_lossy(&e.mem.cstr(a[0])).to_lowercase(),
            String::from_utf8_lossy(&e.mem.cstr(a[1])).to_lowercase(),
        );
        let order = x.cmp(&y);
        ret(match order {
            core::cmp::Ordering::Less => (-1i32) as u32,
            core::cmp::Ordering::Equal => 0,
            core::cmp::Ordering::Greater => 1,
        })
    });
    e.register(STRING_COMPARE_PREFIX, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        let n = a[2] as usize;
        let same = x.len() >= n && y.len() >= n && x[..n] == y[..n];
        ret(!same as u32)
    });
    e.register(STRING_FIND_CHARACTER, |e, a| {
        let set = e.mem.cstr(a[0]);
        ret(set.contains(&(a[1] as u8)) as u32)
    });
    e.register(MEMORY_SET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    for getter in [SETTING_VALUE, SETTING_VALUE_COPY] {
        e.register(getter, |e, a| {
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 4) })
        });
    }
    e.register(SETTING_INT, |_, a| ret(a[0]));
    e.register(SETTING_FLOAT, |_, a| ret(a[0] + 4));
    e.register(FILE_ACCESS, |_, _| ret(u32::MAX));
    e.register(FILE_RENAME, |_, _| ret(0));
    e.register(DELETE_FILE, |_, _| ret(1));
    e.register(BSSTRING_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u16(a[0] + 4, 0);
        e.mem.set_u16(a[0] + 6, 0);
        Ret::default()
    });
    e.register(BSSTRING_DESTRUCT, |_, _| Ret::default());
    e.register(BSSTRING_SET, |e, a| {
        let len = e.mem.cstr(a[1]).len() as u16;
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u16(a[0] + 4, len);
        e.mem.set_u16(a[0] + 6, len);
        Ret::default()
    });
    e.register(BSSTRING_LENGTH, |e, a| ret(e.mem.u16(a[0] + 4) as u32));

    for addr in IDLE_CALLEES {
        e.register(*addr, |_, _| Ret::default());
    }
    for addr in [
        GUARD_SET,
        FILE_ENTRY_FILL,
        FILE_ENTRY_MARK,
        SET_WORD_AT_20,
        DEBUG_PRINT,
        0x0084_6900,
        FILE_ENTRY_CONSTRUCT,
        FILE_ENTRY_LOAD,
        LIST_ADD_HEAD,
        LIST_SORT,
        LIST_CLEAR,
        LIST_DELETE,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    for addr in [
        SAVE_FILE_DESTRUCT,
        FILE_ENTRY_DESTRUCT,
        GAME_SAVE,
        GAME_CLEANUP_EXPIRED_DATA,
        GAME_SET_FLAG,
        HISTORY_REWIND,
        SAVE_HEADER,
        0x005b_b4d0,
        0x0057_5d70,
        0x00a2_5920,
        TICK_COUNT,
        FRAME_SECONDS,
        SKY_UPDATE,
        VATS_ACTIVE,
        PLAYER_STATE,
        PLAYER_CANNOT_SAVE,
        MENU_COUNT,
        MENU_ID_AT,
        PLAYER_NAME,
        MESSAGE_BOX_RESULT,
        CONSOLE_IS_VISIBLE,
        INTERFACE_GET,
    ] {
        e.register(addr, |_, _| ret(0));
    }
    e.register(PLAYER_LOCATION_NAME, |e, a| {
        e.mem.set_u32(a[1], 0);
        Ret::default()
    });
    e.register(CONTENT_CLOSE, |e, a| {
        let mut s = e.mem.cstr(a[1]);
        if a[3] != 0 {
            s.extend(b".tmp");
        }
        e.mem.set_cstr(a[2], &s);
        Ret::default()
    });
    for setting in [
        MESSAGE_SETTING_CANNOT_SAVE,
        MESSAGE_SETTING_SAVING,
        MESSAGE_SETTING_SAVE_FAILED,
        MESSAGE_SETTING_QUICKSAVING,
        MESSAGE_SETTING_QUICKLOADING,
        MESSAGE_SETTING_LOAD_FAILED,
        MESSAGE_SETTING_BUTTON_YES,
        MESSAGE_SETTING_BUTTON_NO,
        MESSAGE_SETTING_BUTTON_OK,
        MESSAGE_SETTING_CORRUPT_SAVE,
        NAME_PREFIX_ALTERNATE,
        NAME_PREFIX_GENERATED,
        SETTING_PLAYER_NAME,
        SETTING_CELL_NAME,
        SETTING_LEVEL_LABEL,
    ] {
        e.mem.set_u32(setting + 4, EMPTY_STRING);
    }
    // The globals' default objects.
    e.register(PATH_MANAGER, |_, _| ret(OPS + 0x100));
    e.register(AUDIO, |_, _| ret(OPS + 0x200));
    e.register(GAME_HISTORY, |_, _| ret(OPS + 0x300));
    e.register(HISTORY_SIZE, |_, _| ret(0x40));
    e.register(OPEN_SAVE_FILE, |e, _| {
        let path = e.mem.alloc(0x20);
        e.mem.set_cstr(path, b"saves\\save1.fos");
        let file = e.mem.alloc(0x110);
        e.mem.set_u32(file, path);
        ret(file)
    });
    e.register(SAVE_FILE_IS_OPEN, |_, _| ret(1));
    e.register(LOAD_HEADER, |_, _| ret(0x30));
    e.register(GAME_LOAD, |_, _| ret(1));
    e.register(GAME_FLAG_IS_SET, |_, _| ret(0));
    e.register(GUARD_DATA, |_, _| ret(OPS + 0x400));
    e.register(0x0040_8d60, |_, a| ret(a[0]));
    e.mem.set_u8(QUIET_LOAD_SETTING, 1);
    e.mem.set_u8(RETRY_FLAG, 0);
    // The two path manager waits end at once.
    e.register(0x006e_bc90, |_, _| ret(1));
    e.register(0x006e_bcb0, |_, _| ret(1));
    // One save entry in the folder and one directory file, unless a test says otherwise.
    e.register(FIND_FIRST_FILE, |_, _| ret(u32::MAX));
    e.register(FIND_NEXT_FILE, |_, _| ret(0));
    e.register(FIND_CLOSE, |_, _| Ret::default());
    e.register(GAME_DATA_BUSY, |_, _| ret(0));
}

#[test]
fn save_00847dd0() {
    Diff::new(entry!(0x00847dd0, save::manager_ops::fn_00847dd0(Ptr)))
        .setup(|e, _| {
            ops_world(e);
            vec![e.mem.alloc(0x10)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850330() {
    Diff::new(entry!(0x00850330, save::manager_ops::fn_00850330(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            ops_world(e);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850360() {
    Diff::new(entry!(
        0x00850360,
        save::manager_ops::fn_00850360(Ptr, Ptr, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        ops_world(e);
        let this = e.mem.alloc(0x40);
        let name = text(e, "save1");
        vec![this, name, c.word(0)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_008515f0() {
    Diff::new(entry!(0x008515f0, save::manager_ops::fn_008515f0(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            ops_world(e);
            vec![e.mem.alloc(0x80), c.word(0)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850ea0() {
    Diff::new(entry!(0x00850ea0, save::manager_ops::fn_00850ea0(Ptr, Ptr)))
        .setup(|e, _| {
            ops_world(e);
            let game = e.mem.alloc(0x40);
            e.mem.set_u32(SAVE_LOAD_GAME, game);
            vec![e.mem.alloc(4), e.mem.alloc(0x40)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850ba0() {
    Diff::new(entry!(0x00850ba0, save::manager_ops::fn_00850ba0(Ptr)))
        .setup(|e, _| {
            ops_world(e);
            // The path manager reports "not stopped" once, then "stopped".
            e.mem.set_u32(OPS + 4, 0);
            e.register(0x006e_bc90, |e, _| {
                let n = e.mem.u32(OPS + 4);
                e.mem.set_u32(OPS + 4, n + 1);
                ret(n)
            });
            e.mem.set_u32(IO_MANAGER, OPS + 0x80);
            vec![e.mem.alloc(4)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850c20() {
    Diff::new(entry!(0x00850c20, save::manager_ops::fn_00850c20(Ptr)))
        .setup(|e, _| {
            ops_world(e);
            e.mem.set_u32(OPS + 4, 0);
            e.register(0x006e_bcb0, |e, _| {
                let n = e.mem.u32(OPS + 4);
                e.mem.set_u32(OPS + 4, n + 1);
                ret(n)
            });
            e.mem.set_u32(EXTERIOR_CELL_LOADER, OPS + 0x80);
            e.mem.set_u32(MODEL_LOADER, OPS + 0x90);
            e.mem.set_u32(PLAYER, OPS + 0xa0);
            e.mem.set_u32(WORLD, OPS + 0xb0);
            vec![e.mem.alloc(4)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850d60() {
    Diff::new(entry!(0x00850d60, save::manager_ops::fn_00850d60(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            ops_world(e);
            let s = c.word(0);
            e.mem.set_u32(OPS, s);
            e.register(0x0057_5d70, |e, _| ret(e.mem.u32(OPS) & 1));
            e.register(0x00a2_5920, |e, _| ret(e.mem.u32(OPS) & 2));
            e.register(0x0058_6170, |_, _| ret(OPS + 0x700));
            let player = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x200);
            e.mem.set_u32(player, vtable);
            e.mem.set_u32(vtable + 0x1f4, 0x00ff_1000);
            e.register(0x00ff_1000, |_, _| ret(0x4321));
            e.mem.set_u32(PLAYER, player);
            e.mem.set_u32(MAIN, OPS + 0x100);
            e.mem.set_u32(WORLD, OPS + 0x200);
            e.mem.set_u32(MODEL_LOADER, OPS + 0x300);
            e.mem.set_u32(FADER_MANAGER, OPS + 0x400);
            vec![e.mem.alloc(4)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00851120() {
    Diff::new(entry!(
        0x00851120,
        save::manager_ops::bgssaveloadmanager_get_version_info(Ptr, Ptr, u32)
    ))
    .setup(|e, _| {
        ops_world(e);
        e.register(GET_USER_NAME, |e, a| {
            e.mem.set_cstr(a[0], b"tester");
            ret(6)
        });
        e.register(GET_LOCAL_TIME, |e, a| {
            e.mem.set_u16(a[0], 2026);
            e.mem.set_u16(a[0] + 2, 12);
            e.mem.set_u16(a[0] + 6, 7);
            e.mem.set_u16(a[0] + 8, 10);
            e.mem.set_u16(a[0] + 10, 30);
            e.mem.set_u16(a[0] + 12, 45);
            Ret::default()
        });
        let buffer = e.mem.alloc(0x104);
        vec![e.mem.alloc(4), buffer, 0x104]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_008518d0() {
    Diff::new(entry!(
        0x008518d0,
        save::manager_ops::bgssaveloadmanager_scrub_file_name(Ptr, Ptr)
    ))
    .setup(|e, _| {
        ops_world(e);
        let name = e.mem.alloc(0x40);
        e.mem.set_cstr(name, b"a/b\\c:d*e?f\"g\x01h~i");
        vec![e.mem.alloc(4), name]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851980() {
    Diff::new(entry!(
        0x00851980,
        save::manager_ops::bgssaveloadmanager_is_save_file_name_generated(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        ops_world(e);
        let prefix = text(e, "Save");
        e.mem.set_u32(NAME_PREFIX_GENERATED + 4, prefix);
        let name = match c.word(0) {
            0 => 0,
            1 => text(e, "Save 3 - here"),
            _ => text(e, "Other"),
        };
        vec![e.mem.alloc(4), name]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851aa0() {
    Diff::new(entry!(0x00851aa0, save::manager_ops::fn_00851aa0(Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            ops_world(e);
            let prefix = text(e, "Save");
            e.mem.set_u32(NAME_PREFIX_GENERATED + 4, prefix);
            let name = match c.word(0) {
                0 => 0,
                1 => text(e, "Save 1"),
                2 => text(e, "autosave 1"),
                3 => text(e, "quicksave"),
                4 => text(e, "systemsave"),
                _ => text(e, "my save"),
            };
            vec![e.mem.alloc(4), name]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00851b40() {
    Diff::new(entry!(
        0x00851b40,
        save::manager_ops::bgssaveloadmanager_get_player_location_name(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        ops_world(e);
        let location = if c.word(0) != 0 {
            text(e, "Goodsprings")
        } else {
            0
        };
        e.mem.set_u32(OPS, location);
        e.register(PLAYER_LOCATION_NAME, |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(OPS));
            Ret::default()
        });
        let buffer = e.mem.alloc(0x104);
        vec![e.mem.alloc(4), buffer]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851bf0() {
    Diff::new(entry!(
        0x00851bf0,
        save::manager_ops::bgssaveloadmanager_get_play_time_string(Ptr, Ptr, bool)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        ops_world(e);
        e.register(TICK_COUNT, |_, _| ret(250));
        let player = e.mem.alloc(0x800);
        e.mem.set_u32(player + 0x78c, 100);
        e.mem.set_u32(player + 0x790, 3_723_000);
        e.mem.set_u32(PLAYER, player);
        let buffer = e.mem.alloc(0x104);
        vec![e.mem.alloc(4), buffer, c.word(0)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00850fe0() {
    Diff::new(entry!(0x00850fe0, save::manager_ops::fn_00850fe0(Ptr, bool) -> bool))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
            Input::Flag,
        ])
        .setup(|e, c| {
            ops_world(e);
            let s = c.word(0);
            e.mem.set_u32(OPS, s);
            let player = if s == 0 { 0 } else { e.mem.alloc(0x10) };
            e.mem.set_u32(PLAYER, player);
            e.register(PLAYER_STATE, |e, _| {
                ret(match e.mem.u32(OPS) {
                    1 => 2,
                    2 => 1,
                    _ => 0,
                })
            });
            e.register(PLAYER_CANNOT_SAVE, |e, _| ret((e.mem.u32(OPS) == 3) as u32));
            e.register(VATS_ACTIVE, |e, _| ret((e.mem.u32(OPS) == 4) as u32));
            e.register(MENU_COUNT, |e, _| {
                ret(if e.mem.u32(OPS) >= 5 { 1 } else { 0 })
            });
            e.register(MENU_ID_AT, |e, _| {
                ret(match e.mem.u32(OPS) {
                    5 => 0,
                    6 => 3,
                    7 => 0x3f5,
                    8 | 9 | 12 => 0x3e9,
                    10 => 0x400,
                    _ => 1,
                })
            });
            let menu = if s == 8 || s == 9 {
                e.mem.alloc(0x50)
            } else {
                0
            };
            e.mem.set_u32(LIST_MENU, menu);
            e.register(LIST_MENU_COUNT, |e, _| ret((e.mem.u32(OPS) == 9) as u32));
            vec![e.mem.alloc(4), c.word(1)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850ed0() {
    Diff::new(entry!(
        0x00850ed0,
        save::manager_ops::bgssaveloadmanager_load_game_header(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0x2f, 0x30, 0, 0x31])])
    .setup(|e, c| {
        ops_world(e);
        e.mem.set_u32(OPS, c.word(0));
        e.register(LOAD_HEADER, |e, _| ret(e.mem.u32(OPS)));
        for setting in [
            MESSAGE_SETTING_CORRUPT_SAVE,
            MESSAGE_SETTING_BUTTON_OK,
            OUTDATED_VERSION_MESSAGE,
            NEWER_VERSION_MESSAGE,
        ] {
            e.mem.set_u32(setting + 4, EMPTY_STRING);
        }
        vec![e.mem.alloc(4), e.mem.alloc(0x40)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851250() {
    Diff::new(entry!(
        0x00851250,
        save::manager_ops::fn_00851250(Ptr, Ptr, i32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        ops_world(e);
        let this = e.mem.alloc(0x40);
        let name: Ptr = if c.word(0) == 0 {
            Ptr::NULL
        } else {
            Ptr::new(text(e, "save name"))
        };
        let current = match c.word(0) {
            2 => text(e, "save name"),
            3 => text(e, "other"),
            _ => 0,
        };
        e.mem.set_u32(this + 0x14, current);
        vec![this, name.addr(), 7]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

/// The manager and globals the save paths read.
fn save_world(e: &mut Engine) -> u32 {
    ops_world(e);
    let manager = e.mem.alloc(0x40);
    e.mem.set_u32(MANAGER_INSTANCE, manager);
    let game = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, game);
    e.mem.set_u32(PLAYER, 0);
    e.mem.set_u32(MAIN, OPS + 0x100);
    e.mem.set_u32(WORLD, OPS + 0x120);
    e.mem.set_u32(FADER_MANAGER, OPS + 0x140);
    e.mem.set_u32(IO_MANAGER, OPS + 0x160);
    e.mem.set_u32(manager + 0x08, 1);
    manager
}

/// The manager and globals the load paths read.
fn load_world(e: &mut Engine) -> u32 {
    ops_world(e);
    let manager = e.mem.alloc(0x40);
    e.mem.set_u32(MANAGER_INSTANCE, manager);
    let game = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, game);
    e.mem.set_u32(MAIN, OPS + 0x100);
    e.mem.set_u32(PLAYER, 0);
    e.mem.set_u32(INTERFACE_MANAGER, OPS + 0x120);
    e.mem.set_u32(WORLD, OPS + 0x140);
    e.mem.set_u32(FADER_MANAGER, OPS + 0x160);
    for setting in [
        MESSAGE_SETTING_LOAD_FAILED,
        MESSAGE_SETTING_BUTTON_YES,
        MESSAGE_SETTING_BUTTON_NO,
    ] {
        e.mem.set_u32(setting + 4, EMPTY_STRING);
    }
    manager
}

#[test]
fn save_00850760() {
    Diff::new(entry!(
        0x00850760,
        save::manager_ops::fn_00850760(Ptr, Ptr, u32, u8, u8) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let manager = load_world(e);
        let s = c.word(0);
        let file = e.mem.alloc(0x110);
        let path = text(e, "saves\\save1.fos");
        e.mem.set_u32(file, path);
        e.register_double(OPEN_SAVE_FILE, move |e, _| {
            ret(if e.mem.u32(OPS) == 6 { 0 } else { file })
        });
        e.mem.set_u32(OPS, s);
        e.register(GAME_LOAD, |e, _| ret((e.mem.u32(OPS) != 1) as u32));
        e.register(SAVE_FILE_IS_OPEN, |e, _| ret((e.mem.u32(OPS) != 2) as u32));
        e.register(LOAD_HEADER, |e, _| {
            ret(if e.mem.u32(OPS) == 3 { 0 } else { 0x30 })
        });
        e.register(CONSOLE_IS_VISIBLE, |e, _| ret((e.mem.u32(OPS) == 4) as u32));
        let name: Ptr = if s == 5 {
            Ptr::NULL
        } else {
            Ptr::new(text(e, "save1"))
        };
        vec![manager, name.addr(), 0xffff_ffff, 0, 1]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00850720() {
    Diff::new(entry!(0x00850720, save::manager_ops::fn_00850720()))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            load_world(e);
            e.mem.set_u32(OPS, c.word(0));
            e.mem.set_u32(RETRY_DEVICE_ID, 0xffff_ffff);
            e.mem.set_u8(RETRY_FLAG, 0);
            put(e, RETRY_NAME, "retry");
            e.register(MESSAGE_BOX_RESULT, |e, _| ret(e.mem.u32(OPS) & 0xff));
            vec![]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_008509a0() {
    Diff::new(entry!(0x008509a0, save::manager_ops::fn_008509a0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let manager = save_world(e);
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_008509f0() {
    Diff::new(entry!(0x008509f0, save::manager_ops::fn_008509f0(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let manager = load_world(e);
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850a40() {
    Diff::new(entry!(0x00850a40, save::manager_ops::fn_00850a40(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let manager = save_world(e);
            e.mem.set_u8(manager + 0x0f, 1);
            e.mem.set_u8(manager + 0x0e, 1);
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850a90() {
    Diff::new(entry!(0x00850a90, save::manager_ops::fn_00850a90(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let manager = save_world(e);
            e.mem.set_u8(manager + 0x11, 1);
            e.mem.set_u8(manager + 0x0e, 1);
            e.mem.set_u32(PLAYER, OPS + 0x180);
            e.register(PLAYER_NAME, |_, _| ret(EMPTY_STRING));
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00850b40() {
    Diff::new(entry!(0x00850b40, save::manager_ops::fn_00850b40(Ptr)))
        .setup(|e, _| {
            ops_world(e);
            e.mem.set_u32(PLAYER, OPS + 0x180);
            e.mem.set_u32(MANAGER_INSTANCE, OPS + 0x1c0);
            e.register(PLAYER_NAME, |_, _| ret(EMPTY_STRING));
            let buffer = e.mem.alloc(0x104);
            vec![buffer]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_008512f0() {
    Diff::new(entry!(
        0x008512f0,
        save::manager_ops::bgssaveloadmanager_load_most_recent_save_game(Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let manager = load_world(e);
        let recent = if c.word(0) != 0 { text(e, "recent") } else { 0 };
        e.mem.set_u32(manager + 0x14, recent);
        e.mem.set_u32(manager + 0x18, 0xffff_ffff);
        vec![manager]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00850100() {
    Diff::new(entry!(
        0x00850100,
        save::manager_ops::bgssaveloadmanager_close_save_file(Ptr, Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, c| {
        ops_world(e);
        e.mem.set_u32(OPS, c.word(1));
        e.mem.set_u32(BACKUP_COUNT_SETTING, 2);
        e.register(SETTING_INT, |_, a| ret(a[0]));
        e.register(FILE_ACCESS, |e, _| {
            ret(if e.mem.u32(OPS) != 0 { 0 } else { u32::MAX })
        });
        let file = e.mem.alloc(0x110);
        let path = text(e, "saves\\save1.fos");
        e.mem.set_u32(file, path);
        vec![e.mem.alloc(0x40), file, c.word(0)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_008467e0() {
    Diff::new(entry!(
        0x008467e0,
        save::manager_ops::bgssaveloadmanager_remove_save_game(Ptr)
    ))
    .setup(|e, _| {
        ops_world(e);
        let manager = e.mem.alloc(0x40);
        e.mem.set_u32(MANAGER_INSTANCE, manager);
        let entry = e.mem.alloc(0x7c);
        let name = text(e, "save1");
        e.mem.set_u32(entry, name);
        e.mem.set_u32(entry + 0x34, 0xffff_ffff);
        let list = e.mem.alloc(8);
        e.mem.set_u32(manager, list);
        e.register(LIST_REMOVE, |e, a| {
            let replacement = e.mem.alloc(0x7c);
            e.mem.set_u32(a[1], replacement);
            Ret::default()
        });
        e.register(LIST_COUNT, |_, _| ret(3));
        vec![entry]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_008503b0() {
    Diff::new(entry!(
        0x008503b0,
        save::manager_ops::bgssaveloadmanager_save_game(Ptr, Ptr, u32, bool) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let manager = save_world(e);
        let s = c.word(0);
        e.mem.set_u32(OPS, s);
        let file = e.mem.alloc(0x110);
        let path = text(e, "saves\\save1.fos");
        e.mem.set_u32(file, path);
        e.register_double(OPEN_SAVE_FILE, move |e, _| {
            ret(if e.mem.u32(OPS) == 4 { 0 } else { file })
        });
        e.register(GAME_FLAG_IS_SET, |e, _| ret((e.mem.u32(OPS) == 3) as u32));
        let name: Ptr = match s {
            1 => Ptr::new(AUTOSAVE_NAME),
            2 => Ptr::new(QUICKSAVE_NAME),
            _ => Ptr::new(text(e, "my save")),
        };
        vec![manager, name.addr(), 0xffff_ffff, 0]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851330() {
    Diff::new(entry!(0x00851330, save::manager_ops::fn_00851330(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            ops_world(e);
            let s = c.word(0);
            let manager = e.mem.alloc(0x40);
            e.mem.set_u32(OPS, s);
            if s == 2 {
                let list = e.mem.alloc(8);
                e.mem.set_u32(manager, list);
            }
            e.register(LIST_CONSTRUCT, |_, a| ret(a[0]));
            e.register(FILE_ENTRY_CONSTRUCT, |_, a| ret(a[0]));
            e.register(SAVE_FOLDER_PATH, |e, a| {
                e.mem.set_cstr(a[1], b"saves\\");
                Ret::default()
            });
            e.register(FIND_FIRST_FILE, |e, a| {
                if e.mem.u32(OPS) == 0 {
                    ret(u32::MAX)
                } else {
                    e.mem.set_u32(a[1] + 0x20, 0x100);
                    e.mem.set_cstr(a[1] + 0x2c, b"save1.fos");
                    ret(1)
                }
            });
            e.register(FIND_NEXT_FILE, |e, a| {
                let n = e.mem.u32(OPS + 4);
                e.mem.set_u32(OPS + 4, n + 1);
                if n == 0 {
                    e.mem.set_u32(a[1] + 0x20, 0x200);
                    e.mem.set_cstr(a[1] + 0x2c, b"save2.fos");
                    ret(1)
                } else {
                    ret(0)
                }
            });
            e.register(LIST_ADD_HEAD, |e, a| {
                let head = e.mem.u32(a[0]);
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, e.mem.u32(a[1]));
                e.mem.set_u32(node + 4, head);
                e.mem.set_u32(a[0], node);
                Ret::default()
            });
            e.register(FILE_ENTRY_SAVE_NUMBER, |_, _| ret(5));
            e.register(FILE_ENTRY_TEST_A, |_, _| ret(0));
            e.register(FILE_ENTRY_IS_AUTOSAVE, |_, _| ret(0));
            e.register(FILE_ENTRY_TEST_B, |_, _| ret(0));
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00851540() {
    Diff::new(entry!(0x00851540, save::manager_ops::fn_00851540(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            ops_world(e);
            let manager = e.mem.alloc(0x40);
            if c.word(0) != 0 {
                let list = e.mem.alloc(8);
                let entry1 = e.mem.alloc(0x7c);
                let entry2 = e.mem.alloc(0x7c);
                let node2 = e.mem.alloc(8);
                e.mem.set_u32(node2, entry2);
                e.mem.set_u32(node2 + 4, 0);
                let node1 = e.mem.alloc(8);
                e.mem.set_u32(node1, entry1);
                e.mem.set_u32(node1 + 4, node2);
                e.mem.set_u32(list, node1);
                e.mem.set_u32(manager, list);
                e.mem.set_u32(manager + 4, 2);
            }
            vec![manager]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00851620() {
    Diff::new(entry!(0x00851620, save::manager_ops::fn_00851620(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            ops_world(e);
            let manager = e.mem.alloc(0x40);
            if c.word(0) != 0 {
                let list = e.mem.alloc(8);
                e.mem.set_u32(manager, list);
            }
            e.register(LIST_REMOVE, |e, a| {
                let replacement = e.mem.alloc(0x7c);
                e.mem.set_u32(a[1], replacement);
                Ret::default()
            });
            e.register(LIST_COUNT, |_, _| ret(2));
            vec![manager, e.mem.alloc(0x7c)]
        })
        .goes_by_address(MANAGER_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn save_00851680() {
    Diff::new(entry!(
        0x00851680,
        save::manager_ops::fn_00851680(Ptr, Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        ops_world(e);
        let manager = e.mem.alloc(0x40);
        let list = e.mem.alloc(8);
        e.mem.set_u32(manager, list);
        e.register(FILE_ENTRY_CONSTRUCT, |_, a| ret(a[0]));
        let name = match c.word(0) {
            0 => text(e, "save1.fos"),
            1 => text(e, "plain"),
            _ => text(e, "ab"),
        };
        vec![manager, name, 0xffff_ffff, 0]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_008517c0() {
    Diff::new(entry!(
        0x008517c0,
        save::manager_ops::bgssaveloadmanager_generate_save_file_name(Ptr, Ptr, bool, bool)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        ops_world(e);
        let player = e.mem.alloc(0x800);
        e.mem.set_u32(player + 0x78c, 0);
        e.mem.set_u32(player + 0x790, 3_723_000);
        e.mem.set_u32(PLAYER, player);
        e.register(TICK_COUNT, |_, _| ret(100));
        e.register(PLAYER_NAME, |_, _| ret(EMPTY_STRING));
        let manager = e.mem.alloc(0x40);
        e.mem.set_u32(manager + 8, 2);
        let buffer = e.mem.alloc(0x104);
        vec![manager, buffer, c.word(0), c.word(1)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00851d90() {
    Diff::new(entry!(
        0x00851d90,
        save::manager_ops::bgssaveloadmanager_update_queued_saves(Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let manager = save_world(e);
        match c.word(0) {
            0 => e.mem.set_u8(manager + 0x0f, 3),
            1 => {
                e.mem.set_u8(manager + 0x0f, 1);
                e.register(0x0070_1450, |_, _| ret(1));
            }
            2 => e.mem.set_u8(manager + 0x0f, 1),
            3 => e.mem.set_u8(manager + 0x10, 1),
            _ => e.mem.set_u8(manager + 0x11, 1),
        }
        e.mem.set_u32(PLAYER, OPS + 0x180);
        e.register(PLAYER_NAME, |_, _| ret(EMPTY_STRING));
        vec![manager]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save_00852080() {
    Diff::new(entry!(
        0x00852080,
        save::manager_ops::bgssaveloadmanager_copy_save_games(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        ops_world(e);
        let manager = e.mem.alloc(0x40);
        let dialog_vt = e.mem.alloc(0x20);
        e.mem.set_u32(dialog_vt + 8, 0x00ff_2000);
        let dialog = e.mem.alloc(8);
        e.mem.set_u32(dialog, dialog_vt);
        e.mem.set_u32(OPS + 0x800, dialog);
        let operations_vt = e.mem.alloc(0x40);
        e.mem.set_u32(operations_vt + 0x20, 0x00ff_2004);
        let operations = e.mem.alloc(8);
        e.mem.set_u32(operations, operations_vt);
        e.mem.set_u32(OPS + 0x804, operations);
        let buffer = e.mem.alloc(0xa00);
        e.mem.set_u32(OPS + 0x808, buffer);
        let name = text(e, "save1.fos");
        e.mem.set_u32(OPS + 0x80c, name);
        e.register(0x00ff_2000, |_, _| Ret::default());
        e.register(0x00ff_2004, |_, _| Ret::default());
        e.register(GUARD_DATA, |_, _| ret(OPS + 0x810));
        e.mem.set_u8(OPS + 0x810, 0x42);
        e.register(DIRECTORY_CONSTRUCT, |_, _| Ret::default());
        e.register(DIRECTORY_DESTRUCT, |_, _| Ret::default());
        e.register(FILE_DESTRUCT, |_, _| Ret::default());
        e.register(DIRECTORY_NEXT, |e, a| {
            let n = e.mem.u32(OPS + 4);
            e.mem.set_u32(OPS + 4, n + 1);
            e.mem.set_u8(a[1], (n != 0) as u8);
            Ret::default()
        });
        e.register(DIRECTORY_IS_FILE, |_, _| ret(1));
        e.register(DIRECTORY_FILE_NAME, |e, _| ret(e.mem.u32(OPS + 0x80c)));
        e.register(FILE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], (e.mem.u32(OPS) == 2) as u32);
            Ret::default()
        });
        e.register(FILE_GET_SIZE, |e, a| {
            e.mem.set_u32(a[1], 0x100);
            e.mem.set_u32(a[1] + 4, 0);
            Ret::default()
        });
        e.register(SAVE_LOAD_FILE_CONSTRUCT, |_, a| ret(a[0]));
        e.register(SAVE_FILE_BUFFER, |e, _| ret(e.mem.u32(OPS + 0x808)));
        e.register(BUFFER_DATA, |_, a| ret(a[0] + 0x100));
        e.register(FILE_READ, |e, a| {
            if e.mem.u32(OPS) == 3 {
                e.mem.set_u32(a[0], 1);
            }
            e.mem.set_u32(a[4], 0x100);
            e.mem.set_u32(a[4] + 4, 0);
            Ret::default()
        });
        e.register(SYSTEM_UTILITY_INSTANCE, |_, _| ret(OPS + 0x820));
        e.register(MSG_DIALOG_INSTANCE, |e, _| ret(e.mem.u32(OPS + 0x800)));
        e.register(FILE_ENTRY_CONSTRUCT, |_, a| ret(a[0]));
        e.register(ENTRY_LOCATION, |e, _| {
            ret(match e.mem.u32(OPS) {
                0 => 0,
                1..=3 => EMPTY_STRING,
                _ => 0x0101_1584,
            })
        });
        e.register(ENTRY_PLAYER_NAME, |_, _| ret(0));
        e.register(ENTRY_LEVEL_NAME, |_, _| ret(0));
        e.register(ENTRY_CELL_NAME, |_, _| ret(0));
        e.register(ENTRY_LEVEL, |_, _| ret(3));
        e.register(GAME_DATA_BUSY, |e, _| {
            let n = e.mem.u32(OPS + 8);
            e.mem.set_u32(OPS + 8, n + 1);
            ret((n == 0) as u32)
        });
        e.register(GAME_DATA_UTILITY, |e, _| ret(e.mem.u32(OPS + 0x804)));
        vec![manager, c.word(0)]
    })
    .goes_by_address(MANAGER_BY_ADDRESS)
    .run()
    .assert_same();
}
