//! Tests of `fn_gameplay`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int, line, num, RESULT, SCRIPT};
use compass::{COMPASS_TARGETS, TARGET_IS_HOSTILE};
use npc_accuracy::{ACTOR_BASE, ACTOR_REF, COMBAT_STYLE, FACTION};
use std::cell::RefCell;
use std::rc::Rc;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (TOGGLE_PIP_BOY, "TogglePipBoy"),
        (SET_CAMERA_SHAKE, "SetCameraShake"),
        (SET_VEL_EX, "SetVelEx"),
        (HIGHLIGHT_BODY_PART_ALT, "HighlightBodyPartAlt"),
        (DEACTIVATE_ALL_HIGHLIGHTS_ALT, "DeactivateAllHighlightsAlt"),
        (IS_COMPASS_HOSTILE, "IsCompassHostile"),
        (SEND_STEALING_ALARM, "SendStealingAlarm"),
        (TOGGLE_DISABLE_SAVES, "ToggleDisableSaves"),
        (SET_ALWAYS_RUN, "SetAlwaysRun"),
        (
            SET_EXTRA_ACCURACY_PENALTY_MULT,
            "SetExtraAccuracyPenaltyMult",
        ),
        (
            GET_EXTRA_ACCURACY_PENALTY_MULT,
            "GetExtraAccuracyPenaltyMult",
        ),
        (
            REMOVE_EXTRA_ACCURACY_PENALTY_MULT,
            "RemoveExtraAccuracyPenaltyMult",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// The calls a stand-in at `addr` received, each its argument words.
type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

fn record(e: &mut Engine, addr: u32, answer: u32) -> Calls {
    let calls: Calls = Rc::default();
    let log = calls.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        answer.into_ret()
    });
    calls
}

/// Calls `opcode` with `this` as the calling reference: the handler's `al` and the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// The stand-ins of a reference's `Get3D` and a mover's `ForceMoveMode`.
const GET_3D_FN: u32 = 0x0f20_0000;
const FORCE_MOVE_MODE_FN: u32 = 0x0f20_0010;

/// A singleton's page of the exe's data mapped.
fn map_global(e: &mut Engine, at: u32) {
    if !e.mem.is_mapped(at) {
        e.map(at & !0xfff, 0x1000);
    }
}

/// SetExtraAccuracyPenaltyMult on a form: an NPC's, a faction's or a combat style's multiplier by
/// its form type, one of 0 made `f32::EPSILON`; a reference (an actor too) or another form sets
/// nothing; the result 0.
#[test]
fn a_form_takes_its_multiplier() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let faction = form(&mut e, other, 0x08, 0x0010_0001);
    let style = form(&mut e, other, 0x4a, 0x0010_0002);
    let npc = form(&mut e, other, 0x2a, 0x0010_0003);
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0004);
    let weapon = form(&mut e, other, 0x28, 0x0010_0005);
    refs(&mut e, &[faction, style, npc, actor, weapon]);
    let (_, result) = call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(0.5), r(1)]);
    assert_eq!(result, 0.0);
    assert_eq!(npc_accuracy::get(&e, FACTION, 0x0010_0001), Some(0.5));
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(0.0), r(2)]);
    assert_eq!(
        npc_accuracy::get(&e, COMBAT_STYLE, 0x0010_0002),
        Some(f32::EPSILON)
    );
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(3.0), r(3)]);
    assert_eq!(npc_accuracy::get(&e, ACTOR_BASE, 0x0010_0003), Some(3.0));
    for (index, id) in [(4, 0x0010_0004), (5, 0x0010_0005)] {
        call(
            &mut e,
            SET_EXTRA_ACCURACY_PENALTY_MULT,
            &[num(2.0), r(index)],
        );
        for table in [ACTOR_REF, ACTOR_BASE, COMBAT_STYLE, FACTION] {
            assert_eq!(npc_accuracy::get(&e, table, id), None, "{id:08x}");
        }
    }
}

/// SetExtraAccuracyPenaltyMult without a form: the calling reference's, a 0 kept as it is; the
/// result 0 over what was there.
#[test]
fn without_a_form_the_calling_actor_takes_it() {
    let (mut e, _) = engine(true);
    let vtable = class(&mut e, true, true);
    let actor = form(&mut e, vtable, 0x3b, 0x0010_0003);
    let record = nvse::table::record_of(&e, SET_EXTRA_ACCURACY_PENALTY_MULT);
    let execute = e.mem.u32(record + 0x18);
    for (value, kept) in [(2.0, 2.0f32), (0.0, 0.0)] {
        let mut words = line(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(value)]);
        words[2] = actor;
        e.mem.set_f64(RESULT, 9.0);
        e.call(execute, &words);
        assert_eq!(npc_accuracy::get(&e, ACTOR_REF, 0x0010_0003), Some(kept));
        assert_eq!(e.mem.f64(RESULT), 0.0);
    }
}

/// RemoveExtraAccuracyPenaltyMult on a form: an NPC's, a faction's or a combat style's multiplier
/// removed by its form type, the other tables kept; a reference (an actor too) removes nothing;
/// the result 0 over what was there.
#[test]
fn a_form_loses_its_multiplier() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let faction = form(&mut e, other, 0x08, 0x0010_0001);
    let style = form(&mut e, other, 0x4a, 0x0010_0002);
    let npc = form(&mut e, other, 0x2a, 0x0010_0003);
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0004);
    refs(&mut e, &[faction, style, npc, actor]);
    for (table, id) in [
        (FACTION, 0x0010_0001),
        (COMBAT_STYLE, 0x0010_0002),
        (ACTOR_BASE, 0x0010_0003),
        (ACTOR_REF, 0x0010_0004),
        (ACTOR_BASE, 0x0010_0001),
    ] {
        npc_accuracy::set(&mut e, table, id, 2.0);
    }
    for index in 1..=3 {
        let words = line(&mut e, REMOVE_EXTRA_ACCURACY_PENALTY_MULT, &[r(index)]);
        e.mem.set_f64(RESULT, 9.0);
        let record = nvse::table::record_of(&e, REMOVE_EXTRA_ACCURACY_PENALTY_MULT);
        let execute = e.mem.u32(record + 0x18);
        e.call(execute, &words);
        assert_eq!(e.mem.f64(RESULT), 0.0);
    }
    assert_eq!(npc_accuracy::get(&e, FACTION, 0x0010_0001), None);
    assert_eq!(npc_accuracy::get(&e, COMBAT_STYLE, 0x0010_0002), None);
    assert_eq!(npc_accuracy::get(&e, ACTOR_BASE, 0x0010_0003), None);
    assert_eq!(npc_accuracy::get(&e, ACTOR_BASE, 0x0010_0001), Some(2.0));
    call(&mut e, REMOVE_EXTRA_ACCURACY_PENALTY_MULT, &[r(4)]);
    assert_eq!(npc_accuracy::get(&e, ACTOR_REF, 0x0010_0004), Some(2.0));
}

/// RemoveExtraAccuracyPenaltyMult without a form: the calling reference's removed, the other
/// tables kept.
#[test]
fn without_a_form_the_calling_actor_loses_it() {
    let (mut e, _) = engine(true);
    let vtable = class(&mut e, true, true);
    let actor = form(&mut e, vtable, 0x3b, 0x0010_0003);
    npc_accuracy::set(&mut e, ACTOR_REF, 0x0010_0003, 2.0);
    npc_accuracy::set(&mut e, ACTOR_BASE, 0x0010_0003, 2.0);
    let record = nvse::table::record_of(&e, REMOVE_EXTRA_ACCURACY_PENALTY_MULT);
    let execute = e.mem.u32(record + 0x18);
    let mut words = line(&mut e, REMOVE_EXTRA_ACCURACY_PENALTY_MULT, &[]);
    words[2] = actor;
    e.mem.set_f64(RESULT, 9.0);
    e.call(execute, &words);
    assert_eq!(npc_accuracy::get(&e, ACTOR_REF, 0x0010_0003), None);
    assert_eq!(npc_accuracy::get(&e, ACTOR_BASE, 0x0010_0003), Some(2.0));
    assert_eq!(e.mem.f64(RESULT), 0.0);
}

/// GetExtraAccuracyPenaltyMult reads what SetExtraAccuracyPenaltyMult stored: an NPC's, a
/// faction's or (without a form) the calling actor's multiplier; 1 for a form without one and for
/// a reference given as the form (as `GetExtraAccuracyPenaltyMult rBuf`).
#[test]
fn the_getter_reads_what_the_setter_stored() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let faction = form(&mut e, other, 0x08, 0x0010_0001);
    let npc = form(&mut e, other, 0x2a, 0x0010_0003);
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0004);
    refs(&mut e, &[faction, npc, actor]);
    let get = GET_EXTRA_ACCURACY_PENALTY_MULT;
    assert_eq!(call(&mut e, get, &[r(1)]).1, 1.0);
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(0.5), r(1)]);
    assert_eq!(call(&mut e, get, &[r(1)]).1, 0.5);
    assert_eq!(call(&mut e, get, &[r(2)]).1, 1.0);
    call(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, &[num(3.0), r(2)]);
    assert_eq!(call(&mut e, get, &[r(2)]).1, 3.0);
    call_on(&mut e, SET_EXTRA_ACCURACY_PENALTY_MULT, actor, &[num(2.0)]);
    assert_eq!(call_on(&mut e, get, actor, &[]).1, 2.0);
    // The actor given as the form: not a type the getter sorts by.
    assert_eq!(call(&mut e, get, &[r(3)]).1, 1.0);
}

/// The interface manager with its Pip-Boy mode `mode`; the open and close stand-ins' calls.
fn pip_boy(e: &mut Engine, mode: u32) -> (u32, Calls, Calls) {
    map_global(e, INTERFACE_MANAGER);
    let manager = e.mem.alloc(0x500);
    e.mem.set_u32(manager + PIP_BOY_MODE, mode);
    e.mem.set_u32(INTERFACE_MANAGER, manager);
    let open = record(e, OPEN_PIP_BOY, 0);
    let close = record(e, CLOSE_PIP_BOY, 0);
    (manager, open, close)
}

/// TogglePipBoy: closed, it opens on the menu given (none by default, as `eval GetPipBoyMode &&
/// TogglePipBoy` calls it); open (mode 3), it closes; between (mode 1), nothing but the result 1;
/// a menu JG does not list, nothing and 0.
#[test]
fn the_pip_boy_opens_or_closes() {
    let (mut e, _) = engine(true);
    let (manager, open, close) = pip_boy(&mut e, 0);
    assert_eq!(call(&mut e, TOGGLE_PIP_BOY, &[]).1, 1.0);
    assert_eq!(call(&mut e, TOGGLE_PIP_BOY, &[int(1023)]).1, 1.0);
    assert_eq!(
        *open.borrow(),
        [vec![manager, 0, 0], vec![manager, 0, 1023]]
    );
    assert_eq!(call(&mut e, TOGGLE_PIP_BOY, &[int(1004)]).1, 0.0);
    assert_eq!(open.borrow().len(), 2);
    e.mem.set_u32(manager + PIP_BOY_MODE, 3);
    assert_eq!(call(&mut e, TOGGLE_PIP_BOY, &[]).1, 1.0);
    assert_eq!(*close.borrow(), [vec![manager, 0]]);
    e.mem.set_u32(manager + PIP_BOY_MODE, 1);
    assert_eq!(call(&mut e, TOGGLE_PIP_BOY, &[]).1, 1.0);
    assert_eq!((open.borrow().len(), close.borrow().len()), (2, 1));
}

/// SetCameraShake writes the shake's strength and time; the result 1.
#[test]
fn the_camera_shake_is_written() {
    let (mut e, _) = engine(true);
    map_global(&mut e, SHAKE_STRENGTH);
    assert_eq!(
        call(&mut e, SET_CAMERA_SHAKE, &[num(2.5), num(0.75)]).1,
        1.0
    );
    assert_eq!(e.mem.f32(SHAKE_STRENGTH), 2.5);
    assert_eq!(e.mem.f32(SHAKE_TIME), 0.75);
}

/// A reference whose `Get3D` (vtable +0x1D0) answers `node`.
fn reference_with_3d(e: &mut Engine, node: u32) -> u32 {
    let vtable = class(e, true, false);
    e.register_double(GET_3D_FN, move |_, _| node.into_ret());
    e.mem.set_u32(vtable + GET_3D, GET_3D_FN);
    form(e, vtable, 0x3b, 0x0010_0010)
}

/// SetVelEx hands the reference's 3D, the velocity (as a point) and 1 to the game's push.
#[test]
fn the_velocity_goes_to_the_3d() {
    let (mut e, _) = engine(true);
    let refr = reference_with_3d(&mut e, 0x0abc_0000);
    let pushed = Rc::new(RefCell::new(Vec::new()));
    let log = pushed.clone();
    e.register_double(SET_VELOCITY, move |e, a| {
        let p: Vec<f32> = (0..3).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
        log.borrow_mut().push((a[0], p, a[2]));
        Ret::default()
    });
    let (_, result) = call_on(&mut e, SET_VEL_EX, refr, &[num(1.0), num(-2.0), num(300.0)]);
    assert_eq!(result, 1.0);
    assert_eq!(*pushed.borrow(), [(0x0abc_0000, vec![1.0, -2.0, 300.0], 1)]);
}

/// The two highlight commands hand their own call's words to the game's commands and answer
/// what those answer.
#[test]
fn the_highlights_are_the_games() {
    let (mut e, _) = engine(true);
    let highlight = record(&mut e, HIGHLIGHT_BODY_PART, 1);
    let deactivate = record(&mut e, DEACTIVATE_ALL_HIGHLIGHTS, 0);
    let words = line(&mut e, HIGHLIGHT_BODY_PART_ALT, &[num(0.5)]);
    assert_eq!(call(&mut e, HIGHLIGHT_BODY_PART_ALT, &[num(0.5)]).0, 1);
    assert_eq!(*highlight.borrow(), [words.to_vec()]);
    let words = line(&mut e, DEACTIVATE_ALL_HIGHLIGHTS_ALT, &[]);
    assert_eq!(call(&mut e, DEACTIVATE_ALL_HIGHLIGHTS_ALT, &[]).0, 0);
    assert_eq!(*deactivate.borrow(), [words.to_vec()]);
}

/// A compass target: the actor and its hostile byte.
fn target(e: &mut Engine, actor: u32, hostile: bool) -> u32 {
    let t = e.mem.alloc(8);
    e.mem.set_u32(t, actor);
    e.mem.set_u8(t + TARGET_IS_HOSTILE, u8::from(hostile));
    t
}

/// IsCompassHostile: 1 when one of the player's compass targets is the calling actor and hostile
/// (as `xiJ.IsCompassHostile`), past an empty target and the same actor not
/// hostile; 0 with only other or friendly targets.
#[test]
fn a_hostile_compass_target_is_found() {
    let (mut e, _) = engine(true);
    map_global(&mut e, PLAYER);
    let player = e.mem.alloc(0xe00);
    e.mem.set_u32(PLAYER, player);
    let (actor, other) = (0x0abc_1000, 0x0abc_2000);
    let friendly = target(&mut e, actor, false);
    let foe = target(&mut e, other, true);
    let calm = list(&mut e, &[foe, 0, friendly]);
    e.mem.set_u32(player + COMPASS_TARGETS, calm);
    assert_eq!(call_on(&mut e, IS_COMPASS_HOSTILE, actor, &[]).1, 0.0);
    let hostile = target(&mut e, actor, true);
    let tense = list(&mut e, &[foe, 0, friendly, hostile]);
    e.mem.set_u32(player + COMPASS_TARGETS, tense);
    assert_eq!(call_on(&mut e, IS_COMPASS_HOSTILE, actor, &[]).1, 1.0);
    e.mem.set_u32(player + COMPASS_TARGETS, 0);
    assert_eq!(call_on(&mut e, IS_COMPASS_HOSTILE, actor, &[]).1, 0.0);
}

/// An actor carrying one item whose one extra list is owned by `item_owner`; the container and
/// its owner; `GetExtraData` and `GetOwner` stood in; the alarm's calls.
fn thief(e: &mut Engine, item_owner: u32, owner: u32) -> (u32, u32, Calls) {
    let actor_class = class(e, true, true);
    let actor = form(e, actor_class, 0x3b, 0x0010_0020);
    let container_class = class(e, true, false);
    let container = form(e, container_class, 0x3a, 0x0010_0021);
    let ownership = e.mem.alloc(0x10);
    e.mem.set_u32(ownership + EXTRA_FIELD, item_owner);
    let extra_list = e.mem.alloc(0x20);
    let lists = list(e, &[extra_list]);
    let item = e.mem.alloc(0xc);
    e.mem.set_u32(item + ITEM_EXTRA_LISTS, lists);
    e.mem.set_u32(item + ITEM_OBJECT, 0x0abc_3000);
    let items = list(e, &[0, item]);
    let inventory = e.mem.alloc(8);
    e.mem.set_u32(inventory, items);
    let changes = e.mem.alloc(0x10);
    e.mem.set_u32(changes + EXTRA_FIELD, inventory);
    let actor_extra = actor + REFR_EXTRA;
    e.register_double(GET_EXTRA_DATA, move |_, a| {
        match (a[0], a[1]) {
            (l, EXTRA_CONTAINER_CHANGES) if l == actor_extra => changes,
            (l, EXTRA_OWNERSHIP) if l == extra_list => ownership,
            _ => 0,
        }
        .into_ret()
    });
    e.register_double(GET_OWNER, move |_, a| {
        (if a[0] == container { owner } else { 0 }).into_ret()
    });
    let alarm = record(e, STEAL_ALARM, 0);
    refs(e, &[container]);
    (actor, container, alarm)
}

/// SendStealingAlarm without the item check: the alarm for the container's owner, the result 1;
/// from a reference that is not an actor, nothing and 0.
#[test]
fn the_alarm_is_sent_for_the_owner() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let owner = form(&mut e, other, 0x08, 0x0010_0030);
    let (actor, container, alarm) = thief(&mut e, 0, owner);
    assert_eq!(call_on(&mut e, SEND_STEALING_ALARM, actor, &[r(1)]).1, 1.0);
    assert_eq!(*alarm.borrow(), [vec![actor, container, 0, 0, 1, owner]]);
    let plain = class(&mut e, true, false);
    let not_actor = form(&mut e, plain, 0x3a, 0x0010_0031);
    assert_eq!(
        call_on(&mut e, SEND_STEALING_ALARM, not_actor, &[r(1)]).1,
        0.0
    );
    assert_eq!(alarm.borrow().len(), 1);
}

/// SendStealingAlarm with the item check: the alarm only when an item's extra list is owned by a
/// form of the container's owner's id (another form object of that id counts); another owner, or
/// a container without one, nothing and 0.
#[test]
fn the_item_check_needs_an_item_of_the_owner() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let owner = form(&mut e, other, 0x08, 0x0010_0030);
    let same_id = form(&mut e, other, 0x08, 0x0010_0030);
    let stranger = form(&mut e, other, 0x08, 0x0010_0032);
    let (actor, container, alarm) = thief(&mut e, same_id, owner);
    assert_eq!(
        call_on(&mut e, SEND_STEALING_ALARM, actor, &[r(1), int(1)]).1,
        1.0
    );
    assert_eq!(*alarm.borrow(), [vec![actor, container, 0, 0, 1, owner]]);
    let (actor, _, alarm) = thief(&mut e, stranger, owner);
    assert_eq!(
        call_on(&mut e, SEND_STEALING_ALARM, actor, &[r(1), int(1)]).1,
        0.0
    );
    let (actor, _, unowned) = thief(&mut e, owner, 0);
    assert_eq!(
        call_on(&mut e, SEND_STEALING_ALARM, actor, &[r(1), int(1)]).1,
        0.0
    );
    assert!(alarm.borrow().is_empty() && unowned.borrow().is_empty());
}

/// ToggleDisableSaves: the calling script's mod (its id's top byte) blocks every kind of save, or
/// the kinds given, or none again with 0; a script of index 0xFF sets nothing (0); a new game
/// clears the blockers.
#[test]
fn saves_are_blocked_by_mod() {
    let (mut e, _) = engine(true);
    e.mem.set_u32(SCRIPT + 0xc, 0x0500_0123);
    assert_eq!(call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1)]).1, 1.0);
    assert_eq!(disabled_saves::get(&e, 5), Some(disabled_saves::ALL));
    call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1), int(0x10)]);
    assert_eq!(disabled_saves::get(&e, 5), Some(0x10));
    assert_eq!(call(&mut e, TOGGLE_DISABLE_SAVES, &[int(0)]).1, 1.0);
    assert_eq!(disabled_saves::get(&e, 5), None);
    e.mem.set_u32(SCRIPT + 0xc, 0xff00_0123);
    assert_eq!(call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1)]).1, 0.0);
    assert_eq!(disabled_saves::get(&e, 0xff), None);
    e.mem.set_u32(SCRIPT + 0xc, 0x0700_0123);
    call(&mut e, TOGGLE_DISABLE_SAVES, &[int(1)]);
    crate::systems::on_message(&mut e, nvse::plugins::msg::NEW_GAME);
    assert_eq!(disabled_saves::get(&e, 7), None);
}

/// SetAlwaysRun: the player's switch on or off, with the mover's flags (run bit set or cleared)
/// forced on it when asked; a negative switch changes nothing and answers 0.
#[test]
fn always_run_sets_the_switch_and_the_run_bit() {
    let (mut e, _) = engine(true);
    map_global(&mut e, PLAYER);
    let player = e.mem.alloc(0x700);
    e.mem.set_u32(PLAYER, player);
    let mover = e.mem.alloc(0xa0);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(mover, vtable);
    e.mem.set_u32(vtable + FORCE_MOVE_MODE, FORCE_MOVE_MODE_FN);
    let forced = record(&mut e, FORCE_MOVE_MODE_FN, 0);
    e.mem.set_u32(mover + MOVEMENT_FLAGS, 0x0001_0005);
    e.mem.set_u32(player + ACTOR_MOVER, mover);
    assert_eq!(call(&mut e, SET_ALWAYS_RUN, &[int(1)]).1, 1.0);
    assert_eq!(e.mem.u8(player + ALWAYS_RUN), 1);
    assert!(forced.borrow().is_empty());
    assert_eq!(call(&mut e, SET_ALWAYS_RUN, &[int(2), int(1)]).1, 1.0);
    assert_eq!(*forced.borrow(), [vec![mover, 0x0205]]);
    e.mem.set_u32(mover + MOVEMENT_FLAGS, 0x0205);
    assert_eq!(call(&mut e, SET_ALWAYS_RUN, &[int(0), int(1)]).1, 1.0);
    assert_eq!(e.mem.u8(player + ALWAYS_RUN), 0);
    assert_eq!(forced.borrow()[1], [mover, 0x0005]);
    assert_eq!(call(&mut e, SET_ALWAYS_RUN, &[int(-1), int(1)]).1, 0.0);
    assert_eq!(forced.borrow().len(), 2);
}
