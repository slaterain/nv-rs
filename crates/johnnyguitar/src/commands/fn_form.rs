//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the form commands built so far: a weapon's
//! first-person objects (`SetWeapon1stPersonModel`), world model (`SetWeaponWorldModelPath`) and
//! texture swaps (`ClearWeaponAltTexture`), a form's equip type (`SetEquipType`) and message icon
//! (`SetMessageIconPath`, `GetMessageIconPath`), an armor model's texture swaps
//! (`SetArmorAltTexture`, `ClearArmorAltTexture`), an interior cell's lighting
//! (`SetInteriorLightingTraitNumeric`), an effect shader's data (`SetEffectShaderTraitNumeric`), a
//! camera shot's data (`GetCameraShotTraitNumeric`, `SetCameraShotTraitNumeric`), a faction's
//! flags (`SetFactionFlags`), an actor base's or reference's scale (`GetBaseScale`), a failed
//! quest (`GetQuestFailed`) and the perks the player can take (`GetAvailablePerks`). The other form commands are in the submodules,
//! by topic: weapons and armour ([`weapon_traits`]), lighting, image space modifiers, effect
//! shaders and body parts ([`visual_traits`]), idle markers and camera shots ([`idle_camera`]),
//! notes ([`notes`]), races and face gen ([`race_facegen`]), sounds and music ([`sounds_music`]),
//! factions and quests ([`factions_quests`]), effects and recipes ([`effects_recipes`]),
//! references ([`references`]), cells and worldspaces ([`cells`]), the barter menu's hidden items
//! ([`barter`]), the `CallPer…` commands ([`call_per_ref`]) and the model updates on JohnnyGuitar's
//! task queue ([`model_updates`]).

pub mod barter;
pub mod call_per_ref;
pub mod cells;
pub mod effects_recipes;
pub mod factions_quests;
pub mod idle_camera;
pub mod model_updates;
pub mod notes;
pub mod race_facegen;
pub mod references;
pub mod sounds_music;
pub mod visual_traits;
pub mod weapon_traits;

use super::{console_echo, Handlers};
use crate::systems::{heap_alloc, heap_free};
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::string::{assign_to_string_var, dtoui3};
use nvse::commands::{dynamic_cast, rtti, Read};
use nvse::vars::{self, Key, Value, KEY_NUMBER};
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_INTERIOR_LIGHTING_TRAIT_NUMERIC, set_interior_lighting_trait_numeric, None),
    (SET_WEAPON_1ST_PERSON_MODEL, set_weapon_1st_person_model, None),
    (SET_EQUIP_TYPE, set_equip_type, None),
    (SET_WEAPON_WORLD_MODEL_PATH, set_weapon_world_model_path, None),
    (SET_EFFECT_SHADER_TRAIT_NUMERIC, set_effect_shader_trait_numeric, None),
    (CLEAR_ARMOR_ALT_TEXTURE, clear_armor_alt_texture, None),
    (GET_BASE_SCALE, get_base_scale, Some(get_base_scale_eval)),
    (GET_QUEST_FAILED, get_quest_failed, Some(get_quest_failed_eval)),
    (SET_MESSAGE_ICON_PATH, set_message_icon_path, None),
    (GET_MESSAGE_ICON_PATH, get_message_icon_path, None),
    (GET_AVAILABLE_PERKS, get_available_perks, None),
    (SET_ARMOR_ALT_TEXTURE, set_armor_alt_texture, None),
    (CLEAR_WEAPON_ALT_TEXTURE, clear_weapon_alt_texture, None),
    (SET_FACTION_FLAGS, set_faction_flags, None),
    (GET_CAMERA_SHOT_TRAIT_NUMERIC, get_camera_shot_trait_numeric, None),
    (SET_CAMERA_SHOT_TRAIT_NUMERIC, set_camera_shot_trait_numeric, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_INTERIOR_LIGHTING_TRAIT_NUMERIC: u32 = 0x310c;
pub(crate) const SET_WEAPON_1ST_PERSON_MODEL: u32 = 0x311f;
pub(crate) const SET_EQUIP_TYPE: u32 = 0x313e;
pub(crate) const SET_WEAPON_WORLD_MODEL_PATH: u32 = 0x3154;
pub(crate) const SET_EFFECT_SHADER_TRAIT_NUMERIC: u32 = 0x31a9;
pub(crate) const CLEAR_ARMOR_ALT_TEXTURE: u32 = 0x31dc;
pub(crate) const GET_BASE_SCALE: u32 = 0x3135;
pub(crate) const GET_QUEST_FAILED: u32 = 0x3165;
pub(crate) const SET_MESSAGE_ICON_PATH: u32 = 0x3188;
pub(crate) const GET_MESSAGE_ICON_PATH: u32 = 0x3189;
pub(crate) const GET_AVAILABLE_PERKS: u32 = 0x31a6;
pub(crate) const SET_ARMOR_ALT_TEXTURE: u32 = 0x31d9;
pub(crate) const CLEAR_WEAPON_ALT_TEXTURE: u32 = 0x31db;
pub(crate) const SET_FACTION_FLAGS: u32 = 0x31e1;
pub(crate) const GET_CAMERA_SHOT_TRAIT_NUMERIC: u32 = 0x3251;
pub(crate) const SET_CAMERA_SHOT_TRAIT_NUMERIC: u32 = 0x3252;

// ---- the forms ----

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_*`, `nvse/GameForms.h` (JohnnyGuitar NVSE); each named so by its RTTI in the exe).
pub(crate) const VTBL_WEAPON: u32 = 0x0102_c51c;
pub(crate) const VTBL_STATIC: u32 = 0x0102_ba2c;
pub(crate) const VTBL_ARMOR: u32 = 0x0102_a62c;
pub(crate) const VTBL_CELL: u32 = 0x0102_e9b4;
pub(crate) const VTBL_EFFECT_SHADER: u32 = 0x0102_685c;
pub(crate) const VTBL_DEBRIS: u32 = 0x0102_4834;
pub(crate) const VTBL_TEXTURE_SET: u32 = 0x0103_3d1c;
pub(crate) const VTBL_FACTION: u32 = 0x0104_98dc;
pub(crate) const VTBL_CAMERA_SHOT: u32 = 0x0103_27f4;

/// `IS_TYPE(form, type)`: the form's vtable is the class's.
fn is_type(e: &Engine, form: u32, vtable: u32) -> bool {
    e.mem.u32(form) == vtable
}

/// `TESForm::GetFormByNumericID` (`004839C0`, `cdecl`, the id).
const FORM_BY_ID: u32 = 0x0048_39c0;

/// `TESForm::IsReference` (vtable +0xF0, taking only `this`) and a reference's base (+0x20).
const IS_REFERENCE: u32 = 0xf0;
const REFR_BASE: u32 = 0x20;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameForms.cpp: GetTESForm.
/// A reference's base (when it has one), else the form itself.
fn tes_form(e: &mut Engine, form: u32) -> u32 {
    if form == 0 {
        return 0;
    }
    if e.vcall(form, IS_REFERENCE, &args![]).bool() {
        let base = e.mem.u32(form + REFR_BASE);
        if base != 0 {
            return base;
        }
    }
    form
}

/// `text` and its 0 on the stack while `f` runs, which gets its address.
fn with_text(e: &mut Engine, text: &[u8], f: impl FnOnce(&mut Engine, u32)) {
    let size = (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, at| {
        e.mem.write(at.addr(), text);
        e.mem.set_u8(at.addr() + text.len() as u32, 0);
        f(e, at.addr());
    });
}

// ---- weapons ----

/// `TESObjectWEAP::kWorldModel` (+0x200, the model `MOD4` loads), `p1stPersonObject` (+0x250,
/// `WNAM`'s) and `p1stPersonModObjects` (+0x254, seven: mod 1, 2, 3, 12, 23, 13, 123, as the
/// exe's `WNM1`-`WNM7` setter `005214D0` places them).
const WEAPON_WORLD_MODEL: u32 = 0x200;
const WEAPON_1ST_PERSON_OBJECT: u32 = 0x250;
const WEAPON_1ST_PERSON_MOD_OBJECTS: u32 = 0x254;
/// `TESModel::SetModel` (vtable +0x18, the path).
const SET_MODEL: u32 = 0x18;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetWeapon1stPersonModel_Execute.
/// The weapon's first-person static (0) or one of its mod combinations' (1 to 7: mod 1, 2, 12,
/// 3, 13, 23, 123) set to the static, or cleared without one; the result 1. Not a weapon, not a
/// static or a type above 7: nothing set, the result 0.
fn set_weapon_1st_person_model(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (weapon, kind, stat) = (read.form(0), read.int(1, u32::MAX), read.form(2));
    if read.ok
        && weapon != 0
        && is_type(e, weapon, VTBL_WEAPON)
        && (stat == 0 || is_type(e, stat, VTBL_STATIC))
        && kind <= 7
    {
        let field = match kind {
            0 => WEAPON_1ST_PERSON_OBJECT,
            1 => WEAPON_1ST_PERSON_MOD_OBJECTS,
            2 => WEAPON_1ST_PERSON_MOD_OBJECTS + 4,
            3 => WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * 3,
            4 => WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * 2,
            5 => WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * 5,
            6 => WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * 4,
            _ => WEAPON_1ST_PERSON_MOD_OBJECTS + 4 * 6,
        };
        e.mem.set_u32(weapon + field, stat);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetWeaponWorldModelPath_Execute.
/// The weapon's world model set to the path (its `SetModel`); the result 1. Not a weapon: the
/// result 0. JohnnyGuitar reads the path into a `MAX_PATH` buffer, which a longer one runs past;
/// read whole (`NV_NVSE_LIST_GUARD`), it is handed on whole, in a buffer of its own size.
fn set_weapon_world_model_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let weapon = read.form(0);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, 260, "SetWeaponWorldModelPath");
    if read.ok && weapon != 0 && is_type(e, weapon, VTBL_WEAPON) {
        with_text(e, &path, |e, at| {
            e.vcall(weapon + WEAPON_WORLD_MODEL, SET_MODEL, &args![at]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- equip types ----

/// `BGSEquipType::eEquipType` (+4; the exe's `SetEquipType`, `006ECD40`, writes it there) and the
/// types' count (`BGSEquipType::Type::COUNT`).
const EQUIP_TYPE: u32 = 4;
const EQUIP_TYPES: i32 = 14;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetEquipType_Execute.
/// The equip type (0 to 13) of the form (a reference's base) set; the result 1. A form without an
/// equip type, or a type out of range: the result 0.
fn set_equip_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (form, kind) = (read.form(0), read.int(1, u32::MAX) as i32);
    if read.ok && form != 0 && (0..EQUIP_TYPES).contains(&kind) {
        let object = tes_form(e, form);
        let equip = dynamic_cast(e, object, rtti::TES_FORM, rtti::BGS_EQUIP_TYPE);
        if equip != 0 {
            e.mem.set_u32(equip + EQUIP_TYPE, kind as u32);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// ---- texture swaps ----

/// `TESObjectARMO`'s `TESBipedModelForm` (+0x70) and its models (`TESModelTextureSwap`, 0x20
/// each): the biped ones (+0xC, male then female) and the world ones (+0x4C).
const ARMOR_BIPED_MODEL_FORM: u32 = 0x70;
const BIPED_MODELS: u32 = 0xc;
const WORLD_MODELS: u32 = 0x4c;
const MODEL_SIZE: u32 = 0x20;
/// `TESModelTextureSwap::textureList` (+0x18, a `tList<Texture>`: its head node in place, each
/// node the item, then the next node) and `Texture::index3D` (+4).
const TEXTURE_LIST: u32 = 0x18;
const TEXTURE_INDEX: u32 = 4;
/// A `Texture`'s size and its `textureName` (+8, 0x80 bytes), past `textureID` (+0).
const TEXTURE_SIZE: u32 = 0x88;
const SWAP_TEXTURE_NAME: u32 = 8;
/// `TESObjectWEAP`'s own `TESModelTextureSwap` (+0x3C).
const WEAPON_TEXTURE_SWAP: u32 = 0x3c;
/// A `ListNode`'s size.
pub(crate) const NODE_SIZE: u32 = 8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: GetArmorModel.
/// The armor's male (1) or female (2) biped model, or its male (3) or female (4) world model.
fn armor_model(armor: u32, which: u32) -> Option<u32> {
    let form = armor + ARMOR_BIPED_MODEL_FORM;
    match which {
        1 => Some(form + BIPED_MODELS),
        2 => Some(form + BIPED_MODELS + MODEL_SIZE),
        3 => Some(form + WORLD_MODELS),
        4 => Some(form + WORLD_MODELS + MODEL_SIZE),
        _ => None,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::Append.
/// The item put at the list's end: into the last node when it holds none, else into a new node
/// (the game's heap) after it.
pub(crate) fn append(e: &mut Engine, head: u32, item: u32) {
    let mut last = head;
    while e.mem.u32(last + 4) != 0 {
        last = e.mem.u32(last + 4);
    }
    if e.mem.u32(last) == 0 {
        e.mem.set_u32(last, item);
        return;
    }
    let node = heap_alloc(e, NODE_SIZE);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(last + 4, node);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::RemoveAll.
/// The list emptied: the head node's item and link cleared and every other node freed (the items
/// are not).
fn remove_all(e: &mut Engine, head: u32) {
    let mut node = e.mem.u32(head + 4);
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    while node != 0 {
        let next = e.mem.u32(node + 4);
        heap_free(e, node);
        node = next;
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: ListNode::RemoveMe.
/// The node takes its next node's item and link and that node is freed (the node itself answered);
/// the last node just loses its item (none answered).
fn remove_me(e: &mut Engine, node: u32) -> u32 {
    let next = e.mem.u32(node + 4);
    if next != 0 {
        e.mem.set_u32(node, e.mem.u32(next));
        e.mem.set_u32(node + 4, e.mem.u32(next + 4));
        heap_free(e, next);
        return node;
    }
    e.mem.set_u32(node, 0);
    0
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: ListNode::RemoveNext.
/// The node's next node unlinked and freed; the new next answered.
fn remove_next(e: &mut Engine, node: u32) -> u32 {
    let next = e.mem.u32(node + 4);
    e.mem.set_u32(node + 4, e.mem.u32(next + 4));
    heap_free(e, next);
    e.mem.u32(node + 4)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::Remove.
/// Every node holding `item` taken out of the list (the item is not freed).
fn remove(e: &mut Engine, head: u32, item: u32) {
    let (mut node, mut prev) = (head, 0);
    loop {
        if e.mem.u32(node) == item {
            node = if prev != 0 {
                remove_next(e, prev)
            } else {
                remove_me(e, node)
            };
        } else {
            prev = node;
            node = e.mem.u32(node + 4);
        }
        if node == 0 {
            return;
        }
    }
}

/// The first swap of `index` in the list whose head node is at `head`.
fn texture_swap(e: &Engine, head: u32, index: u32) -> Option<u32> {
    let mut node = head;
    while node != 0 {
        let swap = e.mem.u32(node);
        if swap != 0 && e.mem.u32(swap + TEXTURE_INDEX) == index {
            return Some(swap);
        }
        node = e.mem.u32(node + 4);
    }
    None
}

/// The model's texture swaps: -1 empties the list; an index takes the first swap of that index
/// out of it. False when there is none. The swaps themselves stay allocated, as JohnnyGuitar
/// leaves them.
fn clear_alt_texture(e: &mut Engine, model: u32, index: u32) -> bool {
    let head = model + TEXTURE_LIST;
    if index as i32 == -1 {
        remove_all(e, head);
        return true;
    }
    let Some(swap) = texture_swap(e, head, index) else {
        return false;
    };
    remove(e, head, swap);
    true
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_ClearArmorAltTexture_Execute.
/// The armor model's texture swaps (1 to 4: male, female biped; male, female world) cleared
/// ([`clear_alt_texture`]), the result 1 when that did anything. Not an armor or another model:
/// the result 0.
fn clear_armor_alt_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (armor, which, index) = (read.form(0), read.int(1, 0), read.int(2, (-2i32) as u32));
    if !(read.ok && armor != 0 && is_type(e, armor, VTBL_ARMOR)) {
        return handled(true);
    }
    if let Some(model) = armor_model(armor, which) {
        if clear_alt_texture(e, model, index) {
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_ClearWeaponAltTexture_Execute.
/// The weapon's texture swaps cleared ([`clear_alt_texture`]), the result 1 when that did
/// anything. Not a weapon: the result 0.
fn clear_weapon_alt_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (weapon, index) = (read.form(0), read.int(1, (-2i32) as u32));
    if read.ok
        && weapon != 0
        && is_type(e, weapon, VTBL_WEAPON)
        && clear_alt_texture(e, weapon + WEAPON_TEXTURE_SWAP, index)
    {
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetArmorAltTexture_Execute.
/// The texture set given to the armor model's (1 to 4) swap of the index, or to a new swap of it
/// (its texture name empty) appended to the list; the result 1. Not a texture set, not an armor
/// or another model: the result 0.
fn set_armor_alt_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (armor, which) = (read.form(0), read.int(1, 0));
    let (index, set) = (read.int(2, u32::MAX), read.form(3));
    if !(read.ok
        && set != 0
        && is_type(e, set, VTBL_TEXTURE_SET)
        && armor != 0
        && is_type(e, armor, VTBL_ARMOR))
    {
        return handled(true);
    }
    let Some(model) = armor_model(armor, which) else {
        return handled(true);
    };
    let head = model + TEXTURE_LIST;
    if let Some(swap) = texture_swap(e, head, index) {
        e.mem.set_u32(swap, set);
        a.set_result(e, 1.0);
        return handled(true);
    }
    let swap = heap_alloc(e, TEXTURE_SIZE);
    if swap != 0 {
        e.mem.set_u32(swap + TEXTURE_INDEX, index);
        e.mem.set_u32(swap, set);
        e.mem.set_u8(swap + SWAP_TEXTURE_NAME, 0);
        append(e, head, swap);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- interior lighting ----

/// `TESObjectCELL::cellFlags` (+0x24, bit 0 interior) and `coords.interior` (+0x48, its
/// `LightingData`).
const CELL_FLAGS: u32 = 0x24;
const CELL_INTERIOR: u8 = 1;
const CELL_LIGHTING: u32 = 0x48;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetInteriorLightingTraitNumeric_Execute.
/// The interior cell's lighting trait (0 to 15) set to the value (`LightingData`: the ambient,
/// directional and fog colours at +0, +4, +8 as red, green, blue bytes; directional XY +0x14 and Z
/// +0x18 as integers, converted as MSVC does; fade +0x1C, fog near +0xC, far +0x10, power +0x24,
/// clip distance +0x20), the result 1, echoed `SetInteriorLightingTraitNumeric %d >> %.2f` in
/// console mode. Not a cell, an exterior or a trait out of range: the result 0, no echo; so too
/// an interior without lighting data, which JohnnyGuitar writes through unchecked.
fn set_interior_lighting_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (cell, which, value) = (read.form(0), read.int(1, u32::MAX), read.float(2, -1.0));
    if !(read.ok && cell != 0 && is_type(e, cell, VTBL_CELL)) {
        return handled(true);
    }
    if e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR == 0 || which > 15 {
        return handled(true);
    }
    let data = e.mem.u32(cell + CELL_LIGHTING);
    if data == 0 {
        return handled(true);
    }
    a.set_result(e, 1.0);
    let int = f64_to_i32(f64::from(value));
    match which {
        0 => e.mem.set_u8(data, int as u8),
        1 => e.mem.set_u8(data + 1, int as u8),
        2 => e.mem.set_u8(data + 2, int as u8),
        3 => e.mem.set_u8(data + 4, int as u8),
        4 => e.mem.set_u8(data + 5, int as u8),
        5 => e.mem.set_u8(data + 6, int as u8),
        6 => e.mem.set_u32(data + 0x14, int as u32),
        7 => e.mem.set_u32(data + 0x18, int as u32),
        8 => e.mem.set_f32(data + 0x1c, value),
        9 => e.mem.set_u8(data + 8, int as u8),
        10 => e.mem.set_u8(data + 9, int as u8),
        11 => e.mem.set_u8(data + 0xa, int as u8),
        12 => e.mem.set_f32(data + 0xc, value),
        13 => e.mem.set_f32(data + 0x10, value),
        14 => e.mem.set_f32(data + 0x24, value),
        _ => e.mem.set_f32(data + 0x20, value),
    }
    console_echo(
        e,
        "SetInteriorLightingTraitNumeric %d >> %.2f",
        &args![which, f64::from(value)],
    );
    handled(true)
}

// ---- effect shaders ----

/// `TESEffectShader::kData` (+0x18), whose words JohnnyGuitar indexes by the trait (0 to 76):
/// the flags byte (0), the addon models (61, `BGSDebris*`), colours (4, 14, 47 to 49), whole
/// numbers (1 to 3, 23 to 27, 67, 69, 70) and floats (the rest).
const SHADER_DATA: u32 = 0x18;
const SHADER_TRAITS: u32 = 77;
const SHADER_ADDON_MODELS: u32 = 61;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: SwapRGB.
/// `0xRRGGBB` to the game's `0xBBGGRR` (and back); the top byte dropped.
fn swap_rgb(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xff;
    let g = (rgb >> 8) & 0xff;
    let b = rgb & 0xff;
    (b << 16) + (g << 8) + r
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetEffectShaderTraitNumeric_Execute.
/// The effect shader's data word of the trait (0 to 76) set from the value: the flags byte, a
/// colour given as `0xRRGGBB`, a whole number, the debris whose form id the value is (left as it
/// was for another form), or the float itself; the result 1. Not an effect shader or a trait
/// above 76: the result 0.
fn set_effect_shader_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shader, which, value) = (read.form(0), read.int(1, u32::MAX), read.float(2, 0.0));
    if !(read.ok && shader != 0 && is_type(e, shader, VTBL_EFFECT_SHADER) && which < SHADER_TRAITS)
    {
        return handled(true);
    }
    let field = shader + SHADER_DATA + 4 * which;
    match which {
        0 => e.mem.set_u8(field, f64_to_i32(f64::from(value)) as u8),
        SHADER_ADDON_MODELS => {
            let id = dtoui3(f64::from(value));
            let form = e.call(FORM_BY_ID, &args![id]).u32();
            if form != 0 && is_type(e, form, VTBL_DEBRIS) {
                e.mem.set_u32(field, form);
            }
        }
        4 | 14 | 47 | 48 | 49 => e.mem.set_u32(field, swap_rgb(dtoui3(f64::from(value)))),
        1 | 2 | 3 | 23..=27 | 67 | 69 | 70 => e.mem.set_u32(field, dtoui3(f64::from(value))),
        _ => e.mem.set_f32(field, value),
    }
    a.set_result(e, 1.0);
    handled(true)
}

// ---- message icons ----

/// `TESBipedModelForm::messageIcon` (+0xA4, male then female, 0x10 each), a `BGSMessageIcon`'s
/// `TESIcon` (+4) and that `TESTexture`'s name (+4, a `BSStringT`).
const BIPED_MESSAGE_ICONS: u32 = 0xa4;
const MESSAGE_ICON_SIZE: u32 = 0x10;
const MESSAGE_ICON_TEXTURE: u32 = 4;
const TEXTURE_NAME: u32 = 4;
/// `BGSMessageIcon`'s RTTI type descriptor.
const BGS_MESSAGE_ICON: u32 = 0x0118_3234;
/// `TESTexture::SetTextureName` (`00489100`, `thiscall`, the path).
const SET_TEXTURE_NAME: u32 = 0x0048_9100;
/// The game's empty text (`01011584`), standing in for JohnnyGuitar's own `""` literal.
const EMPTY_TEXT: u32 = 0x0101_1584;

/// The form's message icon texture: a biped model form's of the sex (0 male, 1 female, none for
/// another number), else a `BGSMessageIcon`'s own, whatever the sex.
fn message_icon(e: &mut Engine, form: u32, female: u32) -> Option<u32> {
    let biped = dynamic_cast(e, form, rtti::TES_FORM, rtti::TES_BIPED_MODEL_FORM);
    if biped != 0 {
        return (female <= 1).then(|| {
            biped + BIPED_MESSAGE_ICONS + MESSAGE_ICON_SIZE * female + MESSAGE_ICON_TEXTURE
        });
    }
    let icon = dynamic_cast(e, form, rtti::TES_FORM, BGS_MESSAGE_ICON);
    (icon != 0).then(|| icon + MESSAGE_ICON_TEXTURE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetMessageIconPath_Execute.
/// The form's message icon ([`message_icon`]) set to the path (JohnnyGuitar's `MAX_PATH` buffer:
/// [`nvse::commands::arg_in_buffer`]); the result 1. A form without one: the result 0. nv-rs sets
/// nothing, the result 0, for a biped model form with a sex other than 0 or 1, which 5.28 writes
/// past the two icons.
fn set_message_icon_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 0, 260, "SetMessageIconPath");
    let (form, female) = (read.form(1), read.int(2, 0));
    if read.ok && form != 0 {
        if let Some(texture) = message_icon(e, form, female) {
            with_text(e, &path, |e, at| {
                e.call(SET_TEXTURE_NAME, &args![texture, at]);
            });
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetMessageIconPath_Execute.
/// The form's message icon path ([`message_icon`], "" for a texture without a name) as the string
/// result, echoed `GetMessageIconPath >> %s`. A form without a message icon: echoed with a null
/// text and assigned "", as xNVSE assigns one. A failed read or no form assigns nothing. nv-rs
/// answers a biped model form with a sex other than 0 or 1 as a form without an icon, where 5.28
/// reads past the two icons.
fn get_message_icon_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (form, female) = (read.form(0), read.int(1, 0));
    if !(read.ok && form != 0) {
        return handled(true);
    }
    let path = message_icon(e, form, female).map_or(0, |texture| {
        match e.mem.u32(texture + TEXTURE_NAME) {
            0 => EMPTY_TEXT,
            name => name,
        }
    });
    console_echo(e, "GetMessageIconPath >> %s", &[path]);
    let text = if path == 0 {
        Vec::new()
    } else {
        e.mem.cstr(path)
    };
    assign_to_string_var(e, &a, &text);
    handled(true)
}

// ---- factions ----

/// `TESFaction::factionFlags` (+0x34).
const FACTION_FLAGS: u32 = 0x34;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetFactionFlags_Execute.
/// The faction's flags (the whole word) set to the number; the result 1. Not a faction: the
/// result 0.
fn set_faction_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (faction, flags) = (read.form(0), read.int(1, 0));
    if read.ok && faction != 0 && is_type(e, faction, VTBL_FACTION) {
        e.mem.set_u32(faction + FACTION_FLAGS, flags);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- camera shots ----

/// `BGSCameraShot::kData` (+0x38), whose words JohnnyGuitar's traits 0 to 8 name: the action,
/// location and target (traits 0 to 2, +0, +4, +8, whole numbers), then past the flags (+0xC)
/// the player, target and global time multipliers, the maximum and minimum time and the target
/// percentage between the actors (traits 3 to 8, floats from +0x10).
const SHOT_DATA: u32 = 0x38;
const SHOT_TRAITS: u32 = 9;
const SHOT_WHOLE_TRAITS: u32 = 3;

/// The address of the camera shot's trait (0 to 8).
fn shot_trait(shot: u32, which: u32) -> u32 {
    let flags = u32::from(which >= SHOT_WHOLE_TRAITS);
    shot + SHOT_DATA + 4 * (which + flags)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCameraShotTraitNumeric_Execute.
/// The camera shot's trait ([`SHOT_DATA`]), echoed `GetCameraShotTraitNumeric %d >> %.2f`. Not a
/// camera shot or a trait out of range: the result 0, no echo.
fn get_camera_shot_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shot, which) = (read.form(0), read.int(1, u32::MAX));
    if !(read.ok && shot != 0 && is_type(e, shot, VTBL_CAMERA_SHOT) && which < SHOT_TRAITS) {
        return handled(true);
    }
    let at = shot_trait(shot, which);
    let value = if which < SHOT_WHOLE_TRAITS {
        f64::from(e.mem.u32(at) as i32)
    } else {
        f64::from(e.mem.f32(at))
    };
    a.set_result(e, value);
    console_echo(
        e,
        "GetCameraShotTraitNumeric %d >> %.2f",
        &args![which, value],
    );
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetCameraShotTraitNumeric_Execute.
/// The camera shot's trait ([`SHOT_DATA`]) set from the value (a whole one converted as MSVC
/// does); the result 1, also for a trait out of range, which sets nothing. Not a camera shot: the
/// result 0.
fn set_camera_shot_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shot, which, value) = (read.form(0), read.int(1, u32::MAX), read.float(2, 0.0));
    if !(read.ok && shot != 0 && is_type(e, shot, VTBL_CAMERA_SHOT)) {
        return handled(true);
    }
    a.set_result(e, 1.0);
    if which < SHOT_WHOLE_TRAITS {
        let whole = f64_to_i32(f64::from(value));
        e.mem.set_u32(shot_trait(shot, which), whole as u32);
    } else if which < SHOT_TRAITS {
        e.mem.set_f32(shot_trait(shot, which), value);
    }
    handled(true)
}

// ---- scale ----

/// The form types (`TESForm +4`) `TESNPC` and `TESCreature`, `TESNPC::height` (+0x1F4) and
/// `TESCreature::baseScale` (+0x13C).
const NPC_TYPE: u8 = 0x2a;
const CREATURE_TYPE: u8 = 0x2b;
const NPC_HEIGHT: u32 = 0x1f4;
const CREATURE_BASE_SCALE: u32 = 0x13c;
/// `TESObjectREFR::GetScale` (`00567400`, `thiscall`).
const REFR_SCALE: u32 = 0x0056_7400;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBaseScale_Eval.
/// An NPC's height or a creature's base scale (0 for any other form, a reference included);
/// without a form, the calling reference's `GetScale`; 0 with neither.
fn base_scale(e: &mut Engine, this_obj: u32, form: u32) -> f64 {
    if form != 0 {
        let at = match e.mem.u8(form + 4) {
            NPC_TYPE => NPC_HEIGHT,
            CREATURE_TYPE => CREATURE_BASE_SCALE,
            _ => return 0.0,
        };
        f64::from(e.mem.f32(form + at))
    } else if this_obj != 0 {
        f64::from(e.call(REFR_SCALE, &args![this_obj]).f32())
    } else {
        0.0
    }
}

fn get_base_scale_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = base_scale(e, a.this_obj, a.arg1);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBaseScale_Execute.
/// [`base_scale`] of the optional form, echoed `GetBaseScale : %0.2f`. A failed read leaves the
/// result as it was.
fn get_base_scale(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let v = base_scale(e, a.this_obj, read.form(0));
    a.set_result(e, v);
    console_echo(e, "GetBaseScale : %0.2f", &args![v]);
    handled(true)
}

// ---- quests ----

/// `TESQuest`'s flags (+0x3C) and the failed one.
const QUEST_FLAGS: u32 = 0x3c;
const QUEST_FAILED: u8 = 0x40;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetQuestFailed_Eval.
/// 1 for a quest flagged failed, else (or without a quest) 0.
fn quest_failed(e: &Engine, quest: u32) -> f64 {
    let failed = quest != 0 && e.mem.u8(quest + QUEST_FLAGS) & QUEST_FAILED != 0;
    f64::from(u8::from(failed))
}

fn get_quest_failed_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = quest_failed(e, a.arg1);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetQuestFailed_Execute.
/// [`quest_failed`] of the quest, echoed `GetQuestFailed >> %.2f` (after a failed read too).
fn get_quest_failed(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let quest = if read.ok { read.form(0) } else { 0 };
    let v = quest_failed(e, quest);
    a.set_result(e, v);
    console_echo(e, "GetQuestFailed >> %.2f", &args![v]);
    handled(true)
}

// ---- perks ----

/// `TESDataHandler`'s singleton (`*011C3F2C`) and its perks (+0x178, a `BSSimpleList<BGSPerk*>`,
/// its first node in place).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const PERKS: u32 = 0x178;
/// `BGSPerk::data` (+0x38: trait, minimum level, ranks, playable, a byte each) and its
/// conditions (+0x40, a `ConditionList`); a `Condition`'s function (+8) and the one
/// JohnnyGuitar's `IsApplicable` asks on its own (0x46).
const PERK_IS_TRAIT: u32 = 0x38;
const PERK_MIN_LEVEL: u32 = 0x39;
const PERK_RANKS: u32 = 0x3a;
const PERK_IS_PLAYABLE: u32 = 0x3b;
const PERK_CONDITIONS: u32 = 0x40;
const CONDITION_FUNCTION: u32 = 8;
const APPLICABLE_FUNCTION: u32 = 0x46;
/// `PlayerCharacter`'s singleton (`*011DEA3C`), its `ActorValueOwner` (+0xA4) with `GetLevel`
/// (vtable +0x28, a `UInt16`) and `Actor::GetPerkRank` (vtable +0x4A0: the perk and the
/// alternate flag).
const PLAYER: u32 = 0x011d_ea3c;
const ACTOR_VALUE_OWNER: u32 = 0xa4;
const GET_LEVEL: u32 = 0x28;
const GET_PERK_RANK: u32 = 0x4a0;
/// `Condition::Evaluate` (`00681600`, `thiscall`: the subject, the target, the out byte) and
/// `ConditionList::Evaluate` (`00680C60`, `thiscall`: those and a last flag).
const CONDITION_EVALUATE: u32 = 0x0068_1600;
const CONDITIONS_EVALUATE: u32 = 0x0068_0c60;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp: IsApplicable.
/// Every one of the perk's conditions of function 0x46 holds for the player.
fn is_applicable(e: &mut Engine, perk: u32) -> bool {
    let mut node = perk + PERK_CONDITIONS;
    if e.mem.u32(node) == 0 {
        return true;
    }
    while node != 0 {
        let condition = e.mem.u32(node);
        if e.mem.u32(condition + CONDITION_FUNCTION) == APPLICABLE_FUNCTION {
            let player = e.mem.u32(PLAYER);
            let holds = e.with_stack(4, |e, out| {
                e.call(CONDITION_EVALUATE, &args![condition, player, 0u32, out])
                    .bool()
            });
            if !holds {
                return false;
            }
        }
        node = e.mem.u32(node + 4);
    }
    true
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetAvailablePerks_Execute.
/// Whether the player can take the perk now: playable, of a minimum level above 0 and no more
/// than the player's, a rank left, not a trait, [`is_applicable`] and its conditions holding.
fn is_available(e: &mut Engine, perk: u32) -> bool {
    if e.mem.u8(perk + PERK_IS_PLAYABLE) == 0 {
        return false;
    }
    let min_level = u32::from(e.mem.u8(perk + PERK_MIN_LEVEL));
    if min_level == 0 {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    let level = e
        .vcall(player + ACTOR_VALUE_OWNER, GET_LEVEL, &args![])
        .u32()
        & 0xffff;
    if min_level > level {
        return false;
    }
    let rank = e.vcall(player, GET_PERK_RANK, &args![perk, 0u32]).u32() as u8;
    if rank >= e.mem.u8(perk + PERK_RANKS)
        || e.mem.u8(perk + PERK_IS_TRAIT) != 0
        || !is_applicable(e, perk)
    {
        return false;
    }
    e.with_stack(4, |e, out| {
        let list = perk + PERK_CONDITIONS;
        e.call(CONDITIONS_EVALUATE, &args![list, player, 0u32, out, 0u32])
            .bool()
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetAvailablePerks_Execute.
/// A new array (xNVSE's `CreateArray`, the calling script's) of the [`is_available`] perks, in the
/// data handler's order; the result its id, also when empty.
fn get_available_perks(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let owner = vars::script_mod_index(e, a.script);
    let array = vars::create_array(e, KEY_NUMBER, true, owner);
    let mut count = 0u32;
    let mut node = e.mem.u32(DATA_HANDLER) + PERKS;
    while node != 0 {
        let (perk, next) = (e.mem.u32(node), e.mem.u32(node + 4));
        if perk == 0 && next == 0 {
            break;
        }
        node = next;
        if is_available(e, perk) {
            let id = e.mem.u32(perk + 0xc);
            vars::set_element(e, array, &Key::Number(f64::from(count)), Value::Form(id));
            count += 1;
        }
    }
    a.set_result(e, f64::from(array as i32));
    handled(true)
}

#[cfg(test)]
#[path = "fn_form_tests.rs"]
mod tests;
