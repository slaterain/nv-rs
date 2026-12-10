//! The roulette menu (engine-fallout-interface's `roulettemenu`) native: the menu's class,
//! destructor, tile attaching, close, 3D preparation, bet tile preparation, creation and render,
//! the click and idle handlers with their per-state helpers, the bet index, the chip and cursor
//! updates and the chip count text.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]). The exe's x87 steps are kept
//! as the helpers do them: the translations and these natives must round at the same points, so
//! each `FLD`/`FSTP`/`FMUL`/`FDIV` is the same helper call with the same words.

use crate::interface::interface_cpp::in_place as cpp_in_place;
use crate::interface::interface_ranges::in_place;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::Ptr;

/// The addresses this module does in place (their calls are left out of the differential tests).
pub const IN_PLACE: &[u32] = &[
    0x004b_7210, // the manager singleton
    0x0055_9450, // the word at +0
    0x0068_15c0, // a word's own address
    0x0072_6070, // the word at +4
    0x0045_cd60, // the manager's word at +0x28
    0x0082_56d0, // the words at +4 and +0 are both zero
    0x0096_a2d0, // an 8-byte list's constructor
];

/// `RouletteMenu::pMe` and the statics beside it (`pCasinoData`, `pCasino`), the model node and
/// the 3D camera (`spModel`, `sp3DCamera`), the menu's trait ids (`011da870`, `011da86c`), the
/// player and the model loader.
const ROULETTE_MENU: u32 = 0x011d_a878;
const CASINO_DATA: u32 = 0x011d_a87c;
const CASINO: u32 = 0x011d_a880;
const MODEL_NODE: u32 = 0x011d_a8a0;
const CAMERA_NODE: u32 = 0x011d_a8d0;
const PLAYER: u32 = 0x011d_ea3c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The menu's vtable (`01075f7c`).
const ROULETTE_MENU_VTABLE: u32 = 0x0107_5f7c;

/// The bet and chip trait (`011da86c`).
const BET_TRAIT: u32 = 0x011d_a86c;
/// `RouletteMenu` fields (Xbox PDB names, the PC code's offsets): `pTiles` (+0x2c, eleven),
/// `eRouletteState` (+0x28), `uiPrevIdleTick` (+0x58), `betTileInfoArray` (+0x5c, 0x9f records of
/// 0x64 bytes), `iNumberStrip` (+0x3e7c), `pBetList` (+0x3e78), the table, grid and cursor
/// geometries (+0x3f14, +0x3f18, +0x3f1c), the bet and shadow geometry arrays (+0x3f20 and
/// +0x3f48, ten each), the wheel texture (+0x3f7c), the table animations (+0x3f84, three),
/// `fRadius` (+0x3f90), `fValidRadius` (+0x3f94), `fSpecialRadius` (+0x3f98), the faces
/// (+0x3f70, +0x3f74, +0x3f78), the cursor positions (+0x3fd4, +0x3fd8, +0x3fdc),
/// `iNextModelIndex` (+0x3fe0), `iNumBetsSet` (+0x3fe4), `iCurrentBet` (+0x3fe8),
/// `iTotalBet` (+0x3fec), `iChipCount` (+0x3ff0), `iLuckValue` (+0x3ff4), `iTotalWinnings`
/// (+0x3ff8), `iMinBet` (+0x3ffc), `iMaxBet` (+0x4000), `iResultValue` (+0x4004),
/// `iSpinAnimIndex` (+0x4008), `bCleanTable` (+0x400c), `bLucky` (+0x400d), `bUnlucky`
/// (+0x400e), `bRunScriptOnExit` (+0x400f) and `iCheatToggle` (+0x4010).
const TILES: u32 = 0x2c;
const BET_TILES: u32 = 0x5c;
const BET_TILE_SIZE: u32 = 0x64;
const BET_TILE_COUNT: u32 = 0x9f;
const BET_LIST: u32 = 0x3e78;
const TABLE_GEOMETRY: u32 = 0x3f14;
const GRID_GEOMETRY: u32 = 0x3f18;
const CURSOR_GEOMETRY: u32 = 0x3f1c;
const BET_GEOMETRY: u32 = 0x3f20;
const BET_SHADOW_GEOMETRY: u32 = 0x3f48;
const WHEEL_TEXTURE: u32 = 0x3f7c;
const TABLE_ANIMATIONS: u32 = 0x3f84;
const CURRENT_BET_FACE: u32 = 0x3f70;
const VALID_BET_FACE: u32 = 0x3f74;
const INVALID_BET_FACE: u32 = 0x3f78;
const TABLE_ANIM_MANAGER: u32 = 0x3f80;
const LUCK_VALUE: u32 = 0x3ff4;
const RESULT_VALUE: u32 = 0x4004;
const SPIN_ANIM_INDEX: u32 = 0x4008;
const LUCKY: u32 = 0x400d;
const UNLUCKY: u32 = 0x400e;

/// The menu's state, the chip stack's model index and bet, the valid and special radii
/// and the wheel's number strip.
const STATE: u32 = 0x28;
const PREV_IDLE_TICK: u32 = 0x58;
const CLEAN_TABLE: u32 = 0x400c;
const RUN_SCRIPT_ON_EXIT: u32 = 0x400f;
const CHEAT_TOGGLE: u32 = 0x4010;
const NEXT_MODEL_INDEX: u32 = 0x3fe0;
const NUM_BETS_SET: u32 = 0x3fe4;
const CURRENT_BET: u32 = 0x3fe8;
const TOTAL_BET: u32 = 0x3fec;
const CHIP_COUNT: u32 = 0x3ff0;
const MAX_BET: u32 = 0x4000;
const MIN_BET: u32 = 0x3ffc;
const CURSOR_X: u32 = 0x3fd4;
const CURSOR_Y: u32 = 0x3fd8;
const CURSOR_Z: u32 = 0x3fdc;
const VALID_RADIUS: u32 = 0x3f94;
const SPECIAL_RADIUS: u32 = 0x3f98;
const NUMBER_STRIP: u32 = 0x3e7c;

/// `MemoryManager` free (`00401030`, `cdecl`).
const FREE: u32 = 0x0040_1030;
/// `00969b20` on the player, `00b5d180` and `00572160` on scene nodes, the bet list's node
/// free (`00470470`) and deleting destructor (`004702f0`, `RET 4`), the vector destructor
/// (`00ec5fce`) and the `Menu` destructor body (`00a1c520`).
const PLAYER_METHOD: u32 = 0x0096_9b20;
const NODE_REMOVE: u32 = 0x00b5_d180;
const NODE_DETACH: u32 = 0x0057_2160;
const LIST_FREE_NODES: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const MENU_DESTRUCT: u32 = 0x00a1_c520;
/// `Tile::SetFloat` reached from the tile alpha helper.
const TILE_ALPHA_SLOT: u32 = 0xfa9;
/// `Tile::Poke` (`00a01290`, `RET 8`), `Tile::SetInt`-like `00700320` (`RET 8`),
/// `0043b4a0` (`RET 4`: a node's child), a list's first data slot (`0073ac90`), a node's
/// item slot (`006317a0`) and its next (`007b52d0`), the last three done in place.
const TILE_POKE: u32 = 0x00a0_1290;
const TILE_SET_INT: u32 = 0x0070_0320;
const NODE_CHILD: u32 = 0x0043_b4a0;
/// The cursor fade the close and the idle restore (`01023cd8`) and the hidden tile alpha
/// (`0101e704`).
const CURSOR_FADE: u32 = 0x0102_3cd8;
const HIDDEN_ALPHA: u32 = 0x0101_e704;
/// The chip stack's height step (`01070e78`), the wheel's angle step and scale
/// (`01076360`, `01023128`), the identity matrix (`011a9448`) and the wheel node's name
/// (`01076348`).
const CHIP_STEP: u32 = 0x0107_0e78;
const WHEEL_STEP: u32 = 0x0107_6360;
const WHEEL_SCALE: u32 = 0x0102_3128;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const WHEEL_NODE_NAME: u32 = 0x0107_6348;
/// `004a0c90` (`RET 4`: a rotation by an angle), `0043fa80` (`RET 4`: the rotation set) and
/// `004aae30` (`cdecl`: a child by name).
const ROTATION: u32 = 0x004a_0c90;
const SET_ROTATION: u32 = 0x0043_fa80;
const GET_OBJECT_BY_NAME: u32 = 0x004a_ae30;
/// The render function's callees: `007148c0` (`RET 8`), `0045c670`, `008d80e0`,
/// `00c4f270` (`RET 4`), `007fd640`, `004a0fd0` (`RET 4`),
/// `006629f0`, `BSShaderUtil::AccumulateScene` (`00b6bee0`, `cdecl`), `00b6c0d0` (`cdecl`)
/// and `00c4f2d0`; the camera's `float` (`01030ff4`).
const RENDER_007148C0: u32 = 0x0071_48c0;
const RENDER_0045C670: u32 = 0x0045_c670;
const RENDER_008D80E0: u32 = 0x008d_80e0;
const RENDER_00C4F270: u32 = 0x00c4_f270;
const RENDER_007FD640: u32 = 0x007f_d640;
const RENDER_004A0FD0: u32 = 0x004a_0fd0;
const RENDER_006629F0: u32 = 0x0066_29f0;
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const RENDER_00B6C0D0: u32 = 0x00b6_c0d0;
const RENDER_00C4F2D0: u32 = 0x00c4_f2d0;
const CAMERA_VALUE: u32 = 0x0103_0ff4;
/// `0045bb80` (a node's world translation) and `00439ef0` (`RET 8`: the point difference),
/// `00457990` (`ST0`: a point's length).
const WORLD_TRANSLATE: u32 = 0x0045_bb80;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
/// `BSAudio` (`00453a70`), `GetSoundHandleByName` (`00ad7550`, `RET 0xc`) and
/// `BSSoundHandle::Play` (`00ad8830`, `RET 4`).
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// The chip text's setting (`011d3e08`), format (`01070e80`), the name format (`01012058`) and
/// the padded count format (`01029ca8`).
const CHIP_SETTING: u32 = 0x011d_3e08;
const CHIPS_FORMAT: u32 = 0x0107_0e80;
const NAME_FORMAT: u32 = 0x0101_2058;
const PADDED_FORMAT: u32 = 0x0102_9ca8;
/// `Tile::SetString` (`00a01350`, `RET 0xc`), `sprintf_s` (`00406d00`) and the menu's trait
/// (`011da870`).
const TILE_SET_STRING: u32 = 0x00a0_1350;
const SPRINTF_S: u32 = 0x0040_6d00;
const MENU_TRAIT: u32 = 0x011d_a870;

/// The idle's statics and constants: the function-local static's guard (`011da914`) and object
/// (`011da908`), its exit destructor, `atexit` (`00ec658f`), the timer (`011f6394`) and the
/// state seen on the last idle (`011a081c`), the spin's elapsed time (`011da904`), the
/// "wrong bet" sound toggle (`011da900`), the interface's top-menu test (`00702450`) and
/// `004b71d0`, the sticks' and mouse's entry points, `00408820` (a float's magnitude), the
/// screen width and `00706e50`.
const IDLE_GUARD: u32 = 0x011d_a914;
const IDLE_STATIC: u32 = 0x011d_a908;
const IDLE_STATIC_DESTRUCT: u32 = 0x00fd_80d0;
const ATEXIT: u32 = 0x00ec_658f;
const TIMER: u32 = 0x011f_6394;
const LAST_STATE: u32 = 0x011a_081c;
const SPIN_TIME: u32 = 0x011d_a904;
const INVALID_SOUND_PLAYED: u32 = 0x011d_a900;
const INTERFACE_IS_TOP_MENU_ID: u32 = 0x0070_2450;
const PLATFORM_SWAP_FLAG: u32 = 0x004b_71d0;
const STICK: u32 = 0x00a2_3390;
const MOUSE: u32 = 0x00a2_39e0;
const ABS: u32 = 0x0040_8820;
const SCREEN_WIDTH: u32 = 0x0071_5d40;
const SCREEN_FN: u32 = 0x0070_6e50;
/// The idle's `double`s and `float`s: 1000.0 (`01017b70`), the stick dead zone
/// (`010718f0`), the stick and mouse scales (`01029790`, `01020758`), 2.0 (`01011590`), the
/// cursor speed (`01021f44`), the cursor limits (`010762f8`/`010762f0`,
/// `010762e8`/`010762e0`, `010356d0`/`0101f414`, `010762d8`/`010762d0`) and the payout step
/// (`010290b0`).
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const STICK_DEAD_ZONE: u32 = 0x0107_18f0;
const STICK_SCALE: u32 = 0x0102_9790;
const MOUSE_SCALE: u32 = 0x0102_0758;
const TWO_DOUBLE: u32 = 0x0101_1590;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const CURSOR_SPEED: u32 = 0x0102_1f44;
const CURSOR_MIN_X: u32 = 0x0107_62f8;
const CURSOR_MIN_X_SET: u32 = 0x0107_62f0;
const CURSOR_MIN_Y: u32 = 0x0107_62e8;
const CURSOR_MIN_Y_SET: u32 = 0x0107_62e0;
const CURSOR_MAX_X: u32 = 0x0103_56d0;
const CURSOR_MAX_X_SET: u32 = 0x0101_f414;
const CURSOR_MAX_Y: u32 = 0x0107_62d8;
const CURSOR_MAX_Y_SET: u32 = 0x0107_62d0;
const PAYOUT_STEP: u32 = 0x0102_90b0;
/// `Menu::StartFadeOut` (`00a1d910`), `Tile::SetInt`-like `00700320` (`RET 8`) and
/// `Tile::Poke` (`00a01290`, `RET 8`).
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
/// The casino's item (`007316d0`), its limits (`00504e60`, the word at +0x28), its end script
/// (`00504e40`), its payout level (`00737e30`), `Actor::GetItemCountinContainer`
/// (`00575610`, `RET 4`), `Actor::GetPickUpSoundName` (`008adcf0`, `RET 0xc`),
/// `TESFullName::GetFullName` (`00482720`, `cdecl`), the message box (`007052f0`, `cdecl`,
/// six words), the script's run (`0060c9c0`, `RET 4`) and the player's vtable +0x17c
/// (removing an item, ten words).
const CASINO_ITEM: u32 = 0x0073_16d0;
const CASINO_LIMITS: u32 = 0x0050_4e60;
const CASINO_SCRIPT: u32 = 0x0050_4e40;
const CASINO_LIMIT: u32 = 0x0073_7e30;
const GET_ITEM_COUNT_IN_CONTAINER: u32 = 0x0057_5610;
const GET_PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const GET_FULL_NAME: u32 = 0x0048_2720;
const SHOW_MESSAGE_FN: u32 = 0x0070_52f0;
const SCRIPT_RUN: u32 = 0x0060_c9c0;
/// The local container the winnings go through: constructor (`00481610`), add (`004818e0`,
/// `RET 0xc`), give (`004821a0`, `RET 8`) and destructor (`00481680`).
const CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const CONTAINER_ADD: u32 = 0x0048_18e0;
const CONTAINER_GIVE: u32 = 0x0048_21a0;
const CONTAINER_DESTRUCT: u32 = 0x0048_1680;
/// The `BSString` helpers: destroy (`004037d0`) and format (`00406f60`, `cdecl`).
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// The controller manager's sequence start (`0047aab0`, `RET 0x18`) and stop (`0047b220`,
/// `RET 8`), a sequence's length (`00508100`, `ST0`), whether a node is culled (`00456610`,
/// `AL`) and the app-culled setter (`00450f90`, `RET 4`).
const ACTIVATE_SEQUENCE: u32 = 0x0047_aab0;
const DEACTIVATE_SEQUENCE: u32 = 0x0047_b220;
const SEQUENCE_LENGTH: u32 = 0x0050_8100;
const IS_CULLED: u32 = 0x0045_6610;
const SET_APP_CULLED: u32 = 0x0045_0f90;
/// `NiFixedString` from text (`00438170`, `RET 4`) and its destructor (`004381b0`).
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTROY: u32 = 0x0043_81b0;
/// The bet list's first-node removal (`0063f7b0`, `thiscall` on the list).
const LIST_REMOVE_FIRST: u32 = 0x0063_f7b0;
/// The message box's icon (`01049638`) and the float it is given (`010162c0`).
const MESSAGE_ICON: u32 = 0x0104_9638;
const MESSAGE_VALUE: u32 = 0x0101_62c0;
/// The idle's game setting texts, formats and icons: the lost and won messages, the payout
/// result and its lucky and unlucky words, the no-win text, the outside bet's description
/// and the two icons.
const LOST_LAST_SETTING: u32 = 0x011d_3db4;
const LOST_MIDDLE_SETTING: u32 = 0x011d_3114;
const WON_LAST_SETTING: u32 = 0x011d_3abc;
const WON_FOURTH_SETTING: u32 = 0x011d_4e7c;
const WON_THIRD_SETTING: u32 = 0x011d_3114;
const PAYOUT_LAST_SETTING: u32 = 0x011d_3114;
const PAYOUT_THIRD_SETTING: u32 = 0x011d_5050;
const LUCKY_SETTING: u32 = 0x011d_3a98;
const UNLUCKY_SETTING: u32 = 0x011d_2ff4;
const LOSS_SETTING: u32 = 0x011d_3474;
const NO_WIN_SETTING: u32 = 0x011d_3f88;
const LOST_FORMAT: u32 = 0x0101_c178;
const WON_FORMAT: u32 = 0x0107_0d8c;
const RESULT_FORMAT: u32 = 0x0107_0d0c;
const ONE_STRING_FORMAT: u32 = 0x0101_9f08;
const LOST_ICON: u32 = 0x0102_08a0;
const WON_ICON: u32 = 0x0103_a830;
const OUTSIDE_BET_FORMAT: u32 = 0x0107_62c4;
/// The two settings every description uses (`011d3f4c` first, then `011d4dbc`).
const DESCRIPTION_SETTING_A: u32 = 0x011d_3f4c;
const DESCRIPTION_SETTING_B: u32 = 0x011d_4dbc;

/// The menu sounds (`.rdata`): bet, remove, change, spin, win, invalid and refuse.
const SOUND_BET: u32 = 0x0107_6324;
const SOUND_REMOVE: u32 = 0x0107_6294;
const SOUND_CHANGE: u32 = 0x0107_627c;
const SOUND_SPIN: u32 = 0x0107_6310;
const SOUND_WIN: u32 = 0x0107_6300;
const SOUND_INVALID: u32 = 0x0107_62ac;
const SOUND_REFUSE: u32 = 0x0102_5cc4;
const MODEL_LOADER_RELEASE: u32 = 0x0045_a5e0;
/// The CRT string helpers: `strcpy_s` (`00406d30`), `strlen` (`0044a670`).
const STRCPY_S: u32 = 0x0040_6d30;
const STRLEN: u32 = 0x0044_a670;
/// `NiPointer` assignment (`0066b0d0`, `RET 4`) and its destructor (`0045cec0`).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTROY: u32 = 0x0045_cec0;
/// The scene node getter (`00450b80`, `cdecl`, a word).
const SCENE_NODE: u32 = 0x0045_0b80;
/// `InterfaceManager` (`004b7210`), its cursor tile at +0x28 (`0045cd60`), `Tile::SetFloat`
/// (`00a012d0`, `RET 0xc`) and `Tile::SetString` (`00a01350`, `RET 0xc`).
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
/// `004bc1f0` (`RET 0xc`, three floats: a node's local translation) and `00a59c60` (`RET 4`:
/// the translation from a point).
const SET_TRANSLATE: u32 = 0x004b_c1f0;
const SET_TRANSLATE_FROM_POINT: u32 = 0x00a5_9c60;
/// `0043d410` (`RET 0xc`: a point from three words).
const POINT_CONSTRUCT: u32 = 0x0043_d410;
/// `00504e00` (`thiscall` on the casino, `RET 4`: one of its models, whose vtable +0x14 gives
/// the path).
const CASINO_MODEL: u32 = 0x0050_4e00;
/// Paths (`.rdata`): the grid and cursor models and the shadow suffix.
const GRID_MODEL_PATH: u32 = 0x0107_5fc4;
const CURSOR_MODEL_PATH: u32 = 0x0107_5ff8;
const SHADOW_SUFFIX: u32 = 0x0107_0944;
const CURSOR_FADE_LEAVE: u32 = 0x0104_ef80;
const RESTING_HEIGHT: u32 = 0x0102_caf8;
/// `00944460` (`cdecl`, two words: a random number in a range) and
/// `MiscStatManager::Increment` (`004d5c60`, `cdecl`).
const RANDOM: u32 = 0x0094_4460;
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
/// `0043c490` (a node's local translation) and `004a0c90` (`RET 4`: a rotation by an angle).
const LOCAL_TRANSLATE: u32 = 0x0043_c490;

/// `pTiles[index]`.
fn tile(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(TILES).wrapping_add(index.wrapping_mul(4)))
}

/// The model node (`spModel`).
fn model(e: &Engine) -> u32 {
    e.mem.u32(MODEL_NODE)
}

/// A path from one of the casino's models (`00504e00(index)`, its vtable +0x14).
fn casino_model_path(e: &mut Engine, index: u32) -> u32 {
    let casino = e.global::<u32>(CASINO);
    let model = e.call(CASINO_MODEL, &args![casino, index]).u32();
    e.vcall(model, 0x14, &args![]).u32()
}

/// `0045a5e0(path)` on the loader at `011c3b3c`.
fn release_model(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    e.call(MODEL_LOADER_RELEASE, &args![loader, path]);
}

/// `004bc1f0(x, y, z)` on a node (its local translation).
fn set_translate(e: &mut Engine, node: u32, x: u32, y: u32, z: u32) {
    e.call(SET_TRANSLATE, &args![node, x, y, z]);
}

/// The model node moved to the origin: a point from (0.0, 0, 0) (`0043d410`) given to
/// `00a59c60`.
fn reset_model_translate(e: &mut Engine) {
    e.with_stack(0xc, |e, point| {
        let made = e
            .call(POINT_CONSTRUCT, &args![point, 0.0f32.to_bits(), 0u32, 0u32])
            .u32();
        let node = model(e);
        e.call(SET_TRANSLATE_FROM_POINT, &args![node, made]);
    });
}

/// `Tile::SetFloat(0xfa9, value, 1)` on the interface manager's cursor tile (+0x28).
fn set_cursor_fade(e: &mut Engine, value: u32) {
    let interface = in_place::manager(e);
    let cursor = e.mem.u32(interface.wrapping_add(0x28));
    e.call(TILE_SET_FLOAT, &args![cursor, 0xfa9u32, value, 1u32]);
}

// Translated from 007b8f30
/// `RouletteMenu::GetClass` (Xbox PDB; `thiscall`): 0x43a.
pub fn roulette_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    0x43a
}

// Translated from 007b8f40
/// `RouletteMenu::AttachTileByID` (Xbox PDB; `RET 8`: an id and a tile): ids 0 to 10 store
/// the tile in `pTiles`.
pub fn roulette_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0xb).contains(&id) {
        e.mem.set_u32(
            this.addr().wrapping_add(TILES).wrapping_add(4 * id as u32),
            tile,
        );
    }
}

// Translated from 007b8f70
/// `RouletteMenu::\`scalar deleting destructor'` (Xbox PDB; `RET 4`, the flags): the
/// destructor (`007b9020`), then the memory freed with flag 1. Returns `this`.
pub fn roulette_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x007b_9020, fn_007b9020(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Translated from 007b8fa0
/// Unnamed (`thiscall`: a bet tile record's constructor, the vector constructor's
/// argument): the number list (`0096a2d0`) and `006815c0` on +0x10 (a word's own address,
/// done in place). Returns `this`.
pub fn fn_007b8fa0(e: &mut Engine, this: Ptr) -> Ptr {
    in_place::empty_list(e, this.addr());
    this
}

// Translated from 007b9000
/// Unnamed in the engine map (`thiscall`, no stack words): a forwarder that runs the chained
/// container's destructor body (`0046ffb0`) on `this`.
pub fn fn_007b9000(e: &mut Engine, this: Ptr) {
    e.call(0x0046_ffb0, &args![this]);
}

// Translated from 007b9020
/// The `RouletteMenu` destructor (`thiscall`): the vtable `01075f7c`; `00969b20` on the
/// player; the casino's table, grid, cursor, bet and bet shadow models released
/// (`0045a5e0`); the camera dropped; the model node detached from the scene (vtable +0xe8
/// of `00450b80(1)`), `00b5d180`, `00572160` and dropped; the geometry pointers cleared and
/// the wheel texture dropped; the bet list emptied (`00470470` unless empty) and deleted
/// (`004702f0(1)`), then tested again and emptied (on the deleted list, as the code does);
/// the animations and bet geometry cleared; the statics `pMe`, `pCasinoData` and
/// `pCasino` cleared; the wheel texture pointer destroyed, the bet tile records destroyed
/// (`007b9000`) and the menu base destroyed (`00a1c520`).
pub fn fn_007b9020(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ROULETTE_MENU_VTABLE);
    let player = e.global::<u32>(PLAYER);
    e.call(PLAYER_METHOD, &args![player]);
    let path = casino_model_path(e, 9);
    release_model(e, path);
    release_model(e, CURSOR_MODEL_PATH);
    release_model(e, GRID_MODEL_PATH);
    let path = casino_model_path(e, 6);
    release_model(e, path);
    e.with_stack(0x104, |e, buffer| {
        if shadow_path(e, buffer.addr()) {
            release_model(e, buffer.addr());
        }
    });
    e.call(NI_POINTER_ASSIGN, &args![CAMERA_NODE, 0u32]);
    let scene = e.call(SCENE_NODE, &args![1u32]).u32();
    let node = model(e);
    e.vcall(scene, 0xe8, &args![node]);
    let scene = e.call(SCENE_NODE, &args![1u32]).u32();
    e.call(NODE_REMOVE, &args![scene]);
    let node = model(e);
    e.call(NODE_DETACH, &args![node]);
    e.call(NI_POINTER_ASSIGN, &args![MODEL_NODE, 0u32]);
    for field in [TABLE_GEOMETRY, GRID_GEOMETRY, CURSOR_GEOMETRY] {
        e.mem.set_u32(base.wrapping_add(field), 0);
    }
    e.call(NI_POINTER_ASSIGN, &args![CAMERA_NODE, 0u32]);
    for field in [CURRENT_BET_FACE, VALID_BET_FACE, INVALID_BET_FACE] {
        e.mem.set_u32(base.wrapping_add(field), 0);
    }
    e.call(
        NI_POINTER_ASSIGN,
        &args![base.wrapping_add(WHEEL_TEXTURE), 0u32],
    );
    let list = e.mem.u32(base.wrapping_add(BET_LIST));
    if list != 0 && !both_words_zero(e, list) {
        e.call(LIST_FREE_NODES, &args![list]);
    }
    let list = e.mem.u32(base.wrapping_add(BET_LIST));
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
    e.mem.set_u32(base.wrapping_add(TABLE_ANIM_MANAGER), 0);
    for index in 0..3u32 {
        e.mem
            .set_u32(base.wrapping_add(TABLE_ANIMATIONS + 4 * index), 0);
    }
    for index in 0..10u32 {
        e.mem
            .set_u32(base.wrapping_add(BET_GEOMETRY + 4 * index), 0);
        e.mem
            .set_u32(base.wrapping_add(BET_SHADOW_GEOMETRY + 4 * index), 0);
    }
    {
        let list = e.mem.u32(base.wrapping_add(BET_LIST));
        if !both_words_zero(e, list) {
            e.call(LIST_FREE_NODES, &args![list]);
        }
    }
    e.mem.set_u32(base.wrapping_add(BET_LIST), 0);
    e.set_global(CASINO_DATA, 0u32);
    e.set_global(CASINO, 0u32);
    e.set_global(ROULETTE_MENU, 0u32);
    e.call(NI_POINTER_DESTROY, &args![base.wrapping_add(WHEEL_TEXTURE)]);
    e.call(
        VECTOR_DESTRUCT,
        &args![
            base + BET_TILES,
            BET_TILE_SIZE,
            BET_TILE_COUNT,
            0x007b_9000u32
        ],
    );
    e.call(MENU_DESTRUCT, &args![this]);
}

/// `008256d0`: the words at +4 and +0 are both zero, read in that order, the second only when
/// the first is (an empty list).
fn both_words_zero(e: &Engine, list: u32) -> bool {
    e.mem.u32(list.wrapping_add(4)) == 0 && e.mem.u32(list) == 0
}

/// The open roulette menu (`pMe`).
fn roulette_menu(e: &Engine) -> u32 {
    e.global(ROULETTE_MENU)
}

/// `betTileInfoArray[index]`'s address.
fn bet_tile(this: u32, index: u32) -> u32 {
    this.wrapping_add(BET_TILES)
        .wrapping_add(index.wrapping_mul(BET_TILE_SIZE))
}

/// The x (+0x10) and y (+0x14) of bet tile record `index`.
fn bet_x(this: u32, index: u32) -> u32 {
    bet_tile(this, index).wrapping_add(0x10)
}

/// A menu sound by name: `BSAudio::QInstance`, `GetSoundHandleByName(&handle, name, 0x121)`,
/// `Play(0)` and the handle destroyed (an empty destructor).
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        // `00453a70`: the audio instance, the word at `011f6d98`.
        let audio = e.mem.u32(in_place::AUDIO_INSTANCE);
        let found = e
            .call(
                GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        e.call(SOUND_HANDLE_PLAY, &args![found, 0u32]);
    });
}

/// `SetTileTextAlpha(index, alpha)` on the open menu with the `float` at an address (loaded
/// with `FLD`).
fn tile_alpha(e: &mut Engine, index: u32, alpha_at: u32) {
    let alpha = x87_quiet_bits(e.global::<u32>(alpha_at));
    let menu = Ptr::new(roulette_menu(e));
    roulette_menu_set_tile_text_alpha(e, menu, index, alpha);
}

/// `Tile::Poke(trait, 1.0)` then `SetInt(trait, value)` on the open menu's tile at an offset
/// (each read of the menu as the code does it).
fn show_number(e: &mut Engine, offset: u32, trait_at: u32, value: u32) {
    let trait_id = e.global::<u32>(trait_at);
    let tile = e.mem.u32(roulette_menu(e).wrapping_add(offset));
    e.call(TILE_POKE, &args![tile, trait_id, 1.0f32.to_bits()]);
    let trait_id = e.global::<u32>(trait_at);
    let tile = e.mem.u32(roulette_menu(e).wrapping_add(offset));
    e.call(TILE_SET_INT, &args![tile, trait_id, value]);
}

/// Child `index` of the model node (`0043b4a0`).
fn model_child(e: &mut Engine, index: u32) -> u32 {
    let node = model(e);
    e.call(NODE_CHILD, &args![node, index]).u32()
}

/// A point from (0.0, 0, 0) (`0043d410`) given to `00a59c60` of a model child.
fn reset_child_translate(e: &mut Engine, index: u32) {
    e.with_stack(0xc, |e, point| {
        let made = e
            .call(POINT_CONSTRUCT, &args![point, 0.0f32.to_bits(), 0u32, 0u32])
            .u32();
        let child = model_child(e, index);
        e.call(SET_TRANSLATE_FROM_POINT, &args![child, made]);
    });
}

/// The shadow model's path: the bet model's path copied into `buffer` (0x104 bytes) and
/// the part from the first `'.'` (signed bytes compared with 0x2e, the length re-read with
/// `strlen` each step) replaced with `"_Shadow.NIF"` (`strcpy_s(.., 0xf, ..)`); false when
/// there is no `'.'`.
fn shadow_path(e: &mut Engine, buffer: u32) -> bool {
    let path = casino_model_path(e, 6);
    e.call(STRCPY_S, &args![buffer, 0x104u32, path]);
    let mut dot = 0u32;
    let mut index = 0u32;
    while index < e.call(STRLEN, &args![buffer]).u32() {
        if e.mem.u8(buffer.wrapping_add(index)) as i8 as i32 == 0x2e {
            dot = buffer.wrapping_add(index);
            break;
        }
        index += 1;
    }
    if dot == 0 {
        return false;
    }
    e.call(STRCPY_S, &args![dot, 0xfu32, SHADOW_SUFFIX]);
    true
}

// Translated from 007bc820
/// Unnamed (no arguments): 0x43a, the roulette menu's class.
pub fn fn_007bc820(_e: &mut Engine) -> u32 {
    0x43a
}

// Translated from 007bc830
/// Unnamed (`thiscall` on the roulette menu): whether all eleven `pTiles` are set.
pub fn fn_007bc830(e: &mut Engine, this: Ptr) -> bool {
    (0..0xbu32).all(|index| tile(e, this.addr(), index) != 0)
}

// Translated from 007bed00
/// `RouletteMenu::DoEnter` (engine map, vtable; `RET 8`, two unread words): the cursor
/// tile's `0xfa9` becomes 0.0.
pub fn roulette_menu_do_enter(e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {
    set_cursor_fade(e, 0.0f32.to_bits());
}

// Translated from 007bed30
/// `RouletteMenu::DoLeave` (engine map, vtable; `RET 8`, two unread words): the cursor
/// tile's `0xfa9` becomes the `float` at `0104ef80`.
pub fn roulette_menu_do_leave(e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {
    let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE_LEAVE));
    set_cursor_fade(e, fade);
}

// Translated from 007bf670
/// Unnamed (`thiscall` on the roulette menu): the spin animation (`00944460(0, 3)`) and the
/// result (`00944460(0, 0x26)`) are drawn; the luck value against 5 sets `bLucky` (above)
/// or `bUnlucky` (below), both cleared at 5.
pub fn fn_007bf670(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let spin = e.call(RANDOM, &args![0u32, 3u32]).i32();
    e.mem
        .set_u32(base.wrapping_add(SPIN_ANIM_INDEX), spin as u32);
    let result = e.call(RANDOM, &args![0u32, 0x26u32]).i32();
    e.mem
        .set_u32(base.wrapping_add(RESULT_VALUE), result as u32);
    let luck = e.mem.u32(base.wrapping_add(LUCK_VALUE)).wrapping_sub(5) as i32;
    if luck == 0 {
        e.mem.set_u8(base.wrapping_add(UNLUCKY), 0);
        e.mem.set_u8(base.wrapping_add(LUCKY), 0);
    } else if luck > 0 {
        e.mem.set_u8(base.wrapping_add(UNLUCKY), 0);
        e.mem.set_u8(base.wrapping_add(LUCKY), 1);
    } else {
        e.mem.set_u8(base.wrapping_add(UNLUCKY), 1);
        e.mem.set_u8(base.wrapping_add(LUCKY), 0);
    }
}

// Translated from 007bf7a0
/// `RouletteMenu::ResetBetChips` (Xbox PDB; `thiscall`): the ten chips and their shadows go
/// back to (0.0, 0.0, the resting height at `0102caf8`) and the model node to the origin.
pub fn roulette_menu_reset_bet_chips(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0i32;
    while index < 10 {
        for array in [BET_GEOMETRY, BET_SHADOW_GEOMETRY] {
            let height = x87_quiet_bits(e.global::<u32>(RESTING_HEIGHT));
            let node = e.mem.u32(base.wrapping_add(array + 4 * index as u32));
            set_translate(e, node, 0.0f32.to_bits(), 0.0f32.to_bits(), height);
        }
        index += 1;
    }
    reset_model_translate(e);
}

// Translated from 007bf530
/// Unnamed (`thiscall` on the roulette menu, `RET 4`, a model index): whether that model's
/// (+0x3f14) local height (+8 of `0043c490`'s translation) is below the `double` at
/// `01076340` (`TEST AH,5; JP`: ordered).
pub fn fn_007bf530(e: &mut Engine, this: Ptr, index: u32) -> bool {
    let node = e.mem.u32(
        this.addr()
            .wrapping_add(TABLE_GEOMETRY)
            .wrapping_add(index.wrapping_mul(4)),
    );
    let translate = e.call(LOCAL_TRANSLATE, &args![node]).u32();
    let height = x87_load32(e.mem.u32(translate.wrapping_add(8)));
    let limit: f64 = e.global(0x0107_6340);
    height < limit
}

// Translated from 007bf480
/// Unnamed (`thiscall` on the roulette menu, `RET 4`, a model index): the geometry at
/// +0x3f14 and +0x3f3c of that index go back to (0.0, 0.0, the resting height at
/// `0102caf8`), then both get the translation of a point made from (0.0, 0, 0).
pub fn fn_007bf480(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    for offset in [TABLE_GEOMETRY, 0x3f3c] {
        let height = x87_quiet_bits(e.global::<u32>(RESTING_HEIGHT));
        let node = e.mem.u32(
            base.wrapping_add(offset)
                .wrapping_add(index.wrapping_mul(4)),
        );
        set_translate(e, node, 0.0f32.to_bits(), 0.0f32.to_bits(), height);
    }
    for offset in [TABLE_GEOMETRY, 0x3f3c] {
        e.with_stack(0xc, |e, point| {
            let made = e
                .call(POINT_CONSTRUCT, &args![point, 0.0f32.to_bits(), 0u32, 0u32])
                .u32();
            let node = e.mem.u32(
                base.wrapping_add(offset)
                    .wrapping_add(index.wrapping_mul(4)),
            );
            e.call(SET_TRANSLATE_FROM_POINT, &args![node, made]);
        });
    }
}

// Translated from 007b9480
/// `RouletteMenu::Close` (Xbox PDB; no arguments): with an open roulette menu, the cursor
/// tile's `0xfa9` gets the `float` at `01023cd8` and the menu's state becomes 5.
pub fn roulette_menu_close(e: &mut Engine) {
    let menu = roulette_menu(e);
    if menu == 0 {
        return;
    }
    let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE));
    set_cursor_fade(e, fade);
    e.mem.set_u32(menu.wrapping_add(STATE), 5);
}

// Translated from 007bf390
/// `RouletteMenu::GetBetIndex` (Xbox PDB; `thiscall`): the first of the 0x90 inside bets
/// whose position is within the valid radius of the cursor (the cursor's +0x8c point minus
/// the record's, `00457990`; on when the radius is not below the distance), else the first
/// outside bet (0x90 to 0x9e) within its special radius; 0x9f when none.
pub fn roulette_menu_get_bet_index(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let distance = |e: &mut Engine, index: u32| {
        e.with_stack(0xc, |e, difference| {
            let cursor = e.mem.u32(base.wrapping_add(CURSOR_GEOMETRY));
            let point = e.call(WORLD_TRANSLATE, &args![cursor]).u32();
            e.call(
                POINT_SUBTRACT,
                &args![point, difference, bet_x(base, index)],
            );
            let length = e.call(POINT_LENGTH, &args![difference]).f64();
            x87_load32(x87_store32(length))
        })
    };
    let mut index = 0u32;
    while index < 0x90 {
        let length = distance(e, index);
        // `FLD radius; FCOMPP; TEST AH,1; JNZ`: goes on while below (or unordered).
        let radius = x87_load32(e.mem.u32(base.wrapping_add(VALID_RADIUS)));
        if !(radius < length || radius.is_nan() || length.is_nan()) {
            break;
        }
        index += 1;
    }
    if index == 0x90 {
        while index < BET_TILE_COUNT {
            let length = distance(e, index);
            // `+0x3d58 + index * 4`: `fSpecialRadius[index - 0x90]`.
            let radius = x87_load32(
                e.mem
                    .u32(base.wrapping_add(SPECIAL_RADIUS + 4 * (index - 0x90))),
            );
            if !(radius < length || radius.is_nan() || length.is_nan()) {
                break;
            }
            index += 1;
        }
    }
    index
}

// Translated from 007bf570
/// `RouletteMenu::ShiftWheelTexture` (Xbox PDB; `RET 4`, a number): the number's place on
/// the strip counted from its end (38 minus the first index holding it, or 0 when none),
/// plus 5, 3 or 10 for spin animations 0, 1 and 2, times the `double` at `01076360` and
/// the one at `01023128` (each product kept as a `double`, then a `float`) is the angle
/// of a rotation (`004a0c90` on a copy of the identity at `011a9448`) set on the wheel node
/// (`01076348`) when the table has it.
pub fn roulette_menu_shift_wheel_texture(e: &mut Engine, this: Ptr, number: u32) {
    let base = this.addr();
    let step = x87_load64(e.global::<u64>(WHEEL_STEP));
    let mut index = 0u32;
    while (index as i32) < 0x26 {
        if e.mem.u32(base.wrapping_add(NUMBER_STRIP + 4 * index)) == number {
            break;
        }
        index += 1;
    }
    let mut count = 0x26i32.wrapping_sub(index as i32);
    match e.mem.u32(base.wrapping_add(SPIN_ANIM_INDEX)) as i32 {
        0 => count = count.wrapping_add(5),
        1 => count = count.wrapping_add(3),
        2 => count = count.wrapping_add(10),
        _ => {}
    }
    let product = x87_mul(f64::from(count), step);
    let scale: f64 = e.global(WHEEL_SCALE);
    let angle = x87_mul(x87_load64(product.to_bits()), scale);
    let angle = x87_store32(x87_load64(angle.to_bits()));
    e.with_stack(0x24, |e, matrix| {
        for word in 0..9u32 {
            let value = e.global::<u32>(IDENTITY_MATRIX + 4 * word);
            e.mem.set_u32(matrix.addr() + 4 * word, value);
        }
        e.call(ROTATION, &args![matrix, x87_quiet_bits(angle)]);
        let table = e.mem.u32(base.wrapping_add(TABLE_GEOMETRY));
        let wheel = e
            .call(GET_OBJECT_BY_NAME, &args![table, WHEEL_NODE_NAME])
            .u32();
        if wheel != 0 {
            e.call(SET_ROTATION, &args![wheel, matrix]);
        }
    });
}

// Translated from 007bf710
/// `RouletteMenu::SetTileTextAlpha` (Xbox PDB; `RET 8`: a tile index and a `float`): every
/// child of the open menu's tile (the list at +4: the first node `00559450`, each node's
/// tile `006317a0`, the next `007b52d0`, while the list's first slot `0073ac90` holds one)
/// gets `0xfa9` set to the value.
pub fn roulette_menu_set_tile_text_alpha(e: &mut Engine, _this: Ptr, index: u32, alpha: u32) {
    let menu = roulette_menu(e);
    let parent = tile(e, menu, index);
    let mut node = e.mem.u32(parent.wrapping_add(4));
    let list = tile(e, menu, index).wrapping_add(4);
    while node != 0 && list != 0 {
        let head = e.mem.u32(list).wrapping_add(8);
        if e.mem.u32(head) == 0 {
            break;
        }
        let child = e.mem.u32(node.wrapping_add(8));
        e.call(
            TILE_SET_FLOAT,
            &args![child, TILE_ALPHA_SLOT, x87_quiet_bits(alpha), 1u32],
        );
        node = if node != 0 { e.mem.u32(node) } else { 0 };
    }
}

// Translated from 007bf840
/// `RouletteMenu::SetBetChip` (Xbox PDB; `thiscall`): the chip stack height for the
/// current bet (1 below 5, then 10, 25, 40, 70, 100, 250, 500 and 1000 step it up to 10)
/// times the `double` at `01070e78` raises the next model (`iNextModelIndex` into the
/// geometry from +0x3f14) at its own x and y; its shadow (+0x3f3c) goes to that x and y at
/// 0.0; the model node to the origin.
pub fn roulette_menu_set_bet_chip(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let bet = e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32;
    let height = if bet < 5 {
        1
    } else if bet < 10 {
        2
    } else if bet < 0x19 {
        3
    } else if bet < 0x28 {
        4
    } else if bet < 0x46 {
        5
    } else if bet < 0x64 {
        6
    } else if bet < 0xfa {
        7
    } else if bet < 0x1f4 {
        8
    } else if bet < 0x3e8 {
        9
    } else {
        10
    };
    let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
    let node = e.mem.u32(
        base.wrapping_add(TABLE_GEOMETRY)
            .wrapping_add(next.wrapping_mul(4)),
    );
    let translate = e.call(LOCAL_TRANSLATE, &args![node]).u32();
    let x = e.mem.u32(translate);
    let y = e.mem.u32(translate.wrapping_add(4));
    let step: f64 = e.global(CHIP_STEP);
    let z = x87_store32(x87_mul(f64::from(height), step));
    let node = e.mem.u32(
        base.wrapping_add(TABLE_GEOMETRY)
            .wrapping_add(next.wrapping_mul(4)),
    );
    set_translate(e, node, x87_quiet_bits(x), x87_quiet_bits(y), z);
    let shadow = e
        .mem
        .u32(base.wrapping_add(0x3f3c).wrapping_add(next.wrapping_mul(4)));
    set_translate(
        e,
        shadow,
        x87_quiet_bits(x),
        x87_quiet_bits(y),
        0.0f32.to_bits(),
    );
    reset_model_translate(e);
}

// Translated from 007bed70
/// `RouletteMenu::SetBet` (Xbox PDB; `RET 4`, a bet tile index): refused (false) with ten
/// bets, an index outside 0 to 0x9e, no current bet or a bet already on that index.
/// Otherwise (a point and the record's position copied into unused locals) a 0xc-byte bet
/// (zeroed with `memset`) holds the current bet, the index and the next model index and is
/// added to the bet list (`00726c60` when the list is missing or empty, else appended);
/// the chip is set, the counts and total advance, the bet sound plays; the next model
/// index wraps from 0xd to 3 and moves on past chips still on the table (`007bf530`) while
/// fewer than ten bets are set. Under ten bets and the maximum total the next chip and
/// its shadow go to the cursor (model child 2) and the chip is set. A bet past the chips
/// is cut to them (the bet tile poked and shown, tile 6 hidden). Returns true.
pub fn roulette_menu_set_bet(e: &mut Engine, this: Ptr, index: u32) -> bool {
    let base = this.addr();
    let index_signed = index as i32;
    if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) >= 10
        || !(0..0x9f).contains(&index_signed)
        || e.mem.u32(base.wrapping_add(CURRENT_BET)) == 0
    {
        return false;
    }
    let mut node = e.mem.u32(base.wrapping_add(BET_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        let bet = e.mem.u32(node);
        if e.mem.u32(bet.wrapping_add(4)) == index {
            return false;
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    e.with_stack(0x1c, |e, frame| {
        e.call(POINT_CONSTRUCT, &args![frame, 0.0f32.to_bits(), 0u32, 0u32]);
        let position = bet_x(base, index);
        for word in 0..3u32 {
            let value = e.mem.u32(position + 4 * word);
            e.mem.set_u32(frame.addr() + 0xc + 4 * word, value);
        }
        let bet_slot = frame.addr() + 0x18;
        let block = e.call(0x0040_1000, &args![0xcu32]).u32();
        let bet = if block != 0 {
            for offset in 0..0xcu32 {
                e.mem.set_u8(block.wrapping_add(offset), 0);
            }
            block
        } else {
            0
        };
        e.mem.set_u32(bet_slot, bet);
        let current = e.mem.u32(base.wrapping_add(CURRENT_BET));
        e.mem.set_u32(bet, current);
        e.mem.set_u32(bet.wrapping_add(4), index);
        let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
        e.mem.set_u32(bet.wrapping_add(8), next);
        let list = e.mem.u32(base.wrapping_add(BET_LIST));
        if list == 0 || both_words_zero(e, list) {
            let value = e.mem.u32(bet_slot);
            if value != 0 {
                e.mem.set_u32(list, value);
            }
        } else {
            e.call(0x005a_e3d0, &args![list, bet_slot]);
        }
    });
    typed_call!(
        super::FAMILY,
        0x007b_f840,
        roulette_menu_set_bet_chip(e, this)
    );
    let count = e.mem.u32(base.wrapping_add(NUM_BETS_SET)).wrapping_add(1);
    e.mem.set_u32(base.wrapping_add(NUM_BETS_SET), count);
    let next = e
        .mem
        .u32(base.wrapping_add(NEXT_MODEL_INDEX))
        .wrapping_add(1);
    e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), next);
    let total = e
        .mem
        .u32(base.wrapping_add(TOTAL_BET))
        .wrapping_add(e.mem.u32(base.wrapping_add(CURRENT_BET)));
    e.mem.set_u32(base.wrapping_add(TOTAL_BET), total);
    play_sound(e, SOUND_BET);
    if e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX)) >= 0xd {
        e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), 3);
    }
    loop {
        let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
        if typed_call!(super::FAMILY, 0x007b_f530, fn_007bf530(e, this, next))
            || e.mem.u32(base.wrapping_add(NUM_BETS_SET)) >= 10
        {
            break;
        }
        let next = e
            .mem
            .u32(base.wrapping_add(NEXT_MODEL_INDEX))
            .wrapping_add(1);
        e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), next);
        if e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX)) >= 0xd {
            e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), 3);
        }
    }
    if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) < 10
        && e.mem.u32(base.wrapping_add(TOTAL_BET)) < e.mem.u32(base.wrapping_add(MAX_BET))
    {
        let cursor = model_child(e, 2);
        let translate = e.call(LOCAL_TRANSLATE, &args![cursor]).u32();
        let x = e.mem.u32(translate);
        let y = e.mem.u32(translate.wrapping_add(4));
        for offset in [0u32, 10] {
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            let node = model_child(e, next.wrapping_add(offset));
            set_translate(
                e,
                node,
                x87_quiet_bits(x),
                x87_quiet_bits(y),
                0.0f32.to_bits(),
            );
        }
        typed_call!(
            super::FAMILY,
            0x007b_f840,
            roulette_menu_set_bet_chip(e, this)
        );
    }
    if e.mem
        .u32(base.wrapping_add(TOTAL_BET))
        .wrapping_add(e.mem.u32(base.wrapping_add(CURRENT_BET)))
        > e.mem.u32(base.wrapping_add(CHIP_COUNT))
    {
        let bet = e
            .mem
            .u32(base.wrapping_add(CHIP_COUNT))
            .wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)));
        e.mem.set_u32(base.wrapping_add(CURRENT_BET), bet);
        show_number(e, TILES, BET_TRAIT, bet);
        tile_alpha(e, 6, HIDDEN_ALPHA);
    }
    true
}

// Translated from 007bf150
/// `RouletteMenu::RemoveBet` (Xbox PDB; `RET 4`, a bet tile index): false outside 0 to 0x9e
/// or without a bet on that index. Otherwise the bet's amount leaves the total, its chip
/// goes back (`007bf480`); with ten bets set its model becomes the next one, the chip is
/// set and the chip and its shadow go to the cursor position (`fxTranslate`,
/// `fyTranslate`; the chip at its own height, the shadow at 0.0) and the origin
/// translation; the count drops and the first list item is removed (`0063f7b0` on the
/// node) and freed. Returns true.
pub fn roulette_menu_remove_bet(e: &mut Engine, this: Ptr, index: u32) -> bool {
    let base = this.addr();
    let index_signed = index as i32;
    if !(0..0x9f).contains(&index_signed) {
        return false;
    }
    let mut node = e.mem.u32(base.wrapping_add(BET_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        let bet = e.mem.u32(node);
        if e.mem.u32(bet.wrapping_add(4)) == index {
            let bet = e.mem.u32(node);
            let total = e
                .mem
                .u32(base.wrapping_add(TOTAL_BET))
                .wrapping_sub(e.mem.u32(bet));
            e.mem.set_u32(base.wrapping_add(TOTAL_BET), total);
            let bet = e.mem.u32(node);
            let model_index = e.mem.u32(bet.wrapping_add(8));
            typed_call!(
                super::FAMILY,
                0x007b_f480,
                fn_007bf480(e, this, model_index)
            );
            if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) == 10 {
                let bet = e.mem.u32(node);
                let model_index = e.mem.u32(bet.wrapping_add(8));
                e.mem
                    .set_u32(base.wrapping_add(NEXT_MODEL_INDEX), model_index);
                typed_call!(
                    super::FAMILY,
                    0x007b_f840,
                    roulette_menu_set_bet_chip(e, this)
                );
                let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
                let chip = model_child(e, next);
                let translate = e.call(LOCAL_TRANSLATE, &args![chip]).u32();
                let height = x87_quiet_bits(e.mem.u32(translate.wrapping_add(8)));
                let fx = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_X)));
                let fy = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Y)));
                let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
                let chip = model_child(e, next);
                set_translate(e, chip, fx, fy, height);
                let fx = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_X)));
                let fy = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Y)));
                let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
                let shadow = model_child(e, next.wrapping_add(10));
                set_translate(e, shadow, fx, fy, 0.0f32.to_bits());
                let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
                reset_child_translate(e, next);
                let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
                reset_child_translate(e, next.wrapping_add(10));
            }
            let count = e.mem.u32(base.wrapping_add(NUM_BETS_SET)).wrapping_sub(1);
            e.mem.set_u32(base.wrapping_add(NUM_BETS_SET), count);
            let item = e.mem.u32(node);
            e.call(0x0063_f7b0, &args![node]);
            e.call(FREE, &args![item]);
            return true;
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    false
}

// Translated from 007bbcf0
/// Unnamed (no arguments): the roulette menu's render function (the interface calls it for
/// the menu). `007148c0(0, 4)` on `0043c4b0()`; with the accumulator `008d80e0` of
/// `0045c670()`: `00c4f270(1)`, the camera (`sp3DCamera`) given to `00709d50` with the
/// `float` at `01030ff4`, an `NiPointer` local from the interface manager's `007fd640`
/// set on the accumulator (`004a0fd0`); the scene (the camera, or `006629f0` of the object
/// without one) accumulated (`AccumulateScene(scene, 00450b80(1), accumulator)`) and drawn
/// (`00b6c0d0(scene, the pointer, 0)`); then `004a0fd0(0)`, the local cleared, `00c4f2d0` and
/// the local destroyed.
///
/// Port-added: the whole draw (its clear, its scene) is one native section of a 3D menu when the
/// run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`).
pub fn fn_007bbcf0(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, fn_007bbcf0_in);
}

/// [`fn_007bbcf0`]'s draw.
fn fn_007bbcf0_in(e: &mut Engine) {
    let object = e.mem.u32(in_place::DEFAULT_TEXTURE_SETTING);
    e.call(RENDER_007148C0, &args![object, 0u32, 4u32]);
    let source = e.call(RENDER_0045C670, &args![]).u32();
    let accumulator = e.call(RENDER_008D80E0, &args![source]).u32();
    e.call(RENDER_00C4F270, &args![accumulator, 1u32]);
    let camera = e.mem.u32(CAMERA_NODE);
    let value = x87_quiet_bits(e.global::<u32>(CAMERA_VALUE));
    typed_call!(
        super::FAMILY,
        0x0070_9d50,
        super::interface_cpp_p3::fn_00709d50(e, camera, f32::from_bits(value))
    );
    let interface = in_place::manager(e);
    let target = e.call(RENDER_007FD640, &args![interface]).u32();
    e.with_stack(4, |e, local| {
        in_place::pointer_init(e, local.addr(), target);
        let pointer = e.mem.u32(local.addr());
        e.call(RENDER_004A0FD0, &args![accumulator, pointer]);
        let scene = if camera != 0 {
            camera
        } else {
            e.call(RENDER_006629F0, &args![source]).u32()
        };
        let node = e.call(SCENE_NODE, &args![1u32]).u32();
        e.call(ACCUMULATE_SCENE, &args![scene, node, accumulator]);
        let pointer = e.mem.u32(local.addr());
        e.call(RENDER_00B6C0D0, &args![scene, pointer, 0u32]);
        e.call(RENDER_004A0FD0, &args![accumulator, 0u32]);
        e.call(NI_POINTER_ASSIGN, &args![local, 0u32]);
        e.call(RENDER_00C4F2D0, &args![accumulator]);
        e.call(NI_POINTER_DESTROY, &args![local]);
    });
}

// Translated from 007bf9e0
/// Unnamed (`thiscall` on the roulette menu): the chip count text. `"%s %s %i"`-like
/// (`01070e80`) of the casino's name (+0x18), the game setting `011d3e08` and the casino
/// data's +4; under 0x17 characters it is rewritten from `01012058` (name and setting),
/// padded with spaces from one before the old length (each step writes a space and a 0,
/// the step counter on the stack just below the buffer as the code has it), and the
/// count appended (`01029ca8`). The text goes to tile +0x34 (`pTiles[2]`) with the trait
/// at `011da870`.
pub fn fn_007bf9e0(e: &mut Engine, this: Ptr) {
    // The frame from `EBP - 0x118`: `this` (+0), the step counter (+4), the buffer (+8).
    e.with_stack(0x110, |e, frame| {
        let counter = frame.addr().wrapping_add(4);
        let buffer = frame.addr().wrapping_add(8);
        e.mem.set_u32(frame.addr(), this.addr());
        let data = e.global::<u32>(CASINO_DATA);
        let count = e.mem.u32(data.wrapping_add(4));
        let setting = in_place::setting_text(e, CHIP_SETTING);
        let casino = e.global::<u32>(CASINO);
        let name = in_place::string_text(e, casino.wrapping_add(0x18));
        e.call(
            SPRINTF_S,
            &[buffer, 0x104, CHIPS_FORMAT, name, setting, count],
        );
        let length = e.call(STRLEN, &args![buffer]).i32();
        if length < 0x17 {
            let setting = in_place::setting_text(e, CHIP_SETTING);
            let casino = e.global::<u32>(CASINO);
            let name = in_place::string_text(e, casino.wrapping_add(0x18));
            e.call(SPRINTF_S, &[buffer, 0x104, NAME_FORMAT, name, setting]);
            e.mem.set_u32(counter, 0);
            while (e.mem.u32(counter) as i32) < 0x17i32.wrapping_sub(length) {
                let step = e.mem.u32(counter);
                let at = buffer
                    .wrapping_add(length as u32)
                    .wrapping_add(step)
                    .wrapping_sub(1);
                e.mem.set_u8(at, 0x20);
                let step = e.mem.u32(counter);
                let at = buffer.wrapping_add(length as u32).wrapping_add(step);
                e.mem.set_u8(at, 0);
                let step = e.mem.u32(counter).wrapping_add(1);
                e.mem.set_u32(counter, step);
            }
            let data = e.global::<u32>(CASINO_DATA);
            let count = e.mem.u32(data.wrapping_add(4));
            e.call(SPRINTF_S, &[buffer, 0x104, PADDED_FORMAT, buffer, count]);
        }
        let trait_id = e.global::<u32>(MENU_TRAIT);
        let menu_tile = e.mem.u32(this.addr().wrapping_add(0x34));
        e.call(TILE_SET_STRING, &args![menu_tile, trait_id, buffer, 1u32]);
    });
}

// Translated from 007bc870
/// `RouletteMenu::DoClick` (engine map, vtable; `RET 8`: a tile id and an unread tile).
/// Only while betting (state 4). Id 3 places a bet where the cursor is (`GetBetIndex`,
/// under the maximum, `SetBet`): the total shows, the bet is cut to what the maximum
/// allows (hiding the place, raise and lower tiles), the clear and spin tiles show, and at
/// ten bets the bet becomes 0. Id 4 removes the bet under the cursor (`RemoveBet`) with a
/// sound, showing the total; with no bets left the spin and clear tiles hide, at nine all
/// show again. Id 5 spins when there are bets (`007bf670`, the tiles hidden, state 1, misc
/// stat 0x28). Id 6 raises and id 7 lowers the bet by its step (1, 5, 10, 25, 100; lowering
/// rounds down to a step first), kept within the chips, the maximum and the minimum, the
/// chip stack updated, a sound when it changed and the bet shown. Id 8 closes.
pub fn roulette_menu_do_click(e: &mut Engine, this: Ptr, id: u32, _unused_2: u32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(STATE)) != 4 {
        return;
    }
    match id.wrapping_sub(3) {
        0 => {
            let index = typed_call!(
                super::FAMILY,
                0x007b_f390,
                roulette_menu_get_bet_index(e, this)
            );
            if (index as i32) >= 0x9f
                || e.mem.u32(base.wrapping_add(TOTAL_BET)) >= e.mem.u32(base.wrapping_add(MAX_BET))
                || !typed_call!(
                    super::FAMILY,
                    0x007b_ed70,
                    roulette_menu_set_bet(e, this, index)
                )
            {
                return;
            }
            let total = e.mem.u32(base.wrapping_add(TOTAL_BET));
            show_number(e, TILES + 0x28, BET_TRAIT, total);
            if e.mem
                .u32(base.wrapping_add(TOTAL_BET))
                .wrapping_add(e.mem.u32(base.wrapping_add(CURRENT_BET)))
                >= e.mem.u32(base.wrapping_add(MAX_BET))
            {
                let bet = e
                    .mem
                    .u32(base.wrapping_add(MAX_BET))
                    .wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)));
                e.mem.set_u32(base.wrapping_add(CURRENT_BET), bet);
                show_number(e, TILES, BET_TRAIT, bet);
                for index in [3u32, 6, 7] {
                    tile_alpha(e, index, HIDDEN_ALPHA);
                }
            }
            for index in [4u32, 5] {
                tile_alpha(e, index, CURSOR_FADE);
            }
            if e.mem.u32(base.wrapping_add(CURRENT_BET)) == 0 {
                for index in [3u32, 7] {
                    tile_alpha(e, index, HIDDEN_ALPHA);
                }
            }
            if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) == 10 {
                e.mem.set_u32(base.wrapping_add(CURRENT_BET), 0);
                show_number(e, TILES, BET_TRAIT, 0);
                for index in [3u32, 6, 7] {
                    tile_alpha(e, index, HIDDEN_ALPHA);
                }
            }
        }
        1 => {
            let index = typed_call!(
                super::FAMILY,
                0x007b_f390,
                roulette_menu_get_bet_index(e, this)
            );
            if (index as i32) >= 0x9f
                || !typed_call!(
                    super::FAMILY,
                    0x007b_f150,
                    roulette_menu_remove_bet(e, this, index)
                )
            {
                return;
            }
            play_sound(e, SOUND_REMOVE);
            let total = e.mem.u32(base.wrapping_add(TOTAL_BET));
            show_number(e, TILES + 0x28, BET_TRAIT, total);
            for index in [6u32, 3] {
                tile_alpha(e, index, CURSOR_FADE);
            }
            let list = e.mem.u32(base.wrapping_add(BET_LIST));
            if in_place::list_count(e, list) == 0 {
                for index in [5u32, 4] {
                    tile_alpha(e, index, HIDDEN_ALPHA);
                }
            }
            if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) == 9 {
                for index in [5u32, 4, 3, 6, 7, 8] {
                    tile_alpha(e, index, CURSOR_FADE);
                }
            }
        }
        2 => {
            let list = e.mem.u32(base.wrapping_add(BET_LIST));
            if list == 0 || both_words_zero(e, list) {
                return;
            }
            typed_call!(super::FAMILY, 0x007b_f670, fn_007bf670(e, this));
            for index in [5u32, 4, 3, 6, 7, 8] {
                tile_alpha(e, index, HIDDEN_ALPHA);
            }
            e.mem.set_u32(base.wrapping_add(STATE), 1);
            e.call(MISC_STAT_INCREMENT, &args![0x28u32]);
        }
        3 => {
            let previous = e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32;
            let bet = e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32;
            let step = if bet < 10 {
                1
            } else if bet < 0x28 {
                5
            } else if bet < 0x64 {
                10
            } else if bet < 0x1f4 {
                0x19
            } else {
                0x64
            };
            e.mem.set_u32(
                base.wrapping_add(CURRENT_BET),
                bet.wrapping_add(step) as u32,
            );
            tile_alpha(e, 7, CURSOR_FADE);
            finish_bet_change(e, this, previous, true);
        }
        4 => {
            let previous = e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32;
            let bet = e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32;
            let lowered = if bet <= 10 {
                bet.wrapping_sub(1)
            } else {
                let step = if bet <= 0x28 {
                    5
                } else if bet <= 0x64 {
                    10
                } else if bet <= 0x1f4 {
                    0x19
                } else {
                    0x64
                };
                if bet % step != 0 {
                    bet / step * step
                } else {
                    bet - step
                }
            };
            e.mem
                .set_u32(base.wrapping_add(CURRENT_BET), lowered as u32);
            tile_alpha(e, 6, CURSOR_FADE);
            finish_bet_change(e, this, previous, false);
        }
        5 => typed_call!(super::FAMILY, 0x007b_9480, roulette_menu_close(e)),
        _ => {}
    }
}

/// The end of `DoClick`'s raise (`raise`) and lower: the raise keeps the bet within the
/// chips and the maximum (hiding the raise tile), the lower raises it to the minimum when
/// that fits under the maximum and keeps it at least 0 (hiding the lower tile); the chip
/// stack is updated unless ten bets are set; a changed bet plays its sound; the bet shows.
fn finish_bet_change(e: &mut Engine, this: Ptr, previous: i32, raise: bool) {
    let base = this.addr();
    if raise {
        if e.mem
            .u32(base.wrapping_add(CURRENT_BET))
            .wrapping_add(e.mem.u32(base.wrapping_add(TOTAL_BET)))
            >= e.mem.u32(base.wrapping_add(CHIP_COUNT))
        {
            let bet = e
                .mem
                .u32(base.wrapping_add(CHIP_COUNT))
                .wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)));
            e.mem.set_u32(base.wrapping_add(CURRENT_BET), bet);
            tile_alpha(e, 6, HIDDEN_ALPHA);
        }
        if e.mem
            .u32(base.wrapping_add(TOTAL_BET))
            .wrapping_add(e.mem.u32(base.wrapping_add(CURRENT_BET)))
            >= e.mem.u32(base.wrapping_add(MAX_BET))
        {
            let bet = e
                .mem
                .u32(base.wrapping_add(MAX_BET))
                .wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)));
            e.mem.set_u32(base.wrapping_add(CURRENT_BET), bet);
            tile_alpha(e, 6, HIDDEN_ALPHA);
        }
    } else {
        if e.mem.u32(base.wrapping_add(CURRENT_BET)) <= e.mem.u32(base.wrapping_add(MIN_BET))
            && e.mem
                .u32(base.wrapping_add(MIN_BET))
                .wrapping_add(e.mem.u32(base.wrapping_add(TOTAL_BET)))
                < e.mem.u32(base.wrapping_add(MAX_BET))
        {
            let minimum = e.mem.u32(base.wrapping_add(MIN_BET));
            e.mem.set_u32(base.wrapping_add(CURRENT_BET), minimum);
            tile_alpha(e, 7, HIDDEN_ALPHA);
        }
        if (e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32) <= 0 {
            e.mem.set_u32(base.wrapping_add(CURRENT_BET), 0);
            tile_alpha(e, 7, HIDDEN_ALPHA);
        }
    }
    if e.mem.u32(base.wrapping_add(NUM_BETS_SET)) != 10 {
        typed_call!(
            super::FAMILY,
            0x007b_f840,
            roulette_menu_set_bet_chip(e, this)
        );
    }
    if previous != e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32 {
        play_sound(e, SOUND_CHANGE);
    }
    let bet = e.mem.u32(base.wrapping_add(CURRENT_BET));
    show_number(e, TILES, BET_TRAIT, bet);
}

/// The two game setting strings every description uses, looked up in the code's order
/// (`011d3f4c` first, then `011d4dbc`): (`011d4dbc`, `011d3f4c`).
fn description_settings(e: &mut Engine) -> (u32, u32) {
    let last = in_place::setting_text(e, DESCRIPTION_SETTING_A);
    let first = in_place::setting_text(e, DESCRIPTION_SETTING_B);
    (first, last)
}

/// The message box `Create` and the idle show with a game setting's text as the format:
/// `sprintf_s(buffer, 0x104, setting)`, then `007052f0(buffer, 0, 01049638, 0, float at
/// 010162c0, 0)` and the refusal sound.
fn refuse(e: &mut Engine, setting: u32) {
    e.with_stack(0x104, |e, buffer| {
        let format = in_place::setting_text(e, setting);
        e.call(SPRINTF_S, &args![buffer, 0x104u32, format]);
        show_message(e, buffer.addr(), MESSAGE_ICON, 0);
    });
    play_sound(e, SOUND_REFUSE);
}

/// `007052f0(text, 0, icon, sound, float at 010162c0, 0)`.
fn show_message(e: &mut Engine, text: u32, icon: u32, sound: u32) {
    let value = x87_quiet_bits(e.global::<u32>(MESSAGE_VALUE));
    e.call(
        SHOW_MESSAGE_FN,
        &args![text, 0u32, icon, sound, value, 0u32],
    );
}

// Translated from 007bd2a0
/// `RouletteMenu::DoIdle` (engine map, vtable; `thiscall`). The function-local static at
/// `011da908` is made once (`0041a250`, destroyed at exit). With the menu on top the spin
/// time (`011da904`) advances by the milliseconds since the last idle (at most 1000; cleared
/// when the state changed or on the first idle) over 1000; the cursor tile's `0xfa9` is 0.0
/// on top, else the `float` at `01023cd8`. The cursor input is the sticks (`00a23390` axes 7
/// and 8 past the dead zone, negated, over the `double` at `01029790`) with `004b71d0`, else
/// the mouse (`00a239e0` 1 negated and 2, `mouse_axis`). By state: 5 (closing) fades out
/// once the fade allows it, settles the chips with the player's inventory (removing the
/// losses with a message, giving the winnings through a container, with a message unless
/// over the casino's limit) and runs the casino's end script when due; 1 (spinning) starts
/// the spin animation and the wheel at 0.0, moves the table with the time, clears the
/// table at half the animation and goes to payout (3) at its end; 3 (payout) pays every
/// bet whose numbers hold the result (or the outside bets' ranges, columns, colours and
/// parities; `iCheatToggle` forces or blocks it), updates the chips, the casino data and
/// the message, resets the bets and checks the casino's payout levels (setting
/// `bRunScriptOnExit` and closing); 4 (betting) moves the cursor within its limits, the
/// next chip and its shadow with it, and shows the bet under it (or the outside message)
/// with the valid or invalid face; then the bet is kept within the chips and, below the
/// minimum bet, a message is shown and the menu closed.
pub fn roulette_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let guard = e.mem.u32(IDLE_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(IDLE_GUARD, guard | 1);
        // `0041a250`: a 12-byte object's default constructor (id -1, byte 0, word 0).
        e.mem.set_u32(IDLE_STATIC, 0xffff_ffff);
        e.mem.set_u8(IDLE_STATIC.wrapping_add(4), 0);
        e.mem.set_u32(IDLE_STATIC.wrapping_add(8), 0);
        e.call(ATEXIT, &args![IDLE_STATIC_DESTRUCT]);
    }
    let class = e.vcall(base, 0x34, &args![]).u32();
    let on_top = e.call(INTERFACE_IS_TOP_MENU_ID, &args![class]).bool();
    if e.mem.u32(base.wrapping_add(PREV_IDLE_TICK)) == 0 {
        e.set_global(SPIN_TIME, 0.0f32.to_bits());
    } else if on_top {
        let now = e.mem.u32(TIMER.wrapping_add(0x14));
        let mut elapsed = now.wrapping_sub(e.mem.u32(base.wrapping_add(PREV_IDLE_TICK))) as i32;
        if elapsed > 1000 {
            elapsed = 0;
        }
        if e.global::<u32>(LAST_STATE) as i32 != e.mem.u32(base.wrapping_add(STATE)) as i32 {
            e.set_global(SPIN_TIME, 0.0f32.to_bits());
        } else {
            let thousand: f64 = e.global(THOUSAND_DOUBLE);
            let time = x87_add(
                x87_div(f64::from(elapsed), thousand),
                x87_m32(e.global::<u32>(SPIN_TIME)),
            );
            e.set_global(SPIN_TIME, x87_store32(time));
        }
    }
    if !on_top {
        let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE));
        set_cursor_fade(e, fade);
    } else {
        set_cursor_fade(e, 0.0f32.to_bits());
    }
    let mut other = 0i32;
    let _manager = in_place::manager(e);
    let (x, y) = if e.call(PLATFORM_SWAP_FLAG, &args![]).bool() {
        let object = input(e);
        let stick_x = e.call(STICK, &args![object, 0u32, 7u32]).i32();
        let object = input(e);
        let stick_y = e.call(STICK, &args![object, 0u32, 8u32]).i32();
        let stick_x = stick_dead_zone(e, stick_x, 0x007b_d47d);
        other = stick_dead_zone(e, other, 0x007b_d4a0);
        let scale: f64 = e.global(STICK_SCALE);
        let x = x87_store32(x87_div(f64::from(stick_x.wrapping_neg()), scale));
        let stick_y = stick_dead_zone(e, stick_y, 0x007b_d4dd);
        let scale: f64 = e.global(STICK_SCALE);
        let y = x87_store32(x87_div(f64::from(stick_y.wrapping_neg()), scale));
        (x, y)
    } else {
        let object = input(e);
        let value = e.call(MOUSE, &args![object, 1u32]).i32();
        let x = mouse_axis(e, value.wrapping_neg());
        let object = input(e);
        let value = e.call(MOUSE, &args![object, 2u32]).i32();
        (x, mouse_axis(e, value))
    };
    let now = e.mem.u32(TIMER.wrapping_add(0x14));
    e.mem.set_u32(base.wrapping_add(PREV_IDLE_TICK), now);
    let state = e.mem.u32(base.wrapping_add(STATE)) as i32;
    e.set_global(LAST_STATE, state as u32);
    match state.wrapping_sub(1) {
        0 => idle_spin(e, this),
        2 => idle_payout(e, this, other),
        3 => idle_betting(e, this, x, y),
        4 => idle_closing(e, this),
        _ => {}
    }
}

/// The dead zone a stick test compares with: the `double` at `010718f0`, or with JIP LN NVSE
/// installed what the seam at `site` answers.
fn dead_zone(e: &mut Engine, site: u32) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(site, &[]).unwrap_or(STICK_DEAD_ZONE)
    } else {
        STICK_DEAD_ZONE
    }
}

/// The magnitude test of the stick values: `00408820` of the value as a `float` compared
/// with the dead zone (`FCOMP; TEST AH,0x41; JP`): kept when above it (or unordered),
/// cleared otherwise.
fn stick_dead_zone(e: &mut Engine, value: i32, site: u32) -> i32 {
    let magnitude = x87_store32(f64::from(value));
    let magnitude = e.call(ABS, &args![magnitude]).f64();
    let at = dead_zone(e, site);
    let dead_zone: f64 = e.global(at);
    if magnitude <= dead_zone {
        0
    } else {
        value
    }
}

/// The input object (`00877720` of the object at `011dea0c`: the controls instance).
fn input(e: &Engine) -> u32 {
    cpp_in_place::controls(e)
}

/// A mouse axis as the idle scales it: `(width / 00706e50()) * value / 01020758` (each
/// call's `ST0` kept as a `double`).
fn mouse_axis(e: &mut Engine, value: i32) -> u32 {
    let value = f64::from(value);
    let width = e.call(SCREEN_WIDTH, &args![]).f64();
    let other = e.call(SCREEN_FN, &args![]).f64();
    let scale: f64 = e.global(MOUSE_SCALE);
    x87_store32(x87_div(x87_mul(x87_div(width, other), value), scale))
}

/// `DoIdle` while closing (state 5); see there.
fn idle_closing(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x24)) == 2 {
        return;
    }
    let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE));
    set_cursor_fade(e, fade);
    let root = e.mem.u32(base.wrapping_add(4));
    e.call(TILE_SET_INT, &args![root, 0x1772u32, 1u32]);
    e.call(MENU_START_FADE_OUT, &args![this]);
    let casino = e.global::<u32>(CASINO);
    let item = e.call(CASINO_ITEM, &args![casino]).u32();
    let player = e.global::<u32>(PLAYER);
    let count = e
        .call(GET_ITEM_COUNT_IN_CONTAINER, &args![player, item])
        .i32();
    let difference = (e.mem.u32(base.wrapping_add(CHIP_COUNT)) as i32).wrapping_sub(count);
    if difference < 0 {
        let casino = e.global::<u32>(CASINO);
        let item = e.call(CASINO_ITEM, &args![casino]).u32();
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            player,
            0x17c,
            &args![
                item,
                0u32,
                difference.wrapping_neg() as u32,
                0u32,
                0u32,
                0u32,
                0u32,
                0u32,
                1u32,
                0u32
            ],
        );
        e.with_stack(8, |e, text| {
            cpp_in_place::empty_string(e, text.addr());
            let last = in_place::setting_text(e, LOST_LAST_SETTING);
            let middle = in_place::setting_text(e, LOST_MIDDLE_SETTING);
            let casino = e.global::<u32>(CASINO);
            let item = e.call(CASINO_ITEM, &args![casino]).u32();
            let name = e.call(GET_FULL_NAME, &args![item]).u32();
            e.call(
                STRING_FORMAT,
                &[
                    text.addr(),
                    LOST_FORMAT,
                    difference.wrapping_neg() as u32,
                    name,
                    middle,
                    last,
                ],
            );
            let casino = e.global::<u32>(CASINO);
            let item = e.call(CASINO_ITEM, &args![casino]).u32();
            let player = e.global::<u32>(PLAYER);
            let sound = e
                .call(GET_PICK_UP_SOUND_NAME, &args![player, item, 1u32, 0u32])
                .u32();
            let chars = e.mem.u32(text.addr());
            show_message(e, chars, LOST_ICON, sound);
            e.call(STRING_DESTROY, &args![text]);
        });
    } else if difference > 0 {
        e.with_stack(0xc, |e, container| {
            e.call(CONTAINER_CONSTRUCT, &args![container]);
            let casino = e.global::<u32>(CASINO);
            let item = e.call(CASINO_ITEM, &args![casino]).u32();
            e.call(
                CONTAINER_ADD,
                &args![container, item, difference as u32, 0u32],
            );
            let casino = e.global::<u32>(CASINO);
            let limit = e.call(CASINO_LIMIT, &args![casino]).i32();
            let data = e.global::<u32>(CASINO_DATA);
            if (e.mem.u32(data.wrapping_add(4)) as i32) < limit {
                let player = e.global::<u32>(PLAYER);
                e.call(CONTAINER_GIVE, &args![container, player, 0u32]);
            } else {
                let player = e.global::<u32>(PLAYER);
                e.call(CONTAINER_GIVE, &args![container, player, 1u32]);
                e.with_stack(8, |e, text| {
                    cpp_in_place::empty_string(e, text.addr());
                    let last = in_place::setting_text(e, WON_LAST_SETTING);
                    let fourth = in_place::setting_text(e, WON_FOURTH_SETTING);
                    let third = in_place::setting_text(e, WON_THIRD_SETTING);
                    let casino = e.global::<u32>(CASINO);
                    let item = e.call(CASINO_ITEM, &args![casino]).u32();
                    let name = e.call(GET_FULL_NAME, &args![item]).u32();
                    e.call(
                        STRING_FORMAT,
                        &[
                            text.addr(),
                            WON_FORMAT,
                            difference as u32,
                            name,
                            third,
                            fourth,
                            last,
                        ],
                    );
                    let casino = e.global::<u32>(CASINO);
                    let item = e.call(CASINO_ITEM, &args![casino]).u32();
                    let player = e.global::<u32>(PLAYER);
                    let sound = e
                        .call(GET_PICK_UP_SOUND_NAME, &args![player, item, 1u32, 0u32])
                        .u32();
                    let chars = e.mem.u32(text.addr());
                    show_message(e, chars, WON_ICON, sound);
                    e.call(STRING_DESTROY, &args![text]);
                });
            }
            e.call(CONTAINER_DESTRUCT, &args![container]);
        });
    }
    if e.mem.u8(base.wrapping_add(RUN_SCRIPT_ON_EXIT)) != 0 {
        let casino = e.global::<u32>(CASINO);
        let script = e.call(CASINO_SCRIPT, &args![casino]).u32();
        if script != 0 {
            e.call(SCRIPT_RUN, &args![script, 1u32]);
        }
    }
}

/// `DoIdle` while spinning (state 1); see there.
fn idle_spin(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let animation = |e: &Engine| {
        let index = e.mem.u32(base.wrapping_add(SPIN_ANIM_INDEX));
        e.mem.u32(base.wrapping_add(TABLE_ANIMATIONS + 4 * index))
    };
    if animation(e) == 0 {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    // `FCOMP 0.0; TEST AH,0x44; JP`: started only when exactly 0.0.
    if x87_load32(e.global::<u32>(SPIN_TIME)) == zero {
        play_sound(e, SOUND_SPIN);
        let message = e.mem.u32(base.wrapping_add(0x50));
        e.call(TILE_SET_INT, &args![message, 0xfa3u32, 0u32]);
        let sequence = animation(e);
        let manager = e.mem.u32(base.wrapping_add(TABLE_ANIM_MANAGER));
        e.call(
            ACTIVATE_SEQUENCE,
            &args![
                manager,
                sequence,
                0u32,
                0u32,
                1.0f32.to_bits(),
                0.0f32.to_bits(),
                0u32
            ],
        );
        e.mem.set_u8(base.wrapping_add(CLEAN_TABLE), 1);
        let result = e.mem.u32(base.wrapping_add(RESULT_VALUE));
        typed_call!(
            super::FAMILY,
            0x007b_f570,
            roulette_menu_shift_wheel_texture(e, this, result)
        );
    }
    e.with_stack(0xc, |e, point| {
        let time = x87_quiet_bits(e.global::<u32>(SPIN_TIME));
        let made = e
            .call(POINT_CONSTRUCT, &args![point, time, 1u32, 0u32])
            .u32();
        let table = model_child(e, 0);
        e.call(SET_TRANSLATE_FROM_POINT, &args![table, made]);
    });
    let sequence = animation(e);
    let length = e.call(SEQUENCE_LENGTH, &args![sequence]).f64();
    let two: f64 = e.global(TWO_DOUBLE);
    let half = x87_div(length, two);
    let time = x87_load32(e.global::<u32>(SPIN_TIME));
    if time > half && e.mem.u8(base.wrapping_add(CLEAN_TABLE)) != 0 {
        typed_call!(
            super::FAMILY,
            0x007b_f7a0,
            roulette_menu_reset_bet_chips(e, this)
        );
        e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), 3);
        let cursor = model_child(e, 2);
        let translate = e.call(LOCAL_TRANSLATE, &args![cursor]).u32();
        let x = e.mem.u32(translate);
        let y = e.mem.u32(translate.wrapping_add(4));
        let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
        let chip = model_child(e, next);
        set_translate(
            e,
            chip,
            x87_quiet_bits(x),
            x87_quiet_bits(y),
            0.0f32.to_bits(),
        );
        typed_call!(
            super::FAMILY,
            0x007b_f840,
            roulette_menu_set_bet_chip(e, this)
        );
        e.mem.set_u8(base.wrapping_add(CLEAN_TABLE), 0);
    }
    let sequence = animation(e);
    let length = e.call(SEQUENCE_LENGTH, &args![sequence]).f64();
    let time = x87_load32(e.global::<u32>(SPIN_TIME));
    if time > length {
        e.mem.set_u32(base.wrapping_add(STATE), 3);
        let sequence = animation(e);
        let manager = e.mem.u32(base.wrapping_add(TABLE_ANIM_MANAGER));
        e.call(
            DEACTIVATE_SEQUENCE,
            &args![manager, sequence, 0.0f32.to_bits()],
        );
    }
}

/// Whether an outside bet (record 0x93 to 0x9e) holds the result, as `DoIdle`'s switch on
/// the record index tests it.
fn outside_bet_wins(e: &Engine, this: Ptr, index: u32) -> bool {
    let base = this.addr();
    let result = e.mem.u32(base.wrapping_add(RESULT_VALUE)) as i32;
    let strip_place = || {
        let mut place = 0i32;
        while place < 0x26 {
            if e.mem.u32(base + NUMBER_STRIP + 4 * place as u32) as i32 == result {
                break;
            }
            place += 1;
        }
        place
    };
    match index.wrapping_sub(0x93) {
        0 => result < 0xd && result > 0,
        1 => result > 0 && result < 0x13,
        2 => result % 2 == 0,
        3 => result < 0x19 && result > 0xc,
        4 => strip_place() % 2 == 0,
        5 => strip_place() % 2 == 1,
        6 => result < 0x25 && result > 0x18,
        7 => result % 2 == 1,
        8 => result > 0x12 && result < 0x25,
        9 => result.wrapping_sub(1) % 3 == 0,
        10 => result.wrapping_sub(2) % 3 == 0,
        11 => result % 3 == 0,
        _ => false,
    }
}

/// `DoIdle` paying out (state 3); `other` is the unused third stick word the payout test
/// reads. See there.
fn idle_payout(e: &mut Engine, this: Ptr, other: i32) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(STATE), 4);
    let mut winnings = 0i32;
    tile_alpha(e, 5, CURSOR_FADE);
    tile_alpha(e, 3, CURSOR_FADE);
    tile_alpha(e, 4, HIDDEN_ALPHA);
    if (e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32)
        < e.mem.u32(base.wrapping_add(MIN_BET)) as i32
    {
        tile_alpha(e, 7, HIDDEN_ALPHA);
    } else {
        tile_alpha(e, 7, CURSOR_FADE);
    }
    if (e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32)
        > e.mem.u32(base.wrapping_add(MAX_BET)) as i32
        || e.mem.u32(base.wrapping_add(CURRENT_BET)) == e.mem.u32(base.wrapping_add(CHIP_COUNT))
    {
        tile_alpha(e, 7, HIDDEN_ALPHA);
    } else {
        tile_alpha(e, 7, CURSOR_FADE);
    }
    tile_alpha(e, 8, CURSOR_FADE);
    loop {
        let list = e.mem.u32(base.wrapping_add(BET_LIST));
        if list == 0 || e.mem.u32(list) == 0 {
            break;
        }
        let mut won = false;
        let bet = e.mem.u32(list);
        let index = e.mem.u32(bet.wrapping_add(4));
        let record = bet_tile(base, index);
        if (index as i32) < 0x93 {
            let mut node = record;
            while node != 0 {
                if e.mem.u32(base.wrapping_add(RESULT_VALUE)) == e.mem.u32(node) {
                    won = true;
                    break;
                }
                node = e.mem.u32(node.wrapping_add(4));
            }
        } else {
            won = outside_bet_wins(e, this, index);
        }
        let cheat = e.mem.u32(base.wrapping_add(CHEAT_TOGGLE)) as i32;
        if (won || other != 0 || cheat > 0) && cheat >= 0 {
            let payout = e.mem.u32(record.wrapping_add(0xc)).wrapping_add(1);
            let list = e.mem.u32(base.wrapping_add(BET_LIST));
            let bet = e.mem.u32(list);
            let amount = e.mem.u32(bet);
            winnings = (payout.wrapping_mul(amount) as i32).wrapping_add(winnings);
        }
        let list = e.mem.u32(base.wrapping_add(BET_LIST));
        e.call(LIST_REMOVE_FIRST, &args![list]);
    }
    winnings = winnings.wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)) as i32);
    let chips = (e.mem.u32(base.wrapping_add(CHIP_COUNT)) as i32).wrapping_add(winnings);
    e.mem.set_u32(base.wrapping_add(CHIP_COUNT), chips as u32);
    let trait_id = e.global::<u32>(BET_TRAIT);
    let tile = e.mem.u32(base.wrapping_add(TILES + 4));
    e.call(TILE_POKE, &args![tile, trait_id, 1.0f32.to_bits()]);
    let trait_id = e.global::<u32>(BET_TRAIT);
    let tile = e.mem.u32(base.wrapping_add(TILES + 4));
    e.call(TILE_SET_INT, &args![tile, trait_id, chips as u32]);
    let data = e.global::<u32>(CASINO_DATA);
    let won_total = (e.mem.u32(data.wrapping_add(4)) as i32).wrapping_add(winnings);
    e.mem.set_u32(data.wrapping_add(4), won_total as u32);
    typed_call!(super::FAMILY, 0x007b_f9e0, fn_007bf9e0(e, this));
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        if winnings > 0 {
            let last = in_place::setting_text(e, PAYOUT_LAST_SETTING);
            let third = in_place::setting_text(e, PAYOUT_THIRD_SETTING);
            let setting = if e.mem.u8(base.wrapping_add(LUCKY)) != 0 {
                LUCKY_SETTING
            } else {
                UNLUCKY_SETTING
            };
            let first = in_place::setting_text(e, setting);
            e.call(
                SPRINTF_S,
                &[
                    buffer,
                    0x104,
                    RESULT_FORMAT,
                    first,
                    winnings as u32,
                    third,
                    last,
                ],
            );
            play_sound(e, SOUND_WIN);
        } else if winnings < 0 {
            let last = in_place::setting_text(e, PAYOUT_LAST_SETTING);
            let third = in_place::setting_text(e, PAYOUT_THIRD_SETTING);
            let first = in_place::setting_text(e, LOSS_SETTING);
            e.call(
                SPRINTF_S,
                &[
                    buffer,
                    0x104,
                    RESULT_FORMAT,
                    first,
                    winnings.wrapping_neg() as u32,
                    third,
                    last,
                ],
            );
        } else {
            let text = in_place::setting_text(e, NO_WIN_SETTING);
            e.call(SPRINTF_S, &[buffer, 0x104, ONE_STRING_FORMAT, text]);
        }
        let message = e.mem.u32(roulette_menu(e).wrapping_add(0x50));
        e.call(TILE_POKE, &args![message, 0xfc4u32, 1.0f32.to_bits()]);
        let message = e.mem.u32(roulette_menu(e).wrapping_add(0x50));
        e.call(TILE_SET_STRING, &args![message, 0xfc4u32, buffer, 1u32]);
        let message = e.mem.u32(roulette_menu(e).wrapping_add(0x50));
        e.call(TILE_SET_INT, &args![message, 0xfa3u32, 1u32]);
    });
    e.mem.set_u32(base.wrapping_add(NUM_BETS_SET), 0);
    e.mem.set_u32(base.wrapping_add(NEXT_MODEL_INDEX), 3);
    e.mem.set_u32(base.wrapping_add(TOTAL_BET), 0);
    e.mem.set_u32(base.wrapping_add(CURRENT_BET), 0);
    show_number(e, TILES + 0x28, BET_TRAIT, 0);
    if e.mem.u32(base.wrapping_add(CURRENT_BET)) == 0 {
        let minimum = e.mem.u32(base.wrapping_add(MIN_BET)) as i32;
        e.mem
            .set_u32(base.wrapping_add(CURRENT_BET), minimum as u32);
        let value = x87_store32(f64::from(minimum));
        let trait_id = e.global::<u32>(BET_TRAIT);
        let tile = e.mem.u32(roulette_menu(e).wrapping_add(TILES));
        e.call(TILE_POKE, &args![tile, trait_id, value]);
        let bet = e.mem.u32(base.wrapping_add(CURRENT_BET));
        let trait_id = e.global::<u32>(BET_TRAIT);
        let tile = e.mem.u32(roulette_menu(e).wrapping_add(TILES));
        e.call(TILE_SET_INT, &args![tile, trait_id, bet]);
    }
    e.mem.set_u32(base.wrapping_add(STATE), 4);
    let casino = e.global::<u32>(CASINO);
    let limits = e.call(CASINO_LIMITS, &args![casino]).u32();
    let limit = e.mem.u32(limits.wrapping_add(0x28)) as i32;
    let data = e.global::<u32>(CASINO_DATA);
    let won_total = e.mem.u32(data.wrapping_add(4)) as i32;
    let level = i32::from(e.mem.u16(data.wrapping_add(8)) as i16);
    let step: f64 = e.global(PAYOUT_STEP);
    for index in 1..5i32 {
        if index <= level {
            e.mem.set_u8(base.wrapping_add(RUN_SCRIPT_ON_EXIT), 0);
        } else {
            let threshold = x87_mul(f64::from(limit), x87_mul(f64::from(index), step));
            // `FILD won; FCOMPP; TEST AH,1; JNZ`: reached when not below (ordered).
            if f64::from(won_total) >= threshold {
                let data = e.global::<u32>(CASINO_DATA);
                e.mem
                    .set_u16(data.wrapping_add(8), crate::crt::low_half(index as u32));
                e.mem.set_u8(base.wrapping_add(RUN_SCRIPT_ON_EXIT), 1);
            }
        }
    }
    if e.mem.u8(base.wrapping_add(RUN_SCRIPT_ON_EXIT)) != 0 {
        typed_call!(super::FAMILY, 0x007b_9480, roulette_menu_close(e));
    }
    tile_alpha(e, 6, CURSOR_FADE);
}

/// A cursor limit: below the `double` at `limit` (`TEST AH,5; JP`, ordered) or above it
/// (`TEST AH,0x41; JNZ`, strictly) the coordinate becomes the `float` at `value`.
fn clamp_cursor(e: &mut Engine, at: u32, limit: u32, value: u32, below: bool) {
    let current = x87_load32(e.mem.u32(at));
    let bound: f64 = e.global(limit);
    let outside = if below {
        current < bound
    } else {
        current > bound
    };
    if outside {
        let replacement = x87_quiet_bits(e.global::<u32>(value));
        e.mem.set_u32(at, replacement);
    }
}

/// `DoIdle` while betting (state 4) with the cursor input; see there.
fn idle_betting(e: &mut Engine, this: Ptr, x: u32, y: u32) {
    let base = this.addr();
    let zero: f64 = e.global(ZERO_DOUBLE);
    // `TEST AH,0x44; JP` / `JNP`: the cursor moves unless both inputs are exactly 0.0.
    if x87_load32(x) != zero || x87_load32(y) != zero {
        let speed = x87_quiet_bits(e.global::<u32>(CURSOR_SPEED));
        let moved_x = x87_store32(x87_sub(
            x87_m32(e.mem.u32(base.wrapping_add(CURSOR_X))),
            x87_mul(x87_load32(x), x87_m32(speed)),
        ));
        e.mem.set_u32(base.wrapping_add(CURSOR_X), moved_x);
        let moved_y = x87_store32(x87_sub(
            x87_m32(e.mem.u32(base.wrapping_add(CURSOR_Y))),
            x87_mul(x87_load32(y), x87_m32(speed)),
        ));
        e.mem.set_u32(base.wrapping_add(CURSOR_Y), moved_y);
        clamp_cursor(
            e,
            base.wrapping_add(CURSOR_X),
            CURSOR_MIN_X,
            CURSOR_MIN_X_SET,
            true,
        );
        clamp_cursor(
            e,
            base.wrapping_add(CURSOR_Y),
            CURSOR_MIN_Y,
            CURSOR_MIN_Y_SET,
            true,
        );
        clamp_cursor(
            e,
            base.wrapping_add(CURSOR_X),
            CURSOR_MAX_X,
            CURSOR_MAX_X_SET,
            false,
        );
        clamp_cursor(
            e,
            base.wrapping_add(CURSOR_Y),
            CURSOR_MAX_Y,
            CURSOR_MAX_Y_SET,
            false,
        );
        let fx = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_X)));
        let fy = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Y)));
        let fz = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Z)));
        let cursor = model_child(e, 2);
        set_translate(e, cursor, fx, fy, fz);
        reset_child_translate(e, 2);
        if (e.mem.u32(base.wrapping_add(NUM_BETS_SET)) as i32) < 10 {
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            let chip = model_child(e, next);
            let translate = e.call(LOCAL_TRANSLATE, &args![chip]).u32();
            let height = x87_quiet_bits(e.mem.u32(translate.wrapping_add(8)));
            let fx = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_X)));
            let fy = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Y)));
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            let chip = model_child(e, next);
            set_translate(e, chip, fx, fy, height);
            let fx = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_X)));
            let fy = x87_quiet_bits(e.mem.u32(base.wrapping_add(CURSOR_Y)));
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            let shadow = model_child(e, next.wrapping_add(10));
            set_translate(e, shadow, fx, fy, 0.0f32.to_bits());
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            reset_child_translate(e, next);
            let next = e.mem.u32(base.wrapping_add(NEXT_MODEL_INDEX));
            reset_child_translate(e, next.wrapping_add(10));
        }
        let index = typed_call!(
            super::FAMILY,
            0x007b_f390,
            roulette_menu_get_bet_index(e, this)
        );
        if (index as i32) < 0x9f {
            let face = e.mem.u32(base.wrapping_add(CURRENT_BET_FACE));
            if face != 0 {
                e.call(SET_APP_CULLED, &args![face, 1u32]);
            }
            let record = bet_tile(base, index);
            let grid = e.mem.u32(base.wrapping_add(GRID_GEOMETRY));
            let found = e
                .call(GET_OBJECT_BY_NAME, &args![grid, record.wrapping_add(0x1c)])
                .u32();
            e.mem.set_u32(base.wrapping_add(CURRENT_BET_FACE), found);
            if found == 0 {
                e.with_stack(4, |e, fixed| {
                    let made = e
                        .call(
                            FIXED_STRING_CONSTRUCT,
                            &args![fixed, record.wrapping_add(0x1c)],
                        )
                        .u32();
                    let grid = e.mem.u32(base.wrapping_add(GRID_GEOMETRY));
                    let found = e.vcall(grid, 0x9c, &args![made]).u32();
                    e.mem.set_u32(base.wrapping_add(CURRENT_BET_FACE), found);
                    e.call(FIXED_STRING_DESTROY, &args![fixed]);
                });
            }
            let message = e.mem.u32(base.wrapping_add(0x50));
            e.call(
                TILE_SET_STRING,
                &args![message, 0xfc4u32, record.wrapping_add(0x24), 1u32],
            );
            let valid = e.mem.u32(base.wrapping_add(VALID_BET_FACE));
            if e.call(IS_CULLED, &args![valid]).bool() {
                if e.global::<u8>(INVALID_SOUND_PLAYED) != 0 {
                    let flag = u8::from(e.global::<u8>(INVALID_SOUND_PLAYED) == 0);
                    e.set_global(INVALID_SOUND_PLAYED, flag);
                    play_sound(e, SOUND_CHANGE);
                }
                let valid = e.mem.u32(base.wrapping_add(VALID_BET_FACE));
                e.call(SET_APP_CULLED, &args![valid, 0u32]);
                let invalid = e.mem.u32(base.wrapping_add(INVALID_BET_FACE));
                e.call(SET_APP_CULLED, &args![invalid, 1u32]);
            }
            let face = e.mem.u32(base.wrapping_add(CURRENT_BET_FACE));
            e.call(SET_APP_CULLED, &args![face, 0u32]);
        } else {
            e.with_stack(0x104, |e, buffer| {
                let (first, last) = description_settings(e);
                e.call(
                    SPRINTF_S,
                    &[buffer.addr(), 0x104, OUTSIDE_BET_FORMAT, first, last],
                );
                let message = e.mem.u32(base.wrapping_add(0x50));
                e.call(TILE_SET_STRING, &args![message, 0xfc4u32, buffer, 1u32]);
            });
            let invalid = e.mem.u32(base.wrapping_add(INVALID_BET_FACE));
            if e.call(IS_CULLED, &args![invalid]).bool() {
                if e.global::<u8>(INVALID_SOUND_PLAYED) == 0 {
                    let flag = u8::from(e.global::<u8>(INVALID_SOUND_PLAYED) == 0);
                    e.set_global(INVALID_SOUND_PLAYED, flag);
                    play_sound(e, SOUND_INVALID);
                }
                let valid = e.mem.u32(base.wrapping_add(VALID_BET_FACE));
                e.call(SET_APP_CULLED, &args![valid, 1u32]);
                let invalid = e.mem.u32(base.wrapping_add(INVALID_BET_FACE));
                e.call(SET_APP_CULLED, &args![invalid, 0u32]);
            }
            let face = e.mem.u32(base.wrapping_add(CURRENT_BET_FACE));
            if face != 0 {
                e.call(SET_APP_CULLED, &args![face, 1u32]);
            }
        }
    }
    if (e.mem.u32(base.wrapping_add(CHIP_COUNT)) as i32)
        < (e.mem.u32(base.wrapping_add(CURRENT_BET)) as i32)
            .wrapping_add(e.mem.u32(base.wrapping_add(TOTAL_BET)) as i32)
    {
        let bet = (e.mem.u32(base.wrapping_add(CHIP_COUNT)) as i32)
            .wrapping_sub(e.mem.u32(base.wrapping_add(TOTAL_BET)) as i32);
        e.mem.set_u32(base.wrapping_add(CURRENT_BET), bet as u32);
        let bet_trait = BET_TRAIT;
        let trait_id = e.global::<u32>(bet_trait);
        let tile = e.mem.u32(roulette_menu(e).wrapping_add(TILES));
        e.call(TILE_POKE, &args![tile, trait_id, 1.0f32.to_bits()]);
        let bet = e.mem.u32(base.wrapping_add(CURRENT_BET));
        let trait_id = e.global::<u32>(bet_trait);
        let tile = e.mem.u32(roulette_menu(e).wrapping_add(TILES));
        e.call(TILE_SET_INT, &args![tile, trait_id, bet]);
        tile_alpha(e, 6, HIDDEN_ALPHA);
    }
    if (e.mem.u32(base.wrapping_add(CHIP_COUNT)) as i32)
        < (e.mem.u32(base.wrapping_add(MIN_BET)) as i32)
    {
        refuse(e, 0x011d_2424);
        typed_call!(super::FAMILY, 0x007b_9480, roulette_menu_close(e));
    }
}

/// This file's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007b_8f30, roulette_menu_get_class(Ptr) -> u32),
        entry!(0x007b_8f40, roulette_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x007b_8f70,
            roulette_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x007b_8fa0, fn_007b8fa0(Ptr) -> Ptr),
        entry!(0x007b_9000, fn_007b9000(Ptr)),
        entry!(0x007b_9020, fn_007b9020(Ptr)),
        entry!(0x007b_c820, fn_007bc820() -> u32),
        entry!(0x007b_c830, fn_007bc830(Ptr) -> bool),
        entry!(0x007b_ed00, roulette_menu_do_enter(Ptr, u32, u32)),
        entry!(0x007b_ed30, roulette_menu_do_leave(Ptr, u32, u32)),
        entry!(0x007b_9480, roulette_menu_close()),
        entry!(0x007b_bcf0, fn_007bbcf0()),
        entry!(0x007b_c870, roulette_menu_do_click(Ptr, u32, u32)),
        entry!(0x007b_d2a0, roulette_menu_do_idle(Ptr)),
        entry!(0x007b_ed70, roulette_menu_set_bet(Ptr, u32) -> bool),
        entry!(0x007b_f150, roulette_menu_remove_bet(Ptr, u32) -> bool),
        entry!(0x007b_f390, roulette_menu_get_bet_index(Ptr) -> u32),
        entry!(0x007b_f480, fn_007bf480(Ptr, u32)),
        entry!(0x007b_f530, fn_007bf530(Ptr, u32) -> bool),
        entry!(0x007b_f670, fn_007bf670(Ptr)),
        entry!(0x007b_f570, roulette_menu_shift_wheel_texture(Ptr, u32)),
        entry!(
            0x007b_f710,
            roulette_menu_set_tile_text_alpha(Ptr, u32, u32)
        ),
        entry!(0x007b_f7a0, roulette_menu_reset_bet_chips(Ptr)),
        entry!(0x007b_f840, roulette_menu_set_bet_chip(Ptr)),
        entry!(0x007b_f9e0, fn_007bf9e0(Ptr)),
    ]
}
