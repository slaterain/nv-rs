//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the holotape commands: `PlayHolotape`
//! (a sound note or a voice note played in the Pip-Boy's map menu) and `StopHolotape`. They call
//! `MapMenu::PlayHolotape` and `MapMenu::StopHolotape`, which `nvse/nvse/GameUI.cpp` marks
//! "reimplementation by lStewieAl": his code inside JohnnyGuitar's own source, translated here as
//! the two private functions below. The flag `noHolotapeStopSound` lives in
//! [`crate::systems::gameplay::holotape`].
//!
//! Differences from 5.28: a `BSSoundHandle` there has an empty destructor, so no handle is
//! destructed (the game's own code destructs them at `0x483710`); with no map menu (5.28 calls
//! through it) the commands do nothing more and the result stays 0, and with no HUD, no
//! player, or a note without its sound or topic (5.28 reads through each) the step that needs it
//! is left out.

use crate::commands::Handlers;
use crate::systems::gameplay::holotape::{no_stop_sound, set_no_stop_sound};
use crate::systems::{form_id, vtable};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::events::with_guest_text;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (PLAY_HOLOTAPE, play_holotape_command, None),
    (STOP_HOLOTAPE, stop_holotape_command, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const PLAY_HOLOTAPE: u32 = 0x322e;
pub(crate) const STOP_HOLOTAPE: u32 = 0x322f;

/// The vtable `IS_TYPE(note, BGSNote)` compares.
pub(crate) const VTBL_NOTE: u32 = 0x0104_6874;

/// The singletons 5.28 reads: `MapMenu::GetSingleton` (`*011DA368`), `HUDMainMenu::GetSingleton`
/// (`*011D96C0`), `BSWin32Audio::GetSingleton` (`*011F6D98`) and the player (`*011DEA3C`).
pub(crate) const MAP_MENU: u32 = 0x011d_a368;
pub(crate) const HUD: u32 = 0x011d_96c0;
pub(crate) const AUDIO: u32 = 0x011f_6d98;
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// The byte 5.28 sets while a holotape plays (`*(uint8_t*)0x11DCFA4`).
pub(crate) const DIALOGUE_FLAG: u32 = 0x011d_cfa4;

/// `MapMenu`: `holotapeDialogues` (`SoundList`, +0x98), `holotapeSubtitles` (+0xA8),
/// `currentHolotapeDialogueSound` (+0xB8), `isHolotapeVoicePlaying` (+0xBC), `holotapeTotalTime`
/// (+0xC0) and `holotapePlayStartTime` (+0xC4).
pub(crate) const DIALOGUES: u32 = 0x98;
pub(crate) const SUBTITLES: u32 = 0xa8;
pub(crate) const CURRENT_SOUND: u32 = 0xb8;
pub(crate) const PLAYING: u32 = 0xbc;
pub(crate) const TOTAL_TIME: u32 = 0xc0;
pub(crate) const PLAY_START_TIME: u32 = 0xc4;

/// `BGSNote`: `voice` (+0x6C, a sound or a topic), `speaker` (+0x70), `type` (+0x7C), and its
/// types `kSound` and `kVoice`.
pub(crate) const NOTE_VOICE: u32 = 0x6c;
pub(crate) const NOTE_SPEAKER: u32 = 0x70;
pub(crate) const NOTE_TYPE: u32 = 0x7c;
pub(crate) const NOTE_SOUND: u8 = 0;
pub(crate) const NOTE_VOICE_TYPE: u8 = 3;

/// `DialogueItem`'s `pTopicInfo` (+0xC); `DialogueResponse`'s `strVoiceFilePath` (+0x10, a
/// `BSString`: the characters, then their 16-bit length).
const ITEM_TOPIC_INFO: u32 = 0xc;
const RESPONSE_VOICE_PATH: u32 = 0x10;
const STRING_LENGTH: u32 = 4;

/// The game's `MemoryManager` (`0x11F6238`) and its allocate and free (`00AA3E40`, `00AA4060`,
/// `thiscall`): what `BSMemory::malloc` and `BSMemory::free` call. `sizeof(Character)` and
/// `sizeof(Conversation)`.
const GAME_HEAP: u32 = 0x011f_6238;
const HEAP_ALLOCATE: u32 = 0x00aa_3e40;
const HEAP_FREE: u32 = 0x00aa_4060;
const CHARACTER_SIZE: u32 = 0x1c8;
const CONVERSATION_SIZE: u32 = 0xc;
/// A `BSSoundHandle`'s size and its default state (`uiSoundID` -1, the rest 0).
const HANDLE_SIZE: u32 = 0xc;

/// `BSWin32Audio` methods (`thiscall`): `GetSoundHandleByFormID` (result, id, flags),
/// `GetSoundHandleByFilePath` (result, path, flags, sound), `GetSoundHandleByEditorName` (result,
/// name, flags), the dialogue sound's fade in and fade out.
const SOUND_BY_ID: u32 = 0x00ad_73b0;
const SOUND_BY_FILE_PATH: u32 = 0x00ad_7480;
const SOUND_BY_EDITOR_NAME: u32 = 0x00ad_7550;
const FADE_IN_DIALOGUE: u32 = 0x00ad_85a0;
const FADE_OUT_DIALOGUE: u32 = 0x00ad_8650;
/// `BSSoundHandle` methods (`thiscall`): `Play` (the loop flag), `Stop`, `IsPlaying`,
/// `SetPosition` (x, y, z), `SetVolume` (a float).
const SOUND_PLAY: u32 = 0x00ad_8830;
const SOUND_STOP: u32 = 0x00ad_88f0;
const SOUND_IS_PLAYING: u32 = 0x00ad_8930;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
/// `SoundList::Append` (`007A19A0`, the handle) and `SoundList::FreeAll` (`0076B7A0`).
const SOUND_LIST_APPEND: u32 = 0x007a_19a0;
const SOUND_LIST_FREE_ALL: u32 = 0x0076_b7a0;
/// The subtitles' add (`007A1AC0`, the text) and clear (`007A1C30`, a flag).
const SUBTITLES_ADD: u32 = 0x007a_1ac0;
const SUBTITLES_CLEAR: u32 = 0x007a_1c30;
/// `HUDMainMenu::ClearSubtitlesString` (`00775670`, `thiscall`).
const CLEAR_SUBTITLES_STRING: u32 = 0x0077_5670;
/// `Character` (the flag), `TESForm::SetTemporary`, `TESObjectREFR::SetObjectReference` (the base
/// form): the speaker.
const CHARACTER_CONSTRUCT: u32 = 0x008d_1f40;
const FORM_SET_TEMPORARY: u32 = 0x0048_4490;
const REFR_SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
/// `Conversation` (speaker, listener, topic), `ClearList` (what `~Conversation` calls) and
/// `FirstItem`.
const CONVERSATION_CONSTRUCT: u32 = 0x0083_b850;
const CONVERSATION_CLEAR_LIST: u32 = 0x0083_b930;
const CONVERSATION_FIRST_ITEM: u32 = 0x0083_b9a0;
/// `Conversation::GetCurrentItem` and `DialogueItem::GetCurrentItem` (one folded function),
/// `DialogueItem::FirstResponse` and `NextResponse`.
const GET_CURRENT: u32 = 0x0083_c820;
const FIRST_RESPONSE: u32 = 0x0083_c7b0;
const NEXT_RESPONSE: u32 = 0x0083_c7e0;
/// `TESTopicInfo::RunResult` (`thiscall`: begin (0) or end (1), the speaker).
const TOPIC_INFO_RUN_RESULT: u32 = 0x0061_f170;
/// `TESObjectREFR::GetPos`'s vtable slot (`0x7D`).
const GET_POS_SLOT: u32 = 0x1f4;

/// The audio flags 5.28 passes: a sound note's `2D | 0x100`; the start and stop sounds'
/// `0x100 | SystemSound | 2D`.
const SOUND_NOTE_FLAGS: u32 = 0x101;
const SYSTEM_SOUND_FLAGS: u32 = 0x121;
/// The voice lines' flags, `*(uint32_t*)0x7974CA`: the game's `push 0x105` immediate; JIP's
/// voice modulation fix writes its third byte (the seam `0x7974CC`).
const VOICE_FLAGS: u32 = 0x105;
const VOICE_FLAGS_SITE: u32 = 0x0079_74cc;
/// A voice line's volume (0.9f).
const VOICE_VOLUME: f32 = 0.9;

const START_SOUND: &[u8] = b"UIPipBoyHolotapeStart";
const STOP_SOUND: &[u8] = b"UIPipBoyHolotapeStop";

/// A `BSSoundHandle` on the stack, in its default state; 5.28's destructor does nothing.
fn with_handle<R>(e: &mut Engine, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(HANDLE_SIZE, |e, handle| {
        let handle = handle.addr();
        e.mem.set_u32(handle, u32::MAX);
        e.mem.set_u32(handle + 4, 0);
        e.mem.set_u32(handle + 8, 0);
        f(e, handle)
    })
}

/// The voice lines' audio flags: the game's, or JIP's seam's answer when its voice modulation fix
/// is on (as the game's own `note_voice_flags` asks it).
fn voice_flags(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::VOICE_MODULATION_FIX != 0 {
        e.site(VOICE_FLAGS_SITE, &[VOICE_FLAGS])
            .unwrap_or(VOICE_FLAGS)
    } else {
        VOICE_FLAGS
    }
}

/// The editor-named system sound played at the player's position (`GetSoundHandleByEditorName`,
/// `SetPosition(player->GetPos())`, `Play(false)`); without a player, not positioned.
fn play_system_sound(e: &mut Engine, name: &[u8]) {
    let audio = e.mem.u32(AUDIO);
    with_guest_text(e, name, |e, name| {
        with_handle(e, |e, handle| {
            e.call(
                SOUND_BY_EDITOR_NAME,
                &args![audio, handle, name, SYSTEM_SOUND_FLAGS],
            );
            let player = e.mem.u32(PLAYER);
            if player != 0 {
                let at = e.vcall(player, GET_POS_SLOT, &args![]).u32();
                let (x, y, z) = (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8));
                e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
            }
            e.call(SOUND_PLAY, &args![handle, 0u32]);
        });
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameUI.cpp: MapMenu::StopHolotape.
/// Stops the current sound, frees the sounds and the subtitles, clears the menu's fields, plays
/// the stop sound unless the flag says not to (the flag cleared after), leaves the dialogue audio
/// and clears the HUD's subtitles.
fn stop_holotape(e: &mut Engine, menu: u32) {
    let current = e.mem.u32(menu + CURRENT_SOUND);
    if current != 0 && e.call(SOUND_IS_PLAYING, &args![current]).bool() {
        e.call(SOUND_STOP, &args![current]);
    }
    e.call(SOUND_LIST_FREE_ALL, &args![menu + DIALOGUES]);
    e.call(SUBTITLES_CLEAR, &args![menu + SUBTITLES, 1u32]);
    e.mem.set_u32(menu + CURRENT_SOUND, 0);
    e.mem.set_u32(menu + TOTAL_TIME, 0.0f32.to_bits());
    e.mem.set_u32(menu + PLAY_START_TIME, 0);
    e.mem.set_u8(menu + PLAYING, 0);
    if !no_stop_sound(e) {
        play_system_sound(e, STOP_SOUND);
    }
    set_no_stop_sound(e, false);
    let audio = e.mem.u32(AUDIO);
    e.call(FADE_OUT_DIALOGUE, &args![audio]);
    e.mem.set_u8(DIALOGUE_FLAG, 0);
    let hud = e.mem.u32(HUD);
    if hud != 0 {
        e.call(CLEAR_SUBTITLES_STRING, &args![hud]);
    }
}

/// A sound note: its sound (the note's `voice`, a `TESSound`) appended to the menu's sounds.
fn append_sound_note(e: &mut Engine, menu: u32, sound: u32) {
    let audio = e.mem.u32(AUDIO);
    let id = form_id(e, sound);
    with_handle(e, |e, handle| {
        e.call(SOUND_BY_ID, &args![audio, handle, id, SOUND_NOTE_FLAGS]);
        e.call(SOUND_LIST_APPEND, &args![menu + DIALOGUES, handle]);
    });
    e.mem.set_u8(menu + PLAYING, 1);
}

/// One voice line: its sound, from the response's voice file path (the empty text for none, as
/// `BSString::c_str`), at volume 0.9 appended to the menu's sounds.
fn append_voice_line(e: &mut Engine, menu: u32, response: u32, flags: u32) {
    let audio = e.mem.u32(AUDIO);
    let path = e.mem.u32(response + RESPONSE_VOICE_PATH);
    let length = e.mem.u16(response + RESPONSE_VOICE_PATH + STRING_LENGTH);
    let make = |e: &mut Engine, handle: u32, path: u32| {
        e.call(SOUND_BY_FILE_PATH, &args![audio, handle, path, flags, 0u32]);
        e.call(SOUND_SET_VOLUME, &args![handle, VOICE_VOLUME.to_bits()]);
        e.call(SOUND_LIST_APPEND, &args![menu + DIALOGUES, handle]);
    };
    with_handle(e, |e, handle| {
        if path != 0 && length != 0 {
            make(e, handle, path);
        } else {
            with_guest_text(e, b"", |e, empty| make(e, handle, empty));
        }
    });
}

/// A voice note: a temporary `Character` of the note's speaker and a `Conversation` of it, the
/// player and the note's topic; each response's subtitle added, its result script run before and
/// after its sound is made. Both are deleted afterwards.
fn append_voice_note(e: &mut Engine, menu: u32, topic: u32, speaker: u32) {
    let character = e
        .call(HEAP_ALLOCATE, &args![GAME_HEAP, CHARACTER_SIZE])
        .u32();
    e.call(CHARACTER_CONSTRUCT, &args![character, 0u32]);
    e.call(FORM_SET_TEMPORARY, &args![character]);
    e.call(REFR_SET_OBJECT_REFERENCE, &args![character, speaker]);
    let conversation = e
        .call(HEAP_ALLOCATE, &args![GAME_HEAP, CONVERSATION_SIZE])
        .u32();
    let player = e.mem.u32(PLAYER);
    e.call(
        CONVERSATION_CONSTRUCT,
        &args![conversation, character, player, topic],
    );
    let flags = voice_flags(e);
    e.call(CONVERSATION_FIRST_ITEM, &args![conversation]);
    let first = e.call(GET_CURRENT, &args![conversation]).u32();
    if first != 0 && e.call(FIRST_RESPONSE, &args![first]).bool() {
        e.mem.set_u8(menu + PLAYING, 1);
        loop {
            let item = e.call(GET_CURRENT, &args![conversation]).u32();
            let response = e.call(GET_CURRENT, &args![item]).u32();
            if response == 0 {
                break;
            }
            e.call(SUBTITLES_ADD, &args![menu + SUBTITLES, response]);
            let info = e.mem.u32(item + ITEM_TOPIC_INFO);
            e.call(TOPIC_INFO_RUN_RESULT, &args![info, 0u32, character]);
            append_voice_line(e, menu, response, flags);
            e.call(TOPIC_INFO_RUN_RESULT, &args![info, 1u32, character]);
            if !e.call(NEXT_RESPONSE, &args![item]).bool() {
                break;
            }
        }
    }
    e.call(CONVERSATION_CLEAR_LIST, &args![conversation]);
    e.call(HEAP_FREE, &args![GAME_HEAP, conversation]);
    e.vcall(character, 0x10, &args![1u32]);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameUI.cpp: MapMenu::PlayHolotape.
/// Stops a holotape that is playing, then queues the note's sound or voice lines. When something
/// plays: the start sound, or (without `play_sounds`) the flag that the next stop is silent; the
/// dialogue flag set and the dialogue audio faded in.
fn play_holotape(e: &mut Engine, menu: u32, note: u32, play_sounds: bool) {
    if e.mem.u8(menu + PLAYING) != 0 {
        stop_holotape(e, menu);
    }
    let kind = e.mem.u8(note + NOTE_TYPE);
    let voice = e.mem.u32(note + NOTE_VOICE);
    if voice != 0 {
        if kind == NOTE_SOUND {
            append_sound_note(e, menu, voice);
        } else if kind == NOTE_VOICE_TYPE {
            let speaker = e.mem.u32(note + NOTE_SPEAKER);
            append_voice_note(e, menu, voice, speaker);
        }
    }
    if e.mem.u8(menu + PLAYING) != 0 {
        if play_sounds {
            play_system_sound(e, START_SOUND);
        } else {
            set_no_stop_sound(e, true);
        }
        e.mem.set_u8(DIALOGUE_FLAG, 1);
        let audio = e.mem.u32(AUDIO);
        e.call(FADE_IN_DIALOGUE, &args![audio]);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_StopHolotape_Execute.
/// With the integer (0 when not read), the flag that the stop plays no sound set when it is 0;
/// the holotape stopped and the result 1. With no map menu the result stays 0.
fn stop_holotape_command(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    set_no_stop_sound(e, read.int(0, 0) == 0);
    let menu = e.mem.u32(MAP_MENU);
    if menu != 0 {
        stop_holotape(e, menu);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_PlayHolotape_Execute.
/// With a `BGSNote` of type sound or voice, the note played (the second integer, 1 when not read,
/// above 0: with the start sound) and the result 1; any other form, a failed read or no map menu:
/// the result 0.
fn play_holotape_command(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && note != 0 && vtable(e, note) == VTBL_NOTE {
        let kind = e.mem.u8(note + NOTE_TYPE);
        let menu = e.mem.u32(MAP_MENU);
        if (kind == NOTE_SOUND || kind == NOTE_VOICE_TYPE) && menu != 0 {
            play_holotape(e, menu, note, read.int(1, 1) as i32 > 0);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "holotape_tests.rs"]
mod tests;
