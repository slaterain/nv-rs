//! Tests of `fn_terminal::menu_items`' commands, called through their records, on terminals and
//! menu items built in the test's memory (`BGSTerminal`'s menu items at +0x98; an item's texts at
//! +0 and +8, note +0x6C, submenu +0x70, flags +0x74).

use super::*;
use crate::systems::test_forms::{engine, form, r, refs, text};
use crate::test_support::{call, int, s, RESULT};
use nvse::vars;
use std::cell::RefCell;
use std::rc::Rc;

/// A terminal of form id `id` holding `items` in order.
fn terminal(e: &mut Engine, id: u32, items: &[u32]) -> u32 {
    let t = form(e, VTBL_TERMINAL, 0x17, id);
    let mut node = t + 0x98;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    t
}

/// An empty menu item.
fn item(e: &mut Engine) -> u32 {
    e.mem.alloc(0x78)
}

/// A `BSString` at `at` holding `value`.
fn put_string(e: &mut Engine, at: u32, value: &[u8]) {
    let block = e.mem.alloc(value.len() as u32 + 1);
    e.mem.write(block, value);
    e.mem.set_u32(at, block);
    e.mem.set_u16(at + 4, value.len() as u16);
}

/// The items of the terminal's list, node by node.
fn items(e: &Engine, terminal: u32) -> Vec<u32> {
    crate::systems::list_items(e, terminal + 0x98)
}

/// The constructor's and destructor's stand-ins: the items each was called on.
type Calls = Rc<RefCell<Vec<u32>>>;

fn lifetimes(e: &mut Engine) -> (Calls, Calls) {
    let (built, destroyed) = (Calls::default(), Calls::default());
    let log = built.clone();
    e.register_double(0x0050_0960, move |_, a| {
        log.borrow_mut().push(a[0]);
        a[0].into_ret()
    });
    let log = destroyed.clone();
    e.register_double(0x0050_10f0, move |_, a| {
        log.borrow_mut().push(a[0]);
        Ret::default()
    });
    (built, destroyed)
}

/// The console on: each print's format and its first `count` words.
type Printed = Rc<RefCell<Vec<(Vec<u8>, Vec<u32>)>>>;

fn console(e: &mut Engine, count: u32) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Printed::default();
    let log = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = (0..count).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        log.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The two words of a double.
fn words_of(value: f64) -> [u32; 2] {
    nvse::commands::double_words(value)
}

/// Each opcode is its `fn_terminal` slot's.
#[test]
fn terminal_menu_opcodes_are_their_slots() {
    for (opcode, name) in [
        (ADD_TERMINAL_MENU_ITEM, "AddTerminalMenuItem"),
        (GET_TERMINAL_MENU_ITEM_TEXT, "GetTerminalMenuItemText"),
        (SET_TERMINAL_MENU_ITEM_TEXT, "SetTerminalMenuItemText"),
        (GET_TERMINAL_MENU_ITEM_NOTE, "GetTerminalMenuItemNote"),
        (SET_TERMINAL_MENU_ITEM_NOTE, "SetTerminalMenuItemNote"),
        (GET_TERMINAL_MENU_ITEM_SUBMENU, "GetTerminalMenuItemSubmenu"),
        (SET_TERMINAL_MENU_ITEM_SUBMENU, "SetTerminalMenuItemSubmenu"),
        (GET_TERMINAL_MENU_ITEM_COUNT, "GetTerminalMenuItemCount"),
        (REMOVE_TERMINAL_MENU_ITEM, "RemoveTerminalMenuItem"),
        (GET_TERMINAL_MENU_ITEM_FLAGS, "GetTerminalMenuItemFlags"),
        (SET_TERMINAL_MENU_ITEM_FLAGS, "SetTerminalMenuItemFlags"),
        (REFRESH_TERMINAL_MENU, "RefreshTerminalMenu"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_terminal"));
    }
}

/// AddTerminalMenuItem: a 0x78-byte item from the game's heap, constructed, into the empty list's
/// head node, then into new nodes at the end; GetTerminalMenuItemCount counts them and echoes the
/// count. A form that is not a terminal: the result 0, nothing built, no echo.
#[test]
fn items_are_added_and_counted() {
    let (mut e, _) = engine(true);
    let (built, _) = lifetimes(&mut e);
    let t = terminal(&mut e, 0x0100_0001, &[]);
    let note = form(&mut e, VTBL_NOTE, 0x31, 0x0100_0002);
    refs(&mut e, &[t, note]);
    let printed = console(&mut e, 2);

    assert_eq!(call(&mut e, GET_TERMINAL_MENU_ITEM_COUNT, &[r(1)]).1, 0.0);
    assert_eq!(call(&mut e, ADD_TERMINAL_MENU_ITEM, &[r(1)]), (1, 1.0));
    assert_eq!(call(&mut e, ADD_TERMINAL_MENU_ITEM, &[r(1)]), (1, 1.0));
    assert_eq!(items(&e, t), *built.borrow());
    assert_eq!(built.borrow().len(), 2);
    assert_eq!(call(&mut e, GET_TERMINAL_MENU_ITEM_COUNT, &[r(1)]).1, 2.0);

    assert_eq!(call(&mut e, ADD_TERMINAL_MENU_ITEM, &[r(2)]).1, 0.0);
    assert_eq!(call(&mut e, GET_TERMINAL_MENU_ITEM_COUNT, &[r(2)]).1, 0.0);
    assert_eq!(built.borrow().len(), 2);
    let counts: Vec<_> = printed
        .borrow()
        .iter()
        .map(|(format, words)| (format.clone(), words.clone()))
        .collect();
    let format = b"GetTerminalMenuItemCount >> %.f".to_vec();
    assert_eq!(
        counts,
        vec![
            (format.clone(), words_of(0.0).to_vec()),
            (format, words_of(2.0).to_vec())
        ]
    );
}

/// RemoveTerminalMenuItem: the item is destroyed and freed and its node leaves the list (the head
/// node taking its next's item). An index out of range, -2 or a form that is not a terminal: the
/// result 0, nothing destroyed.
#[test]
fn items_are_destroyed_unlinked_and_freed() {
    let (mut e, freed) = engine(true);
    let (_, destroyed) = lifetimes(&mut e);
    let all: Vec<u32> = (0..4).map(|_| item(&mut e)).collect();
    let t = terminal(&mut e, 0x0100_0001, &all);
    refs(&mut e, &[t]);

    for index in [4, -1, -2] {
        assert_eq!(
            call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(index)]).1,
            0.0
        );
    }
    assert!(destroyed.borrow().is_empty());
    assert!(freed.borrow().is_empty());

    let third_node = e.mem.u32(e.mem.u32(t + 0x98 + 4) + 4);
    assert_eq!(
        call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(2)]),
        (1, 1.0)
    );
    assert_eq!(items(&e, t), [all[0], all[1], all[3]]);
    assert_eq!(*freed.borrow(), [third_node, all[2]]);

    let second_node = e.mem.u32(t + 0x98 + 4);
    assert_eq!(
        call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(0)]).1,
        1.0
    );
    assert_eq!(items(&e, t), [all[1], all[3]]);
    assert_eq!(freed.borrow()[2..], [second_node, all[0]]);

    call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(1)]);
    call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(0)]);
    assert!(items(&e, t).is_empty());
    assert_eq!(e.mem.u32(t + 0x98), 0);
    assert_eq!(*destroyed.borrow(), [all[2], all[0], all[3], all[1]]);
    assert_eq!(
        call(&mut e, REMOVE_TERMINAL_MENU_ITEM, &[r(1), int(0)]).1,
        0.0
    );
}

/// SetTerminalMenuItemText: text 1 or 2 goes through `BSStringT::Set` (`004037F0`) on the item's
/// string with a capacity of 0. A text number of 0 or 3, an item that is not there or a form that
/// is not a terminal: the result 0 and no call.
#[test]
fn item_texts_are_set_through_the_game() {
    let (mut e, _) = engine(true);
    let set = Rc::new(RefCell::new(Vec::new()));
    let log = set.clone();
    e.register_double(0x0040_37f0, move |e, a| {
        log.borrow_mut().push((a[0], text(e, a[1]), a[2]));
        Ret::default()
    });
    let (first, second) = (item(&mut e), item(&mut e));
    let t = terminal(&mut e, 0x0100_0001, &[first, second]);
    let note = form(&mut e, VTBL_NOTE, 0x31, 0x0100_0002);
    refs(&mut e, &[t, note]);

    for (which, index) in [(1, 1), (2, 0), (1, -2)] {
        assert_eq!(
            call(
                &mut e,
                SET_TERMINAL_MENU_ITEM_TEXT,
                &[r(1), int(which), int(index), s(b"Open door")]
            ),
            (1, 1.0)
        );
    }
    assert_eq!(
        *set.borrow(),
        [
            (second, b"Open door".to_vec(), 0),
            (first + 8, b"Open door".to_vec(), 0),
            (second, b"Open door".to_vec(), 0),
        ]
    );
    for (who, which, index) in [(1, 0, 0), (1, 3, 0), (1, 1, 2), (1, 2, -1), (2, 1, 0)] {
        assert_eq!(
            call(
                &mut e,
                SET_TERMINAL_MENU_ITEM_TEXT,
                &[r(who), int(which), int(index), s(b"x")]
            )
            .1,
            0.0
        );
    }
    assert_eq!(set.borrow().len(), 3);
}

/// GetTerminalMenuItemText: the item's text or result text as the string result with its echo, ""
/// for a string without text; a text number above 2 assigns "" and echoes a null pointer. An item
/// that is not there, a text number of 0 or a form that is not a terminal: nothing assigned, no
/// echo.
#[test]
fn item_texts_are_read_and_echoed() {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(0x0101_1584) {
        e.map(0x0101_1000, 0x1000);
    }
    let entry = item(&mut e);
    put_string(&mut e, entry, b"Unlock");
    let t = terminal(&mut e, 0x0100_0001, &[entry]);
    let note = form(&mut e, VTBL_NOTE, 0x31, 0x0100_0002);
    refs(&mut e, &[t, note]);
    let printed = console(&mut e, 1);
    let read = |e: &mut Engine, which: i32| {
        let args = [r(1), int(which), int(0)];
        let id = call(e, GET_TERMINAL_MENU_ITEM_TEXT, &args).1 as u32;
        vars::string(e, id).map(|s| s.to_vec())
    };

    assert_eq!(read(&mut e, 1).unwrap(), b"Unlock");
    assert_eq!(read(&mut e, 2).unwrap(), b"");
    put_string(&mut e, entry + 8, b"Done");
    assert_eq!(read(&mut e, 2).unwrap(), b"Done");
    assert_eq!(read(&mut e, 3).unwrap(), b"");
    let echoed: Vec<u32> = printed.borrow().iter().map(|p| p.1[0]).collect();
    assert_eq!(
        echoed,
        [e.mem.u32(entry), EMPTY_TEXT, e.mem.u32(entry + 8), 0]
    );
    assert!(printed
        .borrow()
        .iter()
        .all(|p| p.0 == b"GetTerminalMenuItemText >> %s"));

    for (who, which, index) in [(1, 1, 1), (1, 0, 0), (2, 1, 0)] {
        let args = [r(who), int(which), int(index)];
        assert_eq!(call(&mut e, GET_TERMINAL_MENU_ITEM_TEXT, &args), (1, 0.0));
    }
    assert_eq!(printed.borrow().len(), 4);
}

/// The note and submenu: set to a form of its class (+0x6C a note, +0x70 a terminal) and answered
/// as its form id. Another class, no item or a form that is not a terminal: the setter's result 0
/// and nothing written; no form there: 0.
#[test]
fn item_note_and_submenu_are_set_and_read() {
    let (mut e, _) = engine(true);
    let entry = item(&mut e);
    let t = terminal(&mut e, 0x0100_0001, &[entry]);
    let note = form(&mut e, VTBL_NOTE, 0x31, 0x0100_0abc);
    let sub = terminal(&mut e, 0x0100_0def, &[]);
    refs(&mut e, &[t, note, sub]);

    for (get, set, field, good, bad, value, id) in [
        (
            GET_TERMINAL_MENU_ITEM_NOTE,
            SET_TERMINAL_MENU_ITEM_NOTE,
            0x6c,
            2,
            3,
            note,
            0x0100_0abc,
        ),
        (
            GET_TERMINAL_MENU_ITEM_SUBMENU,
            SET_TERMINAL_MENU_ITEM_SUBMENU,
            0x70,
            3,
            2,
            sub,
            0x0100_0def,
        ),
    ] {
        call(&mut e, get, &[r(1), int(0)]);
        assert_eq!(e.mem.u32(RESULT), 0);
        for args in [
            [r(1), int(0), r(bad)],
            [r(1), int(1), r(good)],
            [r(2), int(0), r(good)],
        ] {
            assert_eq!(call(&mut e, set, &args).1, 0.0);
        }
        assert_eq!(e.mem.u32(entry + field), 0);
        assert_eq!(call(&mut e, set, &[r(1), int(0), r(good)]), (1, 1.0));
        assert_eq!(e.mem.u32(entry + field), value);
        call(&mut e, get, &[r(1), int(0)]);
        assert_eq!(e.mem.u32(RESULT), id);
        call(&mut e, get, &[r(1), int(1)]);
        assert_eq!(e.mem.u32(RESULT), 0);
        call(&mut e, get, &[r(2), int(0)]);
        assert_eq!(e.mem.u32(RESULT), 0);
    }
}

/// The flags byte (+0x74): set to the integer's low byte and answered with its echo (the index,
/// then the flags). No item or a form that is not a terminal: the result 0, no echo.
#[test]
fn item_flags_are_set_read_and_echoed() {
    let (mut e, _) = engine(true);
    let (first, second) = (item(&mut e), item(&mut e));
    let t = terminal(&mut e, 0x0100_0001, &[first, second]);
    let note = form(&mut e, VTBL_NOTE, 0x31, 0x0100_0002);
    refs(&mut e, &[t, note]);
    let printed = console(&mut e, 3);

    assert_eq!(
        call(
            &mut e,
            SET_TERMINAL_MENU_ITEM_FLAGS,
            &[r(1), int(1), int(0x103)]
        ),
        (1, 1.0)
    );
    assert_eq!(e.mem.u8(second + 0x74), 3);
    assert_eq!(e.mem.u8(first + 0x74), 0);
    assert_eq!(
        call(&mut e, GET_TERMINAL_MENU_ITEM_FLAGS, &[r(1), int(1)]).1,
        3.0
    );
    for (who, index) in [(1, 2), (2, 0)] {
        assert_eq!(
            call(
                &mut e,
                SET_TERMINAL_MENU_ITEM_FLAGS,
                &[r(who), int(index), int(1)]
            )
            .1,
            0.0
        );
        assert_eq!(
            call(&mut e, GET_TERMINAL_MENU_ITEM_FLAGS, &[r(who), int(index)]).1,
            0.0
        );
    }
    let [low, high] = words_of(3.0);
    assert_eq!(
        *printed.borrow(),
        [(
            b"GetTerminalMenuItemFlags %d >> %.f".to_vec(),
            vec![1, low, high]
        )]
    );
}

/// RefreshTerminalMenu: the open menu (`*011D9334`) shows its terminal again, not pushed
/// (`007586E0` with 0), the result 1; with no menu, no call and the result 0.
#[test]
fn the_open_terminal_menu_is_drawn_again() {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(0x011d_9334) {
        e.map(0x011d_9000, 0x1000);
    }
    let shown = Rc::new(RefCell::new(Vec::new()));
    let log = shown.clone();
    e.register_double(0x0075_86e0, move |_, a| {
        log.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    assert_eq!(call(&mut e, REFRESH_TERMINAL_MENU, &[]), (1, 0.0));
    assert!(shown.borrow().is_empty());
    let menu = e.mem.alloc(0x100);
    e.mem.set_u32(0x011d_9334, menu);
    assert_eq!(call(&mut e, REFRESH_TERMINAL_MENU, &[]), (1, 1.0));
    assert_eq!(*shown.borrow(), [(menu, 0)]);
}
