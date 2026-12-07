//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the effect commands: the time left of
//! an actor's nth temporary effect changed (`ModNthTempEffectTimeLeft`), the player's ingestible
//! effects listed with their time left (`GetTempIngestibleEffects`), and the effect shaders
//! playing on a reference listed (`GetPlayingEffectShaders`).

use crate::commands::{append_element, assign_array_result, create_array, Element, Handlers};
use engine_core::prelude::*;
use nvse::commands::{dynamic_cast, rtti, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (MOD_NTH_TEMP_EFFECT_TIME_LEFT, mod_nth_temp_effect_time_left, None),
    (GET_TEMP_INGESTIBLE_EFFECTS, get_temp_ingestible_effects, None),
    (GET_PLAYING_EFFECT_SHADERS, get_playing_effect_shaders, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const MOD_NTH_TEMP_EFFECT_TIME_LEFT: u32 = 0x3190;
pub(crate) const GET_TEMP_INGESTIBLE_EFFECTS: u32 = 0x3205;
pub(crate) const GET_PLAYING_EFFECT_SHADERS: u32 = 0x31bf;

/// `TESForm::IsActor`, the virtual slot at `+0x100`.
const IS_ACTOR: u32 = 0x100;
/// The pointer to the `PlayerCharacter` (`PlayerCharacter::GetSingleton`).
const PLAYER: u32 = 0x011d_ea3c;
/// `Actor::magicTarget` (+0x94), the `MagicTarget` base.
const MAGIC_TARGET: u32 = 0x94;
/// `MagicTarget::GetEffectList`, the virtual slot at `+0x08`: the actor's active effects, a
/// `tList<ActiveEffect>` whose first node is the list itself (0 for no list).
const GET_EFFECT_LIST: u32 = 0x08;
/// `ListNode`: the data (+0) and the next node (+4).
const NODE_DATA: u32 = 0;
const NODE_NEXT: u32 = 4;
/// `ActiveEffect::Remove(bool immediate)` (`0x00804210`, thiscall: one word).
const ACTIVE_EFFECT_REMOVE: u32 = 0x0080_4210;
/// `ActiveEffect`: `timeElapsed` (+0x04, float), `magicItem` (+0x08), `effectItem` (+0x0C),
/// `bActive` (+0x10), `bApplied` (+0x11), `bTerminated` (+0x13) and `duration` (+0x20, float).
const EFFECT_TIME_ELAPSED: u32 = 0x04;
const EFFECT_MAGIC_ITEM: u32 = 0x08;
const EFFECT_EFFECT_ITEM: u32 = 0x0c;
const EFFECT_ACTIVE: u32 = 0x10;
const EFFECT_APPLIED: u32 = 0x11;
const EFFECT_TERMINATED: u32 = 0x13;
const EFFECT_DURATION: u32 = 0x20;
/// `EffectItem`: `duration` (+0x08, an unsigned word) and `setting` (+0x14, the `EffectSetting`).
const ITEM_DURATION: u32 = 0x08;
const ITEM_SETTING: u32 = 0x14;
/// `EffectSetting`: `effectFlags` (+0x58) and `archtype` (+0x98, a byte).
const SETTING_FLAGS: u32 = 0x58;
const SETTING_ARCHTYPE: u32 = 0x98;
/// The setting flag an archtype 1 effect needs to count as temporary.
const SETTING_FLAG_TEMPORARY: u32 = 0x2000;
/// `TESForm::typeID` (+4) of an `AlchemyItem` (an ingestible).
const FORM_TYPE_ALCHEMY_ITEM: u8 = 0x2f;
/// The process lists singleton (`ProcessLists::GetSingleton`, the object itself) and its
/// `tempEffects` (+0x60), a `tList<BSTempEffect>` whose first node is the list itself.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const TEMP_EFFECTS: u32 = 0x60;
/// The vtable of `MagicShaderHitEffect` (`kVtbl_MagicShaderHitEffect`), what `IS_TYPE` compares.
const MAGIC_SHADER_HIT_EFFECT_VTABLE: u32 = 0x0107_b70c;
/// `MagicHitEffect`: `target` (+0x1C, a reference) and `flags` (+0x24, a byte; 1 is stopped);
/// `MagicShaderHitEffect::effectShader` (+0x30).
const HIT_EFFECT_TARGET: u32 = 0x1c;
const HIT_EFFECT_FLAGS: u32 = 0x24;
const HIT_EFFECT_STOPPED: u8 = 1;
const HIT_EFFECT_SHADER: u32 = 0x30;
/// `TESForm::refID` (+0x0C).
const FORM_ID: u32 = 0x0c;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// ValidTempEffect.
/// Whether the effect item is a temporary effect: it has a duration (above 0) and a base effect
/// whose archtype is 0, 1 with the effect flag 0x2000, 11 to 13, 24 or above 33.
fn valid_temp_effect(e: &Engine, item: u32) -> bool {
    if item == 0 || e.mem.u32(item + ITEM_DURATION) == 0 {
        return false;
    }
    let setting = e.mem.u32(item + ITEM_SETTING);
    if setting == 0 {
        return false;
    }
    let archtype = e.mem.u8(setting + SETTING_ARCHTYPE);
    archtype == 0
        || (archtype == 1 && e.mem.u32(setting + SETTING_FLAGS) & SETTING_FLAG_TEMPORARY != 0)
        || (11..14).contains(&archtype)
        || archtype == 24
        || archtype > 33
}

/// `actor->magicTarget.GetEffectList()`: the first node of the actor's active effects, 0 for no
/// list.
fn effect_list(e: &mut Engine, actor: u32) -> u32 {
    e.vcall(actor + MAGIC_TARGET, GET_EFFECT_LIST, &[]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ModNthTempEffectTimeLeft_Execute.
/// On an actor with an effect list: of its applied effects (`bApplied`) that are temporary
/// ([`valid_temp_effect`]) with a magic item that is a form, the one at the index (from 0): its
/// elapsed time moved back by the float (`timeElapsed += -time`, in single precision), the effect
/// removed at once (`ActiveEffect::Remove(true)`) when that passes its duration; the result 1.
/// Not an actor, no list, a failed read or no such effect: the result 0. An empty list is walked
/// as one node without data, which is skipped.
fn mod_nth_temp_effect_time_left(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (mut index, time) = (read.int(0, 0), read.float(1, 0.0));
    if !read.ok || !e.vcall(a.this_obj, IS_ACTOR, &[]).bool() {
        return handled(true);
    }
    let mut node = effect_list(e, a.this_obj);
    while node != 0 {
        let effect = e.mem.u32(node + NODE_DATA);
        node = e.mem.u32(node + NODE_NEXT);
        if effect == 0
            || e.mem.u8(effect + EFFECT_APPLIED) == 0
            || !valid_temp_effect(e, e.mem.u32(effect + EFFECT_EFFECT_ITEM))
        {
            continue;
        }
        let item = e.mem.u32(effect + EFFECT_MAGIC_ITEM);
        if dynamic_cast(e, item, rtti::MAGIC_ITEM, rtti::TES_FORM) == 0 {
            continue;
        }
        let this_one = index == 0;
        index = index.wrapping_sub(1);
        if this_one {
            let elapsed = e.mem.f32(effect + EFFECT_TIME_ELAPSED) + -time;
            e.mem.set_f32(effect + EFFECT_TIME_ELAPSED, elapsed);
            if elapsed > e.mem.f32(effect + EFFECT_DURATION) {
                e.call(ACTIVE_EFFECT_REMOVE, &args![effect, 1u32]);
            }
            a.set_result(e, 1.0);
            break;
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetTempIngestibleEffects_Execute.
/// An array of the player's ingestibles' temporary effects, each an array of [the ingestible
/// (the magic item's form, an `AlchemyItem`), its time left (duration minus elapsed, in single
/// precision), its duration]: of the player's active, unterminated effects with a temporary
/// effect item ([`valid_temp_effect`]) and a magic item, one entry per ingestible; a later effect
/// of one with a longer duration replaces the entry's two numbers. The array is created first and
/// is the result. JohnnyGuitar collects the entries in an `std::unordered_map` and walks it, in
/// an order the standard library chooses; here the entries are in the order their ingestibles
/// first appear in the effect list, which is deterministic and the order a script can rely on.
/// 5.28 reads the player and its effect list unchecked; with either missing the array is empty.
fn get_temp_ingestible_effects(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let outer = create_array(e, a.script);
    let mut entries: Vec<(u32, f32, f32)> = Vec::new();
    let player = e.mem.u32(PLAYER);
    let mut node = if player == 0 {
        0
    } else {
        effect_list(e, player)
    };
    while node != 0 {
        let effect = e.mem.u32(node + NODE_DATA);
        node = e.mem.u32(node + NODE_NEXT);
        if effect == 0
            || e.mem.u8(effect + EFFECT_ACTIVE) == 0
            || e.mem.u8(effect + EFFECT_TERMINATED) != 0
            || !valid_temp_effect(e, e.mem.u32(effect + EFFECT_EFFECT_ITEM))
        {
            continue;
        }
        let item = e.mem.u32(effect + EFFECT_MAGIC_ITEM);
        let form = dynamic_cast(e, item, rtti::MAGIC_ITEM, rtti::TES_FORM);
        if form == 0 || e.mem.u8(form + 4) != FORM_TYPE_ALCHEMY_ITEM {
            continue;
        }
        let duration = e.mem.f32(effect + EFFECT_DURATION);
        let left = duration - e.mem.f32(effect + EFFECT_TIME_ELAPSED);
        match entries.iter_mut().find(|entry| entry.0 == form) {
            Some(entry) if entry.2 < duration => (entry.1, entry.2) = (left, duration),
            Some(_) => {}
            None => entries.push((form, left, duration)),
        }
    }
    for (form, left, duration) in entries {
        let inner = create_array(e, a.script);
        append_element(e, inner, Element::Form(form));
        append_element(e, inner, Element::Number(f64::from(left)));
        append_element(e, inner, Element::Number(f64::from(duration)));
        append_element(e, outer, Element::Array(inner));
    }
    assign_array_result(e, &a, outer);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetPlayingEffectShaders_Execute.
/// An array (created first) of the effect shaders of the playing shader hit effects on the calling
/// reference: of the process lists' temporary effects those that are a `MagicShaderHitEffect` (its
/// vtable), not stopped (`flags` not 1) and on a target with the calling reference's form id, in
/// list order. The result is the array.
fn get_playing_effect_shaders(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let outer = create_array(e, a.script);
    let id = e.mem.u32(a.this_obj + FORM_ID);
    let mut node = PROCESS_LISTS + TEMP_EFFECTS;
    while node != 0 {
        let effect = e.mem.u32(node + NODE_DATA);
        node = e.mem.u32(node + NODE_NEXT);
        if effect == 0 || e.mem.u32(effect) != MAGIC_SHADER_HIT_EFFECT_VTABLE {
            continue;
        }
        let target = e.mem.u32(effect + HIT_EFFECT_TARGET);
        if e.mem.u8(effect + HIT_EFFECT_FLAGS) != HIT_EFFECT_STOPPED
            && target != 0
            && e.mem.u32(target + FORM_ID) == id
        {
            let shader = e.mem.u32(effect + HIT_EFFECT_SHADER);
            append_element(e, outer, Element::Form(shader));
        }
    }
    assign_array_result(e, &a, outer);
    handled(true)
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
