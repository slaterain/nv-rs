//! `AssociatedItemEffect` (the Xbox PDB unit `fallout shared/magic/associateditemeffect`,
//! translated in `associateditemeffect.rs`), native: an active effect that carries an associated
//! item, with its copy, the copy of its data, and its save, load and load-init of the item.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ActiveEffect` base methods
//! stay by address.
//!
//! **Floats.** None.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `AssociatedItemEffect` (Xbox PDB): an `ActiveEffect` (0x48 bytes) with the associated
    /// item; 0x4c bytes (the PC `Copy` allocates 0x4c).
    pub struct AssociatedItemEffect / AssociatedItemEffectImage: 0x4c {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        0x08 pSpell: u32,
        0x0c pEffect: u32,
        0x10 padding_10: [u8; 0x18],
        0x28 pCaster: u32,
        0x2c padding_2c: [u8; 0x1c],
        0x48 pAssociatedItem: u32,
    }
}

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00806c20` (thiscall on a new 0x4c-byte block: caster, spell, effect item; unnamed):
/// the `AssociatedItemEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_6c20;
/// `ActiveEffect::CopyData` (`00804090`, thiscall: the target effect).
const ACTIVE_EFFECT_COPY_DATA: u32 = 0x0080_4090;
/// `ActiveEffect::SaveGame` (`008050d0`, thiscall: one word).
const ACTIVE_EFFECT_SAVE_GAME: u32 = 0x0080_50d0;
/// `ActiveEffect::LoadGame` (`00805330`, thiscall: one word).
const ACTIVE_EFFECT_LOAD_GAME: u32 = 0x0080_5330;
/// `ActiveEffect::InitLoadGame` (`00805670`, thiscall: one word).
const ACTIVE_EFFECT_INIT_LOAD_GAME: u32 = 0x0080_5670;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `ActiveEffect`'s RTTI type descriptor (`.?AVActiveEffect@@`).
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
/// `AssociatedItemEffect`'s RTTI type descriptor (`.?AVAssociatedItemEffect@@`).
const ASSOCIATED_ITEM_EFFECT_TYPE: u32 = 0x011a_0d60;
/// The `TESSaveLoadGame` pointer (`011de45c`).
const SAVE_LOAD_GAME_POINTER: u32 = 0x011d_e45c;
/// `TESSaveLoadGame::SaveNumericID` (`00857a10`, address, size).
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
/// `TESSaveLoadGame::LoadNumericID` (`00857aa0`, address, size).
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
/// `004839c0` (cdecl, one word: a form id; returns the form).
const LOOKUP_FORM: u32 = 0x0048_39c0;

// Typed from 00806ca0
/// `AssociatedItemEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `00806c20` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn associated_item_effect_copy(e: &mut Engine, this: Ptr<AssociatedItemEffect>) -> u32 {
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

// Typed from 00806d50
/// `AssociatedItemEffect::CopyData` (Xbox PDB): `ActiveEffect::CopyData`, then, when
/// `target` is an `AssociatedItemEffect` (`__RTDynamicCast` from `ActiveEffect`), the
/// associated item.
pub fn associated_item_effect_copy_data(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    target: u32,
) {
    e.call(ACTIVE_EFFECT_COPY_DATA, &args![this, target]);
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                target,
                0u32,
                ACTIVE_EFFECT_TYPE,
                ASSOCIATED_ITEM_EFFECT_TYPE,
                0u32
            ],
        )
        .u32();
    if cast != 0 {
        let item = e.get(this, AssociatedItemEffect::pAssociatedItem);
        e.mem.set_u32(cast + 0x48, item);
    }
}

// Typed from 00806de0
/// `AssociatedItemEffect::SaveGame` (Xbox PDB): `ActiveEffect::SaveGame`, then the item's
/// `0084e3a0` word (0 without an item) through `SaveNumericID`.
pub fn associated_item_effect_save_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    e.call(ACTIVE_EFFECT_SAVE_GAME, &args![this, argument]);
    e.with_stack(4, |e, id| {
        let item = e.get(this, AssociatedItemEffect::pAssociatedItem);
        let value = if item == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
        };
        e.mem.set_u32(id.addr(), value);
        let game = e.global::<u32>(SAVE_LOAD_GAME_POINTER);
        e.call(SAVE_NUMERIC_ID, &args![game, id, 4u32]);
    });
}

// Typed from 00806e30
/// `AssociatedItemEffect::LoadGame` (Xbox PDB): `ActiveEffect::LoadGame`, then the item's
/// id (`LoadNumericID`) into the associated item.
pub fn associated_item_effect_load_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    e.call(ACTIVE_EFFECT_LOAD_GAME, &args![this, argument]);
    e.with_stack(4, |e, id| {
        let game = e.global::<u32>(SAVE_LOAD_GAME_POINTER);
        e.call(LOAD_NUMERIC_ID, &args![game, id, 4u32]);
        let value = e.mem.u32(id.addr());
        e.set(this, AssociatedItemEffect::pAssociatedItem, value);
    });
}

// Typed from 00806e70
/// `AssociatedItemEffect::InitLoadGame` (Xbox PDB): `ActiveEffect::InitLoadGame`, then a
/// set item id becomes its form (`004839c0`).
pub fn associated_item_effect_init_load_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    e.call(ACTIVE_EFFECT_INIT_LOAD_GAME, &args![this, argument]);
    let id = e.get(this, AssociatedItemEffect::pAssociatedItem);
    if id != 0 {
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        e.set(this, AssociatedItemEffect::pAssociatedItem, form);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_6ca0,
            associated_item_effect_copy(Ptr<AssociatedItemEffect>) -> u32
        ),
        entry!(
            0x0080_6d50,
            associated_item_effect_copy_data(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6de0,
            associated_item_effect_save_game(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6e30,
            associated_item_effect_load_game(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6e70,
            associated_item_effect_init_load_game(Ptr<AssociatedItemEffect>, u32)
        ),
    ]
}
