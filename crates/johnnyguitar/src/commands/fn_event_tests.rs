//! Tests of `fn_event`'s commands, called through their records, and of the events they register
//! to, fired through their seams as the game's translations ask them.

use super::*;
use crate::test_support::*;
use events::{calls, calls_on, SLEEP_WAIT_CLICK, SLEEP_WAIT_CLICK_SLOT};
use nvse::plugins::{msg, Message};
use std::cell::RefCell;

/// The sleep/wait menu's own click handler (`007C0220`) and the calls it got.
const OWN_CLICK: u32 = 0x007c_0220;
thread_local! {
    static CLICKS: RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };
    static FOCUS: RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };
}

/// Where the tests' stand-ins read what they answer.
const FRONTMOST: u32 = 0x0300_e000;
/// Stand-in routines of the forms' vtables.
const ANSWER_ONE: u32 = 0x00a0_0000;
const OWNER_VALUE: u32 = 0x00a0_0004;
const OWNER_FORM: u32 = 0x00a0_0008;
const MENU_ID: u32 = 0x00a0_000c;
const ANSWER_ZERO: u32 = 0x00a0_0010;
const PERK_RANK: u32 = 0x00a0_0014;
/// `IsReference`, `IsActor` and `IsPlayerRef`'s slots.
const IS_REFERENCE: u32 = 0xf0;
const IS_ACTOR: u32 = 0x100;
const IS_PLAYER_REF: u32 = 0x360;

/// [`engine`] with the sleep/wait menu's vtable slot and the player's global mapped, the game
/// functions the events call stood in, and the recorded calls cleared.
fn game(installed: bool) -> Engine {
    let mut e = Engine::new();
    for (at, len) in [(0x0107_6000, 0x1000), (0x011d_e000, 0x1000)] {
        if !e.mem.is_mapped(at) {
            e.map(at, len);
        }
    }
    // The actors' and `TESReputation`'s vtables (their process level moves and change mark).
    for (at, len) in [(0x0108_4000, 0x7000), (0x0104_b000, 0x1000)] {
        if !e.mem.is_mapped(at) {
            e.map(at, len);
        }
    }
    e.mem.set_u32(SLEEP_WAIT_CLICK_SLOT, OWN_CLICK);
    e.register(OWN_CLICK, |_, w| {
        CLICKS.with(|c| c.borrow_mut().push(w.to_vec()));
        Ret::default()
    });
    e.map(0x0118_e000, 0x9000);
    e.map(DATA, 0x1_0000);
    for at in [0x0047_4cb0u32, 0x0048_3a00, 0x005e_23f0] {
        if !e.is_registered(at) {
            e.register(at, |_, _| Ret::default());
        }
    }
    nvse::table::install(&mut e);
    crate::set_answers_installed(&mut e, installed);
    crate::install(&mut e);
    // `GetFullName`: the text at +0x40 of the reference.
    e.register(0x0055_d520, |_, w| (w[0] + 0x40).into_ret());
    // The menu manager, its frontmost menu (the word at FRONTMOST), the focus change (recorded,
    // and the keyboard's tile then the target).
    e.register(0x0071_e290, |_, _| 0x0300_e100u32.into_ret());
    e.register(0x0072_0e60, |e, _| e.mem.u32(FRONTMOST).into_ret());
    e.register(0x0071_5860, |e, w| {
        FOCUS.with(|f| f.borrow_mut().push(w.to_vec()));
        e.mem.set_u32(w[0] + 0xbc, w[1]);
        Ret::default()
    });
    e.register(ANSWER_ONE, |_, _| 1u32.into_ret());
    e.register(ANSWER_ZERO, |_, _| Ret::default());
    e.register(OWNER_VALUE, |e, w| e.mem.f32(w[0] + 0x40).into_ret());
    e.register(OWNER_FORM, |e, w| e.mem.u32(w[0] + 0x44).into_ret());
    e.register(MENU_ID, |e, w| e.mem.u32(w[0] + 0x40).into_ret());
    // `GetPerkRank`: the byte at +0x48 of the actor, whatever the perk and flag.
    e.register(PERK_RANK, |e, w| {
        u32::from(e.mem.u8(w[0] + 0x48)).into_ret()
    });
    calls();
    CLICKS.with(|c| c.borrow_mut().clear());
    FOCUS.with(|f| f.borrow_mut().clear());
    e
}

/// A vtable whose `slots` hold `routines`.
fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x500);
    for &(slot, routine) in slots {
        e.mem.set_u32(table + slot, routine);
    }
    table
}

/// A form of type `kind` and id `id`, neither a reference nor an actor.
fn form(e: &mut Engine, kind: u8, id: u32) -> u32 {
    let table = vtable(
        e,
        &[
            (IS_REFERENCE, ANSWER_ZERO),
            (IS_ACTOR, ANSWER_ZERO),
            (IS_PLAYER_REF, ANSWER_ZERO),
        ],
    );
    let f = e.mem.alloc(0x120);
    e.mem.set_u32(f, table);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// A script form (`Script`'s vtable).
fn script(e: &mut Engine, id: u32) -> u32 {
    let s = form(e, 0x11, id);
    e.mem.set_u32(s, SCRIPT_VTABLE);
    s
}

/// An actor (type 0x3B, `IsReference`, `IsActor`, not the player) of base `base`, dying, named
/// `name`.
fn actor(e: &mut Engine, id: u32, base: u32, name: &[u8]) -> u32 {
    let table = vtable(
        e,
        &[
            (IS_REFERENCE, ANSWER_ONE),
            (IS_ACTOR, ANSWER_ONE),
            (IS_PLAYER_REF, ANSWER_ZERO),
        ],
    );
    let a = form(e, 0x3b, id);
    e.mem.set_u32(a, table);
    e.mem.set_u32(a + 0x20, base);
    e.mem.set_u32(a + 0x108, 1);
    e.mem.write(a + 0x40, name);
    e.mem.set_u8(a + 0x40 + name.len() as u32, 0);
    a
}

/// Calls `opcode` with `forms` as script references 1, 2, ... and `args` (`form_arg(i)` naming
/// them); asserts the command answered handled.
fn command(e: &mut Engine, opcode: u32, forms: &[u32], args: &[Vec<u8>]) {
    for (i, &f) in forms.iter().enumerate() {
        script_ref(e, i as u16 + 1, f);
    }
    assert_eq!(call(e, opcode, args).0, 1);
}

/// One frame's message to JohnnyGuitar's listener (it answers "installed").
fn message(e: &mut Engine, kind: u32) {
    crate::installed_listener(
        e,
        &Message {
            kind,
            data: 0,
            len: 0,
        },
    );
}

fn frame(e: &mut Engine) {
    message(e, msg::MAIN_GAME_LOOP);
}

/// The commands are the slots of their names.
#[test]
fn the_opcodes_are_the_event_handlers() {
    for (opcode, name) in [
        (SET_ON_DYING, "SetJohnnyOnDyingEventHandler"),
        (
            SET_ON_CHALLENGE_COMPLETE,
            "SetJohnnyOnChallengeCompleteEventHandler",
        ),
        (SET_ON_CROSSHAIR, "SetJohnnyOnCrosshairEventHandler"),
        (
            SET_ON_COMPLETE_QUEST,
            "SetJohnnyOnCompleteQuestEventHandler",
        ),
        (
            SET_ON_SETTINGS_UPDATE,
            "SetJohnnyOnSettingsUpdateEventHandler",
        ),
        (SET_ON_ADD_PERK, "SetJohnnyOnAddPerkEventHandler"),
        (SET_ON_REMOVE_PERK, "SetJohnnyOnRemovePerkEventHandler"),
        (SET_ON_RENDER_UPDATE, "SetJohnnyOnRenderUpdateEventHandler"),
        (
            SET_ON_ACTOR_VALUE_CHANGE,
            "SetOnActorValueChangeEventHandler",
        ),
        (
            SET_ON_SELECTION_CHANGE,
            "SetJohnnyOnKeyboardControllerSelectionChangeEventHandler",
        ),
        (SET_ON_SLEEP_WAIT, "SetJohnnyOnSleepWaitEventHandler"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Without the row nothing of the events is in: no record, no seam handler, no flag, the
/// sleep/wait slot the menu's own, no main-loop message. With it, each is.
#[test]
fn the_events_need_the_row() {
    let mut e = game(false);
    assert_eq!(nvse::table::record_of(&e, SET_ON_DYING), 0);
    assert!(!e.jg_events());
    assert_eq!(e.site(0x0066_ee50, &[0; 5]), None);
    assert_eq!(e.site(0x0071_5cd5, &[0; 4]), None);
    assert_eq!(e.mem.u32(SLEEP_WAIT_CLICK_SLOT), OWN_CLICK);
    assert!(!e.is_registered(SLEEP_WAIT_CLICK));
    assert!(!e.ext::<nvse::Nvse>().plugins.per_frame);

    let mut e = game(true);
    assert_ne!(
        e.mem.u32(nvse::table::record_of(&e, SET_ON_DYING) + 0x18),
        0
    );
    assert!(e.jg_events());
    let manager = e.mem.alloc(0x100);
    assert_eq!(e.site(0x0071_5cd5, &[manager, 0, 0xfc3, 1]), Some(0));
    assert_eq!(e.mem.u32(SLEEP_WAIT_CLICK_SLOT), SLEEP_WAIT_CLICK);
    assert!(e.ext::<nvse::Nvse>().plugins.per_frame);
}

/// SetJohnnyOnDyingEventHandler: a registration waits for the next frame; the same script with the
/// same filter is not registered twice, with another it is; a removal marks the callbacks of its
/// filter, which leave at the next frame, and leaves the queue alone; a call with no script does
/// nothing. The dying actor (named, or the player) passes a filter of its base, with the actor;
/// with no filter every dying actor passes.
#[test]
fn dying_registration_waits_for_the_frame() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let other = script(&mut e, 0x0100_0802);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let other_base = form(&mut e, 0x2a, 0x0001_0002);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let ghoul = actor(&mut e, 0x0002_0002, other_base, b"Ghoul");
    let add = |filter: u16| [int(1), form_arg(1), int(0), form_arg(filter)];
    let remove = |filter: u16| [int(0), form_arg(1), int(0), form_arg(filter)];

    command(&mut e, SET_ON_DYING, &[s, doc], &add(2));
    e.site(0x0089_f4a4, &[doc]);
    assert!(calls().is_empty(), "queued until the frame");
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(calls(), [(s, vec![doc])]);

    command(&mut e, SET_ON_DYING, &[s, doc], &add(2));
    command(&mut e, SET_ON_DYING, &[s, ghoul], &add(2));
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    e.site(0x0089_f4a4, &[ghoul]);
    assert_eq!(calls(), [(s, vec![doc]), (s, vec![ghoul])]);

    command(&mut e, SET_ON_DYING, &[s, ghoul], &remove(2));
    e.site(0x0089_f4a4, &[ghoul]);
    assert_eq!(calls(), [(s, vec![ghoul])], "marked, still called");
    frame(&mut e);
    e.site(0x0089_f4a4, &[ghoul]);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(calls(), [(s, vec![doc])]);

    command(&mut e, SET_ON_DYING, &[other, ghoul], &add(2));
    command(&mut e, SET_ON_DYING, &[other, ghoul], &remove(2));
    frame(&mut e);
    e.site(0x0089_f4a4, &[ghoul]);
    assert_eq!(calls(), [(other, vec![ghoul])], "a removal skips the queue");

    let not_a_script = form(&mut e, 0x11, 0x0100_0803);
    command(&mut e, SET_ON_DYING, &[not_a_script, doc], &add(2));
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(calls(), [(s, vec![doc])]);

    // Not dying, no name: nothing; the player without a name: called.
    e.mem.set_u32(doc + 0x108, 2);
    e.site(0x0089_f4a4, &[doc]);
    e.mem.set_u32(doc + 0x108, 1);
    e.mem.set_u8(doc + 0x40, 0);
    e.site(0x0089_f4a4, &[doc]);
    assert!(calls().is_empty());
    e.mem.set_u32(events::PLAYER, doc);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(calls(), [(s, vec![doc])]);

    let every = script(&mut e, 0x0100_0804);
    command(&mut e, SET_ON_DYING, &[every], &[int(1), form_arg(1)]);
    frame(&mut e);
    e.site(0x0089_f4a4, &[ghoul]);
    assert_eq!(calls(), [(other, vec![ghoul]), (every, vec![ghoul])]);
}

/// OnDying's form filter: a reference stands for its base and a list for its forms (not its
/// references); a static is refused, which leaves the filter empty and every actor passing.
#[test]
fn dying_filter_takes_bases_and_lists() {
    let mut e = game(true);
    let by_base = script(&mut e, 0x0100_0801);
    let by_list = script(&mut e, 0x0100_0802);
    let by_static = script(&mut e, 0x0100_0803);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let other_base = form(&mut e, 0x2a, 0x0001_0002);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let ghoul = actor(&mut e, 0x0002_0002, other_base, b"Ghoul");
    // A list (`BGSListForm`'s vtable, not a reference) of the ghoul (a reference, left out) and the
    // doctor's base: the list's nodes.
    let list_vtable = 0x0103_34b4;
    e.map(0x0103_3000, 0x1000);
    e.mem.set_u32(list_vtable + IS_REFERENCE, ANSWER_ZERO);
    let list = form(&mut e, 0x55, 0x0003_0001);
    e.mem.set_u32(list, list_vtable);
    let node = e.mem.alloc(8);
    e.mem.set_u32(list + 0x18, ghoul);
    e.mem.set_u32(list + 0x1c, node);
    e.mem.set_u32(node, base);
    let stat = form(&mut e, 0x20, 0x0004_0001);
    let add = [int(1), form_arg(1), int(0), form_arg(2)];
    command(&mut e, SET_ON_DYING, &[by_base, base], &add);
    command(&mut e, SET_ON_DYING, &[by_list, list], &add);
    command(&mut e, SET_ON_DYING, &[by_static, stat], &add);
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(
        calls(),
        [
            (by_base, vec![doc]),
            (by_list, vec![doc]),
            (by_static, vec![doc])
        ]
    );
    e.site(0x0089_f4a4, &[ghoul]);
    assert_eq!(calls(), [(by_static, vec![ghoul])]);
}

/// A new game and a load drop OnDying's and OnCrosshair's callbacks, not their queues, and not
/// the other events' callbacks.
#[test]
fn the_reset_drops_dying_and_crosshair() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let add = [int(1), form_arg(1), int(0), form_arg(2)];
    command(&mut e, SET_ON_DYING, &[s, doc], &add);
    command(
        &mut e,
        SET_ON_CROSSHAIR,
        &[s, doc],
        &[int(1), form_arg(1), int(0), form_arg(2), int(0x2a)],
    );
    command(&mut e, SET_ON_RENDER_UPDATE, &[s], &[int(1), form_arg(1)]);
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    e.site(0x0077_6010, &[doc]);
    assert_eq!(calls(), [(s, vec![doc]), (s, vec![doc])]);
    for kind in [msg::NEW_GAME, msg::PRE_LOAD_GAME] {
        message(&mut e, kind);
        e.site(0x0089_f4a4, &[doc]);
        e.site(0x0077_6010, &[doc]);
        e.site(0x0087_0244, &[]);
        assert_eq!(calls(), [(s, vec![])]);
    }
    command(&mut e, SET_ON_DYING, &[s, doc], &add);
    message(&mut e, msg::NEW_GAME);
    frame(&mut e);
    e.site(0x0089_f4a4, &[doc]);
    assert_eq!(calls(), [(s, vec![doc])]);
}

/// SetJohnnyOnCrosshairEventHandler: the reference passes when the form filter has it or its base
/// (a reference stands for itself) and the integer filter has its base's form type; a filter not
/// given lets everything through.
#[test]
fn crosshair_filters_the_reference_and_its_base_type() {
    let mut e = game(true);
    let npc_type = script(&mut e, 0x0100_0801);
    let by_ref = script(&mut e, 0x0100_0802);
    let wrong_type = script(&mut e, 0x0100_0803);
    let any = script(&mut e, 0x0100_0804);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let other_base = form(&mut e, 0x2a, 0x0001_0002);
    let other = actor(&mut e, 0x0002_0002, other_base, b"Ghoul");
    for (s, filter, kind) in [
        (npc_type, base, Some(0x2a)),
        (by_ref, doc, None),
        (wrong_type, base, Some(0x2b)),
    ] {
        let mut args = vec![int(1), form_arg(1), int(0), form_arg(2)];
        args.extend(kind.map(int));
        command(&mut e, SET_ON_CROSSHAIR, &[s, filter], &args);
    }
    command(&mut e, SET_ON_CROSSHAIR, &[any], &[int(1), form_arg(1)]);
    frame(&mut e);
    e.site(0x0077_6010, &[doc]);
    assert_eq!(
        calls(),
        [(npc_type, vec![doc]), (by_ref, vec![doc]), (any, vec![doc])]
    );
    e.site(0x0077_6010, &[other]);
    e.site(0x0077_6010, &[0]);
    assert_eq!(calls(), [(any, vec![other])]);
}

/// SetJohnnyOnRenderUpdateEventHandler: no flags, game mode's update and rendered menu mode's;
/// 1 game mode's only; 2 rendered menu mode's only; 4 the pre-update instead of game mode's. A
/// removal with the same flags takes it out of each.
#[test]
fn render_flags_choose_the_updates() {
    let mut e = game(true);
    let scripts: Vec<u32> = (0..4).map(|i| script(&mut e, 0x0100_0801 + i)).collect();
    for (&s, flags) in scripts.iter().zip([0, 1, 2, 4]) {
        command(
            &mut e,
            SET_ON_RENDER_UPDATE,
            &[s],
            &[int(1), form_arg(1), int(0), int(flags)],
        );
    }
    frame(&mut e);
    let fired = |e: &mut Engine, site: u32| -> Vec<u32> {
        e.site(site, &[]);
        calls()
            .into_iter()
            .map(|(s, args)| {
                assert!(args.is_empty());
                s
            })
            .collect()
    };
    assert_eq!(fired(&mut e, 0x0094_3748), [scripts[3]]);
    assert_eq!(fired(&mut e, 0x0087_0244), [scripts[0], scripts[1]]);
    assert_eq!(
        fired(&mut e, 0x0087_02a9),
        [scripts[0], scripts[2], scripts[3]]
    );
    command(
        &mut e,
        SET_ON_RENDER_UPDATE,
        &[scripts[0]],
        &[int(0), form_arg(1), int(0), int(0)],
    );
    frame(&mut e);
    assert_eq!(fired(&mut e, 0x0087_0244), [scripts[1]]);
    assert_eq!(fired(&mut e, 0x0087_02a9), [scripts[2], scripts[3]]);
}

/// An actor-value owner: `GetActorValueF` answers the float at +0x40, `GetAsForm` the word at
/// +0x44, an actor that is the player (`IsPlayerRef`) when `player`.
fn owner_of_actor(e: &mut Engine, player: bool) -> u32 {
    let base = form(e, 0x2a, 7);
    let is_player = if player { ANSWER_ONE } else { ANSWER_ZERO };
    let actor_table = vtable(
        e,
        &[
            (IS_REFERENCE, ANSWER_ONE),
            (IS_ACTOR, ANSWER_ONE),
            (IS_PLAYER_REF, is_player),
        ],
    );
    let actor = form(e, 0x3b, if player { 0x14 } else { 0x0002_0001 });
    e.mem.set_u32(actor, actor_table);
    e.mem.set_u32(actor + 0x20, base);
    let table = vtable(e, &[(0xc, OWNER_VALUE), (0x24, OWNER_FORM)]);
    let owner = e.mem.alloc(0x60);
    e.mem.set_u32(owner, table);
    e.mem.set_u32(owner + 0x44, actor);
    owner
}

/// SetOnActorValueChangeEventHandler: a change of the player's actor value whose floor changed
/// calls the callbacks of that index (every index, for one registered without) with the index and
/// the previous and new values, floored (flag 1: not floored; flag 2 means nothing). Without a
/// change callback the previous value is the owner's value less the change. An index above 76 is
/// refused; an NPC's change, or a form that is not an actor, calls nothing.
#[test]
fn actor_value_change_floors_and_follows_the_flags() {
    let mut e = game(true);
    let owner = owner_of_actor(&mut e, true);
    let plain = script(&mut e, 0x0100_0801);
    let full = script(&mut e, 0x0100_0802);
    let flag_2 = script(&mut e, 0x0100_0803);
    let other = script(&mut e, 0x0100_0804);
    let refused = script(&mut e, 0x0100_0805);
    let every = script(&mut e, 0x0100_0806);
    for (s, flags, index) in [
        (plain, 0, 5),
        (full, 1, 5),
        (flag_2, 2, 5),
        (other, 0, 6),
        (refused, 0, 77),
    ] {
        command(
            &mut e,
            SET_ON_ACTOR_VALUE_CHANGE,
            &[s],
            &[int(1), form_arg(1), int(flags), int(index)],
        );
    }
    command(
        &mut e,
        SET_ON_ACTOR_VALUE_CHANGE,
        &[every],
        &[int(1), form_arg(1), int(0)],
    );
    frame(&mut e);
    let b = f32::to_bits;
    let change = |e: &mut Engine, owner: u32, index: u32, previous: f32, delta: f32, now: f32| {
        e.mem.set_f32(owner + 0x40, now);
        e.site(
            0x0066_ee50,
            &[owner, index, b(previous), b(delta), 0x00ab_0054],
        );
        calls()
    };
    assert_eq!(
        change(&mut e, owner, 5, 1.5, 1.0, 9.0),
        [
            (plain, vec![5, b(1.0), b(2.0)]),
            (full, vec![5, b(1.5), b(2.5)]),
            (flag_2, vec![5, b(1.0), b(2.0)]),
            (every, vec![5, b(1.0), b(2.0)]),
        ]
    );
    assert!(
        change(&mut e, owner, 5, 1.5, 0.2, 9.0).is_empty(),
        "same floor"
    );
    assert_eq!(
        change(&mut e, owner, 77, 1.0, 5.0, 9.0),
        [(every, vec![77, b(1.0), b(6.0)])],
        "refused index"
    );

    e.mem.set_f32(owner + 0x40, 4.25);
    e.site(0x0066_ee50, &[owner, 6, 0, b(1.0), 0]);
    assert_eq!(
        calls(),
        [
            (other, vec![6, b(3.0), b(4.0)]),
            (every, vec![6, b(3.0), b(4.0)])
        ],
        "no change callback: the owner's value less the change"
    );

    let npc = owner_of_actor(&mut e, false);
    assert!(change(&mut e, npc, 5, 1.5, 1.0, 9.0).is_empty(), "an NPC");
    let not_an_actor = form(&mut e, 0x2a, 0x0001_0001);
    e.mem.set_u32(owner + 0x44, not_an_actor);
    assert!(
        change(&mut e, owner, 5, 1.5, 1.0, 9.0).is_empty(),
        "not an actor"
    );
}

/// SetJohnnyOnSleepWaitEventHandler: the menu's click runs its own handler, then, for tile 4, the
/// callbacks of 2 (sleep, `isRest` set) or 1 (wait), or of 0, with that value.
#[test]
fn sleep_wait_fires_after_the_button() {
    let mut e = game(true);
    let any = script(&mut e, 0x0100_0801);
    let sleep = script(&mut e, 0x0100_0802);
    let wait = script(&mut e, 0x0100_0803);
    command(&mut e, SET_ON_SLEEP_WAIT, &[any], &[int(1), form_arg(1)]);
    command(
        &mut e,
        SET_ON_SLEEP_WAIT,
        &[sleep],
        &[int(1), form_arg(1), int(0), int(2)],
    );
    command(
        &mut e,
        SET_ON_SLEEP_WAIT,
        &[wait],
        &[int(1), form_arg(1), int(0), int(1)],
    );
    frame(&mut e);
    let menu = e.mem.alloc(0x60);
    e.mem.set_u32(menu, 0x0107_63ac);
    e.mem.set_u8(menu + 0x45, 1);
    e.vcall(menu, 0xc, &[4, 0x7700]);
    assert_eq!(CLICKS.with(|c| c.take()), [vec![menu, 4, 0x7700]]);
    assert_eq!(calls(), [(any, vec![2]), (sleep, vec![2])]);
    e.mem.set_u8(menu + 0x45, 0);
    e.vcall(menu, 0xc, &[4, 0x7700]);
    assert_eq!(calls(), [(any, vec![1]), (wait, vec![1])]);
    e.vcall(menu, 0xc, &[3, 0x7700]);
    assert_eq!(CLICKS.with(|c| c.take()).len(), 2);
    assert!(calls().is_empty());
}

/// With real threads the click routine holds the kernel lock on entry; the exe's handler must run
/// without it (a wait's menu close waits for background loads that need it), and the event still
/// fires for tile 4. A click on tile 5, where the menu ends a wait and closes, runs it without the
/// lock too and fires nothing.
#[test]
fn sleep_wait_click_runs_the_exe_handler_without_the_kernel_lock() {
    use engine_core::real_threads;
    use std::sync::atomic::{AtomicBool, Ordering};

    static HELD: AtomicBool = AtomicBool::new(true);
    let mut e = game(true);
    let any = script(&mut e, 0x0100_0801);
    command(&mut e, SET_ON_SLEEP_WAIT, &[any], &[int(1), form_arg(1)]);
    frame(&mut e);
    e.register(OWN_CLICK, |e, _| {
        HELD.store(real_threads::kernel_lock_held(e), Ordering::SeqCst);
        Ret::default()
    });
    let menu = e.mem.alloc(0x60);
    e.mem.set_u32(menu, 0x0107_63ac);
    e.mem.set_u8(menu + 0x45, 1);
    real_threads::start(&mut e).expect("real threads on");
    real_threads::end_start_hold_for_tests(&e);
    e.vcall(menu, 0xc, &[4, 0x7700]);
    assert!(!HELD.load(Ordering::SeqCst));
    assert_eq!(calls(), [(any, vec![2])]);
    HELD.store(true, Ordering::SeqCst);
    e.vcall(menu, 0xc, &[5, 0x7700]);
    assert!(!HELD.load(Ordering::SeqCst), "tile 5, a wait's end");
    assert!(calls().is_empty());
}

/// SetJohnnyOnKeyboardControllerSelectionChangeEventHandler: a focus change at either seam makes
/// the call, and, when the target was not the keyboard's tile already, calls the callbacks of the
/// frontmost menu's id (-1 for none), or of 0, with that id.
#[test]
fn selection_change_fires_with_the_frontmost_menu() {
    let mut e = game(true);
    let any = script(&mut e, 0x0100_0801);
    let inventory = script(&mut e, 0x0100_0802);
    let other = script(&mut e, 0x0100_0803);
    command(
        &mut e,
        SET_ON_SELECTION_CHANGE,
        &[any],
        &[int(1), form_arg(1)],
    );
    command(
        &mut e,
        SET_ON_SELECTION_CHANGE,
        &[inventory],
        &[int(1), form_arg(1), int(0), int(1002)],
    );
    command(
        &mut e,
        SET_ON_SELECTION_CHANGE,
        &[other],
        &[int(1), form_arg(1), int(0), int(1003)],
    );
    frame(&mut e);
    let table = vtable(&mut e, &[(0x34, MENU_ID)]);
    let menu = e.mem.alloc(0x60);
    e.mem.set_u32(menu, table);
    e.mem.set_u32(menu + 0x40, 1002);
    e.mem.set_u32(FRONTMOST, menu);
    let manager = e.mem.alloc(0x100);
    assert_eq!(e.site(0x0071_5cd5, &[manager, 0x5100, 0xfc3, 1]), Some(0));
    assert_eq!(FOCUS.with(|f| f.take()), [vec![manager, 0x5100, 0xfc3, 1]]);
    assert_eq!(calls(), [(any, vec![1002]), (inventory, vec![1002])]);
    assert_eq!(e.site(0x0071_8059, &[manager, 0x5100, 0xfc3, 1]), Some(0));
    assert_eq!(FOCUS.with(|f| f.take()).len(), 1);
    assert!(calls().is_empty(), "the same target");
    e.mem.set_u32(FRONTMOST, 0);
    e.site(0x0071_8059, &[manager, 0x5200, 0xfc3, 1]);
    assert_eq!(calls(), [(any, vec![u32::MAX])]);
}

/// SetJohnnyOnChallengeCompleteEventHandler and SetJohnnyOnCompleteQuestEventHandler: a completed
/// challenge (both of the game's completions) or quest passes a filter of it, with no calling
/// reference and the form; with no filter every one passes; each event fires only its own.
#[test]
fn challenge_and_quest_completions_fire_their_filters() {
    let mut e = game(true);
    let by_challenge = script(&mut e, 0x0100_0801);
    let any_challenge = script(&mut e, 0x0100_0802);
    let by_quest = script(&mut e, 0x0100_0803);
    let challenge = form(&mut e, 0x5f, 0x0005_0001);
    let other_challenge = form(&mut e, 0x5f, 0x0005_0002);
    let quest = form(&mut e, 0x47, 0x0006_0001);
    let other_quest = form(&mut e, 0x47, 0x0006_0002);
    let add = [int(1), form_arg(1), int(0), form_arg(2)];
    command(
        &mut e,
        SET_ON_CHALLENGE_COMPLETE,
        &[by_challenge, challenge],
        &add,
    );
    command(
        &mut e,
        SET_ON_CHALLENGE_COMPLETE,
        &[any_challenge],
        &[int(1), form_arg(1)],
    );
    command(&mut e, SET_ON_COMPLETE_QUEST, &[by_quest, quest], &add);
    frame(&mut e);

    for site in [0x005f_5c78, 0x005f_6222] {
        assert_eq!(e.site(site, &[challenge]), None);
        assert_eq!(
            calls_on(),
            [
                (by_challenge, 0, vec![challenge]),
                (any_challenge, 0, vec![challenge])
            ]
        );
        e.site(site, &[other_challenge]);
        assert_eq!(calls(), [(any_challenge, vec![other_challenge])]);
    }
    assert_eq!(e.site(0x0060_ca78, &[quest]), None);
    assert_eq!(calls_on(), [(by_quest, 0, vec![quest])]);
    e.site(0x0060_ca78, &[other_quest]);
    assert!(calls().is_empty());

    command(
        &mut e,
        SET_ON_CHALLENGE_COMPLETE,
        &[by_challenge, challenge],
        &[int(0), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);
    e.site(0x005f_5c78, &[challenge]);
    assert_eq!(calls(), [(any_challenge, vec![challenge])]);
}

/// SetJohnnyOnSettingsUpdateEventHandler: the settings saved call every callback with no calling
/// reference and no arguments; a removal takes it out at the next frame.
#[test]
fn settings_update_fires_every_callback() {
    let mut e = game(true);
    let s = script(&mut e, 0x0100_0801);
    command(
        &mut e,
        SET_ON_SETTINGS_UPDATE,
        &[s],
        &[int(1), form_arg(1), int(0)],
    );
    command(
        &mut e,
        SET_ON_SETTINGS_UPDATE,
        &[s],
        &[int(1), form_arg(1), int(0)],
    );
    e.site(0x007d_6d73, &[]);
    assert!(calls().is_empty(), "queued until the frame");
    frame(&mut e);
    assert_eq!(e.site(0x007d_6d73, &[]), None);
    assert_eq!(calls_on(), [(s, 0, vec![])], "registered once");
    command(
        &mut e,
        SET_ON_SETTINGS_UPDATE,
        &[s],
        &[int(0), form_arg(1), int(0)],
    );
    frame(&mut e);
    e.site(0x007d_6d73, &[]);
    assert!(calls().is_empty());
}

/// SetJohnnyOnAddPerkEventHandler: at each of the game's three rank settings (the script command,
/// the level-up menu, the trait menu) a filter of the perk passes, on the actor, with the perk,
/// the rank less one and the rank (the rank word's low byte); the seam takes nothing.
#[test]
fn add_perk_fires_on_the_actor_with_the_ranks() {
    let mut e = game(true);
    let by_perk = script(&mut e, 0x0100_0801);
    let perk = form(&mut e, 0x56, 0x0007_0001);
    let other_perk = form(&mut e, 0x56, 0x0007_0002);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    command(
        &mut e,
        SET_ON_ADD_PERK,
        &[by_perk, perk],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);
    for site in [0x005d_4e5b, 0x0078_65bd, 0x007e_772d] {
        assert_eq!(e.site(site, &[doc, perk, 2, 1]), None);
        assert_eq!(calls_on(), [(by_perk, doc, vec![perk, 1, 2])]);
        e.site(site, &[doc, other_perk, 2, 0]);
        assert!(calls().is_empty());
    }
    e.site(0x0078_65bd, &[doc, perk, 0x100, 0]);
    assert_eq!(calls_on(), [(by_perk, doc, vec![perk, u32::MAX, 0])]);
}

/// SetJohnnyOnRemovePerkEventHandler: the RemovePerk command's removal of a perk the actor has a
/// rank of passes a filter of the perk, on the actor, with the perk, and the game removes it after
/// (the seam takes nothing); a perk without a rank is not removed (the seam takes the call) and
/// fires nothing.
#[test]
fn remove_perk_fires_only_for_a_perk_the_actor_has() {
    let mut e = game(true);
    let by_perk = script(&mut e, 0x0100_0801);
    let perk = form(&mut e, 0x56, 0x0007_0001);
    let base = form(&mut e, 0x2a, 0x0001_0001);
    let doc = actor(&mut e, 0x0002_0001, base, b"Doc");
    let table = e.mem.u32(doc);
    e.mem.set_u32(table + 0x4a0, PERK_RANK);
    command(
        &mut e,
        SET_ON_REMOVE_PERK,
        &[by_perk, perk],
        &[int(1), form_arg(1), int(0), form_arg(2)],
    );
    frame(&mut e);
    e.mem.set_u8(doc + 0x48, 0);
    assert_eq!(e.site(0x005d_4f89, &[doc, perk, 0]), Some(0));
    assert!(calls().is_empty());
    e.mem.set_u8(doc + 0x48, 1);
    e.call_log = Some(Vec::new());
    assert_eq!(e.site(0x005d_4f89, &[doc, perk, 1]), None);
    let log = e.call_log.take().unwrap();
    assert!(log.contains(&(PERK_RANK, vec![doc, perk, 1])));
    assert_eq!(calls_on(), [(by_perk, doc, vec![perk])]);
}

#[path = "fn_event/actors_tests.rs"]
mod actors_tests;
#[path = "fn_event/dialogue_tests.rs"]
mod dialogue_tests;
#[path = "fn_event/quests_tests.rs"]
mod quests_tests;
#[path = "fn_event/world_tests.rs"]
mod world_tests;
