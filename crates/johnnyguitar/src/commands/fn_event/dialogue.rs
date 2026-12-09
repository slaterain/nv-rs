//! `JG/functions/fn_event.cpp`'s events of dialogue and messages: an NPC's response shown
//! (`SetOnNPCResponseEventHandler`, filtered by the emotion), a general subtitle shown
//! (`SetOnGeneralSubtitleEventHandler`) and a reputation changed
//! (`SetOnReputationChangeEventHandler`, filtered by the reputation). Their hooks
//! (`JG/events/JohnnyEvents.cpp`'s `HandleOnNPCResponseEvent` and `HandleOnGeneralSubtitleEvent`)
//! are seams asked by `DialogMenu::LoadNextScreen` and `Interface::ShowSubtitle`; the reputation's
//! is `TESReputation`'s change mark (vtable +0x48), wrapped (`ReplaceVirtualFunc`).

use super::events::{self, call, callbacks, Event};
use super::{read_script, set_on_form};
use crate::commands::Handlers;
use engine_core::extend::{Owner, SiteFn, SiteSlot};
use engine_core::prelude::*;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_NPC_RESPONSE, set_on_npc_response, None),
    (SET_ON_GENERAL_SUBTITLE, set_on_general_subtitle, None),
    (SET_ON_REPUTATION_CHANGE, set_on_reputation_change, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_NPC_RESPONSE: u32 = 0x3237;
pub(crate) const SET_ON_GENERAL_SUBTITLE: u32 = 0x323d;
pub(crate) const SET_ON_REPUTATION_CHANGE: u32 = 0x323f;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnNPCResponseEventHandler_Execute.
/// OnNPCResponse for the emotion given (0, every emotion, when not).
fn set_on_npc_response(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.int(3, 0)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::NpcResponse, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnGeneralSubtitleEventHandler_Execute.
/// OnGeneralSubtitle with the integer argument as its form filter (none: every subtitle passes).
/// 5.28 reads the integer into a form pointer, which its registration then reads as a form: a
/// registration with a non-zero one, which crashes the game there, is refused here instead (a
/// deliberate guard); a removal compares it as it is.
fn set_on_general_subtitle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.int(3, 0)];
        let toggle = read.int(0, 0) != 0;
        if !(toggle && filter[0] != 0) {
            events::set(e, Event::GeneralSubtitle, read.form(1), &filter, toggle, 0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnReputationChangeEventHandler_Execute.
/// OnReputationChangeHandler with the reputation filter.
fn set_on_reputation_change(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::ReputationChange)
}

// ---- OnNPCResponse ----

/// The game's empty text (`01011584`), standing in for JohnnyGuitar's own `""` literal.
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `MenuTopic::pFirstResponse` (+0x20, a list node: its item at +0).
const FIRST_RESPONSE: u32 = 0x20;
/// `DialogueResponse`: `strResponseText` (+0), `uiEmotionType` (+8), `uiEmotionValue` (+0xC),
/// `strVoiceFilePath` (+0x10), `uiResponseNumber` (+0x28).
const RESPONSE_TEXT: u32 = 0;
const EMOTION_TYPE: u32 = 0x8;
const EMOTION_VALUE: u32 = 0xc;
const VOICE_FILE_PATH: u32 = 0x10;
const RESPONSE_NUMBER: u32 = 0x28;
/// `BSString`'s length (+4, 16 bits).
const STRING_LENGTH: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSStringT.inl:
// BSStringT::c_str.
/// The string's text when it has one and a length, else the empty text.
fn c_str(e: &Engine, string: u32) -> u32 {
    let text = e.mem.u32(string);
    if text != 0 && e.mem.u16(string + STRING_LENGTH) != 0 {
        text
    } else {
        EMPTY_TEXT
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleOnNPCResponse.
/// A response shown (none: the empty texts and zeros): each callback whose filter has its emotion,
/// or 0, with its text, its voice file's path, its emotion, the emotion's value and its number.
fn npc_response(e: &mut Engine, response: u32) {
    let (mut emotion, mut value, mut number) = (0, 0, 0);
    let (mut text, mut voice) = (EMPTY_TEXT, EMPTY_TEXT);
    if response != 0 {
        emotion = e.mem.u32(response + EMOTION_TYPE);
        value = e.mem.u32(response + EMOTION_VALUE);
        number = e.mem.u32(response + RESPONSE_NUMBER);
        text = c_str(e, response + RESPONSE_TEXT);
        voice = c_str(e, response + VOICE_FILE_PATH);
    }
    for cb in callbacks(e, Event::NpcResponse) {
        if cb.has(0, emotion) || cb.has(0, 0) {
            call(e, cb.script, vec![text, voice, emotion, value, number]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleOnNPCResponseEvent.
/// Before the topic moves to its next response (`0083E110`; words: the `MenuTopic`): the event for
/// its current response when it has one. The exe's call (the same move and answer) follows.
fn npc_response_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let node = e.mem.u32(w[0] + FIRST_RESPONSE);
    if node != 0 {
        let response = e.mem.u32(node);
        npc_response(e, response);
    }
    None
}

// ---- OnGeneralSubtitle ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleOnGeneralSubtitleEvent, HandleOnGeneralSubtitle.
/// Before the HUD shows a subtitle (`HUDMainMenu::ShowSubtitle`; words: the text, the position's
/// x, y and z bits, the target): with a text, each callback whose filter has the target's address
/// (5.28 looks the pointer up among form ids) or 0, with the text, the target and the position.
/// The exe's call follows.
fn general_subtitle_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (text, x, y, z, target) = (w[0], w[1], w[2], w[3], w[4]);
    if text == 0 {
        return None;
    }
    for cb in callbacks(e, Event::GeneralSubtitle) {
        if cb.has(0, target) || cb.has(0, 0) {
            call(e, cb.script, vec![text, target, x, y, z]);
        }
    }
    None
}

// ---- OnReputationChange ----

/// `TESReputation`'s change mark slot (vtable `0104BA24` +0x48), the exe's function there
/// (`TESForm::AddChange`, `00484B60`, `thiscall`: the form, the change flags) and JohnnyGuitar's
/// routine for it.
pub const REPUTATION_CHANGE_SLOT: u32 = 0x0104_ba6c;
const ADD_CHANGE: u32 = 0x0048_4b60;
pub const REPUTATION_CHANGE: u32 = crate::ROUTINES + 0x120;
/// The change flag of the reputation's values.
const CHANGE_VALUES: u32 = 2;
/// `TESReputation::fPositiveReputation` (+0x44) and `fNegativeReputation` (+0x48).
const POSITIVE: u32 = 0x44;
const NEGATIVE: u32 = 0x48;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleOnReputationChangeEvent, HandleOnReputationChange.
/// The change mark (`thiscall`: the reputation, the flags): for flag 2, each callback whose filter
/// has the reputation, with it and its positive and negative values' bits; then the exe's mark.
fn reputation_change(e: &mut Engine, w: &[u32]) -> Ret {
    let (reputation, flags) = (w[0], w[1]);
    if flags & CHANGE_VALUES != 0 {
        let positive = e.mem.u32(reputation + POSITIVE);
        let negative = e.mem.u32(reputation + NEGATIVE);
        for cb in callbacks(e, Event::ReputationChange) {
            if cb.has_base(e, 0, reputation) {
                call(e, cb.script, vec![reputation, positive, negative]);
            }
        }
    }
    e.call(ADD_CHANGE, &[reputation, flags]);
    Ret::default()
}

// ---- the seams and slot ----

/// The seams, each with its handler.
const SITES: [(SiteSlot, SiteFn); 2] = [
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0070_52b8),
        general_subtitle_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0076_30fd),
        npc_response_site,
    ),
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Install (the
// response, subtitle and reputation hooks).
/// From [`super::install`], with JohnnyGuitar answering "installed": the seams and the
/// reputation's change mark.
pub(super) fn install(e: &mut Engine) {
    for (slot, handler) in SITES {
        e.on_site(slot, handler);
    }
    // nv-rs's own: an engine without the exe's data (a test's) has no vtable there.
    if e.mem.is_mapped(REPUTATION_CHANGE_SLOT) {
        e.register(REPUTATION_CHANGE, reputation_change);
        e.mem.set_u32(REPUTATION_CHANGE_SLOT, REPUTATION_CHANGE);
    }
}
