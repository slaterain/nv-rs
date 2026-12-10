//! The lock picking menu unit (the Xbox PDB's `fallout/interface/menus/lockpickmenu` source):
//! its class, tile attaching, deleting destructor and destructor, the all-tiles check, the
//! closing state, the tutorial's message id, `DoEnter` and the controls-pressed test. The
//! translation is engine-fallout-interface's `lockpickmenu.rs`, which these functions replace at
//! the same addresses.
//!
//! **Native.** The open menu, the lock model, the player and the controls object are read and
//! written in place, and so is the root tile the interface manager holds at `+0x28`.
//!
//! **Floats.** The main thread's precision: plain `f32`; this file has no x87 arithmetic of its
//! own yet.

use super::interface_cpp::in_place;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `LockPickMenu`'s class id (`GetClass`, `0078e080`).
const LOCK_PICK_MENU_CLASS: u32 = 0x3f6;
/// `LockPickMenu`'s vtable (RTTI `.?AVLockPickMenu@@`).
const LOCK_PICK_MENU_VTABLE: u32 = 0x0107_439c;
/// `LockPickMenu::pMe` (by its use): the open menu.
const LOCK_PICK_MENU_ME: u32 = 0x011d_a204;
/// `spLockModel` and `sp3DCamera` (Xbox PDB statics, matched by use).
const LOCK_MODEL: u32 = 0x011d_a24c;
const CAMERA: u32 = 0x011d_a224;
/// Offsets in `LockPickMenu` (Xbox PDB names, PC offsets).
const LOCK_STATE: u32 = 0x28;
const TILES: u32 = 0x2c;

// Callees outside this unit.
const FREE: u32 = 0x0040_1030;
const SCENE_ROOT: u32 = 0x0045_0b80;
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;
/// thiscall on a node: removes its lights (`00572160`).
const NODE_CLEAN_UP_572160: u32 = 0x0057_2160;
/// thiscall on the scene root (`00b5d180`).
const SCENE_ROOT_B5D180: u32 = 0x00b5_d180;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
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

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
fn set_float(e: &mut Engine, tile: u32, trait_id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id, f32::from_bits(bits), 1)
    );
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

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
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
        entry!(0x0079_1540, fn_00791540(Ptr, u32) -> bool),
    ]
}
