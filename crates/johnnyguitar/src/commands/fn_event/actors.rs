//! `JG/functions/fn_event.cpp`'s events of actors: a limb lost (`SetJohnnyOnLimbGoneEventHandler`),
//! a process level change (`SetOnProcessLevelChangeEventHandler`), an NPC's actor value change
//! (`SetOnNPCActorValueChangeEventHandler`) and items taken back from the player
//! (`SetOnTakeBackItemEventHandler`).
//!
//! The limb's seam is asked by `TESObjectREFR::SetDismembered`; the process level's are the four
//! moves (`MoveToHigh`, `MoveToLow`, `MoveToMiddleLow`, `MoveToMiddleHigh`) on the vtables of
//! `PlayerCharacter`, `Creature`, `Character` and `Actor`, wrapped (`ReplaceVirtualFunc`); the NPC's
//! change comes from [`super::events`]' actor value change; the items taken back are seen at
//! `InventoryChanges::RemoveStolenItems`' removal, their owner recorded by the take-back package
//! (`008f21f0`) before it (`GetExtraDataListHook`), and forgotten at a new game or a load.

use super::events::{self, call, callbacks, Event, FULL_VALUES};
use super::{read_script, DAMAGE_THRESHOLD};
use crate::commands::Handlers;
use engine_core::extend::{Owner, SiteFn, SiteSlot};
use engine_core::prelude::*;
use nvse::{handled, CommandArgs};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_ON_LIMB_GONE, set_on_limb_gone, None),
    (SET_ON_PROCESS_LEVEL_CHANGE, set_on_process_level_change, None),
    (SET_ON_TAKE_BACK_ITEM, set_on_take_back_item, None),
    (SET_ON_NPC_ACTOR_VALUE_CHANGE, set_on_npc_actor_value_change, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_ON_LIMB_GONE: u32 = 0x3159;
pub(crate) const SET_ON_PROCESS_LEVEL_CHANGE: u32 = 0x31e3;
pub(crate) const SET_ON_TAKE_BACK_ITEM: u32 = 0x3230;
pub(crate) const SET_ON_NPC_ACTOR_VALUE_CHANGE: u32 = 0x3242;

/// The form and integer filters (`FilterFormInt::Data`: the form argument, the integer argument or
/// -1) registered to or removed from `event`.
fn set_on_form_int(e: &mut Engine, w: &[u32], event: Event) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.form(3), read.int(4, u32::MAX)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, event, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetJohnnyOnLimbGoneEventHandler_Execute.
/// OnLimbGone with the actor filter and the limb (-1, every limb, when not given).
fn set_on_limb_gone(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form_int(e, w, Event::LimbGone)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnProcessLevelChangeEventHandler_Execute.
/// OnProcessLevelChange with the actor filter and the new level (-1, every level, when not given).
fn set_on_process_level_change(e: &mut Engine, w: &[u32]) -> Ret {
    set_on_form_int(e, w, Event::ProcessLevelChange)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnTakeBackItemEventHandler_Execute.
/// OnTakeBackItem with the item filter and the owner filter (two forms; none: every one passes).
fn set_on_take_back_item(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let filter = [read.form(3), read.form(4)];
        let toggle = read.int(0, 0) != 0;
        events::set(e, Event::TakeBackItem, read.form(1), &filter, toggle, 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_event.cpp:
// Cmd_SetOnNPCActorValueChangeEventHandler_Execute.
/// OnNPCActorValueChange with the actor filter and the actor value (-1, every value, when not
/// given), with the flags as the callback's (1: the values not floored); an index above 76 does
/// nothing.
fn set_on_npc_actor_value_change(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if let Some(read) = read_script(e, &a) {
        let index = read.int(4, u32::MAX);
        if index as i32 <= DAMAGE_THRESHOLD {
            let filter = [read.form(3), index];
            let toggle = read.int(0, 0) != 0;
            let flags = read.int(2, 0);
            events::set(
                e,
                Event::NpcActorValueChange,
                read.form(1),
                &filter,
                toggle,
                flags,
            );
        }
    }
    handled(true)
}

/// `TESForm`'s id (+0xC) and file's compile index (the id's top byte, +0xF), a reference's base
/// (+0x20) and extra data (+0x44), `TESForm::IsActor` (vtable +0x100).
const FORM_ID: u32 = 0xc;
const FORM_COMPILE_INDEX: u32 = 0xf;
const REF_BASE: u32 = 0x20;
const REF_EXTRA: u32 = 0x44;
const IS_ACTOR_SLOT: u32 = 0x100;
/// The index of a form made in game.
const CREATED: u8 = 0xff;
/// `BGSPlaceableWater`'s vtable and its water (+0x4C).
const PLACEABLE_WATER_VTABLE: u32 = 0x0102_4f4c;
const PLACEABLE_WATER: u32 = 0x4c;
/// `ExtraLeveledCreature` (0x2E, `pOriginalBase` at +0xC) and `BaseExtraList::GetByType`
/// (`00410220`, `thiscall`: the list, the type).
const EXTRA_LEVELED_CREATURE: u32 = 0x2e;
const ORIGINAL_BASE: u32 = 0xc;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;

fn form_id(e: &Engine, form: u32) -> u32 {
    e.mem.u32(form + FORM_ID)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetBaseForm.
/// The reference's base; for a base made in game, a placeable water's water, or the leveled
/// creature extra's original base when it has one.
fn base_form(e: &mut Engine, refr: u32) -> u32 {
    let base = e.mem.u32(refr + REF_BASE);
    if base != 0 && e.mem.u8(base + FORM_COMPILE_INDEX) == CREATED {
        if e.mem.u32(base) == PLACEABLE_WATER_VTABLE {
            return e.mem.u32(base + PLACEABLE_WATER);
        }
        let extra = e
            .call(
                EXTRA_GET_BY_TYPE,
                &args![refr + REF_EXTRA, EXTRA_LEVELED_CREATURE],
            )
            .u32();
        if extra != 0 && e.mem.u32(extra + ORIGINAL_BASE) != 0 {
            return e.mem.u32(extra + ORIGINAL_BASE);
        }
    }
    base
}

// ---- OnLimbGone ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleLimbGoneEvent
// (its callbacks).
/// A limb lost: each callback whose filter has the actor or its base (index 0) and the limb
/// (index 1), with the actor and the limb.
fn limb_gone(e: &mut Engine, actor: u32, limb: u32) {
    let base = e.mem.u32(actor + REF_BASE);
    for cb in callbacks(e, Event::LimbGone) {
        if (cb.has(0, form_id(e, actor)) || cb.has(0, form_id(e, base))) && cb.has(1, limb) {
            call(e, cb.script, vec![actor, limb]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleLimbGoneEvent.
/// Before the dismemberment (`00430410`; words: the dismembered limbs extra, the reference, the
/// limb, the exploded flag): the event. The exe's call follows.
fn limb_gone_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    limb_gone(e, w[1], w[2]);
    None
}

// ---- OnProcessLevelChange ----

/// `Actor::baseProcess` (+0x68) and `BaseProcess::processLevel` (+0x28).
const BASE_PROCESS: u32 = 0x68;
const PROCESS_LEVEL: u32 = 0x28;
/// The vtables of `PlayerCharacter`, `Creature`, `Character` and `Actor`.
const ACTOR_VTABLES: [u32; 4] = [0x0108_aa3c, 0x0108_70ac, 0x0108_6a6c, 0x0108_4254];
/// The moves (`MoveToHigh`, `MoveToLow`, `MoveToMiddleLow`, `MoveToMiddleHigh`): the vtable slot,
/// the exe's function there, JohnnyGuitar's routine and its handler.
pub const PROCESS_MOVES: [(u32, u32, u32, AbiFn); 4] = [
    (
        0x240,
        0x0088_1d30,
        crate::ROUTINES + 0x110,
        process_level_move::<0x0088_1d30>,
    ),
    (
        0x244,
        0x0088_2b90,
        crate::ROUTINES + 0x114,
        process_level_move::<0x0088_2b90>,
    ),
    (
        0x248,
        0x0088_3240,
        crate::ROUTINES + 0x118,
        process_level_move::<0x0088_3240>,
    ),
    (
        0x24c,
        0x0088_3800,
        crate::ROUTINES + 0x11c,
        process_level_move::<0x0088_3800>,
    ),
];

fn process_level(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(e.mem.u32(actor + BASE_PROCESS) + PROCESS_LEVEL)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandlePLChangeEvent.
/// The move (`thiscall`: the actor), wrapped: no actor or no process, true; else the exe's move,
/// and when the process level changed, each callback whose filter has the actor or its base
/// (index 0) and the new level (index 1), with the actor and the old and new levels. Answers the
/// move's answer.
fn process_level_move<const MOVE: u32>(e: &mut Engine, w: &[u32]) -> Ret {
    let actor = w[0];
    if actor == 0 || e.mem.u32(actor + BASE_PROCESS) == 0 {
        return 1u32.into_ret();
    }
    let old = process_level(e, actor);
    let result = e.call(MOVE, &[actor]);
    let new = process_level(e, actor);
    if old != new {
        for cb in callbacks(e, Event::ProcessLevelChange) {
            let in_filter = cb.has(0, form_id(e, actor)) || {
                // A null base matches nothing (5.28 reads its id unchecked).
                let base = base_form(e, actor);
                base != 0 && cb.has(0, form_id(e, base))
            };
            if in_filter && cb.has(1, new) {
                call(e, cb.script, vec![actor, old, new]);
            }
        }
    }
    result
}

// ---- OnNPCActorValueChange ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleAVChangeEvent (its NPC part).
/// A form other than the player whose actor value `index` changed from `previous` to `new` (the
/// floors differing): each callback whose filter has the index (index 1) and the form, or for an
/// actor its base (index 0), with the form, the index and the previous and new values (floored
/// unless the callback's flag 1).
pub(super) fn npc_av_change(
    e: &mut Engine,
    form: u32,
    actor: bool,
    index: u32,
    previous: f32,
    new: f32,
) {
    let new_floor = new.floor();
    let previous_floor = previous.floor();
    for cb in callbacks(e, Event::NpcActorValueChange) {
        if !cb.has(1, index) {
            continue;
        }
        let in_filter = cb.has(0, form_id(e, form)) || {
            // A null base matches nothing (5.28 reads its id unchecked).
            let base = if actor { base_form(e, form) } else { 0 };
            base != 0 && cb.has(0, form_id(e, base))
        };
        if in_filter {
            let full = cb.user_flags & FULL_VALUES != 0;
            let new = if full { new } else { new_floor };
            let previous = if full { previous } else { previous_floor };
            call(
                e,
                cb.script,
                vec![form, index, previous.to_bits(), new.to_bits()],
            );
        }
    }
}

// ---- OnTakeBackItem ----

/// The reference the take-back package last took the extra data of (`pItemOwnerRef`), shared by
/// every thread's engine.
#[derive(Default)]
struct ItemOwner(Arc<AtomicU32>);

fn item_owner(e: &Engine) -> u32 {
    e.ext_get::<ItemOwner>()
        .map_or(0, |o| o.0.load(Ordering::Acquire))
}

/// At a new game and before a load ([`super::events::reset`]): the owner forgotten.
pub(super) fn forget_item_owner(e: &mut Engine) {
    if let Some(o) = e.ext_get::<ItemOwner>() {
        o.0.store(0, Ordering::Release);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// GetExtraDataListHook.
/// Before the take-back package takes the actor's extra data list (`005D43C0`; words: the actor):
/// the actor recorded as the items' owner. The exe's call follows.
fn item_owner_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    if let Some(o) = e.ext_get::<ItemOwner>() {
        o.0.store(w[0], Ordering::Release);
    }
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleTakeBackItem (its callbacks).
/// Before a stolen item is taken back (`004C37D0`; words: the reference it is taken from, the
/// item, the number, the other container): the owner is the other container when it is an actor,
/// else the recorded one; each callback whose filter has the item's base (index 0) and the owner
/// or its base (index 1), with the owner, the item and the number. No owner: nothing (5.28 reads
/// its id unchecked). The exe's call follows.
fn take_back_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (object, number, other) = (w[1], w[2], w[3]);
    let owner = if e.vcall(other, IS_ACTOR_SLOT, &[]).bool() {
        other
    } else {
        item_owner(e)
    };
    if owner == 0 {
        return None;
    }
    let base = e.mem.u32(owner + REF_BASE);
    for cb in callbacks(e, Event::TakeBackItem) {
        if cb.has_base(e, 0, object)
            && (cb.has(1, form_id(e, owner)) || cb.has(1, form_id(e, base)))
        {
            call(e, cb.script, vec![owner, object, number]);
        }
    }
    None
}

// ---- the seams and slots ----

/// The seams, each with its handler.
const SITES: [(SiteSlot, SiteFn); 3] = [
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x004c_b976),
        take_back_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0057_2ff1),
        limb_gone_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x008f_24a1),
        item_owner_site,
    ),
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Install (the
// limb, process level and take-back hooks).
/// From [`super::install`], with JohnnyGuitar answering "installed": the owner's store, the seams,
/// and the four moves' routines in the four vtables.
pub(super) fn install(e: &mut Engine) {
    // Made before the threads start: every thread's engine shares it.
    e.ext_free::<ItemOwner>();
    for (slot, handler) in SITES {
        e.on_site(slot, handler);
    }
    for (slot, _, routine, handler) in PROCESS_MOVES {
        for vtable in ACTOR_VTABLES {
            // nv-rs's own: an engine without the exe's data (a test's) has no vtable there.
            if e.mem.is_mapped(vtable + slot) {
                e.register(routine, handler);
                e.mem.set_u32(vtable + slot, routine);
            }
        }
    }
}
