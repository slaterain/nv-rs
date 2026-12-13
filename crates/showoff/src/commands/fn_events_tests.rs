//! Tests of the timer event handler commands, called through their records in the world of
//! [`crate::test_support::world`]: the filter's owner (the form argument, the calling reference,
//! the player) and name, a registration at the next frame, a duplicate, a removal, the handler's
//! mod, and the handlers going before a load.

use super::*;
use crate::commands::fn_auxtimer::{AUX_TIMER_START, AUX_TIMER_STOP};
use crate::events::calls;
use crate::test_support::world::{self, frame, BASE, OTHER_SCRIPT, PLAYER_REF, REF};
use crate::test_support::{call, call_on, form_arg, int, num, s, script_ref, SCRIPT};
use nvse::plugins::msg;

/// `Set...Handler toggle script name [form]` on `this` (the script and the form as script
/// references).
fn handler(e: &mut Engine, opcode: u32, this: u32, toggle: i32, script: u16, name: &[u8], form: Option<u16>) {
    let mut args = vec![int(toggle), form_arg(script), s(name)];
    args.extend(form.map(form_arg));
    call_on(e, opcode, this, &args);
}

/// A world with the calling script as reference 1, the other mod's script as 2, `REF` as 3 and
/// `BASE` as 4.
fn engine() -> Engine {
    let mut e = world::engine();
    script_ref(&mut e, 1, SCRIPT);
    script_ref(&mut e, 2, OTHER_SCRIPT);
    script_ref(&mut e, 3, REF);
    script_ref(&mut e, 4, BASE);
    e
}

fn start_on(e: &mut Engine, this: u32, args: &[Vec<u8>]) {
    assert_eq!(call_on(e, AUX_TIMER_START, this, args).1, 1.0);
}

#[test]
fn opcodes_are_their_slots() {
    for (opcode, name) in [
        (SET_ON_AUX_TIMER_START, "SetOnAuxTimerStartHandler"),
        (SET_ON_AUX_TIMER_STOP, "SetOnAuxTimerStopHandler"),
        (SET_ON_AUX_TIMER_UPDATE, "SetOnAuxTimerUpdateHandler"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// A handler is called from the next frame on, once however often it was registered, for its
/// owner (the player with no form and no calling reference) and its name without case.
#[test]
fn a_handler_is_registered_at_the_next_frame() {
    let mut e = engine();
    handler(&mut e, SET_ON_AUX_TIMER_START, 0, 1, 1, b"Timer", None);
    handler(&mut e, SET_ON_AUX_TIMER_START, 0, 1, 1, b"tIMER", None);
    start_on(&mut e, 0, &[s(b"timer"), num(5.0)]);
    assert!(calls().is_empty());
    frame(&mut e);
    start_on(&mut e, 0, &[s(b"timer"), num(5.0)]);
    assert_eq!(calls(), [(SCRIPT, b"timer".to_vec(), vec![PLAYER_REF])]);
    start_on(&mut e, 0, &[s(b"timer2"), num(5.0)]);
    assert!(calls().is_empty());
}

/// The filter's owner: the form argument itself (a reference, not its base form), else the
/// calling reference. A timer started on a reference with no form is the reference's; one given
/// the reference as its form is its base form's.
#[test]
fn the_filters_owner() {
    let mut e = engine();
    handler(&mut e, SET_ON_AUX_TIMER_START, 0, 1, 1, b"*t", Some(3));
    handler(&mut e, SET_ON_AUX_TIMER_START, REF, 1, 1, b"*u", None);
    handler(&mut e, SET_ON_AUX_TIMER_START, 0, 1, 1, b"*v", Some(4));
    frame(&mut e);
    start_on(&mut e, REF, &[s(b"*t"), num(5.0)]);
    start_on(&mut e, REF, &[s(b"*u"), num(5.0)]);
    assert_eq!(
        calls(),
        [
            (SCRIPT, b"*t".to_vec(), vec![REF]),
            (SCRIPT, b"*u".to_vec(), vec![REF])
        ]
    );
    start_on(&mut e, 0, &[s(b"*t"), num(5.0), int(7), form_arg(3)]);
    assert!(calls().is_empty(), "the base form's timer");
    start_on(&mut e, 0, &[s(b"*v"), num(5.0), int(7), form_arg(3)]);
    assert_eq!(calls(), [(SCRIPT, b"*v".to_vec(), vec![BASE])]);
}

/// A removal (toggle 0) takes the script's handler with that filter from the next frame on.
#[test]
fn a_handler_is_removed_at_the_next_frame() {
    let mut e = engine();
    handler(&mut e, SET_ON_AUX_TIMER_STOP, 0, 1, 1, b"t", None);
    handler(&mut e, SET_ON_AUX_TIMER_STOP, 0, 1, 1, b"other", None);
    frame(&mut e);
    start_on(&mut e, 0, &[s(b"t"), num(5.0)]);
    call(&mut e, AUX_TIMER_STOP, &[s(b"t"), int(1)]);
    assert_eq!(calls().len(), 1);
    handler(&mut e, SET_ON_AUX_TIMER_STOP, 0, 0, 1, b"T", None);
    start_on(&mut e, 0, &[s(b"t"), num(5.0)]);
    call(&mut e, AUX_TIMER_STOP, &[s(b"t"), int(1)]);
    assert_eq!(calls().len(), 1, "until the next frame");
    frame(&mut e);
    start_on(&mut e, 0, &[s(b"t"), num(5.0)]);
    call(&mut e, AUX_TIMER_STOP, &[s(b"t"), int(1)]);
    assert!(calls().is_empty());
    start_on(&mut e, 0, &[s(b"other"), num(5.0)]);
    call(&mut e, AUX_TIMER_STOP, &[s(b"other"), int(1)]);
    assert_eq!(calls().len(), 1, "the other filter stays");
}

/// A handler of another mod gets only shared timers; `OnTimerUpdate` gets the frame's time.
#[test]
fn another_mods_handler_gets_shared_timers() {
    let mut e = engine();
    handler(&mut e, SET_ON_AUX_TIMER_UPDATE, 0, 1, 2, b"t", None);
    handler(&mut e, SET_ON_AUX_TIMER_UPDATE, 0, 1, 2, b"_t", None);
    frame(&mut e);
    let updates = (crate::aux_timers::flag::DEFAULTS | crate::aux_timers::flag::RUN_ON_TIMER_UPDATE_EVENT) as i32;
    start_on(&mut e, 0, &[s(b"*t"), num(5.0), int(updates)]);
    start_on(&mut e, 0, &[s(b"t"), num(5.0), int(updates)]);
    start_on(&mut e, 0, &[s(b"_t"), num(5.0), int(updates)]);
    frame(&mut e);
    assert_eq!(
        calls(),
        [(OTHER_SCRIPT, b"_t".to_vec(), vec![PLAYER_REF, 0.5f32.to_bits()])]
    );
}

/// Before a load the timer handlers go.
#[test]
fn the_handlers_go_before_a_load() {
    let mut e = engine();
    handler(&mut e, SET_ON_AUX_TIMER_START, 0, 1, 1, b"*t", None);
    frame(&mut e);
    nvse::plugins::dispatch_text(&mut e, msg::PRE_LOAD_GAME, b"Save 1");
    start_on(&mut e, 0, &[s(b"*t"), num(5.0)]);
    assert!(calls().is_empty());
}
