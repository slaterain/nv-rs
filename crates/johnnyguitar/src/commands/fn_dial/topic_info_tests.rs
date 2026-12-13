//! Tests of `fn_dial::topic_info`'s commands, called through their records, on topics, quests and
//! topic infos built in the test's memory.

use super::*;
use crate::test_support::*;
use nvse::vars::{self, Data, Key};
use std::cell::RefCell;
use std::rc::Rc;

const TYPE_QUEST: u8 = 0x47;

/// A form of the vtable, type byte and id.
fn new_form(e: &mut Engine, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = e.mem.alloc(0x60);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// The same, script reference `index` set to it.
fn new_ref(e: &mut Engine, index: u16, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = new_form(e, vtable, kind, id);
    script_ref(e, index, f);
    f
}

fn info(e: &mut Engine, id: u32) -> u32 {
    new_form(e, TOPIC_INFO_VTABLE, 0x46, id)
}

/// The items into the list headed at `head`.
fn fill(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// A `TESTopic::Info`: no quest, its info array of the infos.
fn quest_infos(e: &mut Engine, infos: &[u32]) -> u32 {
    let entry = e.mem.alloc(0x34);
    let items = e.mem.alloc(infos.len() as u32 * 4 + 4);
    for (i, &info) in infos.iter().enumerate() {
        e.mem.set_u32(items + i as u32 * 4, info);
    }
    e.mem.set_u32(entry + 8, items);
    e.mem.set_u32(entry + 0x10, infos.len() as u32);
    entry
}

fn forms_of(e: &mut Engine, array: f64) -> Vec<u32> {
    let id = array as u32;
    let len = vars::array(e, id).expect("an array").len();
    (0..len)
        .map(|i| {
            match vars::get_element(e, id, &Key::Number(i as f64))
                .unwrap()
                .data
            {
                Data::Form(f) => f,
                other => panic!("not a form: {other:?}"),
            }
        })
        .collect()
}

/// Each opcode is its `fn_dial` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (
            DIALOG_RESPONSE_RELATED_GET_ALL,
            "DialogResponseRelatedGetAll",
        ),
        (GET_SAID_ONCE, "GetSaidOnce"),
        (SET_SAID_ONCE, "SetSaidOnce"),
        (GET_TOPIC_INFO, "GetTopicInfo"),
        (GET_PARENT_TOPIC, "GetParentTopic"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_dial"));
    }
}

/// DialogResponseRelatedGetAll lists the type's topics; an empty array for another type, no
/// related topics or a form that is not a topic info.
#[test]
fn related_topics_are_listed_by_type() {
    let mut e = engine(true);
    let response = info(&mut e, 0x10);
    script_ref(&mut e, 1, response);
    new_ref(&mut e, 2, VTBL_TOPIC, 0x45, 0x20);
    let topics: Vec<u32> = (0..4)
        .map(|i| new_form(&mut e, VTBL_TOPIC, 0x45, 0x30 + i))
        .collect();
    let related = e.mem.alloc(0x18);
    fill(&mut e, related, &topics[..1]);
    fill(&mut e, related + 8, &topics[1..3]);
    fill(&mut e, related + 16, &topics[3..]);

    let list = |e: &mut Engine, index, kind| {
        let args = [form_arg(index), int(kind)];
        let (_, array) = call(e, DIALOG_RESPONSE_RELATED_GET_ALL, &args);
        forms_of(e, array)
    };
    assert_eq!(list(&mut e, 1, 0), Vec::<u32>::new());
    e.mem.set_u32(response + 0x38, related);
    assert_eq!(list(&mut e, 1, 0), vec![0x30]);
    assert_eq!(list(&mut e, 1, 1), vec![0x31, 0x32]);
    assert_eq!(list(&mut e, 1, 2), vec![0x33]);
    assert_eq!(list(&mut e, 1, 3), Vec::<u32>::new());
    assert_eq!(list(&mut e, 1, -1), Vec::<u32>::new());
    assert_eq!(list(&mut e, 2, 0), Vec::<u32>::new());
}

/// GetSaidOnce answers the flag, -1 for another form. SetSaidOnce goes through the game's
/// functions unless told not to save, then writes the flag.
#[test]
fn said_once_is_read_and_set() {
    let mut e = engine(true);
    let response = info(&mut e, 0x10);
    script_ref(&mut e, 1, response);
    new_ref(&mut e, 2, VTBL_TOPIC, 0x45, 0x20);
    let calls = Rc::new(RefCell::new(Vec::new()));
    for game in [0x0061_f220, 0x0061_f280] {
        let calls = calls.clone();
        e.register_double(game, move |_, a| {
            calls.borrow_mut().push((game, a[0]));
            Ret::default()
        });
    }
    assert_eq!(call(&mut e, GET_SAID_ONCE, &[form_arg(1)]).1, 0.0);
    assert_eq!(call(&mut e, GET_SAID_ONCE, &[form_arg(2)]).1, -1.0);

    let set = [form_arg(1), int(7), int(0)];
    assert_eq!(call(&mut e, SET_SAID_ONCE, &set).1, 0.0);
    assert_eq!(e.mem.u8(response + 0x22), 1);
    assert_eq!(call(&mut e, GET_SAID_ONCE, &[form_arg(1)]).1, 1.0);
    assert!(calls.borrow().is_empty());

    call(&mut e, SET_SAID_ONCE, &[form_arg(1), int(1)]);
    call(&mut e, SET_SAID_ONCE, &[form_arg(1), int(0), int(1)]);
    call(&mut e, SET_SAID_ONCE, &[form_arg(2), int(1)]);
    assert_eq!(
        *calls.borrow(),
        vec![(0x0061_f220, response), (0x0061_f280, response)]
    );
}

/// GetTopicInfo: a topic's infos for every quest or for one, every topic's for a quest when the
/// first form is not a topic, and no result for a form that is not a topic without a quest.
#[test]
fn topic_infos_are_gathered() {
    let mut e = engine(true);
    let infos: Vec<u32> = (0..4).map(|i| info(&mut e, 0x100 + i)).collect();
    let first = new_ref(&mut e, 1, VTBL_TOPIC, 0x45, 0x20);
    let second = new_form(&mut e, VTBL_TOPIC, 0x45, 0x21);
    let quest = new_ref(&mut e, 2, VTBL_QUEST, TYPE_QUEST, 0x30);
    new_ref(&mut e, 3, 0, 0x20, 0x40);

    let a = quest_infos(&mut e, &[infos[0], 0, infos[1]]);
    let b = quest_infos(&mut e, &[infos[2]]);
    fill(&mut e, first + 0x2c, &[a, b]);
    let for_quest = quest_infos(&mut e, &[infos[3]]) + 4;
    e.register_double(0x0061_9f70, move |_, args| {
        assert_eq!(args[1], quest);
        if args[0] == second { for_quest } else { 0 }.into_ret()
    });
    if !e.mem.is_mapped(0x011c_3f2c) {
        e.map(0x011c_3000, 0x1000);
    }
    let handler = e.mem.alloc(0x200);
    e.mem.set_u32(0x011c_3f2c, handler);
    fill(&mut e, handler + 0x108, &[first, second]);

    let (_, array) = call(&mut e, GET_TOPIC_INFO, &[form_arg(1)]);
    assert_eq!(forms_of(&mut e, array), vec![0x100, 0x101, 0x102]);
    let (_, array) = call(&mut e, GET_TOPIC_INFO, &[form_arg(1), form_arg(2)]);
    assert_eq!(forms_of(&mut e, array), Vec::<u32>::new());
    let (_, array) = call(&mut e, GET_TOPIC_INFO, &[form_arg(3), form_arg(2)]);
    assert_eq!(forms_of(&mut e, array), vec![0x103]);
    assert_eq!(call(&mut e, GET_TOPIC_INFO, &[form_arg(3)]).1, 0.0);

    script_ref(&mut e, 4, 0);
    let (_, array) = call(&mut e, GET_TOPIC_INFO, &[form_arg(4)]);
    assert_eq!(forms_of(&mut e, array), Vec::<u32>::new());
}

/// GetParentTopic answers the id of the topic the game names as the info's owner; 0 for none or
/// another form.
#[test]
fn parent_topic_is_the_owner_topic() {
    let mut e = engine(true);
    let response = info(&mut e, 0x10);
    script_ref(&mut e, 1, response);
    let orphan = info(&mut e, 0x11);
    script_ref(&mut e, 2, orphan);
    let topic = new_ref(&mut e, 3, VTBL_TOPIC, 0x45, 0x20);
    e.register_double(0x0061_a310, move |_, a| {
        if a[0] == response { topic } else { 0 }.into_ret()
    });
    let mut parent = |index| {
        e.mem.set_f64(RESULT, 0.0);
        call(&mut e, GET_PARENT_TOPIC, &[form_arg(index)]);
        e.mem.f64(RESULT).to_bits()
    };
    assert_eq!(parent(1), 0x20);
    assert_eq!(parent(2), 0);
    assert_eq!(parent(3), 0);
}
