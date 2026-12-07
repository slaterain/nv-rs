//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): a race's flags (`GetRaceFlag`,
//! `SetRaceFlag`) and model paths (`GetRaceHeadModelPath`, `GetRaceBodyModelPath`), an armor's
//! facegen model flags (`GetFacegenModelFlag`, `SetFacegenModelFlag`) and an actor base's facegen
//! properties (`FaceGenGetNthProperty`, `FaceGenSetNthProperty`, `FaceGenRefreshAppearance`).

use super::super::{console_echo, Handlers};
use super::{is_type, ARMOR_BIPED_MODEL_FORM, BIPED_MODELS, MODEL_SIZE, VTBL_ARMOR};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_FACEGEN_MODEL_FLAG, get_facegen_model_flag, None),
    (SET_FACEGEN_MODEL_FLAG, set_facegen_model_flag, None),
    (GET_RACE_BODY_MODEL_PATH, get_race_body_model_path, None),
    (GET_RACE_HEAD_MODEL_PATH, get_race_head_model_path, None),
    (GET_RACE_FLAG, get_race_flag, None),
    (SET_RACE_FLAG, set_race_flag, None),
    (FACE_GEN_GET_NTH_PROPERTY, face_gen_get_nth_property, None),
    (FACE_GEN_SET_NTH_PROPERTY, face_gen_set_nth_property, None),
    (FACE_GEN_REFRESH_APPEARANCE, face_gen_refresh_appearance, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_FACEGEN_MODEL_FLAG: u32 = 0x313b;
pub(crate) const SET_FACEGEN_MODEL_FLAG: u32 = 0x313c;
pub(crate) const GET_RACE_BODY_MODEL_PATH: u32 = 0x313d;
pub(crate) const GET_RACE_HEAD_MODEL_PATH: u32 = 0x3140;
pub(crate) const GET_RACE_FLAG: u32 = 0x3148;
pub(crate) const SET_RACE_FLAG: u32 = 0x3149;
pub(crate) const FACE_GEN_GET_NTH_PROPERTY: u32 = 0x31a1;
pub(crate) const FACE_GEN_SET_NTH_PROPERTY: u32 = 0x31a2;
pub(crate) const FACE_GEN_REFRESH_APPEARANCE: u32 = 0x31a3;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_TESRace`, `kVtbl_TESNPC`; each named so by its RTTI in the exe).
pub(crate) const VTBL_RACE: u32 = 0x0104_b4bc;
pub(crate) const VTBL_NPC: u32 = 0x0104_a2f4;

// ---- armor facegen flags ----

/// `TESModel::ucFaceGenFlags` (+0x14, after the path's `BSString` at +4 and the texture list at
/// +0xC; the model is 0x18 bytes): bit 0 head, 1 torso, 2 right hand, 3 left hand; and their count.
const MODEL_FACEGEN_FLAGS: u32 = 0x14;
const FACEGEN_FLAGS: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetFacegenModelFlag_Execute.
/// The armor's biped model (male 0, female 1) facegen flag (0 to 3) as 1 or 0, echoed
/// `GetFacegenModelFlag %i %i >> %.f` in console mode. Not an armor, a sex above 1 or a flag above
/// 3: the result 0, no echo.
fn get_facegen_model_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (armor, flag, female) = (read.form(0), read.int(1, u32::MAX), read.int(2, u32::MAX));
    if read.ok && armor != 0 && is_type(e, armor, VTBL_ARMOR) && female <= 1 && flag < FACEGEN_FLAGS
    {
        let model = armor + ARMOR_BIPED_MODEL_FORM + BIPED_MODELS + MODEL_SIZE * female;
        let set = (e.mem.u8(model + MODEL_FACEGEN_FLAGS) >> flag) & 1;
        let result = f64::from(set);
        a.set_result(e, result);
        console_echo(
            e,
            "GetFacegenModelFlag %i %i >> %.f",
            &args![flag, female, result],
        );
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetFacegenModelFlag_Execute.
/// The armor's biped model (male 0, female 1) facegen flag (0 to 3) set, or cleared for a zero
/// enable argument (`TESObjectARMO::SetFacegenFlag`); the result 1. Not an armor or a flag above
/// 3: the result 0. JohnnyGuitar indexes the two models by the sex unchecked, which for a sex
/// above 1 writes past them; here that is the result 0 and nothing written.
fn set_facegen_model_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (armor, flag) = (read.form(0), read.int(1, u32::MAX));
    let (female, enable) = (read.int(2, u32::MAX), read.int(3, 0));
    if read.ok && armor != 0 && is_type(e, armor, VTBL_ARMOR) && flag < FACEGEN_FLAGS && female <= 1
    {
        let model = armor + ARMOR_BIPED_MODEL_FORM + BIPED_MODELS + MODEL_SIZE * female;
        let at = model + MODEL_FACEGEN_FLAGS;
        let flags = e.mem.u8(at);
        let bit = 1u8 << flag;
        e.mem.set_u8(
            at,
            if enable != 0 {
                flags | bit
            } else {
                flags & !bit
            },
        );
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- races ----

/// `TESRace::raceFlags` (+0x70), `faceModels[2][8]` (+0xB0, 0xC0 a sex) and `bodyModels[2][3]`
/// (+0x338, 0x48 a sex), each `TESModel` 0x18 bytes (`nvse/nvse/GameForms.h`; the engine's
/// `tesrace.rs` indexes them so).
const RACE_FLAGS: u32 = 0x70;
const RACE_FACE_MODELS: u32 = 0xb0;
const RACE_BODY_MODELS: u32 = 0x338;
const RACE_MODEL_SIZE: u32 = 0x18;
/// `TESModel::GetModel` (vtable +0x14, taking only `this`).
const GET_MODEL: u32 = 0x14;

/// Where a race's models are: the first one's offset, a sex's size and the models of a sex.
struct Models {
    base: u32,
    sex_size: u32,
    count: u32,
}

const FACE_MODELS: Models = Models {
    base: RACE_FACE_MODELS,
    sex_size: 0xc0,
    count: 8,
};
const BODY_MODELS: Models = Models {
    base: RACE_BODY_MODELS,
    sex_size: 0x48,
    count: 3,
};

/// The path of the race's model `id` of the sex as `GetModel` answers it, assigned to the string
/// result and echoed (`command %i %i >> %s`); nothing for a path of none.
fn race_model_path(e: &mut Engine, w: &[u32], models: &Models, command: &str) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let race = read.form(0);
    let (id, female) = (read.int(1, u32::MAX), read.int(2, u32::MAX));
    if read.ok && race != 0 && is_type(e, race, VTBL_RACE) && female <= 1 && id < models.count {
        let model = race + models.base + models.sex_size * female + RACE_MODEL_SIZE * id;
        let path = e.vcall(model, GET_MODEL, &args![]).u32();
        if path != 0 {
            let text = e.mem.cstr(path);
            nvse::commands::string::assign_to_string_var(e, &a, &text);
            console_echo(
                e,
                &format!("{command} %i %i >> %s"),
                &args![id, female, path],
            );
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRaceHeadModelPath_Execute.
/// The path of the race's head model (0 to 7: head, ears, mouth, lower teeth, upper teeth, tongue,
/// left eye, right eye) of the sex (male 0, female 1) as the string result, echoed
/// `GetRaceHeadModelPath %i %i >> %s` in console mode. Not a race, an id or sex out of range or a
/// model without a path: no string assigned.
fn get_race_head_model_path(e: &mut Engine, w: &[u32]) -> Ret {
    race_model_path(e, w, &FACE_MODELS, "GetRaceHeadModelPath")
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRaceBodyModelPath_Execute.
/// The path of the race's body model (0 to 2: upper body, left hand, right hand) of the sex (male
/// 0, female 1) as the string result, echoed `GetRaceModelPath %i %i >> %s` in console mode (5.28's
/// text). Not a race, an id or sex out of range or a model without a path: no string assigned.
fn get_race_body_model_path(e: &mut Engine, w: &[u32]) -> Ret {
    race_model_path(e, w, &BODY_MODELS, "GetRaceModelPath")
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRaceFlag_Execute.
/// The race's flags masked with the bit (`raceFlags & 1 << bit`, the bit counted as the x86 `shl`
/// does, its low five bits), so the flag's own value, not 1; echoed `GetRaceFlag >> %.f` in console
/// mode. Not a race: the result 0, no echo.
fn get_race_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (race, bit) = (read.form(0), read.int(1, 0));
    if read.ok && race != 0 && is_type(e, race, VTBL_RACE) {
        let result = f64::from(e.mem.u32(race + RACE_FLAGS) & 1u32.wrapping_shl(bit));
        a.set_result(e, result);
        console_echo(e, "GetRaceFlag >> %.f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetRaceFlag_Execute.
/// The race's flag bit (counted as the x86 `shl` does, its low five bits) set, or cleared for a
/// zero argument; the result 1. Not a race: the result 0.
fn set_race_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (race, bit, set) = (read.form(0), read.int(1, 0), read.int(2, 0));
    if read.ok && race != 0 && is_type(e, race, VTBL_RACE) {
        let mask = 1u32.wrapping_shl(bit);
        let flags = e.mem.u32(race + RACE_FLAGS);
        let flags = if set != 0 {
            flags | mask
        } else {
            flags & !mask
        };
        e.mem.set_u32(race + RACE_FLAGS, flags);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- facegen properties ----

/// `TESNPC_GetFaceGenData` (`00601800`, `thiscall`: the actor base; the engine's `tesrace.rs`
/// calls it for the same data), the property getter (`00652230`, `cdecl`: the data, the major and
/// minor index, the property; the result in `ST0`), the setter (`00652320`, `cdecl`: the data, the
/// major index, the list, the property, the float) and `Character`'s appearance refresh
/// (`008D3FA0`, `thiscall`).
const GET_FACEGEN_DATA: u32 = 0x0060_1800;
const FACEGEN_GET_PROPERTY: u32 = 0x0065_2230;
const FACEGEN_SET_PROPERTY: u32 = 0x0065_2320;
const REFRESH_APPEARANCE: u32 = 0x008d_3fa0;
/// `TESObjectREFR::IsCharacter` (vtable +0x218).
const IS_CHARACTER: u32 = 0x218;
const PROPERTY_LISTS: u32 = 3;

/// The property's major index and the list's minor one, as JohnnyGuitar derives them:
/// `(property - list % 2) / 2` and `list % 2` (unsigned, wrapping).
fn property_indices(list: u32, property: u32) -> (u32, u32) {
    let minor = list % 2;
    (property.wrapping_sub(minor) / 2, minor)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_FaceGenGetNthProperty_Execute.
/// The actor base's facegen property of the list (0 to 2) as the result, echoed
/// `GetFaceGenNthProperty %.2f` in console mode. Not an NPC, a list above 2 or an NPC without
/// facegen data: the result 0, no echo.
fn face_gen_get_nth_property(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (npc, list, property) = (read.form(0), read.int(1, 0), read.int(2, 0));
    if read.ok && npc != 0 && is_type(e, npc, VTBL_NPC) && list < PROPERTY_LISTS {
        let (major, minor) = property_indices(list, property);
        let data = e.call(GET_FACEGEN_DATA, &args![npc]).u32();
        if data != 0 {
            let value = e
                .call(FACEGEN_GET_PROPERTY, &args![data, major, minor, property])
                .f32();
            let result = f64::from(value);
            a.set_result(e, result);
            console_echo(e, "GetFaceGenNthProperty %.2f", &args![result]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_FaceGenSetNthProperty_Execute.
/// The actor base's facegen property of the list (0 to 2) set to the float; the result 1, echoed
/// `SetFaceGenNthProperty called` in console mode. Not an NPC, a list above 2 or an NPC without
/// facegen data: the result 0, no echo.
fn face_gen_set_nth_property(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (npc, list, property) = (read.form(0), read.int(1, 0), read.int(2, 0));
    let value = read.float(3, 0.0);
    if read.ok && npc != 0 && is_type(e, npc, VTBL_NPC) && list < PROPERTY_LISTS {
        let (major, _) = property_indices(list, property);
        let data = e.call(GET_FACEGEN_DATA, &args![npc]).u32();
        if data != 0 {
            e.call(
                FACEGEN_SET_PROPERTY,
                &args![data, major, list, property, value.to_bits()],
            );
            a.set_result(e, 1.0);
            console_echo(e, "SetFaceGenNthProperty called", &args![]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_FaceGenRefreshAppearance_Execute.
/// The calling character's appearance refreshed (`008D3FA0`); the result 1. No calling reference
/// or not a character: the result 0.
fn face_gen_refresh_appearance(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj != 0 && e.vcall(a.this_obj, IS_CHARACTER, &args![]).u32() & 0xff != 0 {
        e.call(REFRESH_APPEARANCE, &args![a.this_obj]);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "race_facegen_tests.rs"]
mod tests;
