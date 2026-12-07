//! `JG/functions/fn_book.cpp` (JohnnyGuitar NVSE 5.28): a book's (`TESObjectBOOK`) flags
//! (`GetBookFlags`, `SetBookFlags`) and the skill it teaches (`GetBookSkill`, `SetBookSkill`).

use crate::commands::{console_echo, Handlers};
use crate::systems::vtable;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_BOOK_FLAGS, get_book_flags, None),
    (SET_BOOK_FLAGS, set_book_flags, None),
    (GET_BOOK_SKILL, get_book_skill, None),
    (SET_BOOK_SKILL, set_book_skill, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_BOOK_FLAGS: u32 = 0x31c0;
pub(crate) const SET_BOOK_FLAGS: u32 = 0x31c1;
pub(crate) const GET_BOOK_SKILL: u32 = 0x31c2;
pub(crate) const SET_BOOK_SKILL: u32 = 0x31c3;

/// `kVtbl_TESObjectBOOK` (`nvse/GameForms.h` (JohnnyGuitar NVSE), named so by its RTTI in the
/// exe).
const VTBL_BOOK: u32 = 0x0102_a9c4;
/// `TESObjectBOOK::flags` (+0xC0) and `skillCode` (+0xC1), a byte each.
const BOOK_FLAGS: u32 = 0xc0;
const BOOK_SKILL: u32 = 0xc1;
/// The skill code of a book that teaches none, and the value the commands use for it.
const NO_SKILL: u8 = 0xff;
const NO_SKILL_VALUE: u32 = u32::MAX;
/// The skills' actor values: `kAVCode_Barter` up to, not including, `kAVCode_InventoryWeight`
/// (`JG/internal/decoding.h`). A skill code counts from Barter.
const FIRST_SKILL: u32 = 32;
const SKILLS_END: u32 = 46;

/// Whether the form is a book (`IS_TYPE`; no form is none).
fn is_book(e: &Engine, form: u32) -> bool {
    form != 0 && vtable(e, form) == VTBL_BOOK
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_book.cpp:
// Cmd_GetBookFlags_Execute.
/// The book's flags byte, echoed `GetBookFlags >> %.f`. Not a book: the result 0, no echo.
fn get_book_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let book = read.form(0);
    if read.ok && is_book(e, book) {
        let result = f64::from(e.mem.u8(book + BOOK_FLAGS));
        a.set_result(e, result);
        console_echo(e, "GetBookFlags >> %.f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_book.cpp:
// Cmd_SetBookFlags_Execute.
/// The book's flags byte set to the integer's low byte; the result 1. Not a book: the result 0.
fn set_book_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (book, flags) = (read.form(0), read.int(1, 0));
    if read.ok && is_book(e, book) {
        e.mem.set_u8(book + BOOK_FLAGS, flags as u8);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_book.cpp:
// Cmd_GetBookSkill_Execute.
/// The actor value of the skill the book teaches (-1 for none), echoed `GetBookSkill >> %.f`. Not
/// a book: the result 0, no echo.
fn get_book_skill(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let book = read.form(0);
    if read.ok && is_book(e, book) {
        let code = e.mem.u8(book + BOOK_SKILL);
        let result = if code == NO_SKILL {
            -1.0
        } else {
            f64::from(u32::from(code) + FIRST_SKILL)
        };
        a.set_result(e, result);
        console_echo(e, "GetBookSkill >> %.f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_book.cpp:
// Cmd_SetBookSkill_Execute.
/// The skill the book teaches set from its actor value (32 to 45), or none (-1); the result 1.
/// Another value or not a book: the result 0, the book as it was.
fn set_book_skill(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (book, skill) = (read.form(0), read.int(1, 0));
    if read.ok && is_book(e, book) {
        let code = match skill {
            NO_SKILL_VALUE => NO_SKILL,
            FIRST_SKILL..SKILLS_END => (skill - FIRST_SKILL) as u8,
            _ => return handled(true),
        };
        e.mem.set_u8(book + BOOK_SKILL, code);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "flags_skill_tests.rs"]
mod tests;
