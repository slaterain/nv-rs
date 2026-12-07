//! Tests of `fn_event::world`'s commands and the seen data and radio seams (with `fn_event`'s test
//! helpers).

use super::*;
use world::{SET_ON_RADIO_POST_SOUND_ATTACH, SET_ON_SEEN_DATA};

/// The two commands are the slots of their names.
#[test]
fn the_world_opcodes_are_their_handlers() {
    for (opcode, name) in [
        (SET_ON_SEEN_DATA, "SetJohnnySeenDataEventHandler"),
        (
            SET_ON_RADIO_POST_SOUND_ATTACH,
            "SetJohnnyOnRadioPostSoundAttachEventHandler",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Without the row the commands have no record and the seams no handler.
#[test]
fn the_world_events_need_the_row() {
    let mut e = game(false);
    let cell = form(&mut e, 0x39, 0x0001_0001);
    assert_eq!(nvse::table::record_of(&e, SET_ON_SEEN_DATA), 0);
    for site in [0x0055_678a, 0x0055_7053] {
        assert_eq!(e.site(site, &[cell]), None);
    }
    for site in [0x0051_1816, 0x0057_9c64, 0x0057_a23a] {
        assert_eq!(e.site(site, &[cell, 1]), None);
    }
    assert!(calls().is_empty());
}

/// SetJohnnySeenDataEventHandler: both seams (00555f60's and `GetIntSeenSection`'s) call the
/// callbacks whose filter has the cell, with the cell.
#[test]
fn seen_data_fires_for_the_cell() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let every = script(&mut e, 0x0100_0802);
    let cell = form(&mut e, 0x39, 0x0001_0001);
    let other = form(&mut e, 0x39, 0x0001_0002);
    command(
        &mut e,
        SET_ON_SEEN_DATA,
        &[s, cell],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    command(&mut e, SET_ON_SEEN_DATA, &[every], &[int(1), form_arg(1)]);
    frame(&mut e);
    for site in [0x0055_678a, 0x0055_7053] {
        assert_eq!(e.site(site, &[cell]), None);
        assert_eq!(calls(), [(s, vec![cell]), (every, vec![cell])]);
        e.site(site, &[other]);
        assert_eq!(calls(), [(every, vec![other])]);
    }
}

/// SetJohnnyOnRadioPostSoundAttachEventHandler: after each radio call, the callbacks whose filter
/// has the radio reference's base, with the reference and 1 (attached) or 0 (the `bool`'s byte);
/// no reference calls nothing.
#[test]
fn radio_fires_with_the_reference_and_the_state() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let base = form(&mut e, 0x15, 0x0001_0001);
    let other_base = form(&mut e, 0x15, 0x0001_0002);
    let radio = actor(&mut e, 0x0002_0001, base, b"Radio");
    let other = actor(&mut e, 0x0002_0002, other_base, b"Other");
    command(
        &mut e,
        SET_ON_RADIO_POST_SOUND_ATTACH,
        &[s, base],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);
    assert_eq!(e.site(0x0051_1816, &[radio, 1]), None);
    e.site(0x0057_9c64, &[radio, 0x101]);
    e.site(0x0057_a23a, &[radio, 0]);
    assert_eq!(
        calls(),
        [
            (s, vec![radio, 1]),
            (s, vec![radio, 1]),
            (s, vec![radio, 0])
        ]
    );
    e.site(0x0057_a23a, &[radio, 0x100]);
    assert_eq!(calls(), [(s, vec![radio, 0])]);
    e.site(0x0051_1816, &[other, 1]);
    e.site(0x0051_1816, &[0, 1]);
    assert!(calls().is_empty());
}
