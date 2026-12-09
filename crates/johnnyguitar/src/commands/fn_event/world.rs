//! `JG/functions/fn_event.cpp`'s events of the world: a cell's seen data stored
//! (`SetJohnnySeenDataEventHandler`) and a radio's sound attached or detached
//! (`SetJohnnyOnRadioPostSoundAttachEventHandler`), each with a form filter (the cell, the radio's
//! base; none: every one passes). Their seams (`JG/events/JohnnyEvents.cpp`'s
//! `HandleSeenDataUpdateEvent` and `RadioTuneOnHook`) are asked by the cell's seen data updates
//! (`00555f60`, `TESObjectCELL::GetIntSeenSection`) and the radio calls of `005113f0` and
//! `00579ac0`.

use super::events::{call, callbacks, Event};
use super::set_on_form;
use crate::commands::Handlers;
use engine_core::extend::{Owner, SiteFn, SiteSlot};
use engine_core::prelude::*;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_SEEN_DATA, set_on_seen_data, None),
    (SET_ON_RADIO_POST_SOUND_ATTACH, set_on_radio_post_sound_attach, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_SEEN_DATA: u32 = 0x3158;
pub(crate) const SET_ON_RADIO_POST_SOUND_ATTACH: u32 = 0x31fc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnySeenDataEventHandler_Execute.
/// OnSeenDataUpdate with the cell filter.
fn set_on_seen_data(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::SeenDataUpdate)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnRadioPostSoundAttachEventHandler_Execute.
/// OnRadioPostSoundAttach with the radio filter.
fn set_on_radio_post_sound_attach(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::RadioPostSoundAttach)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleSeenDataUpdateEvent (its callbacks).
/// A cell's seen data about to be stored: each callback whose filter has the cell, with the cell.
fn seen_data_update(e: &mut Engine, cell: u32) {
    for cb in callbacks(e, Event::SeenDataUpdate) {
        if cb.has_base(e, 0, cell) {
            call(e, cb.script, vec![cell]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleOnRadioPostSoundAttach.
/// A radio reference's sound attached (`active`) or detached: each callback whose filter has its
/// base, with the reference and 1 or 0. No reference: nothing.
fn radio_post_sound_attach(e: &mut Engine, radio: u32, active: bool) {
    if radio == 0 {
        return;
    }
    for cb in callbacks(e, Event::RadioPostSoundAttach) {
        if cb.has_base(e, 0, radio) {
            call(e, cb.script, vec![radio, u32::from(active)]);
        }
    }
}

// ---- the seams ----

/// The seams, each with its handler.
const SITES: [(SiteSlot, SiteFn); 5] = [
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0051_1816), radio_site),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0055_678a),
        seen_data_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0055_7053),
        seen_data_site,
    ),
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0057_9c64), radio_site),
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0057_a23a), radio_site),
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleSeenDataUpdateEvent.
/// Before the cell's extra data list is taken to store new seen data (words: the cell): the event.
/// The exe's call (`004610D0`, the same list) follows.
fn seen_data_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    seen_data_update(e, w[0]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// RadioTuneOnHook::Hook.
/// After the radio call (`008325B0`; words: its reference and its `bool`): the event.
fn radio_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    radio_post_sound_attach(e, w[0], w[1] & 0xff != 0);
    None
}

/// The seams (from [`super::install`], with JohnnyGuitar answering "installed").
pub(super) fn install(e: &mut Engine) {
    for (slot, handler) in SITES {
        e.on_site(slot, handler);
    }
}
