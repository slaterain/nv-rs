//! `JG/functions/fn_event.cpp`'s quest events: a quest started or stopped
//! (`SetJohnnyOnStartQuestEventHandler`, `SetJohnnyOnStopQuestEventHandler`: its enabled bit set
//! or cleared) and failed (`SetJohnnyOnFailQuestEventHandler`), each with a form filter of the quest
//! (none: every quest passes), the scripts called with the quest. Their seams
//! (`JG/events/JohnnyEvents.cpp`'s `OnQuestStartStopEventAsm` and `HandleQuestFail`) are asked by
//! `0060c9c0` and `TESQuest::SetFailed`.

use super::events::{call, callbacks, Event};
use super::set_on_form;
use crate::commands::Handlers;
use engine_core::extend::{Owner, SiteFn, SiteSlot};
use engine_core::prelude::*;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_START_QUEST, set_on_start_quest, None),
    (SET_ON_STOP_QUEST, set_on_stop_quest, None),
    (SET_ON_FAIL_QUEST, set_on_fail_quest, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_START_QUEST: u32 = 0x314d;
pub(crate) const SET_ON_STOP_QUEST: u32 = 0x314e;
pub(crate) const SET_ON_FAIL_QUEST: u32 = 0x317d;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnStartQuestEventHandler_Execute.
/// OnStartQuest with the quest filter.
fn set_on_start_quest(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::StartQuest)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnStopQuestEventHandler_Execute.
/// OnStopQuest with the quest filter.
fn set_on_stop_quest(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::StopQuest)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnFailQuestEventHandler_Execute.
/// OnFailQuest with the quest filter.
fn set_on_fail_quest(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form(e, w, Event::FailQuest)
}

/// Each callback of `event` whose filter has the quest (`IsBaseInFilter`), with the quest.
fn quest_event(e: &mut Engine, event: Event, quest: u32) {
    for cb in callbacks(e, event) {
        if cb.has_base(e, 0, quest) {
            call(e, cb.script, vec![quest]);
        }
    }
}

// ---- the seams ----

/// The seams, each with its handler.
const SITES: [(SiteSlot, SiteFn); 2] = [
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0060_ca24),
        start_stop_site,
    ),
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0060_cb5a), fail_site),
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// OnQuestStartStopEventAsm, HandleQuestStartStop.
/// At the epilogue of `0060c9c0`, the quest's enabled bit set or cleared (words: the quest, the
/// enable byte): OnStartQuest's callbacks for a set bit, OnStopQuest's for a cleared one.
fn start_stop_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let event = if w[1] & 0xff != 0 {
        Event::StartQuest
    } else {
        Event::StopQuest
    };
    quest_event(e, event, w[0]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleQuestFail.
/// Before `TESQuest::SetFailed` shows the failed quest's name (words: the quest): OnFailQuest's
/// callbacks. The exe's call (`0077A480`) follows.
fn fail_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    quest_event(e, Event::FailQuest, w[0]);
    None
}

/// The seams (from [`super::install`], with JohnnyGuitar answering "installed").
pub(super) fn install(e: &mut Engine) {
    for (slot, handler) in SITES {
        e.on_site(slot, handler);
    }
}
