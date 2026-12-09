//! JohnnyGuitar's barter filter (`JG/internal/JG/BarterFilter.cpp`): `HideItemBarterEx` keeps,
//! per item form id, a set of vendor ids for the player's side of the barter menu (left) and one
//! for the vendor's (right); `IsItemBarterHiddenEx` asks which sides list an id. The menu filters
//! each side's list with `BarterMenu::FilterModeFunc` (`007304B0`), pushed at four places
//! ([`SITES`]); JohnnyGuitar pushes its own filter there instead, which runs the game's first and,
//! when that shows the item while a barter menu with a merchant is open, hides an item whose side
//! has a set when the set allows the merchant, the merchant's base, 0 or the player (a set allows
//! an id when its holding the id matches its being a white list, which every set made by an add
//! is). The sets are cleared at a new game and before a load; nothing is saved.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

/// `BarterFilter::Install`: `BarterLeftHook<0x72DA1C>`, `<0x72E1BE>` (the player's list) and
/// `BarterRightHook<0x72DACA>`, `<0x72E207>` (the vendor's): the pushes of the filter's address.
pub const LEFT_SITES: [SiteSlot; 2] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x0072_da1c),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0072_e1be),
];
pub const RIGHT_SITES: [SiteSlot; 2] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x0072_daca),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0072_e207),
];
pub const SITES: [SiteSlot; 4] = [LEFT_SITES[0], RIGHT_SITES[0], LEFT_SITES[1], RIGHT_SITES[1]];

/// JohnnyGuitar's two filters, the routines the seams answer (`cdecl`: an `ItemChange`).
pub const LEFT_FILTER: u32 = crate::ROUTINES + 0x200;
pub const RIGHT_FILTER: u32 = crate::ROUTINES + 0x204;

/// The sides' flags (`BarterFilter::Flags`): leave the left side, the right side alone.
pub const NOT_LEFT: u32 = 1;
pub const NOT_RIGHT: u32 = 2;

/// `BarterMenu::FilterModeFunc` (`007304B0`, `cdecl`), which the hooks call first; the barter menu
/// (`*011D8FA4`) and its `merchantRef` (+0x80); the player (`*011DEA3C`); `ItemChange::pObject`
/// (+8); a form's id (+0xC) and a reference's base (+0x20).
const FILTER_MODE_FUNC: u32 = 0x0073_04b0;
const BARTER_MENU: u32 = 0x011d_8fa4;
const MERCHANT_REF: u32 = 0x80;
const PLAYER: u32 = 0x011d_ea3c;
const ITEM_OBJECT: u32 = 8;
const FORM_ID: u32 = 0xc;
const REFR_BASE: u32 = 0x20;

/// `JGSetList<DWORD>` (the barber menu's sets too, [`super::barber`]).
#[derive(Default, Debug)]
pub(crate) struct SetList {
    pub(crate) white_list: bool,
    pub(crate) set: HashSet<u32>,
}

impl SetList {
    /// `Allow`: holding the id matches being a white list.
    pub(crate) fn allow(&self, id: u32) -> bool {
        self.set.contains(&id) == self.white_list
    }
}

/// `leftList` and `rightList`: an item's form id to its set.
#[derive(Default)]
pub struct Lists(Mutex<[HashMap<u32, SetList>; 2]>);

const LEFT: usize = 0;
const RIGHT: usize = 1;

fn lists(e: &Engine) -> MutexGuard<'_, [HashMap<u32, SetList>; 2]> {
    e.ext_get::<Lists>()
        .expect("JohnnyGuitar's barter lists, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The lists, the two filters and the four seams' handlers.
pub fn install(e: &mut Engine) {
    e.ext_free::<Lists>();
    e.register(LEFT_FILTER, left_filter);
    e.register(RIGHT_FILTER, right_filter);
    for slot in LEFT_SITES {
        e.on_site(slot, |_, _| Some(LEFT_FILTER));
    }
    for slot in RIGHT_SITES {
        e.on_site(slot, |_, _| Some(RIGHT_FILTER));
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/BarterFilter.cpp: Reset.
/// Both sides' sets cleared. Nothing without JohnnyGuitar's lists.
pub fn reset(e: &mut Engine) {
    let Some(l) = e.ext_get::<Lists>() else {
        return;
    };
    let mut l = l.0.lock().unwrap_or_else(|p| p.into_inner());
    l[LEFT].clear();
    l[RIGHT].clear();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/BarterFilter.cpp: Add.
/// The vendor id added to the item's set on each side the flags do not leave alone, the set made
/// a white list.
pub fn add(e: &mut Engine, item: u32, flags: u32, vendor: u32) {
    let mut l = lists(e);
    for (side, leave) in [(LEFT, NOT_LEFT), (RIGHT, NOT_RIGHT)] {
        if flags & leave == 0 {
            let set = l[side].entry(item).or_default();
            set.set.insert(vendor);
            set.white_list = true;
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/BarterFilter.cpp: Remove.
/// On each side the flags do not leave alone: the vendor id out of the item's set, or for vendor 0
/// the item's set gone.
pub fn remove(e: &mut Engine, item: u32, flags: u32, vendor: u32) {
    let mut l = lists(e);
    for (side, leave) in [(LEFT, NOT_LEFT), (RIGHT, NOT_RIGHT)] {
        if flags & leave != 0 {
            continue;
        }
        if vendor != 0 {
            if let Some(set) = l[side].get_mut(&item) {
                set.set.remove(&vendor);
            }
        } else {
            l[side].remove(&item);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/BarterFilter.cpp: IsHidden.
/// Bit 0 when the left side has a set for the id, bit 1 when the right side has.
pub fn is_hidden(e: &Engine, item: u32) -> u32 {
    let l = lists(e);
    u32::from(l[LEFT].contains_key(&item)) | u32::from(l[RIGHT].contains_key(&item)) << 1
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/BarterFilter.cpp:
// BarterLeftHook::Hook, BarterRightHook::Hook.
/// The game's filter's answer when it hides the item; else, with a barter menu and its merchant
/// (and, on the left, the player), the side's set for the item's form id, when it has one, asked
/// for the merchant, the merchant's base, 0 and the player in turn. An item without a form, or a
/// merchant without a base, is left to the game's answer, and the right side without a player
/// does not ask for it: 5.28 reads them unchecked.
fn filter(e: &mut Engine, side: usize, item: u32) -> u32 {
    let hide = e.call(FILTER_MODE_FUNC, &args![item]).bool();
    if hide {
        return 1;
    }
    let menu = e.mem.u32(BARTER_MENU);
    if menu == 0 {
        return 0;
    }
    let merchant = e.mem.u32(menu + MERCHANT_REF);
    if merchant == 0 {
        return 0;
    }
    let player = e.mem.u32(PLAYER);
    if side == LEFT && player == 0 {
        return 0;
    }
    let object = e.mem.u32(item + ITEM_OBJECT);
    let base = e.mem.u32(merchant + REFR_BASE);
    if object == 0 || base == 0 {
        return 0;
    }
    let object_id = e.mem.u32(object + FORM_ID);
    let ids = [
        Some(e.mem.u32(merchant + FORM_ID)),
        Some(e.mem.u32(base + FORM_ID)),
        Some(0),
        (player != 0).then(|| e.mem.u32(player + FORM_ID)),
    ];
    let l = lists(e);
    let Some(set) = l[side].get(&object_id) else {
        return 0;
    };
    u32::from(ids.iter().flatten().any(|&id| set.allow(id)))
}

/// The left filter (`cdecl`, the `ItemChange`).
fn left_filter(e: &mut Engine, w: &[u32]) -> Ret {
    filter(e, LEFT, w[0]).into_ret()
}

/// The right filter (`cdecl`, the `ItemChange`).
fn right_filter(e: &mut Engine, w: &[u32]) -> Ret {
    filter(e, RIGHT, w[0]).into_ret()
}

#[cfg(test)]
#[path = "barter_filter_tests.rs"]
mod tests;
