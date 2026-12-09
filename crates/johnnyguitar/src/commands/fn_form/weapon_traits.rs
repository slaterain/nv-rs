//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the weapon and armor getters and setters
//! built beside the form setters: a weapon's calculated damage per second
//! (`GetCalculatedWeaponDPS`), first-person static (`GetWeapon1stPersonModel`), VATS traits
//! (`GetWeaponVATSTraitNumeric`, `SetWeaponVATSTraitNumeric`), world model path
//! (`GetWeaponWorldModelPath`), scope model (`RemoveScopeModelPath`) and texture swaps
//! (`GetWeaponAltTextures`, `SetWeaponAltTexture`, `GetArmorAltTextures`, `GetAltTexturesEx`).
//!
//! The private items of the parent module (`fn_form`: the vtables, the model offsets, the
//! armor model lookup) are used as they are.

use super::{
    armor_model, is_type, SET_MODEL, TEXTURE_INDEX, TEXTURE_LIST, VTBL_ARMOR, VTBL_WEAPON,
    WEAPON_1ST_PERSON_MOD_OBJECTS, WEAPON_1ST_PERSON_OBJECT, WEAPON_WORLD_MODEL,
};
use crate::commands::{
    append_element, assign_array_result, console_echo, create_array, create_map, Element, Handlers,
};
use engine_core::prelude::*;
use engine_core::units::platform::MEMORY_MANAGER;
use nvse::commands::string::assign_to_string_var;
use nvse::commands::Read;
use nvse::vars::{self, Key, Value};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_CALCULATED_WEAPON_DPS, get_calculated_weapon_dps, None),
    (GET_WEAPON_1ST_PERSON_MODEL, get_weapon_1st_person_model, None),
    (GET_WEAPON_VATS_TRAIT_NUMERIC, get_weapon_vats_trait_numeric, None),
    (SET_WEAPON_VATS_TRAIT_NUMERIC, set_weapon_vats_trait_numeric, None),
    (GET_WEAPON_WORLD_MODEL_PATH, get_weapon_world_model_path, None),
    (GET_ARMOR_ALT_TEXTURES, get_armor_alt_textures, None),
    (GET_WEAPON_ALT_TEXTURES, get_weapon_alt_textures, None),
    (REMOVE_SCOPE_MODEL_PATH, remove_scope_model_path, None),
    (SET_WEAPON_ALT_TEXTURE, set_weapon_alt_texture, None),
    (GET_ALT_TEXTURES_EX, get_alt_textures_ex, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_CALCULATED_WEAPON_DPS: u32 = 0x310a;
pub(crate) const GET_WEAPON_1ST_PERSON_MODEL: u32 = 0x311e;
pub(crate) const GET_WEAPON_VATS_TRAIT_NUMERIC: u32 = 0x3169;
pub(crate) const SET_WEAPON_VATS_TRAIT_NUMERIC: u32 = 0x316a;
pub(crate) const GET_WEAPON_WORLD_MODEL_PATH: u32 = 0x3191;
pub(crate) const GET_ARMOR_ALT_TEXTURES: u32 = 0x31b0;
pub(crate) const GET_WEAPON_ALT_TEXTURES: u32 = 0x31b6;
pub(crate) const REMOVE_SCOPE_MODEL_PATH: u32 = 0x31d0;
pub(crate) const SET_WEAPON_ALT_TEXTURE: u32 = 0x31da;
pub(crate) const GET_ALT_TEXTURES_EX: u32 = 0x3209;

/// `TESForm::refID` (+0xC), `TESForm::typeID` (+4) of a weapon (`kFormType_TESObjectWEAP`), a
/// reference's base (+0x20) and the vtable of `BGSTextureSet` (`kVtbl_BGSTextureSet`).
const FORM_ID: u32 = 0xc;
const FORM_TYPE: u32 = 4;
const WEAPON_TYPE_ID: u8 = 0x28;
const REF_BASE: u32 = 0x20;
const VTBL_TEXTURE_SET: u32 = 0x0103_3d1c;

/// `TESObjectWEAP` (`nvse/GameForms.h`): `textureSwap` (+0x3C, a `TESModelTextureSwap`), `ammo`
/// (+0xA8, the `BGSAmmoForm`'s form), `weaponFlags1` (+0x100, bit 2 `HasScope`), `kScope`
/// (+0x1E8, a `TESModel`), the three VATS floats (+0x374, +0x378, +0x37C) and the two flag
/// bytes (+0x380 `isSilent`, +0x381 `modRequired`).
const WEAPON_TEXTURE_SWAP: u32 = 0x3c;
const WEAPON_AMMO: u32 = 0xa8;
const WEAPON_FLAGS1: u32 = 0x100;
const WEAPON_HAS_SCOPE: u8 = 4;
const WEAPON_SCOPE: u32 = 0x1e8;
const WEAPON_VATS_SKILL: u32 = 0x374;
const WEAPON_VATS_DAM_MULT: u32 = 0x378;
const WEAPON_VATS_AP: u32 = 0x37c;
const WEAPON_IS_SILENT: u32 = 0x380;
const WEAPON_MOD_REQUIRED: u32 = 0x381;

/// `TESModel::strModel` (+4, a `BSString`: the text pointer first).
const MODEL_PATH: u32 = 4;
/// `BGSListForm`'s type byte and its list's head node (+0x18, in place: the item first).
const LIST_FORM_TYPE: u8 = 0x55;
const LIST_HEAD: u32 = 0x18;
/// `TESModelTextureSwap::Texture` (0x88 bytes: the texture set, the index, an 0x80-byte name)
/// and a list node (the item, then the next node).
const TEXTURE_SIZE: u32 = 0x88;
const TEXTURE_SET: u32 = 0;
const TEXTURE_NAME: u32 = 8;
const NODE_SIZE: u32 = 8;
/// `MemoryManager::Allocate` (`00AA3E40`, `thiscall` on the manager: the size), which
/// `BSMemory::malloc` calls.
const ALLOCATE: u32 = 0x00aa_3e40;

/// `ItemChange` (`pExtraLists` +0, `iNumber` +4, `pObject` +8) and its `GetItemHealth`
/// (`004BCDB0`, `thiscall`, the percentage flag; the float in `ST0`).
const ENTRY_ITEM: u32 = 8;
const ITEM_HEALTH: u32 = 0x004b_cdb0;
/// `TESObjectREFR::GetHealth` (`00568AD0`, `thiscall`, `ST0`).
const REF_HEALTH: u32 = 0x0056_8ad0;
/// `GetWeaponDPS` (`00645380`, `cdecl`, thirteen words, the float in `ST0`).
const GET_WEAPON_DPS: u32 = 0x0064_5380;
/// `PlayerCharacter::GetSingleton` (the pointer at `011DEA3C`), `avOwner` (+0xA4), `baseProcess`
/// (+0x68) and its `weaponInfo` (+0x114) and `ammoInfo` (+0x118).
const THE_PLAYER: u32 = 0x011d_ea3c;
const AV_OWNER: u32 = 0xa4;
const BASE_PROCESS: u32 = 0x68;
const PROCESS_WEAPON_INFO: u32 = 0x114;
const PROCESS_AMMO_INFO: u32 = 0x118;

fn form_id(e: &Engine, form: u32) -> u32 {
    e.mem.u32(form + FORM_ID)
}

/// `IS_ID(form, TESObjectWEAP)`: the form's type byte.
fn is_weapon_id(e: &Engine, form: u32) -> bool {
    e.mem.u8(form + FORM_TYPE) == WEAPON_TYPE_ID
}

/// The model's texture swaps in list order, each node's item when it has one
/// (`do { if (iter->data) ... } while (iter = iter->next)` from the head node, which lives in the
/// model).
fn swaps(e: &Engine, model: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut node = model + TEXTURE_LIST;
    while node != 0 {
        let swap = e.mem.u32(node);
        if swap != 0 {
            out.push(swap);
        }
        node = e.mem.u32(node + 4);
    }
    out
}

/// The text of a `TESModel`'s path, "" for none.
fn model_path(e: &Engine, model: u32) -> Vec<u8> {
    let at = e.mem.u32(model + MODEL_PATH);
    if at == 0 {
        Vec::new()
    } else {
        e.mem.cstr(at)
    }
}

/// The model's swaps with a texture set put into the array: appended (`packed`), or at the
/// swap's index.
fn fill_textures(e: &mut Engine, array: u32, model: u32, packed: bool) {
    for swap in swaps(e, model) {
        let set = e.mem.u32(swap + TEXTURE_SET);
        if set == 0 {
            continue;
        }
        if packed {
            append_element(e, array, Element::Form(set));
        } else {
            let key = f64::from(e.mem.u32(swap + TEXTURE_INDEX));
            let value = Value::Form(form_id(e, set));
            vars::set_element(e, array, &Key::Number(key), value);
        }
    }
}

/// The text in guest memory for an echo's `%s`.
fn echo_text(e: &mut Engine, format: &str, text: &[u8]) {
    let size = (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, at| {
        e.mem.write(at.addr(), text);
        e.mem.set_u8(at.addr() + text.len() as u32, 0);
        console_echo(e, format, &[at.addr()]);
    });
}

// ---- damage per second ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCalculatedWeaponDPS_Execute.
/// The weapon's damage per second as the game works it out for the player (`GetWeaponDPS`),
/// echoed `GetCalculatedWeaponDPS >> %f` in console mode; the result 0 when the read fails or
/// there is no weapon. The weapon is the argument (at full condition, with no extra data); else
/// the calling reference's: an inventory reference's item (with its extra data, the condition
/// from its entry's health) or the base of a reference in the world (its health), which must be
/// a weapon either way. The ammo is the one loaded when the weapon is the player's equipped one
/// and has no extra data, else the weapon's own (the first of a form list); the player's weapon
/// entry is taken away while the figure is worked out and put back after. JohnnyGuitar
/// dereferences the player's process and an inventory reference's entry unchecked; with none of
/// them the result stays 0 here.
fn get_calculated_weapon_dps(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let mut weapon = read.form(0);
    let mut condition = 1.0f32;
    let mut extra = 0;
    if weapon == 0 {
        if a.this_obj == 0 {
            return handled(true);
        }
        let id = form_id(e, a.this_obj);
        let data = if nvse::invref::for_ref_id(e, id) {
            nvse::invref::get(e, id).map(|r| r.data)
        } else {
            None
        };
        if let Some(data) = data {
            weapon = data.item;
            if !is_weapon_id(e, weapon) {
                return handled(true);
            }
            if data.xdata != 0 {
                if data.entry == 0 {
                    return handled(true);
                }
                condition = e.call(ITEM_HEALTH, &[data.entry, 1]).f64() as f32 / 100.0;
                extra = data.xdata;
            }
        } else {
            weapon = e.mem.u32(a.this_obj + REF_BASE);
            if !is_weapon_id(e, weapon) {
                return handled(true);
            }
            condition = e.call(REF_HEALTH, &[a.this_obj]).f64() as f32;
        }
    } else if !is_weapon_id(e, weapon) {
        return handled(true);
    }
    let player = e.mem.u32(THE_PLAYER);
    let process = e.mem.u32(player + BASE_PROCESS);
    if process == 0 {
        return handled(true);
    }
    let weapon_info = e.mem.u32(process + PROCESS_WEAPON_INFO);
    let mut ammo = 0;
    if extra == 0 && weapon_info != 0 && e.mem.u32(weapon_info + ENTRY_ITEM) == weapon {
        let ammo_info = e.mem.u32(process + PROCESS_AMMO_INFO);
        if ammo_info != 0 {
            ammo = e.mem.u32(ammo_info + ENTRY_ITEM);
        }
    }
    if ammo == 0 {
        ammo = e.mem.u32(weapon + WEAPON_AMMO);
        if ammo != 0 && e.mem.u8(ammo + FORM_TYPE) == LIST_FORM_TYPE {
            ammo = e.mem.u32(ammo + LIST_HEAD);
        }
    }
    e.mem.set_u32(process + PROCESS_WEAPON_INFO, 0);
    let dps = e
        .call(
            GET_WEAPON_DPS,
            &[
                player + AV_OWNER,
                weapon,
                condition.to_bits(),
                1,
                weapon_info,
                0,
                0,
                u32::MAX,
                0f32.to_bits(),
                0f32.to_bits(),
                0,
                0,
                ammo,
            ],
        )
        .f64() as f32;
    e.mem.set_u32(process + PROCESS_WEAPON_INFO, weapon_info);
    let dps = f64::from(dps);
    a.set_result(e, dps);
    console_echo(e, "GetCalculatedWeaponDPS >> %f", &args![dps]);
    handled(true)
}

// ---- first-person model ----

/// The weapon's field of first-person static `kind` (0 to 7, as `SetWeapon1stPersonModel` places
/// them: the object, then mod 1, 2, 12, 3, 13, 23, 123).
fn first_person_field(kind: i32) -> Option<u32> {
    let mod_object = |i: u32| Some(WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * i);
    match kind {
        0 => Some(WEAPON_1ST_PERSON_OBJECT),
        1 => mod_object(0),
        2 => mod_object(1),
        3 => mod_object(3),
        4 => mod_object(2),
        5 => mod_object(5),
        6 => mod_object(4),
        7 => mod_object(6),
        _ => None,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetWeapon1stPersonModel_Execute.
/// The form id of the weapon's first-person static (0 to 7, as `SetWeapon1stPersonModel` takes
/// them; 0 for none), written into the result's low word. JohnnyGuitar writes no result for a
/// failed read, a non-weapon or a type outside 0 to 7 (negative included): the result stays as
/// the caller had it.
fn get_weapon_1st_person_model(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (weapon, kind) = (read.form(0), read.int(1, u32::MAX) as i32);
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) && kind <= 7 {
        if let Some(field) = first_person_field(kind) {
            let stat = e.mem.u32(weapon + field);
            let id = if stat != 0 { form_id(e, stat) } else { 0 };
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

// ---- VATS traits ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetWeaponVATSTraitNumeric_Execute.
/// The weapon's VATS trait (1 skill, 2 damage multiplier, 3 action points: floats; 4 silent, 5
/// mod required: bytes) as the result, echoed `GetWeaponVATSTraitNumeric %d >> %f` in console
/// mode, also for another trait (result 0). Not a weapon: the result 0, no echo.
fn get_weapon_vats_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (weapon, which) = (read.form(0), read.int(1, 0));
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) {
        let value = match which {
            1 => f64::from(e.mem.f32(weapon + WEAPON_VATS_SKILL)),
            2 => f64::from(e.mem.f32(weapon + WEAPON_VATS_DAM_MULT)),
            3 => f64::from(e.mem.f32(weapon + WEAPON_VATS_AP)),
            4 => f64::from(e.mem.u8(weapon + WEAPON_IS_SILENT)),
            5 => f64::from(e.mem.u8(weapon + WEAPON_MOD_REQUIRED)),
            _ => 0.0,
        };
        a.set_result(e, value);
        console_echo(
            e,
            "GetWeaponVATSTraitNumeric %d >> %f",
            &args![which, value],
        );
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetWeaponVATSTraitNumeric_Execute.
/// The weapon's VATS trait set (1 to 3 to the float, 4 and 5 to 1 for a value above 0, else 0);
/// the result 1. Not a weapon or another trait: the result 0.
fn set_weapon_vats_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (weapon, which, value) = (read.form(0), read.int(1, 0), read.float(2, 0.0));
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) {
        let flag = u8::from(value > 0.0);
        match which {
            1 => e.mem.set_f32(weapon + WEAPON_VATS_SKILL, value),
            2 => e.mem.set_f32(weapon + WEAPON_VATS_DAM_MULT, value),
            3 => e.mem.set_f32(weapon + WEAPON_VATS_AP, value),
            4 => e.mem.set_u8(weapon + WEAPON_IS_SILENT, flag),
            5 => e.mem.set_u8(weapon + WEAPON_MOD_REQUIRED, flag),
            _ => return handled(true),
        }
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- models ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetWeaponWorldModelPath_Execute.
/// The weapon's world model path (`TESModel::GetModel`, read from the model's string) as the
/// string result, echoed `GetWeaponWorldModelPath >> %s` in console mode. A model without a path
/// answers "" (JohnnyGuitar hands its null on to `Assign` and the echo). Not a weapon: nothing
/// assigned, the result 0.
fn get_weapon_world_model_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let weapon = read.form(0);
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) {
        let path = model_path(e, weapon + WEAPON_WORLD_MODEL);
        assign_to_string_var(e, &a, &path);
        echo_text(e, "GetWeaponWorldModelPath >> %s", &path);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_RemoveScopeModelPath_Execute.
/// The scope model of a weapon with a scope (flags 1 bit 2) set to "" (its `SetModel`); the
/// result 1. Not a weapon or without a scope: the result 0.
fn remove_scope_model_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let weapon = read.form(0);
    if read.ok
        && weapon != 0
        && is_type(e, weapon, VTBL_WEAPON)
        && e.mem.u8(weapon + WEAPON_FLAGS1) & WEAPON_HAS_SCOPE != 0
    {
        e.with_stack(4, |e, at| {
            e.mem.set_u32(at.addr(), 0);
            e.vcall(weapon + WEAPON_SCOPE, SET_MODEL, &args![at]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- texture swaps ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetWeaponAltTextures_Execute.
/// An array of the texture sets of the weapon's model swaps (those that have one), in list
/// order; empty for a failed read or a non-weapon. The array's id is always the result.
fn get_weapon_alt_textures(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let array = create_array(e, a.script);
    assign_array_result(e, &a, array);
    let read = Read::of(e, &a);
    let weapon = read.form(0);
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) {
        fill_textures(e, array, weapon + WEAPON_TEXTURE_SWAP, true);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetArmorAltTextures_Execute.
/// An array of the texture sets of the swaps of the armor's model (1 to 4: male, female biped;
/// male, female world), as [`get_weapon_alt_textures`]; empty for a non-armor, and for another
/// model no array and the result 0 (5.28 returns before assigning it).
fn get_armor_alt_textures(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let array = create_array(e, a.script);
    let read = Read::of(e, &a);
    let (armor, which) = (read.form(0), read.int(1, 0));
    if read.ok && armor != 0 && is_type(e, armor, VTBL_ARMOR) {
        let Some(model) = armor_model(armor, which) else {
            return handled(true);
        };
        fill_textures(e, array, model, true);
    }
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetAltTexturesEx_Execute.
/// A map of swap index to texture set (the swaps that have one) of a weapon's model, or an
/// armor's model (1 to 4, as [`get_armor_alt_textures`]); empty for another form, and for another
/// model no map and the result 0. The map is made by number (xNVSE's `CreateMap` with no keys).
fn get_alt_textures_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let array = create_map(e, a.script);
    let read = Read::of(e, &a);
    let (form, which) = (read.form(0), read.int(1, 0));
    if read.ok && form != 0 {
        let model = if is_type(e, form, VTBL_ARMOR) {
            let Some(model) = armor_model(form, which) else {
                return handled(true);
            };
            Some(model)
        } else if is_type(e, form, VTBL_WEAPON) {
            Some(form + WEAPON_TEXTURE_SWAP)
        } else {
            None
        };
        if let Some(model) = model {
            fill_textures(e, array, model, false);
        }
    }
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetWeaponAltTexture_Execute.
/// The texture set of the weapon's model swap of that index set to the texture set, or a new
/// swap of it appended to the model's list (`tList::Append`: into the head node when it is
/// empty, else a new node at the end); the result 1. Not a weapon, not a texture set (or none):
/// the result 0.
fn set_weapon_alt_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (weapon, index, set) = (read.form(0), read.int(1, u32::MAX), read.form(2));
    if !(read.ok
        && weapon != 0
        && is_type(e, weapon, VTBL_WEAPON)
        && set != 0
        && is_type(e, set, VTBL_TEXTURE_SET))
    {
        return handled(true);
    }
    let model = weapon + WEAPON_TEXTURE_SWAP;
    let found = swaps(e, model)
        .into_iter()
        .find(|&swap| e.mem.u32(swap + TEXTURE_INDEX) == index);
    if let Some(swap) = found {
        e.mem.set_u32(swap + TEXTURE_SET, set);
    } else {
        let texture = e.call(ALLOCATE, &[MEMORY_MANAGER, TEXTURE_SIZE]).u32();
        if texture == 0 {
            return handled(true);
        }
        e.mem.set_u32(texture + TEXTURE_INDEX, index);
        e.mem.set_u32(texture + TEXTURE_SET, set);
        e.mem.set_u8(texture + TEXTURE_NAME, 0);
        let mut last = model + TEXTURE_LIST;
        while e.mem.u32(last + 4) != 0 {
            last = e.mem.u32(last + 4);
        }
        if e.mem.u32(last) != 0 {
            let node = e.call(ALLOCATE, &[MEMORY_MANAGER, NODE_SIZE]).u32();
            e.mem.set_u32(node, texture);
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(last + 4, node);
        } else {
            e.mem.set_u32(last, texture);
        }
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "weapon_traits_tests.rs"]
mod tests;
