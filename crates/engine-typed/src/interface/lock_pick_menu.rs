//! The lock picking menu unit (the Xbox PDB's `fallout/interface/menus/lockpickmenu` source):
//! its class, tile attaching, deleting destructor and destructor, the all-tiles check, the
//! closing state, the tutorial's message id, the constructor, `DoEnter` and `DoLeave`, the
//! pick model's turn and the lock's, the click's sweet-spot tuning and force button, and the
//! controls-pressed test. The translation is engine-fallout-interface's `lockpickmenu.rs`, which
//! these functions replace at the same addresses.
//!
//! **Native.** The open menu, the lock model, the player and the controls object are read and
//! written in place, and so is the root tile the interface manager holds at `+0x28`; the
//! constructor's `Menu` base and its two empty smart pointers are done in place too, and a float
//! setting's value is its address +4.
//!
//! **Floats.** The main thread's precision: plain `f32`; the constructor's one x87 product and
//! sum go through engine-core's helpers in the exe's order.

use super::interface_cpp::in_place;
use super::menu_manager::menu_base;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `LockPickMenu`'s class id (`GetClass`, `0078e080`).
const LOCK_PICK_MENU_CLASS: u32 = 0x3f6;
/// `LockPickMenu`'s vtable (RTTI `.?AVLockPickMenu@@`).
const LOCK_PICK_MENU_VTABLE: u32 = 0x0107_439c;
/// `LockPickMenu::pMe` (by its use): the open menu.
const LOCK_PICK_MENU_ME: u32 = 0x011d_a204;
/// `LockPickMenu::iUT_Value` and `iUT_X` (Xbox PDB statics): the constructor's user traits.
const USER_TRAIT_VALUE: u32 = 0x011d_a1f8;
const USER_TRAIT_X: u32 = 0x011d_a1fc;
/// The names of those traits.
const VALUE_TRAIT_NAME: u32 = 0x0106_ed18;
const X_TRAIT_NAME: u32 = 0x0106_ec90;
/// `spLockModel` and `sp3DCamera` (Xbox PDB statics, matched by use).
const LOCK_MODEL: u32 = 0x011d_a24c;
const CAMERA: u32 = 0x011d_a224;
/// The player and the skill's lockpick actor value.
const PLAYER: u32 = 0x011d_ea3c;
const LOCKPICK_ACTOR_VALUE: u32 = 0x24;
/// The lockpick skill scale setting (`011d0de0`; its float is at +4).
const SKILL_SCALE_SETTING: u32 = 0x011d_0de0;
/// `Tile::AddUserTrait` and `ActorValueOwner::GetClampedActorValue`.
const ADD_USER_TRAIT: u32 = 0x00a0_0940;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
/// The angle divisor `RotateLock` sets the phase by (`01066808`, a double).
const ANGLE_OFFSET_66808: u32 = 0x0106_6808;
/// The skill table by lock level.
const SKILL_FOR_LEVEL: u32 = 0x011d_a28c;
/// The sweet spot's two widths and the tables their settings come from.
const SWEET_SPOT_WIDTH_A: u32 = 0x011d_a208;
const SWEET_SPOT_WIDTH_B: u32 = 0x011d_a20c;
const SPOT_TABLE_A_LOW: u32 = 0x011a_0328;
const SPOT_TABLE_A_HIGH: u32 = 0x011a_033c;
const SPOT_TABLE_B_LOW: u32 = 0x011a_0350;
const SPOT_TABLE_B_HIGH: u32 = 0x011a_0364;
/// The width step `DoClick` takes.
const SWEET_SPOT_STEP: i32 = 5;
/// `DoClick`'s further callees and data.
const SETTING_SET_INT: u32 = 0x0045_ce80;
const FLOAT_MAX: u32 = 0x0040_4010;
const FTOL: u32 = 0x00ec_62c0;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const RANDOM_GENERATOR: u32 = 0x0047_6c00;
const RANDOM_UNSIGNED: u32 = 0x00aa_5230;
const GET_FORCE_LOCK_CHANCE: u32 = 0x0064_8d30;
const GET_LOCK: u32 = 0x0056_9160;
const ADD_LOCK_CHANGE: u32 = 0x0057_89b0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const STRING_FORMAT: u32 = 0x0040_6f60;
const STRING_DESTROY: u32 = 0x0040_37d0;
const TILE_GET_CHILD_BY_ID: u32 = 0x00a0_3eb0;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_VALUE: u32 = 0x0070_0320;
const FORCE_LOCK_ANGLE: u32 = 0x0102_49d8;
const LOCK_BROKEN_TEXT: u32 = 0x0107_4618;
const FORCE_FAIL_SOUND: u32 = 0x0107_4600;
const FORCE_FAIL_ICON: u32 = 0x0104_9638;
const FORCE_FAIL_SETTING: u32 = 0x011d_3e98;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
const INTEGER_FORMAT: u32 = 0x0102_0764;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SPOT_SCALE: u32 = 0x0101_1590;
const SPOT_STEPS: u32 = 0x0102_0998;
/// The address `0043d4d0` answers for no setting, after storing 0.
const EMPTY_SETTING_VALUE: u32 = 0x0120_2800;
/// The animation sequence helpers and the node update of `RotateLock`.
const SEQUENCE_BEGIN_KEY: u32 = 0x0075_9450;
const SEQUENCE_END_KEY: u32 = 0x0050_8100;
const SEQUENCE_SET_PHASE: u32 = 0x00a3_28b0;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const UPDATE_DOWNWARD: u32 = 0x00a5_9c60;
/// The enter alpha (`01023cd8`, a float) `DoLeave` restores on the root tile.
const ENTER_ALPHA: u32 = 0x0102_3cd8;
/// The pick's start depth and the angles `RotateLockpickModel` reads.
const PICK_START_Z: u32 = 0x0101_8180;
const ANGLE_SCALE_6B160: u32 = 0x0106_b160;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// Point and matrix helpers of `RotateLockpickModel`.
const POINT_OP_4A0BD0: u32 = 0x004a_0bd0;
const POINT_OP_439E90: u32 = 0x0043_9e90;
const POINT_OP_439EF0: u32 = 0x0043_9ef0;
const MATRIX_MAKE_Y_ROTATION: u32 = 0x0043_f850;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
/// Offsets in `LockPickMenu` (Xbox PDB names, PC offsets).
const LOCK_STATE: u32 = 0x28;
const TILES: u32 = 0x2c;
const LOCK_TARGET: u32 = 0x6c;
const LOCK_LEVEL: u32 = 0x70;
const LOCKPICK_SKILL: u32 = 0x74;
const LOCKPICK_SKILL_FLOAT: u32 = 0x78;
const PREV_IDLE_TICK: u32 = 0x80;
const SWEET_SPOT_RADIUS: u32 = 0x88;
const LOCK_ANGLE: u32 = 0x8c;
const MAX_LOCK_ANGLE: u32 = 0x90;
const PICK_HEALTH: u32 = 0x94;
const FORCE_LOCK_SUCCESS: u32 = 0x98;
const SHOWING_TUTORIAL: u32 = 0x99;
const INTRO_ANIM: u32 = 0x9c;
const LOCK_ROTATE_ANIM: u32 = 0xa0;
const PICK_INTRO_ANIM: u32 = 0xa8;
const PICK_BEND_ANIM: u32 = 0xac;
const PICK_BREAK_ANIM: u32 = 0xb0;
const PICK_ROTATE: u32 = 0xb4;
const PICK_TRANSLATE: u32 = 0xd8;

// Callees outside this unit.
const FREE: u32 = 0x0040_1030;
const SCENE_ROOT: u32 = 0x0045_0b80;
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;
/// thiscall on a node: removes its lights (`00572160`).
const NODE_CLEAN_UP_572160: u32 = 0x0057_2160;
/// thiscall on the scene root (`00b5d180`).
const SCENE_ROOT_B5D180: u32 = 0x00b5_d180;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `NiNode`'s child by index.
const NODE_CHILD: u32 = 0x0043_b4a0;
const MENU_DESTROY: u32 = 0x00a1_c520;
/// The gamepad hint test (`00709d40`) and the controls' state test (`00a24660`).
const GAMEPAD_HINT_709D40: u32 = 0x0070_9d40;
const CONTROL_PRESSED: u32 = 0x00a2_4660;

fn tile_at(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base + TILES + 4 * index)
}

/// `00559450` on the lock model static (in place): its first word.
fn lock_model(e: &Engine) -> u32 {
    e.mem.u32(LOCK_MODEL)
}

/// A child of the lock model.
fn lock_model_child(e: &mut Engine, index: u32) -> u32 {
    let model = lock_model(e);
    e.call(NODE_CHILD, &args![model, index]).u32()
}

/// `Tile::GetFloat` (the dispatch family's).
fn get_float(e: &mut Engine, tile: u32, trait_id: i32) -> f32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id)
    )
}

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
fn set_float(e: &mut Engine, tile: u32, trait_id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id, f32::from_bits(bits), 1)
    );
}

// Typed from 0078d930
/// `LockPickMenu::LockPickMenu` (Xbox PDB): constructs the `Menu` base, stores the vtable, runs
/// the two empty smart pointer constructors (in place: they answer their argument), registers the
/// user traits `_Value` and `_x`, takes the player's lockpick skill (actor value 0x24) as an
/// integer and a float, clears the lock angle, sets the pick health to `skill * <setting> + 1`,
/// and clears the state, the flags, the animations and the idle tick. Returns `this`.
pub fn lock_pick_menu_lock_pick_menu(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    menu_base(e, base);
    e.mem.set_u32(base, LOCK_PICK_MENU_VTABLE);
    let value = e
        .call(ADD_USER_TRAIT, &args![VALUE_TRAIT_NAME, 0xffff_ffffu32])
        .u32();
    e.set_global(USER_TRAIT_VALUE, value);
    let x = e
        .call(ADD_USER_TRAIT, &args![X_TRAIT_NAME, 0xffff_ffffu32])
        .u32();
    e.set_global(USER_TRAIT_X, x);
    let owner = e.global::<u32>(PLAYER).wrapping_add(0xa4);
    let skill = e
        .call(GET_CLAMPED_ACTOR_VALUE, &args![owner, LOCKPICK_ACTOR_VALUE])
        .u32();
    e.mem.set_u32(base + LOCKPICK_SKILL, skill);
    let skill = e.mem.i32(base + LOCKPICK_SKILL);
    e.mem
        .set_u32(base + LOCKPICK_SKILL_FLOAT, x87_store32(f64::from(skill)));
    e.mem.set_u32(base + LOCK_ANGLE, 0.0f32.to_bits());
    // `00403e20` (in place): a float setting's value is the setting's address +4.
    let scale = e.mem.u32(SKILL_SCALE_SETTING.wrapping_add(4));
    let health = x87_add(
        x87_mul(
            x87_load32(e.mem.u32(base + LOCKPICK_SKILL_FLOAT)),
            x87_m32(scale),
        ),
        1.0,
    );
    e.mem.set_u32(base + PICK_HEALTH, x87_store32(health));
    e.mem.set_u32(base + LOCK_STATE, 0);
    e.mem.set_u8(base + FORCE_LOCK_SUCCESS, 0);
    for offset in [
        INTRO_ANIM,
        LOCK_ROTATE_ANIM,
        PICK_INTRO_ANIM,
        PICK_BEND_ANIM,
        PICK_BREAK_ANIM,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + SHOWING_TUTORIAL, 0);
    e.mem.set_u32(base + PREV_IDLE_TICK, 0);
    this
}

// Typed from 0078da90
/// `LockPickMenu::GetClass` (Xbox PDB): the menu class id, `0x3f6`.
pub fn lock_pick_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    LOCK_PICK_MENU_CLASS
}

// Typed from 0078daa0
/// `LockPickMenu::AttachTileByID` (Xbox PDB): stores the tile in `pTiles` (+0x2C) for ids 0 to 15
/// (signed compare); other ids do nothing.
pub fn lock_pick_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0x10).contains(&id) {
        e.mem.set_u32(this.addr() + TILES + 4 * id as u32, tile);
    }
}

// Typed from 0078dad0
/// `LockPickMenu::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0
/// of the flags is set, frees the object. Answers `this`.
pub fn lock_pick_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0078_e0f0, fn_0078e0f0(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0078e080
/// The lock pick menu's class id, `0x3f6`, as a function without `this` (the static counterpart
/// of `GetClass`, unnamed in the engine map).
pub fn fn_0078e080(_e: &mut Engine) -> u32 {
    LOCK_PICK_MENU_CLASS
}

// Typed from 0078e090
/// Whether all sixteen tiles of `pTiles` (+0x2C) are attached (unnamed in the engine map); stops
/// at the first missing one.
pub fn fn_0078e090(e: &mut Engine, this: Ptr) -> bool {
    (0..0x10).all(|index| tile_at(e, this.addr(), index) != 0)
}

// Typed from 0078e0d0
/// Unnamed in the engine map, static: sets the open menu's `eLockState` to 7 (closing) when there
/// is one.
pub fn fn_0078e0d0(e: &mut Engine) {
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    if menu != 0 {
        e.mem.set_u32(menu.wrapping_add(LOCK_STATE), 7);
    }
}

// Typed from 0078e0f0
/// `LockPickMenu::~LockPickMenu` (unnamed in the engine map; the body is the destructor): sets
/// the vtable, detaches the lock model from scene root 1, cleans it up (`00572160`), releases
/// the lock model and the camera, clears `pMe`, runs `00b5d180` on scene root 1 and destroys the
/// `Menu` base.
pub fn fn_0078e0f0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, LOCK_PICK_MENU_VTABLE);
    let root = e.call(SCENE_ROOT, &args![1u32]).u32();
    let model = lock_model(e);
    e.vcall(root, NODE_SLOT_DETACH_CHILD, &args![model]);
    let model = lock_model(e);
    e.call(NODE_CLEAN_UP_572160, &args![model]);
    e.call(POINTER_ASSIGN, &args![LOCK_MODEL, 0u32]);
    e.call(POINTER_ASSIGN, &args![CAMERA, 0u32]);
    e.set_global(LOCK_PICK_MENU_ME, 0u32);
    let root = e.call(SCENE_ROOT, &args![1u32]).u32();
    e.call(SCENE_ROOT_B5D180, &args![root]);
    e.call(MENU_DESTROY, &args![base]);
}

// Typed from 00790290
/// The lock pick tutorial's message id (unnamed in the engine map), cdecl: 0x1c when
/// `00709d40` answers true (the gamepad hint), else 0x14.
pub fn fn_00790290(e: &mut Engine) -> u32 {
    if e.call(GAMEPAD_HINT_709D40, &args![]).bool() {
        0x1c
    } else {
        0x14
    }
}

// Typed from 007902b0
/// `LockPickMenu::DoEnter` (Xbox PDB): for id 13, sets the interface root's trait 0xfa9 to 0.0
/// (flag 1); other ids do nothing.
pub fn lock_pick_menu_do_enter(e: &mut Engine, _this: Ptr, id: u32, _tile: u32) {
    if id != 0xd {
        return;
    }
    let manager = in_place::manager(e);
    // `0045cd60` (in place): the manager's word at +0x28.
    let root = e.mem.u32(manager.wrapping_add(0x28));
    set_float(e, root, 0xfa9, 0.0f32.to_bits());
}

// Typed from 00790df0
/// `LockPickMenu::RotateLockpickModel` (Xbox PDB), thiscall `(position)`: turns the pick model
/// (lock model child 1) about the Y axis by `position / width * <0106b160> + <01066808>`, in
/// degrees times the `double` at `01023128`, around the point `(0, 0, <01018180>)` relative to
/// its original translation, applies the original rotation after it and updates the pick.
pub fn lock_pick_menu_rotate_lockpick_model(e: &mut Engine, this: Ptr, position: u32) {
    let base = this.addr();
    e.with_stack(0x24, |e, rotation| {
        let rotation = rotation.addr();
        let pick = lock_model_child(e, 1);
        e.with_stack(0xc, |e, data| {
            let data = data.addr();
            e.call(
                UPDATE_DATA_CONSTRUCT,
                &args![data, 0.0f32.to_bits(), 0u32, 0u32],
            );
            e.with_stack(0x60, |e, locals| {
                let locals = locals.addr();
                let (centre, negated, offset, turned, moved, sum) = (
                    locals,
                    locals + 0xc,
                    locals + 0x18,
                    locals + 0x24,
                    locals + 0x30,
                    locals + 0x3c,
                );
                let depth = x87_quiet_bits(e.global::<u32>(PICK_START_Z));
                // `00416870` (in place): the point's three stores, each word quieted.
                e.mem.set_u32(centre, x87_quiet_bits(0));
                e.mem.set_u32(centre.wrapping_add(4), x87_quiet_bits(0));
                e.mem.set_u32(centre.wrapping_add(8), x87_quiet_bits(depth));
                let first = e
                    .call(POINT_OP_4A0BD0, &args![base + PICK_TRANSLATE, negated])
                    .u32();
                e.call(POINT_OP_439E90, &args![first, offset, centre]);
                let spot = tile_at(e, base, 14);
                let width = f64::from(get_float(e, spot, 0xfb1));
                let scale: f64 = e.global(ANGLE_SCALE_6B160);
                let shift: f64 = e.global(ANGLE_OFFSET_66808);
                let radians: f64 = e.global(DEGREES_TO_RADIANS);
                let angle = x87_mul(
                    x87_add(x87_mul(x87_div(x87_m32(position), width), scale), shift),
                    radians,
                );
                let angle = x87_store32(angle);
                e.call(
                    MATRIX_MAKE_Y_ROTATION,
                    &args![rotation, x87_quiet_bits(angle)],
                );
                let rotated = e
                    .call(MATRIX_TIMES_POINT, &args![rotation, turned, offset])
                    .u32();
                let difference = e
                    .call(
                        POINT_OP_439E90,
                        &args![base + PICK_TRANSLATE, moved, offset],
                    )
                    .u32();
                let translate = e
                    .call(POINT_OP_439EF0, &args![difference, sum, rotated])
                    .u32();
                e.call(NODE_SET_TRANSLATE, &args![pick, translate]);
            });
            e.with_stack(0x24, |e, product| {
                let product = product.addr();
                let combined = e
                    .call(
                        MATRIX_MULTIPLY,
                        &args![rotation, product, base + PICK_ROTATE],
                    )
                    .u32();
                for word in 0..9 {
                    let value = e.mem.u32(combined + 4 * word);
                    e.mem.set_u32(rotation + 4 * word, value);
                }
            });
            e.call(NODE_SET_ROTATE, &args![pick, rotation]);
            e.call(UPDATE_DOWNWARD, &args![pick, data]);
        });
    });
}

// Typed from 00790f40
/// `LockPickMenu::RotateLock` (Xbox PDB), thiscall `(extra)`: the lock animation's phase is
/// `((angle + extra) / <01066808>)` of its key range, set on the animation, and the lock (lock
/// model child 0) is updated.
pub fn lock_pick_menu_rotate_lock(e: &mut Engine, this: Ptr, extra: u32) {
    let base = this.addr();
    let open: f64 = e.global(ANGLE_OFFSET_66808);
    let share = x87_store32(x87_div(
        x87_add(x87_load32(e.mem.u32(base + LOCK_ANGLE)), x87_m32(extra)),
        open,
    ));
    e.with_stack(0xc, |e, data| {
        let data = data.addr();
        e.call(
            UPDATE_DATA_CONSTRUCT,
            &args![data, 0.0f32.to_bits(), 1u32, 0u32],
        );
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        if rotate == 0 {
            return;
        }
        let begin = e.call(SEQUENCE_BEGIN_KEY, &args![rotate]).f64();
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        let end = e.call(SEQUENCE_END_KEY, &args![rotate]).f64();
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        let begin_again = e.call(SEQUENCE_BEGIN_KEY, &args![rotate]).f64();
        let phase = x87_store32(x87_add(
            x87_mul(x87_sub(end, begin_again), x87_m32(share)),
            begin,
        ));
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        e.call(
            SEQUENCE_SET_PHASE,
            &args![rotate, x87_quiet_bits(phase), 0u32],
        );
        let child = lock_model_child(e, 0);
        e.call(UPDATE_DOWNWARD, &args![child, data]);
    });
}

// Typed from 007902f0
/// `LockPickMenu::DoLeave` (Xbox PDB; `RET 8`: id, tile): for id 0xd, sets the interface root's
/// (`+0x28`) float trait `0xfa9` to the enter alpha; other ids do nothing.
pub fn lock_pick_menu_do_leave(e: &mut Engine, _this: Ptr, id: u32, _tile: u32) {
    if id != 0xd {
        return;
    }
    let alpha = x87_quiet_bits(e.mem.u32(ENTER_ALPHA));
    let manager = in_place::manager(e);
    // `0045cd60` (in place): the manager's root tile at +0x28.
    let root = e.mem.u32(manager.wrapping_add(0x28));
    set_float(e, root, 0xfa9, alpha);
}

// Typed from 00791540
/// Unnamed in the engine map, thiscall `(state)` (`this` is not read): whether any of the
/// controls 2, 3, 0 and 1 (asked in that order, until one answers) is in the given state
/// (`00a24660`).
pub fn fn_00791540(e: &mut Engine, _this: Ptr, state: u32) -> bool {
    for control in [2u32, 3, 0, 1] {
        let device = in_place::controls(e);
        if e.call(CONTROL_PRESSED, &args![device, control, state])
            .u32()
            != 0
        {
            return true;
        }
    }
    false
}

/// `_ftol2_sse`.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    e.call(FTOL, &args![value]).i32()
}

/// `0043d4d0` (in place): the address of an integer setting's value (0 stored at the empty
/// setting's address when there is none).
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    if setting == 0 {
        e.mem.set_u32(EMPTY_SETTING_VALUE, 0);
        EMPTY_SETTING_VALUE
    } else {
        setting.wrapping_add(4)
    }
}

/// [`lock_pick_menu_do_click`]'s fraction of the lock level's skill range the player has:
/// `(skill - needed) / (2 * range)`, kept within 0..1, stored as a float.
fn skill_fraction(e: &mut Engine, base: u32) -> u32 {
    let level = e.mem.u32(base + LOCK_LEVEL);
    let needed_at = SKILL_FOR_LEVEL.wrapping_add(level.wrapping_mul(4));
    let range = e
        .mem
        .i32(needed_at.wrapping_add(4))
        .wrapping_sub(e.mem.i32(needed_at));
    let have = e
        .mem
        .i32(base + LOCKPICK_SKILL)
        .wrapping_sub(e.mem.i32(needed_at));
    let range = f64::from(range);
    let doubled = x87_add(range, range);
    let quotient = x87_store32(x87_div(f64::from(have), doubled));
    // `0040ebd0` (in place): the smaller of two floats, `b` for a NaN.
    let low = float_min(x87_quiet_bits(quotient), 1.0f32.to_bits());
    let low = x87_store32(low);
    let fraction = e.call(FLOAT_MAX, &args![low, 0.0f32.to_bits()]).f64();
    x87_store32(fraction)
}

/// `0040ebd0`: the smaller of two floats (`a` when `b > a`, else `b`, also when either is NaN).
fn float_min(a: u32, b: u32) -> f64 {
    let (a, b) = (x87_load32(a), x87_load32(b));
    if b > a {
        a
    } else {
        b
    }
}

/// Adds the click's share to the two sweet-spot settings of the lock level (`low` table:
/// `step * (1 - fraction)`, `high` table: `step * fraction`, each truncated and added to the
/// setting's value).
fn widen_settings(e: &mut Engine, base: u32, low: u32, high: u32, step: i32, fraction: u32) {
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(low.wrapping_add(level.wrapping_mul(4)));
    let value = setting_value(e, setting);
    let rest = x87_sub(1.0, x87_load32(fraction));
    let share = ftol(e, x87_mul(f64::from(step), rest));
    let total = share.wrapping_add(e.mem.i32(value));
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(low.wrapping_add(level.wrapping_mul(4)));
    e.call(SETTING_SET_INT, &args![setting, total]);
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(high.wrapping_add(level.wrapping_mul(4)));
    let value = setting_value(e, setting);
    let share = ftol(e, x87_mul(f64::from(step), x87_m32(fraction)));
    let total = share.wrapping_add(e.mem.i32(value));
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(high.wrapping_add(level.wrapping_mul(4)));
    e.call(SETTING_SET_INT, &args![setting, total]);
}

/// Shows a sweet-spot width as text `0xfc4` of the tile at `tile_field`.
fn show_width(e: &mut Engine, text: Ptr, tile_field: u32, width: u32) {
    e.call(STRING_FORMAT, &args![text, INTEGER_FORMAT, width]);
    // `00559450` (in place): the string's characters.
    let shown = e.mem.u32(text.addr());
    let tile = e.mem.u32(tile_field);
    e.call(TILE_SET_STRING, &args![tile, 0xfc4u32, shown, 1u32]);
}

// Typed from 00790330
/// `LockPickMenu::DoClick` (engine map), the sweet-spot tuning and force buttons. 3 and 5
/// (wider, narrower by 5): the width `011da208` and half the step on `iTotalSweetSpotRadius`,
/// the width shown on tile 4, the level's first two width settings shared out by the skill
/// fraction, and the six spot children (ids 0x11 to 0x16 of tile 14) widened (`0xfb1`) and moved
/// back by half the step (`0xfa1`). 6 and 8: the same on `011da20c`, the whole step on the
/// radius, tile 7 and the other two settings; children 1 to 5 by `i * 2 * step / 5` and
/// `i * step / 5`. 9 (force): entry point 0x20 on a stack float; a roll of 100 below the force
/// chance opens the lock; else without a target and a zero entry value the broken text is shown
/// and the state is 6; else the target's lock gets one more try, the force-fail message is shown
/// and the menu closes. 10 closes the menu.
pub fn lock_pick_menu_do_click(e: &mut Engine, this: Ptr, id: u32, _tile: u32) {
    let base = this.addr();
    match id {
        3 | 5 => {
            let fraction = skill_fraction(e, base);
            let sign = if id != 5 { 1 } else { -1 };
            let step = sign * SWEET_SPOT_STEP;
            e.with_stack(8, |e, text| {
                let text = text.addr();
                // `004037b0` (in place): the empty string's three stores.
                in_place::empty_string(e, text);
                let width = e.mem.i32(SWEET_SPOT_WIDTH_A).wrapping_add(step);
                e.mem.set_u32(SWEET_SPOT_WIDTH_A, width as u32);
                let radius = (step / 2).wrapping_add(e.mem.i32(base + SWEET_SPOT_RADIUS));
                e.mem.set_u32(base + SWEET_SPOT_RADIUS, radius as u32);
                let width = e.mem.u32(SWEET_SPOT_WIDTH_A);
                show_width(e, Ptr::new(text), base + TILES + 4 * 4, width);
                widen_settings(e, base, SPOT_TABLE_A_LOW, SPOT_TABLE_A_HIGH, step, fraction);
                for index in 0..6u32 {
                    let parent = e.mem.u32(base + TILES + 4 * 14);
                    let child = e
                        .call(TILE_GET_CHILD_BY_ID, &args![parent, index + 0x11])
                        .u32();
                    let value = f64::from(get_float(e, child, 0xfb1));
                    let wider = x87_store32(x87_add(value, f64::from(step)));
                    set_float(e, child, 0xfb1, wider);
                    let value = f64::from(get_float(e, child, 0xfa1));
                    let moved = x87_store32(x87_sub(value, f64::from(step / 2)));
                    set_float(e, child, 0xfa1, moved);
                }
                e.call(STRING_DESTROY, &args![text]);
            });
        }
        6 | 8 => {
            let fraction = skill_fraction(e, base);
            let sign = if id != 8 { 1 } else { -1 };
            let step = sign * SWEET_SPOT_STEP;
            e.with_stack(8, |e, text| {
                let text = text.addr();
                in_place::empty_string(e, text);
                let width = e.mem.i32(SWEET_SPOT_WIDTH_B).wrapping_add(step);
                e.mem.set_u32(SWEET_SPOT_WIDTH_B, width as u32);
                let radius = e.mem.i32(base + SWEET_SPOT_RADIUS).wrapping_add(step);
                e.mem.set_u32(base + SWEET_SPOT_RADIUS, radius as u32);
                let width = e.mem.u32(SWEET_SPOT_WIDTH_B);
                show_width(e, Ptr::new(text), base + TILES + 4 * 7, width);
                widen_settings(e, base, SPOT_TABLE_B_LOW, SPOT_TABLE_B_HIGH, step, fraction);
                let two: f64 = e.global(SPOT_SCALE);
                let five: f64 = e.global(SPOT_STEPS);
                for index in 1..6i32 {
                    let parent = e.mem.u32(base + TILES + 4 * 14);
                    let child = e
                        .call(TILE_GET_CHILD_BY_ID, &args![parent, (index + 0x11) as u32])
                        .u32();
                    let value = f64::from(get_float(e, child, 0xfb1));
                    let scaled = x87_mul(x87_mul(f64::from(index), two), f64::from(step));
                    let wider = x87_store32(x87_add(value, x87_div(scaled, five)));
                    set_float(e, child, 0xfb1, wider);
                    let value = f64::from(get_float(e, child, 0xfa1));
                    let shift = x87_div(f64::from(index.wrapping_mul(step)), five);
                    let moved = x87_store32(x87_sub(value, shift));
                    set_float(e, child, 0xfa1, moved);
                }
                e.call(STRING_DESTROY, &args![text]);
            });
        }
        9 => lock_pick_menu_force(e, base),
        10 => typed_call!(super::FAMILY, 0x0078_e0d0, fn_0078e0d0(e)),
        _ => {}
    }
}

/// [`lock_pick_menu_do_click`]'s force button (id 9).
fn lock_pick_menu_force(e: &mut Engine, base: u32) {
    e.with_stack(4, |e, chance| {
        let chance = chance.addr();
        e.mem.set_u32(chance, 0.0f32.to_bits());
        let player = e.global::<u32>(PLAYER);
        e.call(HANDLE_ENTRY_POINT, &args![0x20u32, player, chance]);
        let generator = e.call(RANDOM_GENERATOR, &args![]).u32();
        let roll = e.call(RANDOM_UNSIGNED, &args![generator, 100u32]).u32();
        let level = e.mem.u32(base + LOCK_LEVEL);
        let needed = e
            .mem
            .u32(SKILL_FOR_LEVEL.wrapping_add(level.wrapping_mul(4)));
        let values = e.global::<u32>(PLAYER).wrapping_add(0xa4);
        let skill = e
            .call(
                GET_CLAMPED_ACTOR_VALUE,
                &args![values, LOCKPICK_ACTOR_VALUE],
            )
            .u32();
        let force = e.call(GET_FORCE_LOCK_CHANCE, &args![skill, needed]).u32();
        if roll < force {
            e.mem.set_u8(base + FORCE_LOCK_SUCCESS, 1);
            let angle = x87_quiet_bits(e.mem.u32(FORCE_LOCK_ANGLE));
            e.mem.set_u32(base + MAX_LOCK_ANGLE, angle);
            e.mem.set_u32(base + LOCK_STATE, 3);
            return;
        }
        let zero: f64 = e.global(ZERO_DOUBLE);
        if e.mem.u32(base + LOCK_TARGET) == 0 && x87_m32(e.mem.u32(chance)) == zero {
            let tile = e.mem.u32(base + TILES + 4 * 11);
            e.call(
                TILE_SET_STRING,
                &args![tile, 0xfc4u32, LOCK_BROKEN_TEXT, 1u32],
            );
            let tile = e.mem.u32(base + TILES + 4 * 11);
            e.call(TILE_SET_VALUE, &args![tile, 0xfa3u32, 1u32]);
            e.mem.set_u32(base + LOCK_STATE, 6);
            return;
        }
        let target = e.mem.u32(base + LOCK_TARGET);
        // The seam at this call (`0x00790461`, ADR-0016): the script extender's OnLockBroken.
        e.site(0x0079_0461, &[target]);
        let lock = e.call(GET_LOCK, &args![target]).u32();
        let tries = e.mem.u32(lock + 0xc).wrapping_add(1);
        e.mem.set_u32(lock + 0xc, tries);
        let target = e.mem.u32(base + LOCK_TARGET);
        e.call(ADD_LOCK_CHANGE, &args![target]);
        let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
        let text = in_place::setting_text(e, FORCE_FAIL_SETTING);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, FORCE_FAIL_ICON, FORCE_FAIL_SOUND, seconds, 0u32],
        );
        typed_call!(super::FAMILY, 0x0078_e0d0, fn_0078e0d0(e));
    });
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0078_d930, lock_pick_menu_lock_pick_menu(Ptr) -> Ptr),
        entry!(0x0078_da90, lock_pick_menu_get_class(Ptr) -> u32),
        entry!(0x0078_daa0, lock_pick_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0078_dad0,
            lock_pick_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0078_e080, fn_0078e080() -> u32),
        entry!(0x0078_e090, fn_0078e090(Ptr) -> bool),
        entry!(0x0078_e0d0, fn_0078e0d0()),
        entry!(0x0078_e0f0, fn_0078e0f0(Ptr)),
        entry!(0x0079_0290, fn_00790290() -> u32),
        entry!(0x0079_02b0, lock_pick_menu_do_enter(Ptr, u32, u32)),
        entry!(0x0079_02f0, lock_pick_menu_do_leave(Ptr, u32, u32)),
        entry!(0x0079_0330, lock_pick_menu_do_click(Ptr, u32, u32)),
        entry!(0x0079_0df0, lock_pick_menu_rotate_lockpick_model(Ptr, u32)),
        entry!(0x0079_0f40, lock_pick_menu_rotate_lock(Ptr, u32)),
        entry!(0x0079_1540, fn_00791540(Ptr, u32) -> bool),
    ]
}
