//! Tests of `fn_items`' commands, called through their records (and their condition evals), on
//! forms built in the test's memory ([`crate::game::fixtures`]), and of the hotkey icon hook's
//! seams.

use super::*;
use crate::game::fixtures::{self, form, process, reference, ALCH, ARMO, SOUN, WEAP};
use crate::test_support::*;
use std::cell::RefCell;

fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    fixtures::install(&mut e);
    e
}

/// A weapon of `kind`.
fn weapon(e: &mut Engine, kind: u8, id: u32) -> u32 {
    let w = form(e, WEAP, id);
    e.mem.set_u8(w + WEAPON_TYPE, kind);
    w
}

/// The form id in a form result's low word.
fn form_result(r: f64) -> u32 {
    r.to_bits() as u32
}

/// Each opcode is its `SO_fn_Items` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_EQUIPPED_WEAPON_TYPE, "GetEquippedWeaponType"),
        (GET_INGESTIBLE_CONSUME_SOUND, "GetIngestibleConsumeSound"),
        (GET_ITEM_CAN_HAVE_HEALTH, "GetItemCanHaveHealth"),
        (GET_EQUIPPED_WEAPON, "GetEquippedWeapon"),
        (SET_ITEM_HOTKEY_ICON_PATH, "SetItemHotkeyIconPath"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "SO_fn_Items"));
    }
}

/// GetEquippedWeaponType: the equipped weapon's type; no weapon, no process, not an actor or no
/// reference: 0. The eval answers the same.
#[test]
fn equipped_weapon_type() {
    let mut e = engine();
    let base = form(&mut e, 0x2a, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    let w = weapon(&mut e, 7, 0x0001_0001);
    process(&mut e, actor, w, false);
    assert_eq!(call_on(&mut e, GET_EQUIPPED_WEAPON_TYPE, actor, &[]), (1, 7.0));
    assert_eq!(eval(&mut e, GET_EQUIPPED_WEAPON_TYPE, actor, 0, 0), 7.0);
    process(&mut e, actor, 0, false);
    assert_eq!(eval(&mut e, GET_EQUIPPED_WEAPON_TYPE, actor, 0, 0), 0.0);
    e.mem.set_u32(actor + crate::game::BASE_PROCESS, 0);
    assert_eq!(eval(&mut e, GET_EQUIPPED_WEAPON_TYPE, actor, 0, 0), 0.0);
    let thing = reference(&mut e, w, false, 0x0003_0002);
    assert_eq!(call_on(&mut e, GET_EQUIPPED_WEAPON_TYPE, thing, &[]), (1, 0.0));
    assert_eq!(eval(&mut e, GET_EQUIPPED_WEAPON_TYPE, 0, 0, 0), 0.0);
}

/// GetIngestibleConsumeSound: the sound's id, of the ingestible given (a reference's base too) or
/// the calling reference's base; no sound, not an ingestible or nothing: 0.
#[test]
fn ingestible_consume_sound() {
    let mut e = engine();
    let sound = form(&mut e, SOUN, 0x0005_0001);
    let drink = form(&mut e, ALCH, 0x0001_0001);
    e.mem.set_u32(drink + CONSUME_SOUND, sound);
    let held = reference(&mut e, drink, false, 0x0003_0001);
    script_ref(&mut e, 1, drink);
    script_ref(&mut e, 2, held);
    let (ok, r) = call(&mut e, GET_INGESTIBLE_CONSUME_SOUND, &[form_arg(1)]);
    assert_eq!((ok, form_result(r)), (1, 0x0005_0001));
    let (_, r) = call(&mut e, GET_INGESTIBLE_CONSUME_SOUND, &[form_arg(2)]);
    assert_eq!(form_result(r), 0x0005_0001);
    let (_, r) = call_on(&mut e, GET_INGESTIBLE_CONSUME_SOUND, held, &[]);
    assert_eq!(form_result(r), 0x0005_0001);
    assert_eq!(call(&mut e, GET_INGESTIBLE_CONSUME_SOUND, &[]), (1, 0.0));
    let w = weapon(&mut e, 3, 0x0001_0002);
    script_ref(&mut e, 3, w);
    assert_eq!(
        call(&mut e, GET_INGESTIBLE_CONSUME_SOUND, &[form_arg(3)]),
        (1, 0.0)
    );
    e.mem.set_u32(drink + CONSUME_SOUND, 0);
    assert_eq!(
        call(&mut e, GET_INGESTIBLE_CONSUME_SOUND, &[form_arg(1)]),
        (1, 0.0)
    );
}

/// GetEquippedWeapon: the equipped weapon's id, the fists' without one; no reference, not an
/// actor, or no fists either: the result as it was.
#[test]
fn equipped_weapon_or_the_fists() {
    let mut e = engine();
    let base = form(&mut e, 0x2a, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    let w = weapon(&mut e, 3, 0x0001_0001);
    process(&mut e, actor, w, false);
    let (ok, r) = call_on(&mut e, GET_EQUIPPED_WEAPON, actor, &[]);
    assert_eq!((ok, form_result(r)), (1, 0x0001_0001));
    process(&mut e, actor, 0, false);
    assert_eq!(call_on(&mut e, GET_EQUIPPED_WEAPON, actor, &[]), (1, 0.0));
    let fists = weapon(&mut e, 0, 0x0000_01f4);
    e.mem.set_u32(FISTS_WEAPON, fists);
    let (_, r) = call_on(&mut e, GET_EQUIPPED_WEAPON, actor, &[]);
    assert_eq!(form_result(r), 0x1f4);
    let thing = reference(&mut e, w, false, 0x0003_0002);
    assert_eq!(call_on(&mut e, GET_EQUIPPED_WEAPON, thing, &[]), (1, 0.0));
    assert_eq!(call(&mut e, GET_EQUIPPED_WEAPON, &[]), (1, 0.0));
}

thread_local! {
    static FREED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// [`engine`] with the game's heap (its frees recorded), the form lookup by id answering the id
/// as the form's address, and `toupper`.
fn hotkey_engine() -> Engine {
    FREED.with(|f| f.borrow_mut().clear());
    let mut e = engine();
    e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(HEAP_FREE, |e, a| {
        FREED.with(|f| f.borrow_mut().push(a[1]));
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register(0x0048_39c0, |_, a| a[0].into_ret());
    e.register(0x00ec_a7f4, |_, a| {
        u32::from((a[0] as u8).to_ascii_uppercase()).into_ret()
    });
    e
}

/// A form whose id is its address (as the lookup above answers).
fn addressed(e: &mut Engine, kind: u8) -> u32 {
    let f = form(e, kind, 0);
    e.mem.set_u32(f + crate::game::FORM_ID, f);
    f
}

/// Expression tokens: a text (`S`) and a script reference (`R`).
fn text(t: &[u8]) -> Vec<u8> {
    let mut b = vec![b'S'];
    b.extend_from_slice(&(t.len() as u16).to_le_bytes());
    b.extend_from_slice(t);
    b
}
fn reff(index: u16) -> Vec<u8> {
    let mut b = vec![b'R'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// An expression-format call: the count byte, then each argument's length and token; the
/// handler's `al` and the result.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut bytes = vec![args.len() as u8];
    for t in args {
        bytes.extend_from_slice(&(t.len() as u16 + 2).to_le_bytes());
        bytes.extend_from_slice(t);
    }
    e.mem.set_u16(DATA, opcode as u16);
    e.mem.set_u16(DATA + 2, bytes.len() as u16);
    e.mem.write(DATA + 4, &bytes);
    e.mem.set_u32(OFFSET, 4);
    e.mem.set_f64(RESULT, 0.0);
    let record = nvse::table::record_of(e, opcode);
    let (params, execute) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    let words = [params, DATA, 0, 0, SCRIPT, LIST, RESULT, OFFSET];
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An inventory entry of `item` (its item at +8), as the hotkey wheel's icon call takes it.
fn entry(e: &mut Engine, item: u32) -> u32 {
    let at = e.mem.alloc(0x10);
    e.mem.set_u32(at + ENTRY_ITEM, item);
    at
}

/// SetItemHotkeyIconPath: an item's path (to its first zero byte) is what both of the hotkey
/// wheel's seams answer for an entry of it, a new path replacing (and freeing) the old, an empty
/// one removing it; a form that is no item, or one argument, sets nothing; the result is not
/// written.
#[test]
fn hotkey_icon_paths_answer_the_wheel() {
    let mut e = hotkey_engine();
    let item = addressed(&mut e, WEAP);
    let other = addressed(&mut e, ARMO);
    let sound = addressed(&mut e, SOUN);
    script_ref(&mut e, 1, item);
    script_ref(&mut e, 2, sound);
    let of_item = entry(&mut e, item);
    let of_other = entry(&mut e, other);
    let empty = entry(&mut e, 0);
    for site in [0x0077_dce0, 0x0077_dfd4] {
        assert_eq!(e.site(site, &[of_item, 0]), None, "nothing set");
    }

    assert_eq!(
        run(&mut e, SET_ITEM_HOTKEY_ICON_PATH, &[reff(1), text(b"a\\b.dds")]),
        (1, 0.0)
    );
    let first = e.ext::<ShowOff>().hotkey_icons[&item];
    for site in [0x0077_dce0, 0x0077_dfd4] {
        assert_eq!(e.site(site, &[of_item, 0]), Some(first));
        assert_eq!(e.site(site, &[of_other, 0]), None);
        assert_eq!(e.site(site, &[empty, 0]), None);
    }
    assert_eq!(e.mem.cstr(first), b"a\\b.dds");

    run(&mut e, SET_ITEM_HOTKEY_ICON_PATH, &[reff(1), text(b"c.dds\0d")]);
    let second = e.ext::<ShowOff>().hotkey_icons[&item];
    assert_eq!(e.mem.cstr(second), b"c.dds");
    assert_eq!(FREED.with(|f| f.take()), vec![first]);

    run(&mut e, SET_ITEM_HOTKEY_ICON_PATH, &[reff(2), text(b"x.dds")]);
    run(&mut e, SET_ITEM_HOTKEY_ICON_PATH, &[reff(1)]);
    assert_eq!(e.ext::<ShowOff>().hotkey_icons.len(), 1);
    assert_eq!(e.site(0x0077_dce0, &[of_item, 0]), Some(second));

    run(&mut e, SET_ITEM_HOTKEY_ICON_PATH, &[reff(1), text(b"")]);
    assert!(e.ext::<ShowOff>().hotkey_icons.is_empty());
    assert_eq!(FREED.with(|f| f.take()), vec![second]);
    assert_eq!(e.site(0x0077_dfd4, &[of_item, 0]), None);
}

/// GetItemCanHaveHealth: a weapon or an armour (items with health data) 1, another item (an
/// ingestible) or a form that is no item 0; a reference counts as its base form, and without a
/// form the calling reference's base form is asked. The execute answers the same.
#[test]
fn items_with_health_data() {
    let mut e = engine();
    let gun = form(&mut e, WEAP, 0x0001_0001);
    let suit = form(&mut e, ARMO, 0x0001_0002);
    let drink = form(&mut e, ALCH, 0x0001_0003);
    let sound = form(&mut e, SOUN, 0x0001_0004);
    for (item, health) in [(gun, 1.0), (suit, 1.0), (drink, 0.0), (sound, 0.0)] {
        assert_eq!(eval(&mut e, GET_ITEM_CAN_HAVE_HEALTH, 0, item, 0), health);
        let placed = reference(&mut e, item, false, 0x0003_0001);
        assert_eq!(eval(&mut e, GET_ITEM_CAN_HAVE_HEALTH, 0, placed, 0), health);
        assert_eq!(eval(&mut e, GET_ITEM_CAN_HAVE_HEALTH, placed, 0, 0), health);
        script_ref(&mut e, 1, item);
        assert_eq!(
            call(&mut e, GET_ITEM_CAN_HAVE_HEALTH, &[form_arg(1)]),
            (1, health)
        );
    }
    assert_eq!(eval(&mut e, GET_ITEM_CAN_HAVE_HEALTH, 0, 0, 0), 0.0);
    assert_eq!(call(&mut e, GET_ITEM_CAN_HAVE_HEALTH, &[]), (1, 0.0));
}
