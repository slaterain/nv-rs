//! Tests of `AuxTimerStart` and `AuxTimerStop`, called through their records in the world of
//! [`crate::test_support::world`]: the timer a call names (owner, mod, saved or temporary), its
//! time and flags, the events it sends, its removal at the end of the frame, and the co-save's
//! changed flag and `MarkAsModified` for a saved timer.

use super::*;
use crate::aux_timers::Timer;
use crate::events::{calls, set};
use crate::test_support::world::{self, frame, marks, BASE_ID, MOD, PLAYER_ID, PLAYER_REF, REF};
use crate::test_support::{call, call_on, form_arg, int, num, s, script_ref, SCRIPT};
use crate::ShowOff;

fn timer(e: &mut Engine, temp: bool, m: u32, owner: u32, name: &[u8]) -> Option<Timer> {
    timers(e).entry(temp, m, owner, name).copied()
}

fn changed(e: &mut Engine) -> u8 {
    std::mem::take(&mut e.ext::<ShowOff>().saved.changed)
}

fn start(e: &mut Engine, args: &[Vec<u8>]) -> f64 {
    call(e, AUX_TIMER_START, args).1
}

fn stop(e: &mut Engine, args: &[Vec<u8>]) -> f64 {
    call(e, AUX_TIMER_STOP, args).1
}

#[test]
fn opcodes_are_their_slots() {
    for (opcode, name) in [
        (AUX_TIMER_START, "AuxTimerStart"),
        (AUX_TIMER_STOP, "AuxTimerStop"),
        (AUX_TIMER_TIME_ELAPSED, "AuxTimerTimeElapsed"),
        (AUX_TIMER_TIME_LEFT, "AuxTimerTimeLeft"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// The owner is the form argument (a reference's base form), else the calling reference, else
/// the player; a saved timer marks the timers changed and the calling reference (the player for
/// none) modified, a temporary one neither; `_` shares it.
#[test]
fn a_timer_starts_on_its_owner() {
    let mut e = world::engine();
    assert_eq!(start(&mut e, &[s(b"T"), num(2.0)]), 1.0);
    let made = timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap();
    assert_eq!(
        (made.countdown, made.remaining, made.flags),
        (2.0, 2.0, flag::DEFAULTS)
    );
    assert_eq!(changed(&mut e), cosave::changed::TIMERS);
    assert_eq!(marks(), [PLAYER_REF]);
    assert_eq!(call_on(&mut e, AUX_TIMER_START, REF, &[s(b"*t"), num(1.0)]).1, 1.0);
    assert!(timer(&mut e, true, MOD, world::REF_ID, b"*t").is_some());
    assert_eq!((changed(&mut e), marks()), (0, vec![]));
    script_ref(&mut e, 1, REF);
    call_on(&mut e, AUX_TIMER_START, REF, &[s(b"_t"), num(1.0), int(3), form_arg(1)]);
    let shared = timer(&mut e, false, 0xff, BASE_ID, b"_t").expect("on the base form");
    assert_eq!(shared.flags, 3);
    assert_eq!(marks(), [REF], "the calling reference, not the form");
    assert_eq!(start(&mut e, &[s(b""), num(1.0)]), 0.0, "no name");
}

/// Without a time (-1) a timer that is there starts again from its time, unpaused, its flags
/// replaced only when given and not the defaults; one that is not there is not made.
#[test]
fn no_time_restarts_a_timer_that_is_there() {
    let mut e = world::engine();
    assert_eq!(start(&mut e, &[s(b"t")]), 0.0);
    assert_eq!(start(&mut e, &[s(b"t"), num(-1.0), int(0x13)]), 0.0);
    assert!(timers(&mut e).saved.is_empty());
    start(&mut e, &[s(b"t"), num(3.0), int(0x13)]);
    let t = timers(&mut e).entry(false, MOD, PLAYER_ID, b"t").unwrap();
    t.remaining = 1.0;
    t.flags |= flag::IS_PAUSED;
    assert_eq!(start(&mut e, &[s(b"t")]), 1.0);
    let t = timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap();
    assert_eq!((t.remaining, t.flags), (3.0, 0x13));
    start(&mut e, &[s(b"t"), num(-1.0), int(flag::DEFAULTS as i32)]);
    assert_eq!(timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap().flags, 0x13);
    start(&mut e, &[s(b"t"), num(-1.0), int(0x17)]);
    assert_eq!(timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap().flags, 0x17);
    start(&mut e, &[s(b"t"), num(5.0)]);
    let t = timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap();
    assert_eq!((t.countdown, t.flags), (5.0, flag::DEFAULTS), "a time sets the flags");
}

/// `OnTimerStart` goes to each handler whose owner and name (without case) pass, when the timer
/// is shared or of the handler's script's mod: the name as given and the owner's form.
#[test]
fn a_start_sends_on_timer_start() {
    let mut e = world::engine();
    let other = world::OTHER_SCRIPT;
    set(&mut e, TimerEvent::Start, SCRIPT, PLAYER_ID, b"T", true);
    set(&mut e, TimerEvent::Start, other, PLAYER_ID, b"t", true);
    set(&mut e, TimerEvent::Start, other, PLAYER_ID, b"_t", true);
    start(&mut e, &[s(b"t"), num(1.0)]);
    assert!(calls().is_empty(), "registered at the next frame");
    frame(&mut e);
    start(&mut e, &[s(b"t"), num(1.0)]);
    assert_eq!(calls(), [(SCRIPT, b"t".to_vec(), vec![PLAYER_REF])]);
    start(&mut e, &[s(b"_T"), num(1.0)]);
    assert_eq!(calls(), [(other, b"_T".to_vec(), vec![PLAYER_REF])]);
    call_on(&mut e, AUX_TIMER_START, REF, &[s(b"t"), num(1.0)]);
    assert!(calls().is_empty(), "another owner");
}

/// A stop marks the timer to go at the end of the frame: no command finds it from then on (a
/// second stop, a restart without a time); `OnTimerStop` is sent first when asked.
#[test]
fn a_stop_marks_the_timer_to_go() {
    let mut e = world::engine();
    set(&mut e, TimerEvent::Stop, SCRIPT, PLAYER_ID, b"t", true);
    frame(&mut e);
    start(&mut e, &[s(b"t"), num(5.0)]);
    marks();
    changed(&mut e);
    assert_eq!(stop(&mut e, &[s(b"t")]), 1.0);
    assert!(calls().is_empty());
    assert_eq!((changed(&mut e), marks()), (cosave::changed::TIMERS, vec![PLAYER_REF]));
    assert!(timer(&mut e, false, MOD, PLAYER_ID, b"t").unwrap().pending_removal());
    assert_eq!(stop(&mut e, &[s(b"t")]), 0.0);
    assert_eq!(start(&mut e, &[s(b"t")]), 0.0);
    frame(&mut e);
    assert!(timers(&mut e).saved.is_empty(), "the timer, its owner and mod gone");
    assert!(calls().is_empty(), "a stop sends no OnTimerStop of its own");
    start(&mut e, &[s(b"t"), num(5.0)]);
    assert_eq!(stop(&mut e, &[s(b"T"), int(1)]), 1.0);
    assert_eq!(calls(), [(SCRIPT, b"T".to_vec(), vec![PLAYER_REF])]);
    assert_eq!(stop(&mut e, &[s(b"none"), int(1)]), 0.0);
    assert!(calls().is_empty());
}

/// A timer stopped and started again in the same frame is kept by the removal, and counts.
#[test]
fn a_timer_started_again_after_a_stop_stays() {
    let mut e = world::engine();
    start(&mut e, &[s(b"*t"), num(5.0)]);
    stop(&mut e, &[s(b"*t")]);
    assert_eq!(start(&mut e, &[s(b"*t"), num(4.0)]), 1.0);
    assert!(!timer(&mut e, true, MOD, PLAYER_ID, b"*t").unwrap().pending_removal());
    frame(&mut e);
    assert_eq!(timer(&mut e, true, MOD, PLAYER_ID, b"*t").unwrap().remaining, 3.5);
}

/// The time left and the time elapsed (its time less the time left) of the timer the name and the
/// form (or the calling reference, or the player) name; -1 for no timer, one waiting to go, no
/// name, or a timer of another owner or of the other map.
#[test]
fn time_left_and_elapsed() {
    let mut e = world::engine();
    let left = |e: &mut Engine, this: u32, args: &[Vec<u8>]| call_on(e, AUX_TIMER_TIME_LEFT, this, args).1;
    let elapsed = |e: &mut Engine, this: u32, args: &[Vec<u8>]| {
        call_on(e, AUX_TIMER_TIME_ELAPSED, this, args).1
    };
    assert_eq!(left(&mut e, 0, &[s(b"t")]), -1.0);
    assert_eq!(elapsed(&mut e, 0, &[s(b"t")]), -1.0);
    start(&mut e, &[s(b"t"), num(5.0)]);
    frame(&mut e);
    assert_eq!(left(&mut e, 0, &[s(b"T")]), 4.5);
    assert_eq!(elapsed(&mut e, 0, &[s(b"T"), int(3)]), 0.5);
    assert_eq!(left(&mut e, 0, &[s(b"*t")]), -1.0, "the temporary map");
    assert_eq!(left(&mut e, REF, &[s(b"t")]), -1.0, "another owner");
    assert_eq!(left(&mut e, 0, &[s(b"")]), -1.0, "no name");
    script_ref(&mut e, 1, REF);
    call_on(&mut e, AUX_TIMER_START, REF, &[s(b"*_r"), num(2.0), int(flag::DEFAULTS as i32), form_arg(1)]);
    assert_eq!(left(&mut e, 0, &[s(b"*_r"), form_arg(1)]), 2.0, "the base form's timer");
    assert_eq!(elapsed(&mut e, 0, &[s(b"*_r"), int(0), form_arg(1)]), 0.0);
    assert_eq!(left(&mut e, REF, &[s(b"*_r")]), -1.0, "the reference's own: none");
    stop(&mut e, &[s(b"t")]);
    assert_eq!(left(&mut e, 0, &[s(b"t")]), -1.0, "waiting to go");
    assert_eq!(elapsed(&mut e, 0, &[s(b"t")]), -1.0);
}
