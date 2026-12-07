//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the form setters built so far: a weapon's
//! first-person objects (`SetWeapon1stPersonModel`) and world model (`SetWeaponWorldModelPath`), a
//! form's equip type (`SetEquipType`), an armor model's texture swaps (`ClearArmorAltTexture`), an
//! interior cell's lighting (`SetInteriorLightingTraitNumeric`) and an effect shader's data
//! (`SetEffectShaderTraitNumeric`). The other form commands are in the submodules, by topic:
//! weapons and armour ([`weapon_traits`]), lighting, image space modifiers, effect shaders and body
//! parts ([`visual_traits`]), idle markers and camera shots ([`idle_camera`]), notes ([`notes`]),
//! races and face gen ([`race_facegen`]), sounds and music ([`sounds_music`]), factions and quests
//! ([`factions_quests`]), effects and recipes ([`effects_recipes`]), references ([`references`]),
//! cells and worldspaces ([`cells`]), the barter menu's hidden items ([`barter`]), the
//! `CallPer…` commands ([`call_per_ref`]) and the model updates on JohnnyGuitar's task queue
//! ([`model_updates`]).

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
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::string::dtoui3;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_INTERIOR_LIGHTING_TRAIT_NUMERIC, set_interior_lighting_trait_numeric, None),
    (SET_WEAPON_1ST_PERSON_MODEL, set_weapon_1st_person_model, None),
    (SET_EQUIP_TYPE, set_equip_type, None),
    (SET_WEAPON_WORLD_MODEL_PATH, set_weapon_world_model_path, None),
    (SET_EFFECT_SHADER_TRAIT_NUMERIC, set_effect_shader_trait_numeric, None),
    (CLEAR_ARMOR_ALT_TEXTURE, clear_armor_alt_texture, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_INTERIOR_LIGHTING_TRAIT_NUMERIC: u32 = 0x310c;
pub(crate) const SET_WEAPON_1ST_PERSON_MODEL: u32 = 0x311f;
pub(crate) const SET_EQUIP_TYPE: u32 = 0x313e;
pub(crate) const SET_WEAPON_WORLD_MODEL_PATH: u32 = 0x3154;
pub(crate) const SET_EFFECT_SHADER_TRAIT_NUMERIC: u32 = 0x31a9;
pub(crate) const CLEAR_ARMOR_ALT_TEXTURE: u32 = 0x31dc;

// ---- the forms ----

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_*`, `nvse/GameForms.h` (JohnnyGuitar NVSE); each named so by its RTTI in the exe).
pub(crate) const VTBL_WEAPON: u32 = 0x0102_c51c;
pub(crate) const VTBL_STATIC: u32 = 0x0102_ba2c;
pub(crate) const VTBL_ARMOR: u32 = 0x0102_a62c;
pub(crate) const VTBL_CELL: u32 = 0x0102_e9b4;
pub(crate) const VTBL_EFFECT_SHADER: u32 = 0x0102_685c;
pub(crate) const VTBL_DEBRIS: u32 = 0x0102_4834;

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
        let size = (path.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, at| {
            e.mem.write(at.addr(), &path);
            e.mem.set_u8(at.addr() + path.len() as u32, 0);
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
        let equip = nvse::commands::dynamic_cast(
            e,
            object,
            nvse::commands::rtti::TES_FORM,
            nvse::commands::rtti::BGS_EQUIP_TYPE,
        );
        if equip != 0 {
            e.mem.set_u32(equip + EQUIP_TYPE, kind as u32);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// ---- armor texture swaps ----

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
/// `MemoryManager::Allocate` and `Deallocate` (`00AA3E40`, `00AA4060`, `thiscall` on the manager):
/// `BSMemory::malloc` and `BSMemory::free`; and a `ListNode`'s size.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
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

pub(crate) fn heap_allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(
        ALLOCATE,
        &args![engine_core::units::platform::MEMORY_MANAGER, size],
    )
    .u32()
}

pub(crate) fn heap_free(e: &mut Engine, block: u32) {
    e.call(
        DEALLOCATE,
        &args![engine_core::units::platform::MEMORY_MANAGER, block],
    );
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
    let node = heap_allocate(e, NODE_SIZE);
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

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_ClearArmorAltTexture_Execute.
/// The armor model's texture swaps (1 to 4: male, female biped; male, female world): -1 empties
/// the list, the result 1; an index takes the first swap of that index out of the list, the result
/// 1, or 0 when there is none. The swaps themselves stay allocated, as JohnnyGuitar leaves them.
/// Not an armor or another model: the result 0.
fn clear_armor_alt_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (armor, which, index) = (read.form(0), read.int(1, 0), read.int(2, (-2i32) as u32));
    if !(read.ok && armor != 0 && is_type(e, armor, VTBL_ARMOR)) {
        return handled(true);
    }
    let Some(model) = armor_model(armor, which) else {
        return handled(true);
    };
    let head = model + TEXTURE_LIST;
    if index as i32 == -1 {
        remove_all(e, head);
        a.set_result(e, 1.0);
        return handled(true);
    }
    let mut node = head;
    while node != 0 {
        let swap = e.mem.u32(node);
        if swap != 0 && e.mem.u32(swap + TEXTURE_INDEX) == index {
            remove(e, head, swap);
            a.set_result(e, 1.0);
            break;
        }
        node = e.mem.u32(node + 4);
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

#[cfg(test)]
#[path = "fn_form_tests.rs"]
mod tests;
