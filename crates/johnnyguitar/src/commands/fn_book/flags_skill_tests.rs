//! Tests of `fn_book::flags_skill`'s commands, called through their records, on books built in the
//! test's memory (`TESObjectBOOK`'s flags at +0xC0, its skill code at +0xC1).

use super::*;
use crate::systems::test_forms::{engine, form, r, refs};
use crate::test_support::{call, int};
use std::cell::RefCell;
use std::rc::Rc;

/// Reference 1 a book, reference 2 a form of another class.
fn book_and_other(e: &mut Engine) -> (u32, u32) {
    let book = form(e, VTBL_BOOK, 0x19, 0x0100_0001);
    let other = form(e, 0x0104_6874, 0x31, 0x0100_0002);
    refs(e, &[book, other]);
    (book, other)
}

/// The console on: each print's format and its double.
type Printed = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Printed::default();
    let log = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        log.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// Each opcode is its `fn_book` slot's.
#[test]
fn book_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_BOOK_FLAGS, "GetBookFlags"),
        (SET_BOOK_FLAGS, "SetBookFlags"),
        (GET_BOOK_SKILL, "GetBookSkill"),
        (SET_BOOK_SKILL, "SetBookSkill"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_book"));
    }
}

/// The flags byte: set to the integer's low byte (the skill code beside it left) and answered
/// with its echo; a form that is not a book: the result 0, nothing written, no echo.
#[test]
fn book_flags_are_set_read_and_echoed() {
    let (mut e, _) = engine(true);
    let (book, other) = book_and_other(&mut e);
    e.mem.set_u8(book + 0xc1, 7);
    let printed = console(&mut e);
    assert_eq!(call(&mut e, SET_BOOK_FLAGS, &[r(1), int(0x102)]), (1, 1.0));
    assert_eq!(e.mem.u8(book + 0xc0), 2);
    assert_eq!(e.mem.u8(book + 0xc1), 7);
    assert_eq!(call(&mut e, GET_BOOK_FLAGS, &[r(1)]).1, 2.0);
    assert_eq!(call(&mut e, SET_BOOK_FLAGS, &[r(2), int(1)]).1, 0.0);
    assert_eq!(e.mem.u8(other + 0xc0), 0);
    assert_eq!(call(&mut e, GET_BOOK_FLAGS, &[r(2)]).1, 0.0);
    assert_eq!(*printed.borrow(), [(b"GetBookFlags >> %.f".to_vec(), 2.0)]);
}

/// The skill: actor values 32 to 45 are stored counted from 32 and -1 as 255, each answered back
/// with its echo; 31, 46 and -2 leave the book as it was with the result 0, as does a form that is
/// not a book.
#[test]
fn book_skill_takes_the_skills_actor_values() {
    let (mut e, _) = engine(true);
    let (book, other) = book_and_other(&mut e);
    let printed = console(&mut e);
    for (skill, code) in [(32, 0), (45, 13), (-1, 255)] {
        assert_eq!(call(&mut e, SET_BOOK_SKILL, &[r(1), int(skill)]), (1, 1.0));
        assert_eq!(e.mem.u8(book + 0xc1), code);
        assert_eq!(call(&mut e, GET_BOOK_SKILL, &[r(1)]).1, f64::from(skill));
    }
    e.mem.set_u8(book + 0xc1, 5);
    for skill in [31, 46, -2, 0] {
        assert_eq!(call(&mut e, SET_BOOK_SKILL, &[r(1), int(skill)]).1, 0.0);
        assert_eq!(e.mem.u8(book + 0xc1), 5);
    }
    assert_eq!(call(&mut e, SET_BOOK_SKILL, &[r(2), int(32)]).1, 0.0);
    assert_eq!(e.mem.u8(other + 0xc1), 0);
    assert_eq!(call(&mut e, GET_BOOK_SKILL, &[r(2)]).1, 0.0);
    let format = b"GetBookSkill >> %.f".to_vec();
    assert_eq!(
        *printed.borrow(),
        [
            (format.clone(), 32.0),
            (format.clone(), 45.0),
            (format, -1.0)
        ]
    );
}
