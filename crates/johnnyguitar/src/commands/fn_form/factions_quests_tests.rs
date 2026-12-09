//! Tests of `fn_form::factions_quests`' commands, called through their records, on forms built in
//! the test's memory (their class's vtable first, their type byte at +4, their id at +0xC).

use super::*;
use crate::test_support::*;
use nvse::vars::{Data, Key};
use std::cell::RefCell;
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable, the type byte and the id.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    f
}

const STAT: u8 = 0x20;
const FACT: u8 = 0x08;
const QUST: u8 = 0x47;
const VTBL_NPC: u32 = 0x0104_a2f4;
const VTBL_STATIC: u32 = 0x0102_ba2c;

/// An actor base of the type whose faction list holds the (faction, rank) entries: the head node
/// in place at +0x5C, each further node allocated.
fn actor(e: &mut Engine, kind: u8, id: u32, entries: &[(u32, i8)]) -> u32 {
    let base = new_form(e, 0x100, VTBL_NPC, kind, id);
    let mut node = base + 0x5c;
    for (i, &(faction, rank)) in entries.iter().enumerate() {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, faction);
        e.mem.set_u8(entry + 4, rank as u8);
        e.mem.set_u32(node, entry);
        if i + 1 < entries.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    base
}

/// The data handler's object list holding the objects, linked through `pNext` (+0x20).
fn data_handler(e: &mut Engine, objects: &[u32]) {
    let handler = e.mem.alloc(0x20);
    let list = e.mem.alloc(0x10);
    if !e.mem.is_mapped(0x011c_3f2c) {
        e.map(0x011c_3000, 0x1000);
    }
    e.mem.set_u32(0x011c_3f2c, handler);
    e.mem.set_u32(handler + 4, list);
    e.mem.set_u32(list, objects.len() as u32);
    e.mem
        .set_u32(list + 4, objects.first().copied().unwrap_or(0));
    for pair in objects.windows(2) {
        e.mem.set_u32(pair[0] + 0x20, pair[1]);
    }
}

/// The ids in the array the result names.
fn members(e: &mut Engine, result: f64) -> Vec<u32> {
    let id = result as u32;
    let len = nvse::vars::array(e, id).unwrap().len();
    (0..len)
        .map(|i| {
            match nvse::vars::get_element(e, id, &Key::Number(i as f64))
                .unwrap()
                .data
            {
                Data::Form(f) => f,
                other => panic!("not a form: {other:?}"),
            }
        })
        .collect()
}

type Printed = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

/// A stand-in console that records each print as (format, first double argument).
fn capture_console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_FACTION_MEMBERS, "GetFactionMembers"),
        (GET_FACTION_FLAGS, "GetFactionFlags"),
        (GET_QUEST_DELAY, "GetQuestDelay"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// GetFactionMembers: the actor bases (NPCs and creatures, not other objects) with the faction at
/// the rank, a base once per matching entry; rank -1, or none given, takes any rank (the entry
/// rank -1 included). A rank nobody has gives an empty array.
#[test]
fn faction_members_are_the_bases_holding_it() {
    let mut e = engine(true);
    let faction = new_form(&mut e, 0x50, VTBL_FACTION, FACT, 0x100);
    let other = new_form(&mut e, 0x50, VTBL_FACTION, FACT, 0x101);
    let a = actor(&mut e, 0x2a, 0xa, &[(faction, 1), (other, 2), (faction, 3)]);
    let b = actor(&mut e, 0x2a, 0xb, &[(other, 1), (faction, 1)]);
    let c = actor(&mut e, 0x2b, 0xc, &[(faction, -1)]);
    let d = actor(&mut e, 0x2a, 0xd, &[]);
    let not_actor = actor(&mut e, STAT, 0xe, &[(faction, 1)]);
    data_handler(&mut e, &[a, not_actor, b, d, c]);
    script_ref(&mut e, 1, faction);

    let (_, r) = call(&mut e, GET_FACTION_MEMBERS, &[form(1)]);
    assert_eq!(members(&mut e, r), vec![0xa, 0xa, 0xb, 0xc]);
    let (_, r) = call(&mut e, GET_FACTION_MEMBERS, &[form(1), int(-1)]);
    assert_eq!(members(&mut e, r), vec![0xa, 0xa, 0xb, 0xc]);
    let (_, r) = call(&mut e, GET_FACTION_MEMBERS, &[form(1), int(1)]);
    assert_eq!(members(&mut e, r), vec![0xa, 0xb]);
    let (_, r) = call(&mut e, GET_FACTION_MEMBERS, &[form(1), int(3)]);
    assert_eq!(members(&mut e, r), vec![0xa]);
    let (_, r) = call(&mut e, GET_FACTION_MEMBERS, &[form(1), int(9)]);
    assert_eq!(members(&mut e, r), Vec::<u32>::new());
}

/// GetFactionMembers with no faction (a zero form), or a faction nothing holds: the array is
/// still made and empty, and is the result.
#[test]
fn faction_members_array_is_made_when_the_read_fails() {
    let mut e = engine(true);
    let faction = new_form(&mut e, 0x50, VTBL_FACTION, FACT, 0x100);
    let other = new_form(&mut e, 0x50, VTBL_FACTION, FACT, 0x101);
    let a = actor(&mut e, 0x2a, 0xa, &[(other, 1)]);
    data_handler(&mut e, &[a]);
    script_ref(&mut e, 1, 0);
    script_ref(&mut e, 2, faction);
    for args in [vec![form(1)], vec![form(2)]] {
        let (ok, r) = call(&mut e, GET_FACTION_MEMBERS, &args);
        assert_eq!(ok, 1);
        assert!(r >= 1.0, "an array id");
        assert!(nvse::vars::array_exists(&e, r as u32));
        assert_eq!(members(&mut e, r), Vec::<u32>::new());
    }
}

/// GetFactionFlags: a faction's flags word (+0x34), echoed `GetFactionFlags >> %.f` in console
/// mode; not a faction (a static) or no form: 0, no echo.
#[test]
fn faction_flags_are_read_and_echoed() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    let faction = new_form(&mut e, 0x50, VTBL_FACTION, FACT, 0x100);
    e.mem.set_u32(faction + 0x34, 0x45);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT, 0x102);
    e.mem.set_u32(stat + 0x34, 0x45);
    script_ref(&mut e, 1, faction);
    script_ref(&mut e, 2, stat);
    script_ref(&mut e, 3, 0);
    assert_eq!(call(&mut e, GET_FACTION_FLAGS, &[form(1)]).1, 69.0);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetFactionFlags >> %.f".to_vec(), 69.0)]
    );
    assert_eq!(call(&mut e, GET_FACTION_FLAGS, &[form(2)]).1, 0.0);
    assert_eq!(call(&mut e, GET_FACTION_FLAGS, &[form(3)]).1, 0.0);
    assert_eq!(printed.borrow().len(), 1, "no echo for the failures");
}

/// GetQuestDelay: a quest's delay time (the float at +0x40), echoed `GetQuestDelay >> %.3f` in
/// console mode; not a quest or no form: 0, no echo.
#[test]
fn quest_delay_is_read_and_echoed() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    let quest = new_form(&mut e, 0x80, VTBL_QUEST, QUST, 0x200);
    e.mem.set_f32(quest + 0x40, 5.25);
    let stat = new_form(&mut e, 0x80, VTBL_STATIC, STAT, 0x102);
    e.mem.set_f32(stat + 0x40, 5.25);
    script_ref(&mut e, 1, quest);
    script_ref(&mut e, 2, stat);
    script_ref(&mut e, 3, 0);
    assert_eq!(call(&mut e, GET_QUEST_DELAY, &[form(1)]).1, 5.25);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetQuestDelay >> %.3f".to_vec(), 5.25)]
    );
    assert_eq!(call(&mut e, GET_QUEST_DELAY, &[form(2)]).1, 0.0);
    assert_eq!(call(&mut e, GET_QUEST_DELAY, &[form(3)]).1, 0.0);
    assert_eq!(printed.borrow().len(), 1, "no echo for the failures");
}
