//! Tests of `particles`'s commands, called through their records, with the scene, a particle
//! system, its modifiers and its emitter controller built here ([`super::super::test_scene`]).

use super::*;
use crate::commands::fn_gamebryo::test_scene::*;
use crate::test_support::{int, num, s};

/// The class records between the box emitter and the modifier (`NiPSysVolumeEmitter`
/// `012027D8`, `NiPSysModifier` `012027D0`), and a class derived from `NiParticleSystem` made up
/// here.
const NI_PSYS_VOLUME_EMITTER_RTTI: u32 = 0x0120_27d8;
const NI_PSYS_MODIFIER_RTTI: u32 = 0x0120_27d0;
const DERIVED_SYSTEM_RTTI: u32 = 0x0120_2f00;

/// The opcodes are their 5.28 slots'.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (SET_NI_PSYS_MODIFIER_VALUE, "SetNiPSysModifierValue"),
        (GET_NI_PSYS_MODIFIER_VALUE, "GetNiPSysModifierValue"),
        (
            SET_PARTICLE_EMITTER_SPAWN_RATE,
            "SetParticleEmitterSpawnRate",
        ),
        (
            GET_PARTICLE_EMITTER_SPAWN_RATE,
            "GetParticleEmitterSpawnRate",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// A caller whose root holds the particle system `Smoke` with the modifiers (in list order) a
/// plain modifier, an emitter, an empty slot and a box emitter, each with its own order and
/// `SetActive` logged; `Mesh`, an object of another class; and `Strip`, of a class derived from
/// `NiParticleSystem`, with no modifiers.
struct Particles {
    w: World,
    caller: u32,
    system: u32,
    plain: u32,
    emitter: u32,
    boxed: u32,
    set_active: u32,
}

fn particles() -> Particles {
    let mut w = World::new();
    w.rtti(NI_PARTICLE_SYSTEM_RTTI, 0);
    w.rtti(DERIVED_SYSTEM_RTTI, NI_PARTICLE_SYSTEM_RTTI);
    w.rtti(NI_PSYS_MODIFIER_RTTI, 0);
    w.rtti(NI_PSYS_EMITTER_RTTI, NI_PSYS_MODIFIER_RTTI);
    w.rtti(NI_PSYS_VOLUME_EMITTER_RTTI, NI_PSYS_EMITTER_RTTI);
    w.rtti(NI_PSYS_BOX_EMITTER_RTTI, NI_PSYS_VOLUME_EMITTER_RTTI);
    let node_class = w.class(0x0f00_0100, true);
    let root = w.object(node_class);
    let caller = w.reference(root);
    let system_class = w.class(NI_PARTICLE_SYSTEM_RTTI, false);
    let system = w.object(system_class);
    let set_active = w.function(Ret::default());
    let modifier = |w: &mut World, rtti: u32, order: u32| {
        let class = w.class(rtti, false);
        w.e.mem.set_u32(class + SET_ACTIVE, set_active);
        let m = w.object(class);
        w.e.mem.set_u32(m + MODIFIER_ORDER, order);
        m
    };
    let plain = modifier(&mut w, NI_PSYS_MODIFIER_RTTI, 10);
    let emitter = modifier(&mut w, NI_PSYS_EMITTER_RTTI, 20);
    let boxed = modifier(&mut w, NI_PSYS_BOX_EMITTER_RTTI, 30);
    w.e.mem.set_u8(boxed + MODIFIER_ACTIVE, 1);
    let mut next = 0;
    for m in [boxed, 0, emitter, plain] {
        let item = w.e.mem.alloc(0xc);
        w.e.mem.set_u32(item + ITEM_NEXT, next);
        w.e.mem.set_u32(item + ITEM_ELEMENT, m);
        next = item;
    }
    w.e.mem.set_u32(system + MODIFIER_LIST, next);
    w.named(root, b"Smoke", system);
    let mesh_class = w.class(0x0f00_0300, false);
    let mesh = w.object(mesh_class);
    w.named(root, b"Mesh", mesh);
    let strip_class = w.class(DERIVED_SYSTEM_RTTI, false);
    let strip = w.object(strip_class);
    w.named(root, b"Strip", strip);
    Particles {
        w,
        caller,
        system,
        plain,
        emitter,
        boxed,
        set_active,
    }
}

fn set(p: &mut Particles, name: &[u8], item: i32, value: f64) -> f64 {
    let args = [s(name), int(item), num(value)];
    let (ok, r) = p.w.call_on(SET_NI_PSYS_MODIFIER_VALUE, p.caller, &args);
    assert_eq!(ok, 1);
    r
}

fn get(p: &mut Particles, name: &[u8], item: i32) -> f64 {
    let args = [s(name), int(item)];
    let (ok, r) = p.w.call_on(GET_NI_PSYS_MODIFIER_VALUE, p.caller, &args);
    assert_eq!(ok, 1);
    r
}

/// Item 1 turns every modifier on for a value above 0, else off (`SetActive`, in list order, the
/// empty slot passed over); the setter answers 0 all the same.
#[test]
fn every_modifier_is_turned_on_or_off() {
    let mut p = particles();
    assert_eq!(set(&mut p, b"Smoke", 1, 0.5), 0.0);
    assert_eq!(set(&mut p, b"Smoke", 1, 0.0), 0.0);
    let calls = p.w.calls(p.set_active);
    let expected: Vec<Vec<u32>> = [1, 0]
        .into_iter()
        .flat_map(|on| [p.plain, p.emitter, p.boxed].map(|m| vec![m, on]))
        .collect();
    assert_eq!(calls, expected);
    assert!(p.w.names_released());
}

/// An emitter item is set on every emitter (a box emitter is one too), a box item on the box
/// emitters only; the order (item 0) is left alone.
#[test]
fn emitter_and_box_items_are_set_where_they_exist() {
    let mut p = particles();
    set(&mut p, b"Smoke", 2, 7.5);
    set(&mut p, b"Smoke", 16, 0.25);
    set(&mut p, b"Smoke", 17, 64.0);
    set(&mut p, b"Smoke", 0, 99.0);
    for m in [p.emitter, p.boxed] {
        assert_eq!(p.w.e.mem.f32(m + EMITTER_FIRST), 7.5);
        assert_eq!(p.w.e.mem.f32(m + 0x50), 0.25);
    }
    assert_eq!(p.w.e.mem.f32(p.boxed + BOX_FIRST), 64.0);
    assert_eq!(p.w.e.mem.f32(p.emitter + BOX_FIRST), 0.0);
    assert_eq!(p.w.e.mem.f32(p.plain + EMITTER_FIRST), 0.0);
    assert_eq!(p.w.e.mem.u32(p.plain + MODIFIER_ORDER), 10);
}

/// Each modifier that has the item writes the result, so the last in the list answers: the order
/// and activity of the box emitter, the box emitter's emitter float over the emitter's; a box
/// item from the box emitter, the colour's alpha (item 11) at +0x3C.
#[test]
fn the_last_modifier_with_the_item_answers() {
    let mut p = particles();
    p.w.e.mem.set_f32(p.emitter + EMITTER_FIRST, 3.0);
    p.w.e.mem.set_f32(p.boxed + EMITTER_FIRST, 4.0);
    p.w.e.mem.set_f32(p.emitter + 0x3c, 0.5);
    p.w.e.mem.set_f32(p.boxed + BOX_FIRST + 8, 12.0);
    assert_eq!(get(&mut p, b"Smoke", 0), 30.0);
    assert_eq!(get(&mut p, b"Smoke", 1), 1.0);
    assert_eq!(get(&mut p, b"Smoke", 2), 4.0);
    assert_eq!(get(&mut p, b"Smoke", 11), 0.0);
    p.w.e.mem.set_f32(p.boxed + 0x3c, 0.75);
    assert_eq!(get(&mut p, b"Smoke", 11), 0.75);
    assert_eq!(get(&mut p, b"Smoke", 19), 12.0);
    // Without the box emitter: no modifier has a box item.
    let list = p.w.e.mem.u32(p.system + MODIFIER_LIST);
    let last = p.w.e.mem.u32(p.w.e.mem.u32(p.w.e.mem.u32(list)));
    p.w.e.mem.set_u32(last + ITEM_ELEMENT, 0);
    assert_eq!(get(&mut p, b"Smoke", 19), 0.0);
    assert_eq!(get(&mut p, b"Smoke", 2), 3.0);
}

/// Only a particle system (or a class derived from it) is looked at: another class, a name not
/// found, an empty name or an item out of range answers 0 and changes nothing; an empty name or
/// an item out of range is not looked up.
#[test]
fn only_a_particle_system_is_looked_at() {
    let mut p = particles();
    assert_eq!(get(&mut p, b"Mesh", 0), 0.0);
    assert_eq!(get(&mut p, b"Strip", 0), 0.0);
    assert_eq!(set(&mut p, b"Mesh", 1, 1.0), 0.0);
    assert_eq!(get(&mut p, b"Nothing", 0), 0.0);
    assert_eq!(p.w.searched().len(), 4);
    assert_eq!(get(&mut p, b"", 0), 0.0);
    assert_eq!(get(&mut p, b"Smoke", 20), 0.0);
    assert_eq!(get(&mut p, b"Smoke", -1), 0.0);
    assert_eq!(set(&mut p, b"Smoke", 20, 1.0), 0.0);
    assert_eq!(p.w.searched().len(), 4);
    assert!(p.w.calls(p.set_active).is_empty());
}

/// The spawn rate is the emitter controller's birth rate interpolator's value: set (1 when not
/// given) with the result 1, and read back. No controller or no interpolator: 0, nothing set.
#[test]
fn the_spawn_rate_is_the_birth_rate_interpolators() {
    let mut p = particles();
    let controller = p.w.e.mem.alloc(0x60);
    let interpolator = p.w.e.mem.alloc(0x18);
    p.w.controllers
        .borrow_mut()
        .insert((p.system, NI_PSYS_EMITTER_CTLR_RTTI), controller);
    let answer = std::rc::Rc::new(std::cell::Cell::new(interpolator));
    let a = answer.clone();
    p.w.e
        .register_double(GET_BIRTH_RATE_INTERPOLATOR, move |_, w| {
            assert_eq!(w[0], controller);
            a.get().into_ret()
        });
    let spawn =
        |p: &mut Particles, args: &[Vec<u8>], opcode: u32| p.w.call_on(opcode, p.caller, args);
    let rate = SET_PARTICLE_EMITTER_SPAWN_RATE;
    assert_eq!(spawn(&mut p, &[s(b"Smoke"), num(12.5)], rate), (1, 1.0));
    assert_eq!(p.w.e.mem.f32(interpolator + FLOAT_VALUE), 12.5);
    let read = GET_PARTICLE_EMITTER_SPAWN_RATE;
    assert_eq!(spawn(&mut p, &[s(b"Smoke")], read), (1, 12.5));
    assert_eq!(spawn(&mut p, &[s(b"Smoke")], rate), (1, 1.0));
    assert_eq!(p.w.e.mem.f32(interpolator + FLOAT_VALUE), 1.0);
    // No interpolator, then no controller, then another class.
    answer.set(0);
    assert_eq!(spawn(&mut p, &[s(b"Smoke"), num(5.0)], rate), (1, 0.0));
    assert_eq!(spawn(&mut p, &[s(b"Smoke")], read), (1, 0.0));
    assert_eq!(spawn(&mut p, &[s(b"Strip"), num(5.0)], rate), (1, 0.0));
    assert_eq!(spawn(&mut p, &[s(b"Mesh"), num(5.0)], rate), (1, 0.0));
    assert_eq!(p.w.e.mem.f32(interpolator + FLOAT_VALUE), 1.0);
    // The spawn rate commands look an empty name up too.
    assert_eq!(spawn(&mut p, &[s(b"")], read), (1, 0.0));
    assert_eq!(p.w.searched().last().unwrap(), b"");
}
