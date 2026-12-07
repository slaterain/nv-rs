//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), the sounds played by file path: a music
//! file played on the game's media player (`PlaySoundFile`) and the player stopped
//! (`StopSoundFile`); a sound file played through the audio, in 2D (`PlaySoundFromPath`) or at a
//! reference (`PlaySound3DFromPath`); the sounds playing a file stopped or faded out, all of them
//! (`StopSoundFromPath`) or those at a reference (`StopSound3DFromPath`); and whether one plays
//! (`IsSoundPlayingFromPath`).
//!
//! JohnnyGuitar keeps no list of its own: a sound is found by walking the audio manager's playing
//! sounds and comparing each one's file path (`BSGameSound::filePath`, the whole text, case aside)
//! with the path given, inside the manager's message processing critical section, with the walks
//! of `fn_gameplay::sounds`. A path the game opens (the two players') must pass the port's check
//! first ([`super::paths::confined`]); the stops and the check compare text only.

use super::paths::{confined, MAX_PATH};
use crate::commands::fn_gameplay::sounds::{
    first_pos, get_3d_simple, get_at, get_next, new_handle, stop_sound_of, AUDIO_FLAGS_100,
    AUDIO_FLAGS_3D, ENTER_CRITICAL_SECTION, FADE_NODE_LINKED_OBJ, GAME_SOUND_FILE_PATH,
    GAME_SOUND_MAP_KEY, GET_POS, HANDLE_FADE_IN_PLAY, HANDLE_SET_OBJECT_TO_FOLLOW,
    HANDLE_SET_POSITION, HANDLE_SIZE, IS_FADE_NODE, LEAVE_CRITICAL_SECTION, MESSAGE_PROCESSING_CS,
    PLAYER, PLAYING_SOUNDS, SOUND_PLAYING_OBJECTS, WIN32_AUDIO,
};
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (PLAY_SOUND_FILE, play_sound_file, None),
    (STOP_SOUND_FILE, stop_sound_file, None),
    (PLAY_SOUND_FROM_PATH, play_sound_from_path, None),
    (PLAY_SOUND_3D_FROM_PATH, play_sound_3d_from_path, None),
    (STOP_SOUND_FROM_PATH, stop_sound_from_path, None),
    (STOP_SOUND_3D_FROM_PATH, stop_sound_3d_from_path, None),
    (IS_SOUND_PLAYING_FROM_PATH, is_sound_playing_from_path, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const PLAY_SOUND_FILE: u32 = 0x31d4;
pub(crate) const STOP_SOUND_FILE: u32 = 0x31d5;
pub(crate) const PLAY_SOUND_FROM_PATH: u32 = 0x3238;
pub(crate) const PLAY_SOUND_3D_FROM_PATH: u32 = 0x3239;
pub(crate) const STOP_SOUND_FROM_PATH: u32 = 0x323a;
pub(crate) const STOP_SOUND_3D_FROM_PATH: u32 = 0x323b;
pub(crate) const IS_SOUND_PLAYING_FROM_PATH: u32 = 0x323c;

/// The media player's open (`008300C0`, cdecl: the media type, the file name, the fade time in
/// milliseconds, looping, forced (both bytes), the attenuation, the synch time) and its close
/// (`008304A0`, cdecl, no arguments). JohnnyGuitar opens with type 8 (plays in the main menu) or
/// 6, a fade of 1000, and passes the attenuation as the double 0.0, whose two zero words the open
/// reads as its float and its synch time.
const MEDIA_OPEN: u32 = 0x0083_00c0;
const MEDIA_CLOSE: u32 = 0x0083_04a0;
const MEDIA_IN_MAIN_MENU: u32 = 8;
const MEDIA_OTHER: u32 = 6;
const MEDIA_FADE: u32 = 1000;
/// The audio's `GetSoundHandleByFilePath` (`00AD7480`, thiscall: the handle it fills (the hidden
/// return), the path, the flags, the sound form, null here) and `BSSoundHandle::Play`
/// (`00AD8830`, thiscall: a `bool`, false here).
const GET_SOUND_HANDLE_BY_FILE_PATH: u32 = 0x00ad_7480;
const HANDLE_PLAY: u32 = 0x00ad_8830;
/// `BSAudioManager::kAudioFlags_2D`, `_IsVoice`, `_Loop`, `_SystemSound` and `_DontCache`.
const AUDIO_FLAGS_2D: u32 = 0x01;
const AUDIO_FLAGS_IS_VOICE: u32 = 0x04;
const AUDIO_FLAGS_LOOP: u32 = 0x10;
const AUDIO_FLAGS_SYSTEM_SOUND: u32 = 0x20;
const AUDIO_FLAGS_DONT_CACHE: u32 = 0x1_0000;

/// `time * 1000.0` as the `int` JohnnyGuitar converts it to (MSVC's `cvttsd2si`), passed on as
/// the milliseconds' `UInt32`.
fn milliseconds(time: f32) -> u32 {
    f64_to_i32(f64::from(time) * 1000.0) as u32
}

/// Whether the playing sound `sound` (not null) plays `path`: its `filePath` equal to it, case
/// aside (`_stricmp`).
fn plays(e: &Engine, sound: u32, path: &[u8]) -> bool {
    sound != 0
        && e.mem
            .cstr(sound + GAME_SOUND_FILE_PATH)
            .eq_ignore_ascii_case(path)
}

/// Whether `object` (a playing object, not null) is a `BSFadeNode` (`IsFadeNode`) linked to
/// `refr` (`pLinkedObj`).
fn follows(e: &mut Engine, object: u32, refr: u32) -> bool {
    object != 0
        && e.vcall(object, IS_FADE_NODE, &args![]).u32() != 0
        && e.mem.u32(object + FADE_NODE_LINKED_OBJ) == refr
}

/// `f` inside the audio manager's message processing critical section (`CSLock`).
fn locked<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    e.call(ENTER_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
    let r = f(e);
    e.call(LEAVE_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
    r
}

/// A handle from the audio for `path` with `flags` (`GetSoundHandleByFilePath`), `place`d, then
/// played (`Play(false)`) when `fade_in` is at most 0, else faded in over
/// [`milliseconds`]`(fade_in)` (`FadeInPlay`).
fn play_path(
    e: &mut Engine,
    path: &[u8],
    flags: u32,
    fade_in: f32,
    place: impl FnOnce(&mut Engine, u32),
) {
    let audio = e.mem.u32(WIN32_AUDIO);
    e.with_stack(HANDLE_SIZE + path.len() as u32 + 1, |e, stack| {
        let handle = stack.addr();
        let name = handle + HANDLE_SIZE;
        e.mem.set_cstr(name, path);
        new_handle(e, handle);
        e.call(
            GET_SOUND_HANDLE_BY_FILE_PATH,
            &args![audio, handle, name, flags, 0u32],
        );
        place(e, handle);
        if fade_in <= 0.0 {
            e.call(HANDLE_PLAY, &args![handle, 0u32]);
        } else {
            e.call(HANDLE_FADE_IN_PLAY, &args![handle, milliseconds(fade_in)]);
        }
    });
}

/// The path a command reads first (a `MAX_PATH` buffer, which a longer one runs past; read whole
/// (`NV_NVSE_LIST_GUARD`), it is handed on whole, in a buffer of its own size); `None` when the
/// read failed or the path is empty.
fn path_of(e: &mut Engine, read: &Read, command: &str) -> Option<Vec<u8>> {
    let path = nvse::commands::arg_in_buffer(e, read, 0, MAX_PATH, command);
    (read.ok && !path.is_empty()).then_some(path)
}

/// The calling reference, else the player (null without a game loaded).
fn caller_or_player(e: &Engine, a: &CommandArgs) -> u32 {
    if a.this_obj != 0 {
        a.this_obj
    } else {
        e.mem.u32(PLAYER)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_PlaySoundFile_Execute.
/// A path from the game's folder and three optional integers: forced, looping, and whether it
/// plays in the main menu (any non-zero). The result 0; with the read and a path the port lets
/// the game open: the media player opens it (type 8 in the main menu, else 6; a fade of 1000;
/// looping and forced as the bytes of the integers), the result 1.
fn play_sound_file(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "PlaySoundFile") else {
        return handled(true);
    };
    if !confined(&path) {
        return handled(true);
    }
    let force = read.int(1, 0);
    let looping = read.int(2, 0);
    let kind = if read.int(3, 0) != 0 {
        MEDIA_IN_MAIN_MENU
    } else {
        MEDIA_OTHER
    };
    e.with_stack(path.len() as u32 + 1, |e, name| {
        e.mem.set_cstr(name.addr(), &path);
        e.call(
            MEDIA_OPEN,
            &args![kind, name, MEDIA_FADE, looping, force, 0.0f32, 0u32],
        );
    });
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_StopSoundFile_Execute.
/// The media player closed; the result 1.
fn stop_sound_file(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    e.call(MEDIA_CLOSE, &args![]);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_PlaySoundFromPath_Execute.
/// A sound file's path, an optional fade in time (seconds, -1 when not given) and four optional
/// integers: voice, system sound, looping (each when above 0) and not cached (any non-zero).
/// With the read and a path the port lets the game open: the sound played in 2D (the flags 2D and
/// 0x100 with those chosen, [`play_path`]), the result 1. The result is left as it was otherwise.
fn play_sound_from_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "PlaySoundFromPath") else {
        return handled(true);
    };
    if !confined(&path) {
        return handled(true);
    }
    let fade_in = read.float(1, -1.0);
    let mut flags = AUDIO_FLAGS_2D | AUDIO_FLAGS_100;
    for (i, flag) in [
        (2, AUDIO_FLAGS_IS_VOICE),
        (3, AUDIO_FLAGS_SYSTEM_SOUND),
        (4, AUDIO_FLAGS_LOOP),
    ] {
        if (read.int(i, 0) as i32) > 0 {
            flags |= flag;
        }
    }
    if read.int(5, 0) != 0 {
        flags |= AUDIO_FLAGS_DONT_CACHE;
    }
    play_path(e, &path, flags, fade_in, |_, _| {});
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_PlaySound3DFromPath_Execute.
/// A sound file's path, an optional fade in time (seconds, -1 when not given) and three optional
/// integers: voice, looping (each when above 0) and not cached (any non-zero). With the read and
/// a path the port lets the game open, at the calling reference (the player without one) when it
/// has a root node: the sound played in 3D (the flags 3D and 0x100 with those chosen), set to the
/// reference's position and made to follow its root node ([`play_path`]), the result 1. The
/// result is left as it was otherwise. 5.28 reads the player unchecked: without one (no game
/// loaded) nothing plays.
fn play_sound_3d_from_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "PlaySound3DFromPath") else {
        return handled(true);
    };
    if !confined(&path) {
        return handled(true);
    }
    let refr = caller_or_player(e, &a);
    if refr == 0 || get_3d_simple(e, refr) == 0 {
        return handled(true);
    }
    let fade_in = read.float(1, -1.0);
    let mut flags = AUDIO_FLAGS_3D | AUDIO_FLAGS_100;
    for (i, flag) in [(2, AUDIO_FLAGS_IS_VOICE), (3, AUDIO_FLAGS_LOOP)] {
        if (read.int(i, 0) as i32) > 0 {
            flags |= flag;
        }
    }
    if read.int(4, 0) != 0 {
        flags |= AUDIO_FLAGS_DONT_CACHE;
    }
    play_path(e, &path, flags, fade_in, |e, handle| {
        let pos = e.vcall(refr, GET_POS, &args![]).u32();
        let (x, y, z) = (e.mem.f32(pos), e.mem.f32(pos + 4), e.mem.f32(pos + 8));
        e.call(HANDLE_SET_POSITION, &args![handle, x, y, z]);
        let root = get_3d_simple(e, refr);
        e.call(HANDLE_SET_OBJECT_TO_FOLLOW, &args![handle, root]);
    });
    a.set_result(e, 1.0);
    handled(true)
}

/// The fade out a stop reads (seconds, -1 when not given): none (`Stop`) when at most 0, else
/// its [`milliseconds`] (`FadeOutAndRelease`; a NaN too, as `<= 0` is false for it).
fn fade_out(read: &Read) -> Option<u32> {
    let time = read.float(1, -1.0);
    if time <= 0.0 {
        None
    } else {
        Some(milliseconds(time))
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_StopSoundFromPath_Execute.
/// A sound file's path and an optional fade out time ([`fade_out`]). With the read and a path:
/// every playing sound of that path, in the map's order, gets a handle of its `mapKey` stopped or
/// faded out and released, and the result 1 when there was one. The result is left as it was
/// otherwise.
fn stop_sound_from_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "StopSoundFromPath") else {
        return handled(true);
    };
    let fade = fade_out(&read);
    locked(e, |e| {
        let mut pos = first_pos(e, PLAYING_SOUNDS);
        while pos != 0 {
            let (_, sound) = get_next(e, PLAYING_SOUNDS, &mut pos);
            if plays(e, sound, &path) {
                let key = e.mem.u32(sound + GAME_SOUND_MAP_KEY);
                stop_sound_of(e, key, fade);
                a.set_result(e, 1.0);
            }
        }
    });
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_StopSound3DFromPath_Execute.
/// A sound file's path and an optional fade out time ([`fade_out`]). With the read and a path:
/// every playing sound of that path whose playing object (`soundPlayingObjects` at its `mapKey`)
/// is a `BSFadeNode` linked to the calling reference (the player without one; none without a
/// game loaded, which matches a node linked to nothing, as 5.28 compares it) is stopped or faded
/// out and released, and the result 1 when there was one. The result is left as it was
/// otherwise.
fn stop_sound_3d_from_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "StopSound3DFromPath") else {
        return handled(true);
    };
    let fade = fade_out(&read);
    let refr = caller_or_player(e, &a);
    locked(e, |e| {
        let mut pos = first_pos(e, PLAYING_SOUNDS);
        while pos != 0 {
            let (_, sound) = get_next(e, PLAYING_SOUNDS, &mut pos);
            if !plays(e, sound, &path) {
                continue;
            }
            let key = e.mem.u32(sound + GAME_SOUND_MAP_KEY);
            let Some(object) = get_at(e, SOUND_PLAYING_OBJECTS, key) else {
                continue;
            };
            if follows(e, object, refr) {
                stop_sound_of(e, key, fade);
                a.set_result(e, 1.0);
            }
        }
    });
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_IsSoundPlayingFromPath_Execute.
/// A sound file's path and an optional reference. With the read and a path: without a reference,
/// the result 1 when a playing sound plays that path; with one, 1 when a playing object that is a
/// `BSFadeNode` linked to it has a playing sound (`playingSounds` at the object's key) of that
/// path. The result is left as it was otherwise.
fn is_sound_playing_from_path(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let Some(path) = path_of(e, &read, "IsSoundPlayingFromPath") else {
        return handled(true);
    };
    let refr = read.form(1);
    let found = locked(e, |e| {
        if refr == 0 {
            let mut pos = first_pos(e, PLAYING_SOUNDS);
            while pos != 0 {
                let (_, sound) = get_next(e, PLAYING_SOUNDS, &mut pos);
                if plays(e, sound, &path) {
                    return true;
                }
            }
            return false;
        }
        let mut pos = first_pos(e, SOUND_PLAYING_OBJECTS);
        while pos != 0 {
            let (key, object) = get_next(e, SOUND_PLAYING_OBJECTS, &mut pos);
            if !follows(e, object, refr) {
                continue;
            }
            if get_at(e, PLAYING_SOUNDS, key).is_some_and(|sound| plays(e, sound, &path)) {
                return true;
            }
        }
        false
    });
    if found {
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "sounds_tests.rs"]
mod tests;
