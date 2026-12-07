//! Tests of `actors`' commands, called through their records, with the game functions and the
//! actor's virtual slots they call stood in by recorders.

use super::*;
use crate::systems::test_forms::{engine, FALSE_FN, TRUE_FN};
use crate::test_support::{int, line, RESULT};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The calls the stand-ins recorded: a name and the argument words (the object first for a slot).
type Calls = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

const IS_PLAYER_FN: u32 = 0x0f10_1000;
const ADD_CHANGE_FN: u32 = 0x0f10_1010;
const JUMP_FN: u32 = 0x0f10_1020;
const AV_FN: u32 = 0x0f10_1030;
const UNK_EC_FN: u32 = 0x0f10_1040;
const FORCE_FN: u32 = 0x0f10_1050;
const CLEAR_FN: u32 = 0x0f10_1060;

/// An actor value argument as the compiler writes it: 16 bits.
fn av(code: u16) -> Vec<u8> {
    code.to_le_bytes().to_vec()
}

/// A stand-in at `at` that records its words under `name` and answers `ret`.
fn record(e: &mut Engine, calls: &Calls, at: u32, name: &'static str, ret: Ret) {
    let calls = calls.clone();
    e.register_double(at, move |_, a| {
        calls.borrow_mut().push((name, a.to_vec()));
        ret
    });
}

fn float_ret(v: f32) -> Ret {
    Ret {
        st0: f64::from(v),
        ..Ret::default()
    }
}

/// The calls recorded so far, taken.
fn took(calls: &Calls) -> Vec<(&'static str, Vec<u32>)> {
    calls.take()
}

/// An actor object (an actor when `is_actor`, the player's `IsPlayerRef` answering `player`)
/// whose slots record `add_change`, `jump` and `is_player`, whose value owner (+0xA4) answers 5.0
/// to its first `GetActorValueF` and 2.5 to the later ones (recorded as `av`), and whose process
/// (+0x68) records `unk_ec`.
fn an_actor(e: &mut Engine, calls: &Calls, is_actor: bool, player: bool) -> u32 {
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(vtable + 0xf0, TRUE_FN);
    e.mem.set_u32(
        vtable + IS_ACTOR_SLOT,
        if is_actor { TRUE_FN } else { FALSE_FN },
    );
    e.mem.set_u32(vtable + IS_PLAYER_REF_SLOT, IS_PLAYER_FN);
    e.mem.set_u32(vtable + ADD_CHANGE_SLOT, ADD_CHANGE_FN);
    e.mem.set_u32(vtable + JUMP_SLOT, JUMP_FN);
    let actor = e.mem.alloc(0x700);
    e.mem.set_u32(actor, vtable);
    let owner_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(owner_vtable + GET_ACTOR_VALUE_SLOT, AV_FN);
    e.mem.set_u32(actor + AV_OWNER, owner_vtable);
    let process_vtable = e.mem.alloc(0x400);
    e.mem
        .set_u32(process_vtable + PROCESS_UNK_EC_SLOT, UNK_EC_FN);
    let process = e.mem.alloc(0x40);
    e.mem.set_u32(process, process_vtable);
    e.mem.set_u32(actor + BASE_PROCESS, process);
    record(
        e,
        calls,
        IS_PLAYER_FN,
        "is_player",
        u32::from(player).into_ret(),
    );
    record(e, calls, ADD_CHANGE_FN, "add_change", Ret::default());
    record(e, calls, JUMP_FN, "jump", Ret::default());
    record(e, calls, UNK_EC_FN, "unk_ec", Ret::default());
    let reads = Rc::new(Cell::new(0usize));
    let log = calls.clone();
    e.register_double(AV_FN, move |_, a| {
        log.borrow_mut().push(("av", a.to_vec()));
        let n = reads.get();
        reads.set(n + 1);
        float_ret([5.0, 2.5][n.min(1)])
    });
    actor
}

/// The player singleton is `player` (0 for none).
fn set_player(e: &mut Engine, player: u32) {
    if !e.mem.is_mapped(PLAYER) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    e.mem.set_u32(PLAYER, player);
}

/// Runs `opcode`'s script command on `this` with `args`: the `al` and the result, which was
/// 9.0 before the call.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>], this: u32) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// The console prints made: the format and its double argument.
type Prints = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

/// The console prints made: the format and its double argument, with the console on.
fn console(e: &mut Engine) -> Prints {
    let printed = Rc::new(RefCell::new(Vec::new()));
    let log = printed.clone();
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    e.register_double(0x0071_d0a0, move |e, a| {
        let bits = u64::from(e.mem.u32(a[2])) | (u64::from(e.mem.u32(a[2] + 4)) << 32);
        log.borrow_mut()
            .push((e.mem.cstr(a[1]), f64::from_bits(bits)));
        Ret::default()
    });
    printed
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (JUMP, "Jump"),
        (UNSET_AV, "UnsetAV"),
        (UNFORCE_AV, "UnforceAV"),
        (GET_RUN_SPEED, "GetRunSpeed"),
        (HAS_HEALTH_DAMAGE_EFFECT, "HasHealthDamageEffect"),
        (SET_AUTO_MOVE, "SetAutoMove"),
        (SET_ACTOR_MOVEMENT_FLAGS, "SetActorMovementFlags"),
        (IS_IN_DIALOGUE_WITH_PLAYER, "IsInDialogueWithPlayer"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Jump on an actor calls slot 0x254 on it with no other word and leaves the result alone; on a
/// reference that is not an actor it calls nothing.
#[test]
fn jump_calls_the_actors_slot() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let actor = an_actor(&mut e, &calls, true, false);
    assert_eq!(run(&mut e, JUMP, &[], actor), (1, 9.0));
    assert_eq!(took(&calls), [("jump", vec![actor])]);
    let thing = an_actor(&mut e, &calls, false, false);
    assert_eq!(run(&mut e, JUMP, &[], thing), (1, 9.0));
    assert!(took(&calls).is_empty());
}

/// UnsetAV and UnforceAV on a non-player actor with a process: the value read, the entry found
/// and removed in the actor's list (+0xE0 set, +0xD0 forced), the change (0x400000 set, 0x800000
/// forced) recorded, the process told, the value read again and the change reported with both
/// (floats one word each) and a null last word; the result 1.
#[test]
fn unsetting_and_unforcing_remove_the_entry() {
    for (opcode, list, change) in [(UNSET_AV, 0xe0, 0x40_0000), (UNFORCE_AV, 0xd0, 0x80_0000)] {
        let (mut e, _) = engine(true);
        let calls = Calls::default();
        let actor = an_actor(&mut e, &calls, true, false);
        let owner = actor + 0xa4;
        let process = e.mem.u32(actor + 0x68);
        record(&mut e, &calls, FIND_MODIFIER, "find", 0x77u32.into_ret());
        record(&mut e, &calls, REMOVE_MODIFIER, "remove", Ret::default());
        record(
            &mut e,
            &calls,
            HANDLE_ACTOR_VALUE_CHANGE,
            "handle",
            Ret::default(),
        );
        assert_eq!(run(&mut e, opcode, &[av(0x10)], actor), (1, 1.0));
        assert_eq!(
            took(&calls),
            [
                ("av", vec![owner, 0x10]),
                ("find", vec![actor + list, 0x10]),
                ("remove", vec![actor + list, 0x77]),
                ("add_change", vec![actor, change]),
                ("is_player", vec![actor]),
                ("unk_ec", vec![process, 0x10]),
                ("av", vec![owner, 0x10]),
                (
                    "handle",
                    vec![owner, 0x10, 5.0f32.to_bits(), 2.5f32.to_bits(), 0]
                ),
            ]
        );
    }
}

/// UnsetAV on the player, or on an actor without a process, does not tell a process; the rest
/// is the same and the result 1.
#[test]
fn unsetting_tells_no_process_for_the_player_or_without_one() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    record(&mut e, &calls, FIND_MODIFIER, "find", 0u32.into_ret());
    record(&mut e, &calls, REMOVE_MODIFIER, "remove", Ret::default());
    record(
        &mut e,
        &calls,
        HANDLE_ACTOR_VALUE_CHANGE,
        "handle",
        Ret::default(),
    );
    for (player, with_process) in [(true, true), (false, false)] {
        let actor = an_actor(&mut e, &calls, true, player);
        if !with_process {
            e.mem.set_u32(actor + 0x68, 0);
        }
        assert_eq!(run(&mut e, UNSET_AV, &[av(0x10)], actor), (1, 1.0));
        let names: Vec<_> = took(&calls).iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "av",
                "find",
                "remove",
                "add_change",
                "is_player",
                "av",
                "handle"
            ]
        );
    }
}

/// UnsetAV and UnforceAV on a reference that is not an actor: nothing is called and the result
/// is 0. (An actor value argument is read as it stands, so only an inline expression fails it.)
#[test]
fn unsetting_fails_without_an_actor() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let thing = an_actor(&mut e, &calls, false, false);
    let actor = an_actor(&mut e, &calls, true, false);
    for opcode in [UNSET_AV, UNFORCE_AV] {
        assert_eq!(run(&mut e, opcode, &[av(0x10)], thing), (1, 0.0));
    }
    assert!(took(&calls).is_empty());
}

/// GetRunSpeed: the float the game function answers for the reference (its only word), the
/// result, echoed `GetRunSpeed >> %.2f` in console mode and not printed otherwise.
#[test]
fn get_run_speed_answers_and_echoes() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let actor = an_actor(&mut e, &calls, true, false);
    record(&mut e, &calls, GET_RUN_SPEED_FN, "speed", float_ret(1.5));
    assert_eq!(run(&mut e, GET_RUN_SPEED, &[], actor), (1, 1.5));
    assert_eq!(took(&calls), [("speed", vec![actor])]);
    let printed = console(&mut e);
    assert_eq!(run(&mut e, GET_RUN_SPEED, &[], actor), (1, 1.5));
    assert_eq!(
        printed.borrow().as_slice(),
        [(b"GetRunSpeed >> %.2f".to_vec(), 1.5)]
    );
}

/// HasHealthDamageEffect: the test is made on the actor's magic target (+0x94, its only word),
/// and its low byte is the result, 1 or 0.
#[test]
fn has_health_damage_effect_tests_the_magic_target() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let actor = an_actor(&mut e, &calls, true, false);
    for (answer, result) in [(1u32, 1.0), (0x100, 0.0), (0xff, 1.0)] {
        record(
            &mut e,
            &calls,
            HAS_HEALTH_DAMAGE_EFFECT_FN,
            "effect",
            answer.into_ret(),
        );
        assert_eq!(
            run(&mut e, HAS_HEALTH_DAMAGE_EFFECT, &[], actor),
            (1, result)
        );
        assert_eq!(took(&calls), [("effect", vec![actor + 0x94])]);
    }
}

/// SetAutoMove: the player's byte at +0x652 is 1 for a first argument above 0, 0 for 0, and the
/// result 1; -1 or no argument leaves both alone (the result 0); without a player nothing is
/// written.
#[test]
fn set_auto_move_sets_the_players_byte() {
    let (mut e, _) = engine(true);
    let player = e.mem.alloc(0x700);
    set_player(&mut e, player);
    assert_eq!(run(&mut e, SET_AUTO_MOVE, &[int(5)], 0), (1, 1.0));
    assert_eq!(e.mem.u8(player + 0x652), 1);
    assert_eq!(run(&mut e, SET_AUTO_MOVE, &[int(-1)], 0), (1, 0.0));
    assert_eq!(run(&mut e, SET_AUTO_MOVE, &[], 0), (1, 0.0));
    assert_eq!(e.mem.u8(player + 0x652), 1);
    assert_eq!(run(&mut e, SET_AUTO_MOVE, &[int(0)], 0), (1, 1.0));
    assert_eq!(e.mem.u8(player + 0x652), 0);
    set_player(&mut e, 0);
    assert_eq!(run(&mut e, SET_AUTO_MOVE, &[int(1)], 0), (1, 0.0));
}

/// An actor with an `actorMover` (+0x190) whose slots record `force` and `clear`.
fn mover_actor(e: &mut Engine, calls: &Calls) -> (u32, u32) {
    let actor = an_actor(e, calls, true, false);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + FORCE_MOVE_MODE_SLOT, FORCE_FN);
    e.mem
        .set_u32(vtable + CLEAR_FORCED_MOVE_MODE_SLOT, CLEAR_FN);
    let mover = e.mem.alloc(0x40);
    e.mem.set_u32(mover, vtable);
    e.mem.set_u32(actor + 0x190, mover);
    record(e, calls, FORCE_FN, "force", Ret::default());
    record(e, calls, CLEAR_FN, "clear", Ret::default());
    (actor, mover)
}

/// SetActorMovementFlags on an actor with a mover: nonzero flags go to `ForceMoveMode` as their
/// low 16 bits (0x10000 is nonzero, so it forces 0), zero to `ClearForcedMoveMode` with no word;
/// the result 1.
#[test]
fn movement_flags_force_or_clear_the_mode() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let (actor, mover) = mover_actor(&mut e, &calls);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x1234_0201)], actor),
        (1, 1.0)
    );
    assert_eq!(took(&calls), [("force", vec![mover, 0x0201])]);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x1_0000)], actor),
        (1, 1.0)
    );
    assert_eq!(took(&calls), [("force", vec![mover, 0])]);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0)], actor),
        (1, 1.0)
    );
    assert_eq!(took(&calls), [("clear", vec![mover])]);
}

/// SetActorMovementFlags without a calling reference acts on the player; a reference that is not
/// an actor, an actor without a mover, a failed read and no player each call nothing and leave
/// the result 0.
#[test]
fn movement_flags_default_to_the_player_and_fail_quietly() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let (player, mover) = mover_actor(&mut e, &calls);
    set_player(&mut e, player);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x20)], 0),
        (1, 1.0)
    );
    assert_eq!(took(&calls), [("force", vec![mover, 0x20])]);
    let thing = an_actor(&mut e, &calls, false, false);
    let bare = an_actor(&mut e, &calls, true, false);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x20)], thing),
        (1, 0.0)
    );
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x20)], bare),
        (1, 0.0)
    );
    // A global by script reference 0 (none): the read fails.
    let unreadable = vec![b'G', 0, 0];
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[unreadable], 0),
        (1, 0.0)
    );
    set_player(&mut e, 0);
    assert_eq!(
        run(&mut e, SET_ACTOR_MOVEMENT_FLAGS, &[int(0x20)], 0),
        (1, 0.0)
    );
    assert!(took(&calls).is_empty());
}

/// IsInDialogueWithPlayer, as the script command and as the condition: an actor's answer from
/// `00933840` (its only word), 1 or 0; a reference that is not an actor, or none, answers 0
/// without the call; the result is written over what it held.
#[test]
fn dialogue_with_the_player_is_the_games_answer() {
    let (mut e, _) = engine(true);
    let calls = Calls::default();
    let actor = an_actor(&mut e, &calls, true, false);
    let thing = an_actor(&mut e, &calls, false, false);
    let eval = nvse::table::eval_address(IS_IN_DIALOGUE_WITH_PLAYER);
    for (answer, result) in [(1u32, 1.0), (0, 0.0)] {
        record(
            &mut e,
            &calls,
            IN_DIALOGUE_WITH_PLAYER,
            "dialogue",
            answer.into_ret(),
        );
        assert_eq!(
            run(&mut e, IS_IN_DIALOGUE_WITH_PLAYER, &[], actor),
            (1, result)
        );
        e.mem.set_f64(RESULT, 9.0);
        e.call(eval, &[actor, 0, 0, RESULT]);
        assert_eq!(e.mem.f64(RESULT), result);
        assert_eq!(
            took(&calls),
            [("dialogue", vec![actor]), ("dialogue", vec![actor])]
        );
    }
    for this in [thing, 0] {
        assert_eq!(run(&mut e, IS_IN_DIALOGUE_WITH_PLAYER, &[], this), (1, 0.0));
        e.mem.set_f64(RESULT, 9.0);
        e.call(eval, &[this, 0, 0, RESULT]);
        assert_eq!(e.mem.f64(RESULT), 0.0);
    }
    assert!(took(&calls).is_empty());
}
