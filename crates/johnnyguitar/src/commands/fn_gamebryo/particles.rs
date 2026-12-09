//! `JG/functions/fn_gamebryo.cpp` (JohnnyGuitar NVSE 5.28), the particle commands, each on a
//! particle system found by name under the calling reference's root: an item of every one of its
//! modifiers (`SetNiPSysModifierValue`, `GetNiPSysModifierValue`) and its emitter controller's
//! birth rate (`SetParticleEmitterSpawnRate`, `GetParticleEmitterSpawnRate`).

use super::scene;
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_NI_PSYS_MODIFIER_VALUE, set_ni_psys_modifier_value, None),
    (GET_NI_PSYS_MODIFIER_VALUE, get_ni_psys_modifier_value, None),
    (SET_PARTICLE_EMITTER_SPAWN_RATE, set_particle_emitter_spawn_rate, None),
    (GET_PARTICLE_EMITTER_SPAWN_RATE, get_particle_emitter_spawn_rate, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_NI_PSYS_MODIFIER_VALUE: u32 = 0x326e;
pub(crate) const GET_NI_PSYS_MODIFIER_VALUE: u32 = 0x326f;
pub(crate) const SET_PARTICLE_EMITTER_SPAWN_RATE: u32 = 0x3274;
pub(crate) const GET_PARTICLE_EMITTER_SPAWN_RATE: u32 = 0x3275;

/// The object name's buffer (`MAX_PATH`).
const MAX_PATH: usize = 260;

/// The classes (`ms_RTTI`): `NiParticleSystem` (`012024E0`), `NiPSysEmitter` (`01202540`),
/// `NiPSysBoxEmitter` (`01202518`) and `NiPSysEmitterCtlr` (`012024E8`).
pub(crate) const NI_PARTICLE_SYSTEM_RTTI: u32 = 0x0120_24e0;
pub(crate) const NI_PSYS_EMITTER_RTTI: u32 = 0x0120_2540;
pub(crate) const NI_PSYS_BOX_EMITTER_RTTI: u32 = 0x0120_2518;
pub(crate) const NI_PSYS_EMITTER_CTLR_RTTI: u32 = 0x0120_24e8;

/// `NiParticleSystem::m_kModifierList`'s head (+0xC8); a list item's next (+0) and element (+8).
pub(crate) const MODIFIER_LIST: u32 = 0xc8;
pub(crate) const ITEM_NEXT: u32 = 0;
pub(crate) const ITEM_ELEMENT: u32 = 8;

/// `NiPSysModifier::m_uiOrder` (+0xC), `m_bActive` (+0x14) and `SetActive` (vtable +0x98, a
/// `bool`).
pub(crate) const MODIFIER_ORDER: u32 = 0xc;
pub(crate) const MODIFIER_ACTIVE: u32 = 0x14;
pub(crate) const SET_ACTIVE: u32 = 0x98;
/// `NiPSysEmitter`'s floats from `m_fSpeed` (+0x18) to `m_fScale` (+0x50), in JG's item order:
/// the speed and its variation, the declination and its, the planar angle and its, the initial
/// colour's red, green, blue and alpha, the initial radius and its variation, the life span and
/// its variation, the scale.
pub(crate) const EMITTER_FIRST: u32 = 0x18;
/// `NiPSysBoxEmitter::m_fEmitterWidth` (+0x58), then its height and depth.
pub(crate) const BOX_FIRST: u32 = 0x58;

/// JG's `ParticleModifierItem`: the order 0 and activity 1, the emitter's items 2 to 16, the box
/// emitter's 17 to 19; in range from 0 to below 20 (`InRange`).
const ORDER: i32 = 0;
const ACTIVE: i32 = 1;
const EMITTER_ITEMS: std::ops::RangeInclusive<i32> = 2..=16;
const BOX_ITEMS: std::ops::RangeInclusive<i32> = 17..=19;
const ITEMS: i32 = 20;

/// `NiPSysEmitterCtlr::GetBirthRateInterpolator` (`00639B60`, `thiscall`) and
/// `NiFloatInterpolator::m_fFloatValue` (+0xC).
pub(crate) const GET_BIRTH_RATE_INTERPOLATOR: u32 = 0x0063_9b60;
pub(crate) const FLOAT_VALUE: u32 = 0xc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// GetParticleSystemByName.
/// The object named under the calling reference's root when it is an `NiParticleSystem` (or
/// derives from it); 0 otherwise.
fn particle_system(e: &mut Engine, a: &CommandArgs, name: &[u8], first_person: bool) -> u32 {
    let root = scene::root(e, a.this_obj, first_person);
    let object = scene::object_by_name(e, root, name);
    if object != 0 && scene::is_kind_of(e, object, NI_PARTICLE_SYSTEM_RTTI) {
        object
    } else {
        0
    }
}

/// The system's modifiers in list order (`NiTPointerList::ForEach`); an empty slot is passed
/// over.
fn modifiers(e: &Engine, system: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut item = e.mem.u32(system + MODIFIER_LIST);
    while item != 0 {
        let modifier = e.mem.u32(item + ITEM_ELEMENT);
        if modifier != 0 {
            out.push(modifier);
        }
        item = e.mem.u32(item + ITEM_NEXT);
    }
    out
}

/// Where item `item` lives in `modifier`: an emitter's float for the emitter items, a box
/// emitter's for the box items; `None` when the modifier is not of that class.
fn item_field(e: &mut Engine, modifier: u32, item: i32) -> Option<u32> {
    if EMITTER_ITEMS.contains(&item) && scene::is_kind_of(e, modifier, NI_PSYS_EMITTER_RTTI) {
        return Some(modifier + EMITTER_FIRST + 4 * (item - 2) as u32);
    }
    if BOX_ITEMS.contains(&item) && scene::is_kind_of(e, modifier, NI_PSYS_BOX_EMITTER_RTTI) {
        return Some(modifier + BOX_FIRST + 4 * (item - 17) as u32);
    }
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetNiPSysModifierValue_Execute.
/// The item set on every modifier of the named particle system that has it: 1 each modifier on
/// for a value above 0, else off (`SetActive`); 2 to 19 the emitters' and box emitters' floats
/// ([`EMITTER_FIRST`], [`BOX_FIRST`]); 0, the order, nothing (JG leaves it). The result stays 0.
fn set_ni_psys_modifier_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "SetNiPSysModifierValue");
    let item = read.int(1, u32::MAX) as i32;
    let value = read.float(2, f32::MAX);
    let first_person = read.int(3, 0) != 0;
    if !read.ok || name.is_empty() || !(0..ITEMS).contains(&item) {
        return handled(true);
    }
    let system = particle_system(e, &a, &name, first_person);
    if system == 0 {
        return handled(true);
    }
    for modifier in modifiers(e, system) {
        match item {
            ORDER => {}
            ACTIVE => {
                e.vcall(modifier, SET_ACTIVE, &args![u32::from(value > 0.0)]);
            }
            _ => {
                if let Some(at) = item_field(e, modifier, item) {
                    e.mem.set_f32(at, value);
                }
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetNiPSysModifierValue_Execute.
/// The item of the named particle system's modifiers (numbered as
/// [`set_ni_psys_modifier_value`]'s, with 0 the order and 1 whether active, 1 or 0): each
/// modifier that has it writes the result, so the last one's answers; 0 when none has it.
fn get_ni_psys_modifier_value(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "GetNiPSysModifierValue");
    let item = read.int(1, u32::MAX) as i32;
    let first_person = read.int(2, 0) != 0;
    if !read.ok || name.is_empty() || !(0..ITEMS).contains(&item) {
        return handled(true);
    }
    let system = particle_system(e, &a, &name, first_person);
    if system == 0 {
        return handled(true);
    }
    for modifier in modifiers(e, system) {
        let value = match item {
            ORDER => Some(f64::from(e.mem.u32(modifier + MODIFIER_ORDER))),
            ACTIVE => Some(f64::from(e.mem.u8(modifier + MODIFIER_ACTIVE))),
            _ => item_field(e, modifier, item).map(|at| f64::from(e.mem.f32(at))),
        };
        if let Some(value) = value {
            a.set_result(e, value);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetParticleEmitterSpawnRate_Execute.
/// The birth rate interpolator's value of the named particle system's emitter controller set to
/// the float (1 when not given), and the result 1; 0 when there is no such system, controller or
/// interpolator.
fn set_particle_emitter_spawn_rate(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "SetParticleEmitterSpawnRate");
    let value = read.float(1, 1.0);
    let first_person = read.int(2, 0) != 0;
    if !read.ok {
        return handled(true);
    }
    let interpolator = birth_rate_interpolator(e, &a, &name, first_person);
    if interpolator != 0 {
        e.mem.set_f32(interpolator + FLOAT_VALUE, value);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_GetParticleEmitterSpawnRate_Execute.
/// The birth rate interpolator's value of the named particle system's emitter controller; 0 when
/// there is no such system, controller or interpolator.
fn get_particle_emitter_spawn_rate(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, MAX_PATH, "GetParticleEmitterSpawnRate");
    let first_person = read.int(1, 0) != 0;
    if !read.ok {
        return handled(true);
    }
    let interpolator = birth_rate_interpolator(e, &a, &name, first_person);
    if interpolator != 0 {
        let value = e.mem.f32(interpolator + FLOAT_VALUE);
        a.set_result(e, f64::from(value));
    }
    handled(true)
}

/// The named particle system's emitter controller's birth rate interpolator
/// (`GetController<NiPSysEmitterCtlr>`, `GetBirthRateInterpolator`); 0 at the first that is
/// missing.
fn birth_rate_interpolator(e: &mut Engine, a: &CommandArgs, name: &[u8], first: bool) -> u32 {
    let system = particle_system(e, a, name, first);
    if system == 0 {
        return 0;
    }
    let controller = scene::controller(e, system, NI_PSYS_EMITTER_CTLR_RTTI);
    if controller == 0 {
        return 0;
    }
    e.call(GET_BIRTH_RATE_INTERPOLATOR, &args![controller])
        .u32()
}

#[cfg(test)]
#[path = "particles_tests.rs"]
mod tests;
