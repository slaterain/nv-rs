//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28), the idle markers' and camera shots'
//! commands: an idle marker's traits (flags, timer, count) and animations
//! (`GetIdleMarkerTraitNumeric`, `SetIdleMarkerTraitNumeric`, `GetIdleMarkerAnimations`,
//! `SetIdleMarkerAnimation`, `SetIdleMarkerAnimations`) and a camera shot's flags, model path and
//! image space modifier (`GetCameraShotFlags`, `SetCameraShotFlags`, `GetCameraShotPath`,
//! `SetCameraShotPath`, `GetCameraShotImageSpaceModifier`, `SetCameraShotImageSpaceModifier`).

use super::{heap_free, is_type, FORM_BY_ID, SET_MODEL};
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::Read;
use nvse::vars::{self, Container, Data, Key, Value, KEY_NUMBER};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_IDLE_MARKER_TRAIT_NUMERIC, get_idle_marker_trait_numeric, None),
    (GET_IDLE_MARKER_ANIMATIONS, get_idle_marker_animations, None),
    (SET_IDLE_MARKER_TRAIT_NUMERIC, set_idle_marker_trait_numeric, None),
    (SET_IDLE_MARKER_ANIMATION, set_idle_marker_animation, None),
    (SET_IDLE_MARKER_ANIMATIONS, set_idle_marker_animations, None),
    (GET_CAMERA_SHOT_FLAGS, get_camera_shot_flags, None),
    (SET_CAMERA_SHOT_FLAGS, set_camera_shot_flags, None),
    (GET_CAMERA_SHOT_PATH, get_camera_shot_path, None),
    (SET_CAMERA_SHOT_PATH, set_camera_shot_path, None),
    (GET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER, get_camera_shot_image_space_modifier, None),
    (SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER, set_camera_shot_image_space_modifier, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_IDLE_MARKER_TRAIT_NUMERIC: u32 = 0x31b1;
pub(crate) const GET_IDLE_MARKER_ANIMATIONS: u32 = 0x31b2;
pub(crate) const SET_IDLE_MARKER_TRAIT_NUMERIC: u32 = 0x31b3;
pub(crate) const SET_IDLE_MARKER_ANIMATION: u32 = 0x31b4;
pub(crate) const SET_IDLE_MARKER_ANIMATIONS: u32 = 0x31b5;
pub(crate) const GET_CAMERA_SHOT_FLAGS: u32 = 0x3253;
pub(crate) const SET_CAMERA_SHOT_FLAGS: u32 = 0x3254;
pub(crate) const GET_CAMERA_SHOT_PATH: u32 = 0x3255;
pub(crate) const SET_CAMERA_SHOT_PATH: u32 = 0x3256;
pub(crate) const GET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER: u32 = 0x3257;
pub(crate) const SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER: u32 = 0x3258;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_*`, `nvse/GameForms.h` (JohnnyGuitar NVSE)).
pub(crate) const VTBL_IDLE_MARKER: u32 = 0x0104_664c;
pub(crate) const VTBL_CAMERA_SHOT: u32 = 0x0103_27f4;
pub(crate) const VTBL_IMAGE_SPACE_MODIFIER: u32 = 0x0102_d97c;

/// `TESForm::formID` (+0xC).
const FORM_ID: u32 = 0xc;
/// `MemoryManager::Allocate` (`00AA3E40`, `thiscall` on the manager, the size in bytes), the
/// allocator `heap_free`'s `Deallocate` pairs with.
const ALLOCATE: u32 = 0x00aa_3e40;

// ---- idle markers ----

/// `BGSIdleMarker::idleCollection` (+0x30, after the `TESBoundObject`), whose `flags` byte is at
/// +4, `animCount` byte +5, `idleList` (`TESIdleForm **`) +8 and `idleTimer` float +0xC.
const IDLE_COLLECTION: u32 = 0x30;
const IDLE_FLAGS: u32 = IDLE_COLLECTION + 4;
const IDLE_COUNT: u32 = IDLE_COLLECTION + 5;
const IDLE_LIST: u32 = IDLE_COLLECTION + 8;
const IDLE_TIMER: u32 = IDLE_COLLECTION + 0xc;

fn idle_marker(e: &Engine, read: &Read) -> Option<u32> {
    let marker = read.form(0);
    (read.ok && marker != 0 && is_type(e, marker, VTBL_IDLE_MARKER)).then_some(marker)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetIdleMarkerTraitNumeric_Execute.
/// The idle marker's trait: 1 its flags, 2 its timer, 3 its animation count, echoed
/// `GetIdleMarkerTraitNumeric %d >> %.2f` in console mode. Not an idle marker or another trait:
/// the result 0, no echo.
fn get_idle_marker_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let which = read.int(1, 0);
    let Some(marker) = idle_marker(e, &read) else {
        return handled(true);
    };
    let value = match which {
        1 => f64::from(e.mem.u8(marker + IDLE_FLAGS)),
        2 => f64::from(e.mem.f32(marker + IDLE_TIMER)),
        3 => f64::from(e.mem.u8(marker + IDLE_COUNT)),
        _ => return handled(true),
    };
    a.set_result(e, value);
    console_echo(
        e,
        "GetIdleMarkerTraitNumeric %d >> %.2f",
        &args![which, value],
    );
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetIdleMarkerTraitNumeric_Execute.
/// The idle marker's flags (1, a byte) or timer (2) set to the value; the result 1. Not an idle
/// marker or another trait: the result 0.
fn set_idle_marker_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (which, value) = (read.int(1, 0), read.float(2, 0.0));
    let Some(marker) = idle_marker(e, &read) else {
        return handled(true);
    };
    match which {
        1 => e
            .mem
            .set_u8(marker + IDLE_FLAGS, f64_to_i32(f64::from(value)) as u8),
        2 => e.mem.set_f32(marker + IDLE_TIMER, value),
        _ => return handled(true),
    }
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetIdleMarkerAnimations_Execute.
/// A new array of the idle marker's animations (idle forms), empty for a failed read, a form that
/// is not an idle marker or no animations (and, where JohnnyGuitar would read through it, for a
/// count without a list).
fn get_idle_marker_animations(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let modi = vars::script_mod_index(e, a.script);
    let array = vars::create_array(e, KEY_NUMBER, true, modi);
    a.set_result(e, f64::from(array));
    let read = Read::of(e, &a);
    if let Some(marker) = idle_marker(e, &read) {
        let list = e.mem.u32(marker + IDLE_LIST);
        let count = u32::from(e.mem.u8(marker + IDLE_COUNT));
        if list != 0 {
            for i in 0..count {
                let idle = e.mem.u32(list + 4 * i);
                let id = if idle == 0 {
                    0
                } else {
                    e.mem.u32(idle + FORM_ID)
                };
                vars::set_element(e, array, &Key::Number(f64::from(i)), Value::Form(id));
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetIdleMarkerAnimation_Execute.
/// The idle marker's animation at the index set to the form (any form, or none); the result 1.
/// Not an idle marker or an index at or above its count: the result 0.
fn set_idle_marker_animation(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (index, idle) = (read.int(1, u32::MAX), read.form(2));
    let Some(marker) = idle_marker(e, &read) else {
        return handled(true);
    };
    if u32::from(e.mem.u8(marker + IDLE_COUNT)) > index {
        let list = e.mem.u32(marker + IDLE_LIST);
        e.mem.set_u32(list + 4 * index, idle);
        a.set_result(e, 1.0);
    }
    handled(true)
}

/// The forms an array holds, in its order, as `NVSEArrayElement::GetTESForm` answers them: an
/// element that is not a form (or whose form is gone) is 0.
fn array_forms(e: &mut Engine, id: u32) -> Option<Vec<u32>> {
    let array = vars::array(e, id)?;
    let data: Vec<Data> = match &array.elements {
        Container::Array(v) => v.iter().map(|x| x.data.clone()).collect(),
        Container::NumMap(v) => v.iter().map(|(_, x)| x.data.clone()).collect(),
        Container::StrMap(v) => v.iter().map(|(_, x)| x.data.clone()).collect(),
    };
    Some(
        data.into_iter()
            .map(|d| match d {
                Data::Form(id) if id != 0 => e.call(FORM_BY_ID, &args![id]).u32(),
                _ => 0,
            })
            .collect(),
    )
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetIdleMarkerAnimations_Execute.
/// The idle marker's animations replaced by the forms of the array (a new list of the game's heap;
/// the old one freed); the result 1. An element that is not a form is a null animation. Not an
/// idle marker, a missing or an empty array: the result 0, nothing changed. The count is a byte,
/// as JohnnyGuitar's: an array of 256 or more leaves a count of its size modulo 256 over a list
/// of all of them.
fn set_idle_marker_animations(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let array = read.int(1, 0);
    let Some(marker) = idle_marker(e, &read) else {
        return handled(true);
    };
    let Some(forms) = array_forms(e, array).filter(|forms| !forms.is_empty()) else {
        return handled(true);
    };
    let size = forms.len() as u32;
    let list = e
        .call(
            ALLOCATE,
            &args![engine_core::units::platform::MEMORY_MANAGER, 4 * size],
        )
        .u32();
    for (i, form) in forms.into_iter().enumerate() {
        e.mem.set_u32(list + 4 * i as u32, form);
    }
    let old = e.mem.u32(marker + IDLE_LIST);
    if old != 0 {
        heap_free(e, old);
    }
    e.mem.set_u32(marker + IDLE_LIST, list);
    e.mem.set_u8(marker + IDLE_COUNT, size as u8);
    a.set_result(e, 1.0);
    handled(true)
}

// ---- camera shots ----

/// `BGSCameraShot`: its `TESModel` (+0x18), `TESImageSpaceModifiableForm::pModifier` (+0x34) and
/// `Data::uiFlags` (+0x44; the data starts at +0x38 with the action, location and target).
const CAMERA_SHOT_MODEL: u32 = 0x18;
const CAMERA_SHOT_MODIFIER: u32 = 0x34;
const CAMERA_SHOT_FLAGS: u32 = 0x44;
/// `TESModel::GetModel` (vtable +0x14, just before `SetModel`), a `TESForm`'s editor id getter
/// (vtable +0x130).
const GET_MODEL: u32 = 0x14;
const GET_EDITOR_ID: u32 = 0x130;

fn camera_shot(e: &Engine, read: &Read) -> Option<u32> {
    let shot = read.form(0);
    (read.ok && shot != 0 && is_type(e, shot, VTBL_CAMERA_SHOT)).then_some(shot)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCameraShotFlags_Execute.
/// The camera shot's flags as the result, echoed `GetCameraShotFlags >> %08X` in console mode.
/// Not a camera shot: the result 0.
fn get_camera_shot_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if let Some(shot) = camera_shot(e, &read) {
        let flags = e.mem.u32(shot + CAMERA_SHOT_FLAGS);
        a.set_result(e, f64::from(flags));
        console_echo(e, "GetCameraShotFlags >> %08X", &args![flags]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetCameraShotFlags_Execute.
/// The camera shot's flags set; the result 1. Not a camera shot: the result 0.
fn set_camera_shot_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let flags = read.int(1, 0);
    if let Some(shot) = camera_shot(e, &read) {
        e.mem.set_u32(shot + CAMERA_SHOT_FLAGS, flags);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCameraShotPath_Execute.
/// The camera shot's model path (`GetModel`) as the string result, echoed
/// `GetCameraShotPath >> %s` in console mode. Not a camera shot: nothing assigned. A model
/// without a path (a null text) is assigned as "".
fn get_camera_shot_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if let Some(shot) = camera_shot(e, &read) {
        let at = e.vcall(shot + CAMERA_SHOT_MODEL, GET_MODEL, &args![]).u32();
        let text = if at == 0 { Vec::new() } else { e.mem.cstr(at) };
        nvse::commands::string::assign_to_string_var(e, &a, &text);
        console_echo(e, "GetCameraShotPath >> %s", &[at]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetCameraShotPath_Execute.
/// The camera shot's model path set (its `SetModel`) to the non-empty path; the result 1. Not a
/// camera shot or an empty path: the result 0. A path of `MAX_PATH` or more is read whole and
/// handed on in a buffer of its own size, as `SetWeaponWorldModelPath` does.
fn set_camera_shot_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, 260, "SetCameraShotPath");
    if let Some(shot) = camera_shot(e, &read).filter(|_| !path.is_empty()) {
        let size = (path.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, at| {
            e.mem.write(at.addr(), &path);
            e.mem.set_u8(at.addr() + path.len() as u32, 0);
            e.vcall(shot + CAMERA_SHOT_MODEL, SET_MODEL, &args![at]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCameraShotImageSpaceModifier_Execute.
/// The camera shot's image space modifier as the form result (0 for none), echoed
/// `GetCameraShotImageSpaceModifier >> %s` with its editor id (`None` without one) in console
/// mode. Not a camera shot: the result 0, no echo.
fn get_camera_shot_image_space_modifier(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if let Some(shot) = camera_shot(e, &read) {
        let modifier = e.mem.u32(shot + CAMERA_SHOT_MODIFIER);
        let name = if modifier != 0 {
            let id = e.mem.u32(modifier + FORM_ID);
            a.set_form_result(e, id);
            e.vcall(modifier, GET_EDITOR_ID, &args![]).u32()
        } else {
            nvse::table::guest_str(e, b"None")
        };
        console_echo(e, "GetCameraShotImageSpaceModifier >> %s", &[name]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetCameraShotImageSpaceModifier_Execute.
/// The camera shot's image space modifier set to the form (none clears it); the result 1. Not a
/// camera shot or a form that is not an image space modifier: the result 0.
fn set_camera_shot_image_space_modifier(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let modifier = read.form(1);
    if let Some(shot) = camera_shot(e, &read) {
        if modifier != 0 && !is_type(e, modifier, VTBL_IMAGE_SPACE_MODIFIER) {
            return handled(true);
        }
        e.mem.set_u32(shot + CAMERA_SHOT_MODIFIER, modifier);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "idle_camera_tests.rs"]
mod tests;
