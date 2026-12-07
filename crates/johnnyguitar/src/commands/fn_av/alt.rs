//! `JG/functions/fn_av.cpp` (JohnnyGuitar NVSE 5.28): `GetActorValueAlt`, `ModActorValueAlt`,
//! `SetActorValueAlt`, `ForceActorValueAlt`, `DamageActorValueAlt` and `RestoreActorValueAlt`.
//! Each hands its eight words unchanged to the game's own actor value command, which reads the
//! arguments by JohnnyGuitar's parameters: the actor value is a number instead of a name.

use crate::commands::Handlers;
use engine_core::prelude::*;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_ACTOR_VALUE_ALT, get_actor_value_alt, None),
    (MOD_ACTOR_VALUE_ALT, mod_actor_value_alt, None),
    (SET_ACTOR_VALUE_ALT, set_actor_value_alt, None),
    (FORCE_ACTOR_VALUE_ALT, force_actor_value_alt, None),
    (DAMAGE_ACTOR_VALUE_ALT, damage_actor_value_alt, None),
    (RESTORE_ACTOR_VALUE_ALT, restore_actor_value_alt, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_ACTOR_VALUE_ALT: u32 = 0x3174;
pub(crate) const MOD_ACTOR_VALUE_ALT: u32 = 0x3175;
pub(crate) const SET_ACTOR_VALUE_ALT: u32 = 0x3176;
pub(crate) const FORCE_ACTOR_VALUE_ALT: u32 = 0x3177;
pub(crate) const DAMAGE_ACTOR_VALUE_ALT: u32 = 0x3178;
pub(crate) const RESTORE_ACTOR_VALUE_ALT: u32 = 0x3179;

/// The game's script command functions JohnnyGuitar calls (`Cmd_GetAV`, `Cmd_ModAV`,
/// `Cmd_SetAV`, `Cmd_ForceAV`, `Cmd_DamageAV`, `Cmd_RestoreAV`).
const CMD_GET_AV: u32 = 0x005b_d8a0;
const CMD_MOD_AV: u32 = 0x005b_de40;
const CMD_SET_AV: u32 = 0x005b_dcd0;
const CMD_FORCE_AV: u32 = 0x005b_e190;
const CMD_DAMAGE_AV: u32 = 0x005b_df20;
const CMD_RESTORE_AV: u32 = 0x005b_e080;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_GetActorValueAlt_Execute.
/// The game's `GetActorValue` command on the same call; its answer.
fn get_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_GET_AV, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_ModActorValueAlt_Execute.
/// The game's `ModActorValue` command on the same call; its answer.
fn mod_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_MOD_AV, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_SetActorValueAlt_Execute.
/// The game's `SetActorValue` command on the same call; its answer.
fn set_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_SET_AV, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_ForceActorValueAlt_Execute.
/// The game's `ForceActorValue` command on the same call; its answer.
fn force_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_FORCE_AV, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_DamageActorValueAlt_Execute.
/// The game's `DamageActorValue` command on the same call; its answer.
fn damage_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_DAMAGE_AV, w)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_RestoreActorValueAlt_Execute.
/// The game's `RestoreActorValue` command on the same call; its answer.
fn restore_actor_value_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.call(CMD_RESTORE_AV, w)
}

#[cfg(test)]
#[path = "alt_tests.rs"]
mod tests;
