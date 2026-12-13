//! Tests of `menus`' commands, called through their records on memory built in the test, the game
//! functions they call stood in.

use super::*;
use crate::systems::barber::{allows, HAIR, HEAD_PART};
use crate::systems::test_forms::{form, list, r, refs};
use crate::test_support::{int, line, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<Vec<u32>>>>;
/// Each console print's format and its double.
type Printed = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

/// `Interface::CreateRaceSexMenu`, `BaseExtraList::GetByType` (the player's leveled template:
/// none); the console's flag, singleton and print.
const CREATE_RACE_SEX_MENU: u32 = 0x0070_5870;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const CONSOLE_OUTPUT: u32 = 0x005e_23f0;
const CONSOLE_SINGLETON: u32 = 0x0071_b160;
const CONSOLE_PRINT: u32 = 0x0071_d0a0;
/// The stand-in of the player's `GetActorValueI`.
const GET_AV_FN: u32 = 0x0f20_0000;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(SHOW_BARBER_MENU_EX), "ShowBarberMenuEx");
    assert_eq!(name(GET_SLEEP_WAIT_MENU_STATE), "GetSleepWaitMenuState");
    assert_eq!(name(IS_MENU_PAUSED), "IsMenuPaused");
    assert_eq!(name(UPDATE_REPAIR_MENU), "UpdateRepairMenu");
}

/// An argument the reader refuses: a global by script reference 0 (none).
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// JohnnyGuitar installed, the pages the commands read mapped, the menus and the player unset,
/// and the race/sex menu's creation logged.
fn engine() -> (Engine, Log) {
    let (mut e, _) = crate::systems::test_forms::engine(true);
    for at in [PLAYER, SLEEP_WAIT_MENU, INTERFACE_MANAGER, REPAIR_MENU] {
        if !e.mem.is_mapped(at & !0xfff) {
            e.map(at & !0xfff, 0x1000);
        }
    }
    e.register(EXTRA_GET_BY_TYPE, |_, _| Ret::default());
    let menus = Rc::new(RefCell::new(Vec::new()));
    let log = menus.clone();
    e.register_double(CREATE_RACE_SEX_MENU, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (e, menus)
}

/// Calls the command with `preset` in the result: the result after it.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>], preset: f64) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// Console mode on: each print's format and its double.
fn console(e: &mut Engine) -> Printed {
    e.register(CONSOLE_OUTPUT, |_, _| 1u32.into_ret());
    let console = e.mem.alloc(0x10);
    e.register_double(CONSOLE_SINGLETON, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let log = printed.clone();
    e.register_double(CONSOLE_PRINT, move |e, a| {
        log.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// The player, its base with the hair of id `hair_id` and no head parts: the player.
fn player(e: &mut Engine, hair_id: u32) -> u32 {
    let player = e.mem.alloc(0x100);
    let base = e.mem.alloc(0x200);
    e.mem.set_u32(player + 0x20, base);
    let hair = form(e, 0x0104_9b9c, 0x0b, hair_id);
    e.mem.set_u32(base + 0x1b8, hair);
    let parts = list(e, &[]);
    e.mem.set_u32(base + 0x1dc, e.mem.u32(parts));
    e.mem.set_u32(PLAYER, player);
    player
}

/// A form list (its list embedded at +0x18) of `items`.
fn form_list(e: &mut Engine, items: &[u32]) -> u32 {
    let list_form = form(e, crate::commands::fn_ui::LIST_VTABLE, 0x55, 0x0004_0001);
    let first = list(e, items);
    e.mem.set_u32(list_form + 0x18, e.mem.u32(first));
    e.mem.set_u32(list_form + 0x1c, e.mem.u32(first + 4));
    list_form
}

/// ShowBarberMenuEx: the form list's hair and head part loaded, the flags' white lists holding
/// the player's hair, the barber menu (mode 2) opened; the result is left alone.
#[test]
fn the_barber_menu_takes_the_list_and_flags() {
    let (mut e, menus) = engine();
    player(&mut e, 0x0001_0003);
    let hair = form(&mut e, 0x0104_9b9c, 0x0b, 0x0001_0001);
    let part = form(&mut e, 0x0104_64b4, 0x56, 0x0002_0001);
    let list_form = form_list(&mut e, &[hair, 0, part]);
    refs(&mut e, &[list_form]);
    assert_eq!(run(&mut e, SHOW_BARBER_MENU_EX, &[int(1), r(1)], 9.0), 9.0);
    assert!(allows(&e, HAIR, 0x0001_0001));
    assert!(allows(&e, HAIR, 0x0001_0003));
    assert!(!allows(&e, HAIR, 0x0009_0009));
    assert!(!allows(&e, HEAD_PART, 0x0002_0001), "a black list");
    assert!(allows(&e, HEAD_PART, 0x0009_0009));
    assert_eq!(menus.borrow().as_slice(), &[vec![2]]);
}

/// ShowBarberMenuEx without the list, or with a form that is not a form list: nothing loaded, the
/// menu still opened with the flags. Without a player, or with a failed read, nothing at all.
#[test]
fn the_barber_menu_without_a_list_or_player() {
    let (mut e, menus) = engine();
    let hair = form(&mut e, 0x0104_9b9c, 0x0b, 0x0001_0001);
    refs(&mut e, &[hair]);
    assert_eq!(run(&mut e, SHOW_BARBER_MENU_EX, &[int(3)], 9.0), 9.0);
    assert!(menus.borrow().is_empty(), "no player");

    player(&mut e, 0x0001_0003);
    run(&mut e, SHOW_BARBER_MENU_EX, &[unreadable()], 9.0);
    assert!(menus.borrow().is_empty(), "a failed read");

    run(&mut e, SHOW_BARBER_MENU_EX, &[int(3), r(1)], 9.0);
    assert!(
        !allows(&e, HAIR, 0x0001_0001),
        "not a form list: not loaded"
    );
    assert!(allows(&e, HAIR, 0x0001_0003));
    run(&mut e, SHOW_BARBER_MENU_EX, &[int(2)], 9.0);
    assert!(allows(&e, HAIR, 0x0001_0001), "a black list");
    assert_eq!(menus.borrow().len(), 2);
}

/// GetSleepWaitMenuState: 0 without the menu (not echoed); with it, `isRest` + 1, echoed.
#[test]
fn the_sleep_wait_state_is_is_rest_plus_one() {
    let (mut e, _) = engine();
    let printed = console(&mut e);
    assert_eq!(run(&mut e, GET_SLEEP_WAIT_MENU_STATE, &[], 9.0), 0.0);
    assert!(printed.borrow().is_empty());
    let menu = e.mem.alloc(0x4c);
    e.mem.set_u32(SLEEP_WAIT_MENU, menu);
    assert_eq!(run(&mut e, GET_SLEEP_WAIT_MENU_STATE, &[], 9.0), 1.0);
    e.mem.set_u8(menu + IS_REST, 1);
    assert_eq!(run(&mut e, GET_SLEEP_WAIT_MENU_STATE, &[], 9.0), 2.0);
    let text = b"GetSleepWaitMenuState >> %.f".to_vec();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(text.clone(), 1.0), (text, 2.0)]
    );
}

/// IsMenuPaused: for menu id 0 (or none), 1 outside game mode and 0 in it; 1 for any other id,
/// without an interface manager, and after a failed read. The condition answers the same.
#[test]
fn a_menu_pauses_outside_game_mode() {
    let (mut e, _) = engine();
    let interface = e.mem.alloc(0x200);
    e.mem.set_u32(INTERFACE_MANAGER, interface);
    e.mem.set_u32(interface + CURRENT_MODE, 1);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[], 9.0), 0.0);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[int(0)], 9.0), 0.0);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[int(1003)], 9.0), 1.0);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[unreadable()], 9.0), 1.0);
    e.mem.set_f64(RESULT, 9.0);
    is_menu_paused_eval(&mut e, &[0, 0, 0, RESULT]);
    assert_eq!(e.mem.f64(RESULT), 0.0);
    is_menu_paused_eval(&mut e, &[0, 1003, 0, RESULT]);
    assert_eq!(e.mem.f64(RESULT), 1.0);

    e.mem.set_u32(interface + CURRENT_MODE, 2);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[int(0)], 9.0), 1.0);
    e.mem.set_f64(RESULT, 9.0);
    is_menu_paused_eval(&mut e, &[0, 0, 0, RESULT]);
    assert_eq!(e.mem.f64(RESULT), 1.0);

    e.mem.set_u32(INTERFACE_MANAGER, 0);
    assert_eq!(run(&mut e, IS_MENU_PAUSED, &[int(0)], 9.0), 1.0);
}

/// The repair menu's stand-ins: each item's health (as a percentage) is the `float` at +0x20 of
/// its block, the player's Repair skill 50, `GetRepairedCondition` the skill plus the two healths
/// (its words logged, with the out word's value), `SetFloat` logged.
struct Repair {
    conditions: Log,
    set: Log,
}

fn repair_stand_ins(e: &mut Engine) -> Repair {
    e.register_double(GET_ITEM_HEALTH, |e, a| {
        assert_eq!(a[1], 1, "as a percentage");
        e.mem.f32(a[0] + 0x20).into_ret()
    });
    e.register_double(GET_AV_FN, |_, a| {
        assert_eq!(a[1], AV_REPAIR);
        50u32.into_ret()
    });
    let conditions: Log = Rc::new(RefCell::new(Vec::new()));
    let log = conditions.clone();
    e.register_double(GET_REPAIRED_CONDITION, move |e, a| {
        log.borrow_mut()
            .push(vec![a[0], a[1], a[2], e.mem.u32(a[3])]);
        let sum = a[0] as f64 + f64::from(f32::from_bits(a[1])) + f64::from(f32::from_bits(a[2]));
        sum.into_ret()
    });
    let set: Log = Rc::new(RefCell::new(Vec::new()));
    let log = set.clone();
    e.register_double(TILE_SET_FLOAT, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    Repair { conditions, set }
}

/// The player with an actor value owner whose `GetActorValueI` is the stand-in.
fn repair_player(e: &mut Engine) {
    let player = e.mem.alloc(0x100);
    let owner_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(owner_vtable + GET_ACTOR_VALUE_I, GET_AV_FN);
    e.mem.set_u32(player + AV_OWNER, owner_vtable);
    e.mem.set_u32(PLAYER, player);
}

/// An `ItemChange` of health `health`.
fn item(e: &mut Engine, health: f32) -> u32 {
    let item = e.mem.alloc(0x40);
    e.mem.set_f32(item + 0x20, health);
    item
}

/// A `ListBoxItem` of `tile` and `object`.
fn list_item(e: &mut Engine, tile: u32, object: u32) -> u32 {
    let entry = e.mem.alloc(0x10);
    e.mem.set_u32(entry + LIST_ITEM_TILE, tile);
    e.mem.set_u32(entry + LIST_ITEM_OBJECT, object);
    entry
}

/// UpdateRepairMenu: each repair item with a tile and an item (the first node the menu's own, a
/// null entry and an entry without a tile passed) has its tile's `user0` set to the repaired
/// condition over 100 (propagated); the result 1.
#[test]
fn the_repair_list_takes_its_conditions() {
    let (mut e, _) = engine();
    let calls = repair_stand_ins(&mut e);
    repair_player(&mut e);
    let menu = e.mem.alloc(0x100);
    e.mem.set_u32(REPAIR_MENU, menu);
    let target = item(&mut e, 40.0);
    e.mem.set_u32(REPAIR_TARGET, target);
    let (tile_a, tile_c) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
    let a = item(&mut e, 25.0);
    let c = item(&mut e, 70.0);
    let first = list_item(&mut e, tile_a, a);
    let no_tile = list_item(&mut e, 0, c);
    let last = list_item(&mut e, tile_c, c);
    e.mem.set_u32(menu + REPAIR_ITEMS, first);
    let nodes = list(&mut e, &[0, no_tile, last]);
    e.mem.set_u32(menu + REPAIR_ITEMS + 4, nodes);

    assert_eq!(run(&mut e, UPDATE_REPAIR_MENU, &[], 9.0), 1.0);
    let bits = |v: f32| v.to_bits();
    assert_eq!(
        calls.conditions.borrow().as_slice(),
        &[
            vec![50, bits(40.0), bits(25.0), u32::MAX],
            vec![50, bits(40.0), bits(70.0), u32::MAX],
        ]
    );
    assert_eq!(
        calls.set.borrow().as_slice(),
        &[
            vec![tile_a, 0x1004, bits(1.15), 1],
            vec![tile_c, 0x1004, bits(1.6), 1],
        ]
    );
}

/// UpdateRepairMenu without the menu or the item it repairs: the result 0, nothing set. Without a
/// player the tiles are left alone and the result is 1.
#[test]
fn no_repair_menu_or_target_is_0() {
    let (mut e, _) = engine();
    let calls = repair_stand_ins(&mut e);
    assert_eq!(run(&mut e, UPDATE_REPAIR_MENU, &[], 9.0), 0.0);
    let menu = e.mem.alloc(0x100);
    e.mem.set_u32(REPAIR_MENU, menu);
    assert_eq!(run(&mut e, UPDATE_REPAIR_MENU, &[], 9.0), 0.0);
    let target = item(&mut e, 40.0);
    e.mem.set_u32(REPAIR_TARGET, target);
    let tile = e.mem.alloc(0x40);
    let a = item(&mut e, 25.0);
    let entry = list_item(&mut e, tile, a);
    e.mem.set_u32(menu + REPAIR_ITEMS, entry);
    assert_eq!(run(&mut e, UPDATE_REPAIR_MENU, &[], 9.0), 1.0);
    assert!(calls.set.borrow().is_empty());
}
