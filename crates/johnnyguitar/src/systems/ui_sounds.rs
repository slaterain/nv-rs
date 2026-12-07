//! JohnnyGuitar's quest update sounds (`JG/internal/JG/ExtraUISounds.cpp`): `SetUIUpdateSound`
//! gives a quest failed, a new quest, a quest completed or a location discovered notice its own
//! sound. The HUD's quest notice (`HUDMainMenu::UpdateQuestText`, `0077a650`) plays its sound
//! through JohnnyGuitar (its call at `0x77A8E9`): for each notice in the game's queue (the list at
//! `0x11D970C`), the sound set for its kind (when one is set) replaces the handle, and the handle
//! plays. Kept for the run, never saved or cleared.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// `ExtraUISounds::Install`'s `WriteRelCall(0x77A8E9, UIUpdateSoundHook)`: `UpdateQuestText`'s
/// play of the notice's sound (`BSSoundHandle::Play`, `00ad8830`).
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0077_a8e9);

/// The kinds `SetSound` takes: `questFailSound`, `questNewSound`, `questCompeteSound`,
/// `locationDiscoverSound`.
pub const QUEST_FAILED: u32 = 1;
pub const QUEST_NEW: u32 = 2;
pub const QUEST_COMPLETED: u32 = 3;
pub const LOCATION_DISCOVERED: u32 = 4;

/// The game's queue of quest notices (`tList<QuestUpdateManager>`, its first node embedded at
/// `0x11D970C`: the item +0, the next node +4) and a notice's `updateType` (+4: `QuestAdded` 0,
/// `QuestCompleted` 1, `QuestFailed` 2, `LocationDiscovered` 3).
pub const QUEUE: u32 = 0x011d_970c;
const UPDATE_TYPE: u32 = 4;

/// The pointer to the audio (`BSWin32Audio::GetSingleton`), its `GetSoundHandleByFormID`
/// (`00AD73B0`, `thiscall`: the handle it fills, the form id, the flags) and the flags
/// JohnnyGuitar passes; `BSSoundHandle::Play` (`00AD8830`, `thiscall`: the flag).
const AUDIO: u32 = 0x011f_6d98;
const HANDLE_BY_FORM_ID: u32 = 0x00ad_73b0;
const FLAGS: u32 = 0x121;
pub const PLAY: u32 = 0x00ad_8830;

/// A `BSSoundHandle`: `uiSoundID` +0, `bAssumeSuccess` +4, `uiState` +8.
const HANDLE_SIZE: u32 = 0xc;
const HANDLE_ASSUME_SUCCESS: u32 = 4;
const HANDLE_STATE: u32 = 8;

/// The four sounds (`TESSound *`, 0 for none), by kind less one.
#[derive(Default)]
struct Sounds([AtomicU32; 4]);

/// The sounds and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Sounds>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraUISounds.cpp: SetSound.
/// The sound of `kind` ([`QUEST_FAILED`] to [`LOCATION_DISCOVERED`]); another kind sets nothing.
pub fn set(e: &mut Engine, sound: u32, kind: u32) {
    if (QUEST_FAILED..=LOCATION_DISCOVERED).contains(&kind) {
        e.ext_free::<Sounds>().0[kind as usize - 1].store(sound, Ordering::Relaxed);
    }
}

/// The sound of `kind`, 0 for none (and for every kind without JohnnyGuitar's sounds).
pub fn get(e: &Engine, kind: u32) -> u32 {
    if !(QUEST_FAILED..=LOCATION_DISCOVERED).contains(&kind) {
        return 0;
    }
    e.ext_get::<Sounds>()
        .map_or(0, |s| s.0[kind as usize - 1].load(Ordering::Relaxed))
}

/// The sound set for a notice's `updateType`, 0 for none.
fn sound_for(e: &Engine, update_type: u32) -> u32 {
    match update_type {
        0 => get(e, QUEST_NEW),
        1 => get(e, QUEST_COMPLETED),
        2 => get(e, QUEST_FAILED),
        3 => get(e, LOCATION_DISCOVERED),
        _ => 0,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraUISounds.cpp:
// UIUpdateSoundHook.
/// The seam (words: the sound handle, the play's flag): for each node of the queue, from its
/// first, the handle replaced by a new one for the sound set for the notice's kind (when one is
/// set; `GetSoundHandleByFormID` with flags 0x121, copied field by field as `operator=` does), then
/// the handle played (flag 0). Always answers: the game's own play is not made. 5.28 reads each
/// node's notice unchecked; here a node without one is only played.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let handle = w[0];
    let mut node = QUEUE;
    loop {
        let notice = e.mem.u32(node);
        let sound = if notice == 0 {
            0
        } else {
            sound_for(e, e.mem.u32(notice + UPDATE_TYPE))
        };
        if sound != 0 {
            replace_handle(e, handle, sound);
        }
        e.call(PLAY, &args![handle, 0u32]);
        node = e.mem.u32(node + 4);
        if node == 0 {
            break;
        }
    }
    Some(0)
}

/// `*handle = BSWin32Audio::GetSingleton()->GetSoundHandleByFormID(sound's id, 0x121)`: a new
/// handle (`BSSoundHandle()`: id -1, not assumed, state 0) filled by the audio and copied over
/// `handle`'s three fields.
fn replace_handle(e: &mut Engine, handle: u32, sound: u32) {
    let id = super::form_id(e, sound);
    let audio = e.mem.u32(AUDIO);
    e.with_stack(HANDLE_SIZE, |e, frame| {
        let new = frame.addr();
        e.mem.set_u32(new, u32::MAX);
        e.mem.set_u8(new + HANDLE_ASSUME_SUCCESS, 0);
        e.mem.set_u32(new + HANDLE_STATE, 0);
        e.call(HANDLE_BY_FORM_ID, &args![audio, new, id, FLAGS]);
        let sound_id = e.mem.u32(new);
        let assume = e.mem.u8(new + HANDLE_ASSUME_SUCCESS);
        let state = e.mem.u32(new + HANDLE_STATE);
        e.mem.set_u32(handle, sound_id);
        e.mem.set_u8(handle + HANDLE_ASSUME_SUCCESS, assume);
        e.mem.set_u32(handle + HANDLE_STATE, state);
    });
}

#[cfg(test)]
#[path = "ui_sounds_tests.rs"]
mod tests;
