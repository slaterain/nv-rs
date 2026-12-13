//! Tests of the timers' frame in the world of [`crate::test_support::world`] (a frame's seconds
//! 0.5, the time multipliers 1): what a frame takes off in seconds or frames, by the multipliers
//! and the player's turbo, in each mode and pause; the events at the update and the end; a
//! restart or the erase; handlers that start and stop timers while the timers count down; the
//! co-save's changed flag; and the temporary timers that go before a load and at the main menu.

use super::*;
use crate::commands::fn_auxtimer::{AUX_TIMER_START, AUX_TIMER_STOP, AUX_TIMER_TIME_LEFT};
use crate::events::{calls, on_call, set};
use crate::test_support::world::{self, frame, GAME, MOD, PLAYER_ID, PLAYER_REF, START_MENU};
use crate::test_support::{call, call_on, int, num, s, SCRIPT};
use nvse::plugins::msg;

fn start(e: &mut Engine, name: &[u8], time: f64, flags: u32) {
    let made = call(e, AUX_TIMER_START, &[s(name), num(time), int(flags as i32)]).1;
    assert_eq!(made, 1.0);
}

fn left(e: &mut Engine, name: &[u8]) -> Option<f64> {
    let temp = name.first() == Some(&b'*');
    timers(e)
        .entry(temp, MOD, PLAYER_ID, name)
        .map(|t| t.remaining)
}

const SECONDS: u32 = flag::DEFAULTS;
const FRAMES: u32 = flag::RUN_IN_MENU_MODE | flag::RUN_IN_GAME_MODE;

/// In seconds a frame takes off its seconds by V.A.T.S.'s multiplier; a timer not affected by
/// the time multiplier in this mode takes them off divided by the global one instead.
#[test]
fn seconds_follow_the_time_multipliers() {
    let mut e = world::engine();
    start(&mut e, b"t", 10.0, SECONDS);
    start(
        &mut e,
        b"g",
        10.0,
        SECONDS | flag::NOT_AFFECTED_BY_TIME_MULT_IN_GAME_MODE,
    );
    start(
        &mut e,
        b"m",
        10.0,
        SECONDS | flag::NOT_AFFECTED_BY_TIME_MULT_IN_MENU_MODE,
    );
    frame(&mut e);
    assert_eq!(
        [left(&mut e, b"t"), left(&mut e, b"g"), left(&mut e, b"m")],
        [Some(9.5); 3]
    );
    e.mem.set_f64(GAME, 2.0);
    e.mem.set_f64(GAME + 8, 0.25);
    frame(&mut e);
    assert_eq!(left(&mut e, b"t"), Some(9.375), "V.A.T.S.'s");
    assert_eq!(
        left(&mut e, b"g"),
        Some(9.25),
        "in game mode: the global one"
    );
    assert_eq!(
        left(&mut e, b"m"),
        Some(9.375),
        "the menu flag is not for game mode"
    );
    e.mem.set_u8(GAME + 0x10, 1);
    frame(&mut e);
    assert_eq!(left(&mut e, b"t"), Some(9.25));
    assert_eq!(
        left(&mut e, b"g"),
        Some(9.125),
        "the game flag is not for menu mode"
    );
    assert_eq!(
        left(&mut e, b"m"),
        Some(9.125),
        "in menu mode: the global one"
    );
}

/// The player's turbo divides the time of a timer that ignores it.
#[test]
fn a_timer_can_ignore_the_turbo() {
    let mut e = world::engine();
    start(&mut e, b"t", 10.0, SECONDS);
    start(&mut e, b"i", 10.0, SECONDS | flag::IGNORE_TURBO);
    e.mem.set_u8(PLAYER_REF + 0xe21, 1);
    frame(&mut e);
    assert_eq!(
        (left(&mut e, b"t"), left(&mut e, b"i")),
        (Some(9.5), Some(9.875))
    );
    e.mem.set_u8(PLAYER_REF + 0xe21, 0);
    frame(&mut e);
    assert_eq!(left(&mut e, b"i"), Some(9.375));
}

/// The frame's time is a `float`: what a frame takes off is the `double` rounded to it.
#[test]
fn a_frames_seconds_are_a_float() {
    let mut e = world::engine();
    start(&mut e, b"t", 10.0, SECONDS);
    e.mem.set_f64(GAME + 8, 0.1);
    frame(&mut e);
    assert_eq!(
        left(&mut e, b"t"),
        Some(10.0 - f64::from((0.5f64 * 0.1) as f32))
    );
}

/// Without seconds a frame takes off 1; a timer runs only in its modes, not paused, and not
/// while the game is paused (the start menu or the console) when it asks so.
#[test]
fn modes_and_pauses() {
    let mut e = world::engine();
    start(&mut e, b"f", 10.0, FRAMES);
    start(&mut e, b"menu", 10.0, flag::RUN_IN_MENU_MODE);
    start(&mut e, b"game", 10.0, flag::RUN_IN_GAME_MODE);
    start(&mut e, b"p", 10.0, FRAMES | flag::IS_PAUSED);
    start(
        &mut e,
        b"gp",
        10.0,
        FRAMES | flag::DONT_RUN_WHEN_GAME_PAUSED,
    );
    frame(&mut e);
    let names: [&[u8]; 5] = [b"f", b"menu", b"game", b"p", b"gp"];
    let now = |e: &mut Engine| names.map(|n| left(e, n).unwrap());
    assert_eq!(now(&mut e), [9.0, 10.0, 9.0, 10.0, 9.0]);
    e.mem.set_u8(GAME + 0x10, 1);
    frame(&mut e);
    assert_eq!(now(&mut e), [8.0, 9.0, 9.0, 10.0, 8.0]);
    e.mem.set_u8(GAME + 0x14, 1);
    frame(&mut e);
    assert_eq!(now(&mut e), [7.0, 8.0, 9.0, 10.0, 8.0], "the console open");
    e.mem.set_u8(GAME + 0x14, 0);
    e.mem.set_u32(START_MENU, 0x0300_9800);
    frame(&mut e);
    assert_eq!(
        now(&mut e),
        [6.0, 7.0, 9.0, 10.0, 8.0],
        "the start menu open"
    );
    e.mem.set_u32(START_MENU, 0);
    frame(&mut e);
    assert_eq!(now(&mut e), [5.0, 6.0, 9.0, 10.0, 7.0]);
}

/// `OnTimerUpdate` each frame when asked (with the frame's time as a `float`); at 0 or below
/// `OnTimerStop`, then a timer that restarts is set back to its time and sends `OnTimerStart`,
/// any other is erased (its owner and mod with it).
#[test]
fn the_end_stops_then_restarts_or_erases() {
    let mut e = world::engine();
    for event in [TimerEvent::Start, TimerEvent::Stop, TimerEvent::Update] {
        set(&mut e, event, SCRIPT, PLAYER_ID, b"t", true);
        set(&mut e, event, SCRIPT, PLAYER_ID, b"e", true);
    }
    frame(&mut e);
    let updates = flag::RUN_ON_TIMER_UPDATE_EVENT;
    start(&mut e, b"t", 1.0, SECONDS | updates | flag::AUTO_RESTARTS);
    let half = 0.5f32.to_bits();
    let ev = |name: &[u8], extra: Option<u32>| {
        let mut args = vec![PLAYER_REF];
        args.extend(extra);
        (SCRIPT, name.to_vec(), args)
    };
    assert_eq!(calls(), [ev(b"t", None)]);
    frame(&mut e);
    assert_eq!(calls(), [ev(b"t", Some(half))]);
    assert_eq!(left(&mut e, b"t"), Some(0.5));
    frame(&mut e);
    assert_eq!(
        calls(),
        [ev(b"t", Some(half)), ev(b"t", None), ev(b"t", None)]
    );
    assert_eq!(left(&mut e, b"t"), Some(1.0));
    start(&mut e, b"e", 0.5, SECONDS);
    calls();
    frame(&mut e);
    let mut got = calls();
    got.sort();
    assert_eq!(got, [ev(b"e", None), ev(b"t", Some(half))]);
    assert_eq!(left(&mut e, b"e"), None);
    call(&mut e, AUX_TIMER_STOP, &[s(b"t")]);
    frame(&mut e);
    assert!(timers(&mut e).saved.is_empty());
}

/// A timer whose owner is gone is erased, with no event.
#[test]
fn a_timer_whose_owner_is_gone_is_erased() {
    let mut e = world::engine();
    set(
        &mut e,
        TimerEvent::Stop,
        SCRIPT,
        world::GONE_ID,
        b"*t",
        true,
    );
    frame(&mut e);
    let made = call_on(&mut e, AUX_TIMER_START, world::GONE, &[s(b"*t"), num(0.25)]).1;
    assert_eq!(made, 1.0);
    frame(&mut e);
    assert!(timers(&mut e).temp.is_empty());
    assert!(calls().is_empty());
}

/// Handlers that start and stop timers while the timers count down (1.84 queues the insertion,
/// IntoTheRough's fix, not ported): a timer started is in the maps at once and its `OnTimerStart`
/// sent, but not counted down until the next frame; a timer stopped is passed over and goes at
/// the end of the frame; a timer started again in its own `OnTimerStop` is neither restarted nor
/// erased.
#[test]
fn handlers_start_and_stop_timers_during_the_countdown() {
    let mut e = world::engine();
    set(&mut e, TimerEvent::Stop, SCRIPT, PLAYER_ID, b"a", true);
    set(&mut e, TimerEvent::Start, SCRIPT, PLAYER_ID, b"b", true);
    frame(&mut e);
    for name in [&b"a"[..], &b"c"[..], &b"d"[..]] {
        start(&mut e, name, if name == b"a" { 0.5 } else { 5.0 }, SECONDS);
    }
    on_call(Some(Box::new(
        |e: &mut Engine, _: u32, name: &[u8], _: &[u32]| {
            if name == b"a" {
                call(e, AUX_TIMER_START, &[s(b"b"), num(1.0)]);
                call(e, AUX_TIMER_STOP, &[s(b"c")]);
                call(e, AUX_TIMER_START, &[s(b"a"), num(3.0)]);
            }
        },
    )));
    calls();
    frame(&mut e);
    on_call(None);
    let names: Vec<Vec<u8>> = calls().into_iter().map(|c| c.1).collect();
    assert_eq!(
        names,
        [b"a".to_vec(), b"b".to_vec()],
        "a's stop, then b's start"
    );
    assert_eq!(
        left(&mut e, b"a"),
        Some(3.0),
        "started again: kept as it was set"
    );
    assert_eq!(
        left(&mut e, b"b"),
        Some(1.0),
        "not counted in the frame it was made in"
    );
    assert_eq!(
        left(&mut e, b"c"),
        None,
        "stopped: gone at the end of the frame"
    );
    assert_eq!(left(&mut e, b"d"), Some(4.5));
    frame(&mut e);
    assert_eq!(
        (left(&mut e, b"a"), left(&mut e, b"b")),
        (Some(2.5), Some(0.5))
    );
}

/// A temporary timer's `OnTimerStop` that starts a saved timer (in frames, in game mode): the
/// saved map was empty when the frame began, so the new timer is not counted down (nor ended) in
/// the saved map's walk of the same frame; it counts from the next frame.
#[test]
fn a_timer_started_from_the_temporary_walk_waits_for_the_next_frame() {
    let mut e = world::engine();
    set(&mut e, TimerEvent::Stop, SCRIPT, PLAYER_ID, b"*a", true);
    frame(&mut e);
    start(&mut e, b"*a", 0.5, SECONDS);
    on_call(Some(Box::new(
        |e: &mut Engine, _: u32, name: &[u8], _: &[u32]| {
            if name == b"*a" {
                call(e, AUX_TIMER_START, &[s(b"next"), num(1.0), int(2)]);
            }
        },
    )));
    frame(&mut e);
    on_call(None);
    assert_eq!(left(&mut e, b"*a"), None);
    assert_eq!(
        left(&mut e, b"next"),
        Some(1.0),
        "not counted in its own frame"
    );
    frame(&mut e);
    assert_eq!(left(&mut e, b"next"), None, "one frame later: ended");
}

/// A temporary timer's `OnTimerStop` that stops a saved timer the frame began with and starts a
/// new one under its name (one frame, game mode): the saved walk passes over the new one, which
/// still has its frame left after the frame, and ends at the next.
#[test]
fn a_timer_replaced_from_an_event_waits_for_the_next_frame() {
    let mut e = world::engine();
    set(&mut e, TimerEvent::Stop, SCRIPT, PLAYER_ID, b"*a", true);
    frame(&mut e);
    start(&mut e, b"*a", 0.5, SECONDS);
    start(&mut e, b"B", 5.0, SECONDS);
    on_call(Some(Box::new(
        |e: &mut Engine, _: u32, name: &[u8], _: &[u32]| {
            if name == b"*a" {
                call(e, AUX_TIMER_STOP, &[s(b"B")]);
                call(e, AUX_TIMER_START, &[s(b"B"), num(1.0), int(2)]);
            }
        },
    )));
    frame(&mut e);
    on_call(None);
    assert_eq!(call(&mut e, AUX_TIMER_TIME_LEFT, &[s(b"B")]).1, 1.0);
    frame(&mut e);
    assert_eq!(
        call(&mut e, AUX_TIMER_TIME_LEFT, &[s(b"B")]).1,
        -1.0,
        "ended"
    );
}

/// Every frame with a saved timer marks the timers changed for the co-save; temporary ones do
/// not.
#[test]
fn a_frame_with_saved_timers_marks_them_changed() {
    let mut e = world::engine();
    start(&mut e, b"*t", 5.0, SECONDS);
    e.ext::<crate::ShowOff>().saved.changed = 0;
    frame(&mut e);
    assert_eq!(e.ext::<crate::ShowOff>().saved.changed, 0);
    start(&mut e, b"t", 5.0, SECONDS | flag::IS_PAUSED);
    e.ext::<crate::ShowOff>().saved.changed = 0;
    frame(&mut e);
    assert_eq!(
        e.ext::<crate::ShowOff>().saved.changed,
        crate::cosave::changed::TIMERS
    );
}

/// Before a load and at the main menu the temporary timers flagged for it go (with no event),
/// the others stay; a stopped timer goes; the timer handlers go.
#[test]
fn temporary_timers_flagged_go_before_a_load_and_at_the_main_menu() {
    let mut e = world::engine();
    let goes = flag::AUTO_REMOVE_ON_LOAD_AND_MAIN_MENU;
    set(&mut e, TimerEvent::Stop, SCRIPT, PLAYER_ID, b"*x", true);
    frame(&mut e);
    start(&mut e, b"*x", 5.0, SECONDS | goes);
    start(&mut e, b"*y", 5.0, SECONDS);
    start(&mut e, b"*z", 5.0, SECONDS);
    call(&mut e, AUX_TIMER_STOP, &[s(b"*z")]);
    nvse::plugins::dispatch_text(&mut e, msg::PRE_LOAD_GAME, b"Save 1");
    assert_eq!(
        (left(&mut e, b"*x"), left(&mut e, b"*y")),
        (None, Some(5.0))
    );
    assert_eq!(left(&mut e, b"*z"), None);
    assert!(calls().is_empty());
    start(&mut e, b"*x", 5.0, SECONDS | goes);
    call(&mut e, AUX_TIMER_STOP, &[s(b"*x"), int(1)]);
    assert!(calls().is_empty(), "the handlers went");
    start(&mut e, b"*x", 5.0, SECONDS | goes);
    start(&mut e, b"saved", 5.0, SECONDS | goes);
    nvse::plugins::dispatch(&mut e, msg::EXIT_TO_MAIN_MENU, 0, 0);
    assert_eq!(
        (left(&mut e, b"*x"), left(&mut e, b"*y")),
        (None, Some(5.0))
    );
    assert!(
        timers(&mut e).saved.is_empty(),
        "the saved timers are cleared at the menu"
    );
}
