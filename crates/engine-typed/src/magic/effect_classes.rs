//! The effect classes' constructors, allocation factories, shared destructors and forwarders of
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_0080*.rs` and `run_0082*`, native.
//!
//! Each constructor runs its base constructor by address, stores the class's vtable and then the
//! class's own fields; each factory allocates the class's block (`00401000`) and constructs it,
//! answering null when the allocation fails. The scalar deleting destructors run the shared
//! destructor body and free with `00401030` when bit 0 of the flags is set.
//!
//! **Threads.** These constructors run wherever an effect is made (the main thread's casting and
//! menus) and their fields are read by the AI threads: [`super::MAGIC`] is `Threads::Both`. **Floats.**
//! Only stores of constants and a `u16` sum here; no x87 step.

use engine_core::prelude::*;

/// The allocator `00401000` (`cdecl`, one word: the size) and the free `00401030`.
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// The base constructors the effect classes share: `0082ba60` (three words), `0080b560` (the
/// `CommandEffect` constructor, three words) and `0082ba60`'s sibling on `ActiveEffect`.
const BASE_CONSTRUCT: u32 = 0x0082_ba60;

/// A block of `size` bytes from `00401000`, constructed by `constructor` with the three words;
/// null when the allocation fails.
fn make_effect(
    e: &mut Engine,
    size: u32,
    constructor: u32,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    let block = e.call(ALLOCATE, &args![size]).u32();
    if block == 0 {
        return 0;
    }
    e.call(constructor, &args![block, caster, spell, effect])
        .u32()
}

/// A block of `size` bytes from `00401000`, constructed by `constructor` with four words beyond
/// `this` (the two `CureEffect` constructors); null when the allocation fails.
fn make_with_fourth(
    e: &mut Engine,
    size: u32,
    constructor: u32,
    caster: u32,
    spell: u32,
    effect: u32,
    fourth: u32,
) -> u32 {
    let block = e.call(ALLOCATE, &args![size]).u32();
    if block == 0 {
        return 0;
    }
    e.call(constructor, &args![block, caster, spell, effect, fourth])
        .u32()
}

/// A scalar deleting destructor: the destructor body `body`, then `00401030` when bit 0 of
/// `flags` is set.
fn delete_with(e: &mut Engine, this: Ptr, flags: u32, body: u32) -> Ptr {
    e.call(body, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00806c20
/// The `AssociatedItemEffect` constructor (`thiscall`, `RET 0xC`: caster, magic item, effect
/// item): the `ActiveEffect` base (`00803d30`), the vtable `0107951c`, and at +0x48 the word
/// +0x60 of the effect item's effect setting (`00825c00`, then `005f5f80`). Returns `this`.
pub fn associated_item_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_951c);
    let setting = e.call(0x0082_5c00, &args![effect]).u32();
    let item = e.call(0x005f_5f80, &args![setting]).u32();
    e.mem.set_u32(this.addr().wrapping_add(0x48), item);
    this
}

// Typed from 00806eb0
/// The `bhkCharacterListenerSpell` constructor (`thiscall`, `RET 8`): the base `00c741e0` with
/// the first word, the three vtables at +0, +0x3E0 and +0x410 (`010795e4`, `010795d4`,
/// `010795b8`) and the second word at +0x650. Returns `this`.
pub fn character_listener_spell_construct(
    e: &mut Engine,
    this: Ptr,
    base_argument: u32,
    owner: u32,
) -> Ptr {
    e.call(0x00c7_41e0, &args![this, base_argument]);
    let base = this.addr();
    e.mem.set_u32(base, 0x0107_95e4);
    e.mem.set_u32(base.wrapping_add(0x3e0), 0x0107_95d4);
    e.mem.set_u32(base.wrapping_add(0x410), 0x0107_95b8);
    e.mem.set_u32(base.wrapping_add(0x650), owner);
    this
}

// Typed from 0080a900
/// The `CalmEffect` constructor (`thiscall`, `RET 0xc`): the base `0082ba60` with the three
/// words, then the vtable `0107989c`. Returns `this`.
pub fn calm_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this, caster, spell, effect]);
    e.mem.set_u32(this.addr(), 0x0107_989c);
    this
}

// Typed from 0080ac70
/// A 0x4c-byte `CalmEffect` (`00401000`) constructed by `0080a900`; null when the allocation
/// fails.
pub fn calm_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x4c, 0x0080_a900, caster, spell, effect)
}

// Typed from 0080b370
/// The `CommandCreatureEffect` constructor (`thiscall`, `RET 0xc`): the `CommandEffect`
/// constructor `0080b560` with the three words, then the vtable `010799fc`. Returns `this`.
pub fn command_creature_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_b560,
        command_effect_construct(e, this, caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_99fc);
    this
}

// Typed from 0080b4e0
/// A 0x48-byte `CommandCreatureEffect` (`00401000`) constructed by `0080b370`; null when the
/// allocation fails.
pub fn command_creature_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x48, 0x0080_b370, caster, spell, effect)
}

// Typed from 0080b560
/// The `CommandEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect` constructor
/// `00803d30` with the three words, then the vtable `01079a9c`. Returns `this`.
pub fn command_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9a9c);
    this
}

// Typed from 0080ba90
/// The `CommandHumanoidEffect` constructor (`thiscall`, `RET 0xc`): the `CommandEffect`
/// constructor `0080b560` with the three words, then the vtable `01079b3c`. Returns `this`.
pub fn command_humanoid_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_b560,
        command_effect_construct(e, this, caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9b3c);
    this
}

// Typed from 0080bbf0
/// A 0x48-byte `CommandHumanoidEffect` (`00401000`) constructed by `0080ba90`; null when the
/// allocation fails.
pub fn command_humanoid_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x48, 0x0080_ba90, caster, spell, effect)
}

// Typed from 0080bc70
/// The `ConcussionEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect` constructor
/// `00803d30` with the three words, the vtable `01079bdc` and `fTimer` (+0x48) 0.0. Returns
/// `this`.
pub fn concussion_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9bdc);
    e.mem.set_f32(this.addr() + 0x48, 0.0);
    this
}

// Typed from 0080bff0
/// A 0x4c-byte `ConcussionEffect` (`00401000`) constructed by `0080bc70`; null when the
/// allocation fails.
pub fn concussion_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x4c, 0x0080_bc70, caster, spell, effect)
}

// Typed from 0080c070
/// A `CureEffect` constructor (`thiscall`, `RET 0x10`): the `ActiveEffect` constructor
/// `00803d30` with the first three words, the vtable `01079c8c`, `eSpellType` (+0x48) from the
/// fourth word and `eArchetypeID` (+0x4C) = -1. Returns `this`.
pub fn cure_effect_construct_spell_type(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
    spell_type: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9c8c);
    e.mem.set_u32(this.addr() + 0x48, spell_type);
    e.mem.set_u32(this.addr() + 0x4c, 0xffff_ffff);
    this
}

// Typed from 0080c0b0
/// A `CureEffect` constructor (`thiscall`, `RET 0x10`): the `ActiveEffect` constructor
/// `00803d30` with the first three words, the vtable `01079c8c`, `eSpellType` (+0x48) = 0 and
/// `eArchetypeID` (+0x4C) from the fourth word. Returns `this`.
pub fn cure_effect_construct_archetype(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
    archetype: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9c8c);
    e.mem.set_u32(this.addr() + 0x48, 0);
    e.mem.set_u32(this.addr() + 0x4c, archetype);
    this
}

// Typed from 0080c260
/// A 0x50-byte `CureEffect` through `0080c070` with spell type 1.
pub fn cure_effect_new_spell_type_1(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_with_fourth(e, 0x50, 0x0080_c070, caster, spell, effect, 1)
}

// Typed from 0080c2e0
/// A 0x50-byte `CureEffect` through `0080c0b0` with archetype 0x18.
pub fn cure_effect_new_archetype_18(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_with_fourth(e, 0x50, 0x0080_c0b0, caster, spell, effect, 0x18)
}

// Typed from 0080c360
/// A 0x50-byte `CureEffect` through `0080c070` with spell type 0xA.
pub fn cure_effect_new_spell_type_a(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_with_fourth(e, 0x50, 0x0080_c070, caster, spell, effect, 0xa)
}

// Typed from 0080c3e0
/// A 0x50-byte `CureEffect` through `0080c070` with spell type 5.
pub fn cure_effect_new_spell_type_5(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_with_fourth(e, 0x50, 0x0080_c070, caster, spell, effect, 5)
}

// Typed from 0080c490
/// A scalar deleting destructor shared by many effect vtables: the destructor body `00825740`,
/// then `00401030` when bit 0 of `flags` is set (`thiscall`, `RET 4`). Returns `this`.
pub fn shared_effect_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_with(e, this, flags, 0x0082_5740)
}

// Typed from 0080c890
/// The `DemoralizeEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect` constructor
/// `00803d30` with the three words, the vtable `01079ddc` and `bTurned` (+0x48) cleared.
/// Returns `this`.
pub fn demoralize_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9ddc);
    e.mem.set_u8(this.addr() + 0x48, 0);
    this
}

// Typed from 0080cc70
/// A 0x4c-byte `DemoralizeEffect` (`00401000`) constructed by `0080c890`; null when the
/// allocation fails.
pub fn demoralize_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x4c, 0x0080_c890, caster, spell, effect)
}

// Typed from 0080ccf0
/// The `GetSaveSize` slot (+0x10) of the `DemoralizeEffect` and `TurnUndeadEffect` vtables
/// (`thiscall`, `RET 4`): `ActiveEffect::GetSaveSize` (`00804f80` with the same word) plus 1,
/// as a 16-bit sum.
pub fn get_save_size_plus_1(e: &mut Engine, this: Ptr, buffer: u32) -> u16 {
    let base = e.call(0x0080_4f80, &args![this, buffer]).u16();
    base.wrapping_add(1)
}

// Typed from 0080cd30
/// The `DetectLifeEffect` constructor (`thiscall`, `RET 0xc`): the base `0082ba60` with the
/// three words, then the vtable `01079e7c`. Returns `this`.
pub fn detect_life_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this, caster, spell, effect]);
    e.mem.set_u32(this.addr(), 0x0107_9e7c);
    this
}

// Typed from 0080d120
/// A 0x4c-byte `DetectLifeEffect` (`00401000`) constructed by `0080cd30`; null when the
/// allocation fails.
pub fn detect_life_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x4c, 0x0080_cd30, caster, spell, effect)
}

// Typed from 0080d1a0
/// The `DisintegrateArmorEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect`
/// constructor `00803d30` with the three words, the vtable `01079f2c` and `pArmor` (+0x48)
/// cleared. Returns `this`.
pub fn disintegrate_armor_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9f2c);
    e.mem.set_u32(this.addr() + 0x48, 0);
    this
}

// Typed from 0080d430
/// A 0x4c-byte `DisintegrateArmorEffect` (`00401000`) constructed by `0080d1a0`; null when the
/// allocation fails.
pub fn disintegrate_armor_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x4c, 0x0080_d1a0, caster, spell, effect)
}

// Typed from 0080d6e0
/// A scalar deleting destructor (in the vtables `0107951c`, `01079a9c`, `01079bdc`): the
/// destructor body `0080d930`, then `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn shared_effect_delete_second(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_with(e, this, flags, 0x0080_d930)
}

// Typed from 0080d6b0
/// The `DisintegrateWeaponEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect`
/// constructor `00803d30` with the three words, then the vtable `01079ffc`. Returns `this`.
pub fn disintegrate_weapon_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_9ffc);
    this
}

// Typed from 0080d930
/// A forwarder: hands `this` to `00803ed0`, the `ActiveEffect` destructor body.
pub fn active_effect_destruct_forward(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0080_3ed0,
        super::active_effect_base::destruct(e, this.cast())
    );
}

// Typed from 0080d880
/// A 0x48-byte `DisintegrateWeaponEffect` (`00401000`) constructed by `0080d6b0`; null when
/// the allocation fails.
pub fn disintegrate_weapon_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x48, 0x0080_d6b0, caster, spell, effect)
}

// Typed from 0080d900
/// The `DispelEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect` constructor
/// `00803d30` with the three words, then the vtable `0107a0cc`. Returns `this`.
pub fn dispel_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_a0cc);
    this
}

// Typed from 0080db30
/// A 0x48-byte `DispelEffect` (`00401000`) constructed by `0080d900`; null when the allocation
/// fails.
pub fn dispel_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x48, 0x0080_d900, caster, spell, effect)
}

// Typed from 0080f2b0
/// The `GetSaveSize` slot (+0x10) of the `LimbConditionEffect` and `ValueAndConditionsEffect`
/// vtables (`thiscall`, `RET 4`): `ValueModifierEffect::GetSaveSize` (`00802d90` with the same
/// word) plus 4, as a 16-bit sum.
pub fn get_save_size_plus_4(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let base = e.call(0x0080_2d90, &args![this, argument]).u16();
    base.wrapping_add(4)
}

// Typed from 0080f390
/// The `LockEffect` constructor (`thiscall`, `RET 0xc`): the `ActiveEffect` constructor
/// `00803d30` with the three words, then the vtable `0107a4ac`. Returns `this`.
pub fn lock_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0080_3d30,
        super::active_effect_base::construct(e, this.cast(), caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), 0x0107_a4ac);
    this
}

// Typed from 0080f660
/// A 0x48-byte `LockEffect` (`00401000`) constructed by `0080f390`; null when the allocation
/// fails.
pub fn lock_effect_new(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    make_effect(e, 0x48, 0x0080_f390, caster, spell, effect)
}

// Typed from 00825740
/// A forwarder: hands `this` to `0080d930`, itself a forwarder to the `ActiveEffect`
/// destructor body `00803ed0`.
pub fn active_effect_destruct_forward_second(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0080_d930,
        active_effect_destruct_forward(e, this)
    );
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_6c20, associated_item_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_6eb0, character_listener_spell_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0080_a900, calm_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_ac70, calm_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_b370, command_creature_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_b4e0, command_creature_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_b560, command_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_ba90, command_humanoid_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_bbf0, command_humanoid_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_bc70, concussion_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_bff0, concussion_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_c070, cure_effect_construct_spell_type(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0080_c0b0, cure_effect_construct_archetype(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0080_c260, cure_effect_new_spell_type_1(u32, u32, u32) -> u32),
        entry!(0x0080_c2e0, cure_effect_new_archetype_18(u32, u32, u32) -> u32),
        entry!(0x0080_c360, cure_effect_new_spell_type_a(u32, u32, u32) -> u32),
        entry!(0x0080_c3e0, cure_effect_new_spell_type_5(u32, u32, u32) -> u32),
        entry!(0x0080_c490, shared_effect_delete(Ptr, u32) -> Ptr),
        entry!(0x0080_c890, demoralize_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_cc70, demoralize_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_ccf0, get_save_size_plus_1(Ptr, u32) -> u16),
        entry!(0x0080_cd30, detect_life_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_d120, detect_life_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_d1a0, disintegrate_armor_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_d430, disintegrate_armor_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_d6e0, shared_effect_delete_second(Ptr, u32) -> Ptr),
        entry!(0x0080_d6b0, disintegrate_weapon_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_d930, active_effect_destruct_forward(Ptr)),
        entry!(0x0080_d880, disintegrate_weapon_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_d900, dispel_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_db30, dispel_effect_new(u32, u32, u32) -> u32),
        entry!(0x0080_f2b0, get_save_size_plus_4(Ptr, u32) -> u16),
        entry!(0x0080_f390, lock_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_f660, lock_effect_new(u32, u32, u32) -> u32),
        entry!(0x0082_5740, active_effect_destruct_forward_second(Ptr)),
    ]
}
