//! Tests of `fn_gameplay`'s commands, called through their records (and their condition evals),
//! on forms built in the test's memory ([`crate::game::fixtures`]).

use super::*;
use crate::game::fixtures::{self, form, process, reference, ARMO, CELL, PROCESS_ANIM_ACTION, WEAP};
use crate::game::{TYPE_CREATURE, TYPE_FACTION, TYPE_NPC};
use crate::test_support::*;
use std::cell::RefCell;

fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    fixtures::install(&mut e);
    e
}

/// A weapon of `kind` with its two flag sets.
fn weapon(e: &mut Engine, kind: u8, flags1: u8, flags2: u32) -> u32 {
    let w = form(e, WEAP, 0x0001_0001);
    e.mem.set_u8(w + WEAPON_TYPE, kind);
    e.mem.set_u8(w + WEAPON_FLAGS_1, flags1);
    e.mem.set_u32(w + WEAPON_FLAGS_2, flags2);
    w
}

/// Each opcode is its `SO_fn_Gameplay` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (IS_WEAPON_MELEE, "IsWeaponMelee"),
        (IS_EQUIPPED_WEAPON_MELEE, "IsEquippedWeaponMelee"),
        (IS_EQUIPPED_WEAPON_RANGED, "IsEquippedWeaponRanged"),
        (GET_WEAPON_HAS_FLAG, "GetWeaponHasFlag"),
        (GET_ACTOR_HAS_BASE_FLAG, "GetActorHasBaseFlag"),
        (GET_LEVEL_UP_MENU_POINTS, "GetLevelUpMenuPoints"),
        (SET_WEAPON_FLAG, "SetWeaponFlag"),
        (SET_OWNERSHIP_TEMP, "SetOwnershipTemp"),
        (IS_AIMING, "IsAiming"),
        (IS_BLOCKING_OR_AIMING, "IsBlockingOrAiming"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "SO_fn_Gameplay"));
    }
}

/// IsWeaponMelee: types 0 to 2 are melee, of the weapon given or the calling reference's base
/// form; another form, or neither: 0. The execute answers the same, 0 for a failed read.
#[test]
fn weapon_melee_by_type() {
    let mut e = engine();
    for (kind, melee) in [(0, 1.0), (2, 1.0), (3, 0.0), (13, 0.0)] {
        let w = weapon(&mut e, kind, 0, 0);
        assert_eq!(eval(&mut e, IS_WEAPON_MELEE, 0, w, 0), melee, "type {kind}");
        let placed = reference(&mut e, w, false, 0x0003_0001);
        assert_eq!(eval(&mut e, IS_WEAPON_MELEE, placed, 0, 0), melee);
        script_ref(&mut e, 1, w);
        assert_eq!(
            call(&mut e, IS_WEAPON_MELEE, &[form_arg(1)]),
            (1, melee)
        );
        assert_eq!(call_on(&mut e, IS_WEAPON_MELEE, placed, &[]), (1, melee));
    }
    let armour = form(&mut e, ARMO, 0x0001_0002);
    assert_eq!(eval(&mut e, IS_WEAPON_MELEE, 0, armour, 0), 0.0);
    assert_eq!(eval(&mut e, IS_WEAPON_MELEE, 0, 0, 0), 0.0);
    assert_eq!(call(&mut e, IS_WEAPON_MELEE, &[]), (1, 0.0));
}

/// IsEquippedWeaponMelee: an actor's equipped melee weapon 1, a ranged one 0, no weapon 1 (the
/// fists); not an actor or no reference: 0. The execute answers as the eval.
#[test]
fn equipped_weapon_melee_or_the_fists() {
    let mut e = engine();
    let base = form(&mut e, TYPE_NPC, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    for (kind, melee) in [(1, 1.0), (3, 0.0)] {
        let w = weapon(&mut e, kind, 0, 0);
        process(&mut e, actor, w, false);
        assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_MELEE, actor, 0, 0), melee);
        assert_eq!(
            call_on(&mut e, IS_EQUIPPED_WEAPON_MELEE, actor, &[]),
            (1, melee)
        );
    }
    process(&mut e, actor, 0, false);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_MELEE, actor, 0, 0), 1.0);
    e.mem.set_u32(actor + crate::game::BASE_PROCESS, 0);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_MELEE, actor, 0, 0), 1.0);
    let thing = reference(&mut e, base, false, 0x0003_0002);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_MELEE, thing, 0, 0), 0.0);
    assert_eq!(call(&mut e, IS_EQUIPPED_WEAPON_MELEE, &[]), (1, 0.0));
}

/// IsEquippedWeaponRanged: types 3 to 13 are ranged, the rest (melee, unarmed, past 13) not; no
/// weapon, no process, not an actor or no reference: 0. The eval answers the same.
#[test]
fn equipped_weapon_ranged_by_type() {
    let mut e = engine();
    let base = form(&mut e, 0x2a, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    for (kind, ranged) in [(0, 0.0), (2, 0.0), (3, 1.0), (13, 1.0), (14, 0.0)] {
        let w = weapon(&mut e, kind, 0, 0);
        process(&mut e, actor, w, false);
        assert_eq!(
            call_on(&mut e, IS_EQUIPPED_WEAPON_RANGED, actor, &[]),
            (1, ranged),
            "type {kind}"
        );
        assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_RANGED, actor, 0, 0), ranged);
    }
    process(&mut e, actor, 0, false);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_RANGED, actor, 0, 0), 0.0);
    e.mem.set_u32(actor + crate::game::BASE_PROCESS, 0);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_RANGED, actor, 0, 0), 0.0);
    let w = weapon(&mut e, 5, 0, 0);
    let thing = reference(&mut e, w, false, 0x0003_0002);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_RANGED, thing, 0, 0), 0.0);
    assert_eq!(eval(&mut e, IS_EQUIPPED_WEAPON_RANGED, 0, 0, 0), 0.0);
}

/// GetWeaponHasFlag: flags 0-7 the first set's bits, 8-21 the second's 0-13, of the weapon given
/// or the calling reference's base; above 21, no weapon, or neither: 0.
#[test]
fn weapon_has_flag_reads_both_sets() {
    let mut e = engine();
    let w = weapon(&mut e, 3, 0b0000_0100, (1 << 13) | 1);
    for (flag, has) in [(2, 1.0), (3, 0.0), (8, 1.0), (9, 0.0), (21, 1.0), (22, 0.0)] {
        assert_eq!(eval(&mut e, GET_WEAPON_HAS_FLAG, 0, flag, w), has, "flag {flag}");
    }
    let r = reference(&mut e, w, false, 0x0003_0001);
    assert_eq!(eval(&mut e, GET_WEAPON_HAS_FLAG, r, 2, 0), 1.0);
    assert_eq!(eval(&mut e, GET_WEAPON_HAS_FLAG, 0, 2, 0), 0.0);
    let armor = form(&mut e, ARMO, 0x0001_0002);
    assert_eq!(eval(&mut e, GET_WEAPON_HAS_FLAG, 0, 2, armor), 0.0);

    script_ref(&mut e, 1, w);
    assert_eq!(
        call(&mut e, GET_WEAPON_HAS_FLAG, &[int(21), form_arg(1)]),
        (1, 1.0)
    );
    assert_eq!(call_on(&mut e, GET_WEAPON_HAS_FLAG, r, &[int(2)]), (1, 1.0));
    assert_eq!(call_on(&mut e, GET_WEAPON_HAS_FLAG, r, &[int(3)]), (1, 0.0));
    assert_eq!(call(&mut e, GET_WEAPON_HAS_FLAG, &[int(2)]), (1, 0.0));
}

/// SetWeaponFlag: a non-zero value sets the flag, 0 clears it, in the set the flag names, on the
/// weapon given or the calling reference's base; the result 1. A flag above 21 or no weapon:
/// nothing written, 0.
#[test]
fn set_weapon_flag_writes_one_bit() {
    let mut e = engine();
    let w = weapon(&mut e, 3, 0, 0);
    script_ref(&mut e, 1, w);
    assert_eq!(
        call(&mut e, SET_WEAPON_FLAG, &[int(1), int(5), form_arg(1)]),
        (1, 1.0)
    );
    assert_eq!(e.mem.u8(w + WEAPON_FLAGS_1), 0b10);
    call(&mut e, SET_WEAPON_FLAG, &[int(21), int(1), form_arg(1)]);
    assert_eq!(e.mem.u32(w + WEAPON_FLAGS_2), 1 << 13);
    let r = reference(&mut e, w, false, 0x0003_0001);
    assert_eq!(call_on(&mut e, SET_WEAPON_FLAG, r, &[int(1), int(0)]), (1, 1.0));
    assert_eq!(e.mem.u8(w + WEAPON_FLAGS_1), 0);
    assert_eq!(
        call(&mut e, SET_WEAPON_FLAG, &[int(22), int(1), form_arg(1)]),
        (1, 0.0)
    );
    assert_eq!(call(&mut e, SET_WEAPON_FLAG, &[int(1), int(1)]), (1, 0.0));
    let armor = form(&mut e, ARMO, 0x0001_0002);
    script_ref(&mut e, 2, armor);
    assert_eq!(
        call(&mut e, SET_WEAPON_FLAG, &[int(1), int(1), form_arg(2)]),
        (1, 0.0)
    );
    assert_eq!(e.mem.u8(armor + WEAPON_FLAGS_1), 0);
    assert_eq!(
        (e.mem.u8(w + WEAPON_FLAGS_1), e.mem.u32(w + WEAPON_FLAGS_2)),
        (0, 1 << 13)
    );
}

/// GetLevelUpMenuPoints: no menu -1; the skill points or perks to assign or assigned; the perks to
/// assign 0 while no perk is offered.
#[test]
fn level_up_menu_points() {
    let mut e = engine();
    assert_eq!(call(&mut e, GET_LEVEL_UP_MENU_POINTS, &[]), (1, -1.0));
    let menu = e.mem.alloc(0xcc);
    e.mem.set_u32(LEVEL_UP_MENU, menu);
    e.mem.set_u32(menu + ASSIGNED_SKILL_POINTS, 3);
    e.mem.set_u32(menu + ASSIGNED_PERKS, 1);
    e.mem.set_u32(menu + SKILL_POINTS_TO_ASSIGN, 7);
    e.mem.set_u32(menu + PERKS_TO_ASSIGN, 2);
    let points = |e: &mut Engine, perks, assigned| {
        call(e, GET_LEVEL_UP_MENU_POINTS, &[int(perks), int(assigned)]).1
    };
    assert_eq!(call(&mut e, GET_LEVEL_UP_MENU_POINTS, &[]).1, 7.0);
    assert_eq!(points(&mut e, 0, 1), 3.0);
    assert_eq!(points(&mut e, 1, 0), 0.0, "no perk offered");
    assert_eq!(points(&mut e, 1, 1), 1.0);
    e.mem.set_u32(menu + PERKS_LIST, 0x0004_0000);
    assert_eq!(points(&mut e, 2, 0), 2.0);
}

/// GetActorHasBaseFlag: flags 0-15 the low half's bits, 16-31 the high half's, of the actor
/// base given (an NPC or a creature) or the calling reference's base form; above 31, another
/// form, or neither: 0.
#[test]
fn actor_has_base_flag_reads_both_halves() {
    let mut e = engine();
    let npc = form(&mut e, TYPE_NPC, 0x0002_0001);
    e.mem.set_u32(npc + 0x34, 0x8001_0004);
    for (flag, has) in [(2, 1.0), (0, 0.0), (15, 0.0), (16, 1.0), (17, 0.0), (31, 1.0), (32, 0.0)] {
        assert_eq!(eval(&mut e, GET_ACTOR_HAS_BASE_FLAG, 0, flag, npc), has, "flag {flag}");
    }
    let actor = reference(&mut e, npc, true, 0x0003_0001);
    assert_eq!(eval(&mut e, GET_ACTOR_HAS_BASE_FLAG, actor, 31, 0), 1.0);
    let creature = form(&mut e, TYPE_CREATURE, 0x0002_0002);
    e.mem.set_u32(creature + 0x34, 1);
    script_ref(&mut e, 1, creature);
    assert_eq!(
        call(&mut e, GET_ACTOR_HAS_BASE_FLAG, &[int(0), form_arg(1)]),
        (1, 1.0)
    );
    assert_eq!(call_on(&mut e, GET_ACTOR_HAS_BASE_FLAG, actor, &[int(2)]), (1, 1.0));
    let w = weapon(&mut e, 0, 0xff, 0);
    assert_eq!(eval(&mut e, GET_ACTOR_HAS_BASE_FLAG, 0, 0, w), 0.0);
    assert_eq!(eval(&mut e, GET_ACTOR_HAS_BASE_FLAG, 0, 2, 0), 0.0);
}

thread_local! {
    static OWNED: RefCell<Vec<(u32, u32)>> = const { RefCell::new(Vec::new()) };
}

/// SetOwnershipTemp: the owner (the player's base without one; a reference's base form) must be
/// an NPC, a creature or a faction; it goes to the cell given, or else the calling reference,
/// through the game's setter (the list, the owner), the result 1. Another owner, or neither a
/// cell nor a reference: nothing, 0.
#[test]
fn ownership_goes_to_the_cell_or_the_reference() {
    let mut e = engine();
    e.register(SET_OWNERSHIP, |_, a| {
        OWNED.with(|o| o.borrow_mut().push((a[0], a[1])));
        Ret::default()
    });
    let owned = || OWNED.with(|o| o.borrow_mut().split_off(0));
    let player_base = form(&mut e, TYPE_NPC, 0x0000_0007);
    let player = reference(&mut e, player_base, true, 0x0000_0014);
    e.mem.set_u32(crate::game::PLAYER, player);
    let thing_base = form(&mut e, WEAP, 0x0001_0001);
    let thing = reference(&mut e, thing_base, false, 0x0003_0001);
    let list = thing + crate::game::REFR_EXTRA_LIST;

    assert_eq!(call_on(&mut e, SET_OWNERSHIP_TEMP, thing, &[]), (1, 1.0));
    assert_eq!(owned(), vec![(list, player_base)]);

    let faction = form(&mut e, TYPE_FACTION, 0x0002_0001);
    let cell = form(&mut e, CELL, 0x0004_0001);
    script_ref(&mut e, 1, faction);
    script_ref(&mut e, 2, cell);
    assert_eq!(
        call(&mut e, SET_OWNERSHIP_TEMP, &[form_arg(1), form_arg(2)]),
        (1, 1.0)
    );
    assert_eq!(owned(), vec![(cell + crate::game::CELL_EXTRA_LIST, faction)]);

    let creature = form(&mut e, TYPE_CREATURE, 0x0002_0002);
    let critter = reference(&mut e, creature, true, 0x0003_0002);
    script_ref(&mut e, 1, critter);
    script_ref(&mut e, 2, thing_base);
    assert_eq!(
        call_on(&mut e, SET_OWNERSHIP_TEMP, thing, &[form_arg(1), form_arg(2)]),
        (1, 1.0)
    );
    assert_eq!(owned(), vec![(list, creature)], "a reference's base; no cell");

    script_ref(&mut e, 1, thing_base);
    assert_eq!(
        call_on(&mut e, SET_OWNERSHIP_TEMP, thing, &[form_arg(1)]),
        (1, 0.0)
    );
    script_ref(&mut e, 1, faction);
    assert_eq!(call(&mut e, SET_OWNERSHIP_TEMP, &[form_arg(1)]), (1, 0.0));
    assert_eq!(owned(), vec![]);
}

/// IsBlockingOrAiming: an actor whose process aims, or whose animation action is blocking (7):
/// 1; another action 0; not an actor, no process or no reference: 0.
#[test]
fn blocking_or_aiming_asks_the_process() {
    let mut e = engine();
    let base = form(&mut e, TYPE_NPC, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    for (aiming, action, answer) in [(true, -1i16, 1.0), (false, 7, 1.0), (false, 6, 0.0), (false, -1, 0.0)] {
        let p = process(&mut e, actor, 0, aiming);
        e.mem.set_u16(p + PROCESS_ANIM_ACTION, action as u16);
        assert_eq!(
            call_on(&mut e, IS_BLOCKING_OR_AIMING, actor, &[]),
            (1, answer),
            "aiming {aiming}, action {action}"
        );
    }
    e.mem.set_u32(actor + crate::game::BASE_PROCESS, 0);
    assert_eq!(call_on(&mut e, IS_BLOCKING_OR_AIMING, actor, &[]), (1, 0.0));
    let thing = reference(&mut e, base, false, 0x0003_0002);
    let p = process(&mut e, thing, 0, true);
    e.mem.set_u16(p + PROCESS_ANIM_ACTION, 7);
    assert_eq!(call_on(&mut e, IS_BLOCKING_OR_AIMING, thing, &[]), (1, 0.0));
    assert_eq!(call(&mut e, IS_BLOCKING_OR_AIMING, &[]), (1, 0.0));
}

/// IsAiming: an actor's process's answer; not an actor, no process or no reference: 0.
#[test]
fn is_aiming_asks_the_process() {
    let mut e = engine();
    let base = form(&mut e, 0x2a, 0x0002_0001);
    let actor = reference(&mut e, base, true, 0x0003_0001);
    process(&mut e, actor, 0, true);
    assert_eq!(call_on(&mut e, IS_AIMING, actor, &[]), (1, 1.0));
    process(&mut e, actor, 0, false);
    assert_eq!(call_on(&mut e, IS_AIMING, actor, &[]), (1, 0.0));
    e.mem.set_u32(actor + crate::game::BASE_PROCESS, 0);
    assert_eq!(call_on(&mut e, IS_AIMING, actor, &[]), (1, 0.0));
    let thing = reference(&mut e, base, false, 0x0003_0002);
    process(&mut e, thing, 0, true);
    assert_eq!(call_on(&mut e, IS_AIMING, thing, &[]), (1, 0.0));
    assert_eq!(call(&mut e, IS_AIMING, &[]), (1, 0.0));
}
