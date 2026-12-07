//! JohnnyGuitar's dialogue response overrides (`JG/internal/JG/DialogueResponseOverride.cpp`):
//! `SetDialogResponseOverrideValues` gives a topic info's response (by its number) an emotion, an
//! emotion value, a speaker and a listener idle and flags, kept by the info's form id. Each
//! `DialogueResponse` the game builds (its constructor's `RET 0x14`, JohnnyGuitar's jump at
//! `0x83D413`) takes the override of its info and response number: an emotion below 8, an emotion
//! value above 0, an idle that is an idle form (or none), flags other than `0xFFFFFFFF` (their low
//! byte, the response's `bUseEmotion`). Kept for the run, never saved or cleared.
//!
//! `JohnnyFixes::Install` puts the jump in.
//!
//! Left out: JohnnyGuitar's game setting `iOverrideDialogueEmotionValues` (from 1 an emotion
//! other than neutral takes `iStandardEmotionValue`) is one of its own settings, not built here;
//! JohnnyGuitar starts it at 0, where it does nothing. Its cache of the responses read at a topic
//! info's load (`hk_TESTopicInfo_Load`, the original at `0x104D5D4`) is never installed in 5.28,
//! so nothing reads the load there.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

/// `DialogueResponseOverride::Install`'s `WriteRelJump(0x83D413, ..)`: the `DialogueResponse`
/// constructor's (`0083D280`) return.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0083_d413);

/// `TESIdleForm`'s vtable (`kVtbl_TESIdleForm`, what `IS_TYPE` compares).
const IDLE_VTABLE: u32 = 0x0104_9d0c;
/// `kEmotionMax`.
const EMOTION_MAX: u32 = 8;
/// `TESResponse::kData.ucResponseID` (+0xC).
const RESPONSE_ID: u32 = 0xc;
/// `DialogueResponse`: `emotionType` (+8), `emotionValue` (+0xC), `speakerAnimation` (+0x18),
/// `listenerAnimation` (+0x1C), `flags` (+0x24, a byte).
const EMOTION: u32 = 0x8;
const EMOTION_VALUE: u32 = 0xc;
const SPEAKER_IDLE: u32 = 0x18;
const LISTENER_IDLE: u32 = 0x1c;
const FLAGS: u32 = 0x24;

/// `DialogueEmotionOverride`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Override {
    pub emotion: u32,
    pub emotion_value: i32,
    pub speaker_idle: u32,
    pub listener_idle: u32,
    pub flags: u32,
}

/// `overrideMap`: a topic info's form id to its responses' overrides by number.
#[derive(Default)]
pub struct Overrides(Mutex<HashMap<u32, BTreeMap<u32, Override>>>);

fn overrides(e: &mut Engine) -> std::sync::MutexGuard<'_, HashMap<u32, BTreeMap<u32, Override>>> {
    e.ext_free::<Overrides>()
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The map and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Overrides>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DialogueResponseOverride.cpp:
// Set.
/// Response `number` of the topic info with form id `info` takes `values`.
pub fn set(e: &mut Engine, info: u32, number: u32, values: Override) {
    overrides(e).entry(info).or_default().insert(number, values);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DialogueResponseOverride.cpp:
// Remove.
/// Response `number`'s override taken out (the info's entry with it when it was the last).
pub fn remove(e: &mut Engine, info: u32, number: u32) {
    let mut map = overrides(e);
    if let Some(responses) = map.get_mut(&info) {
        responses.remove(&number);
        if responses.is_empty() {
            map.remove(&info);
        }
    }
}

/// The override of response `number` of the topic info with form id `info`.
pub fn get(e: &mut Engine, info: u32, number: u32) -> Option<Override> {
    overrides(e).get(&info)?.get(&number).copied()
}

/// An override's idle goes in when it is an idle form or none.
fn takes_idle(e: &Engine, idle: u32) -> bool {
    idle == 0 || super::vtable(e, idle) == IDLE_VTABLE
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DialogueResponseOverride.cpp:
// DialogueResponse_Init (asm_jumpManHook).
/// The seam (words: the response, quest, topic, info, speaker, the response record): the info's
/// override for the record's response number written into the response. JohnnyGuitar reads the
/// info and the record unchecked; a constructor without either (the game's own, for no record)
/// is left as it is. The constructor still answers the response.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (response, info, record) = (w[0], w[3], w[5]);
    if info == 0 || record == 0 {
        return None;
    }
    let id = super::form_id(e, info);
    let number = u32::from(e.mem.u8(record + RESPONSE_ID));
    let o = get(e, id, number)?;
    if o.emotion < EMOTION_MAX {
        e.mem.set_u32(response + EMOTION, o.emotion);
    }
    if o.emotion_value > 0 {
        e.mem
            .set_u32(response + EMOTION_VALUE, o.emotion_value as u32);
    }
    if takes_idle(e, o.speaker_idle) {
        e.mem.set_u32(response + SPEAKER_IDLE, o.speaker_idle);
    }
    if takes_idle(e, o.listener_idle) {
        e.mem.set_u32(response + LISTENER_IDLE, o.listener_idle);
    }
    if o.flags != u32::MAX {
        e.mem.set_u8(response + FLAGS, o.flags as u8);
    }
    None
}
