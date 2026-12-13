//! Tests of `fn_event::actors`' commands, the limb and take-back seams, the process level moves'
//! routines and the NPC part of the actor value change (with `fn_event`'s test helpers).

use super::*;
use actors::{
    PROCESS_MOVES, SET_ON_LIMB_GONE, SET_ON_NPC_ACTOR_VALUE_CHANGE, SET_ON_PROCESS_LEVEL_CHANGE,
    SET_ON_TAKE_BACK_ITEM,
};

/// The vtables of `PlayerCharacter`, `Creature`, `Character` and `Actor`.
const ACTOR_VTABLES: [u32; 4] = [0x0108_aa3c, 0x0108_70ac, 0x0108_6a6c, 0x0108_4254];
/// `BaseExtraList::GetByType` (`00410220`).
const GET_BY_TYPE: u32 = 0x0041_0220;
/// Where the tests' `GetByType` stand-in reads the extra it answers.
const LEVELED_EXTRA: u32 = 0x0300_e010;

/// The four commands are the slots of their names.
#[test]
fn the_actor_opcodes_are_their_handlers() {
    for (opcode, name) in [
        (SET_ON_LIMB_GONE, "SetJohnnyOnLimbGoneEventHandler"),
        (
            SET_ON_PROCESS_LEVEL_CHANGE,
            "SetOnProcessLevelChangeEventHandler",
        ),
        (SET_ON_TAKE_BACK_ITEM, "SetOnTakeBackItemEventHandler"),
        (
            SET_ON_NPC_ACTOR_VALUE_CHANGE,
            "SetOnNPCActorValueChangeEventHandler",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Without the row the commands have no record, the seams no handler and the actors' vtables keep
/// their moves; with it each move's slot holds its routine in all four.
#[test]
fn the_actor_events_need_the_row() {
    let mut e = game(false);
    assert_eq!(nvse::table::record_of(&e, SET_ON_LIMB_GONE), 0);
    assert_eq!(e.site(0x0057_2ff1, &[0, 0, 0, 0]), None);
    assert_eq!(e.site(0x008f_24a1, &[0]), None);
    for vtable in ACTOR_VTABLES {
        for (slot, _, routine, _) in PROCESS_MOVES {
            assert_ne!(e.mem.u32(vtable + slot), routine);
        }
    }
    let e = game(true);
    for vtable in ACTOR_VTABLES {
        for (slot, _, routine, _) in PROCESS_MOVES {
            assert_eq!(e.mem.u32(vtable + slot), routine);
            assert!(e.is_registered(routine));
        }
    }
}

/// SetJohnnyOnLimbGoneEventHandler: before the dismemberment, the callbacks whose filter has the
/// actor or its base and the limb (-1: every limb), with the actor and the limb (no filter: every
/// actor and limb). A new game drops the callbacks.
#[test]
fn limb_gone_filters_the_actor_and_the_limb() {
    let mut e = game(true);
    let by_ref = script(&mut e, 0x0100_0801);
    let by_base = script(&mut e, 0x0100_0802);
    let any_actor = script(&mut e, 0x0100_0803);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let other = actor(&mut e, 0x0002_0002, base, b"Other");
    command(
        &mut e,
        SET_ON_LIMB_GONE,
        &[by_ref, doc],
        &[int(1), form_arg(1), int(0), form_arg(2), int(3)],
    );
    command(
        &mut e,
        SET_ON_LIMB_GONE,
        &[by_base, base],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    command(
        &mut e,
        SET_ON_LIMB_GONE,
        &[any_actor],
        &[int(1), form_arg(1)],
    );
    frame(&mut e);
    let limbs = 0x0300_e800;
    assert_eq!(e.site(0x0057_2ff1, &[limbs, doc, 3, 0]), None);
    assert_eq!(
        calls(),
        [
            (by_ref, vec![doc, 3]),
            (by_base, vec![doc, 3]),
            (any_actor, vec![doc, 3])
        ]
    );
    e.site(0x0057_2ff1, &[limbs, doc, 5, 1]);
    assert_eq!(
        calls(),
        [(by_base, vec![doc, 5]), (any_actor, vec![doc, 5])]
    );
    e.site(0x0057_2ff1, &[limbs, other, 3, 0]);
    assert_eq!(
        calls(),
        [(by_base, vec![other, 3]), (any_actor, vec![other, 3])]
    );
    message(&mut e, msg::NEW_GAME);
    e.site(0x0057_2ff1, &[limbs, doc, 3, 0]);
    assert!(calls().is_empty(), "dropped at a new game");
}

/// An actor of `vtable` with a process at level `level` (`baseProcess` +0x68, its level +0x28),
/// of base `base`.
fn processed_actor(e: &mut Engine, vtable: u32, id: u32, base: u32, level: u32) -> u32 {
    let a = form(e, 0x3b, id);
    e.mem.set_u32(a, vtable);
    e.mem.set_u32(a + 0x20, base);
    let process = e.mem.alloc(0x40);
    e.mem.set_u32(process + 0x28, level);
    e.mem.set_u32(a + 0x68, process);
    a
}

/// SetOnProcessLevelChangeEventHandler: a move through the actor's vtable runs the exe's move, and
/// when the level changed, calls the callbacks whose filter has the actor or its base (its
/// leveled creature's original base for a base made in game) and the new level, with the actor
/// and the old and new levels; it answers the move's answer. No process: true, no move.
#[test]
fn process_level_moves_fire_on_a_change() {
    let mut e = game(true);
    thread_local! {
        static LOOKUPS: RefCell<Vec<(u32, u32)>> = const { RefCell::new(Vec::new()) };
    }
    // Each move puts the actor's process at the level in the word at +0x40 of the actor, and
    // answers 7.
    for (_, own, _, _) in PROCESS_MOVES {
        let mv: AbiFn = |e, w| {
            let level = e.mem.u32(w[0] + 0x40);
            e.mem.set_u32(e.mem.u32(w[0] + 0x68) + 0x28, level);
            7u32.into_ret()
        };
        e.register(own, mv);
    }
    e.register(GET_BY_TYPE, |e, w| {
        LOOKUPS.with(|l| l.borrow_mut().push((w[0], w[1])));
        e.mem.u32(LEVELED_EXTRA).into_ret()
    });
    let to_high = script(&mut e, 0x0100_0801);
    let by_base = script(&mut e, 0x0100_0802);
    let by_original = script(&mut e, 0x0100_0803);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let created = form(&mut e, 0x2a, 0xff00_0001);
    let original = form(&mut e, 0x2a, 0x0001_0002);
    let doc = processed_actor(&mut e, ACTOR_VTABLES[2], 0x0002_0001, base, 3);
    let leveled = processed_actor(&mut e, ACTOR_VTABLES[1], 0x0002_0002, created, 3);
    command(
        &mut e,
        SET_ON_PROCESS_LEVEL_CHANGE,
        &[to_high, doc],
        &[int(1), form_arg(1), int(0), form_arg(2), int(0)],
    );
    command(
        &mut e,
        SET_ON_PROCESS_LEVEL_CHANGE,
        &[by_base, base],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    command(
        &mut e,
        SET_ON_PROCESS_LEVEL_CHANGE,
        &[by_original, original],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);

    e.mem.set_u32(doc + 0x40, 0);
    assert_eq!(e.vcall(doc, 0x240, &[]).u32(), 7);
    assert_eq!(
        calls(),
        [(to_high, vec![doc, 3, 0]), (by_base, vec![doc, 3, 0])]
    );
    e.mem.set_u32(doc + 0x40, 2);
    e.vcall(doc, 0x248, &[]);
    assert_eq!(calls(), [(by_base, vec![doc, 0, 2])]);
    e.vcall(doc, 0x24c, &[]);
    assert!(calls().is_empty(), "no change");

    // The created base's leveled creature extra (0x2E) gives its original base.
    let extra = e.mem.alloc(0x14);
    e.mem.set_u32(extra + 0xc, original);
    e.mem.set_u32(LEVELED_EXTRA, extra);
    e.mem.set_u32(leveled + 0x40, 1);
    e.vcall(leveled, 0x244, &[]);
    assert_eq!(calls(), [(by_original, vec![leveled, 3, 1])]);
    assert!(LOOKUPS.with(|l| l.take()).contains(&(leveled + 0x44, 0x2e)));

    let no_process = processed_actor(&mut e, ACTOR_VTABLES[0], 0x0002_0003, base, 3);
    e.mem.set_u32(no_process + 0x68, 0);
    e.mem.set_u32(no_process + 0x40, 0);
    assert_eq!(e.vcall(no_process, 0x240, &[]).u32() & 0xff, 1);
    assert!(calls().is_empty());

    message(&mut e, msg::PRE_LOAD_GAME);
    e.mem.set_u32(doc + 0x40, 3);
    e.vcall(doc, 0x244, &[]);
    assert!(calls().is_empty(), "dropped before a load");
}

/// SetOnNPCActorValueChangeEventHandler: a change of a form other than the player calls the
/// callbacks whose filter has the actor value and the form or its base, with the form, the index
/// and the previous and new values (floored unless flag 1); the player's change calls none of
/// them, and an index above 76 is refused.
#[test]
fn npc_actor_value_change_filters_the_form_and_the_index() {
    let mut e = game(true);
    let npc = owner_of_actor(&mut e, false);
    let player = owner_of_actor(&mut e, true);
    let npc_ref = e.mem.u32(npc + 0x44);
    let npc_base = e.mem.u32(npc_ref + 0x20);
    let by_ref = script(&mut e, 0x0100_0801);
    let by_base_full = script(&mut e, 0x0100_0802);
    let other_index = script(&mut e, 0x0100_0803);
    let refused = script(&mut e, 0x0100_0804);
    for (s, filter, flags, index) in [
        (by_ref, npc_ref, 0, Some(5)),
        (by_base_full, npc_base, 1, None),
        (other_index, npc_base, 0, Some(6)),
        (refused, npc_base, 0, Some(77)),
    ] {
        let mut args = vec![int(1), form_arg(1), int(flags), form_arg(2)];
        args.extend(index.map(int));
        command(&mut e, SET_ON_NPC_ACTOR_VALUE_CHANGE, &[s, filter], &args);
    }
    frame(&mut e);
    let b = f32::to_bits;
    let mut change = |owner: u32, index: u32| {
        e.site(0x0066_ee50, &[owner, index, b(1.5), b(1.0), 0x00ab_0054]);
        calls()
    };
    assert_eq!(
        change(npc, 5),
        [
            (by_ref, vec![npc_ref, 5, b(1.0), b(2.0)]),
            (by_base_full, vec![npc_ref, 5, b(1.5), b(2.5)]),
        ]
    );
    assert_eq!(
        change(npc, 6),
        [
            (by_base_full, vec![npc_ref, 6, b(1.5), b(2.5)]),
            (other_index, vec![npc_ref, 6, b(1.0), b(2.0)]),
        ]
    );
    assert_eq!(
        change(npc, 77),
        [(by_base_full, vec![npc_ref, 77, b(1.5), b(2.5)])],
        "refused index"
    );
    assert!(change(player, 5).is_empty(), "the player's");
}

/// SetOnTakeBackItemEventHandler: the take-back package records the actor it takes the extra data
/// of; a stolen item taken back then calls the callbacks whose filter has the item's base and the
/// owner (the other container when it is an actor, else the recorded actor) or its base, with the
/// owner, the item and the number. A new game forgets the recorded actor.
#[test]
fn take_back_item_names_the_owner() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let every = script(&mut e, 0x0100_0802);
    let vendor_base = form(&mut e, 0x2a, 0x0001_0001);
    let guard_base = form(&mut e, 0x2a, 0x0001_0002);
    let vendor = actor(&mut e, 0x0002_0001, vendor_base, b"Vendor");
    let guard = actor(&mut e, 0x0002_0002, guard_base, b"Guard");
    let item = form(&mut e, 0x28, 0x0003_0001);
    let chest = form(&mut e, 0x1b, 0x0004_0001);
    let player = 0x0300_e900;
    command(
        &mut e,
        SET_ON_TAKE_BACK_ITEM,
        &[s, item, vendor],
        &[int(1), form_arg(1), int(0), form_arg(2), form_arg(3)],
    );
    command(
        &mut e,
        SET_ON_TAKE_BACK_ITEM,
        &[every],
        &[int(1), form_arg(1)],
    );
    frame(&mut e);
    assert_eq!(e.site(0x008f_24a1, &[vendor]), None);
    assert_eq!(e.site(0x004c_b976, &[player, item, 2, chest]), None);
    assert_eq!(
        calls(),
        [(s, vec![vendor, item, 2]), (every, vec![vendor, item, 2])]
    );
    e.site(0x004c_b976, &[player, item, 1, guard]);
    assert_eq!(calls(), [(every, vec![guard, item, 1])]);
    message(&mut e, msg::NEW_GAME);
    e.site(0x004c_b976, &[player, item, 2, chest]);
    assert!(calls().is_empty(), "no owner");
}
