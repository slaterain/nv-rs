//! `DisintegrateArmorEffect` (the Xbox PDB unit `fallout/magic/disintegratearmoreffect`,
//! translated in `disintegratearmoreffect.rs`), native: the effect that damages its target's
//! worn armor, with its destructors, copy, start, save size, save and load.
//!
//! **Native.** Calls into this family go through `typed_call!`; the allocator, the constructor,
//! the target lookup, the armor slot, the item changes and the message stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the message takes it as
//! the `double` the exe passes.

use super::active_effect;
use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `DisintegrateArmorEffect` (Xbox PDB), 0x4c bytes: an `ActiveEffect` (0x48) and the
    /// armor it damages.
    pub struct DisintegrateArmorEffect / DisintegrateArmorEffectImage: 0x4c {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        0x08 pSpell: u32,
        0x0c pEffect: u32,
        0x10 padding_10: [u8; 0x18],
        0x28 pCaster: u32,
        0x2c padding_2c: [u8; 0x1c],
        /// `pArmor` (Xbox PDB): `ItemChange*`.
        0x48 pArmor: u32,
    }
}

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (`00401030`, cdecl: the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `DisintegrateArmorEffect`'s vtable (stored by its destructor).
const DISINTEGRATE_ARMOR_EFFECT_VTABLE: u32 = 0x0107_9f2c;
/// `0080d1a0` (thiscall on a new 0x4c-byte block: caster, spell, effect item; unnamed):
/// the `DisintegrateArmorEffect` constructor `Copy` uses.
const DISINTEGRATE_ARMOR_EFFECT_CONSTRUCTOR: u32 = 0x0080_d1a0;
/// `00803ed0` (thiscall; unnamed): the `ActiveEffect` destructor part.
const ACTIVE_EFFECT_DESTRUCTOR: u32 = 0x0080_3ed0;
/// `004459e0` (thiscall: one word; with 1 here, an item change's deleting destructor).
const DELETE_ITEM_CHANGE: u32 = 0x0044_59e0;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `Actor::GetRandomWornArmor` (`0089d8b0`, thiscall: one word).
const ACTOR_GET_RANDOM_WORN_ARMOR: u32 = 0x0089_d8b0;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `005b6f70` (no arguments, `AL`; unnamed, the script functions unit).
const SCRIPT_TEST: u32 = 0x005b_6f70;
/// `ItemChange::GetFullName` (`004be2d0`).
const ITEM_CHANGE_GET_FULL_NAME: u32 = 0x004b_e2d0;
/// `0055d520` (thiscall on the actor, no stack words; unnamed, the reference unit): its
/// name.
const ACTOR_NAME: u32 = 0x0055_d520;
/// `00703c00` (cdecl, variable arguments, a format first; unnamed, the interface unit).
const MESSAGE: u32 = 0x0070_3c00;
/// `"%s's %s takes %0.2f disintegrate armor damage!"` (`01079f88`).
const ARMOR_DAMAGE_FORMAT: u32 = 0x0107_9f88;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `TESBoundObject`'s RTTI type descriptor (`.?AVTESBoundObject@@`).
const TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
/// `TESObjectARMO`'s RTTI type descriptor (`.?AVTESObjectARMO@@`).
const TES_OBJECT_ARMO_TYPE: u32 = 0x0118_3a34;
/// `TESBipedModelForm::FillsBipedSlot` (`00480af0`, thiscall: three words).
const TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT: u32 = 0x0048_0af0;
/// `005d43c0` (thiscall on an actor; unnamed): its extra-data list.
const EXTRA_LIST: u32 = 0x005d_43c0;
/// `ExtraDataList::GetContainerChanges` (`00418520`).
const EXTRA_DATA_LIST_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
/// `InventoryChanges::GetWornItem` (`004c8c10`, thiscall: slot, flag).
const INVENTORY_CHANGES_GET_WORN_ITEM: u32 = 0x004c_8c10;

// Typed from 0080d1e0
/// `DisintegrateArmorEffect::__scalar_deleting_destructor` (Xbox PDB): the destructor
/// (`fn_0080d210`), then `operator delete` when bit 0 of `flags` is set; returns `this`.
pub fn disintegrate_armor_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<DisintegrateArmorEffect>,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0080_d210, fn_0080d210(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this.addr()
}

// Typed from 0080d210
/// Unnamed (`disintegratearmoreffect`): the `DisintegrateArmorEffect` destructor: its
/// vtable, the armor's item change deleted (`004459e0` with 1) when set, then the
/// `ActiveEffect` part (`00803ed0`).
pub fn fn_0080d210(e: &mut Engine, this: Ptr<DisintegrateArmorEffect>) {
    e.mem.set_u32(this.addr(), DISINTEGRATE_ARMOR_EFFECT_VTABLE);
    let armor = e.get(this, DisintegrateArmorEffect::pArmor);
    if armor != 0 {
        e.call(DELETE_ITEM_CHANGE, &args![armor, 1u32]);
    }
    e.call(ACTIVE_EFFECT_DESTRUCTOR, &args![this]);
}

// Typed from 0080d2a0
/// `DisintegrateArmorEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`,
/// then `0080d1a0` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `ActiveEffect::CopyData` (called
/// directly); returns it.
pub fn disintegrate_armor_effect_copy(e: &mut Engine, this: Ptr<DisintegrateArmorEffect>) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let item = e.get(this, DisintegrateArmorEffect::pEffect);
        let spell = e.get(this, DisintegrateArmorEffect::pSpell);
        let caster = e.get(this, DisintegrateArmorEffect::pCaster);
        e.call(
            DISINTEGRATE_ARMOR_EFFECT_CONSTRUCTOR,
            &args![block, caster, spell, item],
        )
        .u32()
    };
    typed_call!(
        FAMILY,
        0x0080_4090,
        active_effect::active_effect_copy_data(e, Ptr::new(this.addr()), Ptr::new(copy))
    );
    copy
}

// Typed from 0080d340
/// `DisintegrateArmorEffect::Start` (Xbox PDB): for a target actor, a random worn armor
/// (`GetRandomWornArmor` with 0) becomes the armor; with one, the actor's slot +0x3c8
/// damages it by the magnitude (a `float`, then 1); when `005b6f70` is true the damage is
/// reported (`00703c00` with the format, the actor's name, the item's name and the
/// magnitude as a `double`); then the item change is deleted (the pointer stays).
pub fn disintegrate_armor_effect_start(e: &mut Engine, this: Ptr<DisintegrateArmorEffect>) {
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
    let armor = e
        .call(ACTOR_GET_RANDOM_WORN_ARMOR, &args![actor, 0u32])
        .u32();
    e.set(this, DisintegrateArmorEffect::pArmor, armor);
    if e.get(this, DisintegrateArmorEffect::pArmor) == 0 {
        return;
    }
    let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
    let armor = e.get(this, DisintegrateArmorEffect::pArmor);
    e.vcall(actor, 0x3c8, &args![armor, magnitude, 1u32]);
    if e.call(SCRIPT_TEST, &[]).bool() {
        let magnitude = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
        let armor = e.get(this, DisintegrateArmorEffect::pArmor);
        let item_name = e.call(ITEM_CHANGE_GET_FULL_NAME, &args![armor]).u32();
        let actor_name = e.call(ACTOR_NAME, &args![actor]).u32();
        e.call(
            MESSAGE,
            &args![ARMOR_DAMAGE_FORMAT, actor_name, item_name, magnitude],
        );
    }
    let armor = e.get(this, DisintegrateArmorEffect::pArmor);
    if armor != 0 {
        e.call(DELETE_ITEM_CHANGE, &args![armor, 1u32]);
    }
}

// Typed from 0080d4f0
/// `DisintegrateArmorEffect::GetSaveSize` (Xbox PDB): `ActiveEffect::GetSaveSize`, 4 more
/// from save version 0x37. Returns `AX`.
pub fn disintegrate_armor_effect_get_save_size(
    e: &mut Engine,
    this: Ptr<DisintegrateArmorEffect>,
    argument: u32,
) -> u16 {
    let mut size = 0u16;
    let base = typed_call!(
        FAMILY,
        0x0080_4f80,
        active_effect::active_effect_get_save_size(e, Ptr::new(this.addr()), argument)
    );
    size = size.wrapping_add(base);
    if active_effect::save_version(e) >= 0x37 {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 0080d540
/// `DisintegrateArmorEffect::SaveGame` (Xbox PDB): `ActiveEffect::SaveGame`, then (save
/// version 0x37 or later) the first biped slot the armor (a `TESObjectARMO`) fills, -1
/// without one, as 4 bytes.
pub fn disintegrate_armor_effect_save_game(
    e: &mut Engine,
    this: Ptr<DisintegrateArmorEffect>,
    argument: u32,
) {
    typed_call!(
        FAMILY,
        0x0080_50d0,
        active_effect::active_effect_save_game(e, Ptr::new(this.addr()), argument)
    );
    if active_effect::save_version(e) < 0x37 {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0xffff_ffff);
        let change = e.get(this, DisintegrateArmorEffect::pArmor);
        if change != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) != 0 {
            let change = e.get(this, DisintegrateArmorEffect::pArmor);
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
            let armor = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![
                        form,
                        0u32,
                        TES_BOUND_OBJECT_TYPE,
                        TES_OBJECT_ARMO_TYPE,
                        0u32
                    ],
                )
                .u32();
            if armor != 0 {
                for index in 0..20u32 {
                    if e.call(
                        TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT,
                        &args![armor + 0x70, index, 0u32, 0u32],
                    )
                    .bool()
                    {
                        e.mem.set_u32(slot.addr(), index);
                        break;
                    }
                }
            }
        }
        active_effect::save_bytes(e, slot.addr(), 4);
    });
}

// Typed from 0080d610
/// `DisintegrateArmorEffect::LoadGame` (Xbox PDB; the word is passed on and used as the
/// actor): `ActiveEffect::LoadGame`, then (save version 0x37 or later) the saved slot;
/// unless it is -1, the armor becomes the worn item of that slot (`GetWornItem` with 1) of
/// the actor's container changes when there are some, and the armor's item change is then
/// deleted (the pointer stays).
pub fn disintegrate_armor_effect_load_game(
    e: &mut Engine,
    this: Ptr<DisintegrateArmorEffect>,
    argument: u32,
) {
    typed_call!(
        FAMILY,
        0x0080_5330,
        active_effect::active_effect_load_game(e, Ptr::new(this.addr()), argument)
    );
    if active_effect::save_version(e) < 0x37 {
        return;
    }
    e.with_stack(4, |e, slot| {
        active_effect::load_bytes(e, slot.addr(), 4);
        let index = e.mem.u32(slot.addr());
        if index == 0xffff_ffff {
            return;
        }
        let list = e.call(EXTRA_LIST, &args![argument]).u32();
        let changes = e
            .call(EXTRA_DATA_LIST_GET_CONTAINER_CHANGES, &args![list])
            .u32();
        if changes != 0 {
            let worn = e
                .call(
                    INVENTORY_CHANGES_GET_WORN_ITEM,
                    &args![changes, index, 1u32],
                )
                .u32();
            e.set(this, DisintegrateArmorEffect::pArmor, worn);
        }
        let armor = e.get(this, DisintegrateArmorEffect::pArmor);
        if armor != 0 {
            e.call(DELETE_ITEM_CHANGE, &args![armor, 1u32]);
        }
    });
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_d1e0,
            disintegrate_armor_effect_scalar_deleting_destructor(
                Ptr<DisintegrateArmorEffect>,
                u32,
            ) -> u32
        ),
        entry!(0x0080_d210, fn_0080d210(Ptr<DisintegrateArmorEffect>)),
        entry!(
            0x0080_d2a0,
            disintegrate_armor_effect_copy(Ptr<DisintegrateArmorEffect>) -> u32
        ),
        entry!(
            0x0080_d340,
            disintegrate_armor_effect_start(Ptr<DisintegrateArmorEffect>)
        ),
        entry!(
            0x0080_d4f0,
            disintegrate_armor_effect_get_save_size(Ptr<DisintegrateArmorEffect>, u32) -> u16
        ),
        entry!(
            0x0080_d540,
            disintegrate_armor_effect_save_game(Ptr<DisintegrateArmorEffect>, u32)
        ),
        entry!(
            0x0080_d610,
            disintegrate_armor_effect_load_game(Ptr<DisintegrateArmorEffect>, u32)
        ),
    ]
}
