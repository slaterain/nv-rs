//! Tests of `fn_event::dialogue`'s commands, the response and subtitle seams and the reputation's
//! change mark (with `fn_event`'s test helpers).

use super::*;
use dialogue::{
    REPUTATION_CHANGE, REPUTATION_CHANGE_SLOT, SET_ON_GENERAL_SUBTITLE, SET_ON_NPC_RESPONSE,
    SET_ON_REPUTATION_CHANGE,
};

/// The game's empty text (`01011584`).
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `TESReputation`'s vtable and `TESForm::AddChange` (`00484B60`).
const REPUTATION_VTABLE: u32 = 0x0104_ba24;
const ADD_CHANGE: u32 = 0x0048_4b60;

thread_local! {
    static CHANGES: RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };
}

/// The three commands are the slots of their names.
#[test]
fn the_dialogue_opcodes_are_their_handlers() {
    for (opcode, name) in [
        (SET_ON_NPC_RESPONSE, "SetOnNPCResponseEventHandler"),
        (SET_ON_GENERAL_SUBTITLE, "SetOnGeneralSubtitleEventHandler"),
        (
            SET_ON_REPUTATION_CHANGE,
            "SetOnReputationChangeEventHandler",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Without the row the commands have no record, the seams no handler and the reputation's slot
/// stays the exe's; with it the slot holds JohnnyGuitar's routine.
#[test]
fn the_dialogue_events_need_the_row() {
    let mut e = game(false);
    assert_eq!(nvse::table::record_of(&e, SET_ON_NPC_RESPONSE), 0);
    assert_eq!(e.site(0x0076_30fd, &[0]), None);
    assert_eq!(e.site(0x0070_52b8, &[0; 5]), None);
    assert_ne!(e.mem.u32(REPUTATION_CHANGE_SLOT), REPUTATION_CHANGE);
    let e = game(true);
    assert_eq!(e.mem.u32(REPUTATION_CHANGE_SLOT), REPUTATION_CHANGE);
    assert!(e.is_registered(REPUTATION_CHANGE));
}

/// A `BSString` at `at` holding `text` (its length at +4).
fn bs_string(e: &mut Engine, at: u32, text: &[u8]) {
    let chars = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(chars, text);
    e.mem.set_u32(at, chars);
    e.mem.set_u16(at + 4, text.len() as u16);
}

/// SetOnNPCResponseEventHandler: before the topic moves on, its current response calls the
/// callbacks whose filter has its emotion, or 0 (every emotion when none was given), with its text,
/// its voice path (the empty text for a string without one or of no length), its emotion, the
/// emotion's value and its number; a null response gives the empty texts and zeros; no current
/// node calls nothing.
#[test]
fn npc_response_fires_with_the_current_response() {
    let mut e = game(true);
    let any = script(&mut e, 0x0100_0801);
    let angry = script(&mut e, 0x0100_0802);
    let sad = script(&mut e, 0x0100_0803);
    command(&mut e, SET_ON_NPC_RESPONSE, &[any], &[int(1), form_arg(1)]);
    command(
        &mut e,
        SET_ON_NPC_RESPONSE,
        &[angry],
        &[int(1), form_arg(1), int(0), int(3)],
    );
    command(
        &mut e,
        SET_ON_NPC_RESPONSE,
        &[sad],
        &[int(1), form_arg(1), int(0), int(4)],
    );
    frame(&mut e);
    let response = e.mem.alloc(0x2c);
    bs_string(&mut e, response, b"Hello");
    e.mem.set_u32(response + 8, 3);
    e.mem.set_u32(response + 0xc, 50);
    bs_string(&mut e, response + 0x10, b"");
    e.mem.set_u32(response + 0x28, 2);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, response);
    let topic = e.mem.alloc(0x2c);
    e.mem.set_u32(topic + 0x20, node);
    let text = e.mem.u32(response);

    assert_eq!(e.site(0x0076_30fd, &[topic]), None);
    let args = vec![text, EMPTY_TEXT, 3, 50, 2];
    assert_eq!(calls(), [(any, args.clone()), (angry, args)]);
    assert_eq!(e.mem.u32(topic + 0x20), node, "the exe moves on");

    e.mem.set_u32(node, 0);
    e.site(0x0076_30fd, &[topic]);
    assert_eq!(calls(), [(any, vec![EMPTY_TEXT, EMPTY_TEXT, 0, 0, 0])]);
    e.mem.set_u32(topic + 0x20, 0);
    e.site(0x0076_30fd, &[topic]);
    assert!(calls().is_empty());
}

/// SetOnGeneralSubtitleEventHandler: before the HUD shows a subtitle with a text, the callbacks
/// (none filtered: a registration with a non-zero integer filter is refused) with the text, the
/// target and the position's bits; no text calls nothing.
#[test]
fn general_subtitle_fires_with_the_text_and_position() {
    let mut e = game(true);
    let any = script(&mut e, 0x0100_0801);
    let refused = script(&mut e, 0x0100_0802);
    command(
        &mut e,
        SET_ON_GENERAL_SUBTITLE,
        &[any],
        &[int(1), form_arg(1)],
    );
    command(
        &mut e,
        SET_ON_GENERAL_SUBTITLE,
        &[refused],
        &[int(1), form_arg(1), int(0), int(0x14)],
    );
    frame(&mut e);
    let b = f32::to_bits;
    let (text, target) = (0x0300_ea00, 0x0300_eb00);
    let words = [text, b(1.0), b(2.0), b(3.0), target];
    assert_eq!(e.site(0x0070_52b8, &words), None);
    assert_eq!(calls(), [(any, vec![text, target, b(1.0), b(2.0), b(3.0)])]);
    e.site(0x0070_52b8, &[0, b(1.0), b(2.0), b(3.0), target]);
    assert!(calls().is_empty(), "no text");

    command(
        &mut e,
        SET_ON_GENERAL_SUBTITLE,
        &[any],
        &[int(0), form_arg(1)],
    );
    frame(&mut e);
    e.site(0x0070_52b8, &words);
    assert!(calls().is_empty(), "removed");
}

/// SetOnReputationChangeEventHandler: the reputation's change mark with flag 2 calls the callbacks
/// whose filter has the reputation, with it and its positive and negative values' bits, then the
/// exe's mark; other flags only the mark.
#[test]
fn reputation_change_fires_before_the_mark() {
    let mut e = game(true);
    e.mem.set_u32(REPUTATION_VTABLE + IS_REFERENCE, ANSWER_ZERO);
    e.register(ADD_CHANGE, |_, w| {
        CHANGES.with(|c| c.borrow_mut().push(w[..2].to_vec()));
        Ret::default()
    });
    CHANGES.with(|c| c.borrow_mut().clear());
    let s = script(&mut e, 0x0100_0801);
    let every = script(&mut e, 0x0100_0802);
    let rep = form(&mut e, 0x68, 0x0001_0001);
    e.mem.set_u32(rep, REPUTATION_VTABLE);
    e.mem.set_f32(rep + 0x44, 12.0);
    e.mem.set_f32(rep + 0x48, 3.0);
    let other = form(&mut e, 0x68, 0x0001_0002);
    e.mem.set_u32(other, REPUTATION_VTABLE);
    command(
        &mut e,
        SET_ON_REPUTATION_CHANGE,
        &[s, rep],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    command(
        &mut e,
        SET_ON_REPUTATION_CHANGE,
        &[every],
        &[int(1), form_arg(1)],
    );
    frame(&mut e);
    let b = f32::to_bits;
    e.vcall(rep, 0x48, &[2]);
    let args = vec![rep, b(12.0), b(3.0)];
    assert_eq!(calls(), [(s, args.clone()), (every, args)]);
    assert_eq!(CHANGES.with(|c| c.take()), [vec![rep, 2]]);
    e.vcall(other, 0x48, &[6]);
    assert_eq!(calls(), [(every, vec![other, 0, 0])]);
    e.vcall(rep, 0x48, &[1]);
    assert!(calls().is_empty());
    assert_eq!(CHANGES.with(|c| c.take()), [vec![other, 6], vec![rep, 1]]);
}
