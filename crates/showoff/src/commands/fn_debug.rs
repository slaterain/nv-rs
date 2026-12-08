//! `SHOWOFF-NVSE/functions/SO_fn_Debug.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built so
//! far: whether a form is a base form (`IsBaseForm`).

use super::Handlers;
use crate::game;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_BASE_FORM, Some(is_base_form), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_BASE_FORM: u32 = 0x3cd4;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Debug.h:
// Cmd_IsBaseForm_Execute.
/// 1 for a form that is no reference (`IS_REFERENCE`); 0 for a reference or a failed read.
fn is_base_form(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let form = read.form(0);
    if read.ok && form != 0 && !game::is_reference(e, form) {
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_debug_tests.rs"]
mod tests;
