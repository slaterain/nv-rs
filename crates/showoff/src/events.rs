//! ShowOff NVSE's events in JohnnyGuitar NVSE's event framework (`SHOWOFF-NVSE/Events/`:
//! `JohnnyEventPredefinitions.h`, `CustomEventFilters.h`, "Credits to Karut (from JohnnyGuitar)
//! for making the Event Framework"), the ones built so far: the aux timers' `OnTimerStart`,
//! `OnTimerStop` and `OnTimerUpdate` (`ShowOffEvents.h`'s `RegisterEvents`).
//!
//! The framework is JohnnyGuitar's, kept in its port's lists
//! ([`johnnyguitar::commands::fn_event::events::List`]): a registration goes to the queue (none
//! for the same script with the same filter), a removal marks the callbacks it matches, and at
//! the main loop ([`update`]) the queue joins the callbacks and the marked ones leave; a
//! callback's script keeps its lambda variables while it is registered. Before a load and at the
//! main menu the timer events' callbacks go ([`flush_timer_events`], `FlushJGInterfaceEvents`;
//! their queues stay).
//!
//! A timer event's filter (`JohnnyEventFiltersOneFormOneString`, ShowOff's own) is an owner's id
//! and a timer's name, both required: a timer passes when its owner's id is that id and its name
//! is that name without case. A callback is called when its filter passes and the timer is shared
//! or of the callback's script's mod, as a user function with no calling reference, the timer's
//! name and its owner (and the frame's time for `OnTimerUpdate`).

use crate::containers::str_equal_ci;
use crate::ShowOff;
use engine_core::prelude::*;
use jip::commands::jip_fn_aux_variable::overriding_mod;
use johnnyguitar::commands::fn_event::events::{Callback, List};
use std::sync::Arc;

/// The aux timers' events (`OnAuxTimerStart`, `OnAuxTimerStop`, `OnAuxTimerUpdate`: `JGCreateEvent`
/// "OnTimerStart" and "OnTimerStop" with two arguments, "OnTimerUpdate" with three; two filters
/// each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerEvent {
    Start,
    Stop,
    Update,
}

/// `JohnnyEventFiltersOneFormOneString`: the owner's id and the name.
#[derive(Debug)]
pub struct TimerFilter {
    pub owner: u32,
    pub name: Vec<u8>,
}

impl TimerFilter {
    // Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/Events/CustomEventFilters.h:
    // JohnnyEventFiltersOneFormOneString::IsInFilter (and `IsFilterEqual`, the same).
    /// Filter 0 is the owner's id, filter 1 the name without case (`StrEqualCI`).
    fn passes(&self, owner: u32, name: &[u8]) -> bool {
        owner == self.owner && str_equal_ci(name, &self.name)
    }
}

/// The events' lists, in the order ShowOff creates them (the order [`update`] goes through
/// them).
#[derive(Default)]
pub struct Events {
    timers: [List<TimerFilter>; 3],
}

fn list(e: &mut Engine, event: TimerEvent) -> &mut List<TimerFilter> {
    &mut e.ext::<ShowOff>().events.timers[event as usize]
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/Events/JohnnyEventPredefinitions.h:
// EventInformation::RegisterEvent, EventInformation::RemoveEvent.
/// Registers `script` for `event` with the filter (`owner`, `name`), unless a callback or queued
/// one of it has that filter (`toggle`); else marks each callback of it with that filter.
pub fn set(e: &mut Engine, event: TimerEvent, script: u32, owner: u32, name: &[u8], toggle: bool) {
    let same = |f: &TimerFilter| f.passes(owner, name);
    if !toggle {
        list(e, event).remove(script, same);
        return;
    }
    if list(e, event).has(script, same) {
        return;
    }
    nvse::lambda::save_variables(e, script);
    let filter = TimerFilter {
        owner,
        name: name.to_vec(),
    };
    list(e, event).queue(Callback {
        script,
        user_flags: 0,
        deleted: false,
        filter: Some(Arc::new(filter)),
    });
}

/// Every event in its order.
const ALL: [TimerEvent; 3] = [TimerEvent::Start, TimerEvent::Stop, TimerEvent::Update];

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/ShowOffNVSE.cpp: MessageHandler
// (`kMessage_MainGameLoop`: `AddQueuedEvents`, `DeleteEvents` for each event).
/// At the main loop: each event's queue joins its callbacks, then its marked callbacks leave
/// (their scripts' lambda variables go).
pub fn update(e: &mut Engine) {
    for event in ALL {
        for script in list(e, event).update() {
            nvse::lambda::unsave_variables(e, script);
        }
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/Events/ShowOffEvents.h:
// FlushJGInterfaceEvents.
/// Before a load and at the main menu: the timer events' callbacks go (stop, start, update), their
/// scripts' lambda variables with them; the queues stay.
pub fn flush_timer_events(e: &mut Engine) {
    for event in [TimerEvent::Stop, TimerEvent::Start, TimerEvent::Update] {
        for script in list(e, event).flush() {
            nvse::lambda::unsave_variables(e, script);
        }
    }
}

/// A timer an event is sent for: its owner's id, its name (as the command was given it, or as
/// its map keeps it), its mod, whether it is shared, and its owner's form (0 for none).
pub struct Dispatch<'a> {
    pub owner: u32,
    pub name: &'a [u8],
    pub mod_index: u32,
    pub public: bool,
    pub form: u32,
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxTimer.h and
// SHOWOFF-NVSE/internal/AuxTimers.cpp: the loops over `OnAuxTimerStart`, `OnAuxTimerStop` and
// `OnAuxTimerUpdate`'s `EventCallbacks`.
/// Each callback of `event` as it is now (one marked for removal included, until the next
/// update) whose filter passes the timer, when the timer is shared or of the callback's script's
/// mod: called with the name and the owner's form, then `extra` (`OnTimerUpdate`'s time).
pub fn dispatch(e: &mut Engine, event: TimerEvent, d: &Dispatch, extra: Option<u32>) {
    for cb in list(e, event).callbacks() {
        let passes = cb
            .filter
            .as_ref()
            .is_some_and(|f| f.passes(d.owner, d.name));
        if passes && (d.public || overriding_mod(e, cb.script) == d.mod_index) {
            let mut args = vec![d.form];
            args.extend(extra);
            call(e, cb.script, d.name, args);
        }
    }
}

/// Calls `script` as a user function with no calling reference, `name` (a C string on the guest
/// stack while the call runs) and then `args` (xNVSE's `CallFunctionAlt`, an
/// `InternalFunctionCaller` with the arguments as raw words).
#[cfg(not(test))]
fn call(e: &mut Engine, script: u32, name: &[u8], args: Vec<u32>) {
    nvse::events::with_guest_text(e, name, |e, at| {
        let mut words = vec![at];
        words.extend(args);
        nvse::functions::call(e, nvse::functions::Caller::internal(script, 0, 0, words));
    });
}

#[cfg(test)]
pub use test_calls::{calls, on_call};

#[cfg(test)]
use test_calls::call;

/// The tests' stand-in for the call: recorded (the script, the name, the other words), and a
/// test's handler run as the script's body would run.
#[cfg(test)]
mod test_calls {
    use super::*;
    use std::cell::RefCell;

    /// A call: the script, the name, the other words.
    pub type Call = (u32, Vec<u8>, Vec<u32>);

    /// A test's script body: the engine, the script, the name, the other words.
    pub type Handler = Box<dyn FnMut(&mut Engine, u32, &[u8], &[u32])>;

    thread_local! {
        static CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
        static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    }

    pub(super) fn call(e: &mut Engine, script: u32, name: &[u8], args: Vec<u32>) {
        CALLS.with(|c| c.borrow_mut().push((script, name.to_vec(), args.clone())));
        let handler = HANDLER.with(|h| h.borrow_mut().take());
        if let Some(mut handler) = handler {
            handler(e, script, name, &args);
            HANDLER.with(|h| {
                let mut h = h.borrow_mut();
                if h.is_none() {
                    *h = Some(handler);
                }
            });
        }
    }

    /// The calls recorded since the last look (script, name, the other words).
    pub fn calls() -> Vec<Call> {
        CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    /// What each call runs from now on (the script's body), in place of the last one; `None`
    /// runs nothing.
    pub fn on_call(handler: Option<Handler>) {
        HANDLER.with(|h| *h.borrow_mut() = handler);
    }
}
