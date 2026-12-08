//! `LimbConditionEffect` (the Xbox PDB unit `fallout/magic/limbconditioneffect`, translated in
//! `limbconditioneffect.rs`), native: the effect that damages one limb or all of them, with its
//! constructor and create, copy, copy data and actor-value modification.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the allocator and the limb settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `LimbConditionEffect`'s vtable (`0107a3fc`).
const LIMB_CONDITION_EFFECT_VTABLE: u32 = 0x0107_a3fc;
/// The `ValueModifierEffect` constructor body `0082ba60` (`thiscall`, `RET 0xC`).
const VALUE_MODIFIER_EFFECT_CONSTRUCTOR: u32 = 0x0082_ba60;
/// `ValueModifierEffect::CopyData` (`0082bbe0`, `thiscall`, `RET 4`).
const VALUE_MODIFIER_EFFECT_COPY_DATA: u32 = 0x0082_bbe0;
/// `ValueModifierEffect::ModifyActorValue` (`0082ca50`, `thiscall`, `RET 0xC`:
/// actor, `float` value, actor value index).
const VALUE_MODIFIER_EFFECT_MODIFY_ACTOR_VALUE: u32 = 0x0082_ca50;
/// `00401000`: the game's `operator new` (`cdecl`, one word).
const ALLOCATE: u32 = 0x0040_1000;
/// `__RTDynamicCast` and the RTTI type descriptors `.?AVActiveEffect@@` and
/// `.?AVLimbConditionEffect@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_LIMB_CONDITION_EFFECT: u32 = 0x011a_118c;
/// `00403e20` (`thiscall`): the address of a `float` setting's value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The `float` setting read (and its product left unused) for a single limb (`011d1860`).
const SINGLE_LIMB_SETTING: u32 = 0x011d_1860;
/// The `float` setting that scales the value for every limb (`011d17ac`).
const ALL_LIMBS_SETTING: u32 = 0x011d_17ac;
/// The limb condition actor values run for "every limb": indices 0x19 to 0x1F.
const FIRST_LIMB_VALUE: u32 = 0x19;
const END_LIMB_VALUE: u32 = 0x20;

// Typed from 0080f060
/// The `LimbConditionEffect` constructor (`thiscall`, `RET 0xC`): the `ValueModifierEffect`
/// body (`0082ba60`) with the caster, spell and effect item, its vtable (`0107a3fc`) and
/// the body part +0x4C set to -1. Returns `this`.
pub fn fn_0080f060(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    e.call(
        VALUE_MODIFIER_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, effect],
    );
    e.mem.set_u32(this.addr(), LIMB_CONDITION_EFFECT_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(0x4c), 0xffff_ffff);
    this
}

// Typed from 0080f0a0
/// `LimbConditionEffect::Copy` (Xbox PDB): a new `LimbConditionEffect` (0x50 bytes,
/// `00401000`) with this effect's caster (+0x28), spell (+8) and effect item (+0xC), or
/// null when the allocation failed; this effect's slot +0x44 (`CopyData`) copies itself into
/// it. Returns it.
pub fn limb_condition_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x0080_f060,
            fn_0080f060(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080f150
/// `LimbConditionEffect::CopyData` (Xbox PDB; `thiscall`, `RET 4`):
/// `ValueModifierEffect::CopyData` into the target, then, when the target is a
/// `LimbConditionEffect`, copies the body part (+0x4C) into it.
pub fn limb_condition_effect_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    e.call(VALUE_MODIFIER_EFFECT_COPY_DATA, &args![this, target]);
    let limb_effect = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                target,
                0u32,
                TYPE_ACTIVE_EFFECT,
                TYPE_LIMB_CONDITION_EFFECT,
                0u32
            ],
        )
        .u32();
    if limb_effect != 0 {
        let part = e.mem.u32(this.addr().wrapping_add(0x4c));
        e.mem.set_u32(limb_effect.wrapping_add(0x4c), part);
    }
}

// Typed from 0080f1a0
/// Unnamed in the engine map (`cdecl`, three words): a new `LimbConditionEffect` (0x50
/// bytes, `00401000`) with the caster, spell and effect item, or null when the allocation
/// failed.
pub fn fn_0080f1a0(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0080_f060,
            fn_0080f060(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0080f220
/// `LimbConditionEffect::ModifyActorValue` (Xbox PDB; `thiscall`, `RET 0xC`: the actor, the
/// `float` value, and a third word it never reads). With a body part (+0x4C not -1):
/// `ValueModifierEffect::ModifyActorValue(actor, value, part)` (the setting at `011d1860` is
/// read and multiplied with the value, and the product is left unused). Without one: the
/// value times the setting at `011d17ac`, for each limb condition value 0x19 to 0x1F.
pub fn limb_condition_effect_modify_actor_value(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    value: f32,
    _unused_3: u32,
) {
    let part = e.mem.u32(this.addr().wrapping_add(0x4c));
    if part != 0xffff_ffff {
        let setting = e.call(SETTING_VALUE, &args![SINGLE_LIMB_SETTING]).u32();
        let _unused_product = x87_store32(x87_mul(
            x87_load32(value.to_bits()),
            x87_m32(e.mem.u32(setting)),
        ));
        let value = x87_quiet_bits(value.to_bits());
        e.call(
            VALUE_MODIFIER_EFFECT_MODIFY_ACTOR_VALUE,
            &args![this, actor, value, part],
        );
    } else {
        let setting = e.call(SETTING_VALUE, &args![ALL_LIMBS_SETTING]).u32();
        let scaled = x87_store32(x87_mul(
            x87_load32(value.to_bits()),
            x87_m32(e.mem.u32(setting)),
        ));
        for index in FIRST_LIMB_VALUE..END_LIMB_VALUE {
            e.call(
                VALUE_MODIFIER_EFFECT_MODIFY_ACTOR_VALUE,
                &args![this, actor, x87_quiet_bits(scaled), index],
            );
        }
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f060, fn_0080f060(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_f0a0, limb_condition_effect_copy(Ptr) -> u32),
        entry!(0x0080_f150, limb_condition_effect_copy_data(Ptr, u32)),
        entry!(0x0080_f1a0, fn_0080f1a0(u32, u32, u32) -> u32),
        entry!(
            0x0080_f220,
            limb_condition_effect_modify_actor_value(Ptr, u32, f32, u32)
        ),
    ]
}
