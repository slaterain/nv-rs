//! Tests of `weapons`'s commands, called through their records, with the game functions they call
//! stood in and the actors, weapons, poisons, nodes, forms and highlights built here.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{line, s as string_arg, RESULT};
use nvse::vars::{Container, Data};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The calls a stand-in saw: its address and words.
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// The console prints made: the format and the first two argument words.
type Printed = Rc<RefCell<Vec<(Vec<u8>, [u32; 2])>>>;

/// The stand-in of `BaseProcess::GetWeaponInfo`: the word at the process's +4.
const INFO_FN: u32 = 0x0f30_0000;

/// A weapon type that is not melee, and a skill that takes no poison.
const RIFLE: u8 = 3;
const OTHER_SKILL: u32 = 0x29;

/// The pages the commands read from the exe's data.
fn engine_with_pages() -> Engine {
    let (mut e, _) = engine(true);
    for page in [0x011c_3000u32, 0x011c_e000, 0x011d_8000, 0x011d_e000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e
}

/// Calls `opcode` on `this` with `args`, the result 9 before: the handler's `al` and the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// The call of `addr` made: its words logged.
fn record(log: &Log, addr: u32, words: &[u32]) {
    log.borrow_mut().push((addr, words.to_vec()));
}

/// The words of the calls to `addr`.
fn calls(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|(at, _)| *at == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

/// `addr` stood in: each call logged, `ret` answered.
fn stand_in(e: &mut Engine, log: &Log, addr: u32, ret: Ret) {
    let log = log.clone();
    e.register_double(addr, move |_, a| {
        record(&log, addr, a);
        ret
    });
}

/// A value in `st0`.
fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// Console mode on, each print's format and first two argument words kept.
fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed: Printed = Rc::default();
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = [e.mem.u32(a[2]), e.mem.u32(a[2] + 4)];
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The two argument words of a double.
fn double_words(value: f64) -> [u32; 2] {
    let bits = value.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_CALCULATED_SPREAD, "GetCalculatedSpread"),
        (APPLY_WEAPON_POISON, "ApplyWeaponPoison"),
        (EJECT_CASING, "EjectCasing"),
        (REMOVE_HIGHLIGHTED_REF, "RemoveHighlightedRef"),
        (GET_WEAPONS_FOR_MOD, "GetWeaponsForMod"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// An actor holding a weapon: its process answers `info` (the process's +4), which holds the
/// weapon and one extra data list.
struct Armed {
    actor: u32,
    process: u32,
    info: u32,
    weapon: u32,
    xdata: u32,
}

/// An actor of form id 0x14 holding a weapon of `skill`.
fn armed(e: &mut Engine, skill: u32) -> Armed {
    let weapon = e.mem.alloc(0x400);
    e.mem.set_u32(weapon + WEAPON_SKILL, skill);
    let xdata = e.mem.alloc(0x40);
    let lists = e.mem.alloc(8);
    e.mem.set_u32(lists, xdata);
    let info = e.mem.alloc(0x10);
    e.mem.set_u32(info + ITEM_EXTRA_LISTS, lists);
    e.mem.set_u32(info + ITEM_OBJECT, weapon);
    e.register(INFO_FN, |e, a| e.mem.u32(a[0] + 4).into_ret());
    let process_class = e.mem.alloc(0x200);
    e.mem.set_u32(process_class + GET_WEAPON_INFO, INFO_FN);
    let process = e.mem.alloc(0x10);
    e.mem.set_u32(process, process_class);
    e.mem.set_u32(process + 4, info);
    let vtable = class(e, true, true);
    let actor = form(e, vtable, 0x2a, 0x14);
    e.mem.set_u32(actor + BASE_PROCESS, process);
    Armed {
        actor,
        process,
        info,
        weapon,
        xdata,
    }
}

/// The weapon's spread, minimum spread and what the actor's gun skills answer.
const WEAPON_SPREAD_VALUE: f32 = 2.5;
const WEAPON_MIN_SPREAD_VALUE: f64 = 0.75;
const GUN_SKILL_SPREAD: f64 = 1.5;
const GUN_SKILL_PENALTY: f64 = 0.5;
const WOBBLE_ANGLE: f32 = 10.0;
const HIGH_PROCESS_ANGLE: f32 = 0.25;
const SPLIT_BEAM_VALUE: f32 = 3.0;

/// The spread's game functions stood in, over an armed actor: the mods `active` (a call of
/// `HasModEffectActive` answers whether its effect is in the list), the ammo's effect list
/// doubling the spread it is given, the process with its `angle1D0` when `high`.
fn gun(e: &mut Engine, log: &Log, active: &[u32], ammo: bool, high: bool) -> (Armed, u32) {
    let g = armed(e, OTHER_SKILL);
    let list = active.to_vec();
    let l = log.clone();
    e.register_double(HAS_MOD_EFFECT_ACTIVE, move |_, a| {
        record(&l, HAS_MOD_EFFECT_ACTIVE, a);
        u32::from(list.contains(&a[1])).into_ret()
    });
    stand_in(e, log, WEAPON_MIN_SPREAD, st0(WEAPON_MIN_SPREAD_VALUE));
    stand_in(e, log, WEAPON_SPREAD, st0(f64::from(WEAPON_SPREAD_VALUE)));
    let l = log.clone();
    e.register_double(ACTOR_GUN_SKILL, move |_, a| {
        record(&l, ACTOR_GUN_SKILL, a);
        st0(if a[1] == 1 {
            GUN_SKILL_SPREAD
        } else {
            GUN_SKILL_PENALTY
        })
    });
    let ammo_form = if ammo { e.mem.alloc(0x100) } else { 0 };
    stand_in(e, log, WEAPON_CURRENT_AMMO, ammo_form.into_ret());
    let l = log.clone();
    e.register_double(APPLY_AMMO_EFFECTS, move |_, a| {
        record(&l, APPLY_AMMO_EFFECTS, a);
        st0(f64::from(f32::from_bits(a[2]) * 2.0))
    });
    let angle = if high {
        let high = e.mem.alloc(0x400);
        e.mem
            .set_f32(high + HIGH_PROCESS_ANGLE_1D0, HIGH_PROCESS_ANGLE);
        high
    } else {
        0
    };
    stand_in(e, log, PROCESS_OF, angle.into_ret());
    stand_in(e, log, MOD_EFFECT_VALUE, st0(f64::from(SPLIT_BEAM_VALUE)));
    e.mem
        .set_f32(NPC_MAX_GUN_WOBBLE_ANGLE + SETTING_VALUE, WOBBLE_ANGLE);
    (g, ammo_form)
}

/// GetCalculatedSpread with the decrease-spread and split-beam mods and ammo: the weapon's
/// spread times the gun skill plus the minimum (asked with the mod's flag), in radians as a
/// float; the ammo's effects on it (their list at the ammo's +0xD4); the penalty skill times
/// `fNPCMaxGunWobbleAngle` in radians added (in double); `angle1D0` added; the split-beam mod's
/// value multiplying; echoed with the result.
#[test]
fn the_spread_is_the_weapons_with_its_mods_and_the_actors() {
    let mut e = engine_with_pages();
    let printed = console(&mut e);
    let log: Log = Rc::default();
    let (g, ammo) = gun(
        &mut e,
        &log,
        &[MOD_DECREASE_SPREAD, MOD_SPLIT_BEAM],
        true,
        true,
    );
    let deg = DEGREES_TO_RADIANS;
    let base = ((f64::from(WEAPON_SPREAD_VALUE) * GUN_SKILL_SPREAD + WEAPON_MIN_SPREAD_VALUE) * deg)
        as f32;
    let mut total = base * 2.0;
    total = (f64::from(total) + GUN_SKILL_PENALTY * f64::from(WOBBLE_ANGLE) * deg) as f32;
    total += HIGH_PROCESS_ANGLE;
    total *= SPLIT_BEAM_VALUE;
    let (ok, result) = call_on(&mut e, GET_CALCULATED_SPREAD, g.actor, &[]);
    assert_eq!((ok, result), (1, f64::from(total)));
    assert_eq!(
        calls(&log, HAS_MOD_EFFECT_ACTIVE),
        vec![vec![g.info, 3], vec![g.info, 0xc]]
    );
    assert_eq!(calls(&log, WEAPON_MIN_SPREAD), vec![vec![g.weapon, 1]]);
    assert_eq!(calls(&log, WEAPON_SPREAD), vec![vec![g.weapon, 1]]);
    assert_eq!(
        calls(&log, ACTOR_GUN_SKILL),
        vec![vec![g.actor, 1], vec![g.actor, 2]]
    );
    assert_eq!(
        calls(&log, WEAPON_CURRENT_AMMO),
        vec![vec![g.weapon, g.actor]]
    );
    assert_eq!(
        calls(&log, APPLY_AMMO_EFFECTS),
        vec![vec![3, ammo + 0xd4, base.to_bits()]]
    );
    assert_eq!(calls(&log, PROCESS_OF), vec![vec![g.actor]]);
    assert_eq!(calls(&log, MOD_EFFECT_VALUE), vec![vec![g.weapon, 0xc, 1]]);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            b"GetCalculatedSpread >> %f".to_vec(),
            double_words(f64::from(total))
        )]
    );
}

/// GetCalculatedSpread without mods, ammo or a high process: the weapon's spread asked without
/// the decrease flag, the ammo's effects asked with no list, no `angle1D0` added (5.28 reads it
/// unchecked), the split-beam value not asked; nothing echoed with the console off.
#[test]
fn the_spread_without_mods_ammo_or_a_high_process() {
    let mut e = engine_with_pages();
    let log: Log = Rc::default();
    let (g, _) = gun(&mut e, &log, &[], false, false);
    let deg = DEGREES_TO_RADIANS;
    let base = ((f64::from(WEAPON_SPREAD_VALUE) * GUN_SKILL_SPREAD + WEAPON_MIN_SPREAD_VALUE) * deg)
        as f32;
    let total = (f64::from(base * 2.0) + GUN_SKILL_PENALTY * f64::from(WOBBLE_ANGLE) * deg) as f32;
    let (ok, result) = call_on(&mut e, GET_CALCULATED_SPREAD, g.actor, &[]);
    assert_eq!((ok, result), (1, f64::from(total)));
    assert_eq!(calls(&log, WEAPON_MIN_SPREAD), vec![vec![g.weapon, 0]]);
    assert_eq!(calls(&log, WEAPON_SPREAD), vec![vec![g.weapon, 0]]);
    assert_eq!(
        calls(&log, APPLY_AMMO_EFFECTS),
        vec![vec![3, 0, base.to_bits()]]
    );
    assert!(calls(&log, MOD_EFFECT_VALUE).is_empty());
    assert_eq!(calls(&log, HAS_MOD_EFFECT_ACTIVE).len(), 2);
}

/// GetCalculatedSpread with nothing to measure: a reference that is no actor, an actor with no
/// process, a process with no weapon `ItemChange` and one without its form: the result 0 with no
/// game function called, still echoed in console mode.
#[test]
fn no_weapon_has_no_spread() {
    let mut e = engine_with_pages();
    let printed = console(&mut e);
    let log: Log = Rc::default();
    let (g, _) = gun(&mut e, &log, &[], true, true);
    let plain = class(&mut e, true, false);
    let not_actor = form(&mut e, plain, 0x2a, 0x15);
    e.mem.set_u32(not_actor + BASE_PROCESS, g.process);
    let actor_class = e.mem.u32(g.actor);
    let no_process = form(&mut e, actor_class, 0x2a, 0x16);
    let no_weapon = e.mem.alloc(0x10);
    for (this, info) in [
        (not_actor, g.info),
        (no_process, g.info),
        (g.actor, 0),
        (g.actor, no_weapon),
    ] {
        e.mem.set_u32(g.process + 4, info);
        assert_eq!(call_on(&mut e, GET_CALCULATED_SPREAD, this, &[]), (1, 0.0));
    }
    assert!(log.borrow().is_empty());
    assert_eq!(printed.borrow().len(), 4);
    assert!(printed
        .borrow()
        .iter()
        .all(|(format, words)| format == b"GetCalculatedSpread >> %f" && *words == [0, 0]));
}

/// An effect item whose base effect is missing, in [`alchemy`]'s list.
const NO_SETTING: u32 = u32::MAX;

/// An `AlchemyItem` with an effect item for each of `effects`: its base effect's flags (a
/// `NO_SETTING` one has no base effect) or `None` for a null item in the list.
fn alchemy(e: &mut Engine, effects: &[Option<u32>]) -> u32 {
    let poison = e.mem.alloc(0x100);
    e.mem.set_u32(poison, VTBL_ALCHEMY_ITEM);
    let items: Vec<u32> = effects
        .iter()
        .map(|flags| match flags {
            None => 0,
            Some(flags) => {
                let setting = if *flags == NO_SETTING {
                    0
                } else {
                    let setting = e.mem.alloc(0x100);
                    e.mem.set_u32(setting + EFFECT_SETTING_FLAGS, *flags);
                    setting
                };
                let item = e.mem.alloc(0x20);
                e.mem.set_u32(item + EFFECT_ITEM_SETTING, setting);
                item
            }
        })
        .collect();
    let first = list(e, &items);
    e.mem.set_u32(poison + ALCHEMY_EFFECTS, e.mem.u32(first));
    e.mem
        .set_u32(poison + ALCHEMY_EFFECTS + 4, e.mem.u32(first + 4));
    poison
}

/// An engine with `UpdateExtraPoison` and `RemoveExtra` stood in, their calls logged.
fn poison_engine() -> (Engine, Log) {
    let mut e = engine_with_pages();
    let log: Log = Rc::default();
    stand_in(&mut e, &log, UPDATE_EXTRA_POISON, Ret::default());
    stand_in(&mut e, &log, REMOVE_EXTRA, Ret::default());
    (e, log)
}

/// ApplyWeaponPoison on an actor holding a Melee Weapons or Unarmed weapon: the poison goes on
/// its first extra data list (`UpdateExtraPoison`, the list and the poison), and with no poison
/// argument its `ExtraPoison` (63) is removed (`RemoveExtra`); the result 1 in both.
#[test]
fn a_held_melee_weapon_takes_or_loses_a_poison() {
    for skill in [AV_MELEE_WEAPONS, AV_UNARMED] {
        let (mut e, log) = poison_engine();
        let g = armed(&mut e, skill);
        let poison = alchemy(&mut e, &[Some(4), Some(5)]);
        refs(&mut e, &[poison]);
        assert_eq!(
            call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[r(1)]),
            (1, 1.0)
        );
        assert_eq!(call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[]), (1, 1.0));
        assert_eq!(
            calls(&log, UPDATE_EXTRA_POISON),
            vec![vec![g.xdata, poison]]
        );
        assert_eq!(calls(&log, REMOVE_EXTRA), vec![vec![g.xdata, 63]]);
    }
}

/// ApplyWeaponPoison on an actor that holds nothing it applies to: a weapon of another skill, no
/// extra data list, no weapon `ItemChange`, no process (5.28 reads it unchecked): the result 0
/// and nothing called.
#[test]
fn an_actor_without_a_melee_weapon_with_a_list_is_left_alone() {
    let (mut e, log) = poison_engine();
    let poison = alchemy(&mut e, &[Some(4)]);
    refs(&mut e, &[poison]);
    let g = armed(&mut e, OTHER_SKILL);
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[r(1)]),
        (1, 0.0)
    );
    e.mem.set_u32(g.weapon + WEAPON_SKILL, AV_MELEE_WEAPONS);
    let no_lists = e.mem.alloc(0x10);
    e.mem.set_u32(no_lists + ITEM_OBJECT, g.weapon);
    for (info, process) in [(no_lists, g.process), (0, g.process), (g.info, 0)] {
        e.mem.set_u32(g.process + 4, info);
        e.mem.set_u32(g.actor + BASE_PROCESS, process);
        assert_eq!(
            call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[r(1)]),
            (1, 0.0)
        );
    }
    assert!(log.borrow().is_empty());
}

/// ApplyWeaponPoison with something that is not a poison: a form that is no `AlchemyItem`, an
/// alchemy item with a non-detrimental effect, with no effects, or whose last effect item has no
/// base effect, and a read that fails: the result 0 and nothing called; a null effect item among
/// detrimental ones is passed over.
#[test]
fn only_a_poison_is_applied() {
    let (mut e, log) = poison_engine();
    let g = armed(&mut e, AV_MELEE_WEAPONS);
    let vtable = class(&mut e, true, false);
    let other = form(&mut e, vtable, 0x2a, 0x40);
    let mixed = alchemy(&mut e, &[Some(4), Some(0), Some(4)]);
    let empty = alchemy(&mut e, &[]);
    let unset = alchemy(&mut e, &[Some(4), Some(NO_SETTING)]);
    let passed = alchemy(&mut e, &[Some(4), None, Some(4)]);
    refs(&mut e, &[other, mixed, empty, unset, passed]);
    for index in 1..=4 {
        assert_eq!(
            call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[r(index)]),
            (1, 0.0)
        );
    }
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[unreadable()]),
        (1, 0.0)
    );
    assert!(log.borrow().is_empty());
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, g.actor, &[r(5)]),
        (1, 1.0)
    );
    assert_eq!(
        calls(&log, UPDATE_EXTRA_POISON),
        vec![vec![g.xdata, passed]]
    );
}

/// ApplyWeaponPoison on an inventory reference (xNVSE's, by its id): its item and extra data list
/// take the poison; a plain reference that is none, one whose stack has no extra data list, and
/// one whose weapon is of another skill: the result 0.
#[test]
fn an_inventory_reference_takes_the_poison() {
    let (mut e, log) = poison_engine();
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0055_a2f0, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0xff00_0801);
        a[0].into_ret()
    });
    let weapon = e.mem.alloc(0x400);
    e.mem.set_u32(weapon + WEAPON_SKILL, AV_UNARMED);
    let xdata = e.mem.alloc(0x40);
    let poison = alchemy(&mut e, &[Some(4)]);
    refs(&mut e, &[poison]);
    let data = nvse::invref::Data {
        item: weapon,
        entry: 0,
        xdata,
    };
    let refr = nvse::invref::create(&mut e, 0, data, false);
    let vtable = class(&mut e, true, false);
    e.mem.set_u32(refr, vtable);
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, refr, &[r(1)]),
        (1, 1.0)
    );
    assert_eq!(calls(&log, UPDATE_EXTRA_POISON), vec![vec![xdata, poison]]);
    let plain = form(&mut e, vtable, 0x45, 0x0010_0000);
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, plain, &[r(1)]),
        (1, 0.0)
    );
    let data = nvse::invref::get(&mut e, 0xff00_0801).unwrap();
    data.data.xdata = 0;
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, refr, &[r(1)]),
        (1, 0.0)
    );
    let data = nvse::invref::get(&mut e, 0xff00_0801).unwrap();
    data.data.xdata = xdata;
    e.mem.set_u32(weapon + WEAPON_SKILL, OTHER_SKILL);
    assert_eq!(
        call_on(&mut e, APPLY_WEAPON_POISON, refr, &[r(1)]),
        (1, 0.0)
    );
    assert_eq!(calls(&log, UPDATE_EXTRA_POISON).len(), 1);
    assert!(calls(&log, REMOVE_EXTRA).is_empty());
}

/// Each `EjectShellCasing` call: its words, the casing model's path and the casing node's world
/// transform then.
type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec<u8>, Vec<u8>)>>>;

/// What an ejection sees and the scene it runs in.
struct Scene {
    actor: u32,
    weapon: u32,
    root: u32,
    casing: u32,
    original: u32,
    log: Log,
    names: Rc<RefCell<HashMap<u32, Vec<u8>>>>,
    seen: Seen,
}

/// The bytes of a transform filled with `byte`.
fn transform(byte: u8) -> [u8; TRANSFORM_SIZE] {
    [byte; TRANSFORM_SIZE]
}

/// Text with its end at a new address.
fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    at
}

/// A node with `byte` as its world transform.
fn node(e: &mut Engine, byte: u8) -> u32 {
    let node = e.mem.alloc(0x100);
    e.mem.write(node + WORLD_TRANSFORM, &transform(byte));
    node
}

/// A non-player actor holding a rifle whose casing model text is `original`, with a scene root
/// holding `Muzzle` and `ShellCasingNode` (`has_nodes`), the game functions stood in: the
/// string table (each handle's count at its -8, 2 at first), the node search by name,
/// `GetEquippedWeapon` and `EjectShellCasing` (which keeps its words, the casing model's text
/// and the casing node's transform as it saw them).
fn scene(e: &mut Engine, original: &[u8], has_nodes: [bool; 2]) -> Scene {
    let log: Log = Rc::default();
    let weapon = e.mem.alloc(0x400);
    e.mem.set_u8(weapon + WEAPON_TYPE, RIFLE);
    let original_text = if original.is_empty() {
        0
    } else {
        put_text(e, original)
    };
    e.mem.set_u32(weapon + CASING_MODEL_TEXT, original_text);
    e.mem
        .set_u16(weapon + CASING_MODEL_LENGTH, original.len() as u16);
    let vtable = class(e, true, true);
    let actor = form(e, vtable, 0x2a, 0x14);
    let root = e.mem.alloc(0x100);
    let state = e.mem.alloc(0x20);
    e.mem.set_u32(state + RENDER_STATE_ROOT, root);
    e.mem.set_u32(actor + REFR_RENDER_STATE, state);
    let muzzle = node(e, 0xbb);
    let casing = node(e, 0xaa);
    let mut nodes: HashMap<Vec<u8>, u32> = HashMap::new();
    if has_nodes[0] {
        nodes.insert(b"Muzzle".to_vec(), muzzle);
    }
    if has_nodes[1] {
        nodes.insert(SHELL_CASING_NODE.to_vec(), casing);
    }
    let names: Rc<RefCell<HashMap<u32, Vec<u8>>>> = Rc::default();
    let table = names.clone();
    e.register_double(ADD_STRING, move |e, a| {
        let handle = e.mem.alloc(0x40) + STRING_COUNT;
        e.mem.set_u32(handle - STRING_COUNT, 2);
        table.borrow_mut().insert(handle, e.mem.cstr(a[0]));
        handle.into_ret()
    });
    let (table, l) = (names.clone(), log.clone());
    e.register_double(GET_OBJECT_BY_NAME, move |e, a| {
        record(&l, GET_OBJECT_BY_NAME, a);
        let name = table.borrow()[&e.mem.u32(a[1])].clone();
        nodes.get(&name).copied().unwrap_or(0).into_ret()
    });
    stand_in(e, &log, ACTOR_GET_EQUIPPED_WEAPON, weapon.into_ret());
    let seen: Seen = Rc::default();
    let s = seen.clone();
    e.register_double(EJECT_SHELL_CASING, move |e, a| {
        let mut moved = transform(0);
        e.mem.read(casing + WORLD_TRANSFORM, &mut moved);
        let text = e.mem.u32(weapon + CASING_MODEL_TEXT);
        s.borrow_mut()
            .push((a.to_vec(), e.mem.cstr(text), moved.to_vec()));
        Ret::default()
    });
    Scene {
        actor,
        weapon,
        root,
        casing,
        original: original_text,
        log,
        names,
        seen,
    }
}

/// The casing node's world transform.
fn casing_transform(e: &Engine, s: &Scene) -> Vec<u8> {
    let mut bytes = transform(0);
    e.mem.read(s.casing + WORLD_TRANSFORM, &mut bytes);
    bytes.to_vec()
}

/// EjectCasing with a node name and a casing path on a non-player actor: its root's `Muzzle` and
/// `ShellCasingNode` looked up in that order (the scene graph searched), the casing node taking
/// the muzzle's world transform and the weapon's casing text the path while the shell is
/// ejected (`EjectShellCasing`, the weapon and the actor), then both as they were; the temporary
/// names' counts taken down; the result 1.
#[test]
fn a_casing_is_ejected_from_another_node_with_another_model() {
    let mut e = engine_with_pages();
    let s = scene(&mut e, b"casing.nif", [true, true]);
    let (ok, result) = call_on(
        &mut e,
        EJECT_CASING,
        s.actor,
        &[string_arg(b"Muzzle"), string_arg(b"mine.nif")],
    );
    assert_eq!((ok, result), (1, 1.0));
    assert_eq!(
        s.seen.borrow().as_slice(),
        &[(
            vec![s.weapon, s.actor],
            b"mine.nif".to_vec(),
            transform(0xbb).to_vec()
        )]
    );
    assert_eq!(casing_transform(&e, &s), transform(0xaa).to_vec());
    assert_eq!(e.mem.u32(s.weapon + CASING_MODEL_TEXT), s.original);
    assert_eq!(e.mem.u16(s.weapon + CASING_MODEL_LENGTH), 10);
    assert_eq!(e.mem.cstr(s.original), b"casing.nif");
    let names = s.names.borrow();
    let mut asked: Vec<_> = names
        .iter()
        .map(|(handle, name)| (*handle, name.clone(), e.mem.u32(handle - STRING_COUNT)))
        .collect();
    asked.sort();
    let asked: Vec<_> = asked
        .into_iter()
        .map(|(_, name, count)| (name, count))
        .collect();
    assert_eq!(
        asked,
        vec![(b"Muzzle".to_vec(), 1), (SHELL_CASING_NODE.to_vec(), 1)]
    );
    assert_eq!(calls(&s.log, GET_OBJECT_BY_NAME).len(), 2);
    for call in calls(&s.log, GET_OBJECT_BY_NAME) {
        assert_eq!((call[0], call[2]), (s.root, 1));
    }
}

/// EjectCasing with no node name and no path: just the ejection, no node looked up, the casing
/// model untouched; with a path and no text (a null pointer, or a length of 0 with a text) the
/// text afterwards is the game's empty text, the length kept; with a node name only, both nodes
/// are needed or nothing moves.
#[test]
fn the_casing_is_left_alone_unless_asked() {
    let mut e = engine_with_pages();
    let s = scene(&mut e, b"casing.nif", [true, true]);
    assert_eq!(call_on(&mut e, EJECT_CASING, s.actor, &[]), (1, 1.0));
    assert!(calls(&s.log, GET_OBJECT_BY_NAME).is_empty());
    assert_eq!(s.seen.borrow()[0].1, b"casing.nif");
    assert_eq!(casing_transform(&e, &s), transform(0xaa).to_vec());

    let mut e = engine_with_pages();
    let s = scene(&mut e, b"", [true, true]);
    let path = string_arg(b"mine.nif");
    assert_eq!(
        call_on(&mut e, EJECT_CASING, s.actor, &[string_arg(b""), path]),
        (1, 1.0)
    );
    assert_eq!(s.seen.borrow()[0].1, b"mine.nif");
    assert_eq!(e.mem.u32(s.weapon + CASING_MODEL_TEXT), EMPTY_TEXT);
    assert_eq!(e.mem.u16(s.weapon + CASING_MODEL_LENGTH), 0);

    let mut e = engine_with_pages();
    let s = scene(&mut e, b"casing.nif", [true, true]);
    e.mem.set_u16(s.weapon + CASING_MODEL_LENGTH, 0);
    let path = string_arg(b"mine.nif");
    call_on(&mut e, EJECT_CASING, s.actor, &[string_arg(b""), path]);
    assert_eq!(e.mem.u32(s.weapon + CASING_MODEL_TEXT), EMPTY_TEXT);

    for nodes in [[false, true], [true, false]] {
        let mut e = engine_with_pages();
        let s = scene(&mut e, b"casing.nif", nodes);
        let name = string_arg(b"Muzzle");
        let none = string_arg(b"");
        assert_eq!(
            call_on(&mut e, EJECT_CASING, s.actor, &[name, none]),
            (1, 1.0)
        );
        assert_eq!(s.seen.borrow()[0].2, transform(0xaa).to_vec());
        assert_eq!(calls(&s.log, GET_OBJECT_BY_NAME).len(), 2);
    }
}

/// EjectCasing on the player takes the first-person node (the player's +0x694) unless the player
/// is in third person, when its render state's root is searched like any actor's.
#[test]
fn the_player_is_searched_in_its_own_view() {
    let mut e = engine_with_pages();
    let s = scene(&mut e, b"casing.nif", [true, true]);
    let player = e.mem.alloc(0x700);
    e.mem.set_u32(player, e.mem.u32(s.actor));
    e.mem.set_u32(player + 0xc, 0x14);
    e.mem.set_u32(
        player + REFR_RENDER_STATE,
        e.mem.u32(s.actor + REFR_RENDER_STATE),
    );
    let first = e.mem.alloc(0x100);
    e.mem.set_u32(player + PLAYER_NODE, first);
    e.mem.set_u32(PLAYER, player);
    let name = string_arg(b"Muzzle");
    let none = string_arg(b"");
    assert_eq!(
        call_on(&mut e, EJECT_CASING, player, &[name.clone(), none.clone()]),
        (1, 1.0)
    );
    assert_eq!(calls(&s.log, GET_OBJECT_BY_NAME)[0][0], first);
    e.mem.set_u8(player + PLAYER_IS_3RD_PERSON, 1);
    call_on(&mut e, EJECT_CASING, player, &[name, none]);
    assert_eq!(calls(&s.log, GET_OBJECT_BY_NAME)[2][0], s.root);
}

/// EjectCasing's failures, each the result 0 and false: a read that fails, no calling
/// reference, a reference that is no actor, no equipped weapon and a melee one (type 2 or less);
/// the ejection is not made.
#[test]
fn nothing_is_ejected_without_a_ranged_weapon() {
    let mut e = engine_with_pages();
    let s = scene(&mut e, b"casing.nif", [true, true]);
    let name = string_arg(b"Muzzle");
    assert_eq!(
        call_on(&mut e, EJECT_CASING, s.actor, &[unreadable(), name.clone()]),
        (0, 0.0)
    );
    assert_eq!(call_on(&mut e, EJECT_CASING, 0, &[]), (0, 0.0));
    let plain = class(&mut e, true, false);
    let object = form(&mut e, plain, 0x2a, 0x16);
    assert_eq!(call_on(&mut e, EJECT_CASING, object, &[]), (0, 0.0));
    e.mem.set_u8(s.weapon + WEAPON_TYPE, TWO_HAND_MELEE);
    assert_eq!(call_on(&mut e, EJECT_CASING, s.actor, &[]), (0, 0.0));
    e.mem.set_u8(s.weapon + WEAPON_TYPE, 0);
    assert_eq!(call_on(&mut e, EJECT_CASING, s.actor, &[]), (0, 0.0));
    stand_in(&mut e, &s.log, ACTOR_GET_EQUIPPED_WEAPON, 0u32.into_ret());
    assert_eq!(call_on(&mut e, EJECT_CASING, s.actor, &[]), (0, 0.0));
    assert!(s.seen.borrow().is_empty());
}

/// The data handler with `objects` in its object list, in order.
fn data_handler(e: &mut Engine, objects: &[u32]) {
    let handler = e.mem.alloc(0x20);
    let list = e.mem.alloc(0x20);
    e.mem.set_u32(DATA_HANDLER, handler);
    e.mem.set_u32(handler + DATA_HANDLER_OBJECTS, list);
    e.mem.set_u32(
        list + OBJECT_LIST_HEAD,
        objects.first().copied().unwrap_or(0),
    );
    for pair in objects.windows(2) {
        e.mem.set_u32(pair[0] + OBJECT_NEXT, pair[1]);
    }
}

/// A form of type `kind` and id `id`, large enough for a weapon, with its mods `mods`.
fn object(e: &mut Engine, kind: u8, id: u32, mods: [u32; 3]) -> u32 {
    let vtable = class(e, false, false);
    let object = e.mem.alloc(0x400);
    e.mem.set_u32(object, vtable);
    e.mem.set_u8(object + FORM_TYPE, kind);
    e.mem.set_u32(object + 0xc, id);
    for (slot, imod) in mods.into_iter().enumerate() {
        e.mem
            .set_u32(object + WEAPON_ITEM_MODS + 4 * slot as u32, imod);
    }
    object
}

/// The form ids an array result names.
fn forms(e: &Engine, id: f64) -> Vec<Data> {
    let array = nvse::vars::array(e, id as u32).expect("an array");
    match &array.elements {
        Container::Array(v) => v.iter().map(|x| x.data.clone()).collect(),
        _ => panic!("a packed array"),
    }
}

/// GetWeaponsForMod: the weapons among the data handler's objects, in its order, with the mod in
/// any of their three slots (once each, in the third as in the first), not other forms that hold
/// it; echoed `Found %d weapon(s)` with their number.
#[test]
fn the_weapons_for_a_mod_are_listed() {
    let mut e = engine_with_pages();
    let printed = console(&mut e);
    let scope = object(&mut e, 0x67, 0x0010_0001, [0; 3]);
    let other_mod = object(&mut e, 0x67, 0x0010_0002, [0; 3]);
    let first = object(&mut e, 0x28, 0x0010_0010, [scope, 0, 0]);
    let skipped = object(&mut e, 0x28, 0x0010_0011, [other_mod, 0, 0]);
    let third = object(&mut e, 0x28, 0x0010_0012, [other_mod, other_mod, scope]);
    let twice = object(&mut e, 0x28, 0x0010_0013, [scope, scope, scope]);
    let not_a_weapon = object(&mut e, 0x2a, 0x0010_0014, [scope, 0, 0]);
    data_handler(&mut e, &[first, skipped, not_a_weapon, third, twice]);
    refs(&mut e, &[scope]);
    let (ok, id) = call_on(&mut e, GET_WEAPONS_FOR_MOD, 0, &[r(1)]);
    assert_eq!(ok, 1);
    assert_eq!(
        forms(&e, id),
        [0x0010_0010, 0x0010_0012, 0x0010_0013]
            .map(Data::Form)
            .to_vec()
    );
    let printed = printed.borrow();
    assert_eq!(printed.len(), 1);
    assert_eq!(printed[0].0, b"GetWeaponsForMod >> Found %d weapon(s)");
    assert_eq!(printed[0].1[0], 3);
}

/// GetWeaponsForMod with a mod nothing uses: an empty array, echoed with 0.
#[test]
fn a_mod_without_weapons_gives_an_empty_array() {
    let mut e = engine_with_pages();
    let printed = console(&mut e);
    let scope = object(&mut e, 0x67, 0x0010_0001, [0; 3]);
    let weapon = object(&mut e, 0x28, 0x0010_0010, [0; 3]);
    data_handler(&mut e, &[weapon]);
    refs(&mut e, &[scope]);
    let (ok, id) = call_on(&mut e, GET_WEAPONS_FOR_MOD, 0, &[r(1)]);
    assert_eq!(ok, 1);
    assert!(forms(&e, id).is_empty());
    assert_eq!(
        printed.borrow()[0].0,
        b"GetWeaponsForMod >> Found %d weapon(s)"
    );
    assert_eq!(printed.borrow()[0].1[0], 0);
}

/// GetWeaponsForMod with something that is no weapon mod (a weapon, no form, a read that
/// fails): the result 0, no array made, nothing echoed.
#[test]
fn only_a_weapon_mod_is_looked_up() {
    let mut e = engine_with_pages();
    let printed = console(&mut e);
    let weapon = object(&mut e, 0x28, 0x0010_0010, [0; 3]);
    data_handler(&mut e, &[weapon]);
    refs(&mut e, &[weapon, 0]);
    for args in [vec![r(1)], vec![r(2)], vec![unreadable()]] {
        assert_eq!(call_on(&mut e, GET_WEAPONS_FOR_MOD, 0, &args), (1, 0.0));
    }
    assert!(printed.borrow().is_empty());
}

/// A manager whose `GetVATSHighlightData` answers `data` with `entries` highlighted (the
/// reference and its node, a node being the reference plus 0x1000), the main highlight `main`
/// and the state 5; the data and the calls made.
fn vats(e: &mut Engine, entries: &[u32], main: u32) -> (u32, u32, Log) {
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(INTERFACE_MANAGER, manager);
    let data = e.mem.alloc(HIGHLIGHTED_REFS + 32 * HIGHLIGHTED_REF_SIZE);
    e.mem.set_u32(data + HIGHLIGHT_STATE, 5);
    e.mem.set_u32(data + HIGHLIGHT_MAIN, main);
    e.mem.set_u32(data + HIGHLIGHT_MAIN + 4, main + 0x1000);
    e.mem.set_u32(data + NUM_HIGHLIGHTED, entries.len() as u32);
    for (i, &reference) in entries.iter().enumerate() {
        let at = data + HIGHLIGHTED_REFS + HIGHLIGHTED_REF_SIZE * i as u32;
        e.mem.set_u32(at, reference);
        e.mem.set_u32(at + 4, reference + 0x1000);
    }
    let log: Log = Rc::default();
    stand_in(e, &log, GET_VATS_HIGHLIGHT_DATA, data.into_ret());
    (manager, data, log)
}

/// The highlighted references and nodes of `data`, the first `count` of them.
fn highlighted(e: &Engine, data: u32, count: u32) -> Vec<(u32, u32)> {
    (0..count)
        .map(|i| {
            let at = data + HIGHLIGHTED_REFS + HIGHLIGHTED_REF_SIZE * i;
            (e.mem.u32(at), e.mem.u32(at + 4))
        })
        .collect()
}

/// RemoveHighlightedRef on a reference highlighted in the middle: the last matching entry taken
/// out (searched from the end, so the later of two), the last entry moved into its place, the
/// count down; the main highlight, when it was the reference, becomes the first entry; the
/// result 1.
#[test]
fn a_highlight_is_replaced_by_the_last() {
    let mut e = engine_with_pages();
    let (manager, data, log) = vats(&mut e, &[0xa0, 0xb0, 0xc0], 0xb0);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0xb0, &[]), (1, 1.0));
    assert_eq!(calls(&log, GET_VATS_HIGHLIGHT_DATA), vec![vec![manager]]);
    assert_eq!(e.mem.u32(data + NUM_HIGHLIGHTED), 2);
    assert_eq!(
        highlighted(&e, data, 3),
        vec![(0xa0, 0x10a0), (0xc0, 0x10c0), (0xc0, 0x10c0)]
    );
    assert_eq!(
        (
            e.mem.u32(data + HIGHLIGHT_MAIN),
            e.mem.u32(data + HIGHLIGHT_MAIN + 4)
        ),
        (0xa0, 0x10a0)
    );
    assert_eq!(e.mem.u32(data + HIGHLIGHT_STATE), 5);
}

/// RemoveHighlightedRef on the last highlight, and on a reference highlighted twice (the later
/// one goes): the entry cleared; the main highlight kept when it is another reference.
#[test]
fn the_last_highlight_is_cleared() {
    let mut e = engine_with_pages();
    let (_, data, _) = vats(&mut e, &[0xa0, 0xb0, 0xa0], 0xb0);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0xa0, &[]), (1, 1.0));
    assert_eq!(e.mem.u32(data + NUM_HIGHLIGHTED), 2);
    assert_eq!(
        highlighted(&e, data, 3),
        vec![(0xa0, 0x10a0), (0xb0, 0x10b0), (0, 0)]
    );
    assert_eq!(e.mem.u32(data + HIGHLIGHT_MAIN), 0xb0);
    assert_eq!(e.mem.u32(data + HIGHLIGHT_STATE), 5);
}

/// RemoveHighlightedRef on the only highlight: the entry, the main highlight (reference and
/// node) and the state cleared, the count 0.
#[test]
fn the_only_highlight_clears_the_state() {
    let mut e = engine_with_pages();
    let (_, data, _) = vats(&mut e, &[0xa0], 0xa0);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0xa0, &[]), (1, 1.0));
    assert_eq!(e.mem.u32(data + NUM_HIGHLIGHTED), 0);
    assert_eq!(highlighted(&e, data, 1), vec![(0, 0)]);
    assert_eq!(
        (
            e.mem.u32(data + HIGHLIGHT_MAIN),
            e.mem.u32(data + HIGHLIGHT_MAIN + 4),
            e.mem.u32(data + HIGHLIGHT_STATE)
        ),
        (0, 0, 0)
    );
}

/// RemoveHighlightedRef on a reference not highlighted, with no calling reference (the manager
/// not asked) or no interface manager: the result 0 and the data untouched.
#[test]
fn an_unhighlighted_reference_changes_nothing() {
    let mut e = engine_with_pages();
    let (_, data, log) = vats(&mut e, &[0xa0, 0xb0], 0xa0);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0xc0, &[]), (1, 0.0));
    assert_eq!(calls(&log, GET_VATS_HIGHLIGHT_DATA).len(), 1);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0, &[]), (1, 0.0));
    assert_eq!(calls(&log, GET_VATS_HIGHLIGHT_DATA).len(), 1);
    e.mem.set_u32(INTERFACE_MANAGER, 0);
    assert_eq!(call_on(&mut e, REMOVE_HIGHLIGHTED_REF, 0xa0, &[]), (1, 0.0));
    assert_eq!(calls(&log, GET_VATS_HIGHLIGHT_DATA).len(), 1);
    assert_eq!(e.mem.u32(data + NUM_HIGHLIGHTED), 2);
    assert_eq!(
        highlighted(&e, data, 2),
        vec![(0xa0, 0x10a0), (0xb0, 0x10b0)]
    );
}
