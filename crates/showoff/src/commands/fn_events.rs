//! `SHOWOFF-NVSE/Events/ShowOffEvents.h` (ShowOff NVSE 1.84), the event handlers built so far: a
//! script registered to (or removed from) the aux timers' events ([`crate::events`]):
//! `SetOnAuxTimerStartHandler` (`SetOnTimerStartHandler`), `SetOnAuxTimerStopHandler`
//! (`SetOnTimerStopHandler`) and `SetOnAuxTimerUpdateHandler` (`SetOnTimerUpdateHandler`).
//!
//! Each reads add or remove (any non-zero adds), the script, the timer's name (`char
//! strBuf[0x80]`) and an optional form, and acts on any read that succeeded: 1.84's guard,
//! `!(ExtractArgsEx(...) || NOT_TYPE(script, Script))`, checks the script's type only after a
//! read that failed (where the port does nothing; 1.84 goes on with what its stack held). The
//! filter's owner is the form argument's id, else the calling reference's, else the player's
//! (the form itself, not a reference's base form). The result is left alone.
//!
//! ShowOff NVSE 1.84 at 3df48c8 (the framework: JohnnyGuitar NVSE's, "Credits to Karut").

use super::Handlers;
use crate::aux_timers::PLAYER;
use crate::events::{self, TimerEvent};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_AUX_TIMER_START, Some(set_on_aux_timer_start), None),
    (SET_ON_AUX_TIMER_STOP, Some(set_on_aux_timer_stop), None),
    (SET_ON_AUX_TIMER_UPDATE, Some(set_on_aux_timer_update), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_AUX_TIMER_START: u32 = 0x3d44;
pub(crate) const SET_ON_AUX_TIMER_STOP: u32 = 0x3d45;
pub(crate) const SET_ON_AUX_TIMER_UPDATE: u32 = 0x3d4c;

/// `char strBuf[0x80]`.
const FILTER_BUFFER: usize = 0x80;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/Events/ShowOffEvents.h:
// Cmd_SetOnAuxTimerStartHandler_Execute, Cmd_SetOnAuxTimerStopHandler_Execute,
// Cmd_SetOnAuxTimerUpdateHandler_Execute (the same body).
/// The script registered to `event` (or removed from it) with the filter: the owner's id and the
/// timer's name. A script argument of none is passed over (1.84 would register it and call it).
fn set_handler(e: &mut Engine, w: &[u32], event: TimerEvent, command: &str) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 2, FILTER_BUFFER, command);
    let script = read.form(1);
    if !read.ok || script == 0 {
        return handled(true);
    }
    let form = match read.form(3) {
        0 if a.this_obj != 0 => a.this_obj,
        0 => e.mem.u32(PLAYER),
        form => form,
    };
    let owner = e.mem.u32(form + 0xc);
    let toggle = read.int(0, 0) != 0;
    events::set(e, event, script, owner, &name, toggle);
    handled(true)
}

fn set_on_aux_timer_start(e: &mut Engine, w: &[u32]) -> Ret {
    set_handler(e, w, TimerEvent::Start, "SetOnAuxTimerStartHandler")
}

fn set_on_aux_timer_stop(e: &mut Engine, w: &[u32]) -> Ret {
    set_handler(e, w, TimerEvent::Stop, "SetOnAuxTimerStopHandler")
}

fn set_on_aux_timer_update(e: &mut Engine, w: &[u32]) -> Ret {
    set_handler(e, w, TimerEvent::Update, "SetOnAuxTimerUpdateHandler")
}

#[cfg(test)]
#[path = "fn_events_tests.rs"]
mod tests;
