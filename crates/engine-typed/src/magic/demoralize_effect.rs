//! `DemoralizeEffect` (the Xbox PDB unit `fallout shared/magic/demoralizeeffect`, translated in
//! `demoralizeeffect.rs`), native: the effect that makes its target flee from its caster, with
//! its copy, target check, start and finish.
//!
//! **Native.** Calls into this family go through `typed_call!`; the actor's vtable slots and
//! the combat controller stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the -1.0 constant is
//! read as a quieted word.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080c890` (thiscall on a new 0x4c-byte block: caster, spell, effect item; unnamed):
/// the `DemoralizeEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_c890;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicCaster::GetCasterAsActor` (`00815410`).
const MAGIC_CASTER_GET_CASTER_AS_ACTOR: u32 = 0x0081_5410;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `0087f9f0` (thiscall on the actor, returns `AX`; unnamed, `actor`): its level.
const ACTOR_LEVEL: u32 = 0x0087_f9f0;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `MagicTarget`'s RTTI type descriptor (`.?AVMagicTarget@@`).
const MAGIC_TARGET_TYPE: u32 = 0x011a_0ef8;
/// `Creature`'s RTTI type descriptor (`.?AVCreature@@`).
const CREATURE_TYPE: u32 = 0x011a_106c;
/// `00608d80` (thiscall on the actor, `AL`; unnamed, `tesnpc`).
const ACTOR_TEST_NPC: u32 = 0x0060_8d80;
/// `ProcessLists::PrintLists` (map name, `008d0600`, thiscall on the combat controller:
/// two words; the body here takes the caster and 0).
const COMBAT_CONTROLLER: u32 = 0x008d_0600;
/// `Actor::IsFleeing` (`008a6650`, thiscall: one word).
const ACTOR_IS_FLEEING: u32 = 0x008a_6650;
/// `Actor::EndInterruptPackage` (`00881680`, thiscall: one word).
const ACTOR_END_INTERRUPT_PACKAGE: u32 = 0x0088_1680;
/// `Actor::RemoveFleeTarget` (`008a6730`, thiscall: the caster).
const ACTOR_REMOVE_FLEE_TARGET: u32 = 0x008a_6730;
/// `00493bb0` (thiscall on the actor, `AL`; unnamed, `animation`).
const ACTOR_TEST: u32 = 0x0049_3bb0;
/// `-1.0` (`float`, `01012054`).
const MINUS_ONE: u32 = 0x0101_2054;

/// The effect's target as an actor and its caster as an actor (null when missing).
fn actor_and_caster(e: &mut Engine, this: u32) -> (u32, u32) {
    let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        e.call(MAGIC_CASTER_GET_CASTER_AS_ACTOR, &args![caster])
            .u32()
    };
    (actor, caster)
}

// Typed from 0080c8d0
/// `DemoralizeEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `0080c890` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails) with this effect's byte at +0x48, given this effect's data through
/// `CopyData` (slot +0x44); returns it.
pub fn demoralize_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let base = this.addr();
    let copy = if block == 0 {
        0
    } else {
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        e.call(CONSTRUCTOR, &args![block, caster, spell, item])
            .u32()
    };
    let started = e.mem.u8(base + 0x48);
    e.mem.set_u8(copy.wrapping_add(0x48), started);
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080c980
/// `DemoralizeEffect::CheckTarget` (Xbox PDB): false without a target actor, when its slot
/// +0x22c (with 0) or +0x2e8 is true, or when `CheckTargetLevelMagnitude` refuses its level
/// for the magnitude; otherwise true for a `Creature` (`__RTDynamicCast` from
/// `MagicTarget`) and, for others, unless `00608d80` is true.
pub fn demoralize_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    if actor == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool()
    {
        return false;
    }
    let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
    let level = u32::from(e.call(ACTOR_LEVEL, &args![actor]).u16());
    if !e
        .call(CHECK_TARGET_LEVEL_MAGNITUDE, &args![level, magnitude])
        .bool()
    {
        return false;
    }
    let creature = e
        .call(
            RT_DYNAMIC_CAST,
            &args![target, 0u32, MAGIC_TARGET_TYPE, CREATURE_TYPE, 0u32],
        )
        .u32();
    creature != 0 || !e.call(ACTOR_TEST_NPC, &args![actor]).bool()
}

// Typed from 0080ca50
/// `DemoralizeEffect::Start` (Xbox PDB): with a target actor and a caster actor: an actor
/// with a combat controller (slot +0x428) passes the caster to `008d0600` (with 0); one
/// without that is not fleeing (`Actor::IsFleeing` with 0) ends its interrupt package
/// (with 0) and flees from the caster (slot +0x410 with the caster, 1, 1, 1, 0, 0 and -1.0
/// twice). Either way the byte at +0x48 is set.
pub fn demoralize_effect_start(e: &mut Engine, this: Ptr) {
    let (actor, caster) = actor_and_caster(e, this.addr());
    if actor == 0 || caster == 0 {
        return;
    }
    if e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        e.call(COMBAT_CONTROLLER, &args![controller, caster, 0u32]);
        e.mem.set_u8(this.addr() + 0x48, 1);
        return;
    }
    if e.call(ACTOR_IS_FLEEING, &args![actor, 0u32]).bool() {
        return;
    }
    e.call(ACTOR_END_INTERRUPT_PACKAGE, &args![actor, 0u32]);
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    e.vcall(
        actor,
        0x410,
        &args![caster, 1u32, 1u32, 1u32, 0u32, 0u32, minus_one, minus_one],
    );
    e.mem.set_u8(this.addr() + 0x48, 1);
}

// Typed from 0080cb60
/// `DemoralizeEffect::Finish` (Xbox PDB): only once started (+0x48) and for a target
/// actor: when `00493bb0` is true, its slot +0x434 with the caster and, with a caster and
/// the actor's `008d8520` object, that object's slot +0x33c (actor, caster, 1, eight 0s, 1,
/// 0); otherwise a fleeing actor (`Actor::IsFleeing` with 0) stops fleeing the caster
/// (`Actor::RemoveFleeTarget`).
pub fn demoralize_effect_finish(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0x48) == 0 {
        return;
    }
    let (actor, caster) = actor_and_caster(e, this.addr());
    if actor == 0 {
        return;
    }
    if e.call(ACTOR_TEST, &args![actor]).bool() {
        e.vcall(actor, 0x434, &args![caster]);
        if caster != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(
                object,
                0x33c,
                &args![
                    actor, caster, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
        }
    } else if e.call(ACTOR_IS_FLEEING, &args![actor, 0u32]).bool() {
        e.call(ACTOR_REMOVE_FLEE_TARGET, &args![actor, caster]);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_c8d0, demoralize_effect_copy(Ptr) -> u32),
        entry!(0x0080_c980, demoralize_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_ca50, demoralize_effect_start(Ptr)),
        entry!(0x0080_cb60, demoralize_effect_finish(Ptr)),
    ]
}
