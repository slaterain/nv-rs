//! `BoundItemEffect` (the Xbox PDB unit `fallout shared/magic/bounditemeffect`, translated in
//! `bounditemeffect.rs`), native: the effect that summons a bound weapon or armor on its target,
//! with its constructor and destructor, copy, start, update, finish, save size, save, load and
//! load-init, the summon itself, and the hand-over of a displaced item to another effect.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `AssociatedItemEffect` base
//! methods, the item changes, the model loader and the actor's inventory stay by address. The
//! save-block helpers are [`super::active_effect`]'s.
//!
//! **Floats.** The appear time compares as the exe's `f32`s; the one computed time is stored
//! through `x87_store32`, and the -1.0 constant is read as a quieted float.

use super::active_effect::{
    load_block_check, load_block_start, load_bytes, report_save_size, save_block_finish,
    save_block_start, save_bytes, save_position, save_version, size_reports_enabled,
    use_save_game_blocks, COUNTED_SIZE_FORMATS, WRITTEN_SIZE_FORMATS,
};
use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `BoundItemEffect` (Xbox PDB), 0xac bytes (the PC `Copy` allocates 0xac): an
    /// `AssociatedItemEffect` (0x4c bytes) with the displaced items.
    pub struct BoundItemEffect / BoundItemEffectImage: 0xac {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 0x48],
        0x4c pDisplacedWeapon: u32,
        0x50 displaced_items: [u32; 20],
        0xa0 fAppearTime: f32,
        0xa4 bItemSummoned: u8,
        0xa5 bSpellModelCached: u8,
        0xa6 bWeaponCached: u8,
        0xa7 bWornCached: u8,
        0xa8 bSetupItem: u8,
        0xa9 padding_a9: [u8; 3],
    }
}

/// `pDisplacedItems` (Xbox PDB): 20 `ItemChange*` at +0x50.
const DISPLACED_ITEMS: u32 = 0x50;
/// The number of displaced item slots.
const DISPLACED_ITEM_COUNT: u32 = 20;
/// The source-file string the reports pass (`01079810`).
const BOUND_ITEM_EFFECT_FILE: u32 = 0x0107_9810;
/// `BoundItemEffect`'s vtable (stored by the constructor and the destructor).
const BOUND_ITEM_EFFECT_VTABLE: u32 = 0x0107_979c;

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (`00401030`, cdecl: the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The allocator `00aa13e0` (cdecl: size).
const ALLOCATE: u32 = 0x00aa_13e0;
/// `00806c20` (thiscall: caster, spell, effect item; unnamed): the `AssociatedItemEffect`
/// constructor.
const ASSOCIATED_ITEM_EFFECT_CONSTRUCTOR: u32 = 0x0080_6c20;
/// `0080d930` (thiscall; unnamed): the base part's destructor.
const BASE_DESTRUCTOR: u32 = 0x0080_d930;
/// `AssociatedItemEffect::CopyData` (`00806d50`, thiscall: the target effect).
const ASSOCIATED_ITEM_EFFECT_COPY_DATA: u32 = 0x0080_6d50;
/// `00806da0` (thiscall: one word; the base save size here).
const BASE_SAVE_SIZE: u32 = 0x0080_6da0;
/// `AssociatedItemEffect::SaveGame` (`00806de0`, thiscall: one word).
const ASSOCIATED_ITEM_EFFECT_SAVE_GAME: u32 = 0x0080_6de0;
/// `AssociatedItemEffect::LoadGame` (`00806e30`, thiscall: one word).
const ASSOCIATED_ITEM_EFFECT_LOAD_GAME: u32 = 0x0080_6e30;
/// `AssociatedItemEffect::InitLoadGame` (`00806e70`, thiscall: one word).
const ASSOCIATED_ITEM_EFFECT_INIT_LOAD_GAME: u32 = 0x0080_6e70;
/// `ActiveEffect::Dispel` (`00804210`, thiscall: one byte).
const ACTIVE_EFFECT_DISPEL: u32 = 0x0080_4210;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `TESForm`'s RTTI type descriptor (`.?AVTESForm@@`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
/// `TESBoundObject`'s RTTI type descriptor (`.?AVTESBoundObject@@`).
const TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
/// `TESObjectWEAP`'s RTTI type descriptor (`.?AVTESObjectWEAP@@`).
const TES_OBJECT_WEAP_TYPE: u32 = 0x0118_3998;
/// `TESObjectARMO`'s RTTI type descriptor (`.?AVTESObjectARMO@@`).
const TES_OBJECT_ARMO_TYPE: u32 = 0x0118_3a34;
/// `TESNPC`'s RTTI type descriptor (`.?AVTESNPC@@`).
const TES_NPC_TYPE: u32 = 0x0118_3a1c;
/// `TESBipedModelForm`'s RTTI type descriptor (`.?AVTESBipedModelForm@@`).
const TES_BIPED_MODEL_FORM_TYPE: u32 = 0x0118_3978;
/// `MagicTarget`'s RTTI type descriptor (`.?AVMagicTarget@@`).
const MAGIC_TARGET_TYPE: u32 = 0x011a_0ef8;
/// `Character`'s RTTI type descriptor (`.?AVCharacter@@`).
const CHARACTER_TYPE: u32 = 0x011a_0f14;
/// `ActiveEffect`'s RTTI type descriptor (`.?AVActiveEffect@@`).
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
/// `BoundItemEffect`'s RTTI type descriptor (`.?AVBoundItemEffect@@`).
const BOUND_ITEM_EFFECT_TYPE: u32 = 0x011a_0ed8;
/// The `ModelLoader` pointer (`011c3b3c`).
const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
/// `ModelLoader::QueueModel` (`00444040`, thiscall: seven words).
const MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_4040;
/// `ModelLoader::ReleaseModel` (`00445300`, thiscall: three words).
const MODEL_LOADER_RELEASE_MODEL: u32 = 0x0044_5300;
/// `ModelLoader::LoadFile` (`00447080`, thiscall: six words).
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
/// `0048cee0` (thiscall on a model, returns a word; unnamed): non-zero when it names a model.
const MODEL_LENGTH: u32 = 0x0048_cee0;
/// `MagicItem::GetAVEffect` (`0040a300`, thiscall: one word).
const MAGIC_ITEM_GET_AV_EFFECT: u32 = 0x0040_a300;
/// `EffectItemList::GetCostliestEffect` (`004064d0`, thiscall: two words).
const EFFECT_ITEM_LIST_GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `006733e0` (thiscall on the effect): the associated item.
const ASSOCIATED_ITEM: u32 = 0x0067_33e0;
/// `TESActorBase::GetSex` (`005f0cc0`).
const TES_ACTOR_BASE_GET_SEX: u32 = 0x005f_0cc0;
/// `TESBipedModelForm::GetBipedModel` (`004811e0`, thiscall: one word).
const TES_BIPED_MODEL_FORM_GET_BIPED_MODEL: u32 = 0x0048_11e0;
/// `TESBipedModelForm::FillsBipedSlot` (`00480af0`, thiscall: three words).
const TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT: u32 = 0x0048_0af0;
/// `ExtraDataList::ClearScriptLocals` (`0041afa0`).
const EXTRA_DATA_LIST_CLEAR_SCRIPT_LOCALS: u32 = 0x0041_afa0;
/// `ItemChange::DeleteAllExtra` (`004bc780`).
const ITEM_CHANGE_DELETE_ALL_EXTRA: u32 = 0x004b_c780;
/// `004459e0` (thiscall: one word; with 1 here, an item change's deleting destructor).
const DELETE: u32 = 0x0044_59e0;
/// `ItemChange::ItemChange` (`004bc550`, thiscall: form, count).
const ITEM_CHANGE_CONSTRUCTOR: u32 = 0x004b_c550;
/// `ItemChange::ItemChange_ov2` (`004bc650`, thiscall: the item change to copy).
const ITEM_CHANGE_COPY_CONSTRUCTOR: u32 = 0x004b_c650;
/// `ItemChange::ItemChange_ov3` (`0076b630`, thiscall: no words).
const ITEM_CHANGE_EMPTY_CONSTRUCTOR: u32 = 0x0076_b630;
/// `ItemChange::LoadGame` (`004be930`).
const ITEM_CHANGE_LOAD_GAME: u32 = 0x004b_e930;
/// `004be5a0` (thiscall on an item change, returns `AX`; unnamed): its save size.
const ITEM_CHANGE_SAVE_SIZE: u32 = 0x004b_e5a0;
/// `004be6f0` (thiscall on an item change; unnamed): its save.
const ITEM_CHANGE_SAVE: u32 = 0x004b_e6f0;
/// `004bed00` (thiscall on an item change; unnamed): its init after a load.
const ITEM_CHANGE_INIT: u32 = 0x004b_ed00;
/// `ExtraDataList::ExtraDataList` (`00410360`).
const EXTRA_DATA_LIST_CONSTRUCTOR: u32 = 0x0041_0360;
/// `ExtraDataList::DuplicateExtraListForContainer` (`00412380`, thiscall: the source).
const EXTRA_DATA_LIST_DUPLICATE: u32 = 0x0041_2380;
/// `ExtraDataList::SetCanNotWear` (`0041ab70`, thiscall: one byte).
const EXTRA_DATA_LIST_SET_CAN_NOT_WEAR: u32 = 0x0041_ab70;
/// `ExtraDataList::RemoveCannotWearExtra` (`0041b040`).
const EXTRA_DATA_LIST_REMOVE_CANNOT_WEAR: u32 = 0x0041_b040;
/// `0041b010` (thiscall on an extra-data list: one word; unnamed).
const EXTRA_LIST_HANDLE: u32 = 0x0041_b010;
/// `BaseExtraList::ItemsInList` (`0040fe20`).
const BASE_EXTRA_LIST_ITEMS_IN_LIST: u32 = 0x0040_fe20;
/// `ExtraDataList::GetCount` (`00418770`, returns `AX`).
const EXTRA_DATA_LIST_GET_COUNT: u32 = 0x0041_8770;
/// `ExtraDataList::GetContainerChanges` (`00418520`).
const EXTRA_DATA_LIST_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
/// `005d43c0` (thiscall on an actor; unnamed): its extra-data list.
const ACTOR_EXTRA_LIST: u32 = 0x005d_43c0;
/// `004bca60` (thiscall on an extra-data list, `AL`; unnamed).
const EXTRA_LIST_TEST: u32 = 0x004b_ca60;
/// `00905330` (thiscall on an item change's list: the address of an extra-data list; unnamed).
const LIST_REMOVE: u32 = 0x0090_5330;
/// `InventoryChanges::GetInventoryChanges` (`004bf220`, cdecl: the reference).
const INVENTORY_CHANGES_GET: u32 = 0x004b_f220;
/// `InventoryChanges::WearingObject` (`004bfda0`, thiscall: form, flag).
const INVENTORY_CHANGES_WEARING_OBJECT: u32 = 0x004b_fda0;
/// `InventoryChanges::GetWornItem` (`004c8c10`, thiscall: slot, flag).
const INVENTORY_CHANGES_GET_WORN_ITEM: u32 = 0x004c_8c10;
/// `InventoryChanges::GetObjectCount` (`004c8f30`, thiscall: the form).
const INVENTORY_CHANGES_GET_OBJECT_COUNT: u32 = 0x004c_8f30;
/// `Actor::GetItemCountinContainer` (`00575610`, thiscall: the form).
const ACTOR_GET_ITEM_COUNT: u32 = 0x0057_5610;
/// `Actor::QueueEquipObject` (`0088c650`, thiscall: six words).
const ACTOR_QUEUE_EQUIP_OBJECT: u32 = 0x0088_c650;
/// `Actor::QueueUnEquipObject` (`0088c790`, thiscall: six words).
const ACTOR_QUEUE_UNEQUIP_OBJECT: u32 = 0x0088_c790;
/// `008a6970` (thiscall on an actor, `AL`; unnamed).
const ACTOR_TEST: u32 = 0x008a_6970;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `004b6220` (cdecl: three words, returns `ST0`; unnamed, `globalfunc`).
const MODEL_TIME: u32 = 0x004b_6220;
/// `"Hit"` (`0103275c`).
const HIT_STRING: u32 = 0x0103_275c;
/// `"SpecialIdle_HitEffect"` (`0103bdb8`).
const SPECIAL_IDLE_HIT_EFFECT_STRING: u32 = 0x0103_bdb8;
/// `MagicModelHitEffect::MagicModelHitEffect_ov2` (`0081c720`, thiscall: three words).
const MAGIC_MODEL_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_c720;
/// `-1.0` (`float`, `01012054`).
const MINUS_ONE: u32 = 0x0101_2054;
/// `ProcessLists::AddTempEffect` (`00973fd0`, thiscall: the effect).
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
/// The `ProcessLists` object `00973fd0` is called on.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `MobileObject::PlaySoundByEditorName` (`00933270`, thiscall: five words).
const PLAY_SOUND_BY_EDITOR_NAME: u32 = 0x0093_3270;
/// `"ITMBoundDisappear"` (`010797f8`).
const ITM_BOUND_DISAPPEAR_STRING: u32 = 0x0107_97f8;
/// `00483710` (thiscall: the sound handle's destructor here; unnamed).
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// `007037c0` (thiscall: one word; the map's name `BGSMenuPacker::RecomputePacking` may come
/// from folded code).
const FINISH_HELPER: u32 = 0x0070_37c0;
/// `005ae3d0` (thiscall on a list: the address of the item): the list's front insert.
const LIST_INSERT_FRONT: u32 = 0x005a_e3d0;
/// `007df1d0` (thiscall on the effect, returns a pointer; unnamed, filed under
/// `statsmenu`): the effect setting.
const EFFECT_SETTING: u32 = 0x007d_f1d0;

/// The address of displaced item slot `index`.
fn displaced_item(this: Ptr<BoundItemEffect>, index: u32) -> u32 {
    this.addr() + DISPLACED_ITEMS + 4 * index
}

/// `__RTDynamicCast(object, 0, from, to, 0)`.
fn cast(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(RT_DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

/// The effect's target as an actor (`00822b40` of `0059bb30`), null without a target.
fn target_actor(e: &mut Engine, this: Ptr<BoundItemEffect>) -> u32 {
    if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    }
}

/// The model loader (`*011c3b3c`).
fn model_loader(e: &Engine) -> u32 {
    e.global::<u32>(MODEL_LOADER_POINTER)
}

/// The model of a `TESModel` (slot +0x14).
fn model_of(e: &mut Engine, model_form: u32) -> u32 {
    e.vcall(model_form, 0x14, &[]).u32()
}

/// `ModelLoader::ReleaseModel(model, 0, 1)`.
fn release_model(e: &mut Engine, model: u32) {
    let loader = model_loader(e);
    e.call(
        MODEL_LOADER_RELEASE_MODEL,
        &args![loader, model, 0u32, 1u32],
    );
}

/// `ModelLoader::QueueModel(model, 0, 0, 0, 1, 1, 0)`.
fn queue_model(e: &mut Engine, model: u32) {
    let loader = model_loader(e);
    e.call(
        MODEL_LOADER_QUEUE_MODEL,
        &args![loader, model, 0u32, 0u32, 0u32, 1u32, 1u32, 0u32],
    );
}

/// `ModelLoader::LoadFile(model, 0, 1, 0, 0, 0)`.
fn load_model_file(e: &mut Engine, model: u32) -> u32 {
    let loader = model_loader(e);
    e.call(
        MODEL_LOADER_LOAD_FILE,
        &args![loader, model, 0u32, 1u32, 0u32, 0u32, 0u32],
    )
    .u32()
}

/// The actor's sex as these functions find it: `TESActorBase::GetSex` of its base form as
/// a `TESNPC`, 0 when it is none.
fn actor_sex(e: &mut Engine, actor: u32) -> u32 {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let npc = cast(e, base, TES_BOUND_OBJECT_TYPE, TES_NPC_TYPE);
    if npc == 0 {
        0
    } else {
        e.call(TES_ACTOR_BASE_GET_SEX, &args![npc]).u32()
    }
}

/// The first extra-data list of an item change (`*006815c0(00559450(change))`), null when
/// it has no list.
fn first_extra_list(e: &mut Engine, change: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) == 0 {
        0
    } else {
        let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
        e.mem.u32(slot)
    }
}

/// Releases a displaced item change: its first extra-data list (found beforehand) loses its
/// script locals, the change its extra data (`DeleteAllExtra`), and it is deleted
/// (`004459e0` with 1; skipped for null).
fn release_item_change(e: &mut Engine, change: u32, extra: u32) {
    if extra != 0 {
        e.call(EXTRA_DATA_LIST_CLEAR_SCRIPT_LOCALS, &args![extra]);
    }
    e.call(ITEM_CHANGE_DELETE_ALL_EXTRA, &args![change]);
    if change != 0 {
        e.call(DELETE, &args![change, 1u32]);
    }
}

/// A copy of an item change in a new 12-byte block (`ItemChange::ItemChange_ov2`), null
/// when the allocation fails.
fn copy_item_change(e: &mut Engine, change: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    if block == 0 {
        0
    } else {
        e.call(ITEM_CHANGE_COPY_CONSTRUCTOR, &args![block, change])
            .u32()
    }
}

/// The spell's effect setting (`GetAVEffect` with 0) and its costliest effect item
/// (`GetCostliestEffect` of the spell's list with the effect item's +0xc word and 0).
fn setting_and_costliest(e: &mut Engine, this: Ptr<BoundItemEffect>) -> (u32, u32) {
    let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    let setting = e.call(MAGIC_ITEM_GET_AV_EFFECT, &args![spell, 0u32]).u32();
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let item_setting = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
    let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    let costliest = e
        .call(
            EFFECT_ITEM_LIST_GET_COSTLIEST_EFFECT,
            &args![spell.wrapping_add(0xc), item_setting, 0u32],
        )
        .u32();
    (setting, costliest)
}

/// Whether the model at +0x3c of a weapon (or +0x18 of a setting) names one (`0048cee0`).
fn has_model(e: &mut Engine, model_form: u32) -> bool {
    e.call(MODEL_LENGTH, &args![model_form]).u32() != 0
}

// Typed from 00807e10
/// Unnamed (`bounditemeffect`; thiscall, three words): the `BoundItemEffect`
/// constructor: the `AssociatedItemEffect` part (`00806c20` with the three words), its
/// vtable, no displaced weapon or items, appear time 0 and the five flags clear; returns
/// `this`.
pub fn fn_00807e10(
    e: &mut Engine,
    this: Ptr<BoundItemEffect>,
    caster: u32,
    spell: u32,
    item: u32,
) -> u32 {
    e.call(
        ASSOCIATED_ITEM_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, item],
    );
    e.mem.set_u32(this.addr(), BOUND_ITEM_EFFECT_VTABLE);
    e.set(this, BoundItemEffect::pDisplacedWeapon, 0);
    for index in 0..DISPLACED_ITEM_COUNT {
        e.mem.set_u32(displaced_item(this, index), 0);
    }
    e.mem.set_u32(this.addr() + 0xa0, 0);
    e.set(this, BoundItemEffect::bItemSummoned, 0);
    e.set(this, BoundItemEffect::bSpellModelCached, 0);
    e.set(this, BoundItemEffect::bWeaponCached, 0);
    e.set(this, BoundItemEffect::bWornCached, 0);
    e.set(this, BoundItemEffect::bSetupItem, 0);
    this.addr()
}

// Typed from 00807eb0
/// `BoundItemEffect::__scalar_deleting_destructor` (Xbox PDB): the destructor
/// (`00807ee0`), then `operator delete` when bit 0 of `flags` is set; returns `this`.
pub fn bound_item_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BoundItemEffect>,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0080_7ee0, fn_00807ee0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this.addr()
}

// Typed from 00807ee0
/// Unnamed (`bounditemeffect`): the `BoundItemEffect` destructor. With the vtable
/// back, it releases the cached models: the displaced weapon's (as a `TESObjectWEAP`, its
/// model +0x3c) when `bWeaponCached`; with `bWornCached` the biped model of each displaced
/// item that is a `TESBipedModelForm` (for the target's sex when the target's slot +4
/// reference has a `TESNPC` base; sets `bWornCached` again); then the displaced weapon and
/// items are released (`release_item_change`); with `bSpellModelCached`, a spell and an
/// effect item, the setting's model (+0x18) when the effect item is the costliest
/// (`bSpellModelCached` cleared). Last the base part's destructor (`0080d930`).
pub fn fn_00807ee0(e: &mut Engine, this: Ptr<BoundItemEffect>) {
    e.mem.set_u32(this.addr(), BOUND_ITEM_EFFECT_VTABLE);
    let weapon_change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if weapon_change != 0 && e.get(this, BoundItemEffect::bWeaponCached) != 0 {
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        let weapon = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_OBJECT_WEAP_TYPE);
        if weapon != 0 && has_model(e, weapon + 0x3c) {
            let model = model_of(e, weapon + 0x3c);
            release_model(e, model);
        }
    }
    if e.get(this, BoundItemEffect::bWornCached) != 0 {
        let mut sex = 0;
        if e.call(EFFECT_TARGET, &args![this]).u32() != 0 {
            let target = e.call(EFFECT_TARGET, &args![this]).u32();
            if e.vcall(target, 4, &[]).u32() != 0 {
                let target = e.call(EFFECT_TARGET, &args![this]).u32();
                let reference = e.vcall(target, 4, &[]).u32();
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                let npc = cast(e, base, TES_BOUND_OBJECT_TYPE, TES_NPC_TYPE);
                if npc != 0 {
                    sex = e.call(TES_ACTOR_BASE_GET_SEX, &args![npc]).u32();
                }
            }
        }
        for index in 0..DISPLACED_ITEM_COUNT {
            let change = e.mem.u32(displaced_item(this, index));
            if change == 0
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) == 0
            {
                continue;
            }
            let change = e.mem.u32(displaced_item(this, index));
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
            let biped = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE);
            if biped != 0 {
                e.set(this, BoundItemEffect::bWornCached, 1);
                let model = e
                    .call(TES_BIPED_MODEL_FORM_GET_BIPED_MODEL, &args![biped, sex])
                    .u32();
                release_model(e, model);
            }
        }
    }
    let weapon_change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if weapon_change != 0 {
        let extra = first_extra_list(e, weapon_change);
        release_item_change(e, weapon_change, extra);
    }
    for index in 0..DISPLACED_ITEM_COUNT {
        let change = e.mem.u32(displaced_item(this, index));
        if change != 0 {
            let extra = first_extra_list(e, change);
            release_item_change(e, change, extra);
        }
    }
    if e.get(this, BoundItemEffect::bSpellModelCached) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
        && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) != 0
    {
        let (setting, costliest) = setting_and_costliest(e, this);
        if has_model(e, setting.wrapping_add(0x18))
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == costliest
        {
            let model = model_of(e, setting.wrapping_add(0x18));
            release_model(e, model);
        }
        e.set(this, BoundItemEffect::bSpellModelCached, 0);
    }
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 008082c0
/// `BoundItemEffect::Copy` (Xbox PDB): a new 0xac-byte effect (`00807e10` with the
/// caster, spell and effect item; null when the allocation fails) given this effect's data
/// (`AssociatedItemEffect::CopyData`), copies of the displaced weapon and items
/// (`ItemChange_ov2`), the cached models queued again for it (`QueueModel`; the weapon's
/// with `bWeaponCached`, the displaced items' biped models with `bWornCached`, for the
/// sex of the target's slot +4 reference's `TESNPC` base), and `bItemSummoned`.
pub fn bound_item_effect_copy(e: &mut Engine, this: Ptr<BoundItemEffect>) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xacu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            FAMILY,
            0x0080_7e10,
            fn_00807e10(e, Ptr::new(block), caster, spell, item)
        )
    };
    let copy: Ptr<BoundItemEffect> = Ptr::new(copy);
    e.call(ASSOCIATED_ITEM_EFFECT_COPY_DATA, &args![this, copy]);
    let weapon_change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if weapon_change != 0 {
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        let copied = copy_item_change(e, change);
        e.set(copy, BoundItemEffect::pDisplacedWeapon, copied);
    }
    for index in 0..DISPLACED_ITEM_COUNT {
        let change = e.mem.u32(displaced_item(this, index));
        if change != 0 {
            let copied = copy_item_change(e, change);
            e.mem.set_u32(displaced_item(copy, index), copied);
        }
    }
    let weapon_change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if weapon_change != 0 && e.get(this, BoundItemEffect::bWeaponCached) != 0 {
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        let weapon = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_OBJECT_WEAP_TYPE);
        if weapon != 0 && has_model(e, weapon + 0x3c) {
            e.set(copy, BoundItemEffect::bWeaponCached, 1);
            let model = model_of(e, weapon + 0x3c);
            queue_model(e, model);
        }
    }
    if e.get(this, BoundItemEffect::bWornCached) != 0 {
        let mut sex = 0;
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        if e.vcall(target, 4, &[]).u32() != 0 {
            let target = e.call(EFFECT_TARGET, &args![this]).u32();
            let reference = e.vcall(target, 4, &[]).u32();
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let npc = cast(e, base, TES_BOUND_OBJECT_TYPE, TES_NPC_TYPE);
            if npc != 0 {
                sex = e.call(TES_ACTOR_BASE_GET_SEX, &args![npc]).u32();
            }
        }
        for index in 0..DISPLACED_ITEM_COUNT {
            let change = e.mem.u32(displaced_item(this, index));
            if change == 0
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) == 0
            {
                continue;
            }
            let change = e.mem.u32(displaced_item(this, index));
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
            let biped = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE);
            if biped != 0 {
                e.set(copy, BoundItemEffect::bWornCached, 1);
                let model = e
                    .call(TES_BIPED_MODEL_FORM_GET_BIPED_MODEL, &args![biped, sex])
                    .u32();
                queue_model(e, model);
            }
        }
    }
    let summoned = e.get(this, BoundItemEffect::bItemSummoned);
    e.set(copy, BoundItemEffect::bItemSummoned, summoned);
    copy.addr()
}

// Typed from 008085f0
/// Unnamed (`bounditemeffect`; cdecl, three words): a new 0xac-byte `BoundItemEffect`
/// (`00807e10` with the three words; null when the allocation fails).
pub fn fn_008085f0(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xacu32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_7e10,
            fn_00807e10(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 00808680
/// `BoundItemEffect::Start` (Xbox PDB): without an associated item (`006733e0`) or a
/// target actor the effect is dispelled (`Dispel` with 0). Otherwise, with a spell, an
/// effect item and a setting model (+0x18 of `GetAVEffect`), it loads that model
/// (`LoadFile`): the appear time is 0 for a spell of type 4 (slot +0x18) or the time
/// `004b6220` gives for the loaded file with `"SpecialIdle_HitEffect"` and `"Hit"`; and
/// unless the effect item is the costliest, the model is released again.
pub fn bound_item_effect_start(e: &mut Engine, this: Ptr<BoundItemEffect>) {
    let actor = target_actor(e, this);
    if e.call(ASSOCIATED_ITEM, &args![this]).u32() == 0 || actor == 0 {
        e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) == 0
        || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == 0
    {
        return;
    }
    let (setting, costliest) = setting_and_costliest(e, this);
    if !has_model(e, setting.wrapping_add(0x18)) {
        return;
    }
    let model = model_of(e, setting.wrapping_add(0x18));
    let file = load_model_file(e, model);
    let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    let spell_type_4 = e.vcall(spell, 0x18, &[]).u32() == 4;
    if !spell_type_4 {
        if file != 0 {
            let time = e
                .call(
                    MODEL_TIME,
                    &args![file, SPECIAL_IDLE_HIT_EFFECT_STRING, HIT_STRING],
                )
                .f64();
            e.mem.set_u32(this.addr() + 0xa0, x87_store32(time));
        }
    } else {
        e.mem.set_u32(this.addr() + 0xa0, 0);
    }
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) != costliest {
        let model = model_of(e, setting.wrapping_add(0x18));
        release_model(e, model);
    }
}

// Typed from 00808800
/// `BoundItemEffect::Update` (Xbox PDB; the `float` argument is not read): before the item
/// is summoned, once the appear time is at most the elapsed seconds (`FCOMPP`, ordered) it
/// summons it (`00808a30`) and sets `bItemSummoned`. After, for a target actor whose
/// `008d8520` object is set and an associated `TESObjectWEAP`: that object's slot +0x530
/// gets the weapon; with `bSetupItem`, when its slot +0x148 item change holds the weapon
/// and has extra data, the first list is made unwearable (`SetCanNotWear` 1) and
/// `bSetupItem` cleared; for the player, when neither slot +0x454 nor `008a6970` is true,
/// the effect is dispelled. Otherwise, with `bSetupItem` and an associated `TESObjectARMO`
/// the actor wears (`WearingObject` with 1), that list is made unwearable and
/// `bSetupItem` cleared.
pub fn bound_item_effect_update(e: &mut Engine, this: Ptr<BoundItemEffect>, _unused_1: u32) {
    if e.get(this, BoundItemEffect::bItemSummoned) == 0 {
        let elapsed = f32::from_bits(e.mem.u32(this.addr() + 4));
        let appear = f32::from_bits(e.mem.u32(this.addr() + 0xa0));
        // FLD elapsed; FLD appear; FCOMPP; TEST AH,0x41; JP: summoned when appear <= elapsed.
        if appear <= elapsed {
            typed_call!(FAMILY, 0x0080_8a30, fn_00808a30(e, this));
            e.set(this, BoundItemEffect::bItemSummoned, 1);
        }
        return;
    }
    let actor = target_actor(e, this);
    let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
    let weapon = cast(e, item, TES_FORM_TYPE, TES_OBJECT_WEAP_TYPE);
    if actor != 0
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        && weapon != 0
    {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x530, &args![weapon]);
        if e.get(this, BoundItemEffect::bSetupItem) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(object, 0x148, &[]).u32() != 0 {
                let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let change = e.vcall(object, 0x148, &[]).u32();
                if weapon == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change))
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0
                {
                    e.set(this, BoundItemEffect::bSetupItem, 0);
                    let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
                    let extra = e.mem.u32(slot);
                    e.call(EXTRA_DATA_LIST_SET_CAN_NOT_WEAR, &args![extra, 1u32]);
                }
            }
        }
        if actor == e.global::<u32>(PLAYER_POINTER) {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if !e.vcall(object, 0x454, &[]).bool() && !e.call(ACTOR_TEST, &args![actor]).bool() {
                e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
            }
        }
        return;
    }
    if e.get(this, BoundItemEffect::bSetupItem) != 0 {
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let armor = cast(e, item, TES_FORM_TYPE, TES_OBJECT_ARMO_TYPE);
        if armor != 0 {
            let changes = e.call(INVENTORY_CHANGES_GET, &args![actor]).u32();
            let extra = e
                .call(
                    INVENTORY_CHANGES_WEARING_OBJECT,
                    &args![changes, armor, 1u32],
                )
                .u32();
            if extra != 0 {
                e.set(this, BoundItemEffect::bSetupItem, 0);
                e.call(EXTRA_DATA_LIST_SET_CAN_NOT_WEAR, &args![extra, 1u32]);
            }
        }
    }
}

// Typed from 00808a30
/// Unnamed (`bounditemeffect`): summons the bound item on the target actor. For a
/// `TESObjectWEAP`: when the actor's `008d8520` object holds a weapon (slot +0x148), that
/// item change's first extra-data list is kept unless it holds fewer than 2 items or 2
/// with a count over 1; the old weapon's model is loaded once (`bWeaponCached`); it is
/// unequipped (`QueueUnEquipObject` with the form, 1, that list, 0, 0, 1) and remembered
/// as a new `ItemChange` (count 0) with a duplicate of the kept list. The weapon is then
/// added (slot +0x190 with 0, 1), equipped unless already held (`QueueEquipObject` with 1,
/// 0, 1, 1, 1), made unwearable (or `bSetupItem` set when no list yet), and the object's
/// slots +0x450 (1) and +0x530 (the weapon) run. For a `TESObjectARMO`: each biped slot it
/// fills that the actor wears (`GetWornItem`) is remembered (a copy) after its biped model
/// is loaded (once, `bWornCached`; the actor's sex from its `TESNPC` base) and its list
/// handled (`0041b010` with 0; `00905330` when `004bca60`), then the worn change deleted;
/// the armor is added with a new list (slot +0x190 with 1), equipped (1, 0, 1, 0, 1) and
/// its worn list made unwearable (or `bSetupItem` set). Without either, the effect is
/// dispelled.
pub fn fn_00808a30(e: &mut Engine, this: Ptr<BoundItemEffect>) {
    e.with_stack(0x30, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x30 - offset;
        let actor = target_actor(e, this);
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let weapon = cast(e, item, TES_FORM_TYPE, TES_OBJECT_WEAP_TYPE);
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let armor = cast(e, item, TES_FORM_TYPE, TES_OBJECT_ARMO_TYPE);
        let process =
            |e: &mut Engine| typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if weapon != 0 {
            let object = process(e);
            if e.vcall(object, 0x148, &[]).u32() != 0 {
                let object = process(e);
                let change = e.vcall(object, 0x148, &[]).u32();
                let node = e.mem.u32(change);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let mut extra = e.mem.u32(slot);
                let items = e.call(BASE_EXTRA_LIST_ITEMS_IN_LIST, &args![extra]).u32();
                if items < 2 {
                    extra = 0;
                } else if e.call(BASE_EXTRA_LIST_ITEMS_IN_LIST, &args![extra]).u32() == 2 {
                    let count = e.call(EXTRA_DATA_LIST_GET_COUNT, &args![extra]).u16();
                    if i32::from(i16::from_ne_bytes(count.to_ne_bytes())) > 1 {
                        extra = 0;
                    }
                }
                let object = process(e);
                let change = e.vcall(object, 0x148, &[]).u32();
                let old = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                if old != 0 && e.get(this, BoundItemEffect::bWeaponCached) == 0 {
                    let old_weapon = cast(e, old, TES_BOUND_OBJECT_TYPE, TES_OBJECT_WEAP_TYPE);
                    if old_weapon != 0 && has_model(e, old_weapon + 0x3c) {
                        let model = model_of(e, old_weapon + 0x3c);
                        load_model_file(e, model);
                        e.set(this, BoundItemEffect::bWeaponCached, 1);
                    }
                }
                let first = process(e);
                let second = process(e);
                let change = e.vcall(first, 0x148, &[]).u32();
                let node = e.mem.u32(change);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let held_extra = e.mem.u32(slot);
                let change = e.vcall(second, 0x148, &[]).u32();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                e.call(
                    ACTOR_QUEUE_UNEQUIP_OBJECT,
                    &args![actor, form, 1u32, held_extra, 0u32, 0u32, 1u32],
                );
                let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
                let remembered = if block == 0 {
                    0
                } else {
                    e.call(ITEM_CHANGE_CONSTRUCTOR, &args![block, old, 0u32])
                        .u32()
                };
                e.set(this, BoundItemEffect::pDisplacedWeapon, remembered);
                if extra != 0 {
                    let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
                    let list = if block == 0 {
                        0
                    } else {
                        e.call(EXTRA_DATA_LIST_CONSTRUCTOR, &args![block]).u32()
                    };
                    e.mem.set_u32(local(0x2c), list);
                    e.call(EXTRA_DATA_LIST_DUPLICATE, &args![list, extra]);
                    let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
                    let lists = e.mem.u32(change);
                    e.call(LIST_INSERT_FRONT, &args![lists, local(0x2c)]);
                }
            }
            e.vcall(actor, 0x190, &args![weapon, 0u32, 1u32]);
            let object = process(e);
            let holds = if e.vcall(object, 0x148, &[]).u32() == 0 {
                false
            } else {
                let object = process(e);
                let change = e.vcall(object, 0x148, &[]).u32();
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) == weapon
            };
            if !holds {
                e.call(
                    ACTOR_QUEUE_EQUIP_OBJECT,
                    &args![actor, weapon, 1u32, 0u32, 1u32, 1u32, 1u32],
                );
            }
            let mut set_up = false;
            if process(e) != 0 {
                let object = process(e);
                if e.vcall(object, 0x148, &[]).u32() != 0 {
                    let object = process(e);
                    let change = e.vcall(object, 0x148, &[]).u32();
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0 {
                        let object = process(e);
                        let change = e.vcall(object, 0x148, &[]).u32();
                        let lists =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                        let slot =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
                        let list = e.mem.u32(slot);
                        e.call(EXTRA_DATA_LIST_SET_CAN_NOT_WEAR, &args![list, 1u32]);
                        set_up = true;
                    }
                }
            }
            if !set_up {
                e.set(this, BoundItemEffect::bSetupItem, 1);
            }
            let object = process(e);
            e.vcall(object, 0x450, &args![1u32]);
            let object = process(e);
            e.vcall(object, 0x530, &args![weapon]);
        } else if armor != 0 {
            let sex = actor_sex(e, actor);
            let worn_cached = e.get(this, BoundItemEffect::bWornCached);
            for index in 0..DISPLACED_ITEM_COUNT {
                let mut worn = 0u32;
                if e.call(
                    TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT,
                    &args![armor + 0x70, index, 0u32, 0u32],
                )
                .bool()
                {
                    let list = e.call(ACTOR_EXTRA_LIST, &args![actor]).u32();
                    let changes = e
                        .call(EXTRA_DATA_LIST_GET_CONTAINER_CHANGES, &args![list])
                        .u32();
                    if changes != 0 {
                        worn = e
                            .call(
                                INVENTORY_CHANGES_GET_WORN_ITEM,
                                &args![changes, index, 0u32],
                            )
                            .u32();
                    }
                }
                if worn == 0 {
                    continue;
                }
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn)) != 0
                    && worn_cached == 0
                {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn));
                    let biped = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE);
                    if biped != 0 {
                        let model = e
                            .call(TES_BIPED_MODEL_FORM_GET_BIPED_MODEL, &args![biped, sex])
                            .u32();
                        load_model_file(e, model);
                        e.set(this, BoundItemEffect::bWornCached, 1);
                    }
                }
                let node = e.mem.u32(worn);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let extra = e.mem.u32(slot);
                e.mem.set_u32(local(0x20), extra);
                if extra != 0 {
                    e.call(EXTRA_LIST_HANDLE, &args![extra, 0u32]);
                    if e.call(EXTRA_LIST_TEST, &args![extra]).bool() {
                        let lists =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn));
                        e.call(LIST_REMOVE, &args![lists, local(0x20)]);
                    }
                }
                let copied = copy_item_change(e, worn);
                e.mem.set_u32(displaced_item(this, index), copied);
                e.call(DELETE, &args![worn, 1u32]);
            }
            let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
            let list = if block == 0 {
                0
            } else {
                e.call(EXTRA_DATA_LIST_CONSTRUCTOR, &args![block]).u32()
            };
            e.vcall(actor, 0x190, &args![armor, list, 1u32]);
            e.call(
                ACTOR_QUEUE_EQUIP_OBJECT,
                &args![actor, armor, 1u32, 0u32, 1u32, 0u32, 1u32],
            );
            let changes = e.call(INVENTORY_CHANGES_GET, &args![actor]).u32();
            let worn_list = e
                .call(
                    INVENTORY_CHANGES_WEARING_OBJECT,
                    &args![changes, armor, 1u32],
                )
                .u32();
            if worn_list != 0 {
                e.call(EXTRA_DATA_LIST_SET_CAN_NOT_WEAR, &args![worn_list, 1u32]);
            } else {
                e.set(this, BoundItemEffect::bSetupItem, 1);
            }
        } else {
            e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
        }
    });
}

// Typed from 008091a0
/// `BoundItemEffect::Finish` (Xbox PDB): only for a summoned item and a target actor. A
/// `TESObjectWEAP` loses its unwearable list (`RemoveCannotWearExtra`), is unequipped (1,
/// 0, 0, 0, 1) and removed (slot +0x17c); a displaced weapon the actor still has is
/// equipped again (1, 0, 1, 0, 1), its cached model released, and it is released
/// (`release_item_change`, cleared), then the `008d8520` object's slot +0x450 runs with 1.
/// A `TESObjectARMO` the same way: for each biped slot it fills with a displaced item the
/// actor still has, that item is equipped again and, when the slot is not worn by it,
/// handed to `0080a700`; its biped model released unless that took it; each displaced
/// item of those slots is released and cleared, and `bWornCached` cleared. Then, unless the
/// actor's slot +0x1d0 is null, its `008d8520` object null or `0045cd60` set, with a spell
/// and the costliest effect item: a setting model makes a `MagicModelHitEffect` (with -1)
/// added to the process lists (or destroyed), the spell model is released once, and
/// `"ITMBoundDisappear"` plays. Last `007037c0` with 0 and `bItemSummoned` cleared.
pub fn bound_item_effect_finish(e: &mut Engine, this: Ptr<BoundItemEffect>) {
    e.with_stack(0x10, |e, handle| {
        let actor = target_actor(e, this);
        if e.get(this, BoundItemEffect::bItemSummoned) == 0 || actor == 0 {
            return;
        }
        let process =
            |e: &mut Engine| typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let weapon = cast(e, item, TES_FORM_TYPE, TES_OBJECT_WEAP_TYPE);
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let armor = cast(e, item, TES_FORM_TYPE, TES_OBJECT_ARMO_TYPE);
        if weapon != 0 {
            let changes = e.call(INVENTORY_CHANGES_GET, &args![actor]).u32();
            let worn = e
                .call(
                    INVENTORY_CHANGES_WEARING_OBJECT,
                    &args![changes, weapon, 0u32],
                )
                .u32();
            if worn != 0 {
                e.call(EXTRA_DATA_LIST_REMOVE_CANNOT_WEAR, &args![worn]);
            }
            e.call(
                ACTOR_QUEUE_UNEQUIP_OBJECT,
                &args![actor, weapon, 1u32, 0u32, 0u32, 0u32, 1u32],
            );
            e.vcall(
                actor,
                0x17c,
                &args![weapon, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
            if change != 0 {
                let extra = first_extra_list(e, change);
                let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                if e.call(ACTOR_GET_ITEM_COUNT, &args![actor, form]).i32() >= 1 {
                    let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                    e.call(
                        ACTOR_QUEUE_EQUIP_OBJECT,
                        &args![actor, form, 1u32, 0u32, 1u32, 0u32, 1u32],
                    );
                }
                if e.get(this, BoundItemEffect::bWeaponCached) != 0 {
                    let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                    let old = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_OBJECT_WEAP_TYPE);
                    if old != 0 && has_model(e, old + 0x3c) {
                        let model = model_of(e, old + 0x3c);
                        release_model(e, model);
                    }
                    e.set(this, BoundItemEffect::bWeaponCached, 0);
                }
                let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
                release_item_change(e, change, extra);
                e.set(this, BoundItemEffect::pDisplacedWeapon, 0);
                let object = process(e);
                e.vcall(object, 0x450, &args![1u32]);
            }
        } else if armor != 0 {
            let sex = actor_sex(e, actor);
            let changes = e.call(INVENTORY_CHANGES_GET, &args![actor]).u32();
            let worn = e
                .call(
                    INVENTORY_CHANGES_WEARING_OBJECT,
                    &args![changes, armor, 0u32],
                )
                .u32();
            if worn != 0 {
                e.call(EXTRA_DATA_LIST_REMOVE_CANNOT_WEAR, &args![worn]);
            }
            e.call(
                ACTOR_QUEUE_UNEQUIP_OBJECT,
                &args![actor, armor, 1u32, 0u32, 0u32, 0u32, 1u32],
            );
            e.vcall(
                actor,
                0x17c,
                &args![armor, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            for index in 0..DISPLACED_ITEM_COUNT {
                if !e
                    .call(
                        TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT,
                        &args![armor + 0x70, index, 0u32, 0u32],
                    )
                    .bool()
                    || e.mem.u32(displaced_item(this, index)) == 0
                {
                    continue;
                }
                let change = e.mem.u32(displaced_item(this, index));
                let extra = first_extra_list(e, change);
                let mut handed = false;
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                if e.call(ACTOR_GET_ITEM_COUNT, &args![actor, form]).i32() >= 1 {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                    e.call(
                        ACTOR_QUEUE_EQUIP_OBJECT,
                        &args![actor, form, 1u32, 0u32, 1u32, 0u32, 1u32],
                    );
                    let list = e.call(ACTOR_EXTRA_LIST, &args![actor]).u32();
                    let changes = e
                        .call(EXTRA_DATA_LIST_GET_CONTAINER_CHANGES, &args![list])
                        .u32();
                    let now_worn = e
                        .call(
                            INVENTORY_CHANGES_GET_WORN_ITEM,
                            &args![changes, index, 0u32],
                        )
                        .u32();
                    let same = now_worn != 0 && {
                        let worn_form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, now_worn));
                        worn_form
                            == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change))
                    };
                    if !same {
                        handed = typed_call!(
                            FAMILY,
                            0x0080_a700,
                            fn_0080a700(e, actor, change, this.addr())
                        );
                    }
                    if now_worn != 0 {
                        e.call(DELETE, &args![now_worn, 1u32]);
                    }
                }
                if e.get(this, BoundItemEffect::bWornCached) != 0
                    && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) != 0
                    && !handed
                {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                    let biped = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE);
                    if biped != 0 {
                        let model = e
                            .call(TES_BIPED_MODEL_FORM_GET_BIPED_MODEL, &args![biped, sex])
                            .u32();
                        release_model(e, model);
                    }
                }
                release_item_change(e, change, extra);
                e.mem.set_u32(displaced_item(this, index), 0);
            }
            e.set(this, BoundItemEffect::bWornCached, 0);
        }
        'spell: {
            if e.vcall(actor, 0x1d0, &[]).u32() == 0 || process(e) == 0 {
                break 'spell;
            }
            let object = process(e);
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, object)) != 0
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) == 0
                || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == 0
            {
                break 'spell;
            }
            let (setting, costliest) = setting_and_costliest(e, this);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) != costliest {
                break 'spell;
            }
            let effect_setting = e.call(EFFECT_SETTING, &args![this]).u32();
            if has_model(e, effect_setting.wrapping_add(0x18)) {
                let block = e.call(ALLOCATE, &args![0x3cu32]).u32();
                let hit_effect = if block == 0 {
                    0
                } else {
                    let scale = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                    let model = model_of(e, setting.wrapping_add(0x18));
                    e.call(
                        MAGIC_MODEL_HIT_EFFECT_CONSTRUCTOR,
                        &args![block, actor, model, scale],
                    )
                    .u32()
                };
                if e.vcall(hit_effect, 0xc4, &[]).bool() {
                    e.call(
                        PROCESS_LISTS_ADD_TEMP_EFFECT,
                        &args![PROCESS_LISTS, hit_effect],
                    );
                } else if hit_effect != 0 {
                    e.vcall(hit_effect, 0, &args![1u32]);
                }
                if e.get(this, BoundItemEffect::bSpellModelCached) != 0 {
                    let model = model_of(e, setting.wrapping_add(0x18));
                    release_model(e, model);
                    e.set(this, BoundItemEffect::bSpellModelCached, 0);
                }
            }
            e.call(
                PLAY_SOUND_BY_EDITOR_NAME,
                &args![
                    actor,
                    handle,
                    ITM_BOUND_DISAPPEAR_STRING,
                    0u32,
                    0x4000_0102u32,
                    1u32
                ],
            );
            e.call(SOUND_HANDLE_DESTROY, &args![handle]);
        }
        e.call(FINISH_HELPER, &args![this, 0u32]);
        e.set(this, BoundItemEffect::bItemSummoned, 0);
    });
}

// Typed from 008099c0
/// Unnamed (`bounditemeffect`; thiscall, one word): whether `target` is a `Character`
/// (`__RTDynamicCast` from `MagicTarget`); `this` is not read.
pub fn fn_008099c0(e: &mut Engine, _this: Ptr<BoundItemEffect>, target: u32) -> bool {
    cast(e, target, MAGIC_TARGET_TYPE, CHARACTER_TYPE) != 0
}

// Typed from 00809a00
/// `BoundItemEffect::GetSaveSize` (Xbox PDB): the base size (`00806da0`), 6 more with
/// save-game blocks, 1 and the displaced weapon's size (`004be5a0`), 1 per displaced item
/// slot and each item's size; the counted part is reported through `Error` when the
/// setting at `011de4e8` is set; then 5 more from save version 0x41 and 1 from 0x6b.
/// Returns `AX` (16-bit sums).
pub fn bound_item_effect_get_save_size(
    e: &mut Engine,
    this: Ptr<BoundItemEffect>,
    argument: u32,
) -> u16 {
    let base = e.call(BASE_SAVE_SIZE, &args![this, argument]).u16();
    let mut size = base;
    let start = size;
    if use_save_game_blocks(e) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(1);
    let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if change != 0 {
        let own = e.call(ITEM_CHANGE_SAVE_SIZE, &args![change]).u16();
        size = size.wrapping_add(own);
    }
    for index in 0..DISPLACED_ITEM_COUNT {
        size = size.wrapping_add(1);
        let change = e.mem.u32(displaced_item(this, index));
        if change != 0 {
            let own = e.call(ITEM_CHANGE_SAVE_SIZE, &args![change]).u16();
            size = size.wrapping_add(own);
        }
    }
    if size_reports_enabled(e) {
        let counted = u32::from(size).wrapping_sub(u32::from(start));
        report_save_size(
            e,
            COUNTED_SIZE_FORMATS,
            counted,
            BOUND_ITEM_EFFECT_FILE,
            0x29b,
        );
    }
    if save_version(e) >= 0x41 {
        size = size.wrapping_add(4);
        size = size.wrapping_add(1);
    }
    if save_version(e) >= 0x6b {
        size = size.wrapping_add(1);
    }
    size
}

// Typed from 00809bd0
/// `BoundItemEffect::SaveGame` (Xbox PDB): `AssociatedItemEffect::SaveGame`; with
/// save-game blocks the marker and a size to fill in; a presence byte and the displaced
/// weapon (`004be6f0`), the same for each displaced item slot; the appear time and
/// `bItemSummoned` (save version 0x41 or later) and `bSetupItem` (0x6b or later). The
/// bytes written are reported through `Error` with the setting at `011de4e8`, and the
/// block's size stored with blocks.
pub fn bound_item_effect_save_game(e: &mut Engine, this: Ptr<BoundItemEffect>, argument: u32) {
    e.call(ASSOCIATED_ITEM_EFFECT_SAVE_GAME, &args![this, argument]);
    e.with_stack(0x30, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x30 - offset;
        e.mem.set_u16(local(0x10), 0);
        let mut size_at = 0u32;
        let mut start = save_position(e);
        if size_reports_enabled(e) {
            start = save_position(e);
        }
        if use_save_game_blocks(e) {
            size_at = save_block_start(e, local(0x18), local(0x10));
        }
        let present = local(1);
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        e.mem.set_u8(present, u8::from(change != 0));
        save_bytes(e, present, 1);
        if e.mem.u8(present) != 0 {
            let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
            e.call(ITEM_CHANGE_SAVE, &args![change]);
        }
        for index in 0..DISPLACED_ITEM_COUNT {
            let change = e.mem.u32(displaced_item(this, index));
            e.mem.set_u8(present, u8::from(change != 0));
            save_bytes(e, present, 1);
            if e.mem.u8(present) != 0 {
                let change = e.mem.u32(displaced_item(this, index));
                e.call(ITEM_CHANGE_SAVE, &args![change]);
            }
        }
        if save_version(e) >= 0x41 {
            save_bytes(e, this.addr() + 0xa0, 4);
            save_bytes(e, this.addr() + 0xa4, 1);
        }
        if save_version(e) >= 0x6b {
            save_bytes(e, this.addr() + 0xa8, 1);
        }
        if size_reports_enabled(e) {
            let end = save_position(e);
            let written = end.wrapping_sub(start);
            report_save_size(
                e,
                WRITTEN_SIZE_FORMATS,
                written,
                BOUND_ITEM_EFFECT_FILE,
                0x2d1,
            );
        }
        if use_save_game_blocks(e) {
            save_block_finish(e, size_at, BOUND_ITEM_EFFECT_FILE, 0x2d1);
        }
    });
}

/// A new displaced item change for a load (`ItemChange_ov3` in a 12-byte block; null when
/// the allocation fails).
fn new_item_change(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    if block == 0 {
        0
    } else {
        e.call(ITEM_CHANGE_EMPTY_CONSTRUCTOR, &args![block]).u32()
    }
}

// Typed from 00809e60
/// `BoundItemEffect::LoadGame` (Xbox PDB): `AssociatedItemEffect::LoadGame`; with
/// save-game blocks the marker check and the block's size; the displaced weapon and items
/// (a presence byte, then a new `ItemChange` loaded by `ItemChange::LoadGame`; an item whose
/// form is null is deleted and its slot cleared); `bItemSummoned` set; the appear time and
/// `bItemSummoned` (save version 0x41 or later) and `bSetupItem` (0x6b or later); with
/// blocks the position is checked against the block's size.
pub fn bound_item_effect_load_game(e: &mut Engine, this: Ptr<BoundItemEffect>, argument: u32) {
    e.call(ASSOCIATED_ITEM_EFFECT_LOAD_GAME, &args![this, argument]);
    e.with_stack(0x30, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x30 - offset;
        e.mem.set_u16(local(0x18), 0);
        let mut start = 0u32;
        if use_save_game_blocks(e) {
            start = load_block_start(e, local(0x20), local(0x18), BOUND_ITEM_EFFECT_FILE, 0x2da);
        }
        let present = local(0xd);
        load_bytes(e, present, 1);
        if e.mem.u8(present) != 0 {
            let change = new_item_change(e);
            e.set(this, BoundItemEffect::pDisplacedWeapon, change);
            let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
            e.call(ITEM_CHANGE_LOAD_GAME, &args![change]);
        }
        for index in 0..DISPLACED_ITEM_COUNT {
            load_bytes(e, present, 1);
            if e.mem.u8(present) == 0 {
                continue;
            }
            let change = new_item_change(e);
            e.mem.set_u32(displaced_item(this, index), change);
            let change = e.mem.u32(displaced_item(this, index));
            e.call(ITEM_CHANGE_LOAD_GAME, &args![change]);
            let change = e.mem.u32(displaced_item(this, index));
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) == 0 {
                let change = e.mem.u32(displaced_item(this, index));
                if change != 0 {
                    e.call(DELETE, &args![change, 1u32]);
                }
                e.mem.set_u32(displaced_item(this, index), 0);
            }
        }
        e.set(this, BoundItemEffect::bItemSummoned, 1);
        if save_version(e) >= 0x41 {
            load_bytes(e, this.addr() + 0xa0, 4);
            load_bytes(e, this.addr() + 0xa4, 1);
        }
        if save_version(e) >= 0x6b {
            load_bytes(e, this.addr() + 0xa8, 1);
        }
        if use_save_game_blocks(e) {
            load_block_check(e, start, local(0x18), BOUND_ITEM_EFFECT_FILE, 0x302);
        }
    });
}

/// Before save version 0x61 the loaded displaced item change in `slot` is replaced by a
/// copy (`ItemChange_ov2`; the loaded one deleted).
fn replace_old_item_change(e: &mut Engine, slot: u32) {
    if save_version(e) >= 0x61 {
        return;
    }
    let change = e.mem.u32(slot);
    let copied = copy_item_change(e, change);
    let old = e.mem.u32(slot);
    if old != 0 {
        e.call(DELETE, &args![old, 1u32]);
    }
    e.mem.set_u32(slot, copied);
}

// Typed from 0080a2d0
/// `BoundItemEffect::InitLoadGame` (Xbox PDB): `AssociatedItemEffect::InitLoadGame`; for a
/// summoned item the cached models are queued again (the displaced weapon's when it is a
/// `TESObjectWEAP` with a model, setting `bWeaponCached`; each displaced item's biped model
/// for the target actor's sex, setting `bWornCached`). The displaced weapon and each
/// displaced item get their init (`004bed00`), are replaced by a copy before save version
/// 0x61, and are unequipped (`QueueUnEquipObject` with 1, 0, 0, 0, 1). For a summoned item
/// the actor holds none of (`GetObjectCount` 0) the associated item (as a `TESBoundObject`)
/// is added (slot +0x190 with 0, 1) and equipped (1, 0, 1, 0, 1).
pub fn bound_item_effect_init_load_game(e: &mut Engine, this: Ptr<BoundItemEffect>, argument: u32) {
    e.call(
        ASSOCIATED_ITEM_EFFECT_INIT_LOAD_GAME,
        &args![this, argument],
    );
    let actor = target_actor(e, this);
    if e.get(this, BoundItemEffect::bItemSummoned) != 0 {
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        if change != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
            let weapon = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_OBJECT_WEAP_TYPE);
            if weapon != 0 && has_model(e, weapon + 0x3c) {
                e.set(this, BoundItemEffect::bWeaponCached, 1);
                let model = model_of(e, weapon + 0x3c);
                let loader = model_loader(e);
                e.call(
                    MODEL_LOADER_QUEUE_MODEL,
                    &args![loader, model, 0u32, 0u32, 0u32, 1u32, 0u32, 0u32],
                );
            }
        }
        let sex = if actor == 0 { 0 } else { actor_sex(e, actor) };
        for index in 0..DISPLACED_ITEM_COUNT {
            let change = e.mem.u32(displaced_item(this, index));
            if change == 0
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change)) == 0
            {
                continue;
            }
            let change = e.mem.u32(displaced_item(this, index));
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
            let biped = cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE);
            if biped != 0 {
                e.set(this, BoundItemEffect::bWornCached, 1);
                let model = e
                    .call(TES_BIPED_MODEL_FORM_GET_BIPED_MODEL, &args![biped, sex])
                    .u32();
                queue_model(e, model);
            }
        }
    }
    let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
    if change != 0 {
        e.call(ITEM_CHANGE_INIT, &args![change]);
        replace_old_item_change(e, this.addr() + 0x4c);
        let change = e.get(this, BoundItemEffect::pDisplacedWeapon);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        e.call(
            ACTOR_QUEUE_UNEQUIP_OBJECT,
            &args![actor, form, 1u32, 0u32, 0u32, 0u32, 1u32],
        );
    }
    for index in 0..DISPLACED_ITEM_COUNT {
        let change = e.mem.u32(displaced_item(this, index));
        if change == 0 {
            continue;
        }
        e.call(ITEM_CHANGE_INIT, &args![change]);
        replace_old_item_change(e, displaced_item(this, index));
        let change = e.mem.u32(displaced_item(this, index));
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        e.call(
            ACTOR_QUEUE_UNEQUIP_OBJECT,
            &args![actor, form, 1u32, 0u32, 0u32, 0u32, 1u32],
        );
    }
    if e.get(this, BoundItemEffect::bItemSummoned) != 0 {
        let list = e.call(ACTOR_EXTRA_LIST, &args![actor]).u32();
        let changes = e
            .call(EXTRA_DATA_LIST_GET_CONTAINER_CHANGES, &args![list])
            .u32();
        let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
        let bound = cast(e, item, TES_FORM_TYPE, TES_BOUND_OBJECT_TYPE);
        if changes != 0
            && e.call(INVENTORY_CHANGES_GET_OBJECT_COUNT, &args![changes, bound])
                .u32()
                == 0
        {
            e.vcall(actor, 0x190, &args![bound, 0u32, 1u32]);
            e.call(
                ACTOR_QUEUE_EQUIP_OBJECT,
                &args![actor, bound, 1u32, 0u32, 1u32, 0u32, 1u32],
            );
        }
    }
}

// Typed from 0080a700
/// Unnamed (`bounditemeffect`; cdecl: actor, item change, effect; returns `AL`): hands a
/// displaced item to another bound item effect of the actor. Without an actor or an item
/// that is a `TESBipedModelForm` it answers false. Otherwise it walks the actor's effects
/// (slot 8 of its `MagicTarget` at +0x94) until an empty node; for another
/// `BoundItemEffect` whose associated item is a `TESObjectARMO`, the first biped slot both
/// fill where that effect has no displaced item gets a copy of the item change, and the
/// answer is true.
pub fn fn_0080a700(e: &mut Engine, actor: u32, change: u32, effect: u32) -> bool {
    let biped = if change == 0 {
        0
    } else {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        cast(e, form, TES_BOUND_OBJECT_TYPE, TES_BIPED_MODEL_FORM_TYPE)
    };
    if actor == 0 || biped == 0 {
        return false;
    }
    let target = if actor == 0 { 0 } else { actor + 0x94 };
    let mut node = e.vcall(target, 8, &[]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let other = e.mem.u32(slot);
        let bound = cast(e, other, ACTIVE_EFFECT_TYPE, BOUND_ITEM_EFFECT_TYPE);
        if bound != 0 && bound != effect {
            let item = e.call(ASSOCIATED_ITEM, &args![bound]).u32();
            let armor = cast(e, item, TES_FORM_TYPE, TES_OBJECT_ARMO_TYPE);
            if armor != 0 {
                for index in 0..DISPLACED_ITEM_COUNT {
                    if e.call(
                        TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT,
                        &args![biped, index, 0u32, 0u32],
                    )
                    .bool()
                        && e.call(
                            TES_BIPED_MODEL_FORM_FILLS_BIPED_SLOT,
                            &args![armor + 0x70, index, 0u32, 0u32],
                        )
                        .bool()
                        && e.mem.u32(displaced_item(Ptr::new(bound), index)) == 0
                    {
                        let copied = copy_item_change(e, change);
                        e.mem
                            .set_u32(displaced_item(Ptr::new(bound), index), copied);
                        return true;
                    }
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_7e10,
            fn_00807e10(Ptr<BoundItemEffect>, u32, u32, u32) -> u32
        ),
        entry!(
            0x0080_7eb0,
            bound_item_effect_scalar_deleting_destructor(Ptr<BoundItemEffect>, u32) -> u32
        ),
        entry!(0x0080_7ee0, fn_00807ee0(Ptr<BoundItemEffect>)),
        entry!(
            0x0080_82c0,
            bound_item_effect_copy(Ptr<BoundItemEffect>) -> u32
        ),
        entry!(0x0080_85f0, fn_008085f0(u32, u32, u32) -> u32),
        entry!(0x0080_8680, bound_item_effect_start(Ptr<BoundItemEffect>)),
        entry!(
            0x0080_8800,
            bound_item_effect_update(Ptr<BoundItemEffect>, u32)
        ),
        entry!(0x0080_8a30, fn_00808a30(Ptr<BoundItemEffect>)),
        entry!(0x0080_91a0, bound_item_effect_finish(Ptr<BoundItemEffect>)),
        entry!(0x0080_99c0, fn_008099c0(Ptr<BoundItemEffect>, u32) -> bool),
        entry!(
            0x0080_9a00,
            bound_item_effect_get_save_size(Ptr<BoundItemEffect>, u32) -> u16
        ),
        entry!(
            0x0080_9bd0,
            bound_item_effect_save_game(Ptr<BoundItemEffect>, u32)
        ),
        entry!(
            0x0080_9e60,
            bound_item_effect_load_game(Ptr<BoundItemEffect>, u32)
        ),
        entry!(
            0x0080_a2d0,
            bound_item_effect_init_load_game(Ptr<BoundItemEffect>, u32)
        ),
        entry!(0x0080_a700, fn_0080a700(u32, u32, u32) -> bool),
    ]
}
