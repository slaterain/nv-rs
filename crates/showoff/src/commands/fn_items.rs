//! `SHOWOFF-NVSE/functions/SO_fn_Items.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built so
//! far: an actor's equipped weapon and its type (`GetEquippedWeapon`, `GetEquippedWeaponType`),
//! an ingestible's consume sound (`GetIngestibleConsumeSound`), whether an item can have health
//! (`GetItemCanHaveHealth`), and an item's own icon on the hotkey wheel
//! (`SetItemHotkeyIconPath`, with its hook from `SHOWOFF-NVSE/MiscHooks.cpp`).
//!
//! Where ShowOff reads through a null pointer (a game crash) the port does nothing:
//! `GetEquippedWeaponType`'s eval with no reference answers 0; `GetEquippedWeapon` with no
//! reference, a reference that is no actor (ShowOff reads past it as an actor's process), or no
//! fists weapon leaves the result as it is.
//!
//! The hotkey icons (`g_hotkeyIconOverrides`, [`crate::ShowOff::hotkey_icons`]) last for the run,
//! as ShowOff's map does for the process: no load, new game or co-save changes them.

use super::Handlers;
use crate::game::{HEAP_ALLOCATE, HEAP_FREE, MEMORY_MANAGER};
use crate::{game, ShowOff};
use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use nvse::commands::{dynamic_cast, rtti, Read};
use nvse::expr::Eval;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_EQUIPPED_WEAPON_TYPE, Some(get_equipped_weapon_type), Some(get_equipped_weapon_type_eval)),
    (GET_INGESTIBLE_CONSUME_SOUND, Some(get_ingestible_consume_sound), None),
    (GET_ITEM_CAN_HAVE_HEALTH, Some(get_item_can_have_health), Some(get_item_can_have_health_eval)),
    (GET_EQUIPPED_WEAPON, Some(get_equipped_weapon), None),
    (SET_ITEM_HOTKEY_ICON_PATH, Some(set_item_hotkey_icon_path), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_EQUIPPED_WEAPON_TYPE: u32 = 0x3ccc;
pub(crate) const GET_INGESTIBLE_CONSUME_SOUND: u32 = 0x3cfb;
pub(crate) const GET_ITEM_CAN_HAVE_HEALTH: u32 = 0x3d04;
pub(crate) const GET_EQUIPPED_WEAPON: u32 = 0x3d31;
pub(crate) const SET_ITEM_HOTKEY_ICON_PATH: u32 = 0x3d4d;

/// `TESObjectWEAP::eWeaponType` (+0xF4) and `AlchemyItem::consumeSound` (+0xC8), as ShowOff's
/// headers place them.
const WEAPON_TYPE: u32 = 0xf4;
const CONSUME_SOUND: u32 = 0xc8;
// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetItemCanHaveHealth_Eval.
/// 1 when the form given (a reference's base form), or without one the calling reference's base
/// form, is an item (`TESForm::IsItem`) with health data (a `TESHealthForm`: a weapon or an
/// armour); else 0. A destructible object's own health is not counted, as ShowOff notes.
fn item_can_have_health(e: &mut Engine, this_obj: u32, form: u32) -> f64 {
    let base = game::try_extract_base_form(e, form, this_obj);
    let health = base != 0
        && game::is_item(e, base)
        && dynamic_cast(e, base, rtti::TES_FORM, rtti::TES_HEALTH_FORM) != 0;
    f64::from(u8::from(health))
}

fn get_item_can_have_health_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = item_can_have_health(e, a.this_obj, a.arg1);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetItemCanHaveHealth_Execute.
/// The optional form read, then the eval's answer; a failed read answers 0.
fn get_item_can_have_health(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let v = item_can_have_health(e, a.this_obj, read.form(0));
        a.set_result(e, v);
    }
    handled(true)
}

/// `g_fistsWeapon`: the word ShowOff caches at the deferred start, the default form 0x1F4 the
/// exe's `TESDataHandler::GenerateDefaultObjects` (0046a370) makes and stores once, before it.
const FISTS_WEAPON: u32 = 0x011c_a278;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetEquippedWeaponType_Eval.
/// The type of an actor's equipped weapon; 0 for no reference, not an actor, or no weapon.
fn equipped_weapon_type(e: &mut Engine, this_obj: u32) -> f64 {
    if this_obj == 0 || !game::is_actor(e, this_obj) {
        return 0.0;
    }
    let weapon = game::equipped_weapon(e, this_obj);
    if weapon == 0 {
        return 0.0;
    }
    f64::from(e.mem.u8(weapon + WEAPON_TYPE))
}

fn get_equipped_weapon_type_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = equipped_weapon_type(e, a.this_obj);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetEquippedWeaponType_Execute.
fn get_equipped_weapon_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let v = equipped_weapon_type(e, a.this_obj);
    a.set_result(e, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetIngestibleConsumeSound_Execute.
/// The consume sound of the ingestible given (a reference's base form) or the calling
/// reference's base form; 0 for a failed read, no form, not an ingestible or no sound.
fn get_ingestible_consume_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let form = game::try_extract_base_form(e, read.form(0), a.this_obj);
    if form == 0 {
        return handled(true);
    }
    let ingestible = dynamic_cast(e, form, rtti::TES_FORM, game::RTTI_ALCHEMY_ITEM);
    if ingestible != 0 {
        let sound = e.mem.u32(ingestible + CONSUME_SOUND);
        if sound != 0 {
            let id = game::form_id(e, sound);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_GetEquippedWeapon_Execute.
/// The calling actor's equipped weapon, the fists without one (the result is not cleared first).
fn get_equipped_weapon(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 || !game::is_actor(e, a.this_obj) {
        return handled(true);
    }
    let mut weapon = game::equipped_weapon(e, a.this_obj);
    if weapon == 0 {
        weapon = e.mem.u32(FISTS_WEAPON);
    }
    if weapon != 0 {
        let id = game::form_id(e, weapon);
        a.set_form_result(e, id);
    }
    handled(true)
}


// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Items.h:
// Cmd_SetItemHotkeyIconPath_Execute.
/// Its arguments read by xNVSE's expression evaluator: an item (a form whose type is an inventory
/// item's) gets the path (up to its first zero byte) as its own icon on the hotkey wheel; an
/// empty path removes the item's own. Anything else, or arguments that do not read (or fewer
/// than two, where ShowOff reads past them), does nothing. The result is not written.
fn set_item_hotkey_icon_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let mut ev = Eval::new(e, &a);
    nvse::expr::with_evaluator(e, |e| {
        let Some(toks) = ev.extract_args(e) else {
            return;
        };
        let [item, path, ..] = toks.as_slice() else {
            return;
        };
        let item = ev.get_form(e, item);
        if item == 0 || !game::is_item(e, item) {
            return;
        }
        let mut path = ev.get_string(e, path);
        if let Some(end) = path.iter().position(|&b| b == 0) {
            path.truncate(end);
        }
        let id = game::form_id(e, item);
        set_icon(e, id, &path);
    });
    nvse::expr::report(e, &ev);
    handled(true)
}

/// The item's own icon path set (in a block of the game's heap, as ShowOff's string holds it) or,
/// empty, removed; a path it replaces is freed.
fn set_icon(e: &mut Engine, id: u32, path: &[u8]) {
    let old = if path.is_empty() {
        e.ext::<ShowOff>().hotkey_icons.remove(&id)
    } else {
        let at = e
            .call(HEAP_ALLOCATE, &args![MEMORY_MANAGER, path.len() as u32 + 1])
            .u32();
        e.mem.write(at, path);
        e.mem.set_u8(at + path.len() as u32, 0);
        e.ext::<ShowOff>().hotkey_icons.insert(id, at)
    };
    if let Some(old) = old {
        e.call(HEAP_FREE, &args![MEMORY_MANAGER, old]);
    }
}

/// The hook's seams: the two icon calls of `HUDMainMenu::UpdateHotkeysWheel` (0077da60), the
/// gamepad wheel's highlighted item (`0x77DCE0`) and a pressed hotkey's (`0x77DFD4`).
const HOTKEY_ICON_SITES: [SiteSlot; 2] = [
    SiteSlot::new(Owner::ShowOff, 0x0077_dce0),
    SiteSlot::new(Owner::ShowOff, 0x0077_dfd4),
];

/// `ContChangesEntry::type` (+8): the entry's item.
const ENTRY_ITEM: u32 = 8;

/// The hook in (`SetItemHotkeyIconPath::WriteHooks`, written as ShowOff loads): with ShowOff
/// answering "installed".
pub fn install_hooks(e: &mut Engine) {
    for slot in HOTKEY_ICON_SITES {
        e.on_site(slot, hotkey_icon_site);
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/MiscHooks.cpp:
// SetItemHotkeyIconPath::ContChangesEntry_GetImageFilename_Hook.
/// The hotkey wheel's icon of an inventory entry (the entry, the owner): an item with its own
/// icon path answers it; otherwise (no item, none set) the exe's `004be200` runs.
fn hotkey_icon_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let item = e.mem.u32(a[0] + ENTRY_ITEM);
    if item == 0 {
        return None;
    }
    let id = game::form_id(e, item);
    e.ext::<ShowOff>().hotkey_icons.get(&id).copied()
}

#[cfg(test)]
#[path = "fn_items_tests.rs"]
mod tests;
