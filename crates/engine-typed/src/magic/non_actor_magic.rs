//! The non-actor magic caster and target (the Xbox PDB unit `run_00825a10`, translated in
//! `run_00825a10.rs`): `NonActorMagicCaster` (a `BSExtraData` type 0x32 with a `MagicCaster`
//! base at +0xC) and `NonActorMagicTarget` (type 0x33 with a `MagicTarget` base at +0xC), their
//! constructors and destructors, and the caster's removal from everything that holds it.
//!
//! **Native.** The bases' constructors and destructors are calls by address; the lists the
//! caster is dropped from are walked as the translation walks them, with the entries' virtual
//! calls through their slots. No floats.

use super::FAMILY;
use engine_core::prelude::*;

/// `NonActorMagicCaster` (Xbox PDB, 0x24 bytes): a `BSExtraData` (type 0x32) with a
/// `MagicCaster` base at +0xC; `pCurrentSpell` +0x18, `pDesiredTarget` +0x1C,
/// `pCasterObject` +0x20 (the PC code uses the same offsets).
const NON_ACTOR_MAGIC_CASTER_VTABLE: u32 = 0x0107_be80;
const NON_ACTOR_MAGIC_CASTER_CASTER_VTABLE: u32 = 0x0107_be2c;
const MAGIC_CASTER_BASE: u32 = 0xc;
const CURRENT_SPELL: u32 = 0x18;
const DESIRED_TARGET: u32 = 0x1c;
const CASTER_OBJECT: u32 = 0x20;

/// `NonActorMagicTarget` (Xbox PDB, 0x28 bytes): a `BSExtraData` (type 0x33) with a
/// `MagicTarget` base at +0xC, `pTargetObject` +0x1C and `lActiveEffectList` +0x20.
const NON_ACTOR_MAGIC_TARGET_VTABLE: u32 = 0x0107_becc;
const NON_ACTOR_MAGIC_TARGET_TARGET_VTABLE: u32 = 0x0107_be98;
const MAGIC_TARGET_BASE: u32 = 0xc;
const TARGET_OBJECT: u32 = 0x1c;
const ACTIVE_EFFECT_LIST: u32 = 0x20;

/// The allocator's free (`00401030`, cdecl: block).
const FREE: u32 = 0x0040_1030;
/// The `BSExtraData` constructor (`0040ec80`, thiscall: data, type) and destructor (`0040ecb0`).
const EXTRA_DATA_CONSTRUCT: u32 = 0x0040_ec80;
const EXTRA_DATA_DESTROY: u32 = 0x0040_ecb0;
/// The `MagicCaster` constructor (`00815300`) and destructor (`008153b0`), thiscall.
const MAGIC_CASTER_CONSTRUCT: u32 = 0x0081_5300;
const MAGIC_CASTER_DESTROY: u32 = 0x0081_53b0;
/// The `MagicTarget` constructor (`00822a40`) and destructor body (`00822a80`), thiscall.
const MAGIC_TARGET_CONSTRUCT: u32 = 0x0082_2a40;
const MAGIC_TARGET_DESTROY: u32 = 0x0082_2a80;
/// The effect list's constructor (`0096a2d0`) and destructor body (`0046ffb0`), thiscall.
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTROY: u32 = 0x0046_ffb0;

/// `004226e0` (thiscall on the object at `011c3f2c`): a flag the destructor checks.
const DESTRUCTOR_FLAG_CHECK: u32 = 0x0042_26e0;
const DESTRUCTOR_FLAG_OBJECT: u32 = 0x011c_3f2c;
/// `TESObjectREFR::CleanUpTraps` (engine map, thiscall).
const REFERENCE_CLEAN_UP_TRAPS: u32 = 0x0057_6760;
/// `00717e50` (thiscall on `011e0e80`): the object whose lists are walked.
const LISTS_OBJECT: u32 = 0x0071_7e50;
const LISTS_OWNER: u32 = 0x011e_0e80;
/// The list helpers (thiscall: lists, list / lists, index): count, first index, entry.
const LIST_COUNT: u32 = 0x005b_e5c0;
const LIST_FIRST_INDEX: u32 = 0x005d_e0f0;
const LIST_ENTRY: u32 = 0x0096_8670;
/// `008c4f10` (thiscall: actor, caster): drops the caster from an actor.
const ACTOR_DROP_CASTER: u32 = 0x008c_4f10;
/// `__RTDynamicCast` (cdecl: object, offset, source type, target type, is reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `MobileObject` and `MagicProjectile`.
const MOBILE_OBJECT_TYPE: u32 = 0x0118_4920;
const MAGIC_PROJECTILE_TYPE: u32 = 0x011a_0e88;
/// The player (`PlayerCharacter *`).
const PLAYER: u32 = 0x011d_ea3c;

/// The entry's vtable slots: is an actor (+0x100), is a magic projectile (+0x224), and the magic
/// projectile's drop of the caster (+0x314).
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_IS_MAGIC_PROJECTILE: u32 = 0x224;
const PROJECTILE_SLOT_DROP_CASTER: u32 = 0x314;

/// The `MagicCaster` base of `this` (+0xC), 0 for a null `this`.
fn caster_base(this: Ptr) -> u32 {
    if this.addr() != 0 {
        this.addr() + MAGIC_CASTER_BASE
    } else {
        0
    }
}

/// One entry of the dropping loops: an actor entry drops the caster through `008c4f10`, a magic
/// projectile entry (a dynamic cast from `MobileObject`) through its vtable +0x314.
fn drop_from_entry(e: &mut Engine, this: Ptr, lists: u32, index: u32) {
    let entry = e.call(LIST_ENTRY, &args![lists, index]).u32();
    let actor = if entry != 0 && e.vcall(entry, SLOT_IS_ACTOR, &args![]).bool() {
        entry
    } else {
        0
    };
    let projectile = if entry != 0 && e.vcall(entry, SLOT_IS_MAGIC_PROJECTILE, &args![]).bool() {
        e.call(
            DYNAMIC_CAST,
            &args![entry, 0u32, MOBILE_OBJECT_TYPE, MAGIC_PROJECTILE_TYPE, 0u32],
        )
        .u32()
    } else {
        0
    };
    if actor != 0 {
        e.call(ACTOR_DROP_CASTER, &args![actor, caster_base(this)]);
    } else if projectile != 0 {
        e.vcall(
            projectile,
            PROJECTILE_SLOT_DROP_CASTER,
            &args![caster_base(this)],
        );
    }
}

/// The part of the `NonActorMagicTarget` constructors before the target object.
fn construct_non_actor_magic_target(e: &mut Engine, base: u32) {
    e.call(EXTRA_DATA_CONSTRUCT, &args![base, 0x33u32]);
    e.call(MAGIC_TARGET_CONSTRUCT, &args![base + MAGIC_TARGET_BASE]);
    e.mem.set_u32(base, NON_ACTOR_MAGIC_TARGET_VTABLE);
    e.mem.set_u32(
        base + MAGIC_TARGET_BASE,
        NON_ACTOR_MAGIC_TARGET_TARGET_VTABLE,
    );
    e.call(LIST_CONSTRUCT, &args![base + ACTIVE_EFFECT_LIST]);
}

// Typed from 00825a10
/// The `NonActorMagicCaster` default constructor (by the vtables it sets; unnamed in the
/// engine map; `thiscall`, plain `RET`): the `BSExtraData` base with type 0x32, the
/// `MagicCaster` base (+0xC), both vtables, then `pCasterObject`, `pCurrentSpell` and
/// `pDesiredTarget` cleared. Returns `this`.
pub fn non_actor_magic_caster_default(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(EXTRA_DATA_CONSTRUCT, &args![base, 0x32u32]);
    e.call(MAGIC_CASTER_CONSTRUCT, &args![base + MAGIC_CASTER_BASE]);
    e.mem.set_u32(base, NON_ACTOR_MAGIC_CASTER_VTABLE);
    e.mem.set_u32(
        base + MAGIC_CASTER_BASE,
        NON_ACTOR_MAGIC_CASTER_CASTER_VTABLE,
    );
    e.mem.set_u32(base + CASTER_OBJECT, 0);
    e.mem.set_u32(base + CURRENT_SPELL, 0);
    e.mem.set_u32(base + DESIRED_TARGET, 0);
    this
}

// Typed from 00825ad0
/// `NonActorMagicCaster::NonActorMagicCaster` (by the vtables it sets; unnamed in the engine
/// map), thiscall `(caster object)`: constructs the `BSExtraData` base with type 0x32 and the
/// `MagicCaster` base (+0xC), sets both vtables, keeps the caster object (`pCasterObject`) and
/// clears `pCurrentSpell` and `pDesiredTarget`. Answers `this`.
pub fn non_actor_magic_caster_construct(e: &mut Engine, this: Ptr, caster_object: u32) -> Ptr {
    let base = this.addr();
    e.call(EXTRA_DATA_CONSTRUCT, &args![base, 0x32u32]);
    e.call(MAGIC_CASTER_CONSTRUCT, &args![base + MAGIC_CASTER_BASE]);
    e.mem.set_u32(base, NON_ACTOR_MAGIC_CASTER_VTABLE);
    e.mem.set_u32(
        base + MAGIC_CASTER_BASE,
        NON_ACTOR_MAGIC_CASTER_CASTER_VTABLE,
    );
    e.mem.set_u32(base + CASTER_OBJECT, caster_object);
    e.mem.set_u32(base + CURRENT_SPELL, 0);
    e.mem.set_u32(base + DESIRED_TARGET, 0);
    this
}

// Typed from 00825b60
/// `NonActorMagicCaster::~NonActorMagicCaster` (by the vtables it sets; unnamed in the engine
/// map): sets both vtables; unless the object at `011c3f2c` answers true (`004226e0`), cleans up
/// the caster object's traps (when there is one) and drops this caster from everything that
/// holds it (`00825c20`); then destroys the `MagicCaster` and `BSExtraData` bases.
pub fn non_actor_magic_caster_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NON_ACTOR_MAGIC_CASTER_VTABLE);
    e.mem.set_u32(
        base + MAGIC_CASTER_BASE,
        NON_ACTOR_MAGIC_CASTER_CASTER_VTABLE,
    );
    let owner: u32 = e.global(DESTRUCTOR_FLAG_OBJECT);
    if !e.call(DESTRUCTOR_FLAG_CHECK, &args![owner]).bool() {
        let caster_object = e.mem.u32(base + CASTER_OBJECT);
        if caster_object != 0 {
            e.call(REFERENCE_CLEAN_UP_TRAPS, &args![caster_object]);
        }
        typed_call!(FAMILY, 0x0082_5c20, drop_caster_from_holders(e, this));
    }
    e.call(MAGIC_CASTER_DESTROY, &args![base + MAGIC_CASTER_BASE]);
    e.call(EXTRA_DATA_DESTROY, &args![base]);
}

// Typed from 00825c20
/// Drops this caster (its `MagicCaster` base, +0xC, or 0 for a null `this`) from everything that
/// may hold it (unnamed in the engine map): the entries of list 0 (from index 0) and list 1
/// (from the index `005de0f0` gives) of the object `00717e50` answers for `011e0e80`; then the
/// player, when there is one, through `008c4f10`.
pub fn drop_caster_from_holders(e: &mut Engine, this: Ptr) {
    let lists = e.call(LISTS_OBJECT, &args![LISTS_OWNER]).u32();
    let mut index = 0u32;
    while index < e.call(LIST_COUNT, &args![lists, 0u32]).u32() {
        drop_from_entry(e, this, lists, index);
        index = index.wrapping_add(1);
    }
    let mut index = e.call(LIST_FIRST_INDEX, &args![lists, 1u32]).u32();
    while index < e.call(LIST_COUNT, &args![lists, 1u32]).u32() {
        drop_from_entry(e, this, lists, index);
        index = index.wrapping_add(1);
    }
    let player: u32 = e.global(PLAYER);
    if player != 0 {
        let caster = caster_base(this);
        let player: u32 = e.global(PLAYER);
        e.call(ACTOR_DROP_CASTER, &args![player, caster]);
    }
}

// Typed from 00825aa0
/// `NonActorMagicCaster::_scalar_deleting_destructor_` (by the destructor it calls; unnamed in
/// the engine map): runs the destructor (`00825b60`) and, when bit 0 of the flags is set, frees
/// the object (`00401030`). Answers `this`.
pub fn non_actor_magic_caster_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_5b60, non_actor_magic_caster_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00825ea0
/// The `NonActorMagicTarget` default constructor (by the vtables it sets; unnamed in the engine
/// map; `thiscall`, plain `RET`): the `BSExtraData` base with type 0x33, the `MagicTarget`
/// base (+0xC, `00822a40`), both vtables, the effect list (+0x20, `0096a2d0`) and
/// `pTargetObject` cleared. Returns `this`.
pub fn non_actor_magic_target_default(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    construct_non_actor_magic_target(e, base);
    e.mem.set_u32(base + TARGET_OBJECT, 0);
    this
}

// Typed from 00825fd0
/// The `NonActorMagicTarget` constructor for a reference (by the vtables it sets; unnamed in
/// the engine map; `thiscall`, `RET 4`): as `00825ea0`, with `pTargetObject` the reference.
/// Returns `this`.
pub fn non_actor_magic_target_construct(e: &mut Engine, this: Ptr, reference: u32) -> Ptr {
    let base = this.addr();
    construct_non_actor_magic_target(e, base);
    e.mem.set_u32(base + TARGET_OBJECT, reference);
    this
}

// Typed from 00825f60
/// The `NonActorMagicTarget` destructor (unnamed in the engine map; `thiscall`): destroys the
/// effect list (+0x20), the `MagicTarget` base (+0xC) and the `BSExtraData` base. It stores no
/// vtable itself.
pub fn non_actor_magic_target_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(LIST_DESTROY, &args![base + ACTIVE_EFFECT_LIST]);
    e.call(MAGIC_TARGET_DESTROY, &args![base + MAGIC_TARGET_BASE]);
    e.call(EXTRA_DATA_DESTROY, &args![base]);
}

// Typed from 00825f30
/// The `NonActorMagicTarget` scalar deleting destructor (by the destructor it calls;
/// `thiscall`, `RET 4`): the destructor `00825f60`, then the free `00401030` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn non_actor_magic_target_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_5f60, non_actor_magic_target_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_5a10, non_actor_magic_caster_default(Ptr) -> Ptr),
        entry!(0x0082_5ad0, non_actor_magic_caster_construct(Ptr, u32) -> Ptr),
        entry!(0x0082_5b60, non_actor_magic_caster_destroy(Ptr)),
        entry!(0x0082_5c20, drop_caster_from_holders(Ptr)),
        entry!(0x0082_5aa0, non_actor_magic_caster_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_5ea0, non_actor_magic_target_default(Ptr) -> Ptr),
        entry!(0x0082_5fd0, non_actor_magic_target_construct(Ptr, u32) -> Ptr),
        entry!(0x0082_5f60, non_actor_magic_target_destroy(Ptr)),
        entry!(0x0082_5f30, non_actor_magic_target_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
