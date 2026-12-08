//! `DisintegrateWeaponEffect` (the Xbox PDB unit `fallout/magic/disintegrateweaponeffect`,
//! translated in `disintegrateweaponeffect.rs`), native: the effect that damages its target's
//! held weapon, with its copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the allocator, the constructor,
//! the target lookup, the weapon damage slot and the message stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the message takes it as
//! the `double` the exe passes.

use super::active_effect;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080d6b0` (thiscall on a new 0x48-byte block: caster, spell, effect item; unnamed):
/// the `DisintegrateWeaponEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_d6b0;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `005b6f70` (no arguments, `AL`; unnamed, the script functions unit).
const TEST: u32 = 0x005b_6f70;
/// `ItemChange::GetFullName` (`004be2d0`).
const ITEM_CHANGE_GET_FULL_NAME: u32 = 0x004b_e2d0;
/// `0055d520` (thiscall on the actor, no stack words; unnamed, the reference unit): its
/// name.
const ACTOR_NAME: u32 = 0x0055_d520;
/// `00703c00` (cdecl, variable arguments, a format first; unnamed, the interface unit).
const MESSAGE: u32 = 0x0070_3c00;
/// `"%s's %s takes %0.2f disintegrate weapon damage!"` (`0107a058`).
const WEAPON_DAMAGE_FORMAT: u32 = 0x0107_a058;

// Typed from 0080d710
/// `DisintegrateWeaponEffect::Copy` (Xbox PDB): a new 0x48-byte effect (`operator new`,
/// then `0080d6b0` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `ActiveEffect::CopyData` (called
/// directly); returns it.
pub fn disintegrate_weapon_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x48u32]).u32();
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
    typed_call!(
        FAMILY,
        0x0080_4090,
        active_effect::active_effect_copy_data(e, Ptr::new(this.addr()), Ptr::new(copy))
    );
    copy
}

// Typed from 0080d7b0
/// `DisintegrateWeaponEffect::Start` (Xbox PDB): for a target actor, the weapon its
/// `008d8520` object holds (slot +0x148) is damaged by the magnitude (actor slot +0x3c8
/// with the weapon, the magnitude as a `float` and 0) when there is one; when `005b6f70`
/// is true the damage is reported (`00703c00` with the format, the actor's name, the
/// weapon's name and the magnitude as a `double`), with or without a weapon.
pub fn disintegrate_weapon_effect_start(e: &mut Engine, this: Ptr) {
    let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    if actor == 0 {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let weapon = e.vcall(object, 0x148, &[]).u32();
    if weapon != 0 {
        let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
        e.vcall(actor, 0x3c8, &args![weapon, magnitude, 0u32]);
    }
    if e.call(TEST, &[]).bool() {
        let magnitude = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
        let item_name = e.call(ITEM_CHANGE_GET_FULL_NAME, &args![weapon]).u32();
        let actor_name = e.call(ACTOR_NAME, &args![actor]).u32();
        e.call(
            MESSAGE,
            &args![WEAPON_DAMAGE_FORMAT, actor_name, item_name, magnitude],
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d710, disintegrate_weapon_effect_copy(Ptr) -> u32),
        entry!(0x0080_d7b0, disintegrate_weapon_effect_start(Ptr)),
    ]
}
