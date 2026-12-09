//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the weapon scope overlay's commands: the
//! scope model the interface shows (`SetWeaponScopeUIModel`: a weapon's scope model, or a mesh by
//! its path), whether it is shown (`ToggleWeaponScopeUIModel`) and its removal
//! (`ClearWeaponScopeUIModel`). They call the game's own interface functions and keep no state.

use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_WEAPON_SCOPE_UI_MODEL, set_weapon_scope_ui_model, None),
    (TOGGLE_WEAPON_SCOPE_UI_MODEL, toggle_weapon_scope_ui_model, None),
    (CLEAR_WEAPON_SCOPE_UI_MODEL, clear_weapon_scope_ui_model, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_WEAPON_SCOPE_UI_MODEL: u32 = 0x3264;
pub(crate) const TOGGLE_WEAPON_SCOPE_UI_MODEL: u32 = 0x3265;
pub(crate) const CLEAR_WEAPON_SCOPE_UI_MODEL: u32 = 0x3266;

/// `MAX_PATH`: the path buffer.
const MAX_PATH: usize = 260;
/// `Interface::InitGunScope` (`00709C20`, `cdecl`: the `TESModel`), `SetGunScopeVisible`
/// (`00709C40`, `cdecl`: a `bool`, read as its byte) and `ClearGunScope` (`00709CA0`, `cdecl`).
const INIT_GUN_SCOPE: u32 = 0x0070_9c20;
const SET_GUN_SCOPE_VISIBLE: u32 = 0x0070_9c40;
const CLEAR_GUN_SCOPE: u32 = 0x0070_9ca0;
/// `TESForm::typeID` (+4) of a weapon (`TESObjectWEAP`) and the weapon's `kScope` (+0x1E8, a
/// `TESModel`).
const FORM_TYPE: u32 = 4;
const WEAPON_TYPE_ID: u8 = 0x28;
const WEAPON_SCOPE: u32 = 0x1e8;
/// `FileFinder::GetSingleton` (the pointer at `011F81DC`) and `FileFinder::Exist` (`00AFE0D0`,
/// `thiscall`: the name, the file path, the look-in flags, the archive type; a `bool`), with
/// `SKIP_NONE` and `ARCHIVE_TYPE_MESHES`.
const FILE_FINDER: u32 = 0x011f_81dc;
const FILE_FINDER_EXIST: u32 = 0x00af_e0d0;
const SKIP_NONE: u32 = 0;
const ARCHIVE_TYPE_MESHES: u32 = 1;
/// A `TESModel`'s size (0x18), its constructor (`00488F50`) and destructor (`00489070`), both
/// `thiscall`, and its `SetModel` (vtable +0x18, the path).
const MODEL_SIZE: u32 = 0x18;
const MODEL_CONSTRUCT: u32 = 0x0048_8f50;
const MODEL_DESTRUCT: u32 = 0x0048_9070;
const SET_MODEL: u32 = 0x18;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/FileFinder.cpp:
// FileFinder::Locate.
/// The file at the guest text `name` found as a mesh (loose or in an archive): the finder's
/// `Exist`; false with no finder.
fn locate_mesh(e: &mut Engine, name: u32) -> bool {
    let finder = e.mem.u32(FILE_FINDER);
    finder != 0
        && e.call(
            FILE_FINDER_EXIST,
            &args![finder, name, 0u32, SKIP_NONE, ARCHIVE_TYPE_MESHES],
        )
        .bool()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetWeaponScopeUIModel_Execute.
/// With the path and the optional form read: a weapon's scope model (`kScope`) given to
/// `InitGunScope`, the path ignored and the result left alone. Else a non-empty path the file
/// finder finds as a mesh: a `TESModel` made on the stack with that path (`SetModel`) given to
/// `InitGunScope`, then destroyed; the result 1. Anything else, or a failed read, does nothing
/// and leaves the result alone.
fn set_weapon_scope_ui_model(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "SetWeaponScopeUIModel");
    let form = read.form(1);
    if !read.ok {
        return handled(true);
    }
    if form != 0 && e.mem.u8(form + FORM_TYPE) == WEAPON_TYPE_ID {
        e.call(INIT_GUN_SCOPE, &args![form + WEAPON_SCOPE]);
    } else if !path.is_empty() {
        let size = (path.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, text| {
            let text = text.addr();
            e.mem.write(text, &path);
            e.mem.set_u8(text + path.len() as u32, 0);
            if !locate_mesh(e, text) {
                return;
            }
            e.with_stack(MODEL_SIZE, |e, model| {
                let model = model.addr();
                e.call(MODEL_CONSTRUCT, &args![model]);
                e.vcall(model, SET_MODEL, &args![text]);
                e.call(INIT_GUN_SCOPE, &args![model]);
                e.call(MODEL_DESTRUCT, &args![model]);
            });
            a.set_result(e, 1.0);
        });
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_ToggleWeaponScopeUIModel_Execute.
/// With the integer read, the scope overlay shown for any value but 0 and hidden for 0
/// (`SetGunScopeVisible` takes the `BOOL` as a `bool`); the result 1. A failed read does nothing
/// and leaves the result alone.
fn toggle_weapon_scope_ui_model(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let visible = read.int(0, 0);
    if read.ok {
        e.call(SET_GUN_SCOPE_VISIBLE, &args![u32::from(visible != 0)]);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_ClearWeaponScopeUIModel_Execute.
/// The scope overlay hidden (`SetGunScopeVisible(false)`), then cleared (`ClearGunScope`); the
/// result left alone.
fn clear_weapon_scope_ui_model(e: &mut Engine, _: &[u32]) -> Ret {
    e.call(SET_GUN_SCOPE_VISIBLE, &args![0u32]);
    e.call(CLEAR_GUN_SCOPE, &args![]);
    handled(true)
}

#[cfg(test)]
#[path = "scope_tests.rs"]
mod tests;
