//! `InvisibilityEffect` (the Xbox PDB unit `fallout/magic/invisibilityeffect`, translated in
//! `invisibilityeffect.rs`), native: the effect that fades its target actor out and back in, with
//! its constructor and create, copy, start, finish, finish-init-load and revert.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the actor's vtable slots, the process cast and the hit effect stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `InvisibilityEffect`'s vtable (`0107a21c`).
const INVISIBILITY_EFFECT_VTABLE: u32 = 0x0107_a21c;
/// The `ValueModifierEffect` constructor body `0082ba60` (`thiscall`, `RET 0xC`: caster,
/// spell, effect item).
const VALUE_MODIFIER_EFFECT_CONSTRUCTOR: u32 = 0x0082_ba60;
/// `00401000`: the game's `operator new` (`cdecl`, one word: the size).
const ALLOCATE: u32 = 0x0040_1000;
/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// `MagicTarget::GetTargetAsActor` (`00822b40`, `thiscall`).
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `ValueModifierEffect::Start` (`0082c000`, `thiscall`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`, `thiscall`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::FinishInitLoadGame` (`0082cd10`, `thiscall`, `RET 4`).
const VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0082_cd10;
/// `004534f0` (`thiscall`, `RET 4`): the base `Revert` body the effect runs first.
const BASE_REVERT: u32 = 0x0045_34f0;
/// `005b9b00` (`cdecl`, no words; the script functions unit): a `bool` in `AL` that, with the
/// actor being the player, selects the player's own fade slots.
const PLAYER_FADE_TEST: u32 = 0x005b_9b00;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `__RTDynamicCast` (`cdecl`: object, 0, source type, target type, 0).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors `.?AVBaseProcess@@` and `.?AVHighProcess@@`.
const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
const TYPE_HIGH_PROCESS: u32 = 0x0118_a6d4;
/// `HighProcess::FadeOut` (`008fe960`, `thiscall`, `RET 0xC`).
const HIGH_PROCESS_FADE_OUT: u32 = 0x008f_e960;
/// `HighProcess::FadeIn` (`008fe8f0`, `thiscall`, `RET 8`).
const HIGH_PROCESS_FADE_IN: u32 = 0x008f_e8f0;
/// `Actor::UpdateAlpha` (`008c4640`, `thiscall`).
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
/// `0.0` (`double`, `01012060`), the comparison constant.
const ZERO: u32 = 0x0101_2060;
/// The `float` the player's slot +0x384 receives when fading out (`0107a214`).
const PLAYER_FADE_OUT_VALUE: u32 = 0x0107_a214;
/// `-1.0` (`float`, `01012054`), passed to the hit effect's constructor.
const MINUS_ONE: u32 = 0x0101_2054;
/// `007df1d0` (`thiscall`): the active effect's effect setting.
const EFFECT_SETTING: u32 = 0x007d_f1d0;
/// `0048cee0` (`thiscall`, `ECX` = the effect setting's `TESModel` at +0x18): the length of
/// the model's path (zero when it has none).
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
/// `00aa13e0` (`cdecl`, one word: the size): the allocation the hit effect is made in.
const ALLOCATE_TEMP_EFFECT: u32 = 0x00aa_13e0;
/// `MagicModelHitEffect::MagicModelHitEffect_ov2` (`0081c720`, `thiscall`,
/// `RET 0xC`: actor, model path, `float`).
const MAGIC_MODEL_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_c720;
/// `ProcessLists::AddTempEffect` (`00973fd0`, `thiscall`, `RET 4`) and the process lists it
/// runs on (`011e0e80`).
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `0040df50` and `0040df70` (`cdecl`, no words): two `float` settings' values in `ST0`.
const SETTING_VALUE_FIRST: u32 = 0x0040_df50;
const SETTING_VALUE_SECOND: u32 = 0x0040_df70;
/// `004b3ab0` (`cdecl`, five `float`s `a, b, c, d, x`): `(x - c) / (d - c) * (b - a) + a`
/// in `ST0`.
const REMAP: u32 = 0x004b_3ab0;

fn cast_to(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(RT_DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

/// The effect's target as an actor: null without a magic target, otherwise
/// `MagicTarget::GetTargetAsActor` of it (the exe asks `0059bb30` twice).
fn target_actor(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(GET_MAGIC_TARGET, &args![this]).u32() == 0 {
        return 0;
    }
    let target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
    e.call(GET_TARGET_AS_ACTOR, &args![target]).u32()
}

/// The actor's value for the effect's actor value (`ValueModifierEffect` +0x48), through
/// the actor's `ActorValueOwner` (+0xA4) slot +8: an `int`.
fn actor_value(e: &mut Engine, this: Ptr, actor: u32) -> i32 {
    let index = e.mem.u32(this.addr().wrapping_add(0x48));
    e.vcall(actor.wrapping_add(0xa4), 8, &args![index]).i32()
}

/// The actor's high process: `008d8520`, cast from `BaseProcess` to `HighProcess`.
fn high_process(e: &mut Engine, actor: u32) -> u32 {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    cast_to(e, process, TYPE_BASE_PROCESS, TYPE_HIGH_PROCESS)
}

/// The player's fade-out slots: +0x41C with `1.0`, +0x384 with 1 and the `float` at
/// `0107a214`.
fn player_fade_out(e: &mut Engine, actor: u32) {
    e.vcall(actor, 0x41c, &args![1.0f32]);
    let value = x87_quiet_bits(e.mem.u32(PLAYER_FADE_OUT_VALUE));
    e.vcall(actor, 0x384, &args![1u32, value]);
}

fn is_player_fade(e: &mut Engine, actor: u32) -> bool {
    e.call(PLAYER_FADE_TEST, &[]).bool() && actor == e.mem.u32(PLAYER)
}

// Typed from 0080e030
/// The `InvisibilityEffect` constructor (`thiscall`, `RET 0xC`): the `ValueModifierEffect`
/// body (`0082ba60`) with the caster, spell and effect item, then its own vtable
/// (`0107a21c`). Returns `this`.
pub fn fn_0080e030(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    e.call(
        VALUE_MODIFIER_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, effect],
    );
    e.mem.set_u32(this.addr(), INVISIBILITY_EFFECT_VTABLE);
    this
}

// Typed from 0080e060
/// `InvisibilityEffect::Copy` (Xbox PDB): allocates 0x4C bytes (`00401000`), constructs an
/// `InvisibilityEffect` there with this effect's caster (+0x28), spell (+8) and effect item
/// (+0xC) (null when the allocation failed), has this effect's slot +0x44 (`CopyData`) copy
/// itself into it and returns it.
pub fn invisibility_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x0080_e030,
            fn_0080e030(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080e110
/// `InvisibilityEffect::Start` (Xbox PDB): runs `ValueModifierEffect::Start`; then, for a
/// target actor whose value of the effect's actor value is above `0.0` (the `double` at
/// `01012060`), fades it out: the player (when `005b9b00` answers true) through its slots
/// +0x41C (`1.0`) and +0x384 (1, the `float` at `0107a214`), anyone else through
/// `HighProcess::FadeOut(actor, 0, 0)` when its process is a `HighProcess` whose slot
/// +0x610 does not answer 4.
pub fn invisibility_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    if actor == 0 {
        return;
    }
    let value = actor_value(e, this, actor);
    // FILD / FCOMP double / TEST AH,0x41 / JNZ: on only when greater (not when unordered).
    if f64::from(value) > e.mem.f64(ZERO) {
        if is_player_fade(e, actor) {
            player_fade_out(e, actor);
        } else {
            let high = high_process(e, actor);
            if high != 0 && e.vcall(high, 0x610, &[]).u32() != 4 {
                e.call(HIGH_PROCESS_FADE_OUT, &args![high, actor, 0u32, 0u32]);
            }
        }
    }
}

// Typed from 0080e230
/// `InvisibilityEffect::Finish` (Xbox PDB): runs `ValueModifierEffect::Finish`; then, for a
/// target actor whose value of the effect's actor value is exactly `0.0` (the `double` at
/// `01012060`; unordered is not equal), fades it back in, updates its alpha and makes the
/// setting's model hit effect (kept for `ProcessLists::AddTempEffect` when its slot +0xC4
/// says so, deleted through slot 0 otherwise).
pub fn invisibility_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    let value = actor_value(e, this, actor);
    // TEST AH,0x44 / JP: on only when equal.
    if f64::from(value) != e.mem.f64(ZERO) {
        return;
    }
    if is_player_fade(e, actor) {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        let high = high_process(e, actor);
        if high != 0 && e.vcall(high, 0x610, &[]).u32() != 4 {
            e.call(HIGH_PROCESS_FADE_IN, &args![high, actor, 0u32]);
        }
    }
    let fade = 0.0f32;
    // TEST AH,0x41 / JNZ: the block runs only when the fade is greater.
    if f64::from(fade) > e.mem.f64(ZERO) {
        if e.call(PLAYER_FADE_TEST, &[]).bool() {
            let remaining = x87_store32(x87_sub(1.0, x87_load32(fade.to_bits())));
            let low = x87_store32(e.call(SETTING_VALUE_FIRST, &[]).f64());
            let high = x87_store32(e.call(SETTING_VALUE_SECOND, &[]).f64());
            let alpha = x87_store32(
                e.call(REMAP, &args![high, low, 0.0f32, 1.0f32, remaining])
                    .f64(),
            );
            e.vcall(actor, 0x384, &args![1u32, alpha]);
        } else {
            e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
        }
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
    let mut hit_effect = 0u32;
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    if e.call(MODEL_PATH_LENGTH, &args![setting.wrapping_add(0x18)])
        .u32()
        != 0
    {
        let block = e.call(ALLOCATE_TEMP_EFFECT, &args![0x3cu32]).u32();
        hit_effect = if block != 0 {
            let model = e
                .call(EFFECT_SETTING, &args![this])
                .u32()
                .wrapping_add(0x18);
            let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
            let path = e.vcall(model, 0x14, &[]).u32();
            e.call(
                MAGIC_MODEL_HIT_EFFECT_CONSTRUCTOR,
                &args![block, actor, path, minus_one],
            )
            .u32()
        } else {
            0
        };
    }
    if hit_effect != 0 && e.vcall(hit_effect, 0xc4, &[]).bool() {
        e.call(ADD_TEMP_EFFECT, &args![PROCESS_LISTS, hit_effect]);
    } else if hit_effect != 0 {
        e.vcall(hit_effect, 0, &args![1u32]);
    }
}

// Typed from 0080e4c0
/// Unnamed in the engine map (`cdecl`, three words): allocates 0x4C bytes (`00401000`) and
/// constructs an `InvisibilityEffect` there with the caster, spell and effect item; returns
/// it, or null when the allocation failed.
pub fn fn_0080e4c0(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0080_e030,
            fn_0080e030(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0080e540
/// `InvisibilityEffect::FinishInitLoadGame` (`thiscall`, `RET 4`: the actor): runs
/// `ValueModifierEffect::FinishInitLoadGame` with the actor, then fades the player out again
/// (slots +0x41C and +0x384, when `005b9b00` answers true and the actor is the player) or
/// has `Actor::UpdateAlpha` run on the actor.
pub fn invisibility_effect_finish_init_load_game(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(
        VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME,
        &args![this, actor],
    );
    if is_player_fade(e, actor) {
        player_fade_out(e, actor);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080e5b0
/// `InvisibilityEffect::Revert` (`thiscall`, `RET 4`: the actor): runs the base body
/// `004534f0` with the actor, then gives the player's slot +0x384 1 and `0.0` (when
/// `005b9b00` answers true and the actor is the player) or runs `Actor::UpdateAlpha`.
pub fn invisibility_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(BASE_REVERT, &args![this, actor]);
    if is_player_fade(e, actor) {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_e030, fn_0080e030(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_e060, invisibility_effect_copy(Ptr) -> u32),
        entry!(0x0080_e110, invisibility_effect_start(Ptr)),
        entry!(0x0080_e230, invisibility_effect_finish(Ptr)),
        entry!(0x0080_e4c0, fn_0080e4c0(u32, u32, u32) -> u32),
        entry!(
            0x0080_e540,
            invisibility_effect_finish_init_load_game(Ptr, u32)
        ),
        entry!(0x0080_e5b0, invisibility_effect_revert(Ptr, u32)),
    ]
}
