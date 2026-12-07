//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the commands that act on an actor:
//! `Jump`, the removal of a set or forced actor value (`UnsetAV`, `UnforceAV`), the run speed
//! (`GetRunSpeed`), the health damage effect test (`HasHealthDamageEffect`), the player's
//! automatic movement (`SetAutoMove`), the forced movement flags (`SetActorMovementFlags`) and
//! the dialogue test (`IsInDialogueWithPlayer`).

use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (JUMP, jump, None),
    (UNSET_AV, unset_av, None),
    (UNFORCE_AV, unforce_av, None),
    (GET_RUN_SPEED, get_run_speed, None),
    (HAS_HEALTH_DAMAGE_EFFECT, has_health_damage_effect, None),
    (SET_AUTO_MOVE, set_auto_move, None),
    (SET_ACTOR_MOVEMENT_FLAGS, set_actor_movement_flags, None),
    (IS_IN_DIALOGUE_WITH_PLAYER, is_in_dialogue_with_player, Some(is_in_dialogue_with_player_eval)),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const JUMP: u32 = 0x310f;
pub(crate) const UNSET_AV: u32 = 0x3137;
pub(crate) const UNFORCE_AV: u32 = 0x3138;
pub(crate) const GET_RUN_SPEED: u32 = 0x3162;
pub(crate) const HAS_HEALTH_DAMAGE_EFFECT: u32 = 0x320a;
pub(crate) const SET_AUTO_MOVE: u32 = 0x320c;
pub(crate) const SET_ACTOR_MOVEMENT_FLAGS: u32 = 0x320d;
pub(crate) const IS_IN_DIALOGUE_WITH_PLAYER: u32 = 0x3249;

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`) and its `autoMove` byte (+0x652).
const PLAYER: u32 = 0x011d_ea3c;
const AUTO_MOVE: u32 = 0x652;

/// `Actor::magicTarget` (+0x94), `Actor::avOwner` (+0xA4), `MobileObject::baseProcess` (+0x68),
/// `Actor::actorMover` (+0x190), and the lists of forced (+0xD0) and set (+0xE0) actor values.
const MAGIC_TARGET: u32 = 0x94;
const AV_OWNER: u32 = 0xa4;
const BASE_PROCESS: u32 = 0x68;
const ACTOR_MOVER: u32 = 0x190;
const FORCED_AV_LIST: u32 = 0xd0;
const SET_AV_LIST: u32 = 0xe0;

/// `TESObjectREFR` slots: `TESForm::AddChange` (+0x48), `TESForm::IsActor` (+0x100),
/// `Actor::IsPlayerRef` (+0x360), and `MobileObject::Unk_95` (+0x254), the jump.
const ADD_CHANGE_SLOT: u32 = 0x48;
const IS_ACTOR_SLOT: u32 = 0x100;
const IS_PLAYER_REF_SLOT: u32 = 0x360;
const JUMP_SLOT: u32 = 0x254;
/// `ActorValueOwner::GetActorValueF` (+0xC, the float in st0), `BaseProcess::Unk_EC(avCode)`
/// (+0x3B0) and `ActorMover::ForceMoveMode(uint16_t)` (+0xC) and `ClearForcedMoveMode` (+0x10).
const GET_ACTOR_VALUE_SLOT: u32 = 0xc;
const PROCESS_UNK_EC_SLOT: u32 = 0x3b0;
const FORCE_MOVE_MODE_SLOT: u32 = 0xc;
const CLEAR_FORCED_MOVE_MODE_SLOT: u32 = 0x10;

/// The change flags `AddChange` records: a set actor value removed, a forced one removed.
const CHANGE_SET_AV: u32 = 0x40_0000;
const CHANGE_FORCED_AV: u32 = 0x80_0000;

/// The modifier lists' find (`00937760`, `thiscall`: list, actor value) and remove (`00937400`,
/// `thiscall`: list, entry; a null entry removes nothing).
const FIND_MODIFIER: u32 = 0x0093_7760;
const REMOVE_MODIFIER: u32 = 0x0093_7400;
/// `HandleActorValueChange` (`0066EE50`, `cdecl`: owner, actor value, old value, new value,
/// second owner).
const HANDLE_ACTOR_VALUE_CHANGE: u32 = 0x0066_ee50;
/// `Actor::GetRunSpeed` (`00884EB0`, `thiscall`, the float in st0).
const GET_RUN_SPEED_FN: u32 = 0x0088_4eb0;
/// `MagicTarget` health damage effect test (`00822E00`, `thiscall` on the magic target).
const HAS_HEALTH_DAMAGE_EFFECT_FN: u32 = 0x0082_2e00;
/// `Actor::IsInDialogueWithPlayer` (`00933840`, `thiscall`).
const IN_DIALOGUE_WITH_PLAYER: u32 = 0x0093_3840;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_Jump_Execute.
/// An actor (`IsActor`) makes `MobileObject::Unk_95`, its jump; any other reference does
/// nothing. The result is left alone.
fn jump(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if e.vcall(a.this_obj, IS_ACTOR_SLOT, &[]).bool() {
        e.vcall(a.this_obj, JUMP_SLOT, &[]);
    }
    handled(true)
}

/// What `UnsetAV` and `UnforceAV` share: for an actor (checked before the arguments are read)
/// and a read actor value, the entry for it in the actor's list `list` (+0xE0 or +0xD0) found
/// and removed, the change `change` recorded, a non-player actor's process told
/// (`BaseProcess::Unk_EC`, when it has one), and the value's change reported
/// (`HandleActorValueChange`) from the value read before to the value read after. The result 1
/// then, else 0.
fn remove_modifier(e: &mut Engine, w: &[u32], list: u32, change: u32) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let actor = a.this_obj;
    if e.vcall(actor, IS_ACTOR_SLOT, &[]).bool() {
        let read = Read::of(e, &a);
        if read.ok {
            let code = read.short(0, 0);
            let owner = actor + AV_OWNER;
            let old = e.vcall(owner, GET_ACTOR_VALUE_SLOT, &[code]).f32();
            let modifiers = actor + list;
            let entry = e.call(FIND_MODIFIER, &args![modifiers, code]).u32();
            e.call(REMOVE_MODIFIER, &args![modifiers, entry]);
            e.vcall(actor, ADD_CHANGE_SLOT, &[change]);
            if !e.vcall(actor, IS_PLAYER_REF_SLOT, &[]).bool() {
                let process = e.mem.u32(actor + BASE_PROCESS);
                if process != 0 {
                    e.vcall(process, PROCESS_UNK_EC_SLOT, &[code]);
                }
            }
            let new = e.vcall(owner, GET_ACTOR_VALUE_SLOT, &[code]).f32();
            e.call(
                HANDLE_ACTOR_VALUE_CHANGE,
                &args![owner, code, old, new, 0u32],
            );
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_UnsetAV_Execute.
/// Removes the actor value's entry from the actor's set list (+0xE0), recording change
/// 0x400000: see [`remove_modifier`].
fn unset_av(e: &mut Engine, w: &[u32]) -> Ret {
    remove_modifier(e, w, SET_AV_LIST, CHANGE_SET_AV)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_UnforceAV_Execute.
/// Removes the actor value's entry from the actor's forced list (+0xD0), recording change
/// 0x800000: see [`remove_modifier`].
fn unforce_av(e: &mut Engine, w: &[u32]) -> Ret {
    remove_modifier(e, w, FORCED_AV_LIST, CHANGE_FORCED_AV)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetRunSpeed_Execute.
/// The actor's run speed (`Actor::GetRunSpeed`, a float), echoed `GetRunSpeed >> %.2f`. 5.28
/// does not check that the reference is an actor.
fn get_run_speed(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let speed = f64::from(e.call(GET_RUN_SPEED_FN, &args![a.this_obj]).f32());
    a.set_result(e, speed);
    console_echo(e, "GetRunSpeed >> %.2f", &args![speed]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_HasHealthDamageEffect_Execute.
/// 1 when the test on the actor's magic target (+0x94) answers true, else 0. 5.28 does not
/// check that the reference is an actor.
fn has_health_damage_effect(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let has = e
        .call(
            HAS_HEALTH_DAMAGE_EFFECT_FN,
            &args![a.this_obj + MAGIC_TARGET],
        )
        .bool();
    a.set_result(e, f64::from(u8::from(has)));
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetAutoMove_Execute.
/// With a first argument above -1 (-1 when not read): the player's `autoMove` set when it is
/// above 0, else cleared, and the result 1; otherwise the result stays 0. 5.28 writes through
/// the player unchecked; without one nothing is set.
fn set_auto_move(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let auto_move = read.int(0, u32::MAX) as i32;
    let player = e.mem.u32(PLAYER);
    if auto_move > -1 && player != 0 {
        e.mem.set_u8(player + AUTO_MOVE, u8::from(auto_move > 0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetActorMovementFlags_Execute.
/// With a read flags argument (0 when not given): on the calling reference, or the player
/// without one, when it is an actor with an `actorMover`: nonzero flags go to the mover's
/// `ForceMoveMode` (their low 16 bits), zero to `ClearForcedMoveMode`; the result 1. Anything
/// else leaves the result 0. 5.28 reads the player unchecked; without one nothing is set.
fn set_actor_movement_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let flags = read.int(0, 0);
    if read.ok {
        let actor = if a.this_obj != 0 {
            a.this_obj
        } else {
            e.mem.u32(PLAYER)
        };
        if actor != 0 && e.vcall(actor, IS_ACTOR_SLOT, &[]).bool() {
            let mover = e.mem.u32(actor + ACTOR_MOVER);
            if mover != 0 {
                if flags != 0 {
                    e.vcall(mover, FORCE_MOVE_MODE_SLOT, &[flags & 0xffff]);
                } else {
                    e.vcall(mover, CLEAR_FORCED_MOVE_MODE_SLOT, &[]);
                }
                a.set_result(e, 1.0);
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsInDialogueWithPlayer_Eval; nvse/nvse/GameObjects.cpp: Actor::IsInDialogueWithPlayer.
/// 1 for a reference that is an actor in dialogue with the player (`00933840`), else 0.
fn in_dialogue_with_player(e: &mut Engine, this_obj: u32) -> f64 {
    if this_obj != 0 && e.vcall(this_obj, IS_ACTOR_SLOT, &[]).bool() {
        let in_dialogue = e.call(IN_DIALOGUE_WITH_PLAYER, &args![this_obj]).bool();
        f64::from(u8::from(in_dialogue))
    } else {
        0.0
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsInDialogueWithPlayer_Eval.
/// The condition: [`in_dialogue_with_player`] of the calling reference.
fn is_in_dialogue_with_player_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let answer = in_dialogue_with_player(e, a.this_obj);
    e.mem.set_f64(a.result, answer);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsInDialogueWithPlayer_Execute.
/// The same answer as the condition, for the script command.
fn is_in_dialogue_with_player(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let answer = in_dialogue_with_player(e, a.this_obj);
    a.set_result(e, answer);
    handled(true)
}

#[cfg(test)]
#[path = "actors_tests.rs"]
mod tests;
