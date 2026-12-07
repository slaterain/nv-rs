//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the weapon commands: an actor's
//! current spread (`GetCalculatedSpread`), a poison on a melee weapon applied or removed
//! (`ApplyWeaponPoison`), a shell casing ejected from another node or with another model
//! (`EjectCasing`), the weapons that take a weapon mod (`GetWeaponsForMod`) and a reference taken
//! off the VATS highlights (`RemoveHighlightedRef`).

use crate::commands::{
    append_element, assign_array_result, console_echo, create_array, Element, Handlers,
};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};
use std::sync::atomic::Ordering;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_CALCULATED_SPREAD, get_calculated_spread, None),
    (APPLY_WEAPON_POISON, apply_weapon_poison, None),
    (EJECT_CASING, eject_casing, None),
    (REMOVE_HIGHLIGHTED_REF, remove_highlighted_ref, None),
    (GET_WEAPONS_FOR_MOD, get_weapons_for_mod, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_CALCULATED_SPREAD: u32 = 0x3198;
pub(crate) const APPLY_WEAPON_POISON: u32 = 0x319a;
pub(crate) const EJECT_CASING: u32 = 0x3215;
pub(crate) const REMOVE_HIGHLIGHTED_REF: u32 = 0x3244;
pub(crate) const GET_WEAPONS_FOR_MOD: u32 = 0x324d;

/// `TESForm::IsActor` (vtable +0x100, taking only `this`).
const IS_ACTOR: u32 = 0x100;
/// `MobileObject::baseProcess` (+0x68) and `BaseProcess::GetWeaponInfo` (vtable +0x148): the
/// actor's process and the `ItemChange` of the weapon it holds.
const BASE_PROCESS: u32 = 0x68;
const GET_WEAPON_INFO: u32 = 0x148;
/// `ItemChange::pExtraLists` (+0, a `BSSimpleList<ExtraDataList*>`) and `pObject` (+8).
const ITEM_EXTRA_LISTS: u32 = 0;
const ITEM_OBJECT: u32 = 8;

// ---- GetCalculatedSpread ----

/// `ItemChange::HasModEffectActive` (`004BDA70`, `thiscall`: the effect; a `bool`) and the two
/// effects asked for: decrease spread (3) and split beam (0xC).
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const MOD_DECREASE_SPREAD: u32 = 3;
const MOD_SPLIT_BEAM: u32 = 0xc;
/// The weapon's minimum spread and its spread, less the decrease-spread mod when asked
/// (`00524B80` and `00524BE0`, `thiscall`: the `bool`; both in `st0`, the first read as a
/// `double`, the second as a `float`).
const WEAPON_MIN_SPREAD: u32 = 0x0052_4b80;
const WEAPON_SPREAD: u32 = 0x0052_4be0;
/// The actor's cached gun skill values by selector (`008B0DD0`, `thiscall`: 1 the gun's spread,
/// 2 the actor's; in `st0`, read as a `double`).
const ACTOR_GUN_SKILL: u32 = 0x008b_0dd0;
/// `TESObjectWEAP::GetCurrentAmmo` (`00525980`, `thiscall`: the actor) and `TESAmmo::effectList`
/// (+0xD4).
const WEAPON_CURRENT_AMMO: u32 = 0x0052_5980;
const AMMO_EFFECT_LIST: u32 = 0xd4;
/// The ammo effects of a type applied to a value (`0059A030`, `cdecl`: the type, the effect list
/// or null, the `float`; a `float` in `st0`) and the spread's type (3).
const APPLY_AMMO_EFFECTS: u32 = 0x0059_a030;
const AMMO_EFFECT_SPREAD: u32 = 3;
/// The setting `fNPCMaxGunWobbleAngle` (`011CE034`) and a setting's value (`Setting::uValue`, +4).
const NPC_MAX_GUN_WOBBLE_ANGLE: u32 = 0x011c_e034;
const SETTING_VALUE: u32 = 4;
/// The actor's process (`008D8520`, `thiscall`: the word at +0x68) and its `HighProcess::angle1D0`
/// (+0x1D0, a `float`).
const PROCESS_OF: u32 = 0x008d_8520;
const HIGH_PROCESS_ANGLE_1D0: u32 = 0x1d0;
/// `TESObjectWEAP::GetModEffectValue` (`004BCF60`, `thiscall`: the effect, the value 0 or 1; a
/// `float` in `st0`).
const MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
/// The degrees-to-radians factor JohnnyGuitar writes (`(float)(pi / 180)` as a `double`).
const DEGREES_TO_RADIANS: f64 = 0.01745329238474369;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetCalculatedSpread_Execute.
/// The calling actor's spread in radians with the weapon it holds: the weapon's spread (a
/// `float`) times the actor's gun spread (selector 1) plus the weapon's minimum spread, both with
/// the decrease-spread mod when it is active, in degrees made radians (in `double`, stored as a
/// `float`); then the ammo's spread effects (none without ammo), plus the actor's spread (selector
/// 2) times `fNPCMaxGunWobbleAngle` in radians (in `double`, stored as a `float`), plus the
/// process's `angle1D0`, times the split-beam mod's first value when it is active (in `float`).
/// The result 0 when the actor holds no weapon (no weapon `ItemChange` or one without its form),
/// and also when the reference is not an actor or has no process (5.28 reads the process at +0x68
/// of any reference unchecked); no `angle1D0` is added when the actor has no high process (5.28
/// reads it unchecked); echoed `GetCalculatedSpread >> %f` with the result in console
/// mode.
fn get_calculated_spread(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let actor = a.this_obj;
    let process = if e.vcall(actor, IS_ACTOR, &args![]).bool() {
        e.mem.u32(actor + BASE_PROCESS)
    } else {
        0
    };
    let info = if process != 0 {
        e.vcall(process, GET_WEAPON_INFO, &args![]).u32()
    } else {
        0
    };
    let weapon = if info != 0 {
        e.mem.u32(info + ITEM_OBJECT)
    } else {
        0
    };
    if weapon != 0 {
        let decrease = e
            .call(HAS_MOD_EFFECT_ACTIVE, &args![info, MOD_DECREASE_SPREAD])
            .bool();
        let min_spread = e
            .call(WEAPON_MIN_SPREAD, &args![weapon, u32::from(decrease)])
            .f64();
        let weapon_spread = f64::from(
            e.call(WEAPON_SPREAD, &args![weapon, u32::from(decrease)])
                .f32(),
        );
        let spread = e.call(ACTOR_GUN_SKILL, &args![actor, 1u32]).f64();
        let mut total: f32 = ((weapon_spread * spread + min_spread) * DEGREES_TO_RADIANS) as f32;
        let ammo = e.call(WEAPON_CURRENT_AMMO, &args![weapon, actor]).u32();
        let effects = if ammo != 0 {
            ammo + AMMO_EFFECT_LIST
        } else {
            0
        };
        total = e
            .call(
                APPLY_AMMO_EFFECTS,
                &args![AMMO_EFFECT_SPREAD, effects, total],
            )
            .f32();
        let penalty = e.call(ACTOR_GUN_SKILL, &args![actor, 2u32]).f64();
        let wobble = e.mem.f32(NPC_MAX_GUN_WOBBLE_ANGLE + SETTING_VALUE);
        total = (f64::from(total) + penalty * f64::from(wobble) * DEGREES_TO_RADIANS) as f32;
        let high = e.call(PROCESS_OF, &args![actor]).u32();
        if high != 0 {
            total += e.mem.f32(high + HIGH_PROCESS_ANGLE_1D0);
        }
        if e.call(HAS_MOD_EFFECT_ACTIVE, &args![info, MOD_SPLIT_BEAM])
            .bool()
        {
            total *= e
                .call(MOD_EFFECT_VALUE, &args![weapon, MOD_SPLIT_BEAM, 1u32])
                .f32();
        }
        a.set_result(e, f64::from(total));
    }
    let result = e.mem.f64(a.result);
    console_echo(e, "GetCalculatedSpread >> %f", &args![result]);
    handled(true)
}

// ---- ApplyWeaponPoison ----

/// The vtable `IS_TYPE(form, AlchemyItem)` compares (`kVtbl_AlchemyItem`).
const VTBL_ALCHEMY_ITEM: u32 = 0x0101_1964;
/// An `AlchemyItem`'s effect list's first node (its `MagicItem` +0x30, the `EffectItemList` +0xC
/// of that, whose `BSSimpleList` follows the list's vtable: +0x40), `EffectItem::setting` (+0x14)
/// and `EffectSetting::effectFlags` (+0x58, 4 detrimental).
const ALCHEMY_EFFECTS: u32 = 0x40;
const EFFECT_ITEM_SETTING: u32 = 0x14;
const EFFECT_SETTING_FLAGS: u32 = 0x58;
const EFFECT_DETRIMENTAL: u32 = 4;
/// `TESObjectWEAP::weaponSkill` (+0x15C) and the two skills it may be: `kAVCode_MeleeWeapons`
/// (0x26), `kAVCode_Unarmed` (0x2D).
const WEAPON_SKILL: u32 = 0x15c;
const AV_MELEE_WEAPONS: u32 = 0x26;
const AV_UNARMED: u32 = 0x2d;
/// `ExtraDataList::UpdateExtraPoison` (`00419D10`, `thiscall`: the poison) and
/// `ExtraDataList::RemoveExtra` (`00410140`, `thiscall`: the type), with `ExtraPoison`'s type (63).
const UPDATE_EXTRA_POISON: u32 = 0x0041_9d10;
const REMOVE_EXTRA: u32 = 0x0041_0140;
const EXTRA_POISON: u32 = 63;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameForms.cpp: AlchemyItem::IsPoison.
/// Every effect's base effect is detrimental, walked from the list's first node (null items passed
/// over); true when the last effect item read has a base effect (none, or the list empty: false).
fn is_poison(e: &Engine, alchemy: u32) -> bool {
    let mut node = alchemy + ALCHEMY_EFFECTS;
    let mut setting = 0;
    loop {
        let item = e.mem.u32(node);
        if item != 0 {
            setting = e.mem.u32(item + EFFECT_ITEM_SETTING);
            if setting != 0 && e.mem.u32(setting + EFFECT_SETTING_FLAGS) & EFFECT_DETRIMENTAL == 0 {
                return false;
            }
        }
        node = e.mem.u32(node + 4);
        if node == 0 {
            return setting != 0;
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ApplyWeaponPoison_Execute.
/// With a poison read (an `AlchemyItem` that `IsPoison`) or none: the weapon of the calling
/// inventory reference (xNVSE's `InventoryReference::GetForRefID` by its id: its item and extra
/// data list), or of the calling actor (the weapon `ItemChange` it holds, with an extra data list:
/// its form and its first list), gets the poison (`UpdateExtraPoison`) or, without one, loses
/// its `ExtraPoison`, when its skill is Melee Weapons or Unarmed; the result 1 then, else 0. Not
/// a poison, a failed read, no inventory reference, an actor without a process (5.28 reads it
/// unchecked) or without that weapon `ItemChange`: the result 0.
fn apply_weapon_poison(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let poison = read.form(0);
    if !read.ok
        || (poison != 0
            && !(crate::systems::vtable(e, poison) == VTBL_ALCHEMY_ITEM && is_poison(e, poison)))
    {
        return handled(true);
    }
    let this = a.this_obj;
    let (weapon, xdata) = if !e.vcall(this, IS_ACTOR, &args![]).bool() {
        let id = crate::systems::form_id(e, this);
        if !nvse::invref::for_ref_id(e, id) {
            return handled(true);
        }
        let data = nvse::invref::get(e, id).map(|r| r.data).unwrap_or_default();
        (data.item, data.xdata)
    } else {
        let process = e.mem.u32(this + BASE_PROCESS);
        let info = if process != 0 {
            e.vcall(process, GET_WEAPON_INFO, &args![]).u32()
        } else {
            0
        };
        let lists = if info != 0 {
            e.mem.u32(info + ITEM_EXTRA_LISTS)
        } else {
            0
        };
        if lists != 0 {
            (e.mem.u32(info + ITEM_OBJECT), e.mem.u32(lists))
        } else {
            (0, 0)
        }
    };
    if weapon != 0
        && xdata != 0
        && matches!(
            e.mem.u32(weapon + WEAPON_SKILL),
            AV_UNARMED | AV_MELEE_WEAPONS
        )
    {
        if poison != 0 {
            e.call(UPDATE_EXTRA_POISON, &args![xdata, poison]);
        } else {
            e.call(REMOVE_EXTRA, &args![xdata, EXTRA_POISON]);
        }
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- EjectCasing ----

/// The command's buffers: the node name's (128) and the path's (`MAX_PATH`).
const NODE_NAME_SIZE: usize = 128;
const MAX_PATH: usize = 260;
/// `Actor::GetEquippedWeapon` (`008A1710`, `thiscall`), `TESObjectWEAP::eWeaponType` (+0xF4, a
/// byte: up to `kWeapType_TwoHandMelee`, 2, is melee) and `TESObjectWEAP::EjectShellCasing`
/// (`00524DB0`, `thiscall`: the reference).
const ACTOR_GET_EQUIPPED_WEAPON: u32 = 0x008a_1710;
const WEAPON_TYPE: u32 = 0xf4;
const TWO_HAND_MELEE: u8 = 2;
const EJECT_SHELL_CASING: u32 = 0x0052_4db0;
/// `TESObjectWEAP::shellCasingModel` (`TESModel`, +0x1D0): its `strModel` (`BSString`, +4 of the
/// model) holds the text pointer (+0x1D4) and the length (+0x1D8, a `uint16_t`).
const CASING_MODEL_TEXT: u32 = 0x1d4;
const CASING_MODEL_LENGTH: u32 = 0x1d8;
/// The game's empty text (`01011584`), standing in for the `""` that JohnnyGuitar's
/// `BSStringT::c_str` answers for an empty string.
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `PlayerCharacter::GetSingleton` (`*011DEA3C`), `is3rdPerson` (+0x64B) and `playerNode`
/// (+0x694); a reference's `renderState` (+0x64) and its `rootNode` (+0x14).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_IS_3RD_PERSON: u32 = 0x64b;
const PLAYER_NODE: u32 = 0x694;
const REFR_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
/// `NiAVObject::m_kWorld` (+0x68, an `NiTransform` of 0x34 bytes).
const WORLD_TRANSFORM: u32 = 0x68;
const TRANSFORM_SIZE: usize = 0x34;
/// `NiGlobalStringTable::AddString` (`00A5B690`, `cdecl`: the text; the handle, its reference
/// count 8 bytes before it) and `BSUtilities::GetObjectByName` (`00C4B470`, `cdecl`: the scene,
/// the `NiFixedString`'s address, whether to search the scene graph).
const ADD_STRING: u32 = 0x00a5_b690;
const STRING_COUNT: u32 = 8;
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
/// The casing node's name JohnnyGuitar looks for.
const SHELL_CASING_NODE: &[u8] = b"ShellCasingNode";

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.h and
// nvse/nvse/GameObjects.cpp: TESObjectREFR::Get3DSimple, PlayerCharacter::Get3D.
/// The reference's 3D: the player's first-person node when `first_person` (only the player is
/// asked so), else its render state's root (none without a render state).
fn reference_3d(e: &Engine, reference: u32, first_person: bool) -> u32 {
    if first_person {
        return e.mem.u32(reference + PLAYER_NODE);
    }
    let state = e.mem.u32(reference + REFR_RENDER_STATE);
    if state != 0 {
        e.mem.u32(state + RENDER_STATE_ROOT)
    } else {
        0
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSUtilities.cpp:
// BSUtilities::GetObjectByName, with JG/internal/Game/Gamebryo/NiFixedString.cpp:
// NiFixedString::NiFixedString(const char*), ~NiFixedString and
// JG/internal/Game/Gamebryo/NiGlobalStringTable.cpp: DecRefCount.
/// The object named `text` in `scene` (the scene graph searched too): a temporary `NiFixedString`
/// of the text made (`AddString`), its address handed to `GetObjectByName`, then its count taken
/// down (`InterlockedDecrement` at the handle's -8; nothing for a null handle).
fn object_by_name(e: &mut Engine, scene: u32, text: &[u8]) -> u32 {
    let size = 4 + (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, block| {
        let slot = block.addr();
        let at = slot + 4;
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
        let handle = e.call(ADD_STRING, &args![at]).u32();
        e.mem.set_u32(slot, handle);
        let found = e.call(GET_OBJECT_BY_NAME, &args![scene, slot, 1u32]).u32();
        let handle = e.mem.u32(slot);
        if handle != 0 {
            if let Some(count) = e.mem.atomic_u32(handle.wrapping_sub(STRING_COUNT)) {
                count.fetch_sub(1, Ordering::SeqCst);
            }
        }
        found
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_EjectCasing_Execute.
/// The calling actor's ranged weapon ejects a shell casing (`EjectShellCasing`). With a node
/// name, and the actor's 3D (the player's first-person node unless `is3rdPerson`, else the
/// reference's root) holding both that node and `ShellCasingNode`, the casing node's world
/// transform is the named node's for the ejection and restored after. With a path, the weapon's
/// casing model's text pointer is the path's buffer for the ejection, then the text `c_str`
/// answered before (the game's empty text for a null or empty one: 5.28 leaves its own `""` there,
/// the length kept). The result 1 and true. A failed read, no actor (or not one), no weapon or a
/// melee one: the result 0 and false.
fn eject_casing(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, NODE_NAME_SIZE, "EjectCasing");
    let path = arg_in_buffer(e, &read, 1, MAX_PATH, "EjectCasing");
    if !read.ok {
        return handled(false);
    }
    let actor = a.this_obj;
    if actor == 0 || !e.vcall(actor, IS_ACTOR, &args![]).bool() {
        return handled(false);
    }
    let weapon = e.call(ACTOR_GET_EQUIPPED_WEAPON, &args![actor]).u32();
    if weapon == 0 || e.mem.u8(weapon + WEAPON_TYPE) <= TWO_HAND_MELEE {
        return handled(false);
    }
    let mut root = 0;
    if !name.is_empty() {
        let player = e.mem.u32(PLAYER);
        root = if actor == player {
            let first_person = e.mem.u8(player + PLAYER_IS_3RD_PERSON) == 0;
            reference_3d(e, player, first_person)
        } else {
            reference_3d(e, actor, false)
        };
    }
    let mut moved = None;
    if root != 0 {
        let named = object_by_name(e, root, &name);
        let casing = object_by_name(e, root, SHELL_CASING_NODE);
        if casing != 0 && named != 0 {
            let mut original = [0u8; TRANSFORM_SIZE];
            e.mem.read(casing + WORLD_TRANSFORM, &mut original);
            let mut transform = [0u8; TRANSFORM_SIZE];
            e.mem.read(named + WORLD_TRANSFORM, &mut transform);
            e.mem.write(casing + WORLD_TRANSFORM, &transform);
            moved = Some((casing, original));
        }
    }
    let size = (path.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, buffer| {
        let mut original_text = None;
        if !path.is_empty() {
            e.mem.write(buffer.addr(), &path);
            e.mem.set_u8(buffer.addr() + path.len() as u32, 0);
            let text = e.mem.u32(weapon + CASING_MODEL_TEXT);
            let length = e.mem.u16(weapon + CASING_MODEL_LENGTH);
            original_text = Some(if text != 0 && length != 0 {
                text
            } else {
                EMPTY_TEXT
            });
            e.mem.set_u32(weapon + CASING_MODEL_TEXT, buffer.addr());
        }
        e.call(EJECT_SHELL_CASING, &args![weapon, actor]);
        if let Some((casing, original)) = moved {
            e.mem.write(casing + WORLD_TRANSFORM, &original);
        }
        if let Some(text) = original_text {
            e.mem.set_u32(weapon + CASING_MODEL_TEXT, text);
        }
    });
    a.set_result(e, 1.0);
    handled(true)
}

// ---- GetWeaponsForMod ----

/// The form types (`TESForm::eFormType`, +4) `TESObjectIMOD` (0x67) and `TESObjectWEAP` (0x28).
const FORM_TYPE: u32 = 4;
const FORM_TYPE_IMOD: u8 = 0x67;
const FORM_TYPE_WEAPON: u8 = 0x28;
/// `TESDataHandler::GetSingleton` (`*011C3F2C`), its `pObjects` (+4, a `TESObjectList`), the
/// list's `pHead` (+4) and a `TESObject`'s `pNext` (+0x20).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_OBJECTS: u32 = 4;
const OBJECT_LIST_HEAD: u32 = 4;
const OBJECT_NEXT: u32 = 0x20;
/// `TESObjectWEAP::itemMod[3]` (+0x350).
const WEAPON_ITEM_MODS: u32 = 0x350;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetWeaponsForMod_Execute.
/// An array of the weapons among the data handler's objects (in its list's order) with the weapon
/// mod in one of their three mod slots, as the result; echoed `GetWeaponsForMod >> Found %d
/// weapon(s)` with its size in console mode. Not a weapon mod (or a failed read): the result 0, no
/// array.
fn get_weapons_for_mod(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let target = read.form(0);
    if !read.ok || target == 0 || e.mem.u8(target + FORM_TYPE) != FORM_TYPE_IMOD {
        return handled(true);
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let array = create_array(e, a.script);
    let list = e.mem.u32(handler + DATA_HANDLER_OBJECTS);
    let mut object = e.mem.u32(list + OBJECT_LIST_HEAD);
    while object != 0 {
        if e.mem.u8(object + FORM_TYPE) == FORM_TYPE_WEAPON
            && (0..3).any(|slot| e.mem.u32(object + WEAPON_ITEM_MODS + 4 * slot) == target)
        {
            append_element(e, array, Element::Form(object));
        }
        object = e.mem.u32(object + OBJECT_NEXT);
    }
    assign_array_result(e, &a, array);
    let size = nvse::vars::array(e, array).map_or(0, |v| v.len() as u32);
    console_echo(e, "GetWeaponsForMod >> Found %d weapon(s)", &[size]);
    handled(true)
}

// ---- RemoveHighlightedRef ----

/// `InterfaceManager::GetSingleton` (`*011D8A80`) and `GetVATSHighlightData` (`00602170`,
/// `thiscall`: the manager's +0x1DC).
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const GET_VATS_HIGHLIGHT_DATA: u32 = 0x0060_2170;
/// `VATSHighlightData`: `highlightState` (+0), `highlightMain` (+4), `numHighlighted` (+0xC) and
/// `highlightedRefs[32]` (+0x14); a `HighlightedRef` is the reference (+0) and its node (+4).
const HIGHLIGHT_STATE: u32 = 0;
const HIGHLIGHT_MAIN: u32 = 4;
const NUM_HIGHLIGHTED: u32 = 0xc;
const HIGHLIGHTED_REFS: u32 = 0x14;
const HIGHLIGHTED_REF_SIZE: u32 = 8;

/// The `HighlightedRef` at `to` set to the one at `from`.
fn copy_highlight(e: &mut Engine, to: u32, from: u32) {
    let (reference, node) = (e.mem.u32(from), e.mem.u32(from + 4));
    e.mem.set_u32(to, reference);
    e.mem.set_u32(to + 4, node);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_RemoveHighlightedRef_Execute.
/// The last VATS highlight of the calling reference (searched from the end) removed: the count
/// down; the last one cleared when it was the last, else the last moved into its place; the main
/// highlight then the first when it was the reference. When it was the only one, the first and the
/// main highlight are cleared and the state 0. The result 1, or 0 when the reference is not
/// highlighted, there is no reference or no interface manager.
fn remove_highlighted_ref(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let this = a.this_obj;
    if this == 0 {
        return handled(true);
    }
    let manager = e.mem.u32(INTERFACE_MANAGER);
    if manager == 0 {
        return handled(true);
    }
    let data = e.call(GET_VATS_HIGHLIGHT_DATA, &args![manager]).u32();
    let refs = data + HIGHLIGHTED_REFS;
    let at = |index: u32| refs + index * HIGHLIGHTED_REF_SIZE;
    let mut index = e.mem.u32(data + NUM_HIGHLIGHTED);
    while index != 0 {
        index -= 1;
        if e.mem.u32(at(index)) != this {
            continue;
        }
        let count = e.mem.u32(data + NUM_HIGHLIGHTED) - 1;
        e.mem.set_u32(data + NUM_HIGHLIGHTED, count);
        if count != 0 {
            if index == count {
                e.mem.set_u32(at(index), 0);
                e.mem.set_u32(at(index) + 4, 0);
            } else {
                copy_highlight(e, at(index), at(count));
            }
            if e.mem.u32(data + HIGHLIGHT_MAIN) == this {
                copy_highlight(e, data + HIGHLIGHT_MAIN, at(0));
            }
        } else {
            e.mem.set_u32(at(0), 0);
            e.mem.set_u32(at(0) + 4, 0);
            e.mem.set_u32(data + HIGHLIGHT_MAIN, 0);
            e.mem.set_u32(data + HIGHLIGHT_MAIN + 4, 0);
            e.mem.set_u32(data + HIGHLIGHT_STATE, 0);
        }
        a.set_result(e, 1.0);
        break;
    }
    handled(true)
}

#[cfg(test)]
#[path = "weapons_tests.rs"]
mod tests;
