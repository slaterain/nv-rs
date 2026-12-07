//! `JG/functions/fn_mediaset.cpp` (JohnnyGuitar NVSE 5.28): an audio marker reference's media
//! location controller (`AudioMarkerGetController`, `AudioMarkerSetController`) and properties
//! (`AudioMarkerGetProperty`, `AudioMarkerSetProperty`), and the marker the player is at
//! (`AudioMarkerGetCurrent`).

use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{console_print, Read};
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (AUDIO_MARKER_GET_CONTROLLER, audio_marker_get_controller, Some(audio_marker_get_controller_eval)),
    (AUDIO_MARKER_SET_CONTROLLER, audio_marker_set_controller, None),
    (AUDIO_MARKER_GET_PROPERTY, audio_marker_get_property, None),
    (AUDIO_MARKER_SET_PROPERTY, audio_marker_set_property, None),
    (AUDIO_MARKER_GET_CURRENT, audio_marker_get_current, Some(audio_marker_get_current_eval)),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const AUDIO_MARKER_GET_CONTROLLER: u32 = 0x31f4;
pub(crate) const AUDIO_MARKER_SET_CONTROLLER: u32 = 0x31f5;
pub(crate) const AUDIO_MARKER_GET_PROPERTY: u32 = 0x31f6;
pub(crate) const AUDIO_MARKER_SET_PROPERTY: u32 = 0x31f7;
pub(crate) const AUDIO_MARKER_GET_CURRENT: u32 = 0x31fd;

/// `kVtbl_MediaLocationController` (`nvse/GameForms.h` (JohnnyGuitar NVSE), named so by its RTTI
/// in the exe), which JohnnyGuitar's `IS_TYPE` compares with.
pub(crate) const VTBL_MEDIA_LOCATION_CONTROLLER: u32 = 0x0103_40c4;

/// `TESObjectREFR::extraDataList` (+0x44), `BaseExtraList::GetByType` (`00410220`, `thiscall`:
/// the list, the type), the types of `ExtraAudioMarker` and `ExtraRadius`, and the word each
/// holds (+0xC: the marker's data, the radius).
const REFR_EXTRA_LIST: u32 = 0x44;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_AUDIO_MARKER: u32 = 0x90;
const EXTRA_RADIUS: u32 = 0x5c;
const EXTRA_VALUE: u32 = 0xc;

/// `AudioMarkerData` (0x34 bytes; the engine's `audiomarkerdata.rs` has the same offsets): the
/// second and third layers' percentages, the controller's form id and whether it is used.
const SECOND_LAYER: u32 = 0x0c;
const THIRD_LAYER: u32 = 0x10;
const CONTROLLER: u32 = 0x24;
const USE_CONTROLLER: u32 = 0x28;

/// The property kinds (`kAMType`).
const KIND_RADIUS: u32 = 0;
const KIND_SECOND_LAYER: u32 = 1;
const KIND_THIRD_LAYER: u32 = 2;
const KIND_USE_CONTROLLER: u32 = 3;

/// The player singleton's pointer, and `PlayerCharacter::currMusicMarker` (+0x7DC, an
/// `AudioMarkerInfo *`: the marker's reference, then its data).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MUSIC_MARKER: u32 = 0x7dc;

/// `TESForm::iFormID` (+0xC), `GetEditorID` (vtable +0x130) and `GetFormByNumericID`
/// (`004839C0`, `cdecl`, the id).
const FORM_ID: u32 = 0xc;
const GET_EDITOR_ID: u32 = 0x130;
const FORM_BY_ID: u32 = 0x0048_39c0;

const NOT_A_MARKER: &str = "Calling reference is not an AudioMarker";

/// The reference's extra data of the type, or 0.
fn extra(e: &mut Engine, reference: u32, kind: u32) -> u32 {
    e.call(EXTRA_GET_BY_TYPE, &args![reference + REFR_EXTRA_LIST, kind])
        .u32()
}

/// The `AudioMarkerData` of the reference's `ExtraAudioMarker`, when it has both.
fn marker_data(e: &mut Engine, reference: u32) -> Option<u32> {
    let marker = extra(e, reference, EXTRA_AUDIO_MARKER);
    if marker == 0 {
        return None;
    }
    Some(e.mem.u32(marker + EXTRA_VALUE)).filter(|&data| data != 0)
}

/// The form id of the controller the calling reference's marker names, 0 for no reference, no
/// marker data, or an id that names no form (which JohnnyGuitar reads through).
fn controller_id(e: &mut Engine, reference: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let Some(data) = marker_data(e, reference) else {
        return 0;
    };
    let id = e.mem.u32(data + CONTROLLER);
    let form = e.call(FORM_BY_ID, &args![id]).u32();
    if form == 0 {
        0
    } else {
        e.mem.u32(form + FORM_ID)
    }
}

/// The form id of the reference of the marker the player is at, 0 for none.
fn current_marker_id(e: &Engine) -> u32 {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return 0;
    }
    let marker = e.mem.u32(player + PLAYER_MUSIC_MARKER);
    if marker == 0 {
        return 0;
    }
    let reference = e.mem.u32(marker);
    if reference == 0 {
        0
    } else {
        e.mem.u32(reference + FORM_ID)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerGetCurrent_Eval.
/// The condition: [`current_marker_id`] as the form result.
fn audio_marker_get_current_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    e.mem.set_f64(a.result, 0.0);
    let id = current_marker_id(e);
    e.mem.set_u32(a.result, id);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerGetCurrent_Execute.
/// The same answer as the condition, for the script command.
fn audio_marker_get_current(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let id = current_marker_id(e);
    a.set_form_result(e, id);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerGetController_Eval.
/// The condition: [`controller_id`] of the calling reference as the form result.
fn audio_marker_get_controller_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    e.mem.set_f64(a.result, 0.0);
    let id = controller_id(e, a.this_obj);
    e.mem.set_u32(a.result, id);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerGetController_Execute.
/// The condition's answer; in the console, for a calling reference, it is echoed
/// `AudioMarkerGetController >> 0x%lx`, or `Calling reference is not an AudioMarker` for 0.
fn audio_marker_get_controller(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let id = controller_id(e, a.this_obj);
    a.set_form_result(e, id);
    if a.this_obj != 0 {
        if id != 0 {
            console_echo(e, "AudioMarkerGetController >> 0x%lx", &[id]);
        } else {
            console_echo(e, NOT_A_MARKER, &[]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerSetController_Execute.
/// The calling marker's controller set to the media location controller's form id, printed
/// `AudioMarkerSetController >> 0x%lx, %s` (the id and editor id) whether or not the line is from
/// the console. A reference without marker data: `Calling reference is not an AudioMarker` in the
/// console. No calling reference, a failed read or another form: nothing. No result.
fn audio_marker_set_controller(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    let controller = read.form(0);
    if read.ok && controller != 0 && e.mem.u32(controller) == VTBL_MEDIA_LOCATION_CONTROLLER {
        if let Some(data) = marker_data(e, a.this_obj) {
            let id = e.mem.u32(controller + FORM_ID);
            e.mem.set_u32(data + CONTROLLER, id);
            let name = e.vcall(controller, GET_EDITOR_ID, &args![]).u32();
            console_print(e, "AudioMarkerSetController >> 0x%lx, %s", &[id, name]);
        } else {
            console_echo(e, NOT_A_MARKER, &[]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerSetProperty_Execute.
/// The calling marker's radius (0, its `ExtraRadius`, when it has one), second (1) or third (2)
/// layer percentage, or whether it uses its controller (3, any number but 0) set; another kind
/// sets nothing. Either way it is printed `AudioMarkerSetProperty >> %s, %d, %.2f` (the
/// reference's editor id, the kind and the number), console line or not. A reference without
/// marker data: `Calling reference is not an AudioMarker` in the console. No result.
fn audio_marker_set_property(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    let (kind, value) = (read.int(0, 0), read.float(1, 0.0));
    if !read.ok {
        return handled(true);
    }
    let Some(data) = marker_data(e, a.this_obj) else {
        console_echo(e, NOT_A_MARKER, &[]);
        return handled(true);
    };
    match kind {
        KIND_RADIUS => {
            let radius = extra(e, a.this_obj, EXTRA_RADIUS);
            if radius != 0 {
                e.mem.set_f32(radius + EXTRA_VALUE, value);
            }
        }
        KIND_SECOND_LAYER => e.mem.set_f32(data + SECOND_LAYER, value),
        KIND_THIRD_LAYER => e.mem.set_f32(data + THIRD_LAYER, value),
        KIND_USE_CONTROLLER => e.mem.set_u8(data + USE_CONTROLLER, u8::from(value != 0.0)),
        _ => {}
    }
    let name = e.vcall(a.this_obj, GET_EDITOR_ID, &args![]).u32();
    console_print(
        e,
        "AudioMarkerSetProperty >> %s, %d, %.2f",
        &args![name, kind, f64::from(value)],
    );
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_AudioMarkerGetProperty_Execute.
/// The calling marker's property (as [`audio_marker_set_property`] numbers them) as the result;
/// another kind, or a radius without an `ExtraRadius`, leaves the result as the call set it up.
/// Either way it is printed `AudioMarkerGetProperty >> %s, %d, %.2f`, console line or not. A
/// reference without marker data: `Calling reference is not an AudioMarker` in the console.
fn audio_marker_get_property(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    let kind = read.int(0, 0);
    if !read.ok {
        return handled(true);
    }
    let Some(data) = marker_data(e, a.this_obj) else {
        console_echo(e, NOT_A_MARKER, &[]);
        return handled(true);
    };
    let value = match kind {
        KIND_RADIUS => {
            let radius = extra(e, a.this_obj, EXTRA_RADIUS);
            (radius != 0).then(|| f64::from(e.mem.f32(radius + EXTRA_VALUE)))
        }
        KIND_SECOND_LAYER => Some(f64::from(e.mem.f32(data + SECOND_LAYER))),
        KIND_THIRD_LAYER => Some(f64::from(e.mem.f32(data + THIRD_LAYER))),
        KIND_USE_CONTROLLER => Some(f64::from(e.mem.u8(data + USE_CONTROLLER))),
        _ => None,
    };
    if let Some(value) = value {
        a.set_result(e, value);
    }
    let result = e.mem.f64(a.result);
    let name = e.vcall(a.this_obj, GET_EDITOR_ID, &args![]).u32();
    console_print(
        e,
        "AudioMarkerGetProperty >> %s, %d, %.2f",
        &args![name, kind, result],
    );
    handled(true)
}

#[cfg(test)]
#[path = "audio_markers_tests.rs"]
mod tests;
