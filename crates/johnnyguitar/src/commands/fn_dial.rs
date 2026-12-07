//! `JG/functions/fn_dial.cpp` (JohnnyGuitar NVSE 5.28), the dialogue commands built so far: a topic
//! info's response override (`SetDialogResponseOverrideValues`,
//! [`crate::systems::dialogue_override`]).

pub mod topic_info;

use super::Handlers;
use crate::systems::dialogue_override::{self, Override};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_DIALOG_RESPONSE_OVERRIDE_VALUES, set_dialog_response_override_values, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_DIALOG_RESPONSE_OVERRIDE_VALUES: u32 = 0x3225;

/// `TESTopicInfo`'s vtable (`kVtbl_TESTopicInfo`, what `IS_TYPE` compares) and the form the idles
/// start at when not given (`*0x11CA244`, the X marker, JohnnyGuitar's "Init to xMarker").
pub(crate) const TOPIC_INFO_VTABLE: u32 = 0x0104_d5b4;
pub(crate) const X_MARKER: u32 = 0x011c_a244;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_SetDialogResponseOverrideValues_Execute.
/// For a topic info: with a set-or-remove of 1 or more, its response's override (emotion, emotion
/// value, the speaker's and listener's idles, the X marker when not given, the flags,
/// `0xFFFFFFFF` when not given); otherwise the response's override taken out. Another form or a
/// failed read does nothing; the result is never written.
fn set_dialog_response_override_values(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let x_marker = e.mem.u32(X_MARKER);
    let read = Read::of(e, &a);
    let info = read.form(0);
    if !read.ok || info == 0 || crate::systems::vtable(e, info) != TOPIC_INFO_VTABLE {
        return handled(true);
    }
    let number = read.int(1, 0);
    let id = crate::systems::form_id(e, info);
    if read.int(2, 0) as i32 > 0 {
        let given = |form: u32| if form != 0 { form } else { x_marker };
        let values = Override {
            emotion: read.int(3, 0),
            emotion_value: read.int(4, 0) as i32,
            speaker_idle: given(read.form(5)),
            listener_idle: given(read.form(6)),
            flags: read.int(7, u32::MAX),
        };
        dialogue_override::set(e, id, number, values);
    } else {
        dialogue_override::remove(e, id, number);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_dial_tests.rs"]
mod tests;
