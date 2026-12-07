//! JohnnyGuitar's barber menu (`JG/internal/JG/RSMBarberHook.cpp`): `ShowBarberMenuEx` loads the
//! hairs and head parts of a form list into two sets ([`load`]), makes each set a white list or a
//! black list by its flag, adds the player's own hair and head parts to a white list or takes them
//! out of a black list, and opens the race/sex menu in its barber mode ([`show_menu`]). The
//! race/sex menu's destructor (its vtable's slot 0) runs the game's own and then clears both sets,
//! and so do a new game and a load about to start ([`reset`]); nothing is saved.
//!
//! JohnnyGuitar's `Install` also puts its own `IsPlayable` tests in the race/sex menu's hair and
//! head part lists (`WriteRelCall` at `0x7AD35C`, `0x7AF35B` and `0x7B1D4A`): a hair or head part
//! is playable when the game's flag says so and its set allows it. nv-rs's translated menu asks
//! the seams there ([`HEAD_PART_SITE`], [`HAIR_SITES`]); a form its set allows (every form, while
//! both sets are the empty black lists they start and are flushed as) is left to the game's own
//! test, and one it does not is not playable, so the barber's lists leave it out. The facial hair
//! row of nv-rs's fixes builds its list through the same test.

use super::barter_filter::SetList;
use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::{Mutex, MutexGuard};

/// `RaceSexMenu`'s vtable slot 0 (vtable `01075974`), the exe's scalar deleting destructor there
/// (`007AC530`, `thiscall`: the menu, the free flag; `RET 4`) and JohnnyGuitar's routine for it.
pub const DESTRUCTOR_SLOT: u32 = 0x0107_5974;
const RACE_SEX_MENU_DESTRUCTOR: u32 = 0x007a_c530;
pub const DESTRUCTOR: u32 = crate::ROUTINES + 0x380;

/// `Interface::CreateRaceSexMenu` (`00705870`, `cdecl`: the mode) and its barber mode.
const CREATE_RACE_SEX_MENU: u32 = 0x0070_5870;
const BARBER_MODE: u32 = 2;

/// The flags of `ShowMenu`: the hair set, the head part set a white list.
pub const WHITE_LIST_HAIR: u32 = 1;
pub const WHITE_LIST_HEAD_PART: u32 = 2;

/// The vtables `IS_TYPE` compares: `TESHair`, `BGSHeadPart`.
const HAIR_VTABLE: u32 = 0x0104_9b9c;
const HEAD_PART_VTABLE: u32 = 0x0104_64b4;
/// A form list's list (`BGSListForm::list`, +0x18).
const LIST_ITEMS: u32 = 0x18;

/// The player (`PlayerCharacter::GetSingleton`); `TESNPC::hair` (+0x1B8) and `TESNPC::headPart`
/// (+0x1DC, a `tList`).
const PLAYER: u32 = 0x011d_ea3c;
const NPC_HAIR: u32 = 0x1b8;
const NPC_HEAD_PARTS: u32 = 0x1dc;

/// The `WriteRelCall`s over the race/sex menu's tests: the facial hair list's head part test
/// (`005e7a60`) in `_Create` (`007acb60`) ...
pub const HEAD_PART_SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x007a_d35c);
/// ... and the hair test (`005fdf40`) in the hair list's refill (`007af300`) and in the search for
/// a replacement hair after a race or sex change (`007b1ca0`). Words, at each: the form.
pub const HAIR_SITES: [SiteSlot; 2] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x007a_f35b),
    SiteSlot::new(Owner::JohnnyGuitar, 0x007b_1d4a),
];

/// `haircutSetList` and `beardSetList`.
#[derive(Default)]
pub struct Sets(Mutex<[SetList; 2]>);

pub(crate) const HAIR: usize = 0;
pub(crate) const HEAD_PART: usize = 1;

fn sets(e: &Engine) -> MutexGuard<'_, [SetList; 2]> {
    e.ext_get::<Sets>()
        .expect("JohnnyGuitar's barber sets, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// Whether set `list` ([`HAIR`] or [`HEAD_PART`]) allows the form id.
#[cfg(test)]
pub(crate) fn allows(e: &Engine, list: usize, id: u32) -> bool {
    sets(e)[list].allow(id)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp: Install.
/// The sets, the three tests' seams, and the race/sex menu's destructor slot answered by
/// JohnnyGuitar's routine.
pub fn install(e: &mut Engine) {
    e.ext_free::<Sets>();
    e.on_site(HEAD_PART_SITE, |e, w| not_allowed(e, HEAD_PART, w[0]));
    for slot in HAIR_SITES {
        e.on_site(slot, |e, w| not_allowed(e, HAIR, w[0]));
    }
    // nv-rs's own: an engine without the exe's data (a test's) has no vtable there.
    if e.mem.is_mapped(DESTRUCTOR_SLOT) {
        e.register(DESTRUCTOR, destructor);
        e.mem.set_u32(DESTRUCTOR_SLOT, DESTRUCTOR);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp:
// hk_TESHair_IsPlayable, hk_BGSHeadPart_IsPlayable.
/// A seam's test of the form (set `list`, [`HAIR`] or [`HEAD_PART`]): the game's playable test and
/// the set's `Allow`. A form the set allows is left to the game's test (`None`, its call runs);
/// one it does not is not playable (0). (`hk_BGSHeadPart_IsPlayable` reads the playable flag,
/// `headFlags` bit 0, itself; the game's `005e7a60` reads the same bit.) A null form (the exe
/// never tests one) is left alone.
fn not_allowed(e: &mut Engine, list: usize, form: u32) -> Option<u32> {
    if form == 0 {
        return None;
    }
    let id = crate::systems::form_id(e, form);
    (!sets(e)[list].allow(id)).then_some(0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp: Reset.
/// Both sets flushed. Nothing without JohnnyGuitar's sets.
pub fn reset(e: &mut Engine) {
    let Some(s) = e.ext_get::<Sets>() else {
        return;
    };
    let mut s = s.0.lock().unwrap_or_else(|p| p.into_inner());
    // `dFlush`: a black list holding nothing.
    *s = Default::default();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp:
// hk_RSMDestroy.
/// The destructor (`thiscall`: the menu, the free flag): the exe's own, then both sets flushed;
/// the exe's answer.
fn destructor(e: &mut Engine, w: &[u32]) -> Ret {
    let ret = e.call(RACE_SEX_MENU_DESTRUCTOR, &[w[0], w[1]]);
    reset(e);
    ret
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp: Load.
/// Each hair of the form list (its items walked as JohnnyGuitar walks them, null items passed)
/// added to the hair set, each head part to the head part set; other forms are passed.
pub fn load(e: &mut Engine, list: u32) {
    let items = crate::systems::list_items(e, list + LIST_ITEMS);
    let picked: Vec<(usize, u32)> = items
        .into_iter()
        .filter(|&item| item != 0)
        .filter_map(|item| {
            let kind = match crate::systems::vtable(e, item) {
                HAIR_VTABLE => HAIR,
                HEAD_PART_VTABLE => HEAD_PART,
                _ => return None,
            };
            Some((kind, crate::systems::form_id(e, item)))
        })
        .collect();
    let mut s = sets(e);
    for (kind, id) in picked {
        s[kind].set.insert(id);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/RSMBarberHook.cpp: ShowMenu.
/// Each set a white list when its flag is set, else a black list; the player's hair and each of
/// its head parts (null items passed) added to a white list, taken out of a black list; then the
/// race/sex menu in its barber mode (`CreateRaceSexMenu(2)`). 5.28 reads the player, its base and
/// the base's hair unchecked: here a missing one leaves its ids alone (the flags are still set and
/// the menu still opens).
pub fn show_menu(e: &mut Engine, flags: u32) {
    let player = e.mem.u32(PLAYER);
    // `GetActorBase`: the leveled template, else the base, as `GetPermanentBaseForm` reads it.
    let base = if player == 0 {
        0
    } else {
        super::npc_accuracy::permanent_base(e, player)
    };
    let (hair, head_parts) = if base == 0 {
        (None, Vec::new())
    } else {
        let hair = e.mem.u32(base + NPC_HAIR);
        let hair = (hair != 0).then(|| crate::systems::form_id(e, hair));
        let parts: Vec<u32> = crate::systems::list_items(e, base + NPC_HEAD_PARTS)
            .into_iter()
            .filter(|&part| part != 0)
            .map(|part| crate::systems::form_id(e, part))
            .collect();
        (hair, parts)
    };
    {
        let mut s = sets(e);
        for (kind, flag, ids) in [
            (
                HAIR,
                WHITE_LIST_HAIR,
                hair.into_iter().collect::<Vec<u32>>(),
            ),
            (HEAD_PART, WHITE_LIST_HEAD_PART, head_parts),
        ] {
            let list = &mut s[kind];
            list.white_list = flags & flag != 0;
            for id in ids {
                if list.white_list {
                    list.set.insert(id);
                } else {
                    list.set.remove(&id);
                }
            }
        }
    }
    e.call(CREATE_RACE_SEX_MENU, &args![BARBER_MODE]);
}

#[cfg(test)]
#[path = "barber_tests.rs"]
mod tests;
