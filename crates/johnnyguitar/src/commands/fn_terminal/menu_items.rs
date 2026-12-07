//! `JG/functions/fn_terminal.cpp` (JohnnyGuitar NVSE 5.28): a terminal's (`BGSTerminal`) menu
//! items — added, removed and counted (`AddTerminalMenuItem`, `RemoveTerminalMenuItem`,
//! `GetTerminalMenuItemCount`), their texts, note, submenu and flags (`Get`/`SetTerminalMenuItem…`)
//! — and the open terminal menu drawn again (`RefreshTerminalMenu`). An item index counts from 0;
//! -2 is the last item (`tList`'s `eListEnd`).

use crate::commands::{console_echo, Handlers};
use crate::systems::{form_id, vtable};
use engine_core::prelude::*;
use engine_core::units::platform::MEMORY_MANAGER;
use nvse::commands::string::assign_to_string_var;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (ADD_TERMINAL_MENU_ITEM, add_terminal_menu_item, None),
    (GET_TERMINAL_MENU_ITEM_TEXT, get_terminal_menu_item_text, None),
    (SET_TERMINAL_MENU_ITEM_TEXT, set_terminal_menu_item_text, None),
    (GET_TERMINAL_MENU_ITEM_NOTE, get_terminal_menu_item_note, None),
    (SET_TERMINAL_MENU_ITEM_NOTE, set_terminal_menu_item_note, None),
    (GET_TERMINAL_MENU_ITEM_SUBMENU, get_terminal_menu_item_submenu, None),
    (SET_TERMINAL_MENU_ITEM_SUBMENU, set_terminal_menu_item_submenu, None),
    (GET_TERMINAL_MENU_ITEM_COUNT, get_terminal_menu_item_count, None),
    (REMOVE_TERMINAL_MENU_ITEM, remove_terminal_menu_item, None),
    (GET_TERMINAL_MENU_ITEM_FLAGS, get_terminal_menu_item_flags, None),
    (SET_TERMINAL_MENU_ITEM_FLAGS, set_terminal_menu_item_flags, None),
    (REFRESH_TERMINAL_MENU, refresh_terminal_menu, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const ADD_TERMINAL_MENU_ITEM: u32 = 0x315b;
pub(crate) const GET_TERMINAL_MENU_ITEM_TEXT: u32 = 0x315c;
pub(crate) const SET_TERMINAL_MENU_ITEM_TEXT: u32 = 0x315d;
pub(crate) const GET_TERMINAL_MENU_ITEM_NOTE: u32 = 0x315e;
pub(crate) const SET_TERMINAL_MENU_ITEM_NOTE: u32 = 0x315f;
pub(crate) const GET_TERMINAL_MENU_ITEM_SUBMENU: u32 = 0x3160;
pub(crate) const SET_TERMINAL_MENU_ITEM_SUBMENU: u32 = 0x3161;
pub(crate) const GET_TERMINAL_MENU_ITEM_COUNT: u32 = 0x3167;
pub(crate) const REMOVE_TERMINAL_MENU_ITEM: u32 = 0x316b;
pub(crate) const GET_TERMINAL_MENU_ITEM_FLAGS: u32 = 0x31b9;
pub(crate) const SET_TERMINAL_MENU_ITEM_FLAGS: u32 = 0x31ba;
pub(crate) const REFRESH_TERMINAL_MENU: u32 = 0x31c5;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares with (`kVtbl_BGSTerminal`,
/// `kVtbl_BGSNote`; `nvse/GameForms.h` (JohnnyGuitar NVSE), each named so by its RTTI in the exe).
const VTBL_TERMINAL: u32 = 0x0102_5914;
const VTBL_NOTE: u32 = 0x0104_6874;

/// `BGSTerminal::menuEntries` (+0x98, a `tList<MenuEntry>`: its head node in place, each node the
/// item, then the next node).
const MENU_ENTRIES: u32 = 0x98;
/// `BGSTerminal::MenuEntry` (0x78 bytes, as the exe's `ITXT` load allocates it): the item's and
/// the result's text (two `BSString`s: the text, then its length and room as shorts), the display
/// note, the submenu and the flags byte.
const ENTRY_SIZE: u32 = 0x78;
const ENTRY_TEXT: u32 = 0;
const ENTRY_RESULT_TEXT: u32 = 8;
const ENTRY_NOTE: u32 = 0x6c;
const ENTRY_SUBMENU: u32 = 0x70;
const ENTRY_FLAGS: u32 = 0x74;
const STRING_LENGTH: u32 = 4;
/// `MenuEntry`'s constructor and destructor body (`00500960`, `005010F0`, `thiscall`).
const ENTRY_CONSTRUCT: u32 = 0x0050_0960;
const ENTRY_DESTRUCT: u32 = 0x0050_10f0;
/// `tList`'s `eListEnd`, which `GetNthItem` takes for the last item.
const LIST_END: i32 = -2;
/// `MemoryManager::Allocate` and `Deallocate` (`00AA3E40`, `00AA4060`, `thiscall` on the manager):
/// `BSMemory::malloc` and `BSMemory::free`.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const NODE_SIZE: u32 = 8;
/// `BSStringT<char>::Set` (`004037F0`, `thiscall`: the text, a minimum capacity of 0).
const STRING_SET: u32 = 0x0040_37f0;
/// The game's empty text (`01011584`), standing in for the `""` of `BSString::c_str`.
const EMPTY_TEXT: u32 = 0x0101_1584;
/// The terminal menu (`ComputersMenu`) while one is open, and its redraw of the terminal it shows
/// (`007586E0`, `thiscall`: whether to push the terminal on its stack).
const COMPUTERS_MENU: u32 = 0x011d_9334;
const SHOW_TERMINAL: u32 = 0x0075_86e0;

/// Whether the form is a terminal (`IS_TYPE`; no form is none).
fn is_terminal(e: &Engine, form: u32) -> bool {
    form != 0 && vtable(e, form) == VTBL_TERMINAL
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::GetNthItem.
/// The terminal's item `index` ([`LIST_END`]: the last one); 0 for none there.
fn entry(e: &Engine, terminal: u32, index: i32) -> u32 {
    let mut node = terminal + MENU_ENTRIES;
    if index == LIST_END {
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        return e.mem.u32(node);
    }
    if index < 0 {
        return 0;
    }
    for _ in 0..index {
        node = e.mem.u32(node + 4);
        if node == 0 {
            return 0;
        }
    }
    e.mem.u32(node)
}

/// The item a command's form and index name; 0 when the form is not a terminal or has none there.
fn named_entry(e: &Engine, terminal: u32, index: u32) -> u32 {
    if is_terminal(e, terminal) {
        entry(e, terminal, index as i32)
    } else {
        0
    }
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn free(e: &mut Engine, block: u32) {
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::Append.
/// The item put at the list's end: into the last node when it holds none, else into a new node
/// (the game's heap) after it.
fn append(e: &mut Engine, head: u32, item: u32) {
    let mut last = head;
    while e.mem.u32(last + 4) != 0 {
        last = e.mem.u32(last + 4);
    }
    if e.mem.u32(last) == 0 {
        e.mem.set_u32(last, item);
        return;
    }
    let node = allocate(e, NODE_SIZE);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(last + 4, node);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::RemoveNth.
/// The node at `index`, which the list has, taken out: the head node takes its next node's item
/// and link and that node is freed (alone, it just loses its item); another node is unlinked and
/// freed.
fn remove_nth(e: &mut Engine, head: u32, index: i32) {
    if index == 0 {
        let next = e.mem.u32(head + 4);
        if next == 0 {
            e.mem.set_u32(head, 0);
            return;
        }
        e.mem.set_u32(head, e.mem.u32(next));
        e.mem.set_u32(head + 4, e.mem.u32(next + 4));
        free(e, next);
        return;
    }
    let mut node = head;
    for _ in 1..index {
        node = e.mem.u32(node + 4);
    }
    let removed = e.mem.u32(node + 4);
    e.mem.set_u32(node + 4, e.mem.u32(removed + 4));
    free(e, removed);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_AddTerminalMenuItem_Execute.
/// A new empty menu item (the game's heap and constructor) at the end of the terminal's; the
/// result 1. Not a terminal or no memory: the result 0.
fn add_terminal_menu_item(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let terminal = read.form(0);
    if read.ok && is_terminal(e, terminal) {
        let item = allocate(e, ENTRY_SIZE);
        if item != 0 {
            e.call(ENTRY_CONSTRUCT, &args![item]);
            append(e, terminal + MENU_ENTRIES, item);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_RemoveTerminalMenuItem_Execute.
/// The item destroyed, taken out of the list and freed; the result 1. Not a terminal or no item
/// there: the result 0. So too for -2: JohnnyGuitar destroys and frees the last item there but
/// unlinks the first (`RemoveNth` takes a negative index for 0), leaving the list holding the
/// freed one.
fn remove_terminal_menu_item(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, index) = (read.form(0), read.int(1, 0));
    if read.ok && index as i32 >= 0 {
        let item = named_entry(e, terminal, index);
        if item != 0 {
            e.call(ENTRY_DESTRUCT, &args![item]);
            remove_nth(e, terminal + MENU_ENTRIES, index as i32);
            free(e, item);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_GetTerminalMenuItemCount_Execute.
/// The number of the terminal's menu items (`tList::Count`: 0 when the head node holds none, else
/// the nodes), echoed `GetTerminalMenuItemCount >> %.f`. Not a terminal: the result 0, no echo.
fn get_terminal_menu_item_count(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let terminal = read.form(0);
    if read.ok && is_terminal(e, terminal) {
        let mut node = terminal + MENU_ENTRIES;
        let mut count = 0u32;
        if e.mem.u32(node) != 0 {
            while node != 0 {
                count += 1;
                node = e.mem.u32(node + 4);
            }
        }
        let result = f64::from(count);
        a.set_result(e, result);
        console_echo(e, "GetTerminalMenuItemCount >> %.f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_GetTerminalMenuItemText_Execute.
/// The item's text (1) or result text (2) as the string result, `""` for a string without text,
/// echoed `GetTerminalMenuItemText >> %s`. A text number above 2 assigns the empty string and
/// echoes `(null)`, whatever the index. Not a terminal or a text number below 1: nothing
/// assigned; so too text 1 or 2 of an item that is not there, which JohnnyGuitar reads through
/// the null.
fn get_terminal_menu_item_text(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, which, index) = (read.form(0), read.int(1, 0) as i32, read.int(2, 0));
    if !(read.ok && is_terminal(e, terminal) && which > 0) {
        return handled(true);
    }
    let field = match which {
        1 => Some(ENTRY_TEXT),
        2 => Some(ENTRY_RESULT_TEXT),
        _ => None,
    };
    let (at, text) = match field {
        Some(field) => {
            let item = entry(e, terminal, index as i32);
            if item == 0 {
                return handled(true);
            }
            let held = e.mem.u32(item + field);
            if held != 0 && e.mem.u16(item + field + STRING_LENGTH) != 0 {
                (held, e.mem.cstr(held))
            } else {
                (EMPTY_TEXT, Vec::new())
            }
        }
        None => (0, Vec::new()),
    };
    assign_to_string_var(e, &a, &text);
    console_echo(e, "GetTerminalMenuItemText >> %s", &[at]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_SetTerminalMenuItemText_Execute.
/// The item's text (1) or result text (2) set through the game's `BSStringT::Set` (so it is
/// allocated as the game's are); the result 1. Not a terminal or another text number: the result
/// 0; so too an item that is not there, which JohnnyGuitar writes through the null. JohnnyGuitar
/// reads the text into a `MAX_PATH` buffer, which a longer one runs past; read whole
/// (`NV_NVSE_LIST_GUARD`), it is handed on whole.
fn set_terminal_menu_item_text(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, which, index) = (read.form(0), read.int(1, 0), read.int(2, 0));
    let text = nvse::commands::arg_in_buffer(e, &read, 3, 260, "SetTerminalMenuItemText");
    let field = match which {
        1 => ENTRY_TEXT,
        2 => ENTRY_RESULT_TEXT,
        _ => return handled(true),
    };
    if !read.ok {
        return handled(true);
    }
    let item = named_entry(e, terminal, index);
    if item != 0 {
        let size = (text.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, at| {
            e.mem.write(at.addr(), &text);
            e.mem.set_u8(at.addr() + text.len() as u32, 0);
            e.call(STRING_SET, &args![item + field, at, 0u32]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

/// The id of the form in the item's `field` as the form result; the result 0 for no form, no
/// item or a form that is not a terminal.
fn get_entry_form(e: &mut Engine, w: &[u32], field: u32) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, index) = (read.form(0), read.int(1, 0));
    if read.ok {
        let item = named_entry(e, terminal, index);
        if item != 0 {
            let form = e.mem.u32(item + field);
            if form != 0 {
                let id = form_id(e, form);
                a.set_form_result(e, id);
            }
        }
    }
    handled(true)
}

/// The item's `field` set to a form of the class `class`; the result 1. No item, a form that is
/// not a terminal or not of the class: the result 0.
fn set_entry_form(e: &mut Engine, w: &[u32], field: u32, class: u32) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, index, form) = (read.form(0), read.int(1, 0), read.form(2));
    if read.ok && form != 0 && vtable(e, form) == class {
        let item = named_entry(e, terminal, index);
        if item != 0 {
            e.mem.set_u32(item + field, form);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_GetTerminalMenuItemNote_Execute.
/// The item's display note ([`get_entry_form`]).
fn get_terminal_menu_item_note(e: &mut Engine, w: &[u32]) -> Ret {
    get_entry_form(e, w, ENTRY_NOTE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_SetTerminalMenuItemNote_Execute.
/// The item's display note set to a note ([`set_entry_form`]).
fn set_terminal_menu_item_note(e: &mut Engine, w: &[u32]) -> Ret {
    set_entry_form(e, w, ENTRY_NOTE, VTBL_NOTE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_GetTerminalMenuItemSubmenu_Execute.
/// The item's submenu ([`get_entry_form`]).
fn get_terminal_menu_item_submenu(e: &mut Engine, w: &[u32]) -> Ret {
    get_entry_form(e, w, ENTRY_SUBMENU)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_SetTerminalMenuItemSubmenu_Execute.
/// The item's submenu set to a terminal ([`set_entry_form`]).
fn set_terminal_menu_item_submenu(e: &mut Engine, w: &[u32]) -> Ret {
    set_entry_form(e, w, ENTRY_SUBMENU, VTBL_TERMINAL)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_GetTerminalMenuItemFlags_Execute.
/// The item's flags byte, echoed `GetTerminalMenuItemFlags %d >> %.f` with the index. Not a
/// terminal or no item there: the result 0, no echo.
fn get_terminal_menu_item_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, index) = (read.form(0), read.int(1, 0));
    if read.ok {
        let item = named_entry(e, terminal, index);
        if item != 0 {
            let result = f64::from(e.mem.u8(item + ENTRY_FLAGS));
            a.set_result(e, result);
            console_echo(
                e,
                "GetTerminalMenuItemFlags %d >> %.f",
                &args![index, result],
            );
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_SetTerminalMenuItemFlags_Execute.
/// The item's flags byte set to the integer's low byte; the result 1. Not a terminal or no item
/// there: the result 0.
fn set_terminal_menu_item_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (terminal, index, flags) = (read.form(0), read.int(1, 0), read.int(2, 0));
    if read.ok {
        let item = named_entry(e, terminal, index);
        if item != 0 {
            e.mem.set_u8(item + ENTRY_FLAGS, flags as u8);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_terminal.cpp:
// Cmd_RefreshTerminalMenu_Execute.
/// The open terminal menu draws its terminal again (without pushing it on its stack); the result
/// 1. No terminal menu: the result 0.
fn refresh_terminal_menu(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let menu = e.mem.u32(COMPUTERS_MENU);
    if menu != 0 {
        e.call(SHOW_TERMINAL, &args![menu, 0u32]);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "menu_items_tests.rs"]
mod tests;
