//! Tests of `fn_event::quests`' commands and the quest events' seams (with `fn_event`'s test
//! helpers).

use super::*;
use quests::{SET_ON_FAIL_QUEST, SET_ON_START_QUEST, SET_ON_STOP_QUEST};

/// A quest (`TESQuest`, type 0x47).
fn quest(e: &mut Engine, id: u32) -> u32 {
    form(e, 0x47, id)
}

/// The three commands are the slots of their names.
#[test]
fn the_quest_opcodes_are_their_handlers() {
    for (opcode, name) in [
        (SET_ON_START_QUEST, "SetJohnnyOnStartQuestEventHandler"),
        (SET_ON_STOP_QUEST, "SetJohnnyOnStopQuestEventHandler"),
        (SET_ON_FAIL_QUEST, "SetJohnnyOnFailQuestEventHandler"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Without the row the commands have no record and the seams no handler.
#[test]
fn the_quest_events_need_the_row() {
    let mut e = game(false);
    let q = quest(&mut e, 0x0001_0001);
    assert_eq!(nvse::table::record_of(&e, SET_ON_START_QUEST), 0);
    assert_eq!(e.site(0x0060_ca24, &[q, 1]), None);
    assert_eq!(e.site(0x0060_cb5a, &[q]), None);
    assert!(calls().is_empty());
}

/// SetJohnnyOnStartQuestEventHandler and SetJohnnyOnStopQuestEventHandler: the seam at the end of
/// `0060c9c0` calls OnStartQuest's callbacks for a set enable byte, OnStopQuest's for a cleared one
/// (the byte alone), each whose filter has the quest (none: every quest), with the quest. A
/// registration waits for the frame; a removal takes the callback out at the next one.
#[test]
fn start_and_stop_follow_the_enable_byte() {
    let mut e = game(true);
    let started = script(&mut e, 0x0100_0801);
    let stopped = script(&mut e, 0x0100_0802);
    let other = script(&mut e, 0x0100_0803);
    let q = quest(&mut e, 0x0001_0001);
    let r = quest(&mut e, 0x0001_0002);
    let add = [int(1), form_arg(1), int(0), form_arg(2)];
    command(&mut e, SET_ON_START_QUEST, &[started, q], &add);
    command(
        &mut e,
        SET_ON_STOP_QUEST,
        &[stopped],
        &[int(1), form_arg(1)],
    );
    command(&mut e, SET_ON_START_QUEST, &[other, r], &add);
    e.site(0x0060_ca24, &[q, 1]);
    assert!(calls().is_empty(), "queued until the frame");
    frame(&mut e);
    assert_eq!(e.site(0x0060_ca24, &[q, 1]), None);
    assert_eq!(calls(), [(started, vec![q])]);
    e.site(0x0060_ca24, &[r, 1]);
    assert_eq!(calls(), [(other, vec![r])]);
    e.site(0x0060_ca24, &[q, 0x100]);
    e.site(0x0060_ca24, &[r, 0]);
    assert_eq!(calls(), [(stopped, vec![q]), (stopped, vec![r])]);

    command(
        &mut e,
        SET_ON_START_QUEST,
        &[started, q],
        &[int(0), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);
    e.site(0x0060_ca24, &[q, 1]);
    assert!(calls().is_empty());
}

/// SetJohnnyOnFailQuestEventHandler: before `TESQuest::SetFailed` shows the quest's name, the
/// callbacks whose filter has the quest, with the quest; the seam answers nothing.
#[test]
fn fail_fires_for_the_quest() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let every = script(&mut e, 0x0100_0802);
    let q = quest(&mut e, 0x0001_0001);
    let r = quest(&mut e, 0x0001_0002);
    command(
        &mut e,
        SET_ON_FAIL_QUEST,
        &[s, q],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    command(&mut e, SET_ON_FAIL_QUEST, &[every], &[int(1), form_arg(1)]);
    frame(&mut e);
    assert_eq!(e.site(0x0060_cb5a, &[q]), None);
    assert_eq!(calls(), [(s, vec![q]), (every, vec![q])]);
    e.site(0x0060_cb5a, &[r]);
    assert_eq!(calls(), [(every, vec![r])]);
    e.site(0x0060_ca24, &[q, 1]);
    assert!(calls().is_empty(), "not a start");
}
