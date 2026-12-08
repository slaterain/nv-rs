//! `FrenzyEffect` (the Xbox PDB unit `fallout/magic/frenzyeffect`, translated in
//! `frenzyeffect.rs`), native: the effect that turns its target against everyone, with its
//! constructor and create, copy, target check, start, finish, save size, save and load.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the caster and target lookups, the actor list and the actor's vtable slots stay by
//! address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`.

use super::active_effect::{load_bytes, save_bytes};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0082ba60` (thiscall: three words; unnamed): the `ValueModifierEffect` constructor.
const VALUE_MODIFIER_EFFECT_CONSTRUCTOR: u32 = 0x0082_ba60;
/// `FrenzyEffect`'s vtable (stored by its constructor).
const FRENZY_EFFECT_VTABLE: u32 = 0x0107_a16c;
/// The byte at +0x4c: set by `Start` when the target turned on the caster.
const STARTED: u32 = 0x4c;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `MagicTarget`'s RTTI type descriptor (`.?AVMagicTarget@@`).
const MAGIC_TARGET_TYPE: u32 = 0x011a_0ef8;
/// `Character`'s RTTI type descriptor (`.?AVCharacter@@`).
const CHARACTER_TYPE: u32 = 0x011a_0f14;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `0087f9f0` (thiscall on the actor, returns `AX`; unnamed, the actor unit): its level.
const ACTOR_LEVEL: u32 = 0x0087_f9f0;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::GetSaveSize` (`00802d90`, thiscall: one word; returns `AX`).
const VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_2d90;
/// `ValueModifierEffect::SaveGame` (`00802db0`, thiscall: one word).
const VALUE_MODIFIER_EFFECT_SAVE_GAME: u32 = 0x0080_2db0;
/// `ValueModifierEffect::LoadGame` (`00802dd0`, thiscall: one word).
const VALUE_MODIFIER_EFFECT_LOAD_GAME: u32 = 0x0080_2dd0;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicCaster::GetCasterAsActor` (`00815410`).
const MAGIC_CASTER_GET_CASTER_AS_ACTOR: u32 = 0x0081_5410;
/// `00493bb0` (thiscall on the actor, `AL`; unnamed, the animation unit).
const ACTOR_TEST: u32 = 0x0049_3bb0;
/// `BaseProcess::GetActorPackageThatIsRunning` (map name, `00717e50`, thiscall on the
/// process lists, no stack words; the body here gives a list of actors).
const ACTOR_LIST: u32 = 0x0071_7e50;
/// The `ProcessLists` object (`011e0e80`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `005be5c0` (thiscall on that list: one word; unnamed): its count.
const LIST_COUNT: u32 = 0x005b_e5c0;
/// `00968670` (thiscall on that list: an index; unnamed): its element.
const LIST_ELEMENT: u32 = 0x0096_8670;
/// `Actor::RemoveFleeTarget` (`008a6730`, thiscall: one word).
const ACTOR_REMOVE_FLEE_TARGET: u32 = 0x008a_6730;

// Typed from 0080dbb0
/// Unnamed (`frenzyeffect`; thiscall, three words): the `FrenzyEffect` constructor: the
/// `ValueModifierEffect` part (`0082ba60` with the three words), its vtable and the byte at
/// +0x4c clear; returns `this`.
pub fn fn_0080dbb0(e: &mut Engine, this: Ptr, caster: u32, spell: u32, item: u32) -> u32 {
    e.call(
        VALUE_MODIFIER_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, item],
    );
    e.mem.set_u32(this.addr(), FRENZY_EFFECT_VTABLE);
    e.mem.set_u8(this.addr() + STARTED, 0);
    this.addr()
}

// Typed from 0080dbf0
/// `FrenzyEffect::Copy` (Xbox PDB): a new 0x50-byte effect (`operator new`, then
/// `fn_0080dbb0` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails) with this effect's byte at +0x4c, given this effect's data through
/// `CopyData` (slot +0x44); returns it.
pub fn frenzy_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x50u32]).u32();
    let base = this.addr();
    let copy = if block == 0 {
        0
    } else {
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            FAMILY,
            0x0080_dbb0,
            fn_0080dbb0(e, Ptr::new(block), caster, spell, item)
        )
    };
    let started = e.mem.u8(base + STARTED);
    e.mem.set_u8(copy.wrapping_add(STARTED), started);
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080dca0
/// `FrenzyEffect::CheckTarget` (Xbox PDB): true for a target that is a `Character`
/// (`__RTDynamicCast` from `MagicTarget`) whose slots +0x22c (with 0) and +0x2e8 are false
/// and whose level `CheckTargetLevelMagnitude` accepts for the magnitude.
pub fn frenzy_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let character = e
        .call(
            RT_DYNAMIC_CAST,
            &args![target, 0u32, MAGIC_TARGET_TYPE, CHARACTER_TYPE, 0u32],
        )
        .u32();
    if character == 0
        || e.vcall(character, 0x22c, &args![0u32]).bool()
        || e.vcall(character, 0x2e8, &[]).bool()
    {
        return false;
    }
    let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
    let level = u32::from(e.call(ACTOR_LEVEL, &args![character]).u16());
    e.call(CHECK_TARGET_LEVEL_MAGNITUDE, &args![level, magnitude])
        .bool()
}

/// The effect's target as an actor (`00822b40` of `0059bb30`), null without a target.
fn target_actor(e: &mut Engine, this: u32) -> u32 {
    if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    }
}

// Typed from 0080dd30
/// `FrenzyEffect::Start` (Xbox PDB): `ValueModifierEffect::Start`, then the byte at +0x4c
/// is set for a target actor with a caster actor when `00493bb0` is true for the target.
pub fn frenzy_effect_start(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    let actor = target_actor(e, this.addr());
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        e.call(MAGIC_CASTER_GET_CASTER_AS_ACTOR, &args![caster])
            .u32()
    };
    if actor != 0 && caster != 0 && e.call(ACTOR_TEST, &args![actor]).bool() {
        e.mem.set_u8(this.addr() + STARTED, 1);
    }
}

// Typed from 0080ddd0
/// `FrenzyEffect::Finish` (Xbox PDB): `ValueModifierEffect::Finish`; then, unless the byte
/// at +0x4c is set, for a target actor with `00493bb0` true: its slot +0x434 with 0, and
/// each other actor of the process lists' actor list (`00717e50`, counted by `005be5c0`
/// with 0) whose slot +0x100 is true stops fleeing it (`RemoveFleeTarget`) and, when
/// `00493bb0` is true for it, gets slot +0x434 with the target.
pub fn frenzy_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    if e.mem.u8(this.addr() + STARTED) != 0 {
        return;
    }
    let actor = target_actor(e, this.addr());
    if actor == 0 || !e.call(ACTOR_TEST, &args![actor]).bool() {
        return;
    }
    e.vcall(actor, 0x434, &args![0u32]);
    let list = e.call(ACTOR_LIST, &args![PROCESS_LISTS]).u32();
    let mut index = 0u32;
    while index < e.call(LIST_COUNT, &args![list, 0u32]).u32() {
        let other = e.call(LIST_ELEMENT, &args![list, index]).u32();
        if other != actor {
            let other = if other != 0 && e.vcall(other, 0x100, &[]).bool() {
                other
            } else {
                0
            };
            if other != 0 {
                e.call(ACTOR_REMOVE_FLEE_TARGET, &args![other, actor]);
                if e.call(ACTOR_TEST, &args![other]).bool() {
                    e.vcall(other, 0x434, &args![actor]);
                }
            }
        }
        index += 1;
    }
}

// Typed from 0080df10
/// Unnamed (`frenzyeffect`; cdecl, three words): a new 0x50-byte `FrenzyEffect`
/// (`fn_0080dbb0` with the three words; null when the allocation fails).
pub fn fn_0080df10(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x50u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_dbb0,
            fn_0080dbb0(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 0080df90
/// Unnamed (`frenzyeffect`; the `FrenzyEffect` save size): `ValueModifierEffect::GetSaveSize`
/// plus the byte at +0x4c. Returns `AX`.
pub fn fn_0080df90(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = 0u16;
    let base = e
        .call(VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    size = size.wrapping_add(base);
    size.wrapping_add(1)
}

// Typed from 0080dfd0
/// `FrenzyEffect::SaveGame` (Xbox PDB): `ValueModifierEffect::SaveGame`, then the byte at
/// +0x4c.
pub fn frenzy_effect_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(VALUE_MODIFIER_EFFECT_SAVE_GAME, &args![this, argument]);
    save_bytes(e, this.addr() + STARTED, 1);
}

// Typed from 0080e000
/// `FrenzyEffect::LoadGame` (Xbox PDB): `ValueModifierEffect::LoadGame`, then the byte at
/// +0x4c.
pub fn frenzy_effect_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(VALUE_MODIFIER_EFFECT_LOAD_GAME, &args![this, argument]);
    load_bytes(e, this.addr() + STARTED, 1);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_dbb0, fn_0080dbb0(Ptr, u32, u32, u32) -> u32),
        entry!(0x0080_dbf0, frenzy_effect_copy(Ptr) -> u32),
        entry!(0x0080_dca0, frenzy_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_dd30, frenzy_effect_start(Ptr)),
        entry!(0x0080_ddd0, frenzy_effect_finish(Ptr)),
        entry!(0x0080_df10, fn_0080df10(u32, u32, u32) -> u32),
        entry!(0x0080_df90, fn_0080df90(Ptr, u32) -> u16),
        entry!(0x0080_dfd0, frenzy_effect_save_game(Ptr, u32)),
        entry!(0x0080_e000, frenzy_effect_load_game(Ptr, u32)),
    ]
}
