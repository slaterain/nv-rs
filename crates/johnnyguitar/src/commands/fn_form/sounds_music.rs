//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the sounds and music types' commands: a
//! container's open, close and random looping sounds (`GetContainerSound`, `SetContainerSound`),
//! an explosion's and a projectile's sounds (`SetExplosionSound`, `SetProjectileSound`) and a
//! music type's file path and volume (`GetMusicTypePath`, `SetMusicTypePath`, `GetMusicTypeDB`,
//! `SetMusicTypeDB`).

use super::super::{console_echo, Handlers};
use super::is_type;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_MUSIC_TYPE_PATH, get_music_type_path, None),
    (GET_MUSIC_TYPE_DB, get_music_type_db, None),
    (SET_MUSIC_TYPE_DB, set_music_type_db, None),
    (GET_CONTAINER_SOUND, get_container_sound, None),
    (SET_CONTAINER_SOUND, set_container_sound, None),
    (SET_EXPLOSION_SOUND, set_explosion_sound, None),
    (SET_PROJECTILE_SOUND, set_projectile_sound, None),
    (SET_MUSIC_TYPE_PATH, set_music_type_path, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_MUSIC_TYPE_PATH: u32 = 0x3125;
pub(crate) const GET_MUSIC_TYPE_DB: u32 = 0x3126;
pub(crate) const SET_MUSIC_TYPE_DB: u32 = 0x3127;
pub(crate) const GET_CONTAINER_SOUND: u32 = 0x314a;
pub(crate) const SET_CONTAINER_SOUND: u32 = 0x314b;
pub(crate) const SET_EXPLOSION_SOUND: u32 = 0x3152;
pub(crate) const SET_PROJECTILE_SOUND: u32 = 0x3153;
pub(crate) const SET_MUSIC_TYPE_PATH: u32 = 0x324f;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares with (`kVtbl_*`, `nvse/GameForms.h`
/// (JohnnyGuitar NVSE); each named so by its RTTI in the exe).
pub(crate) const VTBL_CONTAINER: u32 = 0x0102_aeb4;
pub(crate) const VTBL_EXPLOSION: u32 = 0x0102_4a94;
pub(crate) const VTBL_PROJECTILE: u32 = 0x0102_51ac;
pub(crate) const VTBL_MUSIC_TYPE: u32 = 0x0103_397c;
pub(crate) const VTBL_SOUND: u32 = 0x0104_4ffc;

/// `TESForm::refID` (+0xC), `GetFormID`'s.
const FORM_ID: u32 = 0xc;

/// `TESObjectCONT::openSound` (+0x8C), `closeSound` (+0x90) and `randomLoopingSound` (+0x94),
/// `nvse/GameForms.h` (JohnnyGuitar NVSE).
const CONTAINER_SOUNDS: u32 = 0x8c;
const CONTAINER_SOUND_COUNT: i32 = 3;

/// `BGSExplosion::sound1` (+0x84) and `sound2` (+0x94).
const EXPLOSION_SOUND_1: u32 = 0x84;
const EXPLOSION_SOUND_2: u32 = 0x94;

/// `BGSProjectile::soundProjectile` (+0x88), `soundCountDown` (+0x98) and `soundDisable` (+0x9C).
const PROJECTILE_SOUND: u32 = 0x88;
const PROJECTILE_COUNT_DOWN_SOUND: u32 = 0x98;
const PROJECTILE_DISABLE_SOUND: u32 = 0x9c;

/// `BGSMusicType::soundFile` (+0x18, a `TESSoundFile`: its vtable, then the `BSStringT` path at
/// +4, so +0x1C: the text, its length word, its capacity word) and `dB` (+0x24).
const MUSIC_PATH: u32 = 0x1c;
const MUSIC_PATH_LENGTH: u32 = 0x20;
const MUSIC_DB: u32 = 0x24;

/// `BSStringT<char>::Set` (`004037F0`, `thiscall`: the text, a minimum capacity of 0).
const STRING_SET: u32 = 0x0040_37f0;
/// The empty text `BSStringT::c_str` answers for a string without text (a literal in the exe).
const EMPTY_TEXT: u32 = 0x0101_1584;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetContainerSound_Execute.
/// The form id of the container's open (0), close (1) or random looping (2) sound as the result;
/// 0 for a sound that is not set, another kind, a form that is not a container or a failed read.
fn get_container_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (container, which) = (read.form(0), read.int(1, u32::MAX) as i32);
    if read.ok
        && container != 0
        && is_type(e, container, VTBL_CONTAINER)
        && (0..CONTAINER_SOUND_COUNT).contains(&which)
    {
        let sound = e.mem.u32(container + CONTAINER_SOUNDS + 4 * which as u32);
        if sound != 0 {
            let id = e.mem.u32(sound + FORM_ID);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetContainerSound_Execute.
/// The container's open (0), close (1) or random looping (2) sound set to the sound, the result
/// is 1. Another kind: the result 0. Not a container, no sound, not a sound or a failed read: the
/// result is left as the call set it up, 0.
fn set_container_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (container, which, sound) = (read.form(0), read.int(1, u32::MAX) as i32, read.form(2));
    if read.ok
        && container != 0
        && is_type(e, container, VTBL_CONTAINER)
        && sound != 0
        && is_type(e, sound, VTBL_SOUND)
    {
        if (0..CONTAINER_SOUND_COUNT).contains(&which) {
            e.mem
                .set_u32(container + CONTAINER_SOUNDS + 4 * which as u32, sound);
            a.set_result(e, 1.0);
        } else {
            a.set_result(e, 0.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetExplosionSound_Execute.
/// The explosion's first sound (1) or second (any other id up to 2, which includes 0 and the
/// negatives, as JohnnyGuitar compares the id signed) set to the sound; the result 1. Not an
/// explosion, no sound, not a sound, an id above 2 or a failed read: the result 0.
fn set_explosion_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (explosion, id, sound) = (read.form(0), read.int(1, 0) as i32, read.form(2));
    if read.ok
        && explosion != 0
        && is_type(e, explosion, VTBL_EXPLOSION)
        && sound != 0
        && is_type(e, sound, VTBL_SOUND)
        && id <= 2
    {
        let field = if id == 1 {
            EXPLOSION_SOUND_1
        } else {
            EXPLOSION_SOUND_2
        };
        e.mem.set_u32(explosion + field, sound);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetProjectileSound_Execute.
/// The projectile's sound (1), count down sound (2) or disable sound (3) set to the sound; the
/// result 1. Not a projectile, no sound, not a sound, an id that is not 1 to 3 (JohnnyGuitar
/// compares it signed, so a negative one passes its check and then lands in no case) or a failed
/// read: the result 0.
fn set_projectile_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (projectile, id, sound) = (read.form(0), read.int(1, 0) as i32, read.form(2));
    if read.ok
        && projectile != 0
        && is_type(e, projectile, VTBL_PROJECTILE)
        && sound != 0
        && is_type(e, sound, VTBL_SOUND)
    {
        let field = match id {
            1 => PROJECTILE_SOUND,
            2 => PROJECTILE_COUNT_DOWN_SOUND,
            3 => PROJECTILE_DISABLE_SOUND,
            _ => return handled(true),
        };
        e.mem.set_u32(projectile + field, sound);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetMusicTypePath_Execute.
/// The music type's file path (`BSStringT::c_str`: "" without text) as the string result, echoed
/// `GetMusicTypePath >> %s` in the console. Not a music type or a failed read: nothing assigned.
fn get_music_type_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let music = read.form(0);
    if read.ok && music != 0 && is_type(e, music, VTBL_MUSIC_TYPE) {
        let text = e.mem.u32(music + MUSIC_PATH);
        let (at, path) = if text != 0 && e.mem.u16(music + MUSIC_PATH_LENGTH) != 0 {
            (text, e.mem.cstr(text))
        } else {
            (EMPTY_TEXT, Vec::new())
        };
        nvse::commands::string::assign_to_string_var(e, &a, &path);
        console_echo(e, "GetMusicTypePath >> %s", &[at]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetMusicTypeDB_Execute.
/// The music type's volume (dB) as the result, echoed `GetMusicTypeDB >> %f` in the console. Not
/// a music type or a failed read: the result is left as the call set it up (0), no echo.
fn get_music_type_db(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let music = read.form(0);
    if read.ok && music != 0 && is_type(e, music, VTBL_MUSIC_TYPE) {
        let db = f64::from(e.mem.f32(music + MUSIC_DB));
        a.set_result(e, db);
        console_echo(e, "GetMusicTypeDB >> %f", &args![db]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetMusicTypeDB_Execute.
/// The music type's volume (dB) set to the value; the result 1. Not a music type or a failed
/// read: the result is left as the call set it up (0).
fn set_music_type_db(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (music, value) = (read.form(0), read.float(1, 0.0));
    if read.ok && music != 0 && is_type(e, music, VTBL_MUSIC_TYPE) {
        e.mem.set_f32(music + MUSIC_DB, value);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetMusicTypePath_Execute.
/// The music type's file path set to the text through the game's `BSStringT::Set` (so it is
/// allocated as the game's are); the result 1. Not a music type or a failed read: the result is
/// left as the call set it up (0). JohnnyGuitar reads the path into a `MAX_PATH` buffer, which a
/// longer one runs past; read whole (`NV_NVSE_LIST_GUARD`), it is handed on whole.
fn set_music_type_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let music = read.form(0);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, 260, "SetMusicTypePath");
    if read.ok && music != 0 && is_type(e, music, VTBL_MUSIC_TYPE) {
        let string = music + MUSIC_PATH;
        let size = (path.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, at| {
            e.mem.write(at.addr(), &path);
            e.mem.set_u8(at.addr() + path.len() as u32, 0);
            e.call(STRING_SET, &args![string, at, 0u32]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "sounds_music_tests.rs"]
mod tests;
