//! Tests of `fn_gameplay::effects`'s commands, called through their records, over effect lists
//! built in the test and the game's cast, effect list and removal stood in.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{int, line, num, RESULT};
use nvse::vars::{Container, Data};
use std::cell::RefCell;
use std::rc::Rc;

const CAST: u32 = 0x00ec_43fb;
const GET_LIST: u32 = 0x0f20_0000;
const NOT_A_FORM: u32 = 0xdead;
const ALCH: u8 = 0x2f;
const SPEL: u8 = 0x14;

/// The removals the stand-in logged: each call's words.
type Removed = Rc<RefCell<Vec<Vec<u32>>>>;

/// An engine with the pages the singletons live in mapped, the cast stood in (the magic item is
/// its own form, except one marked [`NOT_A_FORM`]) and the effect list getter (the list head at the
/// actor's `+0xA4`), and the logged removals.
fn effects_engine() -> (Engine, Removed) {
    let (mut e, _) = engine(true);
    for page in [0x011d_e000u32, 0x011e_0000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.register_double(CAST, |e, a| {
        assert_eq!((a[2], a[3]), (rtti::MAGIC_ITEM, rtti::TES_FORM));
        if e.mem.u32(a[0] + 0x30) == NOT_A_FORM {
            0u32.into_ret()
        } else {
            a[0].into_ret()
        }
    });
    e.register_double(GET_LIST, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    let removed: Removed = Rc::default();
    let log = removed.clone();
    e.register_double(ACTIVE_EFFECT_REMOVE, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (e, removed)
}

/// An actor (or not) whose effect list is `list` (0 for none).
fn actor_with(e: &mut Engine, actor: bool, list: u32) -> u32 {
    let vtable = class(e, true, actor);
    let this = form(e, vtable, 0x3b, 0x0010_0001);
    let target = e.mem.alloc(0x10);
    e.mem.set_u32(target + GET_EFFECT_LIST, GET_LIST);
    e.mem.set_u32(this + MAGIC_TARGET, target);
    e.mem.set_u32(this + MAGIC_TARGET + 0x10, list);
    this
}

/// An effect item of `duration` over a base effect of `archtype` (flags 0).
fn item(e: &mut Engine, duration: u32, archtype: u8) -> u32 {
    let setting = e.mem.alloc(0xa0);
    e.mem.set_u8(setting + SETTING_ARCHTYPE, archtype);
    let item = e.mem.alloc(0x30);
    e.mem.set_u32(item + ITEM_DURATION, duration);
    e.mem.set_u32(item + ITEM_SETTING, setting);
    item
}

/// An active effect of the magic item `magic` and effect item `effect_item`, with the flags
/// (`bActive`, `bApplied`, `bTerminated`), elapsed time and duration.
fn active(
    e: &mut Engine,
    magic: u32,
    effect_item: u32,
    flags: [u8; 3],
    elapsed: f32,
    duration: f32,
) -> u32 {
    let effect = e.mem.alloc(0x50);
    e.mem.set_u32(effect + EFFECT_MAGIC_ITEM, magic);
    e.mem.set_u32(effect + EFFECT_EFFECT_ITEM, effect_item);
    e.mem.set_u8(effect + EFFECT_ACTIVE, flags[0]);
    e.mem.set_u8(effect + EFFECT_APPLIED, flags[1]);
    e.mem.set_u8(effect + EFFECT_TERMINATED, flags[2]);
    e.mem.set_f32(effect + EFFECT_TIME_ELAPSED, elapsed);
    e.mem.set_f32(effect + EFFECT_DURATION, duration);
    effect
}

/// A magic item (also its own form) of form type `kind` and id `id`.
fn magic(e: &mut Engine, kind: u8, id: u32) -> u32 {
    let vtable = class(e, false, false);
    form(e, vtable, kind, id)
}

/// Calls `opcode` on `this` with `args`; the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The elements of the array a result names.
fn items(e: &Engine, id: f64) -> Vec<Data> {
    let array = nvse::vars::array(e, id as u32).expect("an array");
    match &array.elements {
        Container::Array(v) => v.iter().map(|x| x.data.clone()).collect(),
        _ => panic!("a packed array"),
    }
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(
        name(MOD_NTH_TEMP_EFFECT_TIME_LEFT),
        "ModNthTempEffectTimeLeft"
    );
    assert_eq!(
        name(GET_TEMP_INGESTIBLE_EFFECTS),
        "GetTempIngestibleEffects"
    );
    assert_eq!(name(GET_PLAYING_EFFECT_SHADERS), "GetPlayingEffectShaders");
}

/// ValidTempEffect: no item, no duration or no base effect fail; archtype 0, 1 with flag 0x2000,
/// 11 to 13, 24 and 34 up pass; 1 without the flag, 2, 10, 14, 25 and 33 fail.
#[test]
fn a_temp_effect_is_by_duration_and_archtype() {
    let (mut e, _) = effects_engine();
    assert!(!valid_temp_effect(&e, 0));
    let no_duration = item(&mut e, 0, 0);
    assert!(!valid_temp_effect(&e, no_duration));
    let no_setting = item(&mut e, 5, 0);
    e.mem.set_u32(no_setting + ITEM_SETTING, 0);
    assert!(!valid_temp_effect(&e, no_setting));
    for (archtype, valid) in [
        (0, true),
        (2, false),
        (10, false),
        (11, true),
        (13, true),
        (14, false),
        (24, true),
        (25, false),
        (33, false),
        (34, true),
        (255, true),
    ] {
        let it = item(&mut e, 5, archtype);
        assert_eq!(valid_temp_effect(&e, it), valid, "archtype {archtype}");
    }
    let flagged = item(&mut e, 5, 1);
    assert!(!valid_temp_effect(&e, flagged));
    let setting = e.mem.u32(flagged + ITEM_SETTING);
    e.mem.set_u32(setting + SETTING_FLAGS, 0x2000);
    assert!(valid_temp_effect(&e, flagged));
}

/// ModNthTempEffectTimeLeft: the nth applied, temporary effect with a form (the ones not applied,
/// not temporary or without a form are not counted) has its elapsed time moved back by the float,
/// in single precision; it stays while the elapsed time does not pass its duration and is removed
/// (`Remove(true)`) when it does; the result 1. An index past the last: nothing changes, 0.
#[test]
fn the_nth_temp_effect_has_its_time_changed() {
    let (mut e, removed) = effects_engine();
    let temp = item(&mut e, 5, 0);
    let plain = item(&mut e, 5, 2);
    let potion = magic(&mut e, ALCH, 1);
    let other = magic(&mut e, ALCH, 2);
    let odd = magic(&mut e, SPEL, 3);
    e.mem.set_u32(odd + 0x30, NOT_A_FORM);
    let first = active(&mut e, potion, temp, [1, 1, 0], 0.1, 10.0);
    let skipped = [
        active(&mut e, potion, temp, [1, 0, 0], 1.0, 10.0),
        active(&mut e, potion, plain, [1, 1, 0], 1.0, 10.0),
        active(&mut e, 0, temp, [1, 1, 0], 1.0, 10.0),
        active(&mut e, odd, temp, [1, 1, 0], 1.0, 10.0),
        0,
    ];
    let second = active(&mut e, other, temp, [0, 1, 0], 8.0, 10.0);
    let mut nodes = vec![first];
    nodes.extend(skipped);
    nodes.push(second);
    let list = list(&mut e, &nodes);
    let actor = actor_with(&mut e, true, list);

    let result = call_on(
        &mut e,
        MOD_NTH_TEMP_EFFECT_TIME_LEFT,
        actor,
        &[int(0), num(0.2)],
    );
    assert_eq!(result, 1.0);
    assert_eq!(e.mem.f32(first + EFFECT_TIME_ELAPSED), 0.1f32 + -0.2f32);
    assert!(removed.borrow().is_empty());

    let result = call_on(
        &mut e,
        MOD_NTH_TEMP_EFFECT_TIME_LEFT,
        actor,
        &[int(1), num(-2.0)],
    );
    assert_eq!(result, 1.0);
    assert_eq!(e.mem.f32(second + EFFECT_TIME_ELAPSED), 10.0);
    assert!(removed.borrow().is_empty(), "equal to the duration stays");

    call_on(
        &mut e,
        MOD_NTH_TEMP_EFFECT_TIME_LEFT,
        actor,
        &[int(1), num(-2.5)],
    );
    assert_eq!(e.mem.f32(second + EFFECT_TIME_ELAPSED), 12.5);
    assert_eq!(*removed.borrow(), vec![vec![second, 1]]);

    let result = call_on(
        &mut e,
        MOD_NTH_TEMP_EFFECT_TIME_LEFT,
        actor,
        &[int(2), num(1.0)],
    );
    assert_eq!(result, 0.0);
    assert_eq!(e.mem.f32(first + EFFECT_TIME_ELAPSED), 0.1f32 + -0.2f32);
    assert_eq!(removed.borrow().len(), 1);
}

/// ModNthTempEffectTimeLeft on something that is not an actor, an actor with no effect list or an
/// empty one, or with a failed argument read: the result 0 and nothing changes.
#[test]
fn no_actor_or_effects_changes_nothing() {
    let (mut e, removed) = effects_engine();
    let temp = item(&mut e, 5, 0);
    let potion = magic(&mut e, ALCH, 1);
    let effect = active(&mut e, potion, temp, [1, 1, 0], 1.0, 10.0);
    let effects = list(&mut e, &[effect]);
    let not_actor = actor_with(&mut e, false, effects);
    let no_list = actor_with(&mut e, true, 0);
    let empty = e.mem.alloc(8);
    let empty_list = actor_with(&mut e, true, empty);
    let actor = actor_with(&mut e, true, effects);
    for this in [not_actor, no_list, empty_list] {
        let args = [int(0), num(-50.0)];
        assert_eq!(
            call_on(&mut e, MOD_NTH_TEMP_EFFECT_TIME_LEFT, this, &args),
            0.0
        );
    }
    assert_eq!(
        // A global by script reference 0 (none) for the float: the read fails.
        call_on(
            &mut e,
            MOD_NTH_TEMP_EFFECT_TIME_LEFT,
            actor,
            &[int(0), vec![b'G', 0, 0]]
        ),
        0.0
    );
    assert_eq!(e.mem.f32(effect + EFFECT_TIME_ELAPSED), 1.0);
    assert!(removed.borrow().is_empty());
}

/// GetTempIngestibleEffects: the player's active, unterminated, temporary effects of ingestibles,
/// as [form, time left, duration] per ingestible in the order they first appear; a later effect
/// of one with a longer duration replaces its numbers, a shorter or equal one does not; other
/// forms, effects not active, terminated, without a magic item, not temporary or not a form are
/// left out.
#[test]
fn the_players_ingestible_effects_are_listed() {
    let (mut e, _) = effects_engine();
    let temp = item(&mut e, 5, 0);
    let plain = item(&mut e, 5, 2);
    let (x, y, spell, odd) = (
        magic(&mut e, ALCH, 0x0010_0010),
        magic(&mut e, ALCH, 0x0010_0020),
        magic(&mut e, SPEL, 0x0010_0030),
        magic(&mut e, ALCH, 0x0010_0040),
    );
    e.mem.set_u32(odd + 0x30, NOT_A_FORM);
    let nodes = [
        active(&mut e, x, temp, [1, 1, 0], 10.0, 60.0),
        active(&mut e, y, temp, [1, 1, 0], 5.0, 20.0),
        active(&mut e, x, temp, [1, 1, 0], 10.0, 100.0),
        active(&mut e, x, temp, [1, 1, 0], 0.0, 30.0),
        active(&mut e, x, temp, [1, 1, 0], 0.0, 100.0),
        active(&mut e, y, temp, [0, 1, 0], 0.0, 99.0),
        active(&mut e, y, temp, [1, 1, 1], 0.0, 99.0),
        active(&mut e, y, plain, [1, 1, 0], 0.0, 99.0),
        active(&mut e, spell, temp, [1, 1, 0], 0.0, 99.0),
        active(&mut e, odd, temp, [1, 1, 0], 0.0, 99.0),
        active(&mut e, 0, temp, [1, 1, 0], 0.0, 99.0),
        0,
    ];
    let list = list(&mut e, &nodes);
    let player = actor_with(&mut e, true, list);
    e.mem.set_u32(PLAYER, player);

    let result = call_on(&mut e, GET_TEMP_INGESTIBLE_EFFECTS, 0, &[]);
    let entries = items(&e, result);
    let inner: Vec<Vec<Data>> = entries
        .iter()
        .map(|entry| match entry {
            Data::Array(id) => items(&e, f64::from(*id)),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        inner,
        vec![
            vec![
                Data::Form(0x0010_0010),
                Data::Number(90.0),
                Data::Number(100.0)
            ],
            vec![
                Data::Form(0x0010_0020),
                Data::Number(15.0),
                Data::Number(20.0)
            ],
        ]
    );
}

/// GetTempIngestibleEffects with no player, no effect list or no effects: an empty array.
#[test]
fn no_ingestible_effects_is_an_empty_array() {
    let (mut e, _) = effects_engine();
    e.mem.set_u32(PLAYER, 0);
    let result = call_on(&mut e, GET_TEMP_INGESTIBLE_EFFECTS, 0, &[]);
    assert!(result != 0.0 && items(&e, result).is_empty());
    for list in [0, e.mem.alloc(8)] {
        let player = actor_with(&mut e, true, list);
        e.mem.set_u32(PLAYER, player);
        let result = call_on(&mut e, GET_TEMP_INGESTIBLE_EFFECTS, 0, &[]);
        assert!(result != 0.0 && items(&e, result).is_empty());
    }
}

/// GetPlayingEffectShaders: the effect shaders of the process lists' shader hit effects that are
/// not stopped (flags 1) and whose target has the calling reference's form id, in list order;
/// other effects (another vtable), other targets, no target and empty nodes add nothing.
#[test]
fn the_shaders_playing_on_a_reference_are_listed() {
    let (mut e, _) = effects_engine();
    let this = actor_with(&mut e, true, 0);
    let same_id = actor_with(&mut e, true, 0);
    let other = magic(&mut e, 0x3b, 0x0010_0099);
    let shader = |e: &mut Engine, id| magic(e, 0x4b, id);
    let (s1, s2, s3) = (
        shader(&mut e, 0x71),
        shader(&mut e, 0x72),
        shader(&mut e, 0x73),
    );
    let hit = |e: &mut Engine, vtable: u32, target: u32, flags: u8, shader: u32| {
        let effect = e.mem.alloc(0x80);
        e.mem.set_u32(effect, vtable);
        e.mem.set_u32(effect + HIT_EFFECT_TARGET, target);
        e.mem.set_u8(effect + HIT_EFFECT_FLAGS, flags);
        e.mem.set_u32(effect + HIT_EFFECT_SHADER, shader);
        effect
    };
    let v = MAGIC_SHADER_HIT_EFFECT_VTABLE;
    let nodes = [
        hit(&mut e, v, this, 0, s1),
        hit(&mut e, v, this, 1, s3),
        hit(&mut e, v, other, 0, s3),
        hit(&mut e, v + 4, this, 0, s3),
        hit(&mut e, v, 0, 0, s3),
        0,
        hit(&mut e, v, same_id, 2, s2),
    ];
    let first = list(&mut e, &nodes);
    let (data, next) = (e.mem.u32(first), e.mem.u32(first + 4));
    e.mem.set_u32(PROCESS_LISTS + TEMP_EFFECTS, data);
    e.mem.set_u32(PROCESS_LISTS + TEMP_EFFECTS + 4, next);

    let result = call_on(&mut e, GET_PLAYING_EFFECT_SHADERS, this, &[]);
    assert_eq!(items(&e, result), vec![Data::Form(0x71), Data::Form(0x72)]);

    e.mem.set_u32(PROCESS_LISTS + TEMP_EFFECTS, 0);
    e.mem.set_u32(PROCESS_LISTS + TEMP_EFFECTS + 4, 0);
    let result = call_on(&mut e, GET_PLAYING_EFFECT_SHADERS, this, &[]);
    assert!(result != 0.0 && items(&e, result).is_empty());
}
