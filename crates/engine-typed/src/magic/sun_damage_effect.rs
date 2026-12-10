//! `SunDamageEffect` (the Xbox PDB unit `sundamageeffect`, translated in `sundamageeffect.rs`):
//! the constructor and factory, `Copy`, `Update`, the shader hit effect's on and off,
//! `IsCausingDamage`, the sun sun_damage formula's inputs, and the save and load.
//!
//! **Native.** The `ActiveEffect` base's accessors, the reference's cell and flags, the hit
//! effect's constructor and the process lists are calls by address; the leaf family's one-word
//! getters are typed calls. The x87 steps are the engine's helpers, at the running thread's
//! precision, each float stored where the exe stores one.

use super::FAMILY;
use engine_core::prelude::*;

/// `SunDamageEffect`'s vtable (`0107c3ec`).
const SUN_DAMAGE_EFFECT_VTABLE: u32 = 0x0107_c3ec;
/// `ActiveEffect` fields (Xbox PDB).
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
const HIT_EFFECTS: u32 = 0x40;
/// `fGlowEffect`, `bHitEffectApplied`, `bDoNotTakeDamageNextUpdate` (Xbox PDB).
const GLOW_EFFECT: u32 = 0x48;
const HIT_EFFECT_APPLIED: u32 = 0x4c;
const SKIP_NEXT_DAMAGE: u32 = 0x4d;

/// The allocators `00401000` and `00aa13e0` (cdecl, one word: the size).
const ALLOCATE: u32 = 0x0040_1000;
const ALLOCATE_AA13E0: u32 = 0x00aa_13e0;
/// The `ActiveEffect` constructor `00803d30` (thiscall, three words).
const ACTIVE_EFFECT_CONSTRUCTOR: u32 = 0x0080_3d30;
/// The `ActiveEffect` vtable slot `Copy` hands the sun_copy to (`CopyData`, +0x44).
const SLOT_COPY_DATA: u32 = 0x44;
/// `0059bb30` (thiscall): the effect's `pTarget` (+0x24).
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;
/// The magic target's vtable slot +4 (no stack words): its reference.
const TARGET_SLOT_REFERENCE: u32 = 0x4;
/// `008d6f30` (thiscall): the reference's word at +0x40 (its cell).
const REFERENCE_CELL: u32 = 0x008d_6f30;
/// `TESObjectREFR::GetInterior` (engine map, `00575d10`; thiscall): a byte.
const REFERENCE_IS_INTERIOR: u32 = 0x0057_5d10;
/// `00454b10` and `004518e0` (thiscall on a cell): bits 0x80 and 0x2 of its byte at +0x24.
const CELL_FLAG_80: u32 = 0x0045_4b10;
const CELL_FLAG_02: u32 = 0x0045_18e0;
/// The player (`PlayerCharacter*` global at `011dea3c`); its `MagicTarget` base is at +0x94.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MAGIC_TARGET: u32 = 0x94;
/// A `float` the effect keeps across calls (`011a14f8`): the countdown of the player's pain
/// reaction.
const PAIN_TIMER: u32 = 0x011a_14f8;
/// `00403e20` (thiscall): the address of a setting's value (+4); the settings at `011d1944` and
/// `011d18d8` restart the countdown.
const SETTING_VALUE: u32 = 0x0040_3e20;
const PAIN_RESET_SETTING: u32 = 0x011d_1944;
const PAIN_RESTART_SETTING: u32 = 0x011d_18d8;
/// The `double`s the sun_damage and the countdown are compared with (`01016408`, `01012060`,
/// `010231b0`).
const DAMAGE_THRESHOLD: u32 = 0x0101_6408;
const COMPARED_DOUBLE: u32 = 0x0101_2060;
const RESTART_THRESHOLD: u32 = 0x0102_31b0;
/// The player's vtable slot +0x338 (three words: amount, 0.0, 0) the sun_damage goes to.
const PLAYER_SLOT_338: u32 = 0x338;
/// `Actor::TriggerPain` (engine map, `008a7d50`; thiscall, two words).
const ACTOR_TRIGGER_PAIN: u32 = 0x008a_7d50;
/// The object at `011dea10`, whose word at +0x68 the leaf family gets.
const TES: u32 = 0x011d_ea10;
/// `0044edb0` (thiscall): the word at +0x10.
const WORD_10: u32 = 0x0044_edb0;
/// `00825c00` (thiscall): the word at +0x14, native in the scene family.
const WORD_14: u32 = 0x0082_5c00;
/// `004ed230` (thiscall, three words): a float in `ST0`.
const WATER_VALUE: u32 = 0x004e_d230;
/// `006447d0` (thiscall): the float at +0xF4 in `ST0`.
const FLOAT_F4: u32 = 0x0064_47d0;
/// `00966a20`, `00595ea0`, `00596030` (thiscall): floats in `ST0`.
const INPUT_FIRST: u32 = 0x0096_6a20;
const INPUT_SECOND: u32 = 0x0059_5ea0;
const INPUT_THIRD: u32 = 0x0059_6030;
/// `00495460` (thiscall): the effect's `fMagnitude` (+0x1C) in `ST0`.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `TESObjectREFR::GetRelevantWaterHeight` (engine map, `0057b0a0`; thiscall): a float in `ST0`.
const REFERENCE_WATER_HEIGHT: u32 = 0x0057_b0a0;
/// The reference's vtable slot +0x1F4 (no stack words): the address of its position.
const SLOT_POSITION: u32 = 0x1f4;
/// `00649390` (cdecl, seven words): the sun damage, in `ST0`.
const SUN_DAMAGE_FORMULA: u32 = 0x0064_9390;
/// `007df1d0` (thiscall on an effect): its `EffectSetting`; `00407820` (thiscall on an
/// `EffectSetting`): its word at +0x78 (the shader the hit effect uses).
const EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_SHADER: u32 = 0x0040_7820;
/// `0055b980` (thiscall): the effect's word at +0x2C (`eSpellType`).
const SPELL_TYPE: u32 = 0x0055_b980;
/// List helpers (thiscall): clear (`00470470`), deleting destructor (`004702f0`, one word),
/// node construction (`00470440`, one word: the address of the item).
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_NODE_CONSTRUCT: u32 = 0x0047_0440;
/// The `MagicShaderHitEffect` constructor (`0081f580`; thiscall, three words: reference,
/// shader, float) and the float it gets (`01012054`).
const SHADER_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_f580;
const HIT_EFFECT_FLOAT: u32 = 0x0101_2054;
/// The hit effect's vtable slots +0xC4 (no stack words: whether it can be added) and +0 (one
/// word: the deleting destructor).
const SLOT_C4: u32 = 0xc4;
/// `00984f60` (thiscall, one word): stores the word at +0x18 of the hit effect.
const HIT_EFFECT_SET_18: u32 = 0x0098_4f60;
/// `00461310` (thiscall, one word): stores the byte at +0x24 of the hit effect.
const HIT_EFFECT_SET_24: u32 = 0x0046_1310;
/// The process lists (`011e0e80`), `ProcessLists::AddTempEffect` (`00973fd0`, one word) and
/// `ProcessLists::FinishMagicShaderHitEffect` (`00974a50`, two words) (engine map).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const FINISH_MAGIC_SHADER_HIT_EFFECT: u32 = 0x0097_4a50;
/// `ActiveEffect::GetSaveSize`, `::SaveGame`, `::LoadGame` (engine map, `00804f80`, `008050d0`,
/// `00805330`; thiscall, one word each).
const ACTIVE_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_4f80;
const ACTIVE_EFFECT_SAVE_GAME: u32 = 0x0080_50d0;
const ACTIVE_EFFECT_LOAD_GAME: u32 = 0x0080_5330;
/// The save game object (`011de45c`), its version byte (`008df040`, +0x80) and its raw write
/// (`008579b0`) and read (`008579e0`) (thiscall, two words: address, size).
const SAVE_GAME: u32 = 0x011d_e45c;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
/// The save version from which `fGlowEffect` is saved.
const VERSION_GLOW: i32 = 0x71;

/// The save game object's version byte, as the exe compares it (`MOVZX`, signed `CMP`).
fn save_version(e: &mut Engine) -> i32 {
    let sun_save_game: u32 = e.global(SAVE_GAME);
    i32::from(e.call(SAVE_VERSION, &args![sun_save_game]).u8())
}

/// The target's reference: `pTarget`'s slot +4 (the caller has checked the target).
fn target_reference(e: &mut Engine, this: Ptr) -> u32 {
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32();
    e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32()
}

/// The float both `sun_update` and [`sun_damage`] compute from the object `008d8520` answers (the same
/// instructions in each; x87, rounded to `float` at each `float` store): the `004ed230` value
/// (with 5, 1.0, 0.0) of its word at +0x10 (0.0 when null), and, when its word at +0x14 is not
/// null, that value times its float at +0xF4 plus the +0x14 word's `004ed230` value times
/// `1 - float at +0xF4` (the latter kept in a `double`).
fn blended_water_value(e: &mut Engine, object: u32) -> u32 {
    let mut value = if e.call(WORD_10, &args![object]).u32() != 0 {
        let word = e.call(WORD_10, &args![object]).u32();
        let result = e
            .call(WATER_VALUE, &args![word, 5u32, 1.0f32, 0.0f32])
            .f64();
        x87_store32(result)
    } else {
        x87_store32(0.0)
    };
    if e.call(WORD_14, &args![object]).u32() != 0 {
        let weight = x87_store32(e.call(FLOAT_F4, &args![object]).f64());
        value = x87_store32(x87_mul(x87_load32(value), x87_m32(weight)));
        // FLD weight; FLD1; FSUBRP: 1.0 - weight, stored as a `double`.
        let rest = x87_sub(1.0, x87_load32(weight));
        let word = e.call(WORD_14, &args![object]).u32();
        let other = e
            .call(WATER_VALUE, &args![word, 5u32, 1.0f32, 0.0f32])
            .f64();
        value = x87_store32(x87_add(x87_mul(other, rest), x87_m32(value)));
    }
    value
}

// Typed from 00829a70
/// The `SunDamageEffect` constructor (by the vtable `Copy` gives its copies; unnamed in the
/// engine map; `thiscall`, `RET 0xc`): the `ActiveEffect` constructor `00803d30` with the three
/// words, the vtable, `fGlowEffect` 0.0, `bDoNotTakeDamageNextUpdate` and `bHitEffectApplied`
/// cleared. Returns `this`.
pub fn sun_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
    e.call(
        ACTIVE_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, effect],
    );
    e.mem.set_u32(base, SUN_DAMAGE_EFFECT_VTABLE);
    e.mem.set_f32(base + GLOW_EFFECT, 0.0);
    e.mem.set_u8(base + SKIP_NEXT_DAMAGE, 0);
    e.mem.set_u8(base + HIT_EFFECT_APPLIED, 0);
    this
}

// Typed from 0082a0d0
/// Unnamed in the engine map (cdecl, three words): allocates a 0x50-byte `SunDamageEffect`
/// (`00401000`) and constructs it with the three words (`00829a70`); returns it, or null when
/// the allocation fails.
pub fn sun_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_9a70,
        sun_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 00829ac0
/// `SunDamageEffect::Copy` (Xbox PDB): allocates a `SunDamageEffect` (0x50 bytes), constructs it
/// with this effect's `pCaster`, `pSpell` and `pEffect` (0 when the allocation failed), lets
/// this effect sun_copy its data into it (vtable +0x44), then copies `fGlowEffect` (`FLD`/`FSTP`),
/// `bHitEffectApplied` and `bDoNotTakeDamageNextUpdate` into it (into address 0 too, as the exe
/// does, when the allocation failed). Returns the sun_copy.
pub fn sun_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    let sun_copy = if block == 0 {
        0
    } else {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_9a70,
            sun_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    };
    e.vcall(base, SLOT_COPY_DATA, &args![sun_copy]);
    let glow = x87_quiet_bits(e.mem.u32(base + GLOW_EFFECT));
    e.mem.set_u32(sun_copy + GLOW_EFFECT, glow);
    let applied = e.mem.u8(base + HIT_EFFECT_APPLIED);
    e.mem.set_u8(sun_copy + HIT_EFFECT_APPLIED, applied);
    let skip = e.mem.u8(base + SKIP_NEXT_DAMAGE);
    e.mem.set_u8(sun_copy + SKIP_NEXT_DAMAGE, skip);
    sun_copy
}

// Typed from 00829bb0
/// `SunDamageEffect::Update` (Xbox PDB; `thiscall`, `RET 4`: the seconds). A set
/// `bDoNotTakeDamageNextUpdate` is cleared and nothing else happens. Without a target or its
/// reference nothing happens. A reference inside (`00575d10`) a cell without flag 0x80
/// (`00454b10`), or without a cell, turns the hit effect off (`00829e00` with 0) and, for the
/// player, restarts the pain countdown (`011a14f8`) from the setting `011d1944`. Otherwise the
/// sun_damage (`0082a1b0`, rounded to `float`) turns the hit effect on when it is above the
/// `double` at `01016408`; for the player such sun_damage times the seconds goes to its slot
/// +0x338 (with 0.0 and 0), the countdown triggers the pain reaction (`008a7d50` with 1, 1)
/// and restarts from `011d18d8` when below the `double` at `01012060`, restarts from
/// `011d1944` when equal to the `double` at `010231b0`, and loses the seconds. For the player
/// the function then computes the blended value of the object `008d8520` answers for
/// `011dea10` and keeps it nowhere (the calls are made).
pub fn sun_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let base = this.addr();
    if e.mem.u8(base + SKIP_NEXT_DAMAGE) != 0 {
        e.mem.set_u8(base + SKIP_NEXT_DAMAGE, 0);
        return;
    }
    if e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() == 0 {
        return;
    }
    if target_reference(e, this) == 0 {
        return;
    }
    let reference = target_reference(e, this);
    let cell = e.call(REFERENCE_CELL, &args![reference]).u32();
    let player: u32 = e.global(PLAYER);
    if e.call(REFERENCE_IS_INTERIOR, &args![reference]).bool()
        && (cell == 0 || !e.call(CELL_FLAG_80, &args![cell]).bool())
    {
        typed_call!(FAMILY, 0x0082_9e00, sun_set_hit_effect(e, this, 0));
        if reference == player {
            let value = e.call(SETTING_VALUE, &args![PAIN_RESET_SETTING]).u32();
            let restart = x87_quiet_bits(e.mem.u32(value));
            e.set_global::<u32>(PAIN_TIMER, restart);
        }
        return;
    }
    let sun_damage = x87_store32(typed_call!(FAMILY, 0x0082_a1b0, sun_damage(e, this)));
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    let above = x87_load32(sun_damage) > threshold;
    typed_call!(
        FAMILY,
        0x0082_9e00,
        sun_set_hit_effect(e, this, u8::from(above))
    );
    if reference != player {
        return;
    }
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    if x87_load32(sun_damage) > threshold {
        let amount = x87_store32(x87_mul(x87_load32(sun_damage), x87_m32(seconds.to_bits())));
        let player: u32 = e.global(PLAYER);
        e.vcall(
            player,
            PLAYER_SLOT_338,
            &args![x87_quiet_bits(amount), 0.0f32, 0u32],
        );
        let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
        let compared: f64 = e.global(COMPARED_DOUBLE);
        // TEST AH,0x05; JP: on to the pain reaction only when below (ordered).
        if timer < compared {
            let player: u32 = e.global(PLAYER);
            e.call(ACTOR_TRIGGER_PAIN, &args![player, 1u32, 1u32]);
            let value = e.call(SETTING_VALUE, &args![PAIN_RESTART_SETTING]).u32();
            let restart = x87_quiet_bits(e.mem.u32(value));
            e.set_global::<u32>(PAIN_TIMER, restart);
        } else {
            let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
            let compared: f64 = e.global(RESTART_THRESHOLD);
            // TEST AH,0x44; JP: on only when equal (ordered).
            if timer == compared {
                let value = e.call(SETTING_VALUE, &args![PAIN_RESET_SETTING]).u32();
                let restart = x87_quiet_bits(e.mem.u32(value));
                e.set_global::<u32>(PAIN_TIMER, restart);
            }
        }
        let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
        let left = x87_store32(x87_sub(timer, x87_m32(seconds.to_bits())));
        e.set_global::<u32>(PAIN_TIMER, left);
    }
    let holder: u32 = e.global(TES);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder));
    let _unused_value = blended_water_value(e, object);
}

// Typed from 00829e00
/// Unnamed in the engine map (`thiscall`, `RET 4`: a byte): turns the effect's shader hit
/// effect on or off. Nothing happens without the effect setting's shader (`007df1d0`,
/// `00407820`), without a target or when the spell type (`0055b980`) is not 4. On: when
/// `pHitEffects` is null or empty, any old list is cleared and deleted, then a 0x6c-byte hit
/// effect is built (`00aa13e0`, `0081f580` with the target's reference, the shader and the
/// float at `01012054`); when its slot +0xC4 answers true it is added to the process lists
/// (`00973fd0`), put in a new one-node list (8 bytes, `00401000`, `00470440`) that becomes
/// `pHitEffects`, and given this effect (`00984f60`); otherwise it is deleted (slot 0 with 1).
/// Off: with a list, each hit effect until an empty node gets its byte +0x24 set
/// (`00461310` with 1) and its +0x18 word cleared (`00984f60` with 0), the list is cleared,
/// deleted and dropped, and the process lists finish the reference's shader hit effect
/// (`00974a50`).
pub fn sun_set_hit_effect(e: &mut Engine, this: Ptr, on: u8) {
    let base = this.addr();
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    let shader = e.call(SETTING_SHADER, &args![setting]).u32();
    if shader == 0
        || e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() == 0
        || e.call(SPELL_TYPE, &args![this]).u32() != 4
    {
        return;
    }
    if on != 0 {
        let list = e.mem.u32(base + HIT_EFFECTS);
        if list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            return;
        }
        if e.mem.u32(base + HIT_EFFECTS) != 0 {
            let list = e.mem.u32(base + HIT_EFFECTS);
            e.call(LIST_CLEAR, &args![list]);
            let list = e.mem.u32(base + HIT_EFFECTS);
            if list != 0 {
                e.call(LIST_DELETE, &args![list, 1u32]);
            }
            e.mem.set_u32(base + HIT_EFFECTS, 0);
        }
        let block = e.call(ALLOCATE_AA13E0, &args![0x6cu32]).u32();
        let effect = if block == 0 {
            0
        } else {
            let reference = target_reference(e, this);
            let float = x87_quiet_bits(e.global::<u32>(HIT_EFFECT_FLOAT));
            e.call(
                SHADER_HIT_EFFECT_CONSTRUCTOR,
                &args![block, reference, shader, float],
            )
            .u32()
        };
        if e.vcall(effect, SLOT_C4, &args![]).bool() {
            e.call(ADD_TEMP_EFFECT, &args![PROCESS_LISTS, effect]);
            let node_block = e.call(ALLOCATE, &args![8u32]).u32();
            let node = if node_block == 0 {
                0
            } else {
                e.with_stack(4, |e, item| {
                    e.mem.set_u32(item.addr(), effect);
                    e.call(LIST_NODE_CONSTRUCT, &args![node_block, item]).u32()
                })
            };
            e.mem.set_u32(base + HIT_EFFECTS, node);
            e.call(HIT_EFFECT_SET_18, &args![effect, base]);
        } else if effect != 0 {
            e.vcall(effect, 0, &args![1u32]);
        }
        return;
    }
    if e.mem.u32(base + HIT_EFFECTS) == 0 {
        return;
    }
    let mut node = e.mem.u32(base + HIT_EFFECTS);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let hit_effect = e.mem.u32(slot);
        e.call(HIT_EFFECT_SET_24, &args![hit_effect, 1u32]);
        e.call(HIT_EFFECT_SET_18, &args![hit_effect, 0u32]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.mem.u32(base + HIT_EFFECTS);
    e.call(LIST_CLEAR, &args![list]);
    let list = e.mem.u32(base + HIT_EFFECTS);
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
    e.mem.set_u32(base + HIT_EFFECTS, 0);
    let reference = target_reference(e, this);
    e.call(
        FINISH_MAGIC_SHADER_HIT_EFFECT,
        &args![PROCESS_LISTS, reference, shader],
    );
}

// Typed from 0082a150
/// `SunDamageEffect::IsCausingDamage` (Xbox PDB): true when the target is the player's magic
/// target (the player + 0x94; null without a player) and the sun_damage (`0082a1b0`, the full
/// `ST0`) is above the `double` at `01016408` (ordered).
pub fn sun_is_causing_damage(e: &mut Engine, this: Ptr) -> bool {
    let player: u32 = e.global(PLAYER);
    let player_target = if player == 0 {
        0
    } else {
        player + PLAYER_MAGIC_TARGET
    };
    if e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() != player_target {
        return false;
    }
    let sun_damage = typed_call!(FAMILY, 0x0082_a1b0, sun_damage(e, this));
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    sun_damage > threshold
}

// Typed from 0082a1b0
/// Unnamed in the engine map (`thiscall`): the sun sun_damage in `ST0`. 0.0 without a target
/// reference, or for a reference inside (`00575d10`) a cell without flag 0x80 or without a
/// cell. Otherwise `00649390` of the effect's magnitude (`00495460`), three floats of the
/// object `008d8520` answers for `011dea10` (`00966a20`, `00595ea0`, `00596030`), 1, its
/// blended value (see [`blended_water_value`]) and whether the reference stands at or below
/// its water height (when its cell has flag 2: `0057b0a0` against the position's z, vtable
/// +0x1F4).
pub fn sun_damage(e: &mut Engine, this: Ptr) -> f64 {
    let reference = if e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() != 0 {
        target_reference(e, this)
    } else {
        0
    };
    let cell = if reference != 0 {
        e.call(REFERENCE_CELL, &args![reference]).u32()
    } else {
        0
    };
    if reference == 0 {
        return 0.0;
    }
    if e.call(REFERENCE_IS_INTERIOR, &args![reference]).bool()
        && (cell == 0 || !e.call(CELL_FLAG_80, &args![cell]).bool())
    {
        return 0.0;
    }
    let holder: u32 = e.global(TES);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder));
    let first = x87_store32(e.call(INPUT_FIRST, &args![object]).f64());
    let second = x87_store32(e.call(INPUT_SECOND, &args![object]).f64());
    let third = x87_store32(e.call(INPUT_THIRD, &args![object]).f64());
    let always: u8 = 1;
    let blended = blended_water_value(e, object);
    let mut under_water: u8 = 0;
    let cell = e.call(REFERENCE_CELL, &args![reference]).u32();
    if e.call(CELL_FLAG_02, &args![cell]).bool() {
        let height = e.call(REFERENCE_WATER_HEIGHT, &args![reference]).f64();
        let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        let z = x87_load32(e.mem.u32(position + 8));
        // FCOMP; TEST AH,0x41; JP: set when below or equal (ordered).
        if z <= height {
            under_water = 1;
        }
    }
    let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
    e.call(
        SUN_DAMAGE_FORMULA,
        &args![
            magnitude,
            x87_quiet_bits(first),
            x87_quiet_bits(second),
            x87_quiet_bits(third),
            u32::from(always),
            x87_quiet_bits(blended),
            u32::from(under_water)
        ],
    )
    .f64()
}

// Typed from 0082a390
/// `SunDamageEffect::GetSaveSize` (Xbox PDB; `thiscall`, `RET 4`; a 16-bit sum): the
/// `ActiveEffect` size (`00804f80` with the same word), plus 4 from save version 0x71 on.
pub fn sun_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = e
        .call(ACTIVE_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    if save_version(e) >= VERSION_GLOW {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 0082a3e0
/// `SunDamageEffect::SaveGame` (Xbox PDB; `thiscall`, `RET 4`): the `ActiveEffect` data
/// (`008050d0`), then from save version 0x71 on the four bytes of `fGlowEffect` (`008579b0`).
pub fn sun_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(ACTIVE_EFFECT_SAVE_GAME, &args![this, argument]);
    if save_version(e) >= VERSION_GLOW {
        let sun_save_game: u32 = e.global(SAVE_GAME);
        e.call(
            SAVE_WRITE,
            &args![sun_save_game, this.addr() + GLOW_EFFECT, 4u32],
        );
    }
}

// Typed from 0082a420
/// `SunDamageEffect::LoadGame` (Xbox PDB; `thiscall`, `RET 4`): the `ActiveEffect` data
/// (`00805330`), then from save version 0x71 on the four bytes of `fGlowEffect` (`008579e0`).
pub fn sun_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(ACTIVE_EFFECT_LOAD_GAME, &args![this, argument]);
    if save_version(e) >= VERSION_GLOW {
        let sun_save_game: u32 = e.global(SAVE_GAME);
        e.call(
            SAVE_READ,
            &args![sun_save_game, this.addr() + GLOW_EFFECT, 4u32],
        );
    }
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_9a70, sun_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_9ac0, sun_copy(Ptr) -> u32),
        entry!(0x0082_9bb0, sun_update(Ptr, f32)),
        entry!(0x0082_9e00, sun_set_hit_effect(Ptr, u8)),
        entry!(0x0082_a0d0, sun_make(u32, u32, u32) -> u32),
        entry!(0x0082_a150, sun_is_causing_damage(Ptr) -> bool),
        entry!(0x0082_a1b0, sun_damage(Ptr) -> f64),
        entry!(0x0082_a390, sun_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_a3e0, sun_save_game(Ptr, u32)),
        entry!(0x0082_a420, sun_load_game(Ptr, u32)),
    ]
}
