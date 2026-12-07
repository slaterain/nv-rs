//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): factions and quests: the actor bases in a
//! faction (`GetFactionMembers`), a faction's flags (`GetFactionFlags`) and a quest's delay
//! (`GetQuestDelay`).

use super::super::{console_echo, Handlers};
use super::is_type;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::vars::{self, Key, Value};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_FACTION_MEMBERS, get_faction_members, None),
    (GET_FACTION_FLAGS, get_faction_flags, None),
    (GET_QUEST_DELAY, get_quest_delay, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_FACTION_MEMBERS: u32 = 0x313f;
pub(crate) const GET_FACTION_FLAGS: u32 = 0x31e0;
pub(crate) const GET_QUEST_DELAY: u32 = 0x3180;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_TESFaction`, `kVtbl_TESQuest`; each named so by its RTTI in the exe).
pub(crate) const VTBL_FACTION: u32 = 0x0104_98dc;
pub(crate) const VTBL_QUEST: u32 = 0x0104_ac44;

/// `TESFaction::factionFlags` (+0x34) and `TESQuest::questDelayTime` (+0x40), from
/// `nvse/nvse/GameForms.h` (JohnnyGuitar NVSE).
const FACTION_FLAGS: u32 = 0x34;
const QUEST_DELAY_TIME: u32 = 0x40;

/// `TESDataHandler::GetSingleton` (the pointer at `011C3F2C`), its `pObjects` (+4, a
/// `TESObjectList`: the count +0, the head object +4) and the objects' intrusive list node
/// (`TESObject::pNext`, +0x20).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const HANDLER_OBJECTS: u32 = 4;
const OBJECT_LIST_HEAD: u32 = 4;
const OBJECT_NEXT: u32 = 0x20;

/// A form's type byte (+4) and id (+0xC), and the types of the actor bases `IsActorBase` answers
/// true for (`TESNPC` 0x2A, `TESCreature` 0x2B).
const FORM_TYPE: u32 = 4;
const FORM_ID: u32 = 0xc;
const TYPE_NPC: u8 = 0x2a;
const TYPE_CREATURE: u8 = 0x2b;

/// `TESActorBase::baseData` (+0x30), its `factionList` (+0x2C, a `BSSimpleList<FactionRank*>`:
/// the head node in place, each node the item, then the next node) and `FactionRank`'s faction
/// (+0) and `cRank` (+4, signed).
const ACTOR_BASE_DATA: u32 = 0x30;
const FACTION_LIST: u32 = 0x2c;
const RANK_FACTION: u32 = 0;
const RANK_VALUE: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetFactionMembers_Execute.
/// The actor bases (NPCs and creatures) of the data handler's objects holding the faction at the
/// rank (-1 or none given: any), as an array of forms: a base once for each of its faction list
/// entries that matches. The array is made, and is the result, even for a missing faction (an
/// empty one).
fn get_faction_members(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let modi = vars::script_mod_index(e, a.script);
    let array = vars::create_array(e, vars::KEY_NUMBER, true, modi);
    a.set_result(e, f64::from(array));
    let read = Read::of(e, &a);
    let (faction, rank) = (read.form(0), read.int(1, u32::MAX) as i32);
    if !(read.ok && faction != 0) {
        return handled(true);
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let objects = e.mem.u32(handler + HANDLER_OBJECTS);
    let mut object = e.mem.u32(objects + OBJECT_LIST_HEAD);
    let mut count = 0u32;
    while object != 0 {
        let kind = e.mem.u8(object + FORM_TYPE);
        if kind == TYPE_NPC || kind == TYPE_CREATURE {
            let mut node = object + ACTOR_BASE_DATA + FACTION_LIST;
            while node != 0 && !(e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0) {
                let entry = e.mem.u32(node);
                node = e.mem.u32(node + 4);
                if entry != 0
                    && e.mem.u32(entry + RANK_FACTION) == faction
                    && (rank == -1 || rank == i32::from(e.mem.u8(entry + RANK_VALUE) as i8))
                {
                    let id = e.mem.u32(object + FORM_ID);
                    vars::set_element(e, array, &Key::Number(f64::from(count)), Value::Form(id));
                    count += 1;
                }
            }
        }
        object = e.mem.u32(object + OBJECT_NEXT);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetFactionFlags_Execute.
/// The faction's flags word as the result, echoed `GetFactionFlags >> %.f` in console mode. Not a
/// faction or none given: the result 0, no echo.
fn get_faction_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let faction = read.form(0);
    if read.ok && faction != 0 && is_type(e, faction, VTBL_FACTION) {
        let flags = f64::from(e.mem.u32(faction + FACTION_FLAGS));
        a.set_result(e, flags);
        console_echo(e, "GetFactionFlags >> %.f", &args![flags]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetQuestDelay_Execute.
/// The quest's delay time (seconds, a float) as the result, echoed `GetQuestDelay >> %.3f` in
/// console mode. Not a quest or none given: the result 0, no echo.
fn get_quest_delay(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let quest = read.form(0);
    if read.ok && quest != 0 && is_type(e, quest, VTBL_QUEST) {
        let delay = f64::from(e.mem.f32(quest + QUEST_DELAY_TIME));
        a.set_result(e, delay);
        console_echo(e, "GetQuestDelay >> %.3f", &args![delay]);
    }
    handled(true)
}

#[cfg(test)]
#[path = "factions_quests_tests.rs"]
mod tests;
