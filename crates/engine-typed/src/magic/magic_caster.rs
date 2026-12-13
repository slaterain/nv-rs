//! `MagicCaster` (the Xbox PDB unit `fallout/magic/magiccaster`, translated in `magiccaster.rs`),
//! native: the casting side of actors and non-actor casters. Its destructor body, the caster's
//! actor, the cast entries (ability, spell, addiction, radiation, immediate, disease, worn
//! enchantment), the release and interrupt of a cast, the target-self and active-effect
//! creations, the form id and numeric-id lookups, the cast check, and the small helpers they
//! share (the state setter, the magic-target apply, the rigid body's impulse).
//!
//! **Native.** Calls into this family go through `typed_call!`; the caster's vtable slots and the
//! other units' functions stay by address.
//!
//! **Floats.** The cast entries and the release pass `f32`s through, each step computed at the
//! running thread's precision with engine-core's x87 helpers and stored as a float where the exe
//! stores one.

use super::magic_caster_targets;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `MagicCaster`'s vtable (RTTI `.?AVMagicCaster@@`).
const MAGIC_CASTER_VTABLE: u32 = 0x0107_ac5c;
/// The `MagicLight` deleting destructor (`0080fcc0`, `this`; 1).
const MAGIC_LIGHT_DELETE: u32 = 0x0080_fcc0;
/// `__RTDynamicCast` (cdecl: object, 0, source type, target type, 0).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors.
const TYPE_MAGIC_CASTER: u32 = 0x011a_1224;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_NON_ACTOR_MAGIC_CASTER: u32 = 0x0118_4638;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `EffectArchetypes::Activate` (cdecl: caster, magic item, effect item, source).
const EFFECT_ARCHETYPES_ACTIVATE: u32 = 0x0040_3ab0;
/// `hkpEntity::activate` (Xbox PDB name of `00c9c1d0`) and the getter of the entity's motion
/// (`009d9f40`).
const HKP_ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const HKP_ENTITY_MOTION: u32 = 0x009d_9f40;
/// `MagicItem::GetAVEffect` (`this`; 0): the effect setting of the item's actor-value effect.
const GET_AV_EFFECT: u32 = 0x0040_a300;
/// The size of the effect setting's model (`0048cee0`, `ECX` = its `TESModel` at +0x18).
const MODEL_SIZE: u32 = 0x0048_cee0;
/// `ModelLoader::ReleaseModel` (`ECX` = the loader; model, 0, 1).
const MODEL_LOADER_RELEASE: u32 = 0x0044_5300;
/// The `ModelLoader*` global.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The magic node's count (`00453470`) and its stop (`004def90`), `ECX` = the node.
const MAGIC_NODE_COUNT: u32 = 0x0045_3470;
const MAGIC_NODE_STOP: u32 = 0x004d_ef90;
/// `"Cannot Cast"` (the state's unused second word).
const TEXT_CANNOT_CAST: u32 = 0x0107_acf0;
/// `004062a0` (`thiscall`, `ECX` = the spell's effect list at +0xC): a `bool` that refuses
/// the cast.
const SPELL_DISABLED: u32 = 0x0040_62a0;
/// `"CAST: Spell is disabled"`, `"CAST: Already Casting Spell"`, `"Release Cast"` (state
/// descriptions, unread by the setter).
const TEXT_SPELL_DISABLED: u32 = 0x0107_acc8;
const TEXT_ALREADY_CASTING: u32 = 0x0107_acac;
const TEXT_RELEASE_CAST: u32 = 0x0107_ace0;
/// `00408da0` (`thiscall`, `ECX` = +0x30 of an object): a word; `00511840` (`thiscall`): a
/// sound form; `00933010` (`thiscall`, `RET 0x10`): plays a sound on the actor into a handle;
/// the handle's destructor `00483710`.
const OBJECT_SOUND_TEST: u32 = 0x0040_8da0;
const OBJECT_SOUND: u32 = 0x0051_1840;
const ACTOR_PLAY_SOUND: u32 = 0x0093_3010;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// The spell's name into a string (`0040bef0`, `RET 8`), and the string's destructor
/// (`004037d0`).
const SPELL_NAME: u32 = 0x0040_bef0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `007052f0` (`cdecl`, six words): shows a message (the text, 0, 0, 0, a `float`, 0) and the
/// `float` (`2.0`, `010162c0`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_TIME: u32 = 0x0101_62c0;
/// `MagicLight::Fade` (`0081c470`, `RET 8`) and the `0.75` it gets on a release (`01016264`).
const MAGIC_LIGHT_FADE: u32 = 0x0081_c470;
const RELEASE_FADE: u32 = 0x0101_6264;
/// `004839c0` (`cdecl`): the form of an id.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `00405f30` (`thiscall`, `ECX` = an effect list): whether it has a target effect.
const HAS_TARGET_EFFECT: u32 = 0x0040_5f30;

/// `__RTDynamicCast` of `object` from `from` to `to`.
fn rtti_cast(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(RT_DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

// Typed from 00815380
/// `MagicCaster::StartCast` (Xbox PDB): [`magic_caster_release_cast`] with 0.
pub fn magic_caster_start_cast(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0081_5870, magic_caster_release_cast(e, this, 0));
}

// Typed from 008153a0
/// Unnamed in the engine map (`thiscall`, `RET 8`, both words unread): `1.0` in `ST0`.
pub fn fn_008153a0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> f64 {
    1.0
}

// Typed from 008153b0
/// `MagicCaster`'s destructor body: puts back its vtable (`0107ac5c`),
/// deletes the `pLight` (+4) when there is one (`0080fcc0` with 1) and
/// clears it.
pub fn fn_008153b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAGIC_CASTER_VTABLE);
    let light = e.mem.u32(this.addr().wrapping_add(4));
    // The exe tests the word, then its copy.
    let object = light;
    if light != 0 && object != 0 {
        e.call(MAGIC_LIGHT_DELETE, &args![object, 1u32]);
    }
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
}

// Typed from 00815410
/// `MagicCaster::GetCasterAsActor` (Xbox PDB): when the caster's stats
/// object (slot +0x2C) answers true to its slot +0x100 (the actor test),
/// the `Actor` the caster is part of (`this - 0x88`, null for a null
/// `this`); otherwise null.
pub fn magic_caster_get_caster_as_actor(e: &mut Engine, this: Ptr) -> Ptr {
    let stats = e.vcall(this.addr(), 0x2c, &[]).u32();
    if stats != 0 && e.vcall(stats, 0x100, &[]).bool() {
        if this.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(this.addr().wrapping_sub(0x88))
        }
    } else {
        Ptr::NULL
    }
}

/// [`magic_caster_get_caster_as_actor`]'s address as a word: the actor a caster is part of.
pub(super) fn actor_of(e: &mut Engine, this: Ptr) -> u32 {
    let actor = typed_call!(
        FAMILY,
        0x0081_5410,
        magic_caster_get_caster_as_actor(e, this)
    );
    actor.addr()
}

// Typed from 00815480
/// `MagicCaster::CastSpell` (Xbox PDB; `thiscall`, `RET 0xC`: spell, target, flag). A
/// disabled spell (`004062a0`) sets state 5 and fails. By the spell's type (slot +0x18): 1
/// goes to slot +0x10 (the `SpellItem` cast, the target, the flag), 4 to slot 0 and 0xA to
/// slot +4 (the cast and the flag); others fail with state 6 while a spell is current, or
/// become the current spell (slot +0x40) with the target as desired target (slot +0x48)
/// and start: slot +0x1C for a target effect with a target, slot +0x20 otherwise.
pub fn magic_caster_cast_spell(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    target: u32,
    flag: u8,
) -> bool {
    let base = this.addr();
    if e.call(SPELL_DISABLED, &args![spell.wrapping_add(0xc)])
        .bool()
    {
        typed_call!(
            FAMILY,
            0x0081_8af0,
            fn_00818af0(e, this, 5, TEXT_SPELL_DISABLED)
        );
        return false;
    }
    match e.vcall(spell, 0x18, &[]).u32() {
        1 => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 0x10, &args![cast, target, flag]);
            true
        }
        4 => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 0, &args![cast, flag]);
            true
        }
        0xa => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 4, &args![cast, flag]);
            true
        }
        _ => {
            if e.vcall(base, 0x34, &[]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_8af0,
                    fn_00818af0(e, this, 6, TEXT_ALREADY_CASTING)
                );
                return false;
            }
            e.vcall(base, 0x40, &args![spell]);
            e.vcall(base, 0x48, &args![target]);
            if e.call(HAS_TARGET_EFFECT, &args![spell.wrapping_add(0xc)])
                .bool()
                && target != 0
            {
                e.vcall(base, 0x1c, &[]);
            } else {
                e.vcall(base, 0x20, &[]);
            }
            true
        }
    }
}

// Typed from 00815600
/// `MagicCaster::CastAbility` (Xbox PDB): for a spell whose type (its
/// `MagicItem` part at +0x18, slot +0x18) is 4, makes it the current spell
/// (`SetCurrentSpell` with that part, or null) and runs `FindTargets(0.0,
/// 0, flag, 1.0, 0)`.
pub fn magic_caster_cast_ability(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 4 {
        let item = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0x18)
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 00815670
/// `MagicCaster::CastAddiction` (Xbox PDB; `thiscall`, `RET 8`): for a spell of type 0xA,
/// makes it the current spell and runs `FindTargets(0.0, 0, flag, 1.0, 0)`.
pub fn magic_caster_cast_addiction(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 0xa {
        let item = if spell != 0 {
            spell.wrapping_add(0x18)
        } else {
            0
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 008156e0
/// `MagicCaster::CastRadiation` (Xbox PDB; `thiscall`, `RET 8`): makes the spell the current
/// spell and runs `FindTargets(0.0, 0, flag, 1.0, 0)`.
pub fn magic_caster_cast_radiation(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    let item = if spell != 0 {
        spell.wrapping_add(0x18)
    } else {
        0
    };
    e.vcall(this.addr(), 0x40, &args![item]);
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
    );
}

// Typed from 00815740
/// `MagicCaster::CastSpellImmediate` (Xbox PDB): sets the desired target
/// when given (slot +0x48), the current spell (slot +0x40), and runs
/// `FindTargets(0.0, 0, flag, effectiveness, hostile_only)`.
pub fn magic_caster_cast_spell_immediate(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    flag: u8,
    target: u32,
    effectiveness: f32,
    hostile_only: u8,
) {
    if target != 0 {
        e.vcall(this.addr(), 0x48, &args![target]);
    }
    e.vcall(this.addr(), 0x40, &args![spell]);
    let effectiveness = f32::from_bits(x87_quiet_bits(effectiveness.to_bits()));
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(
            e,
            this,
            0.0,
            0,
            flag,
            effectiveness,
            hostile_only
        )
    );
}

// Typed from 008157a0
/// `MagicCaster::TransferDisease` (Xbox PDB): for a spell of type 1 and a
/// non-null `target`, makes it the current spell and runs `FindTargets(0.0,
/// 0, flag, 1.0, 0)` (`target` is only tested).
pub fn magic_caster_transfer_disease(e: &mut Engine, this: Ptr, spell: u32, target: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 1 && target != 0 {
        let item = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0x18)
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 00815820
/// `MagicCaster::CastWornEnchantment` (Xbox PDB): for a non-null
/// enchantment, makes it the current spell and runs `FindTargets(0.0,
/// source, flag, 1.0, 0)`.
pub fn magic_caster_cast_worn_enchantment(
    e: &mut Engine,
    this: Ptr,
    enchantment: u32,
    source: u32,
    flag: u8,
) {
    if enchantment == 0 {
        return;
    }
    e.vcall(this.addr(), 0x40, &args![enchantment]);
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(e, this, 0.0, source, flag, 1.0, 0)
    );
}

// Typed from 00815870
/// `MagicCaster::ReleaseCast` (Xbox PDB; `thiscall`, `RET 4`: the source). Without a
/// current spell, false. When `CheckCast` (slot +0x28 with the spell, a `float` and a word
/// it fills, 0) fails: (an object-sound branch the exe guards with a local it has just set
/// to null, translated as the exe has it), the spell's name into a local string, a message
/// for an actor caster whose slot +0x360 is true (ingredients only when their slot +4 says
/// so), state 7, `SpellCast(spell, 0)`, no current spell or desired target; false. Otherwise
/// state 3, `FindTargets(the float, source, 0, 1.0, 0)`, `SpellCast(spell, 1)`, the light
/// fades over `0.75`; true.
pub fn magic_caster_release_cast(e: &mut Engine, this: Ptr, source: u32) -> bool {
    let base = this.addr();
    if e.vcall(base, 0x34, &[]).u32() == 0 {
        return false;
    }
    e.with_stack(0x30, |e, locals| {
        let value = locals.addr();
        let word = value.wrapping_add(4);
        let name = value.wrapping_add(8);
        let handle = value.wrapping_add(0x10);
        e.mem.set_u32(value, 0.0f32.to_bits());
        let spell = e.vcall(base, 0x34, &[]).u32();
        let ingredient = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
        e.mem.set_u32(word, 0);
        let spell = e.vcall(base, 0x34, &[]).u32();
        if e.vcall(base, 0x28, &args![spell, value, word, 0u32]).bool() {
            typed_call!(
                FAMILY,
                0x0081_8af0,
                fn_00818af0(e, this, 3, TEXT_RELEASE_CAST)
            );
            let spell = e.vcall(base, 0x34, &[]).u32();
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(value)));
            typed_call!(
                FAMILY,
                0x0081_5d00,
                magic_caster_targets::magic_caster_find_targets(e, this, amount, source, 0, 1.0, 0)
            );
            e.vcall(base, 0x24, &args![spell, 1u32]);
            let light = e.mem.u32(base.wrapping_add(4));
            if light != 0 {
                let fade = x87_quiet_bits(e.mem.u32(RELEASE_FADE));
                e.call(MAGIC_LIGHT_FADE, &args![light, 0u32, fade]);
            }
            return true;
        }
        let actor = actor_of(e, this);
        let spell = e.vcall(base, 0x34, &[]).u32();
        let effect = e.call(GET_AV_EFFECT, &args![spell, 0u32]).u32();
        if actor != 0 && effect != 0 {
            let object = 0u32;
            if object != 0
                && e.call(OBJECT_SOUND_TEST, &args![object.wrapping_add(0x30)])
                    .u32()
                    != 0
                && ingredient == 0
            {
                let sound = e.call(OBJECT_SOUND, &args![object]).u32();
                e.call(
                    ACTOR_PLAY_SOUND,
                    &args![actor, handle, sound, 0u32, 0x4000_0102u32],
                );
                e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
            }
        }
        let count = e.mem.u32(word);
        let spell = e.vcall(base, 0x34, &[]).u32();
        e.call(SPELL_NAME, &args![spell, name, count]);
        if actor != 0
            && e.vcall(actor, 0x360, &[]).bool()
            && (ingredient == 0 || e.vcall(ingredient.wrapping_add(0x3c), 4, &[]).bool())
        {
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
            let time = x87_quiet_bits(e.mem.u32(MESSAGE_TIME));
            e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, time, 0u32]);
        }
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        typed_call!(FAMILY, 0x0081_8af0, fn_00818af0(e, this, 7, text));
        let spell = e.vcall(base, 0x34, &[]).u32();
        e.vcall(base, 0x24, &args![spell, 0u32]);
        e.vcall(base, 0x40, &args![0u32]);
        e.vcall(base, 0x48, &args![0u32]);
        e.call(STRING_DESTRUCT, &args![name]);
        false
    })
}

// Typed from 00815b00
/// `MagicCaster::InterruptCast` (Xbox PDB): for an actor caster, stops the
/// magic node when it has something (`00453470`, `004def90`) and deletes
/// the light; then, with a current spell, sets state 7 (`"Cannot Cast"`),
/// reports the cast (`SpellCast`, slot +0x24, with the spell and 0),
/// releases the spell's actor-value effect model when the node was stopped,
/// and clears the current spell and desired target.
pub fn magic_caster_interrupt_cast(e: &mut Engine, this: Ptr) {
    let actor = actor_of(e, this);
    let mut stopped = false;
    if actor != 0 {
        let caster = actor.wrapping_add(0x88);
        let node = e.vcall(caster, 0x30, &[]).u32();
        if node != 0 && e.call(MAGIC_NODE_COUNT, &args![node]).u32() != 0 {
            stopped = true;
            e.call(MAGIC_NODE_STOP, &args![node]);
        }
        let light = e.mem.u32(this.addr().wrapping_add(4));
        let object = light;
        if light != 0 && object != 0 {
            e.call(MAGIC_LIGHT_DELETE, &args![object, 1u32]);
        }
        e.mem.set_u32(this.addr().wrapping_add(4), 0);
    }
    if e.vcall(this.addr(), 0x34, &[]).u32() == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0081_8af0,
        fn_00818af0(e, this, 7, TEXT_CANNOT_CAST)
    );
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    e.vcall(this.addr(), 0x24, &args![spell, 0u32]);
    if stopped {
        let spell = e.vcall(this.addr(), 0x34, &[]).u32();
        let setting = e.call(GET_AV_EFFECT, &args![spell, 0u32]).u32();
        if setting != 0 && e.call(MODEL_SIZE, &args![setting.wrapping_add(0x18)]).u32() != 0 {
            let model = e.vcall(setting.wrapping_add(0x18), 0x14, &[]).u32();
            let loader = e.global::<u32>(MODEL_LOADER);
            e.call(MODEL_LOADER_RELEASE, &args![loader, model, 0u32, 1u32]);
        }
    }
    e.vcall(this.addr(), 0x40, &args![0u32]);
    e.vcall(this.addr(), 0x48, &args![0u32]);
}

// Typed from 00815c50
/// `MagicCaster::TargetSelf` (Xbox PDB): when the caster is also a
/// `MagicTarget` (`__RTDynamicCast`), applies `effect` to itself
/// (`00817940` with the current spell, `effect` and 0, the default point
/// passed along unread); false otherwise.
pub fn magic_caster_target_self(e: &mut Engine, this: Ptr, effect: u32) -> bool {
    let target = rtti_cast(e, this.addr(), TYPE_MAGIC_CASTER, TYPE_MAGIC_TARGET);
    if target == 0 {
        return false;
    }
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    let x = e.global::<u32>(DEFAULT_POINT);
    let y = e.global::<u32>(DEFAULT_POINT + 4);
    let z = e.global::<u32>(DEFAULT_POINT + 8);
    (typed_call!(
        FAMILY,
        0x0081_7940,
        fn_00817940(e, this, target, x, y, z, spell, effect, 0)
    ) & 0xff)
        != 0
}

// Typed from 00815cd0
/// `MagicCaster::CreateActiveEffect` (Xbox PDB): `EffectArchetypes::
/// Activate(this, item, effect, source)` (cdecl); `EAX` is its result.
pub fn magic_caster_create_active_effect(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    effect: u32,
    source: u32,
) -> u32 {
    e.call(
        EFFECT_ARCHETYPES_ACTIVATE,
        &args![this, item, effect, source],
    )
    .u32()
}

// Typed from 00817940
/// Applies `effect` to `target` (a `MagicTarget`): its virtual slot 0 with
/// the caster, `spell`, `effect` and `flag`. The point passed by value
/// (three words) is not read. `EAX` is the slot's result (its `AL` is the
/// callers' bool).
#[allow(clippy::too_many_arguments)]
pub fn fn_00817940(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    spell: u32,
    effect: u32,
    flag: u8,
) -> u32 {
    e.vcall(target, 0x0, &args![this, spell, effect, u32::from(flag)])
        .u32()
}

// Typed from 008182d0
/// `hkpRigidBody::applyLinearImpulse` (the engine map's name for this
/// body): activates the entity (`00c9c1d0`) and hands `impulse` to its
/// motion's virtual slot +0x4C (the motion from `009d9f40`).
pub fn hkp_rigid_body_apply_linear_impulse(e: &mut Engine, this: Ptr, impulse: u32) {
    e.call(HKP_ENTITY_ACTIVATE, &args![this]);
    let motion = e.call(HKP_ENTITY_MOTION, &args![this]).u32();
    e.vcall(motion, 0x4c, &args![impulse]);
}

// Typed from 00818af0
/// Sets the caster's state (`eState`, +8). Two words are taken (`RET 8`);
/// the second (callers pass a description string) is not read.
pub fn fn_00818af0(e: &mut Engine, this: Ptr, state: u32, _unused_2: u32) {
    e.mem.set_u32(this.addr().wrapping_add(8), state);
}

// Typed from 00818be0
/// `MagicCaster::GetMagicCasterFormID` (Xbox PDB): the form id (+0xC,
/// `0084e3a0`) of the actor caster, or of the reference a
/// `NonActorMagicCaster` holds (slot +0x2C of its part at +0xC); 0
/// otherwise.
pub fn magic_caster_get_magic_caster_form_id(e: &mut Engine, this: Ptr) -> u32 {
    let actor = actor_of(e, this);
    let non_actor = rtti_cast(
        e,
        this.addr(),
        TYPE_MAGIC_CASTER,
        TYPE_NON_ACTOR_MAGIC_CASTER,
    );
    if actor != 0 {
        return typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    }
    if non_actor != 0 && e.vcall(non_actor.wrapping_add(0xc), 0x2c, &[]).u32() != 0 {
        let reference = e.vcall(non_actor.wrapping_add(0xc), 0x2c, &[]).u32();
        return typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    }
    0
}

// Typed from 00818c60
/// `MagicCaster::GetMagicCasterByNumericID` (Xbox PDB; `cdecl`): the form of the id
/// (`004839c0`); when its slot +0xF0 answers true, its slot +0x198 (the caster); null
/// otherwise.
pub fn magic_caster_get_magic_caster_by_numeric_id(e: &mut Engine, id: u32) -> u32 {
    let form = e.call(LOOKUP_FORM, &args![id]).u32();
    if form != 0 && e.vcall(form, 0xf0, &[]).bool() {
        e.vcall(form, 0x198, &[]).u32()
    } else {
        0
    }
}

// Typed from 00818cb0
/// `MagicCaster::CheckCast` (Xbox PDB; `thiscall`, `RET 0x10`: the spell and a last word it
/// never reads, a `float` and a word to fill): stores `1.0` and 0 where given; true.
pub fn magic_caster_check_cast(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    value: u32,
    word: u32,
    _unused_4: u32,
) -> bool {
    if value != 0 {
        e.mem.set_u32(value, 1.0f32.to_bits());
    }
    if word != 0 {
        e.mem.set_u32(word, 0);
    }
    true
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_5380, magic_caster_start_cast(Ptr)),
        entry!(0x0081_53a0, fn_008153a0(Ptr, u32, u32) -> f64),
        entry!(0x0081_53b0, fn_008153b0(Ptr)),
        entry!(0x0081_5410, magic_caster_get_caster_as_actor(Ptr) -> Ptr),
        entry!(0x0081_5480, magic_caster_cast_spell(Ptr, u32, u32, u8) -> bool),
        entry!(0x0081_5600, magic_caster_cast_ability(Ptr, u32, u8)),
        entry!(0x0081_5670, magic_caster_cast_addiction(Ptr, u32, u8)),
        entry!(0x0081_56e0, magic_caster_cast_radiation(Ptr, u32, u8)),
        entry!(
            0x0081_5740,
            magic_caster_cast_spell_immediate(Ptr, u32, u8, u32, f32, u8)
        ),
        entry!(
            0x0081_57a0,
            magic_caster_transfer_disease(Ptr, u32, u32, u8)
        ),
        entry!(
            0x0081_5820,
            magic_caster_cast_worn_enchantment(Ptr, u32, u32, u8)
        ),
        entry!(0x0081_5870, magic_caster_release_cast(Ptr, u32) -> bool),
        entry!(0x0081_5b00, magic_caster_interrupt_cast(Ptr)),
        entry!(0x0081_5c50, magic_caster_target_self(Ptr, u32) -> bool),
        entry!(
            0x0081_5cd0,
            magic_caster_create_active_effect(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x0081_7940,
            fn_00817940(Ptr, u32, u32, u32, u32, u32, u32, u8) -> u32
        ),
        entry!(0x0081_82d0, hkp_rigid_body_apply_linear_impulse(Ptr, u32)),
        entry!(0x0081_8af0, fn_00818af0(Ptr, u32, u32)),
        entry!(0x0081_8be0, magic_caster_get_magic_caster_form_id(Ptr) -> u32),
        entry!(
            0x0081_8c60,
            magic_caster_get_magic_caster_by_numeric_id(u32) -> u32
        ),
        entry!(
            0x0081_8cb0,
            magic_caster_check_cast(Ptr, u32, u32, u32, u32) -> bool
        ),
    ]
}
