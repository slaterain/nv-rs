//! Tests of `fn_mediaset::acoustic_space`'s commands, called through their records, on cells
//! built in the test's memory; the extra data lookup and the game's setter are stand-ins.

use super::super::test_console::capture;
use super::*;
use crate::commands::fn_form::sounds_music::VTBL_EXPLOSION;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

const SPACE_ID: u32 = 0x0100_0777;

/// A form of the vtable, script reference `index` set to it.
fn new_ref(e: &mut Engine, index: u16, vtable: u32) -> u32 {
    let form = e.mem.alloc(0x100);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, 0x100 + u32::from(index));
    script_ref(e, index, form);
    form
}

/// Each opcode is its `fn_mediaset` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_ACOUSTIC_SPACE, "GetAcousticSpace"),
        (SET_ACOUSTIC_SPACE, "SetAcousticSpace"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_mediaset"));
    }
}

/// GetAcousticSpace: the space of the cell's `ExtraCellAcousticSpace` (type 0x81 of the list at
/// +0x28), 0 without one, echoed `GetAcousticSpace  >> 0x%lx`; not a cell: 0, no echo.
#[test]
fn the_acoustic_space_is_read() {
    let mut e = engine(true);
    let printed = capture(&mut e, true);
    let cell = new_ref(&mut e, 1, VTBL_CELL);
    new_ref(&mut e, 2, VTBL_EXPLOSION);
    let space = e.mem.alloc(0x54);
    e.mem.set_u32(space + 0xc, SPACE_ID);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + 0xc, space);
    let held = Rc::new(RefCell::new(0u32));
    let h = held.clone();
    e.register_double(EXTRA_GET_BY_TYPE, move |_, a| {
        assert_eq!((a[0], a[1]), (cell + 0x28, 0x81));
        h.borrow().into_ret()
    });

    call(&mut e, GET_ACOUSTIC_SPACE, &[form_arg(1)]);
    assert_eq!(e.mem.u32(RESULT), 0);
    *held.borrow_mut() = extra;
    call(&mut e, GET_ACOUSTIC_SPACE, &[form_arg(1)]);
    assert_eq!(e.mem.u32(RESULT), SPACE_ID);
    let format = "GetAcousticSpace  >> 0x%lx".to_string();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(format.clone(), vec![0]), (format, vec![SPACE_ID])]
    );
    assert_eq!(call(&mut e, GET_ACOUSTIC_SPACE, &[form_arg(2)]).1, 0.0);
    assert_eq!(printed.borrow().len(), 2, "no echo");
}

/// SetAcousticSpace: a cell alone has its space removed through the game's setter (`0041C090`
/// with none); a line that gives a space does nothing (JohnnyGuitar writes through null there);
/// a form that is not a cell is echoed. The result is always 0.
#[test]
fn the_acoustic_space_is_removed() {
    let mut e = engine(true);
    let printed = capture(&mut e, true);
    let cell = new_ref(&mut e, 1, VTBL_CELL);
    new_ref(&mut e, 2, VTBL_EXPLOSION);
    new_ref(&mut e, 3, 0x0103_20fc);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(SET_EXTRA_ACOUSTIC_SPACE, move |_, a| {
        log.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });

    let args = [form_arg(1), form_arg(3)];
    assert_eq!(call(&mut e, SET_ACOUSTIC_SPACE, &args).1, 0.0);
    assert!(calls.borrow().is_empty());
    assert_eq!(call(&mut e, SET_ACOUSTIC_SPACE, &[form_arg(1)]).1, 0.0);
    assert_eq!(calls.borrow().as_slice(), &[(cell + 0x28, 0)]);
    assert!(printed.borrow().is_empty());
    assert_eq!(call(&mut e, SET_ACOUSTIC_SPACE, &[form_arg(2)]).1, 0.0);
    assert_eq!(calls.borrow().len(), 1);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            "SetAcousticSpace >> Passed an invalid cell".to_string(),
            vec![]
        )]
    );
}
