//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the barter filter's commands, an item
//! hidden from (or shown again on) the barter menu's sides for a vendor (`HideItemBarterEx`) and
//! the sides an id is hidden on (`IsItemBarterHiddenEx`), over [`crate::systems::barter_filter`].

use super::super::Handlers;
use crate::systems::barter_filter;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (HIDE_ITEM_BARTER_EX, hide_item_barter_ex, None),
    (IS_ITEM_BARTER_HIDDEN_EX, is_item_barter_hidden_ex, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const HIDE_ITEM_BARTER_EX: u32 = 0x31fe;
pub(crate) const IS_ITEM_BARTER_HIDDEN_EX: u32 = 0x31ff;

/// A form's id (`TESForm::uiFormID`), 0 for no form.
fn id_of(e: &Engine, form: u32) -> u32 {
    if form == 0 {
        0
    } else {
        crate::systems::form_id(e, form)
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_HideItemBarterEx_Execute.
/// With the item read: a non-zero second argument hides the item's id for the vendor form's id (0
/// for none: every merchant) on the sides the flags (1: not the player's, 2: not the vendor's) do
/// not leave alone; 0 shows it again (for vendor 0, the item's sets dropped). The result is left
/// alone.
fn hide_item_barter_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let item = read.form(0);
    if !(read.ok && item != 0) {
        return handled(true);
    }
    let hide = read.int(1, 0);
    let flags = read.int(2, 0);
    let vendor = id_of(e, read.form(3));
    let item = id_of(e, item);
    if hide != 0 {
        barter_filter::add(e, item, flags, vendor);
    } else {
        barter_filter::remove(e, item, flags, vendor);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_IsItemBarterHiddenEx_Execute.
/// With the item read: the sides (bit 0 the player's, bit 1 the vendor's) that have a set for the
/// second form's id (0 for none). 5.28 asks for that id, not the item's, and so does this. The
/// result 0 otherwise.
fn is_item_barter_hidden_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok && read.form(0) != 0 {
        let id = id_of(e, read.form(1));
        a.set_result(e, f64::from(barter_filter::is_hidden(e, id)));
    }
    handled(true)
}

#[cfg(test)]
#[path = "barter_tests.rs"]
mod tests;
