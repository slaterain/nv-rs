//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the interface setters built so far: a map
//! marker's own icon (`SetCustomMapMarkerIcon`, [`crate::systems::marker_icons`]) and a
//! reputation's icon per tier (`SetCustomReputationChangeIcon`,
//! [`crate::systems::reputation_icons`]). The other interface commands are built by topic in its
//! submodules.

pub mod map;
pub mod menus;
pub mod scope;
pub mod text;

use super::{console_echo, Handlers};
use crate::systems::{marker_icons, reputation_icons};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_CUSTOM_MAP_MARKER_ICON, set_custom_map_marker_icon, None),
    (SET_CUSTOM_REPUTATION_CHANGE_ICON, set_custom_reputation_change_icon, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_CUSTOM_MAP_MARKER_ICON: u32 = 0x3150;
pub(crate) const SET_CUSTOM_REPUTATION_CHANGE_ICON: u32 = 0x31d8;

/// `MAX_PATH`: the commands' path buffers.
const MAX_PATH: usize = 260;
/// The vtables `IS_TYPE` compares: `BGSListForm` (`kVtbl_BGSListForm`) and `TESReputation`.
pub(crate) const LIST_VTABLE: u32 = 0x0103_34b4;
pub(crate) const REPUTATION_VTABLE: u32 = 0x0104_ba24;
/// `TESForm::IsReference` (vtable +0xF0); a reference's base (+0x20) and the map marker static's
/// form id (`IsMapMarker` compares the base's with 0x10); a reference's extra list's presence bits
/// (+0x44 +8) and `ExtraMapMarker`'s type (0x2C); a form list's list (`BGSListForm::kList`, +0x18).
const IS_REFERENCE: u32 = 0xf0;
const REFR_BASE: u32 = 0x20;
const MAP_MARKER_ID: u32 = 0x10;
const EXTRA_PRESENCE: u32 = 0x44 + 8;
const EXTRA_MAP_MARKER: u32 = 0x2c;
const LIST_ITEMS: u32 = 0x18;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::IsMapMarker, with JG/internal/Game/Bethesda/BaseExtraList.cpp:
// BaseExtraList::HasExtra.
/// A reference to the map marker with its marker data: `IsReference`, `IsMapMarker` (its base's form
/// id is 0x10; none for no base, which JohnnyGuitar reads unchecked), `HasExtra<ExtraMapMarker>`
/// (its presence bits: 19 bytes).
fn is_map_marker(e: &mut Engine, form: u32) -> bool {
    let index = EXTRA_MAP_MARKER >> 3;
    if !e.vcall(form, IS_REFERENCE, &args![]).bool() {
        return false;
    }
    let base = e.mem.u32(form + REFR_BASE);
    base != 0
        && crate::systems::form_id(e, base) == MAP_MARKER_ID
        && index < 19
        && e.mem.u8(form + EXTRA_PRESENCE + index) & (1 << (EXTRA_MAP_MARKER & 7)) != 0
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetCustomMapMarkerIcon_Execute.
/// The map marker's icon path, or each map marker's of a form list (its items walked as
/// JohnnyGuitar walks them); echoed `SetCustomMapMarkerIcon >> %u, %s` with the form's id in
/// console mode. Any other form, or a failed read, does nothing; the result is never written.
fn set_custom_map_marker_icon(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, MAX_PATH, "SetCustomMapMarkerIcon");
    let form = read.form(0);
    if !read.ok || form == 0 {
        return handled(true);
    }
    let is_list = crate::systems::vtable(e, form) == LIST_VTABLE;
    if !is_list && !is_map_marker(e, form) {
        return handled(true);
    }
    if is_list {
        for item in crate::systems::list_items(e, form + LIST_ITEMS) {
            if item != 0 && is_map_marker(e, item) {
                marker_icons::set(e, item, &path);
            }
        }
    } else {
        marker_icons::set(e, form, &path);
    }
    let id = crate::systems::form_id(e, form);
    let size = (path.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, text| {
        e.mem.write(text.addr(), &path);
        e.mem.set_u8(text.addr() + path.len() as u32, 0);
        console_echo(e, "SetCustomMapMarkerIcon >> %u, %s", &[id, text.addr()]);
    });
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetCustomReputationChangeIcon_Execute.
/// The reputation's icon path for tier 1 (in pain) to 4 (very happy), an empty one reading as
/// none; the result 1 when set, else 0 (not a reputation, a tier out of range, a failed read).
fn set_custom_reputation_change_icon(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let reputation = read.form(0);
    let tier = read.int(1, 0);
    let path =
        nvse::commands::arg_in_buffer(e, &read, 2, MAX_PATH, "SetCustomReputationChangeIcon");
    if read.ok
        && reputation != 0
        && crate::systems::vtable(e, reputation) == REPUTATION_VTABLE
        && (1..=4).contains(&tier)
    {
        reputation_icons::set(e, reputation, (tier - 1) as usize, &path);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_ui_tests.rs"]
mod tests;
