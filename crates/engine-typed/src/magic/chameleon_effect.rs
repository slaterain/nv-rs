//! `ChameleonEffect` (the Xbox PDB unit `fallout shared/magic/chameleoneffect`, translated in
//! `chameleoneffect.rs`), native: the effect that fades its target by its modified value, with
//! its constructor and copy, start, finish, load and revert forms, and the alpha setting they
//! share.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the actor's vtable slots, the float helpers and the settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0082ba60` (thiscall: three words; unnamed): the `ValueModifierEffect` constructor.
const VALUE_MODIFIER_EFFECT_CONSTRUCTOR: u32 = 0x0082_ba60;
/// `ChameleonEffect`'s vtable (stored by its constructor).
const CHAMELEON_EFFECT_VTABLE: u32 = 0x0107_994c;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::FinishInitLoadGame` (`0082cd10`, thiscall: one word).
const VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0082_cd10;
/// `ActiveEffect::FinishLoadGame` (`008067b0`, thiscall: one word).
const ACTIVE_EFFECT_FINISH_LOAD_GAME: u32 = 0x0080_67b0;
/// `004534f0` (thiscall: one word; unnamed, `tes`): the base `Revert`.
const BASE_REVERT: u32 = 0x0045_34f0;
/// `005b9b00` (no arguments, `AL`; unnamed, `tesscriptfunctions`).
const VISIBILITY_TEST: u32 = 0x005b_9b00;
/// `Actor::UpdateAlpha` (`008c4640`).
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
/// `00404010` (cdecl: two `float`s, returns `ST0`): the larger (`FCOMPP` order kept by the
/// callee).
const FLOAT_MAX: u32 = 0x0040_4010;
/// `0040ebd0` (cdecl: two `float`s, returns `ST0`): the smaller.
const FLOAT_MIN: u32 = 0x0040_ebd0;
/// `0040df50` (no arguments, returns `ST0`): a setting's `float` (`011c36d8`).
const SETTING_LOW: u32 = 0x0040_df50;
/// `0040df70` (no arguments, returns `ST0`): a setting's `float` (`011c3664`).
const SETTING_HIGH: u32 = 0x0040_df70;
/// `004b3ab0` (cdecl: five `float`s, returns `ST0`): maps a value between two ranges.
const REMAP: u32 = 0x004b_3ab0;
/// `100.0` (`double`, `01017a40`).
const HUNDRED: u32 = 0x0101_7a40;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;

/// The effect's target as an actor (`00822b40` of `0059bb30`), null without a target.
fn target_actor(e: &mut Engine, this: u32) -> u32 {
    if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    }
}

/// The actor value the effect modifies, as a fraction: slot +0xc of the actor's object at
/// +0xa4 with the effect's +0x48 word, divided by 100 (`FDIV`, `FSTP float`), then at least
/// 0 (`00404010`) and at most 1 (`0040ebd0`), stored as a `float`.
fn clamped_fraction(e: &mut Engine, this: u32, actor: u32) -> u32 {
    let value_index = e.mem.u32(this + 0x48);
    let value = e.vcall(actor + 0xa4, 0xc, &args![value_index]).f64();
    let hundred: f64 = e.global(HUNDRED);
    let fraction = x87_store32(x87_div(value, hundred));
    let at_least = e
        .call(FLOAT_MAX, &args![0.0f32, x87_quiet_bits(fraction)])
        .f64();
    let at_least = x87_store32(at_least);
    let clamped = e.call(FLOAT_MIN, &args![1.0f32, at_least]).f64();
    x87_store32(clamped)
}

/// Sets the actor's alpha (slot +0x384 with 1 and the alpha) from `visibility`: it maps
/// `visibility` from (0, 1) to the two settings' range (`0040df50`, `0040df70`;
/// `004b3ab0`), each stored as a `float`.
fn set_alpha_for(e: &mut Engine, actor: u32, visibility: u32) {
    let low = x87_store32(e.call(SETTING_LOW, &[]).f64());
    let high = x87_store32(e.call(SETTING_HIGH, &[]).f64());
    let alpha = e
        .call(
            REMAP,
            &args![high, low, 0.0f32, 1.0f32, x87_quiet_bits(visibility)],
        )
        .f64();
    let alpha = x87_store32(alpha);
    e.vcall(actor, 0x384, &args![1u32, x87_quiet_bits(alpha)]);
}

/// The fading the starts and loads do: slot +0x41c of the actor with 1.0, then the alpha
/// for `1 - clamped_fraction`.
fn fade(e: &mut Engine, this: u32, actor: u32) {
    e.vcall(actor, 0x41c, &args![1.0f32]);
    let fraction = clamped_fraction(e, this, actor);
    let visibility = x87_store32(x87_sub(1.0, x87_load32(fraction)));
    set_alpha_for(e, actor, visibility);
}

// Typed from 0080acf0
/// Unnamed (`chameleoneffect`; thiscall, three words): the `ChameleonEffect`
/// constructor: the `ValueModifierEffect` part (`0082ba60` with the three words), then its
/// vtable; returns `this`.
pub fn fn_0080acf0(e: &mut Engine, this: Ptr, caster: u32, spell: u32, item: u32) -> u32 {
    e.call(
        VALUE_MODIFIER_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, item],
    );
    e.mem.set_u32(this.addr(), CHAMELEON_EFFECT_VTABLE);
    this.addr()
}

// Typed from 0080ad20
/// `ChameleonEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `0080acf0` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn chameleon_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            FAMILY,
            0x0080_acf0,
            fn_0080acf0(e, Ptr::new(block), caster, spell, item)
        )
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080add0
/// `ChameleonEffect::Start` (Xbox PDB): `ValueModifierEffect::Start`; for a target actor,
/// when `005b9b00` is true it fades (slot +0x41c with 1.0, the alpha for one minus the
/// clamped fraction of its value), otherwise `Actor::UpdateAlpha`.
pub fn chameleon_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this.addr());
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    if actor == 0 {
        return;
    }
    if e.call(VISIBILITY_TEST, &[]).bool() {
        fade(e, this.addr(), actor);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080aef0
/// `ChameleonEffect::Finish` (Xbox PDB): `ValueModifierEffect::Finish`; for a target actor,
/// when `005b9b00` is true: with a clamped fraction above 0 (`FCOMP`; NaN counts as not)
/// the alpha for one minus that fraction divided by 100 again, otherwise alpha 0 then
/// `Actor::UpdateAlpha`; when it is false, `Actor::UpdateAlpha`.
pub fn chameleon_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    let actor = target_actor(e, this.addr());
    if actor == 0 {
        return;
    }
    if !e.call(VISIBILITY_TEST, &[]).bool() {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
        return;
    }
    let fraction = clamped_fraction(e, this.addr(), actor);
    let zero: f64 = e.global(ZERO);
    // FCOMP; TEST AH,0x41; JNZ: the fade only when above 0.
    if x87_load32(fraction) > zero {
        let hundred: f64 = e.global(HUNDRED);
        let scaled = x87_div(x87_load32(fraction), hundred);
        let visibility = x87_store32(x87_sub(1.0, scaled));
        set_alpha_for(e, actor, visibility);
    } else {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080b040
/// Unnamed (`chameleoneffect`; cdecl, three words): a new 0x4c-byte `ChameleonEffect`
/// (`0080acf0` with the three words; null when the allocation fails).
pub fn fn_0080b040(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_acf0,
            fn_0080acf0(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 0080b0c0
/// `ChameleonEffect::FinishInitLoadGame` (Xbox PDB; the word is the actor):
/// `ValueModifierEffect::FinishInitLoadGame`, then the actor fades as in `Start` when
/// `005b9b00` is true, or `Actor::UpdateAlpha`.
pub fn chameleon_effect_finish_init_load_game(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(
        VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME,
        &args![this, actor],
    );
    if e.call(VISIBILITY_TEST, &[]).bool() {
        fade(e, this.addr(), actor);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080b1b0
/// `ChameleonEffect::Revert` (Xbox PDB; the word is the actor): the base revert
/// (`004534f0`), then alpha 0 (slot +0x384 with 1, 0.0) when `005b9b00` is true, or
/// `Actor::UpdateAlpha`.
pub fn chameleon_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(BASE_REVERT, &args![this, actor]);
    if e.call(VISIBILITY_TEST, &[]).bool() {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080b200
/// `ChameleonEffect::FinishLoadGame` (Xbox PDB): the actor is the word's slot +0xc;
/// `ActiveEffect::FinishLoadGame`; then for an active effect the actor fades as in `Start`
/// when `005b9b00` is true, or `Actor::UpdateAlpha`.
pub fn chameleon_effect_finish_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let actor = e.vcall(argument, 0xc, &[]).u32();
    e.call(ACTIVE_EFFECT_FINISH_LOAD_GAME, &args![this, argument]);
    if e.mem.u8(this.addr() + 0x10) == 0 {
        return;
    }
    if e.call(VISIBILITY_TEST, &[]).bool() {
        fade(e, this.addr(), actor);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

// Typed from 0080b310
/// `ChameleonEffect::Revert_ov2` (Xbox PDB): the actor is the word's slot +0xc; the base
/// revert (`004534f0` with the word), then alpha 0 when `005b9b00` is true, or
/// `Actor::UpdateAlpha`.
pub fn chameleon_effect_revert_ov2(e: &mut Engine, this: Ptr, argument: u32) {
    let actor = e.vcall(argument, 0xc, &[]).u32();
    e.call(BASE_REVERT, &args![this, argument]);
    if e.call(VISIBILITY_TEST, &[]).bool() {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_acf0, fn_0080acf0(Ptr, u32, u32, u32) -> u32),
        entry!(0x0080_ad20, chameleon_effect_copy(Ptr) -> u32),
        entry!(0x0080_add0, chameleon_effect_start(Ptr)),
        entry!(0x0080_aef0, chameleon_effect_finish(Ptr)),
        entry!(0x0080_b040, fn_0080b040(u32, u32, u32) -> u32),
        entry!(
            0x0080_b0c0,
            chameleon_effect_finish_init_load_game(Ptr, u32)
        ),
        entry!(0x0080_b1b0, chameleon_effect_revert(Ptr, u32)),
        entry!(0x0080_b200, chameleon_effect_finish_load_game(Ptr, u32)),
        entry!(0x0080_b310, chameleon_effect_revert_ov2(Ptr, u32)),
    ]
}
