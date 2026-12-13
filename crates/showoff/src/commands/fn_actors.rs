//! `SHOWOFF-NVSE/functions/SO_fn_Actors.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built so
//! far: whether the player carries more than they can (`GetIsPlayerOverencumbered`).

use super::Handlers;
use crate::game::{self, AV_OWNER, MAX_CARRY_WEIGHT};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_IS_PLAYER_OVERENCUMBERED, Some(get_is_player_overencumbered), Some(get_is_player_overencumbered_eval)),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_IS_PLAYER_OVERENCUMBERED: u32 = 0x3d3c;

/// The exe's god mode test (`0x9526B0`, `cdecl`), the player's `ActorValueOwner`'s
/// `GetActorValueInt` (vtable +8), and the inventory weight's code (`kAVCode_InventoryWeight`,
/// 0x2E).
const IS_GOD_MODE: u32 = 0x0095_26b0;
const GET_ACTOR_VALUE_INT: u32 = 8;
const INVENTORY_WEIGHT: u32 = 0x2e;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Actors.h:
// Cmd_GetIsPlayerOverencumbered_Eval, which does what the exe's
// PlayerCharacter::GetIsOverencumbered (00954cc0) does, with god mode's test skipped on request.
/// 1 when the player's carry weight (perks applied) is below their inventory weight; 0 otherwise,
/// and 0 in god mode unless `ignore_god_mode`.
fn overencumbered(e: &mut Engine, ignore_god_mode: bool) -> f64 {
    if !ignore_god_mode && e.call(IS_GOD_MODE, &args![]).bool() {
        return 0.0;
    }
    let player = e.mem.u32(game::PLAYER);
    let weight = e
        .vcall(
            player + AV_OWNER,
            GET_ACTOR_VALUE_INT,
            &args![INVENTORY_WEIGHT],
        )
        .i32();
    let max = e.call(MAX_CARRY_WEIGHT, &args![player]).f64();
    f64::from(u8::from(max < f64::from(weight)))
}

fn get_is_player_overencumbered_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = overencumbered(e, a.arg1 != 0);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Actors.h:
// Cmd_GetIsPlayerOverencumbered_Execute.
/// The optional "ignore god mode" read (0 without it, or when the read fails), then the eval's
/// answer.
fn get_is_player_overencumbered(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let v = overencumbered(e, read.int(0, 0) != 0);
    a.set_result(e, v);
    handled(true)
}

#[cfg(test)]
#[path = "fn_actors_tests.rs"]
mod tests;
