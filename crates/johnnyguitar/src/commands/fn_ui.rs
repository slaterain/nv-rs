//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the commands built so far: a map marker's own
//! icon (`SetCustomMapMarkerIcon`, [`crate::systems::marker_icons`]), a reputation's icon per tier
//! (`SetCustomReputationChangeIcon`, [`crate::systems::reputation_icons`]), an armour's inventory
//! icon (`SetBipedIconPathAlt`), the extra misc stats (`InitExtraMiscStat`, `ModExtraMiscStat`,
//! `GetExtraMiscStat`, [`crate::systems::misc_stats`]) and the parts of the HUD allowed to show
//! (`SetHUDVisibilityOverride`, `GetHUDVisibilityOverride`). The other interface
//! commands are built by topic in its submodules.

pub mod map;
pub mod menus;
pub mod scope;
pub mod text;

use super::{console_echo, Handlers};
use crate::systems::{marker_icons, misc_stats, reputation_icons};
use engine_core::prelude::*;
use nvse::commands::{dynamic_cast, rtti, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_BIPED_ICON_PATH_ALT, set_biped_icon_path_alt, None),
    (SET_CUSTOM_MAP_MARKER_ICON, set_custom_map_marker_icon, None),
    (SET_CUSTOM_REPUTATION_CHANGE_ICON, set_custom_reputation_change_icon, None),
    (GET_EXTRA_MISC_STAT, get_extra_misc_stat, None),
    (MOD_EXTRA_MISC_STAT, mod_extra_misc_stat, None),
    (INIT_EXTRA_MISC_STAT, init_extra_misc_stat, None),
    (SET_HUD_VISIBILITY_OVERRIDE, set_hud_visibility_override, None),
    (GET_HUD_VISIBILITY_OVERRIDE, get_hud_visibility_override, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_BIPED_ICON_PATH_ALT: u32 = 0x313a;
pub(crate) const SET_CUSTOM_MAP_MARKER_ICON: u32 = 0x3150;
pub(crate) const SET_CUSTOM_REPUTATION_CHANGE_ICON: u32 = 0x31d8;
pub(crate) const GET_EXTRA_MISC_STAT: u32 = 0x31e4;
pub(crate) const MOD_EXTRA_MISC_STAT: u32 = 0x31e5;
pub(crate) const INIT_EXTRA_MISC_STAT: u32 = 0x31ee;
pub(crate) const SET_HUD_VISIBILITY_OVERRIDE: u32 = 0x324a;
pub(crate) const GET_HUD_VISIBILITY_OVERRIDE: u32 = 0x324b;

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

// ---- the biped icon ----

/// `TESBipedModelForm::icon` (+0x8C: the male's, then the female's `TESIcon`, 0xC each) and a
/// `TESTexture`'s path (+4).
const BIPED_ICONS: u32 = 0x8c;
const ICON_SIZE: u32 = 0xc;
const TEXTURE_PATH: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetBipedIconPathAlt_Execute.
/// The inventory icon of a form with biped data, the male's (0) or the female's (1): the result 1
/// when set, else 0. nv-rs sets nothing for another number, which 5.28 writes past the two icons.
fn set_biped_icon_path_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "SetBipedIconPathAlt");
    let female = read.int(1, 0);
    let form = read.form(2);
    if !read.ok || form == 0 {
        return handled(true);
    }
    let biped = dynamic_cast(e, form, rtti::TES_FORM, rtti::TES_BIPED_MODEL_FORM);
    if biped != 0 && female <= 1 {
        let string = biped + BIPED_ICONS + ICON_SIZE * female + TEXTURE_PATH;
        crate::systems::string_set(e, string, &path);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// ---- the extra misc stats ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_InitExtraMiscStat_Execute.
/// Makes the named stat: the result 1 when it is new, else 0.
fn init_extra_misc_stat(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "InitExtraMiscStat");
    if read.ok {
        let new = misc_stats::init(e, &name);
        a.set_result(e, f64::from(u8::from(new)));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_ModExtraMiscStat_Execute.
/// Adds to the named stat: the result 1 when there is one, else 0 (not the value).
fn mod_extra_misc_stat(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "ModExtraMiscStat");
    if read.ok {
        let changed = misc_stats::modify(e, &name, read.int(1, 0) as i32);
        a.set_result(e, f64::from(u8::from(changed)));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetExtraMiscStat_Execute.
/// The named stat's value, -1 for none, echoed `GetExtraMiscStat "%s": %.f` in console mode.
fn get_extra_misc_stat(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "GetExtraMiscStat");
    if read.ok {
        let value = f64::from(misc_stats::get(e, &name));
        a.set_result(e, value);
        let size = (name.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, text| {
            e.mem.write(text.addr(), &name);
            e.mem.set_u8(text.addr() + name.len() as u32, 0);
            let words = args![text, value];
            console_echo(e, "GetExtraMiscStat \"%s\": %.f", &words);
        });
    }
    handled(true)
}

// ---- the HUD's visibility ----

/// `HUDMainMenu::GetSingleton` (`*011D96C0`), its `visibilityOverrides` (+0x1C0: the parts allowed
/// to show, which `SetMenuMode` ands into the ones it picks), and `HUDMainMenu::SetMenuMode`
/// (`00771700`, `cdecl`) with the state that recalculates (`kHUDState_RECALCULATE`).
const HUD_MAIN_MENU: u32 = 0x011d_96c0;
const VISIBILITY_OVERRIDES: u32 = 0x1c0;
const SET_MENU_MODE: u32 = 0x0077_1700;
const HUD_RECALCULATE: u32 = 1;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetHUDVisibilityOverride_Execute.
/// The HUD's allowed parts, and the HUD recalculated: the result 1 with a HUD, else untouched.
fn set_hud_visibility_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let flags = read.int(0, 0);
    if read.ok {
        let hud = e.mem.u32(HUD_MAIN_MENU);
        if hud != 0 {
            e.mem.set_u32(hud + VISIBILITY_OVERRIDES, flags);
            e.call(SET_MENU_MODE, &args![HUD_RECALCULATE]);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetHUDVisibilityOverride_Execute.
/// The HUD's allowed parts, 0 without a HUD.
fn get_hud_visibility_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let hud = e.mem.u32(HUD_MAIN_MENU);
    let flags = if hud != 0 {
        e.mem.u32(hud + VISIBILITY_OVERRIDES)
    } else {
        0
    };
    a.set_result(e, f64::from(flags));
    handled(true)
}

#[cfg(test)]
#[path = "fn_ui_tests.rs"]
mod tests;
