//! `JG/functions/fn_event.cpp` (JohnnyGuitar NVSE 5.28), the event handlers built so far: a
//! script registered to (or removed from) one of JohnnyGuitar's events ([`events`]): a dying actor
//! (`SetJohnnyOnDyingEventHandler`), a completed challenge
//! (`SetJohnnyOnChallengeCompleteEventHandler`), the crosshair's reference
//! (`SetJohnnyOnCrosshairEventHandler`), a completed quest (`SetJohnnyOnCompleteQuestEventHandler`),
//! the settings saved (`SetJohnnyOnSettingsUpdateEventHandler`), a perk added or removed
//! (`SetJohnnyOnAddPerkEventHandler`, `SetJohnnyOnRemovePerkEventHandler`), the player's actor
//! values (`SetOnActorValueChangeEventHandler`), the keyboard or controller selection
//! (`SetJohnnyOnKeyboardControllerSelectionChangeEventHandler`), the sleep/wait menu's button
//! (`SetJohnnyOnSleepWaitEventHandler`) and the render updates
//! (`SetJohnnyOnRenderUpdateEventHandler`).
//!
//! The other events' commands are in [`quests`], [`world`], [`actors`] and [`dialogue`].
//!
//! Each reads its arguments (`ExtractArgsEx`: add or remove, the script, the flags, the filter) and
//! acts only on a read that succeeded with a script (`IS_TYPE(script, Script)`); "add" is any
//! non-zero first argument. The result is left alone.

pub mod actors;
pub mod dialogue;
pub mod events;
pub mod quests;
pub mod world;

use super::Handlers;
use engine_core::prelude::*;
use events::Event;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_DYING, set_on_dying, None),
    (SET_ON_CHALLENGE_COMPLETE, set_on_challenge_complete, None),
    (SET_ON_CROSSHAIR, set_on_crosshair, None),
    (SET_ON_COMPLETE_QUEST, set_on_complete_quest, None),
    (SET_ON_SETTINGS_UPDATE, set_on_settings_update, None),
    (SET_ON_ADD_PERK, set_on_add_perk, None),
    (SET_ON_REMOVE_PERK, set_on_remove_perk, None),
    (SET_ON_RENDER_UPDATE, set_on_render_update, None),
    (SET_ON_ACTOR_VALUE_CHANGE, set_on_actor_value_change, None),
    (SET_ON_SELECTION_CHANGE, set_on_selection_change, None),
    (SET_ON_SLEEP_WAIT, set_on_sleep_wait, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_DYING: u32 = 0x314c;
pub(crate) const SET_ON_CHALLENGE_COMPLETE: u32 = 0x3166;
pub(crate) const SET_ON_CROSSHAIR: u32 = 0x316e;
pub(crate) const SET_ON_COMPLETE_QUEST: u32 = 0x317c;
pub(crate) const SET_ON_SETTINGS_UPDATE: u32 = 0x317f;
pub(crate) const SET_ON_ADD_PERK: u32 = 0x318d;
pub(crate) const SET_ON_REMOVE_PERK: u32 = 0x318e;
pub(crate) const SET_ON_RENDER_UPDATE: u32 = 0x319f;
pub(crate) const SET_ON_ACTOR_VALUE_CHANGE: u32 = 0x31c4;
pub(crate) const SET_ON_SELECTION_CHANGE: u32 = 0x3203;
pub(crate) const SET_ON_SLEEP_WAIT: u32 = 0x3211;

/// `Script`'s vtable (`IS_TYPE(script, Script)`).
const SCRIPT_VTABLE: u32 = 0x0103_7094;
/// `kAVCode_DamageThreshold`, the last actor value.
const DAMAGE_THRESHOLD: i32 = 76;

/// The events' install (from [`super::install`], which runs only while JohnnyGuitar answers
/// "installed").
pub fn install(e: &mut Engine) {
    events::install(e);
    quests::install(e);
    world::install(e);
    actors::install(e);
    dialogue::install(e);
}

/// The common head: the read, and the script when the read succeeded with one.
fn read_script(e: &mut Engine, a: &CommandArgs) -> Option<Read> {
    let read = Read::of(e, a);
    let script = read.form(1);
    (read.ok && script != 0 && e.mem.u32(script) == SCRIPT_VTABLE).then_some(read)
}

/// The body of an event of one form filter (the form argument; none: every form passes), the
/// submodules' quest, seen data, radio and reputation events.
fn set_on_form(e: &mut Engine, w: &[u32], event: Event) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.form(3)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, event, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnDyingEventHandler_Execute.
/// OnDying with the form filter (none: every actor passes).
fn set_on_dying(e: &mut Engine, w: &[u32]) -> Ret {
    set_with_form_filter(e, w, Event::Dying)
}

/// The handlers whose only filter is a form (none: every form passes).
fn set_with_form_filter(e: &mut Engine, w: &[u32], event: Event) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.form(3)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, event, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnChallengeCompleteEventHandler_Execute.
/// OnChallengeComplete with the challenge filter.
fn set_on_challenge_complete(e: &mut Engine, w: &[u32]) -> Ret {
    set_with_form_filter(e, w, Event::ChallengeComplete)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnCompleteQuestEventHandler_Execute.
/// OnCompleteQuest with the quest filter.
fn set_on_complete_quest(e: &mut Engine, w: &[u32]) -> Ret {
    set_with_form_filter(e, w, Event::CompleteQuest)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnAddPerkEventHandler_Execute.
/// OnAddPerk with the perk filter.
fn set_on_add_perk(e: &mut Engine, w: &[u32]) -> Ret {
    set_with_form_filter(e, w, Event::AddPerk)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnRemovePerkEventHandler_Execute.
/// OnRemovePerk with the perk filter.
fn set_on_remove_perk(e: &mut Engine, w: &[u32]) -> Ret {
    set_with_form_filter(e, w, Event::RemovePerk)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnSettingsUpdateEventHandler_Execute.
/// OnSettingsUpdate, no filter.
fn set_on_settings_update(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::SettingsUpdate, read.form(1), &[], toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnCrosshairEventHandler_Execute.
/// OnCrosshair with the form filter and the base form type filter (-1, every type, when not
/// given).
fn set_on_crosshair(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.form(3), read.int(4, u32::MAX)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::Crosshair, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnActorValueChangeEventHandler_Execute.
/// The player's OnActorValueChange for the actor value given (-1 when not: every value passes),
/// with the flags as the callback's (1: the values not floored); an index above 76 does nothing.
fn set_on_actor_value_change(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let player = e.mem.u32(events::PLAYER);
    if let Some(read) = read_script(e, &a) {
        let index = read.int(3, u32::MAX);
        if index as i32 <= DAMAGE_THRESHOLD {
            let filter = [player, index];
            let toggle = read.int(0, 0) != 0;
            let flags = read.int(2, 0);
            events::set(
                e,
                Event::ActorValueChange,
                read.form(1),
                &filter,
                toggle,
                flags,
            );
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnKeyboardControllerSelectionChangeEventHandler_Execute.
/// OnKeyboardControllerSelectionChange for the menu id given (0, every menu, when not).
fn set_on_selection_change(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.int(3, 0)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::SelectionChange, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnSleepWaitEventHandler_Execute.
/// OnSleepWaitEvent for 1 (wait) or 2 (sleep) (0, both, when not given).
fn set_on_sleep_wait(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.int(3, 0)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::SleepWait, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

/// `RegisterOnRender`'s flags: not in rendered menu mode, not in game mode, the pre-update
/// instead of game mode's.
const NOT_IN_RENDERED_MENU: u32 = 1;
const NOT_IN_GAME_MODE: u32 = 2;
const GAME_PRE_UPDATE: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnRenderUpdateEventHandler_Execute, and JG/events/JohnnyEvents.cpp:
// RegisterOnRender.
/// The render updates the optional flags choose: game mode's (or the pre-update's, flag 4) unless
/// flag 2, rendered menu mode's unless flag 1. No user flags.
fn set_on_render_update(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let script = read.form(1);
        let toggle = read.int(0, 0) != 0;
        let flags = read.int(3, 0);
        if flags & NOT_IN_GAME_MODE == 0 {
            let event = if flags & GAME_PRE_UPDATE == 0 {
                Event::RenderGameMode
            } else {
                Event::RenderPre
            };
            events::set(e, event, script, &[], toggle, 0);
        }
        if flags & NOT_IN_RENDERED_MENU == 0 {
            events::set(e, Event::RenderMenu, script, &[], toggle, 0);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_event_tests.rs"]
mod tests;
