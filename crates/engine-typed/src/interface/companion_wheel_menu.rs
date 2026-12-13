//! The companion wheel menu's unit (the Xbox PDB's `fallout/interface/menus/companionwheelmenu`
//! source; the translation is engine-fallout-interface's `companionwheelmenu.rs`, which these
//! functions replace at the same addresses): the wheel's life (`Create`, its constructor's tile
//! reads, `Close`, the destructor), its input (`DoClick`, `DoIdle`, `DoGamepad`, `DoEnter`), the
//! highlight and context line, the four stance toggles, the talk-to it starts when it closes, and
//! the bark and follower command script it plays.
//!
//! `Do_UseStim` (`00756490`) is left translated: it is an address the crash and leak fixes
//! replace (`overridable.tsv`), so no native code may register there (the family guard), and its
//! caller (`DoClick`) keeps calling it by address.
//!
//! **Native.** The exe's order of work. Calls to functions no family types stay calls by address
//! (the casts, the menu and tile functions, the audio, the dialogue item, the actor and process
//! queries, the formatter). The family's own functions are called through `typed_call!` (this
//! file's, the dialogue item's, the options' and the tiles' setters of the dispatch family). What
//! the exe calls that is a plain read or store is done in place ([`IN_PLACE`]): the interface
//! manager, the menu by class, the menus root, a setting's text, and the words of an object the
//! family's other files read in place.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]) at plain `f32` precision. The
//! x87 steps the translation keeps in `engine_core::x87` (the stick's angle, the angle bands, the
//! subtitle's time) are the same helpers here, each result stored where the exe stores one.

use super::interface_cpp::in_place;
use super::menu_manager_p2::ftol2;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    X87Ext,
};

layout! {
    /// `CompanionWheelMenu` (Xbox PDB), a `Menu` (0x28 bytes); the PC code uses the PDB's
    /// offsets (sixteen tiles in `pTiles` from +0x28).
    pub struct CompanionWheelMenu: 0x88 {
        /// `pTiles` (Xbox PDB): `Tile*[16]`.
        0x28 pTiles: u32,
        /// `pTiles[9]` (Xbox PDB): the button context tile.
        0x4c pContextTile: u32,
        /// `pTiles[10]` (Xbox PDB): the context text tile.
        0x50 pContextTextTile: u32,
        /// `pTiles[11]` (Xbox PDB): the close button's tile.
        0x54 pCloseTile: u32,
        /// `pTiles[12]` (Xbox PDB): the subtitle tile.
        0x58 pSubtitleTile: u32,
        /// `m_pRelatedCompanion` (Xbox PDB): `Actor*`.
        0x68 m_pRelatedCompanion: u32,
        /// `m_bFollowingLong` (Xbox PDB).
        0x6C m_bFollowingLong: u8,
        /// `m_bAggressiveStance` (Xbox PDB).
        0x6D m_bAggressiveStance: u8,
        /// `m_bRangedCombat` (Xbox PDB).
        0x6E m_bRangedCombat: u8,
        /// `m_bFollowing` (Xbox PDB; set when the companion is waiting).
        0x6F m_bFollowing: u8,
        /// `m_CurrentlySelectedTile` (Xbox PDB): the selected button, -1 for none.
        0x70 m_CurrentlySelectedTile: i32,
        /// `bTalkToOnClose` (Xbox PDB).
        0x74 bTalkToOnClose: u8,
        /// `m_nTimeToClearSubtitle` (Xbox PDB).
        0x78 m_nTimeToClearSubtitle: u32,
        /// `m_hCurrentReactivityBark` (Xbox PDB): a `BSSoundHandle`, 0xc bytes.
        0x7C m_hCurrentReactivityBark: u32,
    }
}

/// The companion wheel menu's class (0x433).
const COMPANION_WHEEL_MENU_CLASS: u32 = 0x433;
/// `Tile::GetMenu` (engine map, `00a03c90`; `thiscall`, no stack words).
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) and the type descriptors
/// `.?AVMenu@@`, `.?AVCompanionWheelMenu@@`, `.?AVTile@@` and `.?AVRadialTile@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MENU: u32 = 0x0119_f34c;
const TYPE_COMPANION_WHEEL_MENU: u32 = 0x0119_ff50;
const TYPE_TILE: u32 = 0x0119_f4cc;
const TYPE_RADIALTILE: u32 = 0x0119_ff74;

/// `CompanionWheelMenu::pMe` (Xbox PDB static; `011d92b8`), the player (`PlayerCharacter *`,
/// `011dea3c`) and the wheel's vtable (`01071d0c`).
const OPEN_WHEEL: u32 = 0x011d_92b8;
const PLAYER: u32 = 0x011d_ea3c;
const COMPANION_WHEEL_MENU_VTABLE: u32 = 0x0107_1d0c;
/// `MemoryManager` free (`00401030`, `cdecl`, one word).
const FREE: u32 = 0x0040_1030;
/// `004b71d0` (no arguments: a byte answer).
const GAMEPAD_IN_USE: u32 = 0x004b_71d0;
/// `0041fd00` (`thiscall` on the interface manager, one word; unconfirmed for this body).
const MANAGER_SET_CURRENT_SPELL: u32 = 0x0041_fd00;
/// The `Menu` destructor body (`00a1c520`, `thiscall`).
const MENU_DESTROY: u32 = 0x00a1_c520;
/// `Tile::ReadFile` (engine map, `00a01b00`; `thiscall`, one word), `Menu::SetMenuTile`
/// (`00a1dc70`, two words), `Menu::PrepForVisibility` (`00a1dc20`, one word),
/// `Menu::StartFadeOut` (`00a1d910`) and `Tile::GetMaximumDepth` (`00a01530`, no arguments,
/// `ST0`).
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
/// `007b78a0` (`thiscall` on the menu, a byte answer: whether the menu's tiles are there).
const ALL_TILES_SET: u32 = 0x007b_78a0;
/// The debug message printer (`005b5e40`, `cdecl`).
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
/// The audio object (`00453a70` in place: the word at `011f6d98`).
const AUDIO_OBJECT: u32 = 0x011f_6d98;
/// `BSAudio::GetSoundHandleByName` (`00ad7550`, three
/// words: out handle, name, flags), `BSSoundHandle::Play` (`00ad8830`, one word),
/// `BSSoundHandle::FadeOutAndRelease` (`00ad8da0`, one word), `BSSoundHandle::GetDuration`
/// (`00ad8b30`, no words, `ST0`) and `BSAudio::EndAllSoundsOfType` (`00ad8780`, one word).
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
const SOUND_HANDLE_GET_DURATION: u32 = 0x00ad_8b30;
const AUDIO_END_ALL_SOUNDS_OF_TYPE: u32 = 0x00ad_8780;
/// An actor's script variable as a `float` (`008c1740`, `thiscall`, one word: the name;
/// `ST0`) and its setter (`008c16c0`, three words: the name and a `double`).
const ACTOR_GET_VARIABLE: u32 = 0x008c_1740;
const ACTOR_SET_VARIABLE: u32 = 0x008c_16c0;
/// `Interface::IsTopMenuID` (`00702450`, `cdecl`, one word) and
/// `InterfaceManager::PlayMenuSound` (`00717280`, `cdecl`, one word).
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
/// `Actor::CanSpeak` (`00884480`) and `Actor::GetShouldAttackActor` (`008b06d0`, four
/// words).
const ACTOR_CAN_SPEAK: u32 = 0x0088_4480;
const ACTOR_GET_SHOULD_ATTACK_ACTOR: u32 = 0x008b_06d0;
/// The object at `011ddf38` and its test (`0042ce10`, `thiscall`, a byte), and
/// `ProcessLists::Update3DAfterResting` (`00975d10`) on the process lists (`011e0e80`).
const FLAGGED_OBJECT: u32 = 0x011d_df38;
const OBJECT_FLAG_BIT_1: u32 = 0x0042_ce10;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LISTS_UPDATE_3D_AFTER_RESTING: u32 = 0x0097_5d10;
/// The time in milliseconds (`00457fe0`: `timeGetTime` through the import slot).
const TIME_MS: u32 = 0x0045_7fe0;
/// `abs` (`00ec7d40`, `cdecl`) and `strlen` (`00ec6130`, `cdecl`).
const ABS: u32 = 0x00ec_7d40;
const STRLEN: u32 = 0x00ec_6130;
/// `005dc330` (`cdecl`, one `float`, `ST0`; it hands the value to `004b1460`).
const FLOAT_FORWARD: u32 = 0x005d_c330;
/// `TESForm::GetFormByEditorID` (`00483a00`, `cdecl`, one word) and
/// `BGSDefaultObjectManager::GetDefaultObject` (`0058db10`, `cdecl`, one word).
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const GET_DEFAULT_OBJECT: u32 = 0x0058_db10;
/// `TESForm` and `TESBoundObject` type descriptors.
const TYPE_TESFORM: u32 = 0x0118_3028;
const TYPE_TESBOUNDOBJECT: u32 = 0x0118_3108;
const TYPE_TESTOPIC: u32 = 0x0118_4720;
/// `TESObjectREFR::GetInventoryItem` (`00576260`, two words) and the entry's deleting
/// destructor (`004459e0`, one word).
const GET_INVENTORY_ITEM: u32 = 0x0057_6260;
const INVENTORY_ENTRY_DELETE: u32 = 0x0044_59e0;
/// `CompanionWheelMenu::Do_UseStim` (`00756490`, `thiscall`): the stimpak button's use, kept a
/// call because the crash and leak fixes replace it.
const DO_USE_STIM: u32 = 0x0075_6490;
/// The companion's calls: `008a7760`, `008a0cd0` (`cdecl`, two words, `ST0`) and `008a0c20`
/// (`ST0`).
const ACTOR_RUN_BACKUP_PACKAGE: u32 = 0x008a_7760;
const ACTOR_VALUE_BY_INDEX: u32 = 0x008a_0cd0;
const ACTOR_VALUE_CURRENT: u32 = 0x008a_0c20;
/// `ItemChange::GetFullName` (engine map, `004be2d0`).
const ITEM_GET_FULL_NAME: u32 = 0x004b_e2d0;
/// The bounded formatter (`00406d00`, `cdecl`: buffer, size, format, ...).
const FORMAT_STRING: u32 = 0x0040_6d00;
/// `TESTopic::GetMatchingInfo` (`0061a720`, two words), `TESTopicInfo::GetResultScript`
/// (`0061eb60`, one word), `00500940` (the script's data), the companion's extra list
/// (`005d43c0`), `ExtraDataList::GetScriptLocals` (`00418830`) and `Script::Run`
/// (`005ac1e0`, four words).
const TOPIC_GET_MATCHING_INFO: u32 = 0x0061_a720;
const INFO_GET_RESULT_SCRIPT: u32 = 0x0061_eb60;
const SCRIPT_HEADER: u32 = 0x0050_0940;
const EXTRA_LIST: u32 = 0x005d_43c0;
const EXTRA_GET_SCRIPT_LOCALS: u32 = 0x0041_8830;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
/// `006733e0` (`thiscall` on the info: a word handed to the `DialogueItem` constructor).
const INFO_SECOND_GENERIC_LOCATION: u32 = 0x0067_33e0;
/// The `DialogueItem` constructor (`0083c520`, five words) and destructor (`0083c670`, one
/// word), its `FirstResponse` (`0083c7b0`) and `GetCurrentResponse` (`0083c820`).
const DIALOGUE_ITEM_CONSTRUCT: u32 = 0x0083_c520;
const DIALOGUE_ITEM_DESTROY: u32 = 0x0083_c670;
const DIALOGUE_ITEM_FIRST_RESPONSE: u32 = 0x0083_c7b0;
const DIALOGUE_ITEM_GET_CURRENT_RESPONSE: u32 = 0x0083_c820;
/// The response's calls (all `thiscall`, no stack words): `0084e3a0`, `00441110`,
/// `009611e0`, `004048e0` (on its text), `00460140`; the companion's speech handle
/// (`00933150`, five words), the sound handle's assignment (`00418900`, one word: also its
/// copy constructor) and the `BSStringT` constructor from a `char*` (`004047f0`).
const RESPONSE_WORLDSPACE: u32 = 0x0044_1110;
const STRING_LENGTH: u32 = 0x0040_48e0;
const ACTOR_SPEECH_HANDLE: u32 = 0x0093_3150;
const STRING_CONSTRUCT: u32 = 0x0040_47f0;
const STRING_DESTROY: u32 = 0x0040_37d0;
/// The subtitles setting's text (`00408d60` on `011d8928`) and `Actor::AlwaysShowSubtitles`
/// (`008c1bc0`).
const SUBTITLES_SETTING: u32 = 0x011d_8928;
const ACTOR_ALWAYS_SHOW_SUBTITLES: u32 = 0x008c_1bc0;

/// The menu file (`Data/Menus/companion_wheel_menu.xml`), the creation failure message,
/// `"UIPopUpMessageGeneral"`, `"UIPipBoyScroll"` and `""`.
const MENU_FILE_TEXT: u32 = 0x0107_1dfc;
const CREATION_FAILED_TEXT: u32 = 0x0107_1d58;
const POP_UP_SOUND_TEXT: u32 = 0x0102_5cc4;
const SCROLL_SOUND_TEXT: u32 = 0x0107_1e30;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// The companion's variables `"FollowerSwitchAggressive"`, `"IsFollowingLong"`,
/// `"CombatStyleRanged"` and `"Waiting"`.
const SWITCH_AGGRESSIVE_TEXT: u32 = 0x0107_1de0;
const FOLLOWING_LONG_TEXT: u32 = 0x0107_1dd0;
const COMBAT_STYLE_RANGED_TEXT: u32 = 0x0107_1dbc;
const WAITING_TEXT: u32 = 0x0107_1db4;
/// The context formats `"%s  %d/%d\n%s  %d"` (`01071e8c`), `"%s"` (`01019f08`) and
/// `"%s  %d/%d"` (`01071e80`).
const STIMPAK_FORMAT: u32 = 0x0107_1e8c;
const NAME_FORMAT: u32 = 0x0101_9f08;
const HEALTH_FORMAT: u32 = 0x0107_1e80;
/// The follower topics' editor ids.
const DISTANCE_LONG_TEXT: u32 = 0x0107_1ec0;
const DISTANCE_DEFAULT_TEXT: u32 = 0x0107_1ea0;
const COMBAT_AGGRESSIVE_TEXT: u32 = 0x0107_1f00;
const COMBAT_PASSIVE_TEXT: u32 = 0x0107_1ee0;
const COMBAT_RANGED_TEXT: u32 = 0x0107_1f40;
const COMBAT_MELEE_TEXT: u32 = 0x0107_1f24;
const FOLLOWERS_WAIT_TEXT: u32 = 0x0107_1f70;
const FOLLOWERS_LETS_GO_TEXT: u32 = 0x0107_1f60;
const FOLLOWERS_TRADE_TEXT: u32 = 0x0107_1f80;
/// `0.0` and `1.0` (`double`s), the `6006` and `102` the menu's trait `0xfa7` is compared
/// with (`double`s).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
/// The `double` the subtitle time is scaled by (`01017b70`) and its game setting
/// (`011d2178`, a `float` per character).
const SUBTITLE_SCALE_DOUBLE: u32 = 0x0101_7b70;
const SUBTITLE_SECONDS_SETTING: u32 = 0x011d_2178;
/// The thumbstick words (`011d8a5c`, `011d8a5e`, `011d8a74`; signed 16-bit).
const STICK_X: u32 = 0x011d_8a5c;
const STICK_Y: u32 = 0x011d_8a5e;
const STICK_OTHER: u32 = 0x011d_8a74;
/// The stick angle constants: the angles with an upright or flat stick (`01071e2c`,
/// `01071e28`, `float`s), the half and full turns added (`01071e20`, `0104eea0`, `double`s).
const ANGLE_UP: u32 = 0x0107_1e2c;
const ANGLE_DOWN: u32 = 0x0107_1e28;
const HALF_TURN_DOUBLE: u32 = 0x0107_1e20;
const FULL_TURN_DOUBLE: u32 = 0x0104_eea0;
/// The angle bands `SetButtonAsHighlighted(float)` snaps (`double` bounds, `float` results).
const BAND_1_HIGH: u32 = 0x0107_1e78;
const BAND_1_VALUE: u32 = 0x0104_e2b4;
const BAND_2_LOW: u32 = 0x0107_1e70;
const BAND_2_VALUE: u32 = 0x0107_1e68;
const BAND_3_LOW: u32 = 0x0107_1e60;
const BAND_3_HIGH: u32 = 0x0107_1e58;
const BAND_3_VALUE: u32 = 0x0107_1e50;
const BAND_4_LOW: u32 = 0x0107_1e48;
const BAND_4_VALUE: u32 = 0x0107_1e40;

/// The settings whose strings the buttons' context line shows (`Setting` objects).
const WHEEL_SETTING_8: u32 = 0x011d_3534;
const WHEEL_SETTING_13: u32 = 0x011d_33fc;
const WHEEL_SETTING_14: u32 = 0x011d_3ec8;
const WHEEL_SETTING_15: u32 = 0x011d_27d8;
const BUTTON_3_SETTING: u32 = 0x011d_4288;
const TOGGLE_2_SET: u32 = 0x011d_2d90;
const TOGGLE_2_CLEAR: u32 = 0x011d_4540;
const BUTTON_4_SETTING: u32 = 0x011d_288c;
const TOGGLE_0_SET: u32 = 0x011d_40cc;
const TOGGLE_0_CLEAR: u32 = 0x011d_4fa8;
const BUTTON_1_SETTING: u32 = 0x011d_2268;
const TOGGLE_7_SET: u32 = 0x011d_4660;
const TOGGLE_7_CLEAR: u32 = 0x011d_2c88;
const BUTTON_6_SETTING: u32 = 0x011d_34c8;
const TOGGLE_5_SET: u32 = 0x011d_3ba4;
const TOGGLE_5_CLEAR: u32 = 0x011d_2598;
const STIMPAK_SETTING: u32 = 0x011d_300c;
const STIMPAK_COUNT_SETTING: u32 = 0x011d_2568;
const HEALTH_SETTING: u32 = 0x011d_1e60;

/// The open wheel (`pMe`).
#[inline]
fn open_wheel(e: &Engine) -> u32 {
    e.global(OPEN_WHEEL)
}

/// `pTiles[index]` of `menu` (the code indexes without a bounds check).
#[inline]
fn tile_at(e: &Engine, menu: u32, index: u32) -> u32 {
    e.mem
        .u32(menu.wrapping_add(0x28).wrapping_add(index.wrapping_mul(4)))
}

/// A tile's integer trait (`00700320`).
#[inline]
fn set_int(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), trait_id as i32, value as i32)
    );
}

/// A tile's string trait (`00a01350` with 1).
#[inline]
fn set_string(e: &mut Engine, tile: u32, trait_id: u32, text: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, Ptr::new(tile), trait_id as i32, Ptr::new(text), 1)
    );
}

/// A game setting's string (`00403df0`).
#[inline]
fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    in_place::setting_text(e, setting)
}

/// The code's `NEG; SBB; ADD 1` on a byte: 1 when it is 0, else 0.
#[inline]
fn is_zero(byte: u8) -> u32 {
    u32::from(byte == 0)
}

/// A `BSSoundHandle` copy (`00418900` in place: its word, byte and word).
#[inline]
fn copy_sound_handle(e: &mut Engine, to: u32, from: u32) {
    e.mem.set_u32(to, e.mem.u32(from));
    e.mem
        .set_u8(to.wrapping_add(4), e.mem.u8(from.wrapping_add(4)));
    e.mem
        .set_u32(to.wrapping_add(8), e.mem.u32(from.wrapping_add(8)));
}

/// Plays the named interface sound once: `BSAudio::GetSoundHandleByName(local, name, 0x121)`
/// on `BSAudio::QInstance()`, `Play(0)` on the handle it answers, and the local handle's
/// destructor.
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, local| {
        let audio = e.mem.u32(AUDIO_OBJECT);
        let handle = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, local, name, 0x121u32],
            )
            .u32();
        e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
        // The local handle's destructor (`00483710`) does nothing, done in place.
    });
}

/// The `TESTopic` with the editor id `name` (`TESForm::GetFormByEditorID`, cast from
/// `TESForm` to `TESTopic` by `__RTDynamicCast`).
fn topic_by_editor_id(e: &mut Engine, name: u32) -> u32 {
    let form = e.call(GET_FORM_BY_EDITOR_ID, &args![name]).u32();
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, TYPE_TESFORM, TYPE_TESTOPIC, 0u32],
    )
    .u32()
}

/// The shape every follower command of the wheel shares: the topic of `name`, its
/// reactivity bark and its command script.
fn follower_command(e: &mut Engine, this: Ptr<CompanionWheelMenu>, name: u32) {
    let topic = topic_by_editor_id(e, name);
    typed_call!(
        super::FAMILY,
        0x0075_73d0,
        companion_wheel_menu_play_reactivity_bark(e, this, topic)
    );
    typed_call!(
        super::FAMILY,
        0x0075_75b0,
        companion_wheel_menu_run_follower_command_script(e, this, topic)
    );
}

/// The companion's actor-value owner (`companion + 0xa4`, 0 for no companion).
#[inline]
fn values_of(companion: u32) -> u32 {
    if companion == 0 {
        0
    } else {
        companion.wrapping_add(0xa4)
    }
}

/// The player's stimpak entry: the default object 0 (`GetDefaultObject(0)` cast from
/// `TESForm` to `TESBoundObject`) and the player's inventory entry for it
/// (`GetInventoryItem(object, 0)`); 0 when either is missing.
fn stimpak_entry(e: &mut Engine) -> u32 {
    let object = e.call(GET_DEFAULT_OBJECT, &args![0u32]).u32();
    let object = e
        .call(
            RT_DYNAMIC_CAST,
            &args![object, 0u32, TYPE_TESFORM, TYPE_TESBOUNDOBJECT, 0u32],
        )
        .u32();
    if object == 0 {
        return 0;
    }
    let player: u32 = e.global(PLAYER);
    e.call(GET_INVENTORY_ITEM, &args![player, object, 0u32])
        .u32()
}

/// The flag `Create` reads from a companion variable: 1 when `008c1740(name)` equals the
/// `double` at `constant` (`FCOMP; TEST AH,0x44; JP`: ordered equal).
fn variable_is(e: &mut Engine, name: u32, constant: u32) -> u8 {
    let companion = e.mem.u32(open_wheel(e) + 0x68);
    let value = e.call(ACTOR_GET_VARIABLE, &args![companion, name]).f64();
    let constant: f64 = e.global(constant);
    u8::from(value == constant)
}

/// The toggles' shared tail: when the command ran and the tile at `tile_offset` is set, it
/// gets trait `0x100f` = `value`.
fn toggle_tile(e: &mut Engine, base: u32, tile_offset: u32, value: u32) {
    if e.mem.u32(base + tile_offset) != 0 {
        let tile = e.mem.u32(base + tile_offset);
        set_int(e, tile, 0x100f, value);
    }
}

// Typed from 00754bf0
/// `CompanionWheelMenu::GetClass` (`thiscall`): `0x433`.
pub fn companion_wheel_menu_get_class(_e: &mut Engine, _this: Ptr<CompanionWheelMenu>) -> u32 {
    COMPANION_WHEEL_MENU_CLASS
}

// Typed from 00754c60
/// The `CompanionWheelMenu` destructor body (unnamed in the engine map; `thiscall`): the
/// vtable `01071d0c`; with `bTalkToOnClose` set, `0041fd00(1)` on the interface manager and
/// the talk-to (`00756980`); `pMe` cleared, the bark handle (+0x7c) destroyed (`00483710`)
/// and the `Menu` destructor body (`00a1c520`).
pub fn fn_00754c60(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    e.mem.set_u32(this.addr(), COMPANION_WHEEL_MENU_VTABLE);
    if e.get(this, CompanionWheelMenu::bTalkToOnClose) != 0 {
        let manager = in_place::manager(e);
        e.call(MANAGER_SET_CURRENT_SPELL, &args![manager, 1u32]);
        typed_call!(super::FAMILY, 0x0075_6980, fn_00756980(e, this));
    }
    e.set_global(OPEN_WHEEL, 0u32);
    // The bark handle's destructor (`00483710`) does nothing, done in place.
    e.call(MENU_DESTROY, &args![this]);
}

// Typed from 00754c30
/// `CompanionWheelMenu::scalar deleting destructor` (engine map; `RET 4`): the destructor
/// body (`00754c60`), then the memory freed (`00401030`) when bit 0 of `flags` is set.
/// Returns `this`.
pub fn companion_wheel_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    flags: u32,
) -> Ptr<CompanionWheelMenu> {
    typed_call!(super::FAMILY, 0x0075_4c60, fn_00754c60(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00754cf0
/// `CompanionWheelMenu::CreateCompanionWheelMenu` (engine map; `cdecl`, one word; the
/// answer in `AL`): when a menu of class 0x433 is open, its menu (`Tile::GetMenu`) cast to
/// `CompanionWheelMenu` (`__RTDynamicCast`) is deleted (its vtable slot 0 with 1); then
/// answers whether `CompanionWheelMenu::Create(argument)` made one.
pub fn companion_wheel_menu_create_companion_wheel_menu(e: &mut Engine, argument: u32) -> bool {
    let tile = in_place::menu_by_class(e, COMPANION_WHEEL_MENU_CLASS as i32);
    let menu = if tile != 0 {
        let menu = e.call(TILE_GET_MENU, &args![tile]).u32();
        e.call(
            RT_DYNAMIC_CAST,
            &args![menu, 0u32, TYPE_MENU, TYPE_COMPANION_WHEEL_MENU, 0u32],
        )
        .u32()
    } else {
        0
    };
    if menu != 0 {
        e.vcall(menu, 0, &args![1u32]);
    }
    let created: u32 = typed_call!(
        super::FAMILY,
        0x0075_4de0,
        companion_wheel_menu_create(e, argument)
    );
    created != 0
}

// Typed from 00754d90
/// `CompanionWheelMenu::GetShouldCompanionWheelOpen` (engine map; `cdecl`, one word; the
/// answer in `AL`): false for no actor or one that cannot speak (`Actor::CanSpeak`); else
/// whether `Actor::GetShouldAttackActor(player, 0, &local, 0)` answers false.
pub fn companion_wheel_menu_get_should_companion_wheel_open(e: &mut Engine, actor: u32) -> bool {
    if actor == 0 {
        return false;
    }
    if !e.call(ACTOR_CAN_SPEAK, &args![actor]).bool() {
        return false;
    }
    e.with_stack(4, |e, local| {
        let player: u32 = e.global(PLAYER);
        !e.call(
            ACTOR_GET_SHOULD_ATTACK_ACTOR,
            &args![actor, player, 0u32, local, 0u32],
        )
        .bool()
    })
}

// Typed from 00755260
/// Unnamed in the engine map (no arguments): the wheel's menu class, `0x433`.
pub fn fn_00755260(_e: &mut Engine) -> u32 {
    COMPANION_WHEEL_MENU_CLASS
}

// Typed from 00755270
/// `CompanionWheelMenu::Close` (engine map; `cdecl`, one word: a byte). With a wheel open:
/// when `fade` is set its bark handle fades out (`FadeOutAndRelease(100)`); unless the
/// object at `011ddf38` answers `0042ce10`, `ProcessLists::Update3DAfterResting`; the
/// wheel's tile gets trait `0x1772` = 1 and the wheel starts fading out.
pub fn companion_wheel_menu_close(e: &mut Engine, fade: u8) {
    if open_wheel(e) == 0 {
        return;
    }
    if fade != 0 {
        let handle = open_wheel(e) + 0x7c;
        e.call(SOUND_HANDLE_FADE_OUT_AND_RELEASE, &args![handle, 100u32]);
    }
    let object: u32 = e.global(FLAGGED_OBJECT);
    if !e.call(OBJECT_FLAG_BIT_1, &args![object]).bool() {
        e.call(PROCESS_LISTS_UPDATE_3D_AFTER_RESTING, &args![PROCESS_LISTS]);
    }
    let menu = open_wheel(e);
    let tile = e.mem.u32(menu.wrapping_add(4));
    set_int(e, tile, 0x1772, 1);
    let menu = open_wheel(e);
    e.call(MENU_START_FADE_OUT, &args![menu]);
}

// Typed from 007552e0
/// `CompanionWheelMenu::DoClick` (engine map; `RET 8`: the button id and its tile, which
/// the code fills from `pTiles` when 0 but does not use). Only while the wheel is the top
/// menu (`Interface::IsTopMenuID(0x433)`), by button (the code's jump table):
/// 0 aggressive/passive, 1 use stimpak, 2 stay/follow, 5 near/far and 7 ranged/melee run
/// their command and highlight the button again (`SetButtonAsHighlighted(id, 1)`); 3 talk
/// (`00756960`), 4 open the inventory (`00756930`) and 6 trade (`007568d0`) run theirs;
/// each then plays menu sound 1. Button 11 plays menu sound 1 and closes the wheel with the
/// fade; other ids do nothing.
pub fn companion_wheel_menu_do_click(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    _tile: u32,
) {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    let highlight = match id {
        0 => {
            typed_call!(
                super::FAMILY,
                0x0075_61b0,
                companion_wheel_menu_do_toggle_aggressive_passive(e, this)
            );
            true
        }
        1 => {
            // By address: the crash and leak fixes' wheel stimpak part replaces it.
            e.call(DO_USE_STIM, &args![this]);
            true
        }
        2 => {
            typed_call!(
                super::FAMILY,
                0x0075_63a0,
                companion_wheel_menu_do_toggle_stay_follow(e, this)
            );
            true
        }
        3 => {
            typed_call!(super::FAMILY, 0x0075_6960, fn_00756960(e, this));
            false
        }
        4 => {
            typed_call!(super::FAMILY, 0x0075_6930, fn_00756930(e, this));
            false
        }
        5 => {
            typed_call!(
                super::FAMILY,
                0x0075_60c0,
                companion_wheel_menu_do_toggle_near_far(e, this)
            );
            true
        }
        6 => {
            typed_call!(super::FAMILY, 0x0075_68d0, fn_007568d0(e, this));
            false
        }
        7 => {
            typed_call!(
                super::FAMILY,
                0x0075_62b0,
                companion_wheel_menu_do_toggle_ranged_melee(e, this)
            );
            true
        }
        11 => {
            e.call(PLAY_MENU_SOUND, &args![1u32]);
            typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
            return;
        }
        _ => return,
    };
    if highlight {
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, id, 1)
        );
    }
    e.call(PLAY_MENU_SOUND, &args![1u32]);
}

// Typed from 00755660
/// Unnamed in the engine map (`cdecl`, one `float`; `ST0`): passes the value on to
/// `005dc330` (an `FLD`/`FSTP` copy of it) and answers what that answers.
pub fn fn_00755660(e: &mut Engine, value: f32) -> f64 {
    e.call(FLOAT_FORWARD, &args![x87_quiet_bits(value.to_bits())])
        .f64()
}

// Typed from 00755680
/// Unnamed in the engine map (`thiscall` on the interface manager; the answer in `AL`):
/// true when `004b71d0` answers false or the manager's byte +0x7d is 1.
pub fn fn_00755680(e: &mut Engine, this: Ptr) -> bool {
    !e.call(GAMEPAD_IN_USE, &args![]).bool() || e.mem.u8(this.addr() + 0x7d) == 1
}

// Typed from 007556b0
/// `CompanionWheelMenu::DoGamepad` (engine map; `RET 8`: the button and a word it does not
/// read; the answer in `AL`). Only while the wheel is the top menu: button 9 clicks the
/// selected button (vtable +0xC with the id and its tile) or, with none selected, button 11
/// with `pTiles[11]`; button 10 clicks button 11; both answer true. Everything else answers
/// false.
pub fn companion_wheel_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return false;
    }
    let base = this.addr();
    let click_close = |e: &mut Engine| {
        let tile = e.mem.u32(base + 0x54);
        e.vcall(base, 0xc, &args![0xbu32, tile]);
    };
    match button {
        9 => {
            let selected = e.mem.u32(base + 0x70);
            if selected != 0xffff_ffff {
                let tile = tile_at(e, base, selected);
                e.vcall(base, 0xc, &args![selected, tile]);
            } else {
                click_close(e);
            }
            true
        }
        10 => {
            click_close(e);
            true
        }
        _ => false,
    }
}

// Typed from 00755760
/// `CompanionWheelMenu::DoEnter` (engine map; `RET 8`: the button id and its tile, which
/// the code fills from `pTiles` when 0 but does not use): while the wheel is the top menu,
/// a button 0 to 7 or 11 is highlighted (`SetButtonAsHighlighted(id, 0)`).
pub fn companion_wheel_menu_do_enter(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    _tile: u32,
) {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    if (0..=7).contains(&id) || id == 0xb {
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, id, 0)
        );
    }
}

// Typed from 00755d90
/// Unnamed in the engine map (`RET 4`): the context tile (`pTiles[9]`, +0x4c), when there
/// is one, gets `text` as trait `0xfc4`.
pub fn fn_00755d90(e: &mut Engine, this: Ptr<CompanionWheelMenu>, text: u32) {
    let tile = e.get(this, CompanionWheelMenu::pContextTile);
    if tile != 0 {
        set_string(e, tile, 0xfc4, text);
    }
}

// Typed from 007560c0
/// `CompanionWheelMenu::Do_ToggleNearFar` (engine map; `thiscall`): flips
/// `m_bFollowingLong`, runs the follower command `"FollowersTacticsDistanceLong"` (now set)
/// or `"FollowersTacticsDistanceDefault"`, and sets tile 5's trait `0x100f` to the flag.
pub fn companion_wheel_menu_do_toggle_near_far(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6c) == 0);
    e.mem.set_u8(base + 0x6c, flag);
    let name = if e.mem.u8(base + 0x6c) != 0 {
        DISTANCE_LONG_TEXT
    } else {
        DISTANCE_DEFAULT_TEXT
    };
    follower_command(e, this, name);
    let value = u32::from(e.mem.u8(base + 0x6c));
    toggle_tile(e, base, 0x3c, value);
}

// Typed from 007561b0
/// `CompanionWheelMenu::Do_ToggleAggressivePassive` (engine map; `thiscall`): flips
/// `m_bAggressiveStance`, runs `"FollowersTacticsCombatAggressive"` (now set) or
/// `"FollowersTacticsCombatPassive"`, sets the open wheel's companion's
/// `"FollowerSwitchAggressive"` to 1.0 or 0.0 (`008c16c0`, a `double`) and tile 0's trait
/// `0x100f` to the flag.
pub fn companion_wheel_menu_do_toggle_aggressive_passive(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6d) == 0);
    e.mem.set_u8(base + 0x6d, flag);
    let name = if e.mem.u8(base + 0x6d) != 0 {
        COMBAT_AGGRESSIVE_TEXT
    } else {
        COMBAT_PASSIVE_TEXT
    };
    follower_command(e, this, name);
    // FLD1 or FLDZ, FSTP to a float, then FSTP double for the push.
    let value = if e.mem.u8(base + 0x6d) != 0 {
        1.0f64
    } else {
        0.0
    };
    let companion = e.mem.u32(open_wheel(e) + 0x68);
    e.call(
        ACTOR_SET_VARIABLE,
        &args![companion, SWITCH_AGGRESSIVE_TEXT, value],
    );
    let value = u32::from(e.mem.u8(base + 0x6d));
    toggle_tile(e, base, 0x28, value);
}

// Typed from 007562b0
/// `CompanionWheelMenu::Do_ToggleRangedMelee` (engine map; `thiscall`): with a companion,
/// flips `m_bRangedCombat`, runs `"FollowersTacticsCombatRanged"` (now set) or
/// `"FollowersTacticsCombatMelee"`, and sets tile 7's trait `0x100f` to the open wheel's
/// flag.
pub fn companion_wheel_menu_do_toggle_ranged_melee(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x68) == 0 {
        return;
    }
    let flag = u8::from(e.mem.u8(base + 0x6e) == 0);
    e.mem.set_u8(base + 0x6e, flag);
    let name = if e.mem.u8(base + 0x6e) != 0 {
        COMBAT_RANGED_TEXT
    } else {
        COMBAT_MELEE_TEXT
    };
    follower_command(e, this, name);
    let value = u32::from(e.mem.u8(open_wheel(e) + 0x6e));
    toggle_tile(e, base, 0x44, value);
}

// Typed from 007563a0
/// `CompanionWheelMenu::Do_ToggleStayFollow` (engine map; `thiscall`): flips
/// `m_bFollowing`, runs `"FollowersLetsGo"` (now set) or `"FollowersWait"`, and sets tile
/// 2's trait `0x100f` to the inverse of the flag.
pub fn companion_wheel_menu_do_toggle_stay_follow(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6f) == 0);
    e.mem.set_u8(base + 0x6f, flag);
    let name = if e.mem.u8(base + 0x6f) == 0 {
        FOLLOWERS_WAIT_TEXT
    } else {
        FOLLOWERS_LETS_GO_TEXT
    };
    follower_command(e, this, name);
    let value = is_zero(e.mem.u8(base + 0x6f));
    toggle_tile(e, base, 0x30, value);
}

// Typed from 007568d0
/// Unnamed in the engine map (`thiscall`; the wheel's trade button): closes the wheel with
/// the fade, then with a companion runs the bark and command script of the topic
/// `"FollowersTrade"`.
pub fn fn_007568d0(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
    let topic = topic_by_editor_id(e, FOLLOWERS_TRADE_TEXT);
    if e.mem.u32(this.addr() + 0x68) != 0 {
        typed_call!(
            super::FAMILY,
            0x0075_73d0,
            companion_wheel_menu_play_reactivity_bark(e, this, topic)
        );
        typed_call!(
            super::FAMILY,
            0x0075_75b0,
            companion_wheel_menu_run_follower_command_script(e, this, topic)
        );
    }
}

// Typed from 00756930
/// Unnamed in the engine map (`thiscall`; the wheel's inventory button): the companion's
/// `008a7760` when there is one, then the wheel closes with the fade.
pub fn fn_00756930(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let companion = e.mem.u32(this.addr() + 0x68);
    if companion != 0 {
        e.call(ACTOR_RUN_BACKUP_PACKAGE, &args![companion]);
    }
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
}

// Typed from 00756960
/// Unnamed in the engine map (`thiscall`; the wheel's talk button): sets `bTalkToOnClose`
/// and closes the wheel with the fade.
pub fn fn_00756960(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    e.set(this, CompanionWheelMenu::bTalkToOnClose, 1);
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
}

// Typed from 00754de0
/// `CompanionWheelMenu::Create` (engine map; `cdecl`, one word: the companion). Returns the
/// menu's tile, or 0.
///
/// An open `0x433` menu (`Tile::GetMenuByClass`) is deleted (its vtable slot 0 with 1).
/// `companion_wheel_menu.xml` is read (`Tile::ReadFile` on the interface manager's root) and
/// its menu becomes `pMe`. When that is a `0x433` menu (vtable +0x34): the companion is
/// stored; with a companion, `m_bAggressiveStance`, `m_bFollowingLong` and `m_bRangedCombat`
/// are whether its `"FollowerSwitchAggressive"`, `"IsFollowingLong"` and
/// `"CombatStyleRanged"` are 1.0, `m_bFollowing` whether its `"Waiting"` is 0.0. Tiles 0, 2,
/// 5 and 7 get trait `0x100f` from the flags (tile 2 the inverse), tile 12 an empty string,
/// tiles 8, 13, 14 and 15 the strings of four settings as trait `0xfc4`. The tile becomes
/// the menu's (`Menu::SetMenuTile`); when `007b78a0` answers false a message is logged and
/// 0 returned. Otherwise `"UIPopUpMessageGeneral"` plays, a trait `0xfa7` of 6006 or 102
/// gets the maximum depth as trait `0xfad`, the menu is prepared for visibility and the
/// tile returned. When no `0x433` menu was made, a menu that has a tile is deleted (vtable
/// slot 0 with 1) and 0 returned.
pub fn companion_wheel_menu_create(e: &mut Engine, companion: u32) -> u32 {
    let manager = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x0075_5260, fn_00755260(e));
    let open = in_place::menu_by_class(e, class as i32);
    if open != 0 {
        e.vcall(open, 0, &args![1u32]);
    }
    let root = in_place::menus_root(e, manager);
    let tile = e.call(TILE_READ_FILE, &args![root, MENU_FILE_TEXT]).u32();
    let menu = e.call(TILE_GET_MENU, &args![tile]).u32();
    e.set_global(OPEN_WHEEL, menu);
    let made = open_wheel(e) != 0 && {
        let class = e.vcall(open_wheel(e), 0x34, &args![]).u32();
        let expected: u32 = typed_call!(super::FAMILY, 0x0075_5260, fn_00755260(e));
        class == expected
    };
    if !made {
        if open_wheel(e) != 0 && e.mem.u32(open_wheel(e).wrapping_add(4)) != 0 {
            let menu = open_wheel(e);
            if menu != 0 {
                e.vcall(menu, 0, &args![1u32]);
            }
        }
        return 0;
    }
    e.mem.set_u32(open_wheel(e) + 0x68, companion);
    if e.mem.u32(open_wheel(e) + 0x68) != 0 {
        let flag = variable_is(e, SWITCH_AGGRESSIVE_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6d, flag);
        let flag = variable_is(e, FOLLOWING_LONG_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6c, flag);
        let flag = variable_is(e, COMBAT_STYLE_RANGED_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6e, flag);
        let flag = variable_is(e, WAITING_TEXT, ZERO_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6f, flag);
    }
    for (index, flag, inverse) in [
        (0u32, 0x6du32, false),
        (2, 0x6f, true),
        (5, 0x6c, false),
        (7, 0x6e, false),
    ] {
        if tile_at(e, open_wheel(e), index) != 0 {
            let byte = e.mem.u8(open_wheel(e) + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let target = tile_at(e, open_wheel(e), index);
            set_int(e, target, 0x100f, value);
        }
    }
    if tile_at(e, open_wheel(e), 12) != 0 {
        let target = tile_at(e, open_wheel(e), 12);
        set_string(e, target, 0xfc4, EMPTY_TEXT);
    }
    for (index, setting) in [
        (8u32, WHEEL_SETTING_8),
        (13, WHEEL_SETTING_13),
        (14, WHEEL_SETTING_14),
        (15, WHEEL_SETTING_15),
    ] {
        if tile_at(e, open_wheel(e), index) != 0 {
            let text = setting_string(e, setting);
            let target = tile_at(e, open_wheel(e), index);
            set_string(e, target, 0xfc4, text);
        }
    }
    let menu = open_wheel(e);
    e.call(MENU_SET_MENU_TILE, &args![menu, tile, 0u32]);
    let menu = open_wheel(e);
    if !e.call(ALL_TILES_SET, &args![menu]).bool() {
        e.call(DEBUG_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    play_sound(e, POP_UP_SOUND_TEXT);
    let first: f64 = e.global(VALUE_6006_DOUBLE);
    let second: f64 = e.global(VALUE_102_DOUBLE);
    let matches = float_trait(e, tile, 0xfa7) == first || float_trait(e, tile, 0xfa7) == second;
    if matches {
        let depth = e.call(TILE_GET_MAXIMUM_DEPTH, &args![]).f64();
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(
                e,
                Ptr::new(tile),
                0xfad,
                f32::from_bits(x87_store32(depth)),
                1
            )
        );
    }
    let menu = open_wheel(e);
    e.call(MENU_PREP_FOR_VISIBILITY, &args![menu, 0u32]);
    tile
}

/// A tile's float trait (`00a011b0`, the dispatch family's), widened as the exe's `ST0`.
#[inline]
fn float_trait(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    f64::from(typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id as i32)
    ))
}

// Typed from 00755480
/// `CompanionWheelMenu::DoIdle` (engine map; `thiscall`). A subtitle whose clear time
/// (`m_nTimeToClearSubtitle`) has passed (`00457fe0` above it, unsigned) is cleared (the
/// time to 0, tile 12's trait `0xfc4` to `""`). Then, while the wheel is the top menu, when
/// `004b71d0` answers true and the interface manager's `00755680` false (both asked twice)
/// and either stick word (`abs` of `011d8a5e` or `011d8a74`) is above `0x1ea9`, the stick
/// (`011d8a5c`, minus `011d8a5e`) gives an angle: `00755660(-x / y)` for a non-zero `y`
/// (else `01071e2c` for `x` above 0, `01071e28` otherwise), plus a half turn for `y` above
/// 0, plus a full turn when both are below 0; the button there is highlighted
/// (`SetButtonAsHighlighted(float)`).
pub fn companion_wheel_menu_do_idle(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x78) != 0 {
        let now = e.call(TIME_MS, &args![]).u32();
        if now > e.mem.u32(base + 0x78) {
            e.mem.set_u32(base + 0x78, 0);
            if e.mem.u32(base + 0x58) != 0 {
                let tile = e.mem.u32(base + 0x58);
                set_string(e, tile, 0xfc4, EMPTY_TEXT);
            }
        }
    }
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    let manager_ready = |e: &mut Engine| {
        if !e.call(GAMEPAD_IN_USE, &args![]).bool() {
            return false;
        }
        let manager = in_place::manager(e);
        !typed_call!(
            super::FAMILY,
            0x0075_5680,
            fn_00755680(e, Ptr::new(manager))
        )
    };
    // The code starts the stick's x and y at 0.0 and goes on only after reading them (FILD
    // of the words, FSTP to floats).
    // The dead zone: the exe's `0x1ea9` (immediates `0x755552`, `0x755569`) unless JIP LN NVSE's
    // `SetDeadZoneLS` rewrote them.
    let moved = manager_ready(e) && manager_ready(e) && {
        let threshold = e.pad_dead_zone_left();
        let first = i32::from(e.mem.u16(STICK_Y) as i16);
        e.call(ABS, &args![first]).i32() > threshold || {
            let second = i32::from(e.mem.u16(STICK_OTHER) as i16);
            e.call(ABS, &args![second]).i32() > threshold
        }
    };
    if !moved {
        return;
    }
    let x = x87_store32(f64::from(e.mem.u16(STICK_X) as i16));
    let mut y = x87_store32(f64::from(e.mem.u16(STICK_Y) as i16));
    // FCHS on the loaded float, stored back.
    y ^= 0x8000_0000;
    let zero: f64 = e.global(ZERO_DOUBLE);
    let mut angle = if x87_load32(y) == zero {
        // FCOMP; TEST AH,0x41; JNZ: the up angle only when x is strictly above 0.
        if x87_load32(x) > zero {
            x87_quiet_bits(e.mem.u32(ANGLE_UP))
        } else {
            x87_quiet_bits(e.mem.u32(ANGLE_DOWN))
        }
    } else {
        // FLD x; FCHS; FDIV y; FSTP to a local, then that float is pushed.
        let quotient = x87_store32(x87_div(-x87_load32(x), x87_m32(y)));
        x87_store32(typed_call!(
            super::FAMILY,
            0x0075_5660,
            fn_00755660(e, f32::from_bits(quotient))
        ))
    };
    if x87_load32(y) > zero {
        let half: f64 = e.global(HALF_TURN_DOUBLE);
        angle = x87_store32(x87_add(x87_load32(angle), half));
    }
    // TEST AH,5; JP: goes on only when strictly below (ordered).
    if x87_load32(x) < zero && x87_load32(y) < zero {
        let full: f64 = e.global(FULL_TURN_DOUBLE);
        angle = x87_store32(x87_add(x87_load32(angle), full));
    }
    typed_call!(
        super::FAMILY,
        0x0075_5c50,
        companion_wheel_menu_set_button_as_highlighted_ov2(e, this, x87_quiet_bits(angle))
    );
}

// Typed from 007557d0
/// `CompanionWheelMenu::SetButtonAsHighlighted` (engine map; `RET 8`: the button id and a
/// byte that forces it). Nothing happens when the button is already selected and not
/// forced. Otherwise `"UIPipBoyScroll"` plays; the old selection's tile (when there is one)
/// gets trait `0x100e` = 0 and, for buttons 0, 2, 5 and 7, trait `0x100f` from
/// `m_bAggressiveStance`, the inverse of `m_bFollowing`, `m_bFollowingLong` and
/// `m_bRangedCombat`. The new id is selected and its tile gets `0x100e` = 1. The context
/// line (`00755d90`) gets the string of the button's setting (two for the toggles, picked by
/// their flag; `""` for ids other than 0 to 7 and 11), the toggles' tile `0x100f` is set
/// again (button 2 from `m_bFollowing` itself, the others inverted) and the context text is
/// shown (`SetButtonContextText`).
pub fn companion_wheel_menu_set_button_as_highlighted(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    force: u8,
) {
    let base = this.addr();
    if force == 0 && e.mem.u32(base + 0x70) == id as u32 {
        return;
    }
    play_sound(e, SCROLL_SOUND_TEXT);
    let old = e.mem.u32(base + 0x70);
    if old != 0xffff_ffff && tile_at(e, base, old) != 0 {
        let tile = tile_at(e, base, old);
        set_int(e, tile, 0x100e, 0);
    }
    let old = e.mem.u32(base + 0x70);
    let restore = match old {
        0 => Some((0x6du32, false)),
        2 => Some((0x6f, true)),
        5 => Some((0x6c, false)),
        7 => Some((0x6e, false)),
        _ => None,
    };
    if let Some((flag, inverse)) = restore {
        if tile_at(e, base, old) != 0 {
            let byte = e.mem.u8(base + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let tile = tile_at(e, base, old);
            set_int(e, tile, 0x100f, value);
        }
    }
    e.mem.set_u32(base + 0x70, id as u32);
    let selected = e.mem.u32(base + 0x70);
    if selected != 0xffff_ffff && tile_at(e, base, selected) != 0 {
        let tile = tile_at(e, base, selected);
        set_int(e, tile, 0x100e, 1);
    }
    // The toggles: (flag, setting when set, setting when clear, whether the tile gets the
    // flag inverted).
    let plain = match id {
        0 => Some((0x6du32, TOGGLE_0_SET, TOGGLE_0_CLEAR, true)),
        2 => Some((0x6f, TOGGLE_2_SET, TOGGLE_2_CLEAR, false)),
        5 => Some((0x6c, TOGGLE_5_SET, TOGGLE_5_CLEAR, true)),
        7 => Some((0x6e, TOGGLE_7_SET, TOGGLE_7_CLEAR, true)),
        _ => None,
    };
    if let Some((flag, set, clear, inverse)) = plain {
        let setting = if e.mem.u8(base + flag) != 0 {
            set
        } else {
            clear
        };
        let text = setting_string(e, setting);
        typed_call!(super::FAMILY, 0x0075_5d90, fn_00755d90(e, this, text));
        let index = id as u32;
        if tile_at(e, base, index) != 0 {
            let byte = e.mem.u8(base + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let tile = tile_at(e, base, index);
            set_int(e, tile, 0x100f, value);
        }
    } else {
        let setting = match id {
            1 => Some(BUTTON_1_SETTING),
            3 => Some(BUTTON_3_SETTING),
            4 => Some(BUTTON_4_SETTING),
            6 => Some(BUTTON_6_SETTING),
            11 => Some(WHEEL_SETTING_13),
            _ => None,
        };
        let text = match setting {
            Some(setting) => setting_string(e, setting),
            None => EMPTY_TEXT,
        };
        typed_call!(super::FAMILY, 0x0075_5d90, fn_00755d90(e, this, text));
    }
    let selected = e.mem.u32(base + 0x70);
    typed_call!(
        super::FAMILY,
        0x0075_5dc0,
        companion_wheel_menu_set_button_context_text(e, this, selected as i32)
    );
}

// Typed from 00755c50
/// `CompanionWheelMenu::SetButtonAsHighlighted_ov2` (engine map; `RET 4`: a `float` angle).
/// The angle is first snapped in four bands (each from the `double` bounds at `01012060`/
/// `01071e78`, `01071e70`/`01071e20`, `01071e60`/`01071e58` and from `01071e48` up, to the
/// `float`s at `0104e2b4`, `01071e68`, `01071e50` and `01071e40`; the first band that holds
/// it wins). Then the first of the sixteen tiles that is a `RadialTile` (`__RTDynamicCast`
/// from `Tile`) whose traits `0x1006` and `0x1007` (stored as `float`s) hold the angle
/// (`low <= angle < high`, ordered) is highlighted (`SetButtonAsHighlighted(index, 0)`).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn companion_wheel_menu_set_button_as_highlighted_ov2(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    angle: u32,
) {
    let mut angle = angle;
    let at = |e: &Engine, address: u32| -> f64 { e.global(address) };
    let value = x87_load32(angle);
    // Each band: FCOMP low; TEST AH,1; JNZ (below or unordered fails), then FCOMP high;
    // TEST AH,5; JP (only strictly below goes on).
    if value >= at(e, ZERO_DOUBLE) && value < at(e, BAND_1_HIGH) {
        angle = x87_quiet_bits(e.mem.u32(BAND_1_VALUE));
    } else if value >= at(e, BAND_2_LOW) && value < at(e, HALF_TURN_DOUBLE) {
        angle = x87_quiet_bits(e.mem.u32(BAND_2_VALUE));
    } else if value >= at(e, BAND_3_LOW) && value < at(e, BAND_3_HIGH) {
        angle = x87_quiet_bits(e.mem.u32(BAND_3_VALUE));
    } else if value >= at(e, BAND_4_LOW) {
        angle = x87_quiet_bits(e.mem.u32(BAND_4_VALUE));
    }
    let base = this.addr();
    for index in 0..16u32 {
        let tile = tile_at(e, base, index);
        let radial = e
            .call(
                RT_DYNAMIC_CAST,
                &args![tile, 0u32, TYPE_TILE, TYPE_RADIALTILE, 0u32],
            )
            .u32();
        if radial == 0 {
            continue;
        }
        let low = x87_store32(float_trait(e, radial, 0x1006));
        let high = x87_store32(float_trait(e, radial, 0x1007));
        let value = x87_load32(angle);
        // FLD angle; FLD low; FCOMPP; TEST AH,0x41; JP: low below or equal to the angle.
        if !(x87_load32(low) <= value) {
            continue;
        }
        // FLD angle; FLD high; FCOMPP; TEST AH,0x41; JNZ: high strictly above it.
        if !(x87_load32(high) > value) {
            continue;
        }
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, index as i32, 0)
        );
        return;
    }
}

// Typed from 00755dc0
/// `CompanionWheelMenu::SetButtonContextText` (engine map; `RET 4`: the button id). Writes a
/// line into a 0x104-byte stack buffer (empty by default) with the formatter `00406d00`, by
/// button, when there is a companion: 1 (stimpak) `"%s  %d/%d\n%s  %d"` with a setting's
/// string, the companion's value 0x10 (vtable +0xC of its +0xa4, truncated by `_ftol2`) and
/// its base value 0x10 (slot 0), a second setting's string and the count of the player's
/// stimpak entry (`00726070` of it, the entry then deleted with `004459e0(1)`; 0 without
/// one); 6 (health) `"%s  %d/%d"` with a setting's string, `008a0cd0(values, 0xd)` and the
/// companion's `008a0c20`, both truncated; 7 the full name (`ItemChange::GetFullName`) of
/// the companion's slot +0x3bc(6), when it has one. The context tile (`pTiles[10]`, +0x50)
/// then gets the buffer as trait `0xfc4`.
pub fn companion_wheel_menu_set_button_context_text(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
) {
    let base = this.addr();
    e.with_stack(0x10c, |e, buffer| {
        let buffer = buffer.addr();
        e.mem.set_u8(buffer, 0);
        let companion = e.mem.u32(base + 0x68);
        match id {
            1 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let value = e
                    .vcall(companion.wrapping_add(0xa4), 0xc, &args![0x10u32])
                    .f64();
                let current = super::bits(ftol2(e, value));
                let companion = e.mem.u32(base + 0x68);
                let maximum = e
                    .vcall(companion.wrapping_add(0xa4), 0, &args![0x10u32])
                    .u32();
                let mut count = 0u32;
                let entry = stimpak_entry(e);
                if entry != 0 {
                    count = e.mem.u32(entry.wrapping_add(4));
                    e.call(INVENTORY_ENTRY_DELETE, &args![entry, 1u32]);
                }
                let second = setting_string(e, STIMPAK_COUNT_SETTING);
                let first = setting_string(e, STIMPAK_SETTING);
                e.call(
                    FORMAT_STRING,
                    &args![
                        buffer,
                        0x104u32,
                        STIMPAK_FORMAT,
                        first,
                        current,
                        maximum,
                        second,
                        count
                    ],
                );
            }
            7 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let item = e.vcall(companion, 0x3bc, &args![6u32]).u32();
                if item != 0 {
                    let name = e.call(ITEM_GET_FULL_NAME, &args![item]).u32();
                    e.call(FORMAT_STRING, &args![buffer, 0x104u32, NAME_FORMAT, name]);
                }
            }
            6 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let values = values_of(companion);
                let value = e.call(ACTOR_VALUE_BY_INDEX, &args![values, 0xdu32]).f64();
                let current = super::bits(ftol2(e, value));
                let companion = e.mem.u32(base + 0x68);
                let value = e.call(ACTOR_VALUE_CURRENT, &args![companion]).f64();
                let maximum = super::bits(ftol2(e, value));
                let text = setting_string(e, HEALTH_SETTING);
                e.call(
                    FORMAT_STRING,
                    &args![buffer, 0x104u32, HEALTH_FORMAT, text, current, maximum],
                );
            }
            _ => {}
        }
        let tile = e.mem.u32(base + 0x50);
        if tile != 0 {
            set_string(e, tile, 0xfc4, buffer);
        }
    });
}

// Typed from 007573d0
/// `CompanionWheelMenu::PlayReactivityBark` (engine map; `RET 4`: a topic). The topic's
/// info for the companion and the player (`TESTopic::GetMatchingInfo`) makes a stack
/// `DialogueItem` (`0083c520` with the info's `006733e0`, the topic, the info and the
/// companion); its first response is taken. For a response: with a form (`007af430`) the
/// companion's speech handle for the form's `0084e3a0` (`00933150(local, value, 0, 0x102,
/// 1)`) is assigned to `m_hCurrentReactivityBark` (`00418900`) and the local destroyed;
/// without one the companion's slot +0x284 speaks it (thirteen words: the response's
/// `00460140` object's word, the bark handle, the response's `0044ddc0`, `0084e3a0`, text
/// length, `009611e0` and `00441110` words, the player, 1, 1, 0, 0, 1; its `float` answer is
/// dropped). Then the subtitle is shown (`DisplayCompanionWheelSubtitle` with a copy of the
/// response's text and of the bark handle). The dialogue item is destroyed.
pub fn companion_wheel_menu_play_reactivity_bark(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    topic: u32,
) {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);
    let companion = e.mem.u32(base + 0x68);
    let info = if topic != 0 {
        e.call(TOPIC_GET_MATCHING_INFO, &args![topic, companion, player])
            .u32()
    } else {
        0
    };
    if info == 0 {
        return;
    }
    e.with_stack(0x1c, |e, item| {
        let word = e.call(INFO_SECOND_GENERIC_LOCATION, &args![info]).u32();
        e.call(
            DIALOGUE_ITEM_CONSTRUCT,
            &args![item, word, topic, info, companion],
        );
        e.call(DIALOGUE_ITEM_FIRST_RESPONSE, &args![item]);
        let response = e
            .call(DIALOGUE_ITEM_GET_CURRENT_RESPONSE, &args![item])
            .u32();
        if response != 0 {
            if e.mem.u32(response.wrapping_add(0x20)) != 0 {
                let form = e.mem.u32(response.wrapping_add(0x20));
                let value = e.mem.u32(form.wrapping_add(0xc));
                e.with_stack(0xc, |e, local| {
                    let handle = e
                        .call(
                            ACTOR_SPEECH_HANDLE,
                            &args![companion, local, value, 0u32, 0x102u32, 1u32],
                        )
                        .u32();
                    copy_sound_handle(e, base + 0x7c, handle);
                    // The local handle's destructor (`00483710`) does nothing.
                });
            } else {
                let worldspace = e.call(RESPONSE_WORLDSPACE, &args![response]).u32();
                let word = e.mem.u32(response.wrapping_add(0x18));
                let text = response;
                let length = e.call(STRING_LENGTH, &args![text]).u32();
                let value = e.mem.u32(response.wrapping_add(0xc));
                let form = e.mem.u32(response.wrapping_add(8));
                let object = e.mem.u32(response.wrapping_add(0x10));
                e.vcall(
                    companion,
                    0x284,
                    &args![
                        object,
                        base + 0x7c,
                        form,
                        value,
                        length,
                        word,
                        worldspace,
                        player,
                        1u32,
                        1u32,
                        0u32,
                        0u32,
                        1u32
                    ],
                );
            }
            // The by-value arguments: a `BSStringT` (+0) and a `BSSoundHandle` (+8), built in
            // the stack area the callee owns and destroys.
            e.with_stack(0x14, |e, block| {
                copy_sound_handle(e, block.addr() + 8, base + 0x7c);
                let text = response;
                e.call(STRING_CONSTRUCT, &args![block, text]);
                display_subtitle_at(e, this, block.addr());
            });
        }
        e.call(DIALOGUE_ITEM_DESTROY, &args![item]);
    });
}

// Typed from 007575b0
/// `CompanionWheelMenu::RunFollowerCommandScript` (engine map; `RET 4`: a topic). For the
/// topic's info for the companion and the player (`TESTopic::GetMatchingInfo`), each of its
/// two result scripts (`GetResultScript(0)`, then `(1)`) that has compiled data (the word at
/// +8 of `00500940`) runs on the companion with its script locals (`Script::Run(companion,
/// locals, 0, 1)`).
pub fn companion_wheel_menu_run_follower_command_script(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    topic: u32,
) {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);
    let companion = e.mem.u32(base + 0x68);
    let info = if topic != 0 {
        e.call(TOPIC_GET_MATCHING_INFO, &args![topic, companion, player])
            .u32()
    } else {
        0
    };
    if info == 0 {
        return;
    }
    for which in [0u32, 1] {
        let script = e.call(INFO_GET_RESULT_SCRIPT, &args![info, which]).u32();
        if script == 0 {
            continue;
        }
        let data = e.call(SCRIPT_HEADER, &args![script]).u32();
        if e.mem.u32(data + 8) == 0 {
            continue;
        }
        let companion = e.mem.u32(base + 0x68);
        let extra = e.call(EXTRA_LIST, &args![companion]).u32();
        let locals = e.call(EXTRA_GET_SCRIPT_LOCALS, &args![extra]).u32();
        let companion = e.mem.u32(base + 0x68);
        e.call(SCRIPT_RUN, &args![script, companion, locals, 0u32, 1u32]);
    }
}

/// `DisplayCompanionWheelSubtitle` on its by-value arguments at `block` (the `BSStringT` at
/// +0, the `BSSoundHandle` at +8); see `companion_wheel_menu_display_companion_wheel_subtitle`.
fn display_subtitle_at(e: &mut Engine, this: Ptr<CompanionWheelMenu>, block: u32) {
    let base = this.addr();
    let text = block;
    let handle = block + 8;
    let mut time = 0.0f32.to_bits();
    let shown = e.call(STRING_LENGTH, &args![text]).u32() != 0 && {
        // A setting's byte (`00408d60` in place): its +4.
        e.mem.u8(SUBTITLES_SETTING.wrapping_add(4)) != 0 || {
            let companion = e.mem.u32(base + 0x68);
            companion != 0
                && e.call(ACTOR_ALWAYS_SHOW_SUBTITLES, &args![companion])
                    .bool()
        }
    };
    if shown {
        if e.mem.u32(base + 0x58) != 0 {
            let chars = e.mem.u32(text);
            let tile = e.mem.u32(base + 0x58);
            set_string(e, tile, 0xfc4, chars);
        }
        let duration = e.call(SOUND_HANDLE_GET_DURATION, &args![handle]).i32();
        time = x87_store32(f64::from(duration));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if x87_load32(time) == zero {
            let chars = e.mem.u32(text);
            let length = e.call(STRLEN, &args![chars]).u32();
            // FILD qword of the length (high word 0), FSTP double.
            let length = f64::from(length);
            // A setting object's value address (`00403e20` on a constant setting): its +4.
            let per_character = SUBTITLE_SECONDS_SETTING + 4;
            let scale: f64 = e.global(SUBTITLE_SCALE_DOUBLE);
            let value = x87_mul(x87_load32(e.mem.u32(per_character)), length);
            time = x87_store32(x87_mul(value, scale));
        }
        let now = e.call(TIME_MS, &args![]).u32();
        let sum = x87_add(f64::from(now), x87_m32(time));
        let clear = super::bits(super::low_dword_signed(x87_fistp64_chop(X87Ext::from(sum))));
        e.mem.set_u32(base + 0x78, clear);
    }
    let _ = time;
    e.call(STRING_DESTROY, &args![text]);
    // The handle's destructor (`00483710`) does nothing, done in place.
}

// Typed from 00757690
/// `CompanionWheelMenu::DisplayCompanionWheelSubtitle` (engine map; `RET 0x14`: a
/// `BSStringT` and a `BSSoundHandle` by value, which it destroys). With a non-empty text
/// and subtitles on (the setting's text at `011d8928` non-empty, or a companion that always
/// shows subtitles): tile 12 (+0x58) gets the text as trait `0xfc4`; the clear time
/// (`m_nTimeToClearSubtitle`) becomes the time now (`00457fe0`) plus the handle's duration
/// (`GetDuration`, as a `float`), or, for a duration of 0, the text's length times the
/// `float` setting at `011d2178` times the `double` at `01017b70`; truncated (64-bit
/// `FISTP`, low word). The string (`004037d0`) and the handle (`00483710`) are destroyed.
pub fn companion_wheel_menu_display_companion_wheel_subtitle(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    text_0: u32,
    text_1: u32,
    handle_0: u32,
    handle_1: u32,
    handle_2: u32,
) {
    e.with_stack(0x14, |e, block| {
        let block = block.addr();
        for (offset, word) in [
            (0u32, text_0),
            (4, text_1),
            (8, handle_0),
            (0xc, handle_1),
            (0x10, handle_2),
        ] {
            e.mem.set_u32(block + offset, word);
        }
        display_subtitle_at(e, this, block);
    });
}

/// The talk-to path's actor calls (all `thiscall`): `00493bb0`, `00566950`, `00608d80`,
/// `0087f3d0`, `008ace90`, `008b3bb0` and `008b3c30` (byte answers), `008a8e50` (twice per
/// path: one per actor), `008a7a90`, `008bb520` (four words: a position by value and 0),
/// `MobileObject::GetCurrentPackage` (`009344a0`), the player's `004997b0` (a byte) and
/// `MagicCaster::InterruptCast` (`00815b00`, on the actor's +0x88).
const ACTOR_ANIMATION_BYTE: u32 = 0x0049_3bb0;
const PROCESS_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
const NPC_IS_FOURTH_KIND: u32 = 0x0060_8d80;
const ACTOR_GET_ESSENTIAL: u32 = 0x0087_f3d0;
const ACTOR_IS_GHOST: u32 = 0x008a_ce90;
const ACTOR_IS_PATHING_COMPLETE: u32 = 0x008b_3bb0;
const ACTOR_IS_ROTATING: u32 = 0x008b_3c30;
const ACTOR_STOP_ATTACK: u32 = 0x008a_8e50;
const ACTOR_RESET_ANIMATION_GROUPS: u32 = 0x008a_7a90;
const ACTOR_FACE: u32 = 0x008b_b520;
const MOBILE_GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const ACTOR_FLAGS_400: u32 = 0x0049_97b0;
const MAGIC_CASTER_INTERRUPT_CAST: u32 = 0x0081_5b00;
/// `TESPackage::IsInterruptPackage` (`00678610`), the package's type (`0041ca90`) and its
/// `0041d8a0` (a word whose `00726070` is tested).
const PACKAGE_IS_INTERRUPT: u32 = 0x0067_8610;
const PACKAGE_TYPE: u32 = 0x0041_ca90;
const PACKAGE_TIMESTAMP: u32 = 0x0041_d8a0;
/// `VATS::QuitVATSPlayback` (`009c8950`, two words, on `011f2250`) and
/// `Interface::QueueMenuCreate` (`00709470`, `cdecl`, six words).
const VATS: u32 = 0x011f_2250;
const VATS_QUIT_PLAYBACK: u32 = 0x009c_8950;
const QUEUE_MENU_CREATE: u32 = 0x0070_9470;
/// `Interface::GetMenuModeType` (`00702640`, no arguments).
const GET_MENU_MODE_TYPE: u32 = 0x0070_2640;
/// `TESTopic::GetTopic` (`0061a2d0`, `cdecl`, two words) and `TESTopic::CreateDialogueItem`
/// (`0061b320`, five words).
const TOPIC_GET_TOPIC: u32 = 0x0061_a2d0;
const TOPIC_CREATE_DIALOGUE_ITEM: u32 = 0x0061_b320;
/// The item's `0084e3a0` object and its `00619df0` (a byte), `DialogueItem::NextResponse`
/// (`0083c7e0`), the speaker's `0057b7c0` (three words) and the item's deleting destructor
/// (`005c90d0`, one word).
const TOPIC_BIT_0: u32 = 0x0061_9df0;
const DIALOGUE_ITEM_NEXT_RESPONSE: u32 = 0x0083_c7e0;
const REFERENCE_SAY_TOPIC: u32 = 0x0057_b7c0;
const DIALOGUE_ITEM_DELETE: u32 = 0x005c_90d0;
/// The companion's slot +0x428 object's test (`0047c850`), the reference name
/// (`0055d520`), `sprintf` (`00ec623a`, `cdecl`), the message shower (`007052f0`, `cdecl`,
/// six words), the setting at `011cf594`, `"%s %s"` (`01012058`) and the `float` at
/// `010162c0`.
const OBJECT_ALWAYS_FALSE: u32 = 0x0047_c850;
const REFERENCE_NAME: u32 = 0x0055_d520;
const SPRINTF: u32 = 0x00ec_623a;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_SETTING: u32 = 0x011c_f594;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// `TESPackage` and `DialoguePackage` type descriptors.
const TYPE_TESPACKAGE: u32 = 0x0118_46a0;
const TYPE_DIALOGUEPACKAGE: u32 = 0x0119_9c3c;

/// The dialogue package's word at +0x8c of `actor`'s current package (cast from
/// `TESPackage` to `DialoguePackage`), or `current` when it is not one.
fn dialogue_package_word(e: &mut Engine, actor: u32, current: u32) -> u32 {
    let package = e.call(MOBILE_GET_CURRENT_PACKAGE, &args![actor]).u32();
    let dialogue = e
        .call(
            RT_DYNAMIC_CAST,
            &args![package, 0u32, TYPE_TESPACKAGE, TYPE_DIALOGUEPACKAGE, 0u32],
        )
        .u32();
    if dialogue != 0 {
        e.mem.u32(dialogue + 0x8c)
    } else {
        current
    }
}

/// The byte at +0xe of the actor's process's slot +0x4d4 object (asked twice, as the code
/// does) is above 0x13; false when the process has none.
fn process_object_above_13(e: &mut Engine, actor: u32) -> bool {
    let process = e.mem.u32(actor.wrapping_add(0x68));
    if e.vcall(process, 0x4d4, &args![]).u32() == 0 {
        return false;
    }
    let process = e.mem.u32(actor.wrapping_add(0x68));
    let object = e.vcall(process, 0x4d4, &args![]).u32();
    e.mem.u8(object + 0xe) > 0x13
}

/// The package word's `0041d8a0` is set and its `00726070` is 0.
fn package_word_free(e: &mut Engine, package: u32) -> bool {
    e.call(PACKAGE_TIMESTAMP, &args![package]).u32() != 0 && {
        let word = e.call(PACKAGE_TIMESTAMP, &args![package]).u32();
        e.mem.u32(word.wrapping_add(4)) == 0
    }
}

/// The dialogue menu queued for `target` (`VATS::QuitVATSPlayback(0, 0)`, then
/// `Interface::QueueMenuCreate(4, target, word, 0, 1, 0)`).
fn queue_dialogue(e: &mut Engine, target: u32, word: u32) {
    e.call(VATS_QUIT_PLAYBACK, &args![VATS, 0u32, 0u32]);
    e.call(
        QUEUE_MENU_CREATE,
        &args![4u32, target, word, 0u32, 1u32, 0u32],
    );
}

/// The ends of the talk-to path.
enum TalkTo {
    /// Straight to the end of the function.
    Done,
    /// The item (when made) is deleted first.
    DeleteItem(u32),
}

// Typed from 00756980
/// Unnamed in the engine map (`thiscall`; run by the destructor when `bTalkToOnClose` is
/// set): starts a conversation with the wheel's companion. `speaker` is the player as read
/// on entry (compared with the player global, read again, at each test).
///
/// Nothing happens without a companion, for one whose slot +0x2e8 answers true, without a
/// process (`008d8520`), when the process's slot +0x52c is set and the companion's
/// +0x22c(0) false, or when the process's +0x610 is set. The speaker's and the companion's
/// processes' slot +0x27c words are read. When the companion's `00493bb0` and `00566950`
/// answer true and the speaker is the player, the dialogue menu is queued for the companion
/// and nothing else runs. The talk itself runs when the companion is not an `00493bb0`
/// actor or its +0x230 answers true, and either the speaker is not the player, or the
/// companion's +0x214 is 0, 9 or 4, or its process's +0x4d4 object's byte +0xe is above
/// 0x13; otherwise (and without a companion) the fallback runs: for the player as speaker
/// and a companion whose +0x428 object passes `0047c850`, `"%s %s"` of the companion's name
/// and a setting's string is shown (`007052f0`).
///
/// The talk stops for a companion whose `00608d80` or +0x22c(0) answers true, or (speaker
/// the player) whose +0x230 and `0087f3d0` do; a speaker other than the player needs the
/// companion to be the player and its own package to be an interrupt package or of type 0
/// or 9; with the player as speaker, a companion whose +0x230 answers true, or the player's
/// `004997b0` true with the companion's `00566950` false, needs `008ace90`. A greeting
/// topic (`TESTopic::GetTopic(0, 0)`, for the player or a speaker whose process's +0x604 is
/// set) makes a dialogue item (`CreateDialogueItem`). An item whose object passes
/// `00619df0`, with a first response and no next one, is spoken: a companion with +0x214 9
/// gets its process's +0x600(1) and its +0x418, and the function ends; otherwise
/// `0057b7c0(topic, 0, 0)` runs on the speaker (for the player as companion) or the
/// companion. Else the conversation is set up: the process's flag 0x200 (+0x614) when its
/// +0x4d4 object's byte is above 0x13; a companion with +0x214 0 faces the speaker
/// (`008bb520`); then for the player as speaker the companion turns to it (process +0x294,
/// unless pathing or rotating), both stop attacking, the speaker's dialogue package word is
/// taken, the process's +0x288 runs with the speaker and 2 or the companion and 1 (when the
/// companion's +0x2c8 is the player and the companion's package word is of type 0), dialogue
/// sounds end (type 4), the companion's cast is interrupted and either the dialogue menu is
/// queued or (+0x214 9) its process's +0x600(1) and its +0x418 run. For another speaker
/// (unless the menu mode is `0x3f1` or the player's process's +0x3fc refuses the speaker)
/// the same is done for the speaker, with flag 0x400 (+0x614) or `008a7a90` for each. The
/// item is then deleted.
pub fn fn_00756980(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let speaker: u32 = e.global(PLAYER);
    let companion = e.mem.u32(this.addr() + 0x68);
    if companion == 0 || e.vcall(companion, 0x2e8, &args![]).bool() {
        return;
    }
    let process = e.mem.u32(companion.wrapping_add(0x68));
    if process == 0 {
        return;
    }
    if e.vcall(process, 0x52c, &args![]).u32() != 0
        && !e.vcall(companion, 0x22c, &args![0u32]).bool()
    {
        return;
    }
    if e.vcall(process, 0x610, &args![]).u32() != 0 {
        return;
    }
    let speaker_process = e.mem.u32(speaker.wrapping_add(0x68));
    let speaker_package = e.vcall(speaker_process, 0x27c, &args![]).u32();
    let companion_package = e.vcall(process, 0x27c, &args![]).u32();
    if speaker == 0 {
        return;
    }
    let is_player = |e: &Engine, actor: u32| actor == e.global::<u32>(PLAYER);
    if e.call(ACTOR_ANIMATION_BYTE, &args![companion]).bool()
        && is_player(e, speaker)
        && e.call(PROCESS_FORCE_NEXT_UPDATE, &args![companion]).bool()
    {
        queue_dialogue(e, companion, 0);
        return;
    }
    let talks = !e.call(ACTOR_ANIMATION_BYTE, &args![companion]).bool()
        || e.vcall(companion, 0x230, &args![]).bool();
    let talks = talks
        && (!is_player(e, speaker)
            || e.vcall(companion, 0x214, &args![]).u32() == 0
            || e.vcall(companion, 0x214, &args![]).u32() == 9
            || e.vcall(companion, 0x214, &args![]).u32() == 4
            || process_object_above_13(e, companion));
    if !talks {
        fallback_message(e, companion, speaker);
        return;
    }
    match talk_to(
        e,
        this,
        companion,
        process,
        speaker,
        speaker_package,
        companion_package,
    ) {
        TalkTo::Done => {}
        TalkTo::DeleteItem(item) => {
            if item != 0 {
                e.call(DIALOGUE_ITEM_DELETE, &args![item, 1u32]);
            }
        }
    }
}

/// `00756980`'s fallback (`0075732a`): see there.
fn fallback_message(e: &mut Engine, companion: u32, speaker: u32) {
    if companion == 0 || e.vcall(companion, 0x428, &args![]).u32() == 0 {
        return;
    }
    if speaker != e.global::<u32>(PLAYER) {
        return;
    }
    let object = e.vcall(companion, 0x428, &args![]).u32();
    if !e.call(OBJECT_ALWAYS_FALSE, &args![object]).bool() {
        return;
    }
    let text = setting_string(e, MESSAGE_SETTING);
    let name = e.call(REFERENCE_NAME, &args![companion]).u32();
    e.with_stack(0xc8, |e, buffer| {
        e.call(SPRINTF, &args![buffer, TWO_STRINGS_FORMAT, name, text]);
        let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
        e.call(
            SHOW_MESSAGE,
            &args![buffer, 0u32, 0u32, 0u32, seconds, 0u32],
        );
    });
}

/// `00756980`'s talk (`00756bb4` on): see there.
fn talk_to(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    companion: u32,
    process: u32,
    speaker: u32,
    speaker_package: u32,
    companion_package: u32,
) -> TalkTo {
    let is_player = |e: &Engine, actor: u32| actor == e.global::<u32>(PLAYER);
    if e.call(NPC_IS_FOURTH_KIND, &args![companion]).bool() {
        return TalkTo::Done;
    }
    if e.vcall(companion, 0x22c, &args![0u32]).bool() {
        return TalkTo::Done;
    }
    if is_player(e, speaker)
        && e.vcall(companion, 0x230, &args![]).bool()
        && e.call(ACTOR_GET_ESSENTIAL, &args![companion]).bool()
    {
        return TalkTo::Done;
    }
    if !is_player(e, speaker) {
        if !is_player(e, companion) {
            return TalkTo::Done;
        }
        let package = e.call(MOBILE_GET_CURRENT_PACKAGE, &args![speaker]).u32();
        if !e.call(PACKAGE_IS_INTERRUPT, &args![package]).bool() {
            let package = e.call(MOBILE_GET_CURRENT_PACKAGE, &args![speaker]).u32();
            if e.call(PACKAGE_TYPE, &args![package]).u32() != 0 {
                let package = e.call(MOBILE_GET_CURRENT_PACKAGE, &args![speaker]).u32();
                if e.call(PACKAGE_TYPE, &args![package]).u32() != 9 {
                    return TalkTo::Done;
                }
            }
        }
    }
    if is_player(e, speaker) {
        let needs_check = e.vcall(companion, 0x230, &args![]).bool() || {
            let player: u32 = e.global(PLAYER);
            e.call(ACTOR_FLAGS_400, &args![player]).bool()
                && !e.call(PROCESS_FORCE_NEXT_UPDATE, &args![companion]).bool()
        };
        if needs_check && !e.call(ACTOR_IS_GHOST, &args![companion]).bool() {
            return TalkTo::Done;
        }
    }
    let speaker_may_greet = |e: &mut Engine| {
        let process = e.mem.u32(speaker.wrapping_add(0x68));
        e.vcall(process, 0x604, &args![]).bool()
    };
    let topic = if is_player(e, speaker) || speaker_may_greet(e) {
        e.call(TOPIC_GET_TOPIC, &args![0u32, 0u32]).u32()
    } else {
        0
    };
    let mut item = 0u32;
    if topic != 0 {
        if is_player(e, speaker) {
            let player: u32 = e.global(PLAYER);
            item = e
                .call(
                    TOPIC_CREATE_DIALOGUE_ITEM,
                    &args![topic, companion, player, 0u32, 0u32, 0u32],
                )
                .u32();
        } else if speaker_may_greet(e) {
            let player: u32 = e.global(PLAYER);
            item = e
                .call(
                    TOPIC_CREATE_DIALOGUE_ITEM,
                    &args![topic, speaker, player, 0u32, 0u32, 0u32],
                )
                .u32();
        }
    }
    if item != 0 {
        let object = e.mem.u32(item.wrapping_add(0xc));
        let spoken = e.call(TOPIC_BIT_0, &args![object]).bool()
            && e.call(DIALOGUE_ITEM_FIRST_RESPONSE, &args![item]).bool()
            && !e.call(DIALOGUE_ITEM_NEXT_RESPONSE, &args![item]).bool();
        if spoken {
            if e.vcall(companion, 0x214, &args![]).u32() == 9 {
                let process = e.mem.u32(companion.wrapping_add(0x68));
                e.vcall(process, 0x600, &args![1u32]);
                e.vcall(companion, 0x418, &args![]);
                return TalkTo::Done;
            }
            let target = if is_player(e, companion) {
                speaker
            } else {
                companion
            };
            e.call(REFERENCE_SAY_TOPIC, &args![target, topic, 0u32, 0u32]);
            return TalkTo::DeleteItem(item);
        }
    }
    if process_object_above_13(e, companion) {
        let process = e.mem.u32(companion.wrapping_add(0x68));
        e.vcall(process, 0x614, &args![0x200u32]);
    }
    if e.vcall(companion, 0x214, &args![]).u32() == 0 {
        let position = e.vcall(speaker, 0x1f4, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        e.call(ACTOR_FACE, &args![companion, x, y, z, 0u32]);
    }
    let mut word = 0u32;
    if is_player(e, speaker) {
        if !e.call(ACTOR_IS_PATHING_COMPLETE, &args![companion]).bool()
            && !e.call(ACTOR_IS_ROTATING, &args![companion]).bool()
        {
            let process = e.mem.u32(companion.wrapping_add(0x68));
            e.vcall(process, 0x294, &args![companion]);
        }
        e.call(ACTOR_STOP_ATTACK, &args![speaker]);
        e.call(ACTOR_STOP_ATTACK, &args![companion]);
        word = dialogue_package_word(e, speaker, word);
        // The code also keeps the wheel's companion in a local it never reads.
        let _ = e.mem.u32(this.addr() + 0x68);
        let target = e.vcall(companion, 0x2c8, &args![]).u32();
        if target == e.global::<u32>(PLAYER)
            && companion_package != 0
            && e.call(PACKAGE_TYPE, &args![companion_package]).u32() == 0
        {
            if package_word_free(e, companion_package) {
                e.vcall(process, 0x288, &args![speaker, 2u32]);
            } else {
                e.vcall(process, 0x288, &args![companion, 1u32]);
            }
        }
        let audio = e.mem.u32(AUDIO_OBJECT);
        e.call(AUDIO_END_ALL_SOUNDS_OF_TYPE, &args![audio, 4u32]);
        e.call(MAGIC_CASTER_INTERRUPT_CAST, &args![companion + 0x88]);
        if e.vcall(companion, 0x214, &args![]).u32() != 9 {
            let target = if is_player(e, speaker) {
                companion
            } else {
                speaker
            };
            queue_dialogue(e, target, word);
        } else {
            let process = e.mem.u32(companion.wrapping_add(0x68));
            e.vcall(process, 0x600, &args![1u32]);
            e.vcall(companion, 0x418, &args![]);
        }
        return TalkTo::DeleteItem(item);
    }
    if e.call(GET_MENU_MODE_TYPE, &args![]).u32() == 0x3f1 {
        return TalkTo::DeleteItem(item);
    }
    let player: u32 = e.global(PLAYER);
    let player_process = e.mem.u32(player.wrapping_add(0x68));
    if !e.vcall(player_process, 0x3fc, &args![speaker]).bool() {
        return TalkTo::Done;
    }
    let audio = e.mem.u32(AUDIO_OBJECT);
    e.call(AUDIO_END_ALL_SOUNDS_OF_TYPE, &args![audio, 4u32]);
    e.call(ACTOR_STOP_ATTACK, &args![speaker]);
    e.call(ACTOR_STOP_ATTACK, &args![companion]);
    if !e.call(ACTOR_ANIMATION_BYTE, &args![speaker]).bool() {
        word = dialogue_package_word(e, speaker, word);
    }
    let mode = if package_word_free(e, speaker_package) {
        2u32
    } else {
        1
    };
    let process = e.mem.u32(speaker.wrapping_add(0x68));
    e.vcall(process, 0x288, &args![speaker, mode]);
    e.call(MAGIC_CASTER_INTERRUPT_CAST, &args![companion + 0x88]);
    for actor in [companion, speaker] {
        if is_player(e, actor) {
            e.call(ACTOR_RESET_ANIMATION_GROUPS, &args![actor]);
        } else {
            let process = e.mem.u32(actor.wrapping_add(0x68));
            e.vcall(process, 0x614, &args![0x400u32]);
        }
    }
    let target = if is_player(e, speaker) {
        companion
    } else {
        speaker
    };
    queue_dialogue(e, target, word);
    TalkTo::DeleteItem(item)
}

/// This unit's native functions, by exe address. `Do_UseStim` (`00756490`) is not one: it is
/// overridable, and the crash and leak fixes replace it.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0075_4bf0,
            companion_wheel_menu_get_class(Ptr<CompanionWheelMenu>) -> u32
        ),
        entry!(
            0x0075_4c30,
            companion_wheel_menu_scalar_deleting_destructor(
                Ptr<CompanionWheelMenu>,
                u32,
            ) -> Ptr<CompanionWheelMenu>
        ),
        entry!(0x0075_4c60, fn_00754c60(Ptr<CompanionWheelMenu>)),
        entry!(
            0x0075_4cf0,
            companion_wheel_menu_create_companion_wheel_menu(u32) -> bool
        ),
        entry!(
            0x0075_4d90,
            companion_wheel_menu_get_should_companion_wheel_open(u32) -> bool
        ),
        entry!(0x0075_4de0, companion_wheel_menu_create(u32) -> u32),
        entry!(0x0075_5260, fn_00755260() -> u32),
        entry!(0x0075_5270, companion_wheel_menu_close(u8)),
        entry!(
            0x0075_52e0,
            companion_wheel_menu_do_click(Ptr<CompanionWheelMenu>, i32, u32)
        ),
        entry!(
            0x0075_5480,
            companion_wheel_menu_do_idle(Ptr<CompanionWheelMenu>)
        ),
        entry!(0x0075_5660, fn_00755660(f32) -> f64),
        entry!(0x0075_5680, fn_00755680(Ptr) -> bool),
        entry!(
            0x0075_56b0,
            companion_wheel_menu_do_gamepad(Ptr<CompanionWheelMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0075_5760,
            companion_wheel_menu_do_enter(Ptr<CompanionWheelMenu>, i32, u32)
        ),
        entry!(
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(Ptr<CompanionWheelMenu>, i32, u8)
        ),
        entry!(
            0x0075_5c50,
            companion_wheel_menu_set_button_as_highlighted_ov2(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(0x0075_5d90, fn_00755d90(Ptr<CompanionWheelMenu>, u32)),
        entry!(
            0x0075_5dc0,
            companion_wheel_menu_set_button_context_text(Ptr<CompanionWheelMenu>, i32)
        ),
        entry!(
            0x0075_60c0,
            companion_wheel_menu_do_toggle_near_far(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_61b0,
            companion_wheel_menu_do_toggle_aggressive_passive(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_62b0,
            companion_wheel_menu_do_toggle_ranged_melee(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_63a0,
            companion_wheel_menu_do_toggle_stay_follow(Ptr<CompanionWheelMenu>)
        ),
        entry!(0x0075_68d0, fn_007568d0(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6930, fn_00756930(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6960, fn_00756960(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6980, fn_00756980(Ptr<CompanionWheelMenu>)),
        entry!(
            0x0075_73d0,
            companion_wheel_menu_play_reactivity_bark(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(
            0x0075_75b0,
            companion_wheel_menu_run_follower_command_script(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(
            0x0075_7690,
            companion_wheel_menu_display_companion_wheel_subtitle(
                Ptr<CompanionWheelMenu>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ),
    ]
}
