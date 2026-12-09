//! Tests of `fn_form::notes`' commands, called through their records, on notes built in the
//! test's memory (`BGSNote`'s vtable first, the form id at +0xC, the data, speaker, quests, type
//! and read flag at +0x6C, +0x70, +0x74, +0x7C and +0x7D).

use super::*;
use crate::test_support::*;
use nvse::vars::{self, Data, Key};
use std::cell::RefCell;
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable and form id.
fn new_form(e: &mut Engine, size: u32, vtable: u32, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// A note of `kind` (the type byte), script reference `index` set to it.
fn new_note(e: &mut Engine, index: u16, kind: u8) -> u32 {
    let note = new_form(e, 0x80, VTBL_NOTE, 0x0100_0001);
    e.mem.set_u8(note + 0x7c, kind);
    script_ref(e, index, note);
    note
}

/// A form of the vtable and form id, script reference `index` set to it.
fn new_ref(e: &mut Engine, index: u16, vtable: u32, id: u32) -> u32 {
    let f = new_form(e, 0x40, vtable, id);
    script_ref(e, index, f);
    f
}

/// The ids in the array a command answered.
fn ids_of(e: &mut Engine, array: f64) -> Vec<u32> {
    let id = array as u32;
    let len = vars::array(e, id).expect("an array").len();
    (0..len)
        .map(|i| match vars::get_element(e, id, &Key::Number(i as f64)) {
            Some(element) => match element.data {
                Data::Number(n) => n as u32,
                other => panic!("a number expected, got {other:?}"),
            },
            None => panic!("element {i} missing"),
        })
        .collect()
}

/// Stand-ins for the game heap's allocator and free, the freed blocks in the answer.
fn heap(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
    e.register_double(0x00aa_3e40, |e, a| {
        assert_eq!(a[0], engine_core::units::platform::MEMORY_MANAGER);
        e.mem.alloc(a[1]).into_ret()
    });
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    freed
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (SET_NOTE_READ, "SetNoteRead"),
        (GET_NOTE_SPEAKER, "GetNoteSpeaker"),
        (SET_NOTE_SPEAKER, "SetNoteSpeaker"),
        (GET_NOTE_TYPE, "GetNoteType"),
        (SET_NOTE_TYPE, "SetNoteType"),
        (GET_NOTE_SOUND, "GetNoteSound"),
        (SET_NOTE_SOUND, "SetNoteSound"),
        (GET_NOTE_TOPIC, "GetNoteTopic"),
        (SET_NOTE_TOPIC, "SetNoteTopic"),
        (GET_NOTE_IMAGE, "GetNoteImage"),
        (SET_NOTE_IMAGE, "SetNoteImage"),
        (GET_NOTE_QUEST_LIST, "GetNoteQuestList"),
        (ADD_NOTE_QUEST, "AddNoteQuest"),
        (REMOVE_NOTE_QUEST, "RemoveNoteQuest"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// SetNoteRead: without the third argument the flag (+0x7D) is written (above 0 reads, else
/// unread); with it the game's setter (`005E9300`) is called with the note and the flag and the
/// flag is left to it. No form in the reference: the result 0.
#[test]
fn set_note_read_writes_the_flag_or_calls_the_game() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 1);
    assert_eq!(call(&mut e, SET_NOTE_READ, &[form(1), int(1)]), (1, 1.0));
    assert_eq!(e.mem.u8(note + 0x7d), 1);
    assert_eq!(call(&mut e, SET_NOTE_READ, &[form(1), int(0)]), (1, 1.0));
    assert_eq!(e.mem.u8(note + 0x7d), 0);
    assert_eq!(call(&mut e, SET_NOTE_READ, &[form(1), int(7)]).1, 1.0);
    assert_eq!(e.mem.u8(note + 0x7d), 1);

    let calls = Rc::new(RefCell::new(Vec::new()));
    let c = calls.clone();
    e.register_double(0x005e_9300, move |_, a| {
        c.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    assert_eq!(
        call(&mut e, SET_NOTE_READ, &[form(1), int(0), int(1)]).1,
        1.0
    );
    assert_eq!(e.mem.u8(note + 0x7d), 1, "left to the game's setter");
    call(&mut e, SET_NOTE_READ, &[form(1), int(5), int(1)]);
    assert_eq!(*calls.borrow(), vec![(note, 0), (note, 1)]);

    let (_, r) = call(&mut e, SET_NOTE_READ, &[form(2), int(1)]);
    assert_eq!(r, 0.0);
}

/// GetNoteType and SetNoteType: the type byte (+0x7C) answered; set from 0 to 3, the data left;
/// a type of -1 or 4, or a form that is not a note: the result 0 and nothing written.
#[test]
fn note_type_is_read_and_set_in_range() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 2);
    new_ref(&mut e, 2, VTBL_QUEST, 0x0100_0009);
    assert_eq!(call(&mut e, GET_NOTE_TYPE, &[form(1)]).1, 2.0);
    for kind in 0..=3 {
        assert_eq!(call(&mut e, SET_NOTE_TYPE, &[form(1), int(kind)]).1, 1.0);
        assert_eq!(e.mem.u8(note + 0x7c), kind as u8);
        assert_eq!(call(&mut e, GET_NOTE_TYPE, &[form(1)]).1, f64::from(kind));
    }
    for args in [
        vec![form(1), int(4)],
        vec![form(1), int(-1)],
        vec![form(2), int(1)],
    ] {
        assert_eq!(call(&mut e, SET_NOTE_TYPE, &args).1, 0.0);
        assert_eq!(e.mem.u8(note + 0x7c), 3);
    }
    assert_eq!(call(&mut e, GET_NOTE_TYPE, &[form(2)]).1, 0.0);
}

/// GetNoteSpeaker and SetNoteSpeaker: a voice note's speaker (+0x70) is set to any form and its
/// form id answered as the form result; another type of note or a form that is not a note: the
/// result 0, nothing written; no speaker: 0.
#[test]
fn note_speaker_belongs_to_voice_notes() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 3);
    let npc = new_ref(&mut e, 2, 0x0104_a2f4, 0x0100_0abc);
    assert_eq!(call(&mut e, GET_NOTE_SPEAKER, &[form(1)]).0, 1);
    assert_eq!(e.mem.u32(RESULT), 0);
    assert_eq!(
        call(&mut e, SET_NOTE_SPEAKER, &[form(1), form(2)]),
        (1, 1.0)
    );
    assert_eq!(e.mem.u32(note + 0x70), npc);
    call(&mut e, GET_NOTE_SPEAKER, &[form(1)]);
    assert_eq!(e.mem.u32(RESULT), 0x0100_0abc);

    let sound_note = new_note(&mut e, 3, 0);
    e.mem.set_u32(sound_note + 0x70, npc);
    assert_eq!(
        call(&mut e, SET_NOTE_SPEAKER, &[form(3), form(2)]).1,
        0.0,
        "a sound note"
    );
    assert_eq!(e.mem.u32(sound_note + 0x70), npc);
    call(&mut e, GET_NOTE_SPEAKER, &[form(3)]);
    assert_eq!(e.mem.u32(RESULT), 0);
    assert_eq!(
        call(&mut e, SET_NOTE_SPEAKER, &[form(2), form(2)]).1,
        0.0,
        "not a note"
    );
}

/// GetNoteSound and SetNoteSound: a sound note's sound (+0x6C) is set to any form and its form
/// id answered; another type of note or a form that is not a note: the result 0, nothing written.
#[test]
fn note_sound_belongs_to_sound_notes() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 0);
    let sound = new_ref(&mut e, 2, 0x0104_4ffc, 0x0100_0def);
    call(&mut e, GET_NOTE_SOUND, &[form(1)]);
    assert_eq!(e.mem.u32(RESULT), 0);
    assert_eq!(call(&mut e, SET_NOTE_SOUND, &[form(1), form(2)]), (1, 1.0));
    assert_eq!(e.mem.u32(note + 0x6c), sound);
    call(&mut e, GET_NOTE_SOUND, &[form(1)]);
    assert_eq!(e.mem.u32(RESULT), 0x0100_0def);

    let voice = new_note(&mut e, 3, 3);
    assert_eq!(call(&mut e, SET_NOTE_SOUND, &[form(3), form(2)]).1, 0.0);
    assert_eq!(e.mem.u32(voice + 0x6c), 0);
    e.mem.set_u32(voice + 0x6c, sound);
    call(&mut e, GET_NOTE_SOUND, &[form(3)]);
    assert_eq!(e.mem.u32(RESULT), 0, "a voice note has a topic");
    assert_eq!(call(&mut e, SET_NOTE_SOUND, &[form(2), form(2)]).1, 0.0);
}

/// GetNoteTopic and SetNoteTopic: a voice note's topic (+0x6C) must be a topic form and its form
/// id is answered; another type of note, a form that is not a topic or not a note: the result 0,
/// nothing written.
#[test]
fn note_topic_belongs_to_voice_notes() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 3);
    let topic = new_ref(&mut e, 2, VTBL_TOPIC, 0x0100_0fed);
    new_ref(&mut e, 3, VTBL_QUEST, 0x0100_0111);
    call(&mut e, GET_NOTE_TOPIC, &[form(1)]);
    assert_eq!(e.mem.u32(RESULT), 0);
    assert_eq!(call(&mut e, SET_NOTE_TOPIC, &[form(1), form(2)]), (1, 1.0));
    assert_eq!(e.mem.u32(note + 0x6c), topic);
    call(&mut e, GET_NOTE_TOPIC, &[form(1)]);
    assert_eq!(e.mem.u32(RESULT), 0x0100_0fed);

    assert_eq!(call(&mut e, SET_NOTE_TOPIC, &[form(1), form(3)]).1, 0.0);
    assert_eq!(e.mem.u32(note + 0x6c), topic, "a quest is no topic");
    assert_eq!(call(&mut e, SET_NOTE_TOPIC, &[form(3), form(2)]).1, 0.0);
    let sound_note = new_note(&mut e, 4, 0);
    assert_eq!(call(&mut e, SET_NOTE_TOPIC, &[form(4), form(2)]).1, 0.0);
    assert_eq!(e.mem.u32(sound_note + 0x6c), 0);
    e.mem.set_u32(sound_note + 0x6c, topic);
    call(&mut e, GET_NOTE_TOPIC, &[form(4)]);
    assert_eq!(e.mem.u32(RESULT), 0);
}

/// SetNoteImage and GetNoteImage: an image note's picture (+0x6C, a `TESTexture`) gets the path
/// through `SetTextureName` (`00489100`, the texture and the path), and its name (`00408DA0`) is
/// the string result. Another type of note, a form that is not a note or a note without a
/// picture: the setter's result 0 and no call; the getter assigns nothing, or "" without a
/// picture.
#[test]
fn note_image_goes_through_the_texture() {
    let mut e = engine(true);
    let note = new_note(&mut e, 1, 2);
    let picture = e.mem.alloc(0xc);
    e.mem.set_u32(note + 0x6c, picture);
    let set = Rc::new(RefCell::new(Vec::new()));
    let s_calls = set.clone();
    e.register_double(0x0048_9100, move |e, a| {
        let text = e.mem.cstr(a[1]);
        s_calls.borrow_mut().push((a[0], text.clone()));
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0] + 4, buffer);
        Ret::default()
    });
    e.register_double(0x0040_8da0, |e, a| e.mem.u32(a[0] + 4).into_ret());

    assert_eq!(
        call(
            &mut e,
            SET_NOTE_IMAGE,
            &[form(1), s(b"Interface\\Note.dds")]
        ),
        (1, 1.0)
    );
    assert_eq!(
        *set.borrow(),
        vec![(picture, b"Interface\\Note.dds".to_vec())]
    );
    let (_, id) = call(&mut e, GET_NOTE_IMAGE, &[form(1)]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"Interface\\Note.dds");

    let text_note = new_note(&mut e, 2, 1);
    e.mem.set_u32(text_note + 0x6c, picture);
    assert_eq!(call(&mut e, SET_NOTE_IMAGE, &[form(2), s(b"x.dds")]).1, 0.0);
    assert_eq!(set.borrow().len(), 1);
    assert_eq!(call(&mut e, GET_NOTE_IMAGE, &[form(2)]).1, 0.0);

    let bare = new_note(&mut e, 3, 2);
    assert_eq!(call(&mut e, SET_NOTE_IMAGE, &[form(3), s(b"x.dds")]).1, 0.0);
    assert_eq!(set.borrow().len(), 1);
    let (_, id) = call(&mut e, GET_NOTE_IMAGE, &[form(3)]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"");
    assert_eq!(e.mem.u32(bare + 0x6c), 0);

    new_ref(&mut e, 4, VTBL_QUEST, 0x0100_0111);
    assert_eq!(call(&mut e, SET_NOTE_IMAGE, &[form(4), s(b"x.dds")]).1, 0.0);
}

/// AddNoteQuest, GetNoteQuestList and RemoveNoteQuest: a quest goes into the empty list's head
/// node, then into new nodes (the game's heap) at the end; the array holds their form ids in
/// order; removal takes every node holding the quest out (a head node's item replaced by the
/// next, its node freed). A form that is not a quest or not a note: the result 0 and the list
/// as it was; the list of a form that is not a note is an empty array.
#[test]
fn note_quests_are_appended_listed_and_removed() {
    let mut e = engine(true);
    let freed = heap(&mut e);
    let note = new_note(&mut e, 1, 1);
    let q1 = new_ref(&mut e, 2, VTBL_QUEST, 0x0100_0001);
    let q2 = new_ref(&mut e, 3, VTBL_QUEST, 0x0100_0002);
    let q3 = new_ref(&mut e, 4, VTBL_QUEST, 0x0100_0003);
    let topic = new_ref(&mut e, 5, VTBL_TOPIC, 0x0100_0004);

    let (ok, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(1)]);
    assert_eq!(ok, 1);
    assert!(ids_of(&mut e, array).is_empty());

    for index in [2, 3, 4, 2] {
        assert_eq!(call(&mut e, ADD_NOTE_QUEST, &[form(1), form(index)]).1, 1.0);
    }
    assert_eq!(e.mem.u32(note + 0x74), q1, "the head node's item");
    let second = e.mem.u32(note + 0x78);
    assert_eq!(e.mem.u32(second), q2);
    let (_, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(1)]);
    assert_eq!(
        ids_of(&mut e, array),
        [0x0100_0001, 0x0100_0002, 0x0100_0003, 0x0100_0001]
    );

    assert_eq!(call(&mut e, ADD_NOTE_QUEST, &[form(1), form(5)]).1, 0.0);
    assert_eq!(call(&mut e, ADD_NOTE_QUEST, &[form(5), form(2)]).1, 0.0);
    assert_eq!(call(&mut e, REMOVE_NOTE_QUEST, &[form(1), form(5)]).1, 0.0);
    assert_eq!(call(&mut e, REMOVE_NOTE_QUEST, &[form(5), form(2)]).1, 0.0);
    let (_, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(1)]);
    assert_eq!(ids_of(&mut e, array).len(), 4);

    assert_eq!(call(&mut e, REMOVE_NOTE_QUEST, &[form(1), form(2)]).1, 1.0);
    let (_, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(1)]);
    assert_eq!(ids_of(&mut e, array), [0x0100_0002, 0x0100_0003]);
    assert_eq!(e.mem.u32(note + 0x74), q2, "the head took its next's item");
    assert_eq!(freed.borrow().len(), 2);

    assert_eq!(call(&mut e, REMOVE_NOTE_QUEST, &[form(1), form(3)]).1, 1.0);
    assert_eq!(call(&mut e, REMOVE_NOTE_QUEST, &[form(1), form(3)]).1, 1.0);
    let (_, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(1)]);
    assert_eq!(ids_of(&mut e, array), [0x0100_0003]);
    assert_eq!(e.mem.u32(note + 0x74), q3);

    let (ok, array) = call(&mut e, GET_NOTE_QUEST_LIST, &[form(5)]);
    assert_eq!(ok, 1);
    assert!(ids_of(&mut e, array).is_empty());
    assert_eq!(e.mem.u32(topic + 0xc), 0x0100_0004);
}
