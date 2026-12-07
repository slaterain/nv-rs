//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the getters and setters of how things look
//! that pair with `fn_form`'s setters: an interior cell's lighting (`GetInteriorLightingTraitNumeric`),
//! an image space modifier's `animable` flag (`GetIMODAnimatable`, `SetIMODAnimatable`), a body part's
//! node and name strings (`GetBodyPartTraitString`), an effect shader's data and texture paths
//! (`GetEffectShaderTraitNumeric`, `GetEffectShaderTexturePath`, `SetEffectShaderTexturePath`) and a
//! lighting template's values (`GetLightingTemplateTraitNumeric`, `SetLightingTemplateTraitNumeric`),
//! with the two lighting template cell commands, which JohnnyGuitar leaves empty.
//!
//! A string result of `""` stands for JohnnyGuitar's `g_strInterface->Assign(..., nullptr)`: xNVSE's
//! source is not at hand to say what that assigns, and the commands are made to answer a string.

use super::{is_type, swap_rgb, SHADER_DATA, SHADER_TRAITS, VTBL_CELL, VTBL_EFFECT_SHADER};
use super::{CELL_FLAGS, CELL_INTERIOR, CELL_LIGHTING, SHADER_ADDON_MODELS};
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::string::{assign_to_string_var, dtoui3};
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_INTERIOR_LIGHTING_TRAIT_NUMERIC, get_interior_lighting_trait_numeric, None),
    (GET_IMOD_ANIMATABLE, get_imod_animatable, None),
    (SET_IMOD_ANIMATABLE, set_imod_animatable, None),
    (GET_BODY_PART_TRAIT_STRING, get_body_part_trait_string, None),
    (GET_EFFECT_SHADER_TRAIT_NUMERIC, get_effect_shader_trait_numeric, None),
    (GET_EFFECT_SHADER_TEXTURE_PATH, get_effect_shader_texture_path, None),
    (SET_EFFECT_SHADER_TEXTURE_PATH, set_effect_shader_texture_path, None),
    (GET_LIGHTING_TEMPLATE_TRAIT_NUMERIC, get_lighting_template_trait_numeric, None),
    (SET_LIGHTING_TEMPLATE_TRAIT_NUMERIC, set_lighting_template_trait_numeric, None),
    (GET_LIGHTING_TEMPLATE_CELL, get_lighting_template_cell, None),
    (SET_LIGHTING_TEMPLATE_CELL, set_lighting_template_cell, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_INTERIOR_LIGHTING_TRAIT_NUMERIC: u32 = 0x310b;
pub(crate) const GET_IMOD_ANIMATABLE: u32 = 0x3112;
pub(crate) const SET_IMOD_ANIMATABLE: u32 = 0x3113;
pub(crate) const GET_BODY_PART_TRAIT_STRING: u32 = 0x3192;
pub(crate) const GET_EFFECT_SHADER_TRAIT_NUMERIC: u32 = 0x31a8;
pub(crate) const GET_EFFECT_SHADER_TEXTURE_PATH: u32 = 0x31aa;
pub(crate) const SET_EFFECT_SHADER_TEXTURE_PATH: u32 = 0x31ab;
pub(crate) const GET_LIGHTING_TEMPLATE_TRAIT_NUMERIC: u32 = 0x31cc;
pub(crate) const SET_LIGHTING_TEMPLATE_TRAIT_NUMERIC: u32 = 0x31cd;
pub(crate) const GET_LIGHTING_TEMPLATE_CELL: u32 = 0x31ce;
pub(crate) const SET_LIGHTING_TEMPLATE_CELL: u32 = 0x31cf;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_*`, `nvse/GameForms.h` (JohnnyGuitar NVSE); each named so by its RTTI in the exe).
const VTBL_IMAGE_SPACE_MODIFIER: u32 = 0x0102_d97c;
const VTBL_LIGHTING_TEMPLATE: u32 = 0x0102_cd94;
/// `BGSBodyPartData`'s form type (`FORM_TYPE::BGSBodyPartData`, what `IS_ID` compares the byte at
/// +4 with).
const FORM_TYPE_BODY_PART_DATA: u8 = 0x57;

// ---- interior lighting ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetInteriorLightingTraitNumeric_Execute.
/// The interior cell's lighting trait (0 to 15, as `SetInteriorLightingTraitNumeric` numbers them)
/// as the result, echoed `GetInteriorLightingTraitNumeric %d >> %.2f` in console mode. Not a cell,
/// an exterior or a trait out of range: the result 0, no echo; so too an interior without lighting
/// data, which JohnnyGuitar reads through unchecked.
fn get_interior_lighting_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (cell, which) = (read.form(0), read.int(1, u32::MAX) as i32);
    if !(read.ok && cell != 0 && is_type(e, cell, VTBL_CELL)) {
        return handled(true);
    }
    if e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR == 0 || !(0..=15).contains(&which) {
        return handled(true);
    }
    let data = e.mem.u32(cell + CELL_LIGHTING);
    if data == 0 {
        return handled(true);
    }
    let value = match which {
        0 => f64::from(e.mem.u8(data)),
        1 => f64::from(e.mem.u8(data + 1)),
        2 => f64::from(e.mem.u8(data + 2)),
        3 => f64::from(e.mem.u8(data + 4)),
        4 => f64::from(e.mem.u8(data + 5)),
        5 => f64::from(e.mem.u8(data + 6)),
        6 => f64::from(e.mem.u32(data + 0x14) as i32),
        7 => f64::from(e.mem.u32(data + 0x18) as i32),
        8 => f64::from(e.mem.f32(data + 0x1c)),
        9 => f64::from(e.mem.u8(data + 8)),
        10 => f64::from(e.mem.u8(data + 9)),
        11 => f64::from(e.mem.u8(data + 0xa)),
        12 => f64::from(e.mem.f32(data + 0xc)),
        13 => f64::from(e.mem.f32(data + 0x10)),
        14 => f64::from(e.mem.f32(data + 0x24)),
        _ => f64::from(e.mem.f32(data + 0x20)),
    };
    a.set_result(e, value);
    console_echo(
        e,
        "GetInteriorLightingTraitNumeric %d >> %.2f",
        &args![which as u32, value],
    );
    handled(true)
}

// ---- image space modifiers ----

/// `TESImageSpaceModifier::animable` (+0x20).
const IMOD_ANIMABLE: u32 = 0x20;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetIMODAnimatable_Execute.
/// The image space modifier's animable byte as the result, echoed `GetIMODAnimatable >> %.f`.
/// Not an image space modifier: the result is left as it was.
fn get_imod_animatable(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let imod = read.form(0);
    if read.ok && imod != 0 && is_type(e, imod, VTBL_IMAGE_SPACE_MODIFIER) {
        let value = f64::from(e.mem.u8(imod + IMOD_ANIMABLE));
        a.set_result(e, value);
        console_echo(e, "GetIMODAnimatable >> %.f", &args![value]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetIMODAnimatable_Execute.
/// The image space modifier's animable byte set to 0 or 1; the result 1, echoed
/// `SetIMODAnimatable >> %d` with the byte. Not an image space modifier or another value: the
/// result is left as it was.
fn set_imod_animatable(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (imod, value) = (read.form(0), read.int(1, 0));
    if read.ok && imod != 0 && is_type(e, imod, VTBL_IMAGE_SPACE_MODIFIER) && value <= 1 {
        e.mem.set_u8(imod + IMOD_ANIMABLE, value as u8);
        a.set_result(e, 1.0);
        console_echo(e, "SetIMODAnimatable >> %d", &args![value]);
    }
    handled(true)
}

// ---- body parts ----

/// `BGSBodyPartData::bodyParts` (+0x34, fifteen `BGSBodyPart` pointers) and the `BSString`s of a
/// `BGSBodyPart` (8 bytes each: the text, its length, its capacity): `partNode` (+4), `VATSTarget`
/// (+0xC), `startNode` (+0x14), `partName` (+0x1C) and `targetBone` (+0x24).
const BODY_PARTS: u32 = 0x34;
const BODY_PART_COUNT: u32 = 15;
const BODY_PART_STRINGS: u32 = 4;
const BS_STRING_SIZE: u32 = 8;
const BODY_PART_TRAITS: u32 = 5;

/// The text of the `BSString` at `at`, empty for none.
fn bs_text(e: &Engine, at: u32) -> Vec<u8> {
    match e.mem.u32(at) {
        0 => Vec::new(),
        data => e.mem.cstr(data),
    }
}

/// `BSString::GetLength`: the length word, or the text's own length when it is 0xFFFF.
fn bs_string_length(e: &Engine, at: u32) -> u32 {
    let length = u32::from(e.mem.u16(at + 4));
    if length == 0xffff {
        return bs_text(e, at).len() as u32;
    }
    length
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBodyPartTraitString_Execute.
/// The body part's string trait (1 to 5: part node, VATS target, start node, part name, target
/// bone) as the string result, `""` for an empty one, trait 0 or above 5, a part (0 to 14) the data
/// does not have, a part number out of range, or a form that is not a body part data (`IS_ID`).
/// A failed read or no form assigns nothing; the result is then 0.
fn get_body_part_trait_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let data = read.form(0);
    if !(read.ok && data != 0) {
        return handled(true);
    }
    let (part, which) = (read.int(1, u32::MAX), read.int(2, u32::MAX));
    let mut text = Vec::new();
    if e.mem.u8(data + 4) == FORM_TYPE_BODY_PART_DATA
        && part < BODY_PART_COUNT
        && which <= BODY_PART_TRAITS
    {
        let body_part = e.mem.u32(data + BODY_PARTS + 4 * part);
        if body_part != 0 && which != 0 {
            let at = body_part + BODY_PART_STRINGS + BS_STRING_SIZE * (which - 1);
            if bs_string_length(e, at) != 0 {
                text = bs_text(e, at);
            }
        }
    }
    assign_to_string_var(e, &a, &text);
    handled(true)
}

// ---- effect shaders ----

/// `TESEffectShader`'s textures (`TESTexture`, 0xC each: the vtable, then the path's `BSString`):
/// `fillTexture` (+0x14C), `particleShaderTexture` (+0x158) and `holesTexture` (+0x164), after the
/// 77 data words.
const SHADER_TEXTURES: u32 = SHADER_DATA + 4 * SHADER_TRAITS;
const TEXTURE_SIZE: u32 = 0xc;
const TEXTURE_PATH: u32 = 4;
const SHADER_TEXTURE_COUNT: u32 = 3;
/// `MemoryManager::Allocate` (`00AA3E40`, `thiscall` on the manager): `BSMemory::malloc`.
const ALLOCATE: u32 = 0x00aa_3e40;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetEffectShaderTraitNumeric_Execute.
/// The effect shader's data word of the trait (0 to 76; the kinds as `SetEffectShaderTraitNumeric`
/// sorts them) as the result: the flags byte, a colour given back as `0xRRGGBB`, a whole number,
/// the debris' form id (0 for none, where JohnnyGuitar reads through the null) or the float.
/// Echoed `GetEffectShaderTraitNumeric %d >> 0x%X` for a colour, `%d >> %.2f` for the rest. Not an
/// effect shader or a trait above 76: the result 0.
fn get_effect_shader_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shader, which) = (read.form(0), read.int(1, u32::MAX));
    if !(read.ok && shader != 0 && is_type(e, shader, VTBL_EFFECT_SHADER) && which < SHADER_TRAITS)
    {
        return handled(true);
    }
    let field = shader + SHADER_DATA + 4 * which;
    let value = match which {
        0 => f64::from(e.mem.u8(field)),
        SHADER_ADDON_MODELS => {
            let debris = e.mem.u32(field);
            if debris == 0 {
                0.0
            } else {
                f64::from(e.mem.u32(debris + 0xc))
            }
        }
        4 | 14 | 47 | 48 | 49 => {
            let color = swap_rgb(e.mem.u32(field));
            a.set_result(e, f64::from(color));
            console_echo(
                e,
                "GetEffectShaderTraitNumeric %d >> 0x%X",
                &args![which, color],
            );
            return handled(true);
        }
        1 | 2 | 3 | 23..=27 | 67 | 69 | 70 => f64::from(e.mem.u32(field)),
        _ => f64::from(e.mem.f32(field)),
    };
    a.set_result(e, value);
    console_echo(
        e,
        "GetEffectShaderTraitNumeric %d >> %.2f",
        &args![which, value],
    );
    handled(true)
}

/// The `TESTexture` of the effect shader's texture 0 to 2.
fn shader_texture(shader: u32, which: u32) -> Option<u32> {
    (which < SHADER_TEXTURE_COUNT).then(|| shader + SHADER_TEXTURES + TEXTURE_SIZE * which)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetEffectShaderTexturePath_Execute.
/// The path of the effect shader's texture (0 fill, 1 particle shader, 2 holes) as the string
/// result, `""` for none. Not an effect shader or another texture: nothing assigned, the result 0.
fn get_effect_shader_texture_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shader, which) = (read.form(0), read.int(1, u32::MAX));
    if read.ok && shader != 0 && is_type(e, shader, VTBL_EFFECT_SHADER) {
        if let Some(texture) = shader_texture(shader, which) {
            let text = bs_text(e, texture + TEXTURE_PATH);
            assign_to_string_var(e, &a, &text);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSStringT.inl:
// BSStringT::Set.
/// The `BSString` at `at` set to the text: a buffer of the text's length and 1 (from the game's
/// heap) when the text outgrows the capacity, the old one freed; the text copied over the buffer
/// when it fits; an empty text frees the buffer and leaves none. The length word is set last.
fn bs_string_set(e: &mut Engine, at: u32, text: &[u8]) {
    let length = text.len() as u32;
    if length > u32::from(e.mem.u16(at + 6)) {
        let old = e.mem.u32(at);
        let data = e
            .call(
                ALLOCATE,
                &args![engine_core::units::platform::MEMORY_MANAGER, length + 1],
            )
            .u32();
        e.mem.set_u32(at, data);
        e.mem.write(data, text);
        e.mem.set_u8(data + length, 0);
        if old != 0 {
            super::heap_free(e, old);
        }
        e.mem.set_u16(at + 6, length.min(0xffff) as u16);
    } else if length != 0 {
        let data = e.mem.u32(at);
        e.mem.write(data, text);
        e.mem.set_u8(data + length, 0);
    } else {
        let old = e.mem.u32(at);
        if old != 0 {
            super::heap_free(e, old);
        }
        e.mem.set_u32(at, 0);
        e.mem.set_u16(at + 6, 0);
    }
    e.mem.set_u16(at + 4, length.min(0xffff) as u16);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetEffectShaderTexturePath_Execute.
/// The path of the effect shader's texture (0 fill, 1 particle shader, 2 holes) set to the text;
/// the result 1. Not an effect shader or another texture: the result 0. JohnnyGuitar reads the
/// path into a `MAX_PATH` buffer, which a longer one runs past; read whole
/// (`NV_NVSE_LIST_GUARD`), it is set whole.
fn set_effect_shader_texture_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (shader, which) = (read.form(0), read.int(1, u32::MAX));
    let path = nvse::commands::arg_in_buffer(e, &read, 2, 260, "SetEffectShaderTexturePath");
    if read.ok && shader != 0 && is_type(e, shader, VTBL_EFFECT_SHADER) {
        if let Some(texture) = shader_texture(shader, which) {
            bs_string_set(e, texture + TEXTURE_PATH, &path);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// ---- lighting templates ----

/// `BGSLightingTemplate`'s `ambientRGB` (+0x18), `directionalRGB` (+0x1C) and `fogRGB` (+0x20), a
/// byte each for red, green and blue; `fogNear` (+0x24), `fogFar` (+0x28); `directionalXY` (+0x2C)
/// and `directionalZ` (+0x30), whole numbers; `directionalFade` (+0x34), `fogClipDist` (+0x38) and
/// `fogPower` (+0x3C), floats.
const TEMPLATE_AMBIENT: u32 = 0x18;
const TEMPLATE_DIRECTIONAL: u32 = 0x1c;
const TEMPLATE_FOG: u32 = 0x20;

/// How a lighting template's trait (1 to 16) is stored.
enum Stored {
    Byte(u32),
    Whole(u32),
    Float(u32),
}

/// Where the lighting template's trait (1 to 16) lives; none above 16 (or 0).
fn template_field(which: u32) -> Option<Stored> {
    Some(match which {
        1..=3 => Stored::Byte(TEMPLATE_AMBIENT + which - 1),
        4..=6 => Stored::Byte(TEMPLATE_DIRECTIONAL + which - 4),
        7..=9 => Stored::Byte(TEMPLATE_FOG + which - 7),
        10 => Stored::Float(0x24),
        11 => Stored::Float(0x28),
        12 => Stored::Whole(0x2c),
        13 => Stored::Whole(0x30),
        14 => Stored::Float(0x34),
        15 => Stored::Float(0x38),
        16 => Stored::Float(0x3c),
        _ => return None,
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetLightingTemplateTraitNumeric_Execute.
/// The lighting template's trait (1 to 16) set to the value: the colour bytes (converted as MSVC
/// does), the whole numbers or the floats. The result stays 0, as JohnnyGuitar leaves it. Not a
/// lighting template or trait 0 or above 16: nothing set.
fn set_lighting_template_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (template, which, value) = (read.form(0), read.int(1, 0), read.float(2, 0.0));
    if !(read.ok && template != 0 && is_type(e, template, VTBL_LIGHTING_TEMPLATE)) {
        return handled(true);
    }
    match template_field(which) {
        Some(Stored::Byte(at)) => e
            .mem
            .set_u8(template + at, f64_to_i32(f64::from(value)) as u8),
        Some(Stored::Whole(at)) => e.mem.set_u32(template + at, dtoui3(f64::from(value))),
        Some(Stored::Float(at)) => e.mem.set_f32(template + at, value),
        None => {}
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetLightingTemplateTraitNumeric_Execute.
/// The lighting template's trait (1 to 16, as `SetLightingTemplateTraitNumeric` numbers them) as
/// the result, echoed `GetLightingTemplateTraitNumeric %d >> %f`. Not a lighting template or trait
/// 0 or above 16: the result 0, no echo.
fn get_lighting_template_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (template, which) = (read.form(0), read.int(1, 0));
    if !(read.ok && template != 0 && is_type(e, template, VTBL_LIGHTING_TEMPLATE)) {
        return handled(true);
    }
    let Some(field) = template_field(which) else {
        return handled(true);
    };
    let value = match field {
        Stored::Byte(at) => f64::from(e.mem.u8(template + at)),
        Stored::Whole(at) => f64::from(e.mem.u32(template + at)),
        Stored::Float(at) => f64::from(e.mem.f32(template + at)),
    };
    a.set_result(e, value);
    console_echo(
        e,
        "GetLightingTemplateTraitNumeric %d >> %f",
        &args![which, value],
    );
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetLightingTemplateCell_Execute.
/// Nothing but the result 0: JohnnyGuitar's command is empty.
fn set_lighting_template_cell(e: &mut Engine, w: &[u32]) -> Ret {
    CommandArgs::new(w).set_result(e, 0.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetLightingTemplateCell_Execute.
/// Nothing but the result 0: JohnnyGuitar's command is empty.
fn get_lighting_template_cell(e: &mut Engine, w: &[u32]) -> Ret {
    CommandArgs::new(w).set_result(e, 0.0);
    handled(true)
}

#[cfg(test)]
#[path = "visual_traits_tests.rs"]
mod tests;
