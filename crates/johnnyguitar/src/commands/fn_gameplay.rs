//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the gameplay commands built so far: an
//! extra accuracy multiplier for an actor, an actor base, a combat style or a faction, set, read
//! and removed (`SetExtraAccuracyPenaltyMult`, `GetExtraAccuracyPenaltyMult`,
//! `RemoveExtraAccuracyPenaltyMult`, [`crate::systems::npc_accuracy`]); the Pip-Boy opened or
//! closed (`TogglePipBoy`); the camera shake (`SetCameraShake`); a reference's 3D pushed
//! (`SetVelEx`); the game's own body part highlights (`HighlightBodyPartAlt`,
//! `DeactivateAllHighlightsAlt`); the player's compass (`IsCompassHostile`); a theft alarm
//! (`SendStealingAlarm`); the save blockers (`ToggleDisableSaves`,
//! [`crate::systems::disabled_saves`]); and the player's always-run switch (`SetAlwaysRun`). The
//! other gameplay commands are built by topic in its submodules.

pub mod actors;
pub mod compass;
pub mod effects;
pub mod navmesh;
pub mod sounds;
pub mod weapons;

pub mod casino;
pub mod holotape;
pub mod menus_hud;
pub mod world;

use super::{console_echo, Handlers};
use crate::systems::{disabled_saves, form_id, npc_accuracy};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (TOGGLE_PIP_BOY, toggle_pip_boy, None),
    (SET_CAMERA_SHAKE, set_camera_shake, None),
    (SET_VEL_EX, set_vel_ex, None),
    (HIGHLIGHT_BODY_PART_ALT, highlight_body_part_alt, None),
    (DEACTIVATE_ALL_HIGHLIGHTS_ALT, deactivate_all_highlights_alt, None),
    (IS_COMPASS_HOSTILE, is_compass_hostile, None),
    (SEND_STEALING_ALARM, send_stealing_alarm, None),
    (TOGGLE_DISABLE_SAVES, toggle_disable_saves, None),
    (SET_ALWAYS_RUN, set_always_run, None),
    (SET_EXTRA_ACCURACY_PENALTY_MULT, set_extra_accuracy_penalty_mult, None),
    (REMOVE_EXTRA_ACCURACY_PENALTY_MULT, remove_extra_accuracy_penalty_mult, None),
    (GET_EXTRA_ACCURACY_PENALTY_MULT, get_extra_accuracy_penalty_mult, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const TOGGLE_PIP_BOY: u32 = 0x3109;
pub(crate) const SET_CAMERA_SHAKE: u32 = 0x3110;
pub(crate) const SET_VEL_EX: u32 = 0x3116;
pub(crate) const HIGHLIGHT_BODY_PART_ALT: u32 = 0x317a;
pub(crate) const DEACTIVATE_ALL_HIGHLIGHTS_ALT: u32 = 0x317b;
pub(crate) const IS_COMPASS_HOSTILE: u32 = 0x3187;
pub(crate) const SEND_STEALING_ALARM: u32 = 0x3199;
pub(crate) const TOGGLE_DISABLE_SAVES: u32 = 0x319e;
pub(crate) const SET_ALWAYS_RUN: u32 = 0x320b;
pub(crate) const SET_EXTRA_ACCURACY_PENALTY_MULT: u32 = 0x320f;
pub(crate) const REMOVE_EXTRA_ACCURACY_PENALTY_MULT: u32 = 0x3210;
pub(crate) const GET_EXTRA_ACCURACY_PENALTY_MULT: u32 = 0x3212;

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`) and the interface manager
/// (`InterfaceManager::GetSingleton`, `*011D8A80`).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
pub(crate) const INTERFACE_MANAGER: u32 = 0x011d_8a80;

/// `TESForm::IsActor` (vtable +0x100) and `TESObjectREFR::Get3D` (vtable +0x1D0).
pub(crate) const IS_ACTOR: u32 = 0x100;
pub(crate) const GET_3D: u32 = 0x1d0;

/// Whether the reference's `IsActor` answers true.
pub(crate) fn is_actor(e: &mut Engine, refr: u32) -> bool {
    e.vcall(refr, IS_ACTOR, &args![]).bool()
}

/// The form types (`TESForm +4`) the accuracy commands sort a form by: `TESNPC`, `TESCreature`,
/// `TESCombatStyle`, `TESFaction`.
const TES_NPC: u8 = 0x2a;
const TES_CREATURE: u8 = 0x2b;
const TES_COMBAT_STYLE: u8 = 0x4a;
const TES_FACTION: u8 = 0x08;

/// The accuracy table a form of type `kind` keys into, none for any other type.
fn accuracy_table(kind: u8) -> Option<usize> {
    match kind {
        TES_NPC | TES_CREATURE => Some(npc_accuracy::ACTOR_BASE),
        TES_COMBAT_STYLE => Some(npc_accuracy::COMBAT_STYLE),
        TES_FACTION => Some(npc_accuracy::FACTION),
        _ => None,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetExtraAccuracyPenaltyMult_Execute.
/// With a form read: an NPC's or creature's, a combat style's or a faction's multiplier (one below
/// `f32::EPSILON` in size becomes `f32::EPSILON`, JohnnyGuitar's `FLT_EPSILON + DBL_EPSILON` as a
/// float); any other form, a reference included, sets nothing. Without one (or a failed read): the
/// calling reference's multiplier, as read (1 when not), unclamped. The result 0.
fn set_extra_accuracy_penalty_mult(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let mut multiplier = read.float(0, 1.0);
    let form = read.form(1);
    if read.ok && form != 0 {
        if multiplier.abs() < f32::EPSILON {
            multiplier = f32::EPSILON;
        }
        if let Some(table) = accuracy_table(e.mem.u8(form + 4)) {
            let id = form_id(e, form);
            npc_accuracy::set(e, table, id, multiplier);
        }
    } else if a.this_obj != 0 {
        let id = form_id(e, a.this_obj);
        npc_accuracy::set(e, npc_accuracy::ACTOR_REF, id, multiplier);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_RemoveExtraAccuracyPenaltyMult_Execute.
/// With a form read: an NPC's or creature's, a combat style's or a faction's multiplier removed;
/// any other form, a reference included, removes nothing. Without one (or a failed read): the
/// calling reference's. The result 0.
fn remove_extra_accuracy_penalty_mult(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let form = read.form(0);
    if read.ok && form != 0 {
        if let Some(table) = accuracy_table(e.mem.u8(form + 4)) {
            let id = form_id(e, form);
            npc_accuracy::remove(e, table, id);
        }
    } else if a.this_obj != 0 {
        let id = form_id(e, a.this_obj);
        npc_accuracy::remove(e, npc_accuracy::ACTOR_REF, id);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetExtraAccuracyPenaltyMult_Execute.
/// With a form read: an NPC's or creature's, a combat style's or a faction's multiplier; without
/// one (or a failed read): the calling reference's. 1 for a form or reference that has none, and
/// for any other form (a reference given as the form included).
fn get_extra_accuracy_penalty_mult(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 1.0);
    let read = Read::of(e, &a);
    let form = read.form(0);
    let found = if read.ok && form != 0 {
        accuracy_table(e.mem.u8(form + 4))
            .and_then(|table| npc_accuracy::get(e, table, form_id(e, form)))
    } else if a.this_obj != 0 {
        npc_accuracy::get(e, npc_accuracy::ACTOR_REF, form_id(e, a.this_obj))
    } else {
        None
    };
    if let Some(multiplier) = found {
        a.set_result(e, f64::from(multiplier));
    }
    handled(true)
}

/// `InterfaceManager::pipBoyMode` (+0x4BC); `InterfaceManager::OpenPipBoy` (`0070F4E0`,
/// `thiscall`: the manager, 0, the menu) and `ClosePipBoy` (`0070F690`, `thiscall`: the manager, 0).
const PIP_BOY_MODE: u32 = 0x4bc;
const OPEN_PIP_BOY: u32 = 0x0070_f4e0;
const CLOSE_PIP_BOY: u32 = 0x0070_f690;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_TogglePipBoy_Execute.
/// The Pip-Boy opened on the menu given (0 none, 1002, 1003 or 1023; 0 when not read, as JG does
/// not test the read) while closed (mode 0), or closed while open (mode 3); the result 1 with an
/// interface manager whatever its mode. Any other menu: 0, nothing done.
fn toggle_pip_boy(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let tab = read.int(0, 0);
    a.set_result(e, 0.0);
    if matches!(tab, 0 | 1002 | 1003 | 1023) {
        let manager = e.mem.u32(INTERFACE_MANAGER);
        if manager != 0 {
            match e.mem.u32(manager + PIP_BOY_MODE) {
                0 => {
                    e.call(OPEN_PIP_BOY, &args![manager, 0u32, tab]);
                }
                3 => {
                    e.call(CLOSE_PIP_BOY, &args![manager, 0u32]);
                }
                _ => {}
            }
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

/// The camera shake's strength and time left (`011DFED4`, `011DFED8`), which the game's own
/// `CameraShake` sets.
const SHAKE_STRENGTH: u32 = 0x011d_fed4;
const SHAKE_TIME: u32 = 0x011d_fed8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCameraShake_Execute.
/// The camera shake's strength and time written as read; the result 1 (0 for a failed read, which
/// writes nothing).
fn set_camera_shake(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        e.mem.set_f32(SHAKE_STRENGTH, read.float(0, 0.0));
        e.mem.set_f32(SHAKE_TIME, read.float(1, 0.0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

/// The game's push of a 3D tree's rigid bodies (`0062B8D0`, `cdecl`: the node, the velocity, 1).
const SET_VELOCITY: u32 = 0x0062_b8d0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetVelEx_Execute.
/// The calling reference's 3D (`Get3D`, 0 without one, passed as JG passes it) given the velocity
/// read, through a point on the stack; the result 1 (0 for a failed read).
fn set_vel_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let velocity = [read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0)];
        let node = e.vcall(a.this_obj, GET_3D, &args![]).u32();
        e.with_stack(12, |e, point| {
            for (i, v) in velocity.into_iter().enumerate() {
                e.mem.set_f32(point.addr() + 4 * i as u32, v);
            }
            e.call(SET_VELOCITY, &args![node, point.addr(), 1u32]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

/// The game's own `HighlightBodyPart` and `DeactivateAllHighlights` executes (`005BB570`,
/// `005BB6C0`), which the two commands hand their arguments to.
const HIGHLIGHT_BODY_PART: u32 = 0x005b_b570;
const DEACTIVATE_ALL_HIGHLIGHTS: u32 = 0x005b_b6c0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_HighlightBodyPartAlt_Execute.
/// The game's `HighlightBodyPart` with this call's arguments, its answer returned.
fn highlight_body_part_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(HIGHLIGHT_BODY_PART, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_DeactivateAllHighlightsAlt_Execute.
/// The game's `DeactivateAllHighlights` with this call's arguments, its answer returned.
fn deactivate_all_highlights_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(DEACTIVATE_ALL_HIGHLIGHTS, w)
}

/// `PlayerCharacter::compassTargets` (+0xD48, a `tList<CompassTarget>*`); a `CompassTarget`'s
/// actor (+0) and its hostile byte (+4).
const COMPASS_TARGETS: u32 = 0xd48;
const TARGET_HOSTILE: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsCompassHostile_Execute.
/// 1 when the player's compass holds the calling reference as a hostile target, else 0; echoed
/// `IsCompassHostile >> %.f` in the console. The walk ends at a node with neither target nor next
/// (`tList::Iterator::End`); JG reads through an empty target before a next node, which here is
/// passed over, and through a missing player, which here answers 0.
fn is_compass_hostile(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let player = e.mem.u32(PLAYER);
    let mut hostile = false;
    let mut node = if player == 0 {
        0
    } else {
        e.mem.u32(player + COMPASS_TARGETS)
    };
    let mut walked = 0;
    while node != 0 && nvse::invref::list_step(e, &mut walked) {
        let (target, next) = (e.mem.u32(node), e.mem.u32(node + 4));
        if target == 0 && next == 0 {
            break;
        }
        if target != 0 && e.mem.u8(target + TARGET_HOSTILE) != 0 && e.mem.u32(target) == a.this_obj
        {
            hostile = true;
            break;
        }
        node = next;
    }
    let result = f64::from(u8::from(hostile));
    a.set_result(e, result);
    console_echo(e, "IsCompassHostile >> %.f", &args![result]);
    handled(true)
}

/// `TESObjectREFR::GetOwner` (`00567790`, `thiscall`); `Actor::StealAlarm` (`008BFA40`,
/// `thiscall`: the actor, the container, 0, 0, 1, the owner); `BaseExtraList::GetExtraData`
/// (`00410220`, `thiscall`: the list, the type) on a reference's extra list (+0x44):
/// `ExtraContainerChanges` (0x15, its `InventoryChanges` +0xC, whose `pItems` +0) and
/// `ExtraOwnership` (0x21, its owner +0xC); an `ItemChange`'s extra lists (+0) and object (+8).
const GET_OWNER: u32 = 0x0056_7790;
const STEAL_ALARM: u32 = 0x008b_fa40;
const GET_EXTRA_DATA: u32 = 0x0041_0220;
const REFR_EXTRA: u32 = 0x44;
const EXTRA_CONTAINER_CHANGES: u32 = 0x15;
const EXTRA_OWNERSHIP: u32 = 0x21;
const EXTRA_FIELD: u32 = 0xc;
const ITEM_EXTRA_LISTS: u32 = 0;
const ITEM_OBJECT: u32 = 8;

/// The items of a `BSSimpleList` from its first node, up to a node with neither item nor next
/// (`!iter->IsEmpty()`), empty items included.
fn simple_list(e: &Engine, first: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = first;
    let mut walked = 0;
    while node != 0 && nvse::invref::list_step(e, &mut walked) {
        let (item, next) = (e.mem.u32(node), e.mem.u32(node + 4));
        if item == 0 && next == 0 {
            break;
        }
        items.push(item);
        node = next;
    }
    items
}

/// Whether one of the calling actor's items has an extra list owned by a form of `owner`'s id.
fn carries_item_of(e: &mut Engine, actor: u32, owner: u32) -> bool {
    let changes = e
        .call(
            GET_EXTRA_DATA,
            &args![actor + REFR_EXTRA, EXTRA_CONTAINER_CHANGES],
        )
        .u32();
    if changes == 0 {
        return false;
    }
    let inventory = e.mem.u32(changes + EXTRA_FIELD);
    if inventory == 0 {
        return false;
    }
    let items = e.mem.u32(inventory);
    if items == 0 {
        return false;
    }
    let owner_id = form_id(e, owner);
    for entry in simple_list(e, items) {
        let lists = if entry == 0 {
            0
        } else {
            e.mem.u32(entry + ITEM_EXTRA_LISTS)
        };
        if lists == 0 || e.mem.u32(entry + ITEM_OBJECT) == 0 {
            continue;
        }
        for list in simple_list(e, lists) {
            if list == 0 {
                continue;
            }
            let ownership = e.call(GET_EXTRA_DATA, &args![list, EXTRA_OWNERSHIP]).u32();
            if ownership == 0 {
                continue;
            }
            let item_owner = e.mem.u32(ownership + EXTRA_FIELD);
            if item_owner != 0 && form_id(e, item_owner) == owner_id {
                return true;
            }
        }
    }
    false
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SendStealingAlarm_Execute.
/// For a calling actor and a container read: without the item check, the theft alarm for the
/// container's owner (none included) and the result 1; with it, only when the container has an
/// owner and one of the actor's items has an extra list owned by that owner (by form id): the alarm
/// for the owner and 1. Otherwise 0.
fn send_stealing_alarm(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if !is_actor(e, a.this_obj) {
        return handled(true);
    }
    let read = Read::of(e, &a);
    let container = read.form(0);
    if !read.ok || container == 0 {
        return handled(true);
    }
    let owner = e.call(GET_OWNER, &args![container]).u32();
    if read.int(1, 0) != 0 && (owner == 0 || !carries_item_of(e, a.this_obj, owner)) {
        return handled(true);
    }
    e.call(
        STEAL_ALARM,
        &args![a.this_obj, container, 0u32, 0u32, 1u32, owner],
    );
    a.set_result(e, 1.0);
    handled(true)
}

/// A form's compile index: the top byte of its id (`TESForm +0xC`).
const COMPILE_INDEX: u32 = 0xf;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ToggleDisableSaves_Execute.
/// The calling script's mod (its compile index, below 0xFF) blocks the kinds of save given (all
/// when not given) while the first integer is above 0, or blocks none otherwise
/// ([`disabled_saves::toggle`]); the result 1. A script of index 0xFF or a failed read: 0.
fn toggle_disable_saves(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let index = e.mem.u8(a.script + COMPILE_INDEX);
    a.set_result(e, 0.0);
    if index == 0xff {
        return handled(true);
    }
    let read = Read::of(e, &a);
    if read.ok {
        let disable = read.int(0, 1) as i32 > 0;
        disabled_saves::toggle(e, index, disable, read.int(1, disabled_saves::ALL));
        a.set_result(e, 1.0);
    }
    handled(true)
}

/// `PlayerCharacter::alwaysRun` (+0x651), `Actor::actorMover` (+0x190),
/// `PlayerMover::pcMovementFlags` (+0x94) and its run bit (0x200); `ActorMover::ForceMoveMode`
/// (vtable +0xC, a 16-bit argument).
const ALWAYS_RUN: u32 = 0x651;
const ACTOR_MOVER: u32 = 0x190;
const MOVEMENT_FLAGS: u32 = 0x94;
const RUN_FLAG: u32 = 0x200;
const FORCE_MOVE_MODE: u32 = 0xc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetAlwaysRun_Execute.
/// The player's always-run switch set by the first integer (above 0 on, 0 off; negative or not
/// read: nothing, the result 0); with a second integer not 0, the mover's movement flags with the
/// run bit set or cleared forced on it too. The result 1. JG reads through a missing player or
/// mover, which here does nothing (the result 0).
fn set_always_run(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let always_run = read.int(0, u32::MAX) as i32;
    let update_movement = read.int(1, 0);
    let player = e.mem.u32(PLAYER);
    if always_run <= -1 || player == 0 {
        return handled(true);
    }
    let on = always_run > 0;
    e.mem.set_u8(player + ALWAYS_RUN, u8::from(on));
    if update_movement != 0 {
        let mover = e.mem.u32(player + ACTOR_MOVER);
        if mover == 0 {
            return handled(true);
        }
        let mut flags = e.mem.u32(mover + MOVEMENT_FLAGS);
        if on {
            flags |= RUN_FLAG;
        } else {
            flags &= !RUN_FLAG;
        }
        e.vcall(mover, FORCE_MOVE_MODE, &args![flags & 0xffff]);
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "fn_gameplay_tests.rs"]
mod tests;
