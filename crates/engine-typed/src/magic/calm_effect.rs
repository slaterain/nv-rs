//! `CalmEffect` (the Xbox PDB unit `fallout shared/magic/calmeffect`, translated in
//! `calmeffect.rs`), native: the effect that calms its target, with its copy, its target check
//! against the level formula, and its start, per-frame update and finish on the combat
//! controller.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the target's vtable and the combat controller stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the update's seconds
//! are passed as the exe passes them (`FLD`/`FSTP`, a signalling NaN quieted).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080a900` (thiscall on a new 0x4c-byte block: caster, spell, effect item; unnamed):
/// the `CalmEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_a900;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `00493bb0` (thiscall on the actor, `AL`; unnamed, `animation`).
const ACTOR_TEST: u32 = 0x0049_3bb0;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `0087f9f0` (thiscall on the actor, returns `AX`; unnamed, `actor`): its level.
const ACTOR_LEVEL: u32 = 0x0087_f9f0;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Update` (`0082c660`, thiscall: one `float`).
const VALUE_MODIFIER_EFFECT_UPDATE: u32 = 0x0082_c660;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `CombatController::StartCalmed` (`009807d0`).
const COMBAT_CONTROLLER_START_CALMED: u32 = 0x0098_07d0;
/// `0047c850` (thiscall on the combat controller, `AL`; unnamed).
const COMBAT_CONTROLLER_TEST: u32 = 0x0047_c850;
/// `00483710` (thiscall on the combat controller; unnamed).
const COMBAT_CONTROLLER_END: u32 = 0x0048_3710;
/// `ActiveEffect::Dispel` (`00804210`, thiscall: one byte).
const ACTIVE_EFFECT_DISPEL: u32 = 0x0080_4210;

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

// Typed from 0080a930
/// `CalmEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then `0080a900`
/// with the caster +0x28, spell +8 and effect item +0xc; null when the allocation fails),
/// given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn calm_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        e.call(CONSTRUCTOR, &args![block, caster, spell, item])
            .u32()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080a9e0
/// `CalmEffect::CheckTarget` (Xbox PDB): true for a target actor whose slots +0x22c (with
/// 0) and +0x2e8 are false, `00493bb0` true, and `CheckTargetLevelMagnitude` accepts its
/// level (`0087f9f0`) for the effect's magnitude (`00495460`, stored as a `float`).
pub fn calm_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    if actor == 0
        || e.vcall(actor, 0x22c, &args![0u32]).bool()
        || e.vcall(actor, 0x2e8, &[]).bool()
        || !e.call(ACTOR_TEST, &args![actor]).bool()
    {
        return false;
    }
    let magnitude = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
    let magnitude = x87_store32(magnitude);
    let level = u32::from(e.call(ACTOR_LEVEL, &args![actor]).u16());
    e.call(CHECK_TARGET_LEVEL_MAGNITUDE, &args![level, magnitude])
        .bool()
}

// Typed from 0080aa90
/// `CalmEffect::Start` (Xbox PDB): `ValueModifierEffect::Start`, then the target actor's
/// combat controller (slot +0x428), when it has one, starts being calmed.
pub fn calm_effect_start(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    let actor = target_actor(e, this.addr());
    if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        e.call(COMBAT_CONTROLLER_START_CALMED, &args![controller]);
    }
}

// Typed from 0080ab10
/// `CalmEffect::Update` (Xbox PDB): `ValueModifierEffect::Update` with `seconds` (`FLD`/
/// `FSTP`: a signalling NaN arrives quiet); then, for a target actor, the effect is
/// dispelled when its slot +0x22c (with 0) or +0x2e8 is true, or when its combat
/// controller (slot +0x428) says no through `0047c850` (true without a controller).
pub fn calm_effect_update(e: &mut Engine, this: Ptr, seconds: f32) {
    e.call(
        VALUE_MODIFIER_EFFECT_UPDATE,
        &args![this, x87_quiet_bits(seconds.to_bits())],
    );
    let actor = target_actor(e, this.addr());
    if actor == 0 {
        return;
    }
    let calm = if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        e.call(COMBAT_CONTROLLER_TEST, &args![controller]).u8()
    } else {
        1
    };
    if e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool() || calm == 0
    {
        e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
    }
}

// Typed from 0080abf0
/// `CalmEffect::Finish` (Xbox PDB): `ValueModifierEffect::Finish`, then `00483710` on the
/// target actor's combat controller (slot +0x428) when it has one.
pub fn calm_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    let actor = target_actor(e, this.addr());
    if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        e.call(COMBAT_CONTROLLER_END, &args![controller]);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_a930, calm_effect_copy(Ptr) -> u32),
        entry!(0x0080_a9e0, calm_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_aa90, calm_effect_start(Ptr)),
        entry!(0x0080_ab10, calm_effect_update(Ptr, f32)),
        entry!(0x0080_abf0, calm_effect_finish(Ptr)),
    ]
}
