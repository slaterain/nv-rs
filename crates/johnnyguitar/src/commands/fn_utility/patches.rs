//! `JG/functions/fn_utility.cpp` (JohnnyGuitar NVSE 5.28), the commands that steer its patches:
//! the quest update sounds (`SetUIUpdateSound`, [`crate::systems::ui_sounds`]), the viewmodel clip
//! distance (`SetViewmodelClipDistance`, `GetViewmodelClipDistance`,
//! [`crate::systems::viewmodel`]) and the third-person camera override (`SetCameraTranslate`,
//! `SetCameraRotate`, [`crate::systems::camera_override`]). Each sets its state whatever
//! JohnnyGuitar answers; the game reads it only while JohnnyGuitar answers "installed".

use crate::commands::{console_echo, Handlers};
use crate::systems::{camera_override, ui_sounds, viewmodel};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_UI_UPDATE_SOUND, set_ui_update_sound, None),
    (SET_VIEWMODEL_CLIP_DISTANCE, set_viewmodel_clip_distance, None),
    (GET_VIEWMODEL_CLIP_DISTANCE, get_viewmodel_clip_distance, None),
    (SET_CAMERA_TRANSLATE, set_camera_translate, None),
    (SET_CAMERA_ROTATE, set_camera_rotate, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_UI_UPDATE_SOUND: u32 = 0x3173;
pub(crate) const SET_VIEWMODEL_CLIP_DISTANCE: u32 = 0x31f0;
pub(crate) const GET_VIEWMODEL_CLIP_DISTANCE: u32 = 0x31f1;
pub(crate) const SET_CAMERA_TRANSLATE: u32 = 0x322c;
pub(crate) const SET_CAMERA_ROTATE: u32 = 0x322d;

/// `kVtbl_TESSound`, what `IS_TYPE(sound, TESSound)` compares.
const TES_SOUND_VTABLE: u32 = 0x0104_4ffc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_SetUIUpdateSound_Execute.
/// The result 0; a sound and a kind from 1 to 4 (quest failed, new quest, quest completed,
/// location discovered) give that kind its sound and answer 1. Anything else (a failed read, no
/// form, another kind, a form that is not a sound) sets nothing.
fn set_ui_update_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let sound = read.form(0);
    let kind = read.int(1, 0);
    if read.ok
        && sound != 0
        && (ui_sounds::QUEST_FAILED..=ui_sounds::LOCATION_DISCOVERED).contains(&kind)
        && crate::systems::vtable(e, sound) == TES_SOUND_VTABLE
    {
        ui_sounds::set(e, sound, kind);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_SetViewmodelClipDistance_Execute.
/// The viewmodel's near clip distance set and the result 1; a failed read leaves both as they
/// were.
fn set_viewmodel_clip_distance(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        viewmodel::set(e, read.float(0, 0.0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetViewmodelClipDistance_Execute.
/// The viewmodel's near clip distance (0 until set) as the result, echoed
/// `GetViewmodelClipDistance >> %.3f`.
fn get_viewmodel_clip_distance(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let distance = f64::from(viewmodel::get(e));
    a.set_result(e, distance);
    console_echo(e, "GetViewmodelClipDistance >> %.3f", &args![distance]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_SetCameraTranslate_Execute.
/// The camera's translation override on (an enable above 0, at the point read) or off; a failed
/// read changes nothing. The result is not touched.
fn set_camera_translate(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        let on = (read.int(0, 0) as i32) > 0;
        let point = [read.float(1, 0.0), read.float(2, 0.0), read.float(3, 0.0)];
        camera_override::override_point(e, on, point);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_SetCameraRotate_Execute.
/// The camera's rotation override on (an enable above 0) or off, with its mode, angle in degrees
/// and, when given, the reference to keep the camera on ([`camera_override::override_rotation`]);
/// a failed read changes nothing. The result is not touched.
fn set_camera_rotate(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        let on = (read.int(0, 0) as i32) > 0;
        let axis = read.int(1, 0) as i32;
        let degrees = read.float(2, 0.0);
        let reference = read.form(3);
        camera_override::override_rotation(e, on, axis, degrees, reference);
    }
    handled(true)
}

#[cfg(test)]
#[path = "patches_tests.rs"]
mod tests;
