//! Tests of `casino`'s commands, called through their records.

use super::*;
use crate::systems::list_items;
use crate::systems::test_forms::{engine, r, refs};
use crate::test_support::{call, int, s};
use std::cell::RefCell;
use std::rc::Rc;

const CASINO_KIND: u8 = 0x6d;
const CHIPS_KIND: u8 = 0x6c;
const OTHER_VTABLE: u32 = 0x0102_c51c;

/// A form of the kind with the vtable and id, room for a casino.
fn casino_form(e: &mut Engine, kind: u8, vtable: u32, id: u32) -> u32 {
    let form = e.mem.alloc(0x240);
    e.mem.set_u32(form, vtable);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// JohnnyGuitar installed with a player holding an empty casino list (a head node without data),
/// and the texture name functions stood in: the string at
/// +4 of a texture, its getter's answer an empty text for none. Returns the player's list head.
fn world() -> (Engine, u32) {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(PLAYER) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x700);
    let head = e.mem.alloc(NODE_SIZE);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(player + PLAYER_CASINO_LIST, head);
    let empty = e.mem.alloc(1);
    e.register_double(GET_TEXTURE_NAME, move |e, a| match e.mem.u32(a[0] + 4) {
        0 => empty.into_ret(),
        text => text.into_ret(),
    });
    e.register_double(SET_TEXTURE_NAME, |e, a| {
        let text = e.mem.cstr(a[1]);
        let copy = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(copy, &text);
        e.mem.set_u32(a[0] + 4, copy);
        Ret::default()
    });
    (e, head)
}

fn winnings(e: &mut Engine) -> f64 {
    call(e, GET_CASINO_WINNINGS, &[r(1)]).1
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (GET_CASINO_WINNINGS, "GetCasinoWinnings"),
        (SET_CASINO_WINNINGS, "SetCasinoWinnings"),
        (GET_CASINO_DECK_TEXTURE, "GetCasinoDeckTexture"),
        (SET_CASINO_DECK_TEXTURE, "SetCasinoDeckTexture"),
        (GET_CASINO_CHIP, "GetCasinoChip"),
        (SET_CASINO_CHIP, "SetCasinoChip"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// SetCasinoWinnings puts a casino's earnings (negative too) in front of the list when it has
/// none, updates them when it has, and leaves the others; GetCasinoWinnings reads them, 0 for a
/// casino without any.
#[test]
fn winnings_are_set_then_read() {
    let (mut e, head) = world();
    let first = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0001);
    let second = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0002);
    refs(&mut e, &[first, second]);
    assert_eq!(winnings(&mut e), 0.0);
    call(&mut e, SET_CASINO_WINNINGS, &[r(1), int(500)]);
    assert_eq!(winnings(&mut e), 500.0);
    call(&mut e, SET_CASINO_WINNINGS, &[r(2), int(-70)]);
    call(&mut e, SET_CASINO_WINNINGS, &[r(1), int(9)]);
    assert_eq!(winnings(&mut e), 9.0);
    assert_eq!(call(&mut e, GET_CASINO_WINNINGS, &[r(2)]).1, -70.0);
    let items = list_items(&e, head);
    assert_eq!(items.len(), 2);
    assert_eq!(e.mem.u32(items[0]), 0x0010_0002);
    assert_eq!(e.mem.u32(items[1]), 0x0010_0001);
    assert_eq!(e.mem.u16(items[0] + STATS_STAGE), 0);
}

/// A form of another class (its kind that of a casino), a player without a list and one without a
/// player: nothing read, nothing set.
#[test]
fn winnings_need_a_casino_and_a_list() {
    let (mut e, head) = world();
    let fake = casino_form(&mut e, CASINO_KIND, OTHER_VTABLE, 0x0010_0003);
    let casino = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0004);
    refs(&mut e, &[fake, casino]);
    call(&mut e, SET_CASINO_WINNINGS, &[r(1), int(5)]);
    assert!(list_items(&e, head).is_empty());
    let player = e.mem.u32(PLAYER);
    e.mem.set_u32(player + PLAYER_CASINO_LIST, 0);
    call(&mut e, SET_CASINO_WINNINGS, &[r(2), int(5)]);
    assert_eq!(call(&mut e, GET_CASINO_WINNINGS, &[r(2)]).1, 0.0);
    e.mem.set_u32(PLAYER, 0);
    call(&mut e, SET_CASINO_WINNINGS, &[r(2), int(5)]);
    assert_eq!(call(&mut e, GET_CASINO_WINNINGS, &[r(2)]).1, 0.0);
    assert!(list_items(&e, head).is_empty());
}

/// SetCasinoDeckTexture sets one of the four decks' paths (the result 1) and GetCasinoDeckTexture
/// answers it as a string, "" for a deck without; a fifth deck, an empty path or another class
/// of form changes and answers nothing (the result 0).
#[test]
fn deck_textures_are_set_then_read() {
    let (mut e, _) = world();
    let casino = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0005);
    let fake = casino_form(&mut e, CASINO_KIND, OTHER_VTABLE, 0x0010_0006);
    refs(&mut e, &[casino, fake]);
    let path = b"textures\\cards\\deck.dds";
    assert_eq!(
        call(&mut e, SET_CASINO_DECK_TEXTURE, &[r(1), int(2), s(path)]).1,
        1.0
    );
    let (_, id) = call(&mut e, GET_CASINO_DECK_TEXTURE, &[r(1), int(2)]);
    assert_eq!(nvse::vars::string(&e, id as u32), Some(path.to_vec()));
    let (_, id) = call(&mut e, GET_CASINO_DECK_TEXTURE, &[r(1), int(0)]);
    assert_eq!(nvse::vars::string(&e, id as u32), Some(Vec::new()));
    for (form, deck, text) in [(1, 4, &path[..]), (1, 0, b""), (2, 0, &path[..])] {
        let args = [r(form), int(deck), s(text)];
        assert_eq!(call(&mut e, SET_CASINO_DECK_TEXTURE, &args).1, 0.0);
    }
    assert_eq!(
        call(&mut e, GET_CASINO_DECK_TEXTURE, &[r(1), int(4)]).1,
        0.0
    );
    assert_eq!(
        call(&mut e, GET_CASINO_DECK_TEXTURE, &[r(2), int(2)]).1,
        0.0
    );
    assert_eq!(e.mem.u32(casino + CASINO_DECKS + 4), 0);
    assert_eq!(e.mem.u32(fake + CASINO_DECKS + 4), 0);
}

/// GetCasinoDeckTexture in console mode echoes the path (`GetCasinoDeckTexture >> %s`).
#[test]
fn the_deck_path_is_echoed() {
    let (mut e, _) = world();
    let casino = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0005);
    refs(&mut e, &[casino]);
    call(
        &mut e,
        SET_CASINO_DECK_TEXTURE,
        &[r(1), int(1), s(b"a.dds")],
    );
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut()
            .push((a[0], e.mem.cstr(a[1]), e.mem.cstr(e.mem.u32(a[2]))));
        Ret::default()
    });
    call(&mut e, GET_CASINO_DECK_TEXTURE, &[r(1), int(1)]);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            console,
            b"GetCasinoDeckTexture >> %s".to_vec(),
            b"a.dds".to_vec()
        )]
    );
}

/// GetCasinoChip answers the form id of the currency's form in the result's low word, whatever
/// the casino's class; a currency that names no form leaves 0. SetCasinoChip sets the currency
/// to a chip's id (the result 1); a form of another class, as casino or chip, changes nothing.
#[test]
fn the_chip_is_read_and_set() {
    let (mut e, _) = world();
    let chip = casino_form(&mut e, CHIPS_KIND, VTBL_CASINO_CHIPS, 0x0010_0010);
    let other = casino_form(&mut e, 0x28, OTHER_VTABLE, 0x0010_0011);
    let casino = casino_form(&mut e, CASINO_KIND, VTBL_CASINO, 0x0010_0012);
    let fake = casino_form(&mut e, CASINO_KIND, OTHER_VTABLE, 0x0010_0013);
    e.register_double(FORM_BY_ID, move |_, a| {
        [(0x0010_0010, chip), (0x0010_0011, other)]
            .iter()
            .find(|(id, _)| *id == a[0])
            .map_or(0, |&(_, form)| form)
            .into_ret()
    });
    refs(&mut e, &[casino, fake, chip, other]);
    let low =
        |e: &mut Engine, casino: u16| call(e, GET_CASINO_CHIP, &[r(casino)]).1.to_bits() as u32;
    assert_eq!(low(&mut e, 1), 0);
    assert_eq!(call(&mut e, SET_CASINO_CHIP, &[r(1), r(3)]).1, 1.0);
    assert_eq!(e.mem.u32(casino + CASINO_CURRENCY), 0x0010_0010);
    assert_eq!(low(&mut e, 1), 0x0010_0010);
    e.mem.set_u32(fake + CASINO_CURRENCY, 0x0010_0011);
    assert_eq!(low(&mut e, 2), 0x0010_0011);
    for (to, with) in [(1, 4), (2, 3)] {
        assert_eq!(call(&mut e, SET_CASINO_CHIP, &[r(to), r(with)]).1, 0.0);
    }
    assert_eq!(e.mem.u32(casino + CASINO_CURRENCY), 0x0010_0010);
    assert_eq!(e.mem.u32(fake + CASINO_CURRENCY), 0x0010_0011);
}
