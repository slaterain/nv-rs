//! `ActiveEffect` (the Xbox PDB unit `fallout/magic/activeeffect`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_00803d30.rs`), native: its constructor
//! body, its flag setter, its destructor body and its scalar deleting destructor.
//!
//! **Threads.** Effects are made and destroyed on the main thread (spell casting, the player's
//! menus) and read by the AI threads (an actor's active effects): [`super::MAGIC`] is
//! `Threads::Both`. **Floats.** The constructor turns the effect item's integer magnitude and
//! duration into floats through x87 (`FLD`/`FSTP`), so each is stored with `x87_store32` at the
//! running thread's precision.

use crate::image;
use engine_core::prelude::*;
use engine_core::typed::leaf;

image! {
    /// `ActiveEffect` (Xbox PDB): the base of every effect a spell puts on a target. The PC
    /// offsets are the ones the translation's layout and `CopyData`/`SaveGame` use.
    pub struct ActiveEffect / ActiveEffectImage: 0x48 {
        0x00 vtable: u32,
        0x04 elapsed_seconds: f32,
        0x08 spell: u32,
        0x0c effect: u32,
        0x10 active: u8,
        0x11 started: u8,
        0x12 finished: u8,
        0x13 done: u8,
        0x14 worn_enchantment: u8,
        0x15 _pad15: [u8; 3],
        0x18 flags: u32,
        0x1c magnitude: f32,
        0x20 duration: f32,
        0x24 target: u32,
        0x28 caster: u32,
        0x2c spell_type: u32,
        0x30 sound: [u8; 0xc],
        0x3c source: u32,
        0x40 hit_effects: u32,
        0x44 displacement_spell: u32,
    }
}

/// `ActiveEffect`'s vtable (RTTI `.?AVActiveEffect@@`).
const ACTIVE_EFFECT_VTABLE: u32 = 0x0107_935c;
/// `PersistentSound` (Xbox PDB): the `BSSoundHandle` at +0x30.
const PERSISTENT_SOUND: u32 = 0x30;
/// `BSSoundHandle`'s constructor (`0041a250`), `IsValid` (`00ad8ce0`), `Stop` (`00ad88f0`),
/// `Release` (`00ad8d10`) and destructor (`00483710`).
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// `EffectItem::GetMagnitude` and `EffectItem::GetDuration` (Xbox PDB names of `00404390` and
/// `004044d0`), integers.
const EFFECT_ITEM_MAGNITUDE: u32 = 0x0040_4390;
const EFFECT_ITEM_DURATION: u32 = 0x0040_44d0;
/// The effect item's list (`00409140`).
const EFFECT_ITEM_LIST: u32 = 0x0040_9140;
/// The next node (`00726070`), the list's remove-all (`00470470`) and the list's deleting
/// destructor (`004702f0` with 1).
const LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
/// The two calls made on each hit effect (`00461310` with 1, `00984f60` with 0).
const HIT_EFFECT_FIRST: u32 = 0x0046_1310;
const HIT_EFFECT_SECOND: u32 = 0x0098_4f60;
/// The free `00401030` (`cdecl`, one word).
const FREE: u32 = 0x0040_1030;

// Typed from 00803d30
/// `ActiveEffect`'s constructor body (`this`; caster, magic item, effect item): the vtable, the
/// persistent sound handle, the spell and its type (the item's slot +0x18), the effect, elapsed
/// time 0, active, magnitude and duration from the effect item (integers made floats), the
/// caster, cleared target, source, hit effects, flags and displacement spell; flag 0x80 when
/// the effect item's list (`00409140`) has a first node that is not empty. Returns `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr<ActiveEffect> {
    e.set(this, ActiveEffect::vtable, ACTIVE_EFFECT_VTABLE);
    e.call(
        SOUND_HANDLE_CONSTRUCT,
        &args![this.addr().wrapping_add(PERSISTENT_SOUND)],
    );
    e.set(this, ActiveEffect::spell, spell);
    let spell = e.get(this, ActiveEffect::spell);
    let kind = e.vcall(spell, 0x18, &[]).u32();
    e.set(this, ActiveEffect::spell_type, kind);
    e.set(this, ActiveEffect::effect, effect);
    e.set(this, ActiveEffect::elapsed_seconds, 0.0);
    e.set(this, ActiveEffect::active, 1);
    e.set(this, ActiveEffect::started, 0);
    e.set(this, ActiveEffect::finished, 0);
    e.set(this, ActiveEffect::done, 0);
    let magnitude = e.call(EFFECT_ITEM_MAGNITUDE, &args![effect]).i32();
    let magnitude = f32::from_bits(x87_store32(f64::from(magnitude)));
    e.set(this, ActiveEffect::magnitude, magnitude);
    let duration = e.call(EFFECT_ITEM_DURATION, &args![effect]).i32();
    let duration = f32::from_bits(x87_store32(f64::from(duration)));
    e.set(this, ActiveEffect::duration, duration);
    e.set(this, ActiveEffect::target, 0);
    e.set(this, ActiveEffect::caster, caster);
    e.set(this, ActiveEffect::source, 0);
    e.set(this, ActiveEffect::hit_effects, 0);
    e.set(this, ActiveEffect::flags, 0);
    e.set(this, ActiveEffect::displacement_spell, 0);
    let list = e.call(EFFECT_ITEM_LIST, &args![effect]).u32();
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    if effect != 0
        && node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    {
        typed_call!(super::FAMILY, 0x0080_3e80, set_flags(e, this, 0x80));
    }
    this
}

// Typed from 00803e80
/// Sets the bits `flags` in `iFlags` (+0x18).
pub fn set_flags(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) {
    or_flags(e, this, flags);
}

/// Sets the bits `flags` in the effect's `iFlags`; shared with the constructor.
fn or_flags(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) {
    let value = e.get(this, ActiveEffect::flags) | flags;
    e.set(this, ActiveEffect::flags, value);
}

// Typed from 00803ed0
/// `ActiveEffect`'s destructor body: the vtable, then for each hit effect of the `pHitEffects`
/// list (until an empty node) its two calls (`00461310` with 1, `00984f60` with 0); empties and
/// deletes the list; stops and releases the persistent sound when it is valid and destroys the
/// handle.
pub fn destruct(e: &mut Engine, this: Ptr<ActiveEffect>) {
    destruct_effect(e, this);
}

/// The destructor body's work, shared with the scalar deleting destructor.
fn destruct_effect(e: &mut Engine, this: Ptr<ActiveEffect>) {
    e.set(this, ActiveEffect::vtable, ACTIVE_EFFECT_VTABLE);
    let mut node = e.get(this, ActiveEffect::hit_effects);
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let hit = e.mem.u32(slot);
        e.call(HIT_EFFECT_FIRST, &args![hit, 1u32]);
        e.call(HIT_EFFECT_SECOND, &args![hit, 0u32]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.get(this, ActiveEffect::hit_effects);
    if list != 0 {
        e.call(LIST_REMOVE_ALL, &args![list]);
    }
    let list = e.get(this, ActiveEffect::hit_effects);
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
    let sound = this.addr().wrapping_add(PERSISTENT_SOUND);
    if e.call(SOUND_HANDLE_IS_VALID, &args![sound]).bool() {
        e.call(SOUND_HANDLE_STOP, &args![sound]);
        e.call(SOUND_HANDLE_RELEASE, &args![sound]);
    }
    e.call(SOUND_HANDLE_DESTRUCT, &args![sound]);
}

// Typed from 00803ea0
/// `ActiveEffect`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags): runs the
/// destructor body (`00803ed0`) and frees `this` (`00401030`) when bit 0 of the flags is set.
/// Returns `this`.
pub fn delete_effect(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) -> Ptr<ActiveEffect> {
    typed_call!(super::FAMILY, 0x0080_3ed0, destruct(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_3d30,
            construct(Ptr<ActiveEffect>, u32, u32, u32) -> Ptr<ActiveEffect>
        ),
        entry!(0x0080_3e80, set_flags(Ptr<ActiveEffect>, u32)),
        entry!(0x0080_3ed0, destruct(Ptr<ActiveEffect>)),
        entry!(
            0x0080_3ea0,
            delete_effect(Ptr<ActiveEffect>, u32) -> Ptr<ActiveEffect>
        ),
    ]
}
