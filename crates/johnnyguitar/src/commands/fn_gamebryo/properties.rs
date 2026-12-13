//! `JG/functions/fn_gamebryo.cpp` (JohnnyGuitar NVSE 5.28), the property commands: an item of the
//! alpha property (`SetAlphaPropertyValue`, `GetAlphaPropertyValue`) or the stencil property
//! (`SetStencilPropertyValue`, `GetStencilPropertyValue`) of an object found by name under the
//! calling reference's root. A change invalidates the object's render passes
//! ([`super::scene::invalidate_render_passes`]).

use super::scene;
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ALPHA_PROPERTY_VALUE, set_alpha_property_value, None),
    (GET_ALPHA_PROPERTY_VALUE, get_alpha_property_value, None),
    (SET_STENCIL_PROPERTY_VALUE, set_stencil_property_value, None),
    (GET_STENCIL_PROPERTY_VALUE, get_stencil_property_value, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ALPHA_PROPERTY_VALUE: u32 = 0x3259;
pub(crate) const GET_ALPHA_PROPERTY_VALUE: u32 = 0x325a;
pub(crate) const SET_STENCIL_PROPERTY_VALUE: u32 = 0x325b;
pub(crate) const GET_STENCIL_PROPERTY_VALUE: u32 = 0x325c;

/// The object name's buffer (`MAX_PATH`).
const MAX_PATH: usize = 260;

/// The property types (`NiProperty::PropertyType`): `ALPHA` 0, `STENCIL` 4.
pub(crate) const ALPHA: u32 = 0;
pub(crate) const STENCIL: u32 = 4;

/// `NiAlphaProperty::m_usFlags` (+0x18, 16 bits) and `m_ucAlphaTestRef` (+0x1A). The flags: the
/// blending (bit 0), the source blend mode (bits 1 to 4), the destination blend mode (bits 5 to
/// 8, `DEST_BLEND_MASK` 0x1E0), the testing (bit 9) and the test function (bits 10 to 12).
pub(crate) const ALPHA_FLAGS: u32 = 0x18;
pub(crate) const ALPHA_TEST_REF: u32 = 0x1a;
const ALPHA_DEST_BLEND_MASK: u16 = 0x01e0;
const ALPHA_DEST_BLEND_POS: u32 = 5;

/// `NiStencilProperty::m_usFlags` (+0x18, 16 bits), `m_uiRef` (+0x1C) and `m_uiMask` (+0x20). The
/// flags: on (bit 0), the fail action (bits 1 to 3), the depth-fail action (bits 4 to 6), the pass
/// action (bits 7 to 9, `PASSACTION_MASK` 0x380), the draw mode (bits 10 and 11) and the test
/// function (bits 12 to 15).
pub(crate) const STENCIL_FLAGS: u32 = 0x18;
pub(crate) const STENCIL_REF: u32 = 0x1c;
pub(crate) const STENCIL_MASK: u32 = 0x20;
const STENCIL_PASS_ACTION_MASK: u16 = 0x0380;
const STENCIL_PASS_ACTION_POS: u32 = 7;

/// JG's `AlphaPropertyItem` and `StencilPropertyItem`: an item is in range from 0 to below the
/// count (`InRange`).
const ALPHA_ITEMS: i32 = 6;
const STENCIL_ITEMS: i32 = 8;

/// A bit field of the flags: `width` bits from `pos`.
fn field(flags: u16, pos: u32, width: u32) -> u32 {
    (u32::from(flags) >> pos) & ((1 << width) - 1)
}

/// The flags with `width` bits from `pos` replaced by the value's low bits (a C bit field
/// assigned).
fn with_field(flags: u16, pos: u32, width: u32, value: u32) -> u16 {
    let mask = (((1u32 << width) - 1) << pos) as u16;
    (flags & !mask) | (((value << pos) as u16) & mask)
}

/// JG's `Bitfield::Set(data, mask, pos)`: the masked bits cleared, then the 16-bit value shifted
/// to `pos` put in unmasked (a value too wide for its field reaches the bits above it).
fn set_masked(flags: u16, value: u32, mask: u16, pos: u32) -> u16 {
    (u32::from(flags & !mask) | (u32::from(value as u16) << pos)) as u16
}

/// The arguments the four commands share: the object's name (it must not be empty), the item (in
/// range), the value for a setter, the first-person flag.
struct Item {
    name: Vec<u8>,
    item: i32,
    value: u32,
    first_person: bool,
}

/// The arguments read, `None` when the read fails, the name is empty or the item is out of range.
fn read_item(
    e: &mut Engine,
    a: &CommandArgs,
    setter: bool,
    items: i32,
    command: &str,
) -> Option<Item> {
    let read = Read::of(e, a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, command);
    let item = read.int(1, u32::MAX) as i32;
    let (value, first_person) = if setter {
        (read.int(2, 0), read.int(3, 0))
    } else {
        (0, read.int(2, 0))
    };
    (read.ok && !name.is_empty() && item > -1 && item < items).then_some(Item {
        name,
        item,
        value,
        first_person: first_person != 0,
    })
}

/// The named object's property of type `kind` under the calling reference's root, and the object.
fn property_of(e: &mut Engine, a: &CommandArgs, item: &Item, kind: u32) -> (u32, u32) {
    let root = scene::root(e, a.this_obj, item.first_person);
    scene::property_by_name(e, root, &item.name, kind)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetAlphaPropertyValue_Execute, with JG/internal/netimmerse.h: NiAlphaProperty's setters.
/// The item of the named object's alpha property set: 0 the blending (on for a value not 0), 1
/// the source blend mode (4 bits), 2 the destination one (`Bitfield::Set`, [`set_masked`]), 3 the
/// testing, 4 the test function (3 bits), 5 the test reference (its low byte); the object's render
/// passes invalidated (queued when the game asks) and the result 1. No such object or property:
/// 0, nothing changed.
fn set_alpha_property_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(item) = read_item(e, &a, true, ALPHA_ITEMS, "SetAlphaPropertyValue") else {
        return handled(true);
    };
    let (alpha, object) = property_of(e, &a, &item, ALPHA);
    if alpha == 0 {
        return handled(true);
    }
    let v = item.value;
    let flags = e.mem.u16(alpha + ALPHA_FLAGS);
    let flags = match item.item {
        0 => with_field(flags, 0, 1, u32::from(v != 0)),
        1 => with_field(flags, 1, 4, v),
        2 => set_masked(flags, v, ALPHA_DEST_BLEND_MASK, ALPHA_DEST_BLEND_POS),
        3 => with_field(flags, 9, 1, u32::from(v != 0)),
        4 => with_field(flags, 10, 3, v),
        _ => {
            e.mem.set_u8(alpha + ALPHA_TEST_REF, v as u8);
            flags
        }
    };
    e.mem.set_u16(alpha + ALPHA_FLAGS, flags);
    let queue = crate::systems::task_queue::should_queue_3d_task(e);
    scene::invalidate_render_passes(e, object, queue);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetAlphaPropertyValue_Execute, with JG/internal/netimmerse.h: NiAlphaProperty's getters.
/// The item of the named object's alpha property (the items as [`set_alpha_property_value`]
/// numbers them; the toggles 1 or 0); 0 without the object or property.
fn get_alpha_property_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(item) = read_item(e, &a, false, ALPHA_ITEMS, "GetAlphaPropertyValue") else {
        return handled(true);
    };
    let (alpha, _) = property_of(e, &a, &item, ALPHA);
    if alpha == 0 {
        return handled(true);
    }
    let flags = e.mem.u16(alpha + ALPHA_FLAGS);
    let r = match item.item {
        0 => field(flags, 0, 1),
        1 => field(flags, 1, 4),
        2 => u32::from((flags & ALPHA_DEST_BLEND_MASK) >> ALPHA_DEST_BLEND_POS),
        3 => field(flags, 9, 1),
        4 => field(flags, 10, 3),
        _ => u32::from(e.mem.u8(alpha + ALPHA_TEST_REF)),
    };
    a.set_result(e, f64::from(r));
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetStencilPropertyValue_Execute, with JG/internal/netimmerse.h: NiStencilProperty's
// setters.
/// The item of the named object's stencil property set: 0 on (for a value not 0), 1 the draw mode
/// (2 bits), 2 the reference and 3 the mask (each the value's low byte), 4 the fail action and 5
/// the depth-fail action (3 bits each), 6 the pass action (`Bitfield::Set`, [`set_masked`]), 7 the
/// test function (4 bits); the object's render passes invalidated (queued when the game asks) and
/// the result 1. No such object or property: 0, nothing changed.
fn set_stencil_property_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(item) = read_item(e, &a, true, STENCIL_ITEMS, "SetStencilPropertyValue") else {
        return handled(true);
    };
    let (stencil, object) = property_of(e, &a, &item, STENCIL);
    if stencil == 0 {
        return handled(true);
    }
    let v = item.value;
    let flags = e.mem.u16(stencil + STENCIL_FLAGS);
    let flags = match item.item {
        0 => with_field(flags, 0, 1, u32::from(v != 0)),
        1 => with_field(flags, 10, 2, v),
        2 => {
            e.mem.set_u32(stencil + STENCIL_REF, u32::from(v as u8));
            flags
        }
        3 => {
            e.mem.set_u32(stencil + STENCIL_MASK, u32::from(v as u8));
            flags
        }
        4 => with_field(flags, 1, 3, v),
        5 => with_field(flags, 4, 3, v),
        6 => set_masked(flags, v, STENCIL_PASS_ACTION_MASK, STENCIL_PASS_ACTION_POS),
        _ => with_field(flags, 12, 4, v),
    };
    e.mem.set_u16(stencil + STENCIL_FLAGS, flags);
    let queue = crate::systems::task_queue::should_queue_3d_task(e);
    scene::invalidate_render_passes(e, object, queue);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetStencilPropertyValue_Execute, with JG/internal/netimmerse.h: NiStencilProperty's
// getters.
/// The item of the named object's stencil property (the items as
/// [`set_stencil_property_value`] numbers them; on 1 or 0); 0 without the object or property.
fn get_stencil_property_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let Some(item) = read_item(e, &a, false, STENCIL_ITEMS, "GetStencilPropertyValue") else {
        return handled(true);
    };
    let (stencil, _) = property_of(e, &a, &item, STENCIL);
    if stencil == 0 {
        return handled(true);
    }
    let flags = e.mem.u16(stencil + STENCIL_FLAGS);
    let r = match item.item {
        0 => field(flags, 0, 1),
        1 => field(flags, 10, 2),
        2 => e.mem.u32(stencil + STENCIL_REF),
        3 => e.mem.u32(stencil + STENCIL_MASK),
        4 => field(flags, 1, 3),
        5 => field(flags, 4, 3),
        6 => u32::from((flags & STENCIL_PASS_ACTION_MASK) >> STENCIL_PASS_ACTION_POS),
        _ => field(flags, 12, 4),
    };
    a.set_result(e, f64::from(r));
    handled(true)
}

#[cfg(test)]
#[path = "properties_tests.rs"]
mod tests;
