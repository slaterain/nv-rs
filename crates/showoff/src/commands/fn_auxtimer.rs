//! `SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h` (ShowOff NVSE 1.84), the aux timers' commands built
//! so far: `AuxTimerStart`, `AuxTimerStop` (`AuxTimerErase`), `AuxTimerTimeElapsed` and
//! `AuxTimerTimeLeft`. The timers, their countdown and
//! their co-save are [`crate::aux_timers`] and [`crate::cosave`].
//!
//! A command names a timer as [`Info`] does (its name, the form argument or the calling reference,
//! the player for none, and the script's mod), finds it unless it is waiting to go, and when it
//! changes a saved timer marks the timers changed for the co-save and the calling reference
//! modified (`MarkAsModified(0)`).
//!
//! The commands are Demorome's own (ShowOff NVSE 1.84 at 3df48c8), on JIP LN NVSE's owner and mod
//! scheme (GPL-3.0). `AuxTimerStart` called from a timer event while the timers count down makes
//! the timer at once (1.84 queues it, IntoTheRough's fix): [`crate::aux_timers`] says how the
//! countdown takes it.

use super::Handlers;
use crate::aux_timers::{flag, timers, Info, Timer, PLAYER};
use crate::cosave::{self, changed};
use crate::events::{self, Dispatch, TimerEvent};
use engine_core::prelude::*;
use jip::cosave::lookup_form;
use nvse::args::Arg;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (AUX_TIMER_START, Some(aux_timer_start), None),
    (AUX_TIMER_STOP, Some(aux_timer_stop), None),
    (AUX_TIMER_TIME_ELAPSED, Some(aux_timer_time_elapsed), None),
    (AUX_TIMER_TIME_LEFT, Some(aux_timer_time_left), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const AUX_TIMER_START: u32 = 0x3d3e;
pub(crate) const AUX_TIMER_STOP: u32 = 0x3d3f;
pub(crate) const AUX_TIMER_TIME_ELAPSED: u32 = 0x3d41;
pub(crate) const AUX_TIMER_TIME_LEFT: u32 = 0x3d43;

/// `char varName[0x50]`.
const NAME_BUFFER: usize = 0x50;

/// `TESForm::MarkAsModified` (vtable `+0x48`).
const MARK_AS_MODIFIED: u32 = 0x48;

/// A timer command's read: the timer its name (argument 0) and its form argument (`form`) name,
/// with the calling reference (the player for none) the commands mark modified; `None` when the
/// read failed or the timer has no name or owner.
struct Named {
    info: Info,
    this: u32,
    read: Read,
}

fn named(e: &mut Engine, a: &CommandArgs, form: usize, command: &str) -> Option<Named> {
    let read = Read::of(e, a);
    let name = arg_in_buffer(e, &read, 0, NAME_BUFFER, command);
    if !read.ok {
        return None;
    }
    let this = if a.this_obj != 0 {
        a.this_obj
    } else {
        e.mem.u32(PLAYER)
    };
    let info = Info::new(e, read.form(form), this, a.script, &name)?;
    Some(Named { info, this, read })
}

/// The command's timer as the events get it: the name as the command was given it, the owner's
/// form looked up by its id.
fn dispatch(e: &mut Engine, event: TimerEvent, info: &Info) {
    let d = Dispatch {
        owner: info.owner,
        name: &info.name,
        mod_index: info.mod_index,
        public: info.public(),
        form: lookup_form(e, info.owner),
    };
    events::dispatch(e, event, &d, None);
}

/// A saved timer changed: the timers marked changed and the calling reference modified.
fn saved_changed(e: &mut Engine, n: &Named) {
    if !n.info.temp {
        cosave::mark_changed(e, changed::TIMERS);
        e.vcall(n.this, MARK_AS_MODIFIED, &[0]);
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h:
// Cmd_AuxTimerStart_Execute.
/// Starts the timer (made when not there): with a time, from that time with the flags given
/// (the defaults without); with none (-1), a timer that is there again from its time, its flags
/// replaced only when given and not the defaults. Sends `OnTimerStart`. 1 when the timer started;
/// 0 for no timer and no time.
fn aux_timer_start(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(n) = named(e, &a, 3, "AuxTimerStart") else {
        return handled(true);
    };
    let time = match n.read.args.get(1) {
        Some(Arg::Double(v)) => *v,
        _ => -1.0,
    };
    let flags = n.read.int(2, flag::DEFAULTS);
    let t = timers(e);
    if t.find(&n.info).is_none() && time == -1.0 {
        return handled(true);
    }
    let timer = t.find_or_make(&n.info);
    if time == -1.0 {
        if flags != flag::DEFAULTS {
            timer.flags = flags;
        }
        timer.restart();
    } else {
        timer.set_countdown(time);
        timer.flags = flags;
    }
    dispatch(e, TimerEvent::Start, &n.info);
    saved_changed(e, &n);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h:
// Cmd_AuxTimerStop_Execute.
/// Stops the timer: `OnTimerStop` sent first when asked (the optional integer), then the timer
/// marked to go at the end of the frame (no command finds it from now on). 1 when it was there.
fn aux_timer_stop(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(n) = named(e, &a, 2, "AuxTimerStop") else {
        return handled(true);
    };
    let fire = n.read.int(1, 0);
    if timers(e).find(&n.info).is_none() {
        return handled(true);
    }
    if fire != 0 {
        dispatch(e, TimerEvent::Stop, &n.info);
    }
    let t = timers(e);
    t.queue_removal(&n.info);
    let i = &n.info;
    if let Some(timer) = t.entry(i.temp, i.mod_index, i.owner, &i.name) {
        timer.flags |= flag::PENDING_REMOVAL;
    }
    saved_changed(e, &n);
    a.set_result(e, 1.0);
    handled(true)
}

/// A getter: -1 unless the timer is there (not waiting to go), else what `get` reads of it.
fn get(e: &mut Engine, w: &[u32], form: usize, command: &str, get: fn(&Timer) -> f64) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let Some(n) = named(e, &a, form, command) else {
        return handled(true);
    };
    if let Some(t) = timers(e).find(&n.info) {
        let v = get(t);
        a.set_result(e, v);
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h:
// Cmd_AuxTimerTimeElapsed_Execute.
/// The time it counts down from less the time left (pauses not taken off); -1 for no timer. The
/// optional integer is read and not used.
fn aux_timer_time_elapsed(e: &mut Engine, w: &[u32]) -> Ret {
    get(e, w, 2, "AuxTimerTimeElapsed", |t| t.countdown - t.remaining)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h:
// Cmd_AuxTimerTimeLeft_Execute.
/// The time left; -1 for no timer.
fn aux_timer_time_left(e: &mut Engine, w: &[u32]) -> Ret {
    get(e, w, 1, "AuxTimerTimeLeft", |t| t.remaining)
}

#[cfg(test)]
#[path = "fn_auxtimer_tests.rs"]
mod tests;
