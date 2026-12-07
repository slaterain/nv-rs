//! `JG/functions/fn_mediaset.cpp` (JohnnyGuitar NVSE 5.28): a media set's (`MediaSet`) traits:
//! its numbers (`GetMediaSetTraitNumeric`, `SetMediaSetTraitNumeric`), its tracks' file paths
//! (`GetMediaSetTraitString`, `SetMediaSetTraitString`) and its two sounds
//! (`GetMediaSetTraitSound`, `SetMediaSetTraitSound`).

use crate::commands::fn_form::sounds_music::VTBL_SOUND;
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::string::{assign_to_string_var, dtoui3};
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_MEDIA_SET_TRAIT_NUMERIC, get_media_set_trait_numeric, None),
    (SET_MEDIA_SET_TRAIT_NUMERIC, set_media_set_trait_numeric, None),
    (GET_MEDIA_SET_TRAIT_STRING, get_media_set_trait_string, None),
    (SET_MEDIA_SET_TRAIT_STRING, set_media_set_trait_string, None),
    (GET_MEDIA_SET_TRAIT_SOUND, get_media_set_trait_sound, None),
    (SET_MEDIA_SET_TRAIT_SOUND, set_media_set_trait_sound, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_MEDIA_SET_TRAIT_NUMERIC: u32 = 0x3118;
pub(crate) const SET_MEDIA_SET_TRAIT_NUMERIC: u32 = 0x3119;
pub(crate) const GET_MEDIA_SET_TRAIT_STRING: u32 = 0x311a;
pub(crate) const SET_MEDIA_SET_TRAIT_STRING: u32 = 0x311b;
pub(crate) const GET_MEDIA_SET_TRAIT_SOUND: u32 = 0x311c;
pub(crate) const SET_MEDIA_SET_TRAIT_SOUND: u32 = 0x311d;

/// `kVtbl_MediaSet` (`nvse/GameForms.h` (JohnnyGuitar NVSE), named so by its RTTI in the exe),
/// which JohnnyGuitar's `IS_TYPE` compares with.
pub(crate) const VTBL_MEDIA_SET: u32 = 0x0103_42ec;

/// `MediaSet` (`nvse/GameForms.h`, 0xC4 bytes; the engine's `mediaset.rs` has the same offsets):
/// the type (+0x44), six tracks of 0x10 bytes from +0x48 (a `BSStringT` file path: the text, its
/// length word and its capacity word; then the volume at +8 and the boundary at +0xC), the flags
/// (+0xA8), four floats (+0xAC `DNAM` to +0xB8 `GNAM`) and the two sounds (+0xBC, +0xC0).
const KIND: u32 = 0x44;
const TRACKS: u32 = 0x48;
const TRACK_SIZE: u32 = 0x10;
const TRACK_PATH_LENGTH: u32 = 4;
const TRACK_DB: u32 = 8;
const TRACK_BOUNDARY: u32 = 0xc;
const FLAGS: u32 = 0xa8;
const FLOATS: u32 = 0xac;
const SOUNDS: u32 = 0xbc;

/// `TESForm::iFormID` (+0xC).
const FORM_ID: u32 = 0xc;

/// `BSStringT<char>::Set` (`004037F0`, `thiscall`: the text, a minimum capacity of 0).
const STRING_SET: u32 = 0x0040_37f0;
/// The empty text `BSStringT::c_str` answers for a string without text (a literal in the exe).
const EMPTY_TEXT: u32 = 0x0101_1584;

/// Where a numeric trait lives.
enum Numeric {
    Whole(u32),
    Float(u32),
}

/// The numeric trait `which`: the type (0), a track's volume (1 to 6) or boundary (7 to 12), the
/// flags (13) or one of the four floats (14 to 17); none for another.
fn numeric(which: u32) -> Option<Numeric> {
    let track = |index: u32, field: u32| Numeric::Float(TRACKS + TRACK_SIZE * index + field);
    Some(match which {
        0 => Numeric::Whole(KIND),
        1..=6 => track(which - 1, TRACK_DB),
        7..=12 => track(which - 7, TRACK_BOUNDARY),
        13 => Numeric::Whole(FLAGS),
        14..=17 => Numeric::Float(FLOATS + 4 * (which - 14)),
        _ => return None,
    })
}

/// The media set of argument 0, when the line was read and it is one (`IS_TYPE`).
fn media_set(e: &Engine, read: &Read) -> Option<u32> {
    let set = read.form(0);
    (read.ok && set != 0 && e.mem.u32(set) == VTBL_MEDIA_SET).then_some(set)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_GetMediaSetTraitNumeric_Execute.
/// The media set's numeric trait ([`numeric`]) as the result, echoed
/// `GetMediaSetTraitNumeric %d >> %.2f` in the console; another trait leaves the result as the
/// call set it up and echoes it. Not a media set or a failed read: nothing.
fn get_media_set_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let which = read.int(1, u32::MAX);
    if let Some(set) = media_set(e, &read) {
        let value = numeric(which).map(|trait_| match trait_ {
            Numeric::Whole(at) => f64::from(e.mem.u32(set + at)),
            Numeric::Float(at) => f64::from(e.mem.f32(set + at)),
        });
        if let Some(value) = value {
            a.set_result(e, value);
        }
        let result = e.mem.f64(a.result);
        console_echo(
            e,
            "GetMediaSetTraitNumeric %d >> %.2f",
            &args![which, result],
        );
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_SetMediaSetTraitNumeric_Execute.
/// The media set's numeric trait ([`numeric`]) set, the type and the flags from the float as an
/// unsigned integer; the result 1. Another trait, not a media set or a failed read: the result 0.
fn set_media_set_trait_numeric(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (which, value) = (read.int(1, u32::MAX), read.float(2, -1.0));
    if let Some(set) = media_set(e, &read) {
        match numeric(which) {
            Some(Numeric::Whole(at)) => e.mem.set_u32(set + at, dtoui3(f64::from(value))),
            Some(Numeric::Float(at)) => e.mem.set_f32(set + at, value),
            None => return handled(true),
        }
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_GetMediaSetTraitSound_Execute.
/// The form id of the media set's first (0, `HNAM`) or second (1, `INAM`) sound as the result.
/// Another trait, not a media set, a failed read, or a sound that is not set (which JohnnyGuitar
/// reads through): the result is left as the call set it up.
fn get_media_set_trait_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let which = read.int(1, u32::MAX);
    if let Some(set) = media_set(e, &read) {
        if which <= 1 {
            let sound = e.mem.u32(set + SOUNDS + 4 * which);
            if sound != 0 {
                let id = e.mem.u32(sound + FORM_ID);
                a.set_form_result(e, id);
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_SetMediaSetTraitSound_Execute.
/// The media set's first (0) or second (1) sound set to the sound (or to none); the result 1.
/// Another trait, a form that is not a sound, not a media set or a failed read: the result 0.
fn set_media_set_trait_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (which, sound) = (read.int(1, u32::MAX), read.form(2));
    if let Some(set) = media_set(e, &read) {
        if which <= 1 && (sound == 0 || e.mem.u32(sound) == VTBL_SOUND) {
            e.mem.set_u32(set + SOUNDS + 4 * which, sound);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_GetMediaSetTraitString_Execute.
/// The file path of the media set's track 0 to 5 (`BSStringT::c_str`: "" without text) as the
/// string result, echoed `GetMediaSetTraitString %d >> %s` in the console. Another track, not a
/// media set or a failed read: nothing assigned.
fn get_media_set_trait_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let which = read.int(1, u32::MAX);
    if let Some(set) = media_set(e, &read) {
        if which <= 5 {
            let path = set + TRACKS + TRACK_SIZE * which;
            let text = e.mem.u32(path);
            let (at, value) = if text != 0 && e.mem.u16(path + TRACK_PATH_LENGTH) != 0 {
                (text, e.mem.cstr(text))
            } else {
                (EMPTY_TEXT, Vec::new())
            };
            assign_to_string_var(e, &a, &value);
            console_echo(e, "GetMediaSetTraitString %d >> %s", &[which, at]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_SetMediaSetTraitString_Execute.
/// The file path of the media set's track 0 to 5 set to the text through the game's
/// `BSStringT::Set` (so it is allocated as the game's are); the result 1. Another track, not a
/// media set or a failed read: the result 0. JohnnyGuitar reads the path into a `MAX_PATH`
/// buffer, which a longer one runs past; read whole (`NV_NVSE_LIST_GUARD`), it is handed on whole.
fn set_media_set_trait_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let which = read.int(1, u32::MAX);
    let path = nvse::commands::arg_in_buffer(e, &read, 2, 260, "SetMediaSetTraitString");
    if let Some(set) = media_set(e, &read) {
        if which <= 5 {
            let string = set + TRACKS + TRACK_SIZE * which;
            let size = (path.len() as u32 + 1).next_multiple_of(4);
            e.with_stack(size, |e, at| {
                e.mem.write(at.addr(), &path);
                e.mem.set_u8(at.addr() + path.len() as u32, 0);
                e.call(STRING_SET, &args![string, at, 0u32]);
            });
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "traits_tests.rs"]
mod tests;
