//! The roulette menu (engine-fallout-interface's `roulettemenu`) native: the menu's class,
//! destructor, tile attaching, close, 3D preparation, bet tile preparation, creation and render,
//! the click and idle handlers with their per-state helpers, the bet index, the chip and cursor
//! updates and the chip count text.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]). The exe's x87 steps are kept
//! as the helpers do them: the translations and these natives must round at the same points, so
//! each `FLD`/`FSTP`/`FMUL`/`FDIV` is the same helper call with the same words.

use crate::interface::interface_ranges::in_place;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::Ptr;

/// The addresses this module does in place (their calls are left out of the differential tests).
pub const IN_PLACE: &[u32] = &[
    0x0040_37b0, // BSString's constructor
    0x0040_3d30, // memset
    0x0040_3ddf, // a list box's item count
    0x0040_8da0, // a string's text
    0x0043_c4b0, // the default texture setting
    0x0045_bb80, // the world translation of a node
    0x0048_3710, // an empty destructor
    0x004b_7210, // the manager singleton
    0x0055_9450, // the word at +0
    0x005a_e380, // a list's count
    0x0063_17a0, // a list node's item address
    0x0068_15c0, // a word's own address
    0x0072_6070, // the word at +4
    0x0073_ac90, // a list's first data slot
    0x007b_52d0, // a list node's next
    0x0096_11e0, // the word at +0x18
    0x00a1_c4a0, // the Menu base constructor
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
/// `00944460` (`cdecl`, two words: a random number in a range).
const RANDOM: u32 = 0x0094_4460;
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
        entry!(0x007b_f480, fn_007bf480(Ptr, u32)),
        entry!(0x007b_f530, fn_007bf530(Ptr, u32) -> bool),
        entry!(0x007b_f670, fn_007bf670(Ptr)),
        entry!(0x007b_f7a0, roulette_menu_reset_bet_chips(Ptr)),
    ]
}
