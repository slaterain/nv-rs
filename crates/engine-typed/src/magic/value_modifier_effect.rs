//! The `ValueModifierEffect` constructor (the Xbox PDB unit `run_0082ba60`, translated in
//! `run_0082ba60.rs`): the `ActiveEffect` part, the vtable, `eWhichActorValue` (+0x48) and the
//! magnitude a setting without magnitude gets.
//!
//! **Native.** The `ActiveEffect` constructor and the setting's getters are calls by address; the
//! effect item's setting getter (`00825c00`) is this family's ([`super::non_actor_magic`]). No
//! floats beyond the store of 1.0.

use engine_core::prelude::*;

/// `ActiveEffect`'s constructor body (`00803d30`: this; caster, magic item, effect item).
const ACTIVE_EFFECT_CONSTRUCT: u32 = 0x0080_3d30;
/// `ValueModifierEffect`'s vtable (RTTI `.?AVValueModifierEffect@@`).
const VALUE_MODIFIER_EFFECT_VTABLE: u32 = 0x0107_c68c;
/// The effect item's setting (`00825c00`, thiscall on the effect item), native in the scene family.
const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
/// The setting's test for a second actor value (`00403e80`) and that value (`00586150`),
/// thiscall on the setting.
const SETTING_HAS_SECOND_VALUE: u32 = 0x0040_3e80;
const SETTING_SECOND_VALUE: u32 = 0x0058_6150;
/// The effect item's actor value (`00403ea0`, thiscall on the effect item).
const EFFECT_ITEM_ACTOR_VALUE: u32 = 0x0040_3ea0;
/// The setting's flag test (`00403e60`, thiscall on the setting; flag).
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
/// `ValueModifierEffect::eWhichActorValue` (Xbox PDB), +0x48.
const WHICH_ACTOR_VALUE: u32 = 0x48;
/// `ActiveEffect::fMagnitude` (Xbox PDB), +0x1C.
const MAGNITUDE: u32 = 0x1c;

// Typed from 0082ba60
/// `ValueModifierEffect`'s constructor (this; caster, magic item, effect item): the `ActiveEffect`
/// part, the vtable, the actor value (`eWhichActorValue`, +0x48) from the setting's second value
/// when it has one (`00403e80`, `00586150`) or else the effect item's, and magnitude 1.0 when the
/// setting has flag 0x100. Returns `this`.
pub fn value_modifier_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    e.call(ACTIVE_EFFECT_CONSTRUCT, &args![this, caster, spell, effect]);
    e.mem.set_u32(this.addr(), VALUE_MODIFIER_EFFECT_VTABLE);
    let setting = e.call(EFFECT_ITEM_SETTING, &args![effect]).u32();
    let value = if e.call(SETTING_HAS_SECOND_VALUE, &args![setting]).bool() {
        e.call(SETTING_SECOND_VALUE, &args![setting]).u32()
    } else {
        e.call(EFFECT_ITEM_ACTOR_VALUE, &args![effect]).u32()
    };
    e.mem
        .set_u32(this.addr().wrapping_add(WHICH_ACTOR_VALUE), value);
    let setting = e.call(EFFECT_ITEM_SETTING, &args![effect]).u32();
    if e.call(SETTING_HAS_FLAG, &args![setting, 0x100u32]).bool() {
        e.mem.set_f32(this.addr() + MAGNITUDE, 1.0);
    }
    this
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0082_ba60, value_modifier_effect_construct(Ptr, u32, u32, u32) -> Ptr)]
}
