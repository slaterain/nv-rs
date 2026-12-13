//! `JG/functions/fn_utility.cpp` (JohnnyGuitar NVSE 5.28), the commands that build arrays: an
//! array of forms sorted by editor id (`ar_SortEditor`), an array shuffled (`ar_Shuffle`), and
//! the game's radios (`GetAllGameRadios`, `GetAvailableRadios`).

use crate::commands::{append_element, assign_array_result, create_array, Element, Handlers};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::vars::{self, Data, Key, Value};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (AR_SORT_EDITOR, ar_sort_editor, None),
    (GET_ALL_GAME_RADIOS, get_all_game_radios, None),
    (GET_AVAILABLE_RADIOS, get_available_radios, None),
    (AR_SHUFFLE, ar_shuffle, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const AR_SORT_EDITOR: u32 = 0x3172;
pub(crate) const GET_ALL_GAME_RADIOS: u32 = 0x31fa;
pub(crate) const GET_AVAILABLE_RADIOS: u32 = 0x31fb;
pub(crate) const AR_SHUFFLE: u32 = 0x3270;

/// `LookupFormByID` (`004839C0`, `cdecl`, the id): null for none.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// A form's `GetEditorID` (vtable +0x130), the text `GetFormEditorID` answers.
const GET_EDITOR_ID_SLOT: u32 = 0x130;
/// The game's list of every radio (`011C8264`, a `tList` whose head node is the global itself:
/// the item at +0, the next node at +4).
const GAME_RADIOS: u32 = 0x011c_8264;
/// The game's collector of the radios a reference can reach (`004FF1A0`, `cdecl`: the calling
/// reference, a `tList` to fill, null), which allocates the list's nodes.
const COLLECT_RADIOS: u32 = 0x004f_f1a0;
/// Whether a radio is hidden (`0079BE30`, `cdecl`, the radio).
const RADIO_HIDDEN: u32 = 0x0079_be30;
/// The list of the radios the player has discovered (`0079C080`, `cdecl`, answers a `tList *`),
/// which `JohnnyRadios::Update` copies into its set of available radios.
const DISCOVERED_RADIOS: u32 = 0x0079_c080;
/// A form's id (+0xC).
const FORM_ID: u32 = 0xc;
/// A `tList` node: the item at +0, the next node at +4.
const NODE_NEXT: u32 = 4;

/// The items of the `tList` whose head node is at `head`, as `tList::Iterator` walks it (`End`:
/// no node, or a node with neither item nor next), the null items among them left out as every
/// caller here does.
fn list_items(e: &Engine, head: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = head;
    while node != 0 {
        let item = e.mem.u32(node);
        let next = e.mem.u32(node + NODE_NEXT);
        if item == 0 && next == 0 {
            break;
        }
        if item != 0 {
            items.push(item);
        }
        node = next;
    }
    items
}

/// The elements of array `id` in order, for a packed array, a map or a string map alike
/// (`GetElements`); none for no such array.
fn array_elements(e: &Engine, id: u32) -> Option<(bool, Vec<Data>)> {
    let a = vars::array(e, id)?;
    let data = match &a.elements {
        vars::Container::Array(v) => v.iter().map(|el| el.data.clone()).collect(),
        vars::Container::NumMap(v) => v.iter().map(|(_, el)| el.data.clone()).collect(),
        vars::Container::StrMap(v) => v.iter().map(|(_, el)| el.data.clone()).collect(),
    };
    Some((a.key_type == vars::KEY_NUMBER && a.packed, data))
}

/// `AppendElement(out, element)` of an element `GetElements` gave: a form through its lookup (its
/// id, 0 when the form is gone), a number or an array as it is, a string copied, an element of
/// no type made empty.
fn append_data(e: &mut Engine, out: u32, data: &Data) {
    let len = vars::array(e, out).map_or(0, |a| a.len());
    let key = Key::Number(len as f64);
    match data {
        Data::Invalid => {
            vars::make_element(e, out, &key);
        }
        Data::Number(n) => append_element(e, out, Element::Number(*n)),
        Data::Form(id) => {
            let form = e.call(LOOKUP_FORM, &args![*id]).u32();
            append_element(e, out, Element::Form(form));
        }
        Data::Str(text) => {
            vars::set_element(e, out, &key, Value::Str(text.clone()));
        }
        Data::Array(array) => append_element(e, out, Element::Array(*array)),
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_ar_SortEditor_Execute.
/// The result 0. With the array (an id) and the flag (default 0) read and the array found, a new
/// array is made; the array's elements, each a form (one that is not, or whose id names no form:
/// the result stays 0 and the new array is never assigned), are put in a `std::map` keyed by the
/// form's editor id (`GetFormEditorID`, vtable +0x130) in `strcmp` order, descending for a flag
/// above 0 (as an unsigned integer: any other than 0), a form whose editor id is already there
/// left out (`insert` keeps the first), and the forms appended in the map's order to the new
/// array, which is the result.
fn ar_sort_editor(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let reverse = read.int(1, 0) > 0;
    let Some((_, elements)) = array_elements(e, read.int(0, 0)) else {
        return handled(true);
    };
    let out = create_array(e, a.script);
    let mut keyed: Vec<(Vec<u8>, u32)> = Vec::new();
    for data in &elements {
        let form = match data {
            Data::Form(id) => e.call(LOOKUP_FORM, &args![*id]).u32(),
            _ => 0,
        };
        if form == 0 {
            return handled(true);
        }
        let name = e.vcall(form, GET_EDITOR_ID_SLOT, &args![]).u32();
        let key = if name == 0 {
            Vec::new()
        } else {
            e.mem.cstr(name)
        };
        keyed.push((key, form));
    }
    keyed.sort_by(|l, r| {
        if reverse {
            r.0.cmp(&l.0)
        } else {
            l.0.cmp(&r.0)
        }
    });
    keyed.dedup_by(|later, first| later.0 == first.0);
    for (_, form) in keyed {
        append_element(e, out, Element::Form(form));
    }
    assign_array_result(e, &a, out);
    handled(true)
}

/// A seed from the system's randomness (a fresh `RandomState`'s hash), as `std::random_device`
/// gives JG one.
fn random_seed() -> u32 {
    std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), 0u8) as u32
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_ar_Shuffle_Execute.
/// A new array is made first. With the array (an id) read and found, a packed array (not a map
/// or a string map) of at least one element, its elements are shuffled and appended to the new
/// array, which is the result; otherwise nothing is assigned (the result is left alone). The
/// shuffle walks `iCounter` from the last index down to 1, picks a position in `[1, iCounter]`
/// and swaps it with `iCounter` when it is below it, so element 0 never moves. Each shuffle draws
/// from a `std::mt19937` of its own, seeded from the system's randomness ([`random_seed`], as
/// `std::random_device` seeds JG's), so xNVSE's `MT19937` (`Rand`'s) is left as it was; each
/// 32-bit output `r` maps onto the range as `1 + ((r * iCounter) >> 32)` (a 64-bit product, so the
/// draw lies in `[1, iCounter]`).
fn ar_shuffle(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let out = create_array(e, a.script);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let Some((true, mut elements)) = array_elements(e, read.int(0, 0)) else {
        return handled(true);
    };
    if elements.is_empty() {
        return handled(true);
    }
    let mut generator = nvse::mt19937::Mt19937::default();
    generator.init_genrand(random_seed());
    for counter in (1..elements.len()).rev() {
        let draw = u64::from(generator.genrand_int32());
        let picker = 1 + ((draw * counter as u64) >> 32) as usize;
        if picker < counter {
            elements.swap(picker, counter);
        }
    }
    for data in &elements {
        append_data(e, out, data);
    }
    assign_array_result(e, &a, out);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetAllGameRadios_Execute.
/// A new array of the game's radios (the list at 0x11C8264, each non-null item, as a form), the
/// result.
fn get_all_game_radios(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let out = create_array(e, a.script);
    for radio in list_items(e, GAME_RADIOS) {
        append_element(e, out, Element::Form(radio));
    }
    assign_array_result(e, &a, out);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetAvailableRadios_Execute.
/// A new array of the radios `004FF1A0` collects for the calling reference into a `tList` on the
/// stack (zeroed: 8 bytes), each item that is not null, that `0079BE30` does not call hidden and
/// that `JohnnyRadios::IsAvailable` knows, as a form; the result. JG's `tList` has no destructor,
/// so the nodes `004FF1A0` allocates are not freed, as in JG. `IsAvailable` answers from a set
/// JohnnyGuitar's main loop refreshes at most once a second from the list `0079C080` answers;
/// nv-rs has no such set, so this reads that list fresh at the call (a radio is available when
/// its form id is the id of one of that list's non-null forms), not through JG's one-second cache.
fn get_available_radios(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let out = create_array(e, a.script);
    let collected = e.with_stack(8, |e, list| {
        e.mem.set_u32(list.addr(), 0);
        e.mem.set_u32(list.addr() + NODE_NEXT, 0);
        e.call(COLLECT_RADIOS, &args![a.this_obj, list, 0u32]);
        list_items(e, list.addr())
    });
    let discovered = e.call(DISCOVERED_RADIOS, &args![]).u32();
    let available: Vec<u32> = list_items(e, discovered)
        .into_iter()
        .map(|radio| e.mem.u32(radio + FORM_ID))
        .collect();
    for radio in collected {
        if e.call(RADIO_HIDDEN, &args![radio]).u32() & 0xff == 0
            && available.contains(&e.mem.u32(radio + FORM_ID))
        {
            append_element(e, out, Element::Form(radio));
        }
    }
    assign_array_result(e, &a, out);
    handled(true)
}

#[cfg(test)]
#[path = "arrays_tests.rs"]
mod tests;
