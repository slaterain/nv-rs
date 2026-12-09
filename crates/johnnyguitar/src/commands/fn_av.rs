//! `JG/functions/fn_av.cpp` (JohnnyGuitar NVSE 5.28), the actor value commands built so far: an
//! actor value as the game thresholds it (`GetThresholdedActorValue`, alias `GetThresholdAV`); by
//! topic, the game's own commands taking the actor value as a number ([`alt`]).

pub mod alt;

use super::fn_gameplay::is_actor;
use super::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_THRESHOLDED_ACTOR_VALUE, get_thresholded_actor_value, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_THRESHOLDED_ACTOR_VALUE: u32 = 0x31a7;

/// `Actor::avOwner` (+0xA4) and `ActorValueOwner::GetThresholdedActorValue` (`0066EF50`,
/// `thiscall`: the owner, the actor value code; a float in `st0`).
const AV_OWNER: u32 = 0xa4;
const THRESHOLDED_ACTOR_VALUE: u32 = 0x0066_ef50;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_av.cpp:
// Cmd_GetThresholdedActorValue_Execute.
/// For a calling actor, the actor value read as the game thresholds it; echoed
/// `GetThresholdAV %d >> %.2f` in the console. Another reference or a failed read: 0.
fn get_thresholded_actor_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok && is_actor(e, a.this_obj) {
        let code = read.short(0, 0);
        let value = e
            .call(THRESHOLDED_ACTOR_VALUE, &args![a.this_obj + AV_OWNER, code])
            .f64();
        a.set_result(e, value);
        console_echo(e, "GetThresholdAV %d >> %.2f", &args![code, value]);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_av_tests.rs"]
mod tests;
