//! JohnnyGuitar's extra NPC accuracy multipliers (`JG/internal/JG/NPCAccuracy.cpp`):
//! `SetExtraAccuracyPenaltyMult` gives an actor, an actor base (NPC or creature), a combat style or
//! a faction a multiplier, kept by form id per table. When an NPC fires, the actor's gun spread
//! (`Actor`'s stat 2, the call at `0x524019` in `FireWeapon`) is multiplied by its actor's, its
//! permanent base's (a leveled creature's original base), its combat style's and each of its
//! factions' (of the base's list with a rank of 0 or more, then its faction changes', a faction in
//! both counted twice) multipliers, 1 for none, in doubles. The actors' multipliers are cleared at a
//! new game and before a load; nothing is saved.
//!
//! JIP LN NVSE's own gun wobble (its `FireWeaponWobbleHook` jump at `0x524014`, always in while JIP
//! answers "installed") passes over that call, as in the original game: then the multipliers are
//! kept but nothing reads them. Left out: JohnnyGuitar's `HandleDLLInterop`, which points JIP's
//! hook at its own (`JohnnyPatches.cpp`, reading the call at `0x524019`), runs only with its hidden
//! INI setting `bDisableDLLCompatibilityRoutines` at 1 (0 unless written in by hand).

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// `NPCAccuracy::Install`'s `HookNPCAccuracy<0x0524019>` (its `WriteRelCall`): `FireWeapon`'s call
/// of the actor's stat 2.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0052_4019);

/// The tables (`NPCAccuracy::Tables`): `ACTREF`, `ACTBAS`, `CSTY`, `FACT`.
pub const ACTOR_REF: usize = 0;
pub const ACTOR_BASE: usize = 1;
pub const COMBAT_STYLE: usize = 2;
pub const FACTION: usize = 3;

/// `BaseExtraList::GetExtraData` (`00410220`, `thiscall`: the list, the type); a reference's base
/// (+0x20) and extra list (+0x44); `ExtraLeveledCreature` (type 0x2E, `pOriginalBase` +0xC,
/// `pTemplate` +0x10),
/// `ExtraFactionChanges` (0x5E, its list pointer +0xC) and `ExtraCombatStyle` (0x69, its style
/// +0xC); `TESActorBase::GetCombatStyle` (vtable +0x188); an actor base's factions
/// (`TESActorBaseData::factionList`, +0x5C: `FactionRank`s, the faction +0, the rank byte +4).
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const REFR_BASE: u32 = 0x20;
const REFR_EXTRA: u32 = 0x44;
const EXTRA_LEVELED_CREATURE: u32 = 0x2e;
const EXTRA_FACTION_CHANGES: u32 = 0x5e;
const EXTRA_COMBAT_STYLE: u32 = 0x69;
const EXTRA_FIELD: u32 = 0xc;
const LEVELED_TEMPLATE: u32 = 0x10;
const BASE_GET_COMBAT_STYLE: u32 = 0x188;
const BASE_FACTIONS: u32 = 0x5c;

/// `NPCAccuracy::tables`: per table, a form id to its multiplier.
#[derive(Default)]
pub struct Tables(Mutex<[HashMap<u32, f32>; 4]>);

fn tables(e: &Engine) -> std::sync::MutexGuard<'_, [HashMap<u32, f32>; 4]> {
    e.ext_get::<Tables>()
        .expect("JohnnyGuitar's accuracy tables, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The tables and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Tables>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/NPCAccuracy.cpp: Reset.
/// The actors' multipliers cleared (the other tables kept). Nothing without JohnnyGuitar's tables.
pub fn reset(e: &mut Engine) {
    let Some(t) = e.ext_get::<Tables>() else {
        return;
    };
    t.0.lock().unwrap_or_else(|p| p.into_inner())[ACTOR_REF].clear();
}

/// The multiplier of form id `id` in `table` (`tables.X[id] = mul`).
pub fn set(e: &mut Engine, table: usize, id: u32, multiplier: f32) {
    tables(e)[table].insert(id, multiplier);
}

/// The multiplier of form id `id` removed from `table` (`tables.X.erase(id)`).
pub fn remove(e: &mut Engine, table: usize, id: u32) {
    tables(e)[table].remove(&id);
}

/// The multiplier of form id `id` in `table`, none when it has none.
#[cfg(test)]
pub fn get(e: &Engine, table: usize, id: u32) -> Option<f32> {
    tables(e)[table].get(&id).copied()
}

/// The word at `field` of the reference's extra data of `kind`, 0 without one.
fn extra_word(e: &mut Engine, refr: u32, kind: u32, field: u32) -> u32 {
    let extra = e
        .call(EXTRA_GET_BY_TYPE, &args![refr + REFR_EXTRA, kind])
        .u32();
    if extra == 0 {
        0
    } else {
        e.mem.u32(extra + field)
    }
}

/// The word at +0xC of the reference's extra data of `kind`, 0 without one.
fn extra_field(e: &mut Engine, refr: u32, kind: u32) -> u32 {
    extra_word(e, refr, kind, EXTRA_FIELD)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// GetPermanentBaseForm.
/// The reference's base before leveling: its `ExtraLeveledCreature`'s original base when it has
/// one, else its base.
pub(crate) fn permanent_base(e: &mut Engine, refr: u32) -> u32 {
    let original = extra_field(e, refr, EXTRA_LEVELED_CREATURE);
    if original != 0 {
        return original;
    }
    e.mem.u32(refr + REFR_BASE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp: Actor::GetActorBase.
/// The actor's base as leveled: its `ExtraLeveledCreature`'s template when it has one, else its
/// base.
pub(crate) fn actor_base(e: &mut Engine, actor: u32) -> u32 {
    let template = extra_word(e, actor, EXTRA_LEVELED_CREATURE, LEVELED_TEMPLATE);
    if template != 0 {
        return template;
    }
    e.mem.u32(actor + REFR_BASE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// Actor::GetCombatStyle.
/// The actor's combat style: its `ExtraCombatStyle`'s when it has one, else its base's
/// (`GetCombatStyle`; none for no base, which JohnnyGuitar calls through unchecked).
fn combat_style(e: &mut Engine, actor: u32) -> u32 {
    let style = extra_field(e, actor, EXTRA_COMBAT_STYLE);
    if style != 0 {
        return style;
    }
    let base = e.mem.u32(actor + REFR_BASE);
    if base == 0 {
        return 0;
    }
    e.vcall(base, BASE_GET_COMBAT_STYLE, &args![]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/NPCAccuracy.cpp:
// GetFactionsInList.
/// The ids of a faction list's factions with a rank of 0 or more.
fn factions_in_list(e: &Engine, list: u32) -> Vec<u32> {
    super::list_items(e, list)
        .into_iter()
        .filter(|&rank| rank != 0 && (e.mem.u8(rank + 4) as i8) >= 0)
        .map(|rank| e.mem.u32(rank))
        // A null faction is skipped (5.28 reads `pRank->pFaction->GetFormID()` unchecked).
        .filter(|&faction| faction != 0)
        .map(|faction| super::form_id(e, faction))
        .collect()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/NPCAccuracy.cpp:
// GetFactionsForActor.
/// The actor's factions: its permanent base's, then its faction changes', each as listed.
fn factions_of(e: &mut Engine, actor: u32, base: u32) -> Vec<u32> {
    let mut factions = if base != 0 {
        factions_in_list(e, base + BASE_FACTIONS)
    } else {
        Vec::new()
    };
    let changes = extra_field(e, actor, EXTRA_FACTION_CHANGES);
    if changes != 0 {
        factions.extend(factions_in_list(e, changes));
    }
    factions
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/NPCAccuracy.cpp:
// returnActorMult.
/// The actor's multiplier, a double: 1 times its own, its permanent base's, its combat style's
/// (with one) and each faction's, 1 for one without.
fn actor_multiplier(e: &mut Engine, actor: u32) -> f64 {
    let actor_id = super::form_id(e, actor);
    let base = permanent_base(e, actor);
    // No base: no base multiplier and no base factions (5.28 reads the null base's form id and
    // faction list unchecked).
    let base_id = (base != 0).then(|| super::form_id(e, base));
    let style = combat_style(e, actor);
    let style_id = (style != 0).then(|| super::form_id(e, style));
    let factions = factions_of(e, actor, base);
    let t = tables(e);
    let find = |table: usize, id: u32| f64::from(t[table].get(&id).copied().unwrap_or(1.0));
    let mut product = 1.0f64;
    product *= find(ACTOR_REF, actor_id);
    if let Some(id) = base_id {
        product *= find(ACTOR_BASE, id);
    }
    if let Some(id) = style_id {
        product *= find(COMBAT_STYLE, id);
    }
    for id in factions {
        product *= find(FACTION, id);
    }
    product
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/NPCAccuracy.hpp:
// HookNPCAccuracy::Hook.
/// The seam (words: the actor, the mode, the spread the call answered, `f32` bits): the spread
/// times the actor's multiplier, in a double, back to a float.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let spread = f64::from(f32::from_bits(w[2]));
    Some(((spread * actor_multiplier(e, w[0])) as f32).to_bits())
}
