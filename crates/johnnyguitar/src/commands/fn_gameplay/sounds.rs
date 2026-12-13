//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the sound commands: a sound form's
//! sound playing at a reference stopped or faded out (`StopSoundAlt`), every sound playing a
//! sound form stopped (`StopSoundLooping`), and a sound form played at a reference with a fade in
//! (`PlaySoundFade`).
//!
//! The two stops walk the audio manager's maps (`BSAudioManager`, the object at `0x011F6EF0`)
//! inside its message processing critical section, as JohnnyGuitar's inline `NiTMapBase`
//! methods walk them: bucket by bucket, each bucket's chain from its head. Those methods call the
//! map's hash and compare slots; both maps' vtables (`010A3348` for the playing sounds, `010A3308`
//! for the playing objects) hold the unsigned `key % size` (`00A0D260`) and plain equality
//! (`00AE8DC0`), so the walks compute them in place. A playing object comes out as an
//! `NiPointer<NiAVObject>` copy, its reference count raised and lowered again within the same
//! step (the map keeps its own reference, so it never reaches zero): exactly balanced, so the port
//! leaves the count alone.
//!
//! `StopSoundLooping` compares a playing sound's `sourceSound` (+0x134), a word JohnnyGuitar does
//! not write: JIP LN's patch G108 keeps the sound's form there (in nv-rs, the JIP game patches row,
//! `NV_JIP_GAME_PATCHES`). Without it the word is the end of the sound's file name, as in 5.28.

use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::string::dtoui3;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (STOP_SOUND_ALT, stop_sound_alt, None),
    (STOP_SOUND_LOOPING, stop_sound_looping, None),
    (PLAY_SOUND_FADE, play_sound_fade, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const STOP_SOUND_ALT: u32 = 0x3132;
pub(crate) const STOP_SOUND_LOOPING: u32 = 0x31d6;
pub(crate) const PLAY_SOUND_FADE: u32 = 0x3206;

/// `kVtbl_TESSound`, what `IS_TYPE(sound, TESSound)` compares.
const TES_SOUND_VTABLE: u32 = 0x0104_4ffc;
/// `TESSound::soundFile.path` (`TESSoundFile` +0x30, its `BSString` +4): the text (+0x34) and its
/// length (+0x38, a `u16`; `0xFFFF` means "count it").
const SOUND_PATH: u32 = 0x34;
const SOUND_PATH_LENGTH: u32 = 0x38;
/// The audio manager (`BSAudioManager::Get`, the object itself): `playingSounds` (+0x54, key to
/// `BSGameSound *`), `soundPlayingObjects` (+0x84, key to `NiPointer<NiAVObject>`) and
/// `kMessageProcessingCS` (+0xF4, a `CRITICAL_SECTION`).
const AUDIO_MANAGER: u32 = 0x011f_6ef0;
pub(crate) const PLAYING_SOUNDS: u32 = AUDIO_MANAGER + 0x54;
pub(crate) const SOUND_PLAYING_OBJECTS: u32 = AUDIO_MANAGER + 0x84;
pub(crate) const MESSAGE_PROCESSING_CS: u32 = AUDIO_MANAGER + 0xf4;
/// An `NiTPointerMap`: `m_uiHashSize` (+4) and `m_ppkHashTable` (+8); an `NiTMapItem`: `m_pkNext`
/// (+0), `m_key` (+4) and `m_val` (+8).
const MAP_HASH_SIZE: u32 = 0x04;
const MAP_HASH_TABLE: u32 = 0x08;
const ITEM_NEXT: u32 = 0x00;
const ITEM_KEY: u32 = 0x04;
const ITEM_VALUE: u32 = 0x08;
/// `BSGameSound`: `mapKey` (+4), `filePath` (+0x36, the text compared from its 11th byte on, past
/// `data\sound\`) and `sourceSound` (+0x134).
pub(crate) const GAME_SOUND_MAP_KEY: u32 = 0x04;
pub(crate) const GAME_SOUND_FILE_PATH: u32 = 0x36;
const FILE_PATH_SKIP: u32 = 0x0b;
const GAME_SOUND_SOURCE: u32 = 0x134;
/// `NiObject::IsFadeNode`, the virtual slot at `+0x10` (this for a `BSFadeNode`, else null), and
/// `BSFadeNode::pLinkedObj` (+0xCC).
pub(crate) const IS_FADE_NODE: u32 = 0x10;
pub(crate) const FADE_NODE_LINKED_OBJ: u32 = 0xcc;
/// `BSSoundHandle` (0xC bytes): `uiSoundID` (+0), `bAssumeSuccess` (+4, a byte), `uiState` (+8).
pub(crate) const HANDLE_SIZE: u32 = 0x0c;
const HANDLE_SOUND_ID: u32 = 0x00;
const HANDLE_ASSUME_SUCCESS: u32 = 0x04;
const HANDLE_STATE: u32 = 0x08;
/// `BSSoundHandle::Stop` (`00AD88F0`, thiscall: no words), `FadeOutAndRelease` (`00AD8DA0`,
/// thiscall: the milliseconds), `SetPosition` (`00AD8B60`, thiscall: the `NiPoint3` by value,
/// three floats), `SetObjectToFollow` (`00AD8F20`, thiscall: the object) and `FadeInPlay`
/// (`00AD8D60`, thiscall: the milliseconds).
pub(crate) const HANDLE_STOP: u32 = 0x00ad_88f0;
pub(crate) const HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
pub(crate) const HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
pub(crate) const HANDLE_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad_8f20;
pub(crate) const HANDLE_FADE_IN_PLAY: u32 = 0x00ad_8d60;
/// The pointer to the audio (`BSWin32Audio::GetSingleton`) and its `GetSoundHandleByFormID`
/// (`00AD73B0`, thiscall: the handle it fills (the hidden return), the form id, the flags).
pub(crate) const WIN32_AUDIO: u32 = 0x011f_6d98;
const GET_SOUND_HANDLE_BY_FORM_ID: u32 = 0x00ad_73b0;
/// `BSAudioManager::kAudioFlags_3D` and `kAudioFlags_100`.
pub(crate) const AUDIO_FLAGS_3D: u32 = 0x02;
pub(crate) const AUDIO_FLAGS_100: u32 = 0x100;
/// The pointer to the `PlayerCharacter` (`PlayerCharacter::GetSingleton`).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// `TESObjectREFR::GetPos`, the virtual slot at `+0x1F4` (the address of the position's three
/// floats), and `renderState` (+0x64, its `rootNode` +0x14).
pub(crate) const GET_POS: u32 = 0x1f4;
const REF_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
/// The game's `EnterCriticalSection` and `LeaveCriticalSection` (the exe's KERNEL32 import slots),
/// which `CSLock` calls.
pub(crate) const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
pub(crate) const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiTMapBase.inl:
// NiTMapBase::GetFirstPos.
/// The map's first position: the head of its first non-empty bucket; 0 for none.
pub(crate) fn first_pos(e: &Engine, map: u32) -> u32 {
    let size = e.mem.u32(map + MAP_HASH_SIZE);
    let table = e.mem.u32(map + MAP_HASH_TABLE);
    (0..size)
        .map(|i| e.mem.u32(table + 4 * i))
        .find(|&item| item != 0)
        .unwrap_or(0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiTMapBase.inl:
// NiTMapBase::GetNext.
/// The key and value of the item at `pos`, and `pos` moved on: to the item's next in its chain,
/// else to the head of the first non-empty bucket after the item's own (`key % size`), else 0.
pub(crate) fn get_next(e: &Engine, map: u32, pos: &mut u32) -> (u32, u32) {
    let item = *pos;
    let key = e.mem.u32(item + ITEM_KEY);
    let value = e.mem.u32(item + ITEM_VALUE);
    let next = e.mem.u32(item + ITEM_NEXT);
    if next != 0 {
        *pos = next;
        return (key, value);
    }
    let size = e.mem.u32(map + MAP_HASH_SIZE);
    let table = e.mem.u32(map + MAP_HASH_TABLE);
    *pos = (key % size + 1..size)
        .map(|i| e.mem.u32(table + 4 * i))
        .find(|&item| item != 0)
        .unwrap_or(0);
    (key, value)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiTMapBase.inl:
// NiTMapBase::GetAt.
/// The value of `key`, from the chain of its bucket (`key % size`); none when it is not there
/// (`GetAt` then leaves its output as it was).
pub(crate) fn get_at(e: &Engine, map: u32, key: u32) -> Option<u32> {
    let size = e.mem.u32(map + MAP_HASH_SIZE);
    let table = e.mem.u32(map + MAP_HASH_TABLE);
    let mut item = e.mem.u32(table + 4 * (key % size));
    while item != 0 {
        if e.mem.u32(item + ITEM_KEY) == key {
            return Some(e.mem.u32(item + ITEM_VALUE));
        }
        item = e.mem.u32(item + ITEM_NEXT);
    }
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/utility.cpp: StrBeginsCI (with
// StrLen and CmprLetters).
/// Whether the text at `left` begins with the text at `right`, each byte of `right` matching when
/// equal or, for an ASCII letter, equal with bit 5 flipped: 2 when the two are equal, 1 when
/// `left` goes on, 0 when not (a null text, or `right` the longer).
fn str_begins_ci(e: &Engine, left: u32, right: u32) -> u8 {
    if left == 0 || right == 0 {
        return 0;
    }
    let (left, right) = (e.mem.cstr(left), e.mem.cstr(right));
    if right.len() > left.len() {
        return 0;
    }
    let same = |r: u8, l: u8| l == r || (r.is_ascii_alphabetic() && l == r ^ 0x20);
    if !right.iter().zip(&left).all(|(&r, &l)| same(r, l)) {
        return 0;
    }
    if left.len() == right.len() {
        2
    } else {
        1
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.h:
// TESObjectREFR::Get3DSimple.
/// The reference's root node: its render state's (+0x64) `rootNode` (+0x14); null without one.
pub(crate) fn get_3d_simple(e: &Engine, refr: u32) -> u32 {
    let state = e.mem.u32(refr + REF_RENDER_STATE);
    if state == 0 {
        0
    } else {
        e.mem.u32(state + RENDER_STATE_ROOT)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameSound.h:
// BSSoundHandle::BSSoundHandle.
/// A new handle at `at`: the sound id -1, `bAssumeSuccess` false, the state 0.
pub(crate) fn new_handle(e: &mut Engine, at: u32) {
    e.mem.set_u32(at + HANDLE_SOUND_ID, u32::MAX);
    e.mem.set_u8(at + HANDLE_ASSUME_SUCCESS, 0);
    e.mem.set_u32(at + HANDLE_STATE, 0);
}

/// `BSSoundHandle handle; handle.uiSoundID = key;` then `handle.Stop()`, or with `fade`
/// `handle.FadeOutAndRelease(fade)` (milliseconds).
pub(crate) fn stop_sound_of(e: &mut Engine, key: u32, fade: Option<u32>) {
    e.with_stack(HANDLE_SIZE, |e, handle| {
        new_handle(e, handle.addr());
        e.mem.set_u32(handle.addr() + HANDLE_SOUND_ID, key);
        match fade {
            None => e.call(HANDLE_STOP, &args![handle]),
            Some(time) => e.call(HANDLE_FADE_OUT_AND_RELEASE, &args![handle, time]),
        };
    });
}

/// `soundFile.path.GetLength()` (`BSStringT::GetLength`): the stored length, or for `0xFFFF` the
/// text's (0 for a null text, which 5.28's `strlen` reads unchecked).
fn path_length(e: &Engine, sound: u32) -> u32 {
    match e.mem.u16(sound + SOUND_PATH_LENGTH) {
        u16::MAX => match e.mem.u32(sound + SOUND_PATH) {
            0 => 0,
            text => e.mem.cstr(text).len() as u32,
        },
        length => u32::from(length),
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_StopSoundAlt_Execute.
/// A sound form, a reference and an optional fade out time (seconds, -1 when not given). For a
/// `TESSound` with a file path and a reference: inside the audio manager's message processing
/// critical section, the playing objects are walked; the first that is a `BSFadeNode` linked to
/// the reference (`pLinkedObj`) whose playing sound (`playingSounds` at the object's key, kept
/// from an earlier object when the key is not there) has a file path past `data\sound\` beginning
/// with the form's path, case aside, gets a handle of its `mapKey` stopped (a time of -1) or faded
/// out and released over `time * 1000.0` milliseconds (MSVC's double to `UInt32`), the result 1,
/// and the walk ends. The result 0 otherwise.
fn stop_sound_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let sound = read.form(0);
    let source = read.form(1);
    let fade_out_time = read.float(2, -1.0);
    let is_sound = read.ok && sound != 0 && crate::systems::vtable(e, sound) == TES_SOUND_VTABLE;
    if !is_sound || source == 0 || path_length(e, sound) == 0 {
        return handled(true);
    }
    e.call(ENTER_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
    let sound_path = e.mem.u32(sound + SOUND_PATH);
    let mut game_sound = 0;
    let mut pos = first_pos(e, SOUND_PLAYING_OBJECTS);
    while pos != 0 {
        let (key, object) = get_next(e, SOUND_PLAYING_OBJECTS, &mut pos);
        if object == 0 || e.vcall(object, IS_FADE_NODE, &args![]).u32() == 0 {
            continue;
        }
        if e.mem.u32(object + FADE_NODE_LINKED_OBJ) != source {
            continue;
        }
        if let Some(found) = get_at(e, PLAYING_SOUNDS, key) {
            game_sound = found;
        }
        let file_path = game_sound + GAME_SOUND_FILE_PATH + FILE_PATH_SKIP;
        if game_sound != 0 && str_begins_ci(e, file_path, sound_path) != 0 {
            let map_key = e.mem.u32(game_sound + GAME_SOUND_MAP_KEY);
            let fade = (fade_out_time != -1.0).then(|| dtoui3(f64::from(fade_out_time) * 1000.0));
            stop_sound_of(e, map_key, fade);
            a.set_result(e, 1.0);
            break;
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_StopSoundLooping_Execute.
/// A sound form. For a `TESSound`: inside the audio manager's message processing critical
/// section, every playing sound whose `sourceSound` is the form gets a handle of its `mapKey`
/// stopped, in the map's order, and the result 1 when there was one. The result 0 otherwise.
fn stop_sound_looping(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let sound = read.form(0);
    if read.ok && sound != 0 && crate::systems::vtable(e, sound) == TES_SOUND_VTABLE {
        e.call(ENTER_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
        let mut pos = first_pos(e, PLAYING_SOUNDS);
        while pos != 0 {
            let (_, game_sound) = get_next(e, PLAYING_SOUNDS, &mut pos);
            if game_sound == 0 || e.mem.u32(game_sound + GAME_SOUND_SOURCE) != sound {
                continue;
            }
            let map_key = e.mem.u32(game_sound + GAME_SOUND_MAP_KEY);
            stop_sound_of(e, map_key, None);
            a.set_result(e, 1.0);
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![MESSAGE_PROCESSING_CS]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_PlaySoundFade_Execute.
/// A sound form and a fade in time (seconds). For a `TESSound`, at the calling reference (the
/// player without one) when it has a root node: a handle from the audio
/// (`GetSoundHandleByFormID` with the form's id and the flags 3D and 0x100) set to the
/// reference's position, made to follow its root node and faded in over `time * 1000.0`
/// milliseconds (MSVC's double to `UInt32`); the result 1. The result 0 otherwise. 5.28 reads the
/// player unchecked: without one (no game loaded) the result stays 0.
fn play_sound_fade(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let sound = read.form(0);
    let time = read.float(1, 0.0);
    if !(read.ok && sound != 0 && crate::systems::vtable(e, sound) == TES_SOUND_VTABLE) {
        return handled(true);
    }
    let refr = if a.this_obj != 0 {
        a.this_obj
    } else {
        e.mem.u32(PLAYER)
    };
    if refr == 0 || get_3d_simple(e, refr) == 0 {
        return handled(true);
    }
    let audio = e.mem.u32(WIN32_AUDIO);
    let id = crate::systems::form_id(e, sound);
    let flags = AUDIO_FLAGS_3D | AUDIO_FLAGS_100;
    e.with_stack(HANDLE_SIZE, |e, handle| {
        new_handle(e, handle.addr());
        e.call(
            GET_SOUND_HANDLE_BY_FORM_ID,
            &args![audio, handle, id, flags],
        );
        let pos = e.vcall(refr, GET_POS, &args![]).u32();
        let x = e.mem.f32(pos);
        let y = e.mem.f32(pos + 4);
        let z = e.mem.f32(pos + 8);
        e.call(HANDLE_SET_POSITION, &args![handle, x, y, z]);
        let root = get_3d_simple(e, refr);
        e.call(HANDLE_SET_OBJECT_TO_FOLLOW, &args![handle, root]);
        let milliseconds: u32 = dtoui3(f64::from(time) * 1000.0);
        e.call(HANDLE_FADE_IN_PLAY, &args![handle, milliseconds]);
    });
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "sounds_tests.rs"]
pub(crate) mod tests;
