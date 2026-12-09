//! `MagicCaster`'s target search (the Xbox PDB unit `fallout/magic/magiccaster`, translated in
//! `magiccaster.rs`), native: `FindTargets` (the spell's effects applied to the touch target, the
//! actor caster's area or the target around it, with the alchemy and ingredient scaling and the
//! explosion or projectile that follows), `FindTargetsInArea`, `FindTargets_ov2`, `GetTouchTarget`
//! and the target collection `00818ce0` they share.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the effect
//! item's getters and the other units' functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one; comparisons keep the exe's order.

// The exe compares against the x87 stack with negated compares on purpose: `!(a > b)` is
// true for a NaN too, as `FCOMPP` sets the flags.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::magic_caster::{actor_of, fn_00817940, fn_00818af0};
use super::magic_caster_explosion::{
    magic_caster_check_will_kill, magic_caster_do_explosion, magic_caster_explode_actor,
    magic_caster_run_explosion_los_pick,
};
use super::magic_caster_projectile::magic_caster_fire_projectile;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `__RTDynamicCast` (cdecl: object, 0, source type, target type, 0).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors.
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_ENCHANTMENT_ITEM: u32 = 0x0118_3594;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_CHARACTER: u32 = 0x011a_0f14;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `"Find Targets"` (the state's unused second word).
const TEXT_FIND_TARGETS: u32 = 0x0107_acfc;
/// `"SpecialIdle_AreaEffect"`.
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;

/// The effect-list callees.
const CAN_BE_POISON: u32 = 0x0040_5da0;
const HAS_TOUCH_EFFECT: u32 = 0x0040_5fe0;
const HAS_TARGET_EFFECT: u32 = 0x0040_5f30;
const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
const GET_ASSOCIATED_SKILL: u32 = 0x0040_65e0;
const IS_VALID_EFFECT_FOR_ENCHANTMENT: u32 = 0x0040_9720;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const EFFECT_ITEM_IS_HOSTILE: u32 = 0x0040_4710;
const EFFECT_ITEM_GET_RAW_COST: u32 = 0x0040_3f00;
const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const EFFECT_ITEM_ACTOR_VALUE: u32 = 0x0040_3ea0;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const SPELL_HAS_FLAG: u32 = 0x0040_e210;
const ALCHEMY_HAS_FLAG: u32 = 0x0040_29d0;
const SOURCE_KIND: u32 = 0x0040_1170;
const ENCHANTMENT_MOVE_MODE: u32 = 0x005f_36f0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const GET_SCALE: u32 = 0x0056_7400;
const SCALE_FACTOR: u32 = 0x0040_4010;
const DISTANCE_BETWEEN_FACING_ACTORS: u32 = 0x009a_64d0;
const LOCAL_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LOCAL_LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LOCAL_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const SETTING_DURATION: u32 = 0x0063_9b20;
const ACTIVE_EFFECT_SET_FLAG: u32 = 0x0080_3e80;
const ACTIVE_EFFECT_ADJUST_EFFECTIVENESS: u32 = 0x0080_4bc0;
const ACTIVE_EFFECT_SET_MAGNITUDE: u32 = 0x0069_3d50;
const ACTIVE_EFFECT_SET_DURATION: u32 = 0x0080_4cb0;
const ACTIVE_EFFECT_FLAGS: u32 = 0x007d_f1d0;
const MAGNITUDE_AND_DURATION: u32 = 0x0064_82f0;
const MAGNITUDE_ONLY: u32 = 0x0064_8620;
const DURATION_ONLY: u32 = 0x0064_8810;
const AT_LEAST: u32 = 0x004b_d510;
const ALCHEMY_MAGNITUDE_SCALE: u32 = 0x008b_ebb0;
const ALCHEMY_DURATION_SCALE: u32 = 0x008b_ec80;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const LOCATION: u32 = 0x008d_6f30;
const CHECK_ADDICTION: u32 = 0x0082_4e70;
const ANGLES: u32 = 0x0043_0830;
const ANGLE_FIRST: u32 = 0x005b_9e80;
const ANGLE_SECOND: u32 = 0x005c_53d0;
const GET_AV_EFFECT: u32 = 0x0040_a300;
const START_EFFECT_SHADER: u32 = 0x0068_90b0;
const SET_IDLE: u32 = 0x0068_9920;
const SHADER_NODE: u32 = 0x0049_0e40;
const NODE_SET_SCALE: u32 = 0x0044_0490;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// Game settings `fMagicDefaultTouchDistance`, `fMagicAreaScale`,
/// `fMagicAreaScaleMax`, `fMagicAreaScaleMin` (their values through
/// `00403e20`).
const TOUCH_DISTANCE: u32 = 0x011d_1a90;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;

/// `FindTargets`' other callees and data.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const HIGH_ACTORS: u32 = 0x0071_7e50;
const ACTOR_COUNT: u32 = 0x005b_e5c0;
const ACTOR_AT: u32 = 0x0096_8670;
const ACTOR_REACHES: u32 = 0x009a_6ae0;
const FLOAT_MAX: u32 = 0x0101_6970;
const DEFAULT_TOUCH_SETTING: u32 = 0x011c_f84c;
const DISTANCE_TO_POINT: u32 = 0x0057_2380;
const ACTOR_EXCLUDED: u32 = 0x008a_ce90;
const LIST_ADD: u32 = 0x005a_e3d0;
const AREA_FACTOR: u32 = 0x011d_15e0;

/// `__RTDynamicCast` of `object` from `from` to `to`.
fn rtti_cast(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(RT_DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

/// The address `00403e20` gives for a setting: the value's address.
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    let p = e.call(SETTING_VALUE, &args![setting]).u32();
    e.mem.u32(p)
}

/// The `float` value of a setting (its address from `00403e20`), loaded (`FLD`).
fn setting_load(e: &mut Engine, setting: u32) -> f64 {
    let value = e.call(SETTING_VALUE, &args![setting]).u32();
    x87_load32(e.mem.u32(value))
}

/// `ActiveEffect` flags 4, 2 and 8 (`00803e80` three times).
fn flag_secondary(e: &mut Engine, effect: u32) {
    e.call(ACTIVE_EFFECT_SET_FLAG, &args![effect, 4u32]);
    e.call(ACTIVE_EFFECT_SET_FLAG, &args![effect, 2u32]);
    e.call(ACTIVE_EFFECT_SET_FLAG, &args![effect, 8u32]);
}

/// `_ftol2` (`00ec62c0`, `ST0` passed as an `f64`).
const FTOL: u32 = 0x00ec_62c0;

fn ftol(e: &mut Engine, value: f64) -> i32 {
    e.call(FTOL, &args![value]).i32()
}

/// `FindTargetsInArea` around `center` for one active effect; returns the
/// byte the call fills (true when the area found nothing to hit).
fn find_in_area(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    effect: u32,
    center: u32,
    touch_target: u32,
    list: Ptr,
) -> bool {
    e.with_stack(4, |e, found| {
        let position = e.vcall(center, 0x1f4, &[]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position.wrapping_add(4));
        let z = e.mem.u32(position.wrapping_add(8));
        let location = e.call(LOCATION, &args![center]).u32();
        typed_call!(
            FAMILY,
            0x0081_6f10,
            magic_caster_find_targets_in_area(
                e,
                this,
                spell,
                effect,
                location,
                x,
                y,
                z,
                touch_target,
                0,
                list.addr(),
                found.addr(),
                1.0
            )
        );
        e.mem.u8(found.addr()) != 0
    })
}

/// `FindTargets`' alchemy Medicine and Survival blocks (`0x816519` to `0x816627`). JIP LN NVSE's G67
/// (a fix, the row `NV_JIP_GAME_PATCHES`; `WriteRelJump(0x816519, EffectSkillModifiers2Hook)`)
/// replaces both (words: the alchemy item, the active effect, the caster actor, the effectiveness's
/// bits); answered: done, the radiation block follows. With the word's `FIXES` bit clear: one load,
/// then the exe's blocks.
#[inline]
fn jip_alchemy_skills(
    e: &mut Engine,
    alchemy: u32,
    active: u32,
    actor: u32,
    effectiveness: f32,
) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(
            0x0081_6519,
            &[alchemy, active, actor, effectiveness.to_bits()],
        )
        .is_some()
}

/// `FindTargets`' scaling of an alchemy effect by an actor value of the
/// caster (`scale`), with the perk entry point 0xC for value 0x10.
fn alchemy_adjust(e: &mut Engine, actor: u32, effect: u32, scale: u32, effectiveness: f32) {
    let factor = e.call(scale, &args![actor]).f64();
    let value = x87_store32(x87_mul(factor, x87_m32(effectiveness.to_bits())));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        if e.vcall(actor, 0x360, &[]).bool() {
            let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
            if e.call(EFFECT_ITEM_ACTOR_VALUE, &args![item]).u32() == 0x10 {
                e.call(HANDLE_ENTRY_POINT, &args![0xcu32, actor, slot]);
            }
        }
        let value = x87_quiet_bits(e.mem.u32(slot.addr()));
        e.call(ACTIVE_EFFECT_ADJUST_EFFECTIVENESS, &args![effect, value]);
    });
}

// Typed from 00815d00
/// `MagicCaster::FindTargets` (Xbox PDB): applies the current spell. It
/// sets state 4 (`"Find Targets"`), finds the touch target (for touch or
/// poison spells: the caster's touch target, else the desired target when
/// it is within reach: `fMagicDefaultTouchDistance`, or the caster's own
/// reach (slot +0x380) unless the player touches an actor whose slot
/// +0x214 is 9, times the scaled caster scale), collects the targets around
/// it or the actor caster (`00818ce0`), then creates an active effect for
/// each effect item (an enchantment's only when valid for the source),
/// scales it by the caster's effectiveness (plain spells, all or only
/// hostile effects), the alchemy actor values and entry points (alchemy
/// items) or the ingredient's magnitude and duration (ingredients), marks
/// the secondary effects, and applies it to the caster (self range), to
/// the touch target and its area, or to the actor caster's area (touch
/// range); then runs the explosion (with its effect shader and
/// `SpecialIdle_AreaEffect` idle, scaled by `fMagicAreaScale` within its
/// minimum and maximum) or the actor explosion of a lethal touch effect,
/// fires the projectile for target effects or advances the caster's skill
/// on a hit, releases the actor-value effect model, clears the current
/// spell, desired target and state, and checks addiction for alchemy.
/// `value` is passed on to the ingredient computations; `mark` sets
/// flags 4 and 0x10 on each effect.
pub fn magic_caster_find_targets(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    source: u32,
    mark: u8,
    effectiveness: f32,
    hostile_only: u8,
) {
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    if spell == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0081_8af0,
        fn_00818af0(e, this, 4, TEXT_FIND_TARGETS)
    );
    let caster_ref = e.vcall(this.addr(), 0x2c, &[]).u32();
    let actor = actor_of(e, this);
    let mut touch_target = 0u32;
    let is_alchemy = e.vcall(spell, 0x18, &[]).u32() == 7;
    let poison = is_alchemy
        && e.call(CAN_BE_POISON, &args![spell.wrapping_add(0xc)])
            .bool();
    let alchemy = if is_alchemy {
        rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM)
    } else {
        0
    };
    if e.call(HAS_TOUCH_EFFECT, &args![spell.wrapping_add(0xc)])
        .bool()
        || poison
    {
        let mut blocked = if source != 0 {
            e.call(SOURCE_KIND, &args![source]).u32() == 0x29
        } else {
            false
        };
        if !blocked && e.vcall(spell, 0x18, &[]).u32() == 6 {
            let enchantment = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ENCHANTMENT_ITEM);
            if enchantment != 0 {
                blocked = e.call(ENCHANTMENT_MOVE_MODE, &args![enchantment]).u32() == 2;
            }
        }
        if !blocked && (actor != 0 || e.vcall(this.addr(), 0x44, &[]).u32() == 0) {
            // Seam (JIP's H23, `CastSpellHook` at `0x815EE6`): words: the caster; an answer other
            // than 0 asks the caster's `+0x44` slot instead of `+0x18` (the cast without the
            // animation).
            let slot = match e.site(0x0081_5ee6, &[this.addr()]) {
                Some(answer) if answer != 0 => 0x44,
                _ => 0x18,
            };
            touch_target = e.vcall(this.addr(), slot, &[]).u32();
        }
        if touch_target == 0 {
            touch_target = e.vcall(this.addr(), 0x44, &[]).u32();
            if touch_target != 0
                && source == 0
                && !blocked
                && e.vcall(touch_target, 0x4, &[]).u32() != 0
            {
                let mut reach = x87_quiet_bits(setting_value(e, TOUCH_DISTANCE));
                if e.vcall(caster_ref, 0x100, &[]).bool() {
                    let own_reach = if caster_ref == e.global::<u32>(PLAYER) {
                        true
                    } else {
                        let other = e.vcall(touch_target, 0x4, &[]).u32();
                        if e.vcall(other, 0x100, &[]).bool() {
                            let other = e.vcall(touch_target, 0x4, &[]).u32();
                            e.vcall(other, 0x214, &[]).u32() != 9
                        } else {
                            true
                        }
                    };
                    if own_reach {
                        reach = x87_store32(e.vcall(caster_ref, 0x380, &[]).f64());
                    }
                }
                let scale = x87_store32(e.call(GET_SCALE, &args![caster_ref]).f64());
                let factor = e.call(SCALE_FACTOR, &args![1.0f32.to_bits(), scale]).f64();
                reach = x87_store32(x87_mul(factor, x87_m32(reach)));
                let other = e.vcall(touch_target, 0x4, &[]).u32();
                let distance = e
                    .call(
                        DISTANCE_BETWEEN_FACING_ACTORS,
                        &args![caster_ref, other, 0u32],
                    )
                    .f64();
                // `FCOMPP; TEST AH,5; JP`: cleared only when below.
                if x87_m32(reach) < distance {
                    touch_target = 0;
                }
            }
        }
    }
    let mut release_model = false;
    let node = e.vcall(this.addr(), 0x30, &[]).u32();
    if node != 0 && e.call(0x0045_3470, &args![node]).u32() != 0 && source == 0 {
        release_model = true;
    }
    let target_ref = if touch_target != 0 {
        e.vcall(touch_target, 0x4, &[]).u32()
    } else {
        0
    };
    let mut hit = false;
    let ingredient = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
    let list_of_effects = spell.wrapping_add(0xc);
    let self_effect = e
        .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 0u32, 0u32])
        .u32();
    let touch_effect = e
        .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 1u32, 0u32])
        .u32();
    let spell_item = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
    e.with_stack(8, |e, list| {
        e.call(LOCAL_LIST_CONSTRUCT, &args![list]);
        e.call(LOCAL_LIST_REMOVE_ALL, &args![list]);
        let collect_around = |e: &mut Engine, center: u32| {
            let position = e.vcall(center, 0x1f4, &[]).u32();
            let x = e.mem.u32(position);
            let y = e.mem.u32(position.wrapping_add(4));
            let z = e.mem.u32(position.wrapping_add(8));
            typed_call!(
                FAMILY,
                0x0081_8ce0,
                fn_00818ce0(e, this, spell, 1, x, y, z, list.addr())
            );
        };
        if target_ref != 0 {
            collect_around(e, target_ref);
        } else if actor != 0
            && spell_item != 0
            && e.call(SPELL_HAS_FLAG, &args![spell_item, 0x80u32]).bool()
        {
            collect_around(e, actor);
        }
        let mut effect_node = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0xc)
        };
        while effect_node != 0 {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, effect_node.wrapping_add(4))
            );
            let mut effect_item = e.mem.u32(slot);
            if effect_item != 0 && e.vcall(spell, 0x18, &[]).u32() == 6 && source != 0 {
                let setting = e.call(EFFECT_ITEM_SETTING, &args![effect_item]).u32();
                let valid = e
                    .call(
                        IS_VALID_EFFECT_FOR_ENCHANTMENT,
                        &args![source, 0u32, setting, 0u32],
                    )
                    .bool();
                if !valid {
                    effect_item = 0;
                }
            }
            if effect_item != 0 {
                let active = e
                    .vcall(this.addr(), 0x4c, &args![spell, effect_item, source])
                    .u32();
                let active_item =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                let active_setting = e.call(EFFECT_ITEM_SETTING, &args![active_item]).u32();
                let duration = x87_store32(e.call(SETTING_DURATION, &args![active_setting]).f64());
                if mark != 0 {
                    e.call(ACTIVE_EFFECT_SET_FLAG, &args![active, 4u32]);
                    e.call(ACTIVE_EFFECT_SET_FLAG, &args![active, 0x10u32]);
                }
                match e.vcall(spell, 0x18, &[]).u32() {
                    0 => {
                        // The exe tests `hostile_only` a second time before
                        // `IsHostile`; that test can only pass here.
                        let apply = if hostile_only == 0 {
                            true
                        } else {
                            let item =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                            e.call(EFFECT_ITEM_IS_HOSTILE, &args![item]).bool()
                        };
                        if apply {
                            let modifier = e
                                .vcall(this.addr(), 0x3c, &args![0u32, 0.0f32.to_bits()])
                                .f64();
                            let adjusted =
                                x87_store32(x87_mul(modifier, x87_m32(effectiveness.to_bits())));
                            e.call(ACTIVE_EFFECT_ADJUST_EFFECTIVENESS, &args![active, adjusted]);
                        }
                    }
                    7 => 'alchemy: {
                        if !jip_alchemy_skills(e, alchemy, active, actor, effectiveness) {
                            if alchemy != 0
                                && e.call(ALCHEMY_HAS_FLAG, &args![alchemy, 4u32]).bool()
                            {
                                alchemy_adjust(
                                    e,
                                    actor,
                                    active,
                                    ALCHEMY_MAGNITUDE_SCALE,
                                    effectiveness,
                                );
                            }
                            if alchemy != 0
                                && e.call(ALCHEMY_HAS_FLAG, &args![alchemy, 2u32]).bool()
                            {
                                let item = typed_call!(
                                    leaf::FAMILY,
                                    0x0084_e3a0,
                                    leaf::word_at_c(e, active)
                                );
                                if e.call(EFFECT_ITEM_ACTOR_VALUE, &args![item]).u32() != 0x36 {
                                    alchemy_adjust(
                                        e,
                                        actor,
                                        active,
                                        ALCHEMY_DURATION_SCALE,
                                        effectiveness,
                                    );
                                    break 'alchemy;
                                }
                            }
                        }
                        if alchemy != 0 && e.call(ALCHEMY_HAS_FLAG, &args![alchemy, 2u32]).bool() {
                            let item =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                            if e.call(EFFECT_ITEM_ACTOR_VALUE, &args![item]).u32() == 0x36 {
                                let factor = e.with_stack(4, |e, slot| {
                                    e.mem.set_u32(slot.addr(), 1.0f32.to_bits());
                                    e.call(HANDLE_ENTRY_POINT, &args![0x2cu32, actor, slot]);
                                    e.mem.u32(slot.addr())
                                });
                                let adjusted = x87_store32(x87_mul(
                                    x87_m32(effectiveness.to_bits()),
                                    x87_m32(factor),
                                ));
                                e.call(
                                    ACTIVE_EFFECT_ADJUST_EFFECTIVENESS,
                                    &args![active, adjusted],
                                );
                            }
                        }
                    }
                    8 => {
                        if ingredient != 0
                            && e.vcall(ingredient.wrapping_add(0x3c), 0x4, &[]).bool()
                        {
                            e.call(
                                ACTIVE_EFFECT_SET_MAGNITUDE,
                                &args![active, 1.0f32.to_bits()],
                            );
                        } else {
                            let flags = e.call(ACTIVE_EFFECT_FLAGS, &args![active]).u32();
                            e.with_stack(8, |e, pair| {
                                // `pair` + 0 is the duration result, + 4 the
                                // magnitude result (`EBP-0x84`, `EBP-0x80`).
                                let first = pair;
                                let second = pair.byte_add(4);
                                e.mem.set_u32(first.addr(), 0.0f32.to_bits());
                                e.mem.set_u32(second.addr(), 0.0f32.to_bits());
                                let value = x87_quiet_bits(value.to_bits());
                                let has = |e: &mut Engine, bit: u32| {
                                    e.call(SETTING_HAS_FLAG, &args![flags, bit]).bool()
                                };
                                'computed: {
                                    if !has(e, 0x80) && !has(e, 0x100) {
                                        e.call(
                                            MAGNITUDE_AND_DURATION,
                                            &args![
                                                first, second, duration, value, 6u32, 0u32, 0u32,
                                                0u32, 0u32, 0u32
                                            ],
                                        );
                                        break 'computed;
                                    }
                                    if !has(e, 0x80) && has(e, 0x100) {
                                        e.call(
                                            MAGNITUDE_ONLY,
                                            &args![
                                                second, duration, value, 6u32, 0u32, 0u32, 0u32,
                                                0u32, 0u32
                                            ],
                                        );
                                        break 'computed;
                                    }
                                    if has(e, 0x80) && !has(e, 0x100) {
                                        e.call(
                                            DURATION_ONLY,
                                            &args![
                                                first, duration, value, 6u32, 0u32, 0u32, 0u32,
                                                0u32, 0u32
                                            ],
                                        );
                                    }
                                }
                                let one = 1.0f32.to_bits();
                                let magnitude = x87_quiet_bits(e.mem.u32(second.addr()));
                                let magnitude =
                                    x87_store32(e.call(AT_LEAST, &args![magnitude, one]).f64());
                                e.mem.set_u32(second.addr(), magnitude);
                                let time = x87_quiet_bits(e.mem.u32(first.addr()));
                                let time = x87_store32(e.call(AT_LEAST, &args![time, one]).f64());
                                e.mem.set_u32(first.addr(), time);
                                let magnitude = x87_quiet_bits(e.mem.u32(second.addr()));
                                e.call(ACTIVE_EFFECT_SET_MAGNITUDE, &args![active, magnitude]);
                                let time = x87_quiet_bits(e.mem.u32(first.addr()));
                                e.call(ACTIVE_EFFECT_SET_DURATION, &args![active, time]);
                            });
                        }
                    }
                    _ => {}
                }
                let range = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect_item));
                if range == 0 && !poison {
                    if effect_item != self_effect {
                        flag_secondary(e, active);
                    }
                    if e.vcall(this.addr(), 0x38, &args![active]).bool() {
                        hit = true;
                    }
                } else if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect_item))
                    == 1
                    || poison
                {
                    let costliest = if poison { self_effect } else { touch_effect };
                    if effect_item != costliest {
                        flag_secondary(e, active);
                    }
                    if touch_target != 0 {
                        let x = e.global::<u32>(DEFAULT_POINT);
                        let y = e.global::<u32>(DEFAULT_POINT + 4);
                        let z = e.global::<u32>(DEFAULT_POINT + 8);
                        if typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, touch_target, x, y, z, spell, active, 0)
                        ) & 0xff
                            != 0
                        {
                            hit = true;
                        }
                        if e.call(EFFECT_ITEM_GET_AREA, &args![effect_item]).i32() > 0
                            && target_ref != 0
                            && find_in_area(e, this, spell, active, target_ref, touch_target, list)
                        {
                            hit = false;
                        }
                    } else if !poison
                        && spell_item != 0
                        && e.call(SPELL_HAS_FLAG, &args![spell_item, 0x80u32]).bool()
                        && e.call(EFFECT_ITEM_GET_AREA, &args![effect_item]).i32() > 0
                        && actor != 0
                        && find_in_area(e, this, spell, active, actor, touch_target, list)
                    {
                        hit = false;
                    }
                }
                if active != 0 {
                    e.vcall(active, 0x0, &args![1u32]);
                }
            }
            if e.vcall(spell, 0x18, &[]).u32() == 8 {
                effect_node = 0;
            } else {
                let next = typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, effect_node.wrapping_add(4))
                );
                effect_node = if next != 0 { next.wrapping_sub(4) } else { 0 };
            }
        }
        let av_setting = e.call(GET_AV_EFFECT, &args![spell, 0u32]).u32();
        let explosion = e
            .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 1u32, 1u32])
            .u32();
        let spell_area =
            spell_item != 0 && e.call(SPELL_HAS_FLAG, &args![spell_item, 0x80u32]).bool();
        let center = if target_ref != 0 {
            target_ref
        } else if actor != 0 && spell_area {
            actor
        } else {
            0
        };
        if center != 0 {
            e.with_stack(0xc, |e, point| {
                // `006815c0` run on the stack point (its result is unused).
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                let magic_node = if actor != 0 && source == 0 {
                    e.vcall(actor.wrapping_add(0x88), 0x30, &[]).u32()
                } else {
                    0
                };
                let position = if magic_node != 0 {
                    e.call(0x0045_bb80, &args![magic_node]).u32()
                } else {
                    e.vcall(center, 0x1f4, &[]).u32()
                };
                for i in 0..3u32 {
                    let word = e.mem.u32(position.wrapping_add(i * 4));
                    e.mem.set_u32(point.addr() + i * 4, word);
                }
                let x = e.mem.u32(point.addr());
                let y = e.mem.u32(point.addr() + 4);
                let z = e.mem.u32(point.addr() + 8);
                if explosion != 0 {
                    let location = e.call(LOCATION, &args![center]).u32();
                    typed_call!(
                        FAMILY,
                        0x0081_7b90,
                        magic_caster_do_explosion(
                            e,
                            this,
                            x,
                            y,
                            z,
                            location,
                            spell,
                            explosion,
                            list.addr(),
                            1.0,
                            1.0
                        )
                    );
                    if av_setting != 0
                        && e.call(0x0048_cee0, &args![av_setting.wrapping_add(0x18)])
                            .u32()
                            != 0
                    {
                        area_effect_shader(e, center, av_setting, explosion, [x, y, z]);
                    }
                } else if e.vcall(center, 0x100, &[]).bool() && touch_effect != 0 {
                    let setting = e.call(EFFECT_ITEM_SETTING, &args![touch_effect]).u32();
                    if e.call(SETTING_HAS_FLAG, &args![setting, 0x2000_0000u32])
                        .bool()
                    {
                        let target = if center != 0 {
                            center.wrapping_add(0x94)
                        } else {
                            0
                        };
                        if typed_call!(
                            FAMILY,
                            0x0081_7970,
                            magic_caster_check_will_kill(e, this, target, spell)
                        ) {
                            let cost = x87_store32(
                                e.call(EFFECT_ITEM_GET_RAW_COST, &args![touch_effect]).f64(),
                            );
                            typed_call!(
                                FAMILY,
                                0x0081_8310,
                                magic_caster_explode_actor(
                                    e,
                                    this,
                                    center,
                                    x,
                                    y,
                                    z,
                                    touch_effect,
                                    f32::from_bits(cost)
                                )
                            );
                        }
                    }
                }
            });
        }
        e.call(LOCAL_LIST_REMOVE_ALL, &args![list]);
        if e.call(HAS_TARGET_EFFECT, &args![spell.wrapping_add(0xc)])
            .bool()
        {
            typed_call!(FAMILY, 0x0081_8610, magic_caster_fire_projectile(e, this));
        } else if hit
            && actor != 0
            && (e.vcall(spell, 0x18, &[]).u32() == 0 || e.vcall(spell, 0x18, &[]).u32() == 5)
        {
            let skill = e
                .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                .u32();
            e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32.to_bits()]);
        }
        if release_model
            && av_setting != 0
            && e.call(0x0048_cee0, &args![av_setting.wrapping_add(0x18)])
                .u32()
                != 0
        {
            let model = e.vcall(av_setting.wrapping_add(0x18), 0x14, &[]).u32();
            let loader = e.global::<u32>(0x011c_3b3c);
            e.call(0x0044_5300, &args![loader, model, 0u32, 1u32]);
        }
        e.vcall(this.addr(), 0x40, &args![0u32]);
        e.vcall(this.addr(), 0x48, &args![0u32]);
        typed_call!(FAMILY, 0x0081_8af0, fn_00818af0(e, this, 0, 0));
        if is_alchemy && actor != 0 {
            let alchemy = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
            if alchemy != 0 {
                e.call(CHECK_ADDICTION, &args![actor.wrapping_add(0x94), alchemy]);
            }
        }
        e.call(LOCAL_LIST_DESTRUCT, &args![list]);
    });
}

/// `FindTargets`' explosion effect shader: the direction from the
/// center's angles, the shader started at `position` with the effect
/// setting's model, the `SpecialIdle_AreaEffect` idle, and the shader
/// node scaled by the explosion's area times `fMagicAreaScale` within
/// `fMagicAreaScaleMin`..`fMagicAreaScaleMax`.
fn area_effect_shader(
    e: &mut Engine,
    center: u32,
    av_setting: u32,
    explosion: u32,
    position: [u32; 3],
) {
    e.with_stack(0xc, |e, direction| {
        let angles = e.call(ANGLES, &args![center]).u32();
        let negated = x87_quiet_bits(e.mem.u32(angles)) ^ 0x8000_0000;
        let first = x87_store32(e.call(ANGLE_FIRST, &args![negated]).f64());
        let angles = e.call(ANGLES, &args![center]).u32();
        let negated = x87_quiet_bits(e.mem.u32(angles)) ^ 0x8000_0000;
        let second = e.call(ANGLE_SECOND, &args![negated]).f64();
        let second = x87_store32(-second);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, second, first, 0.0f32.to_bits())
        );
        let model = e.vcall(av_setting.wrapping_add(0x18), 0x14, &[]).u32();
        let location = e.call(LOCATION, &args![center]).u32();
        let dx = e.mem.u32(direction.addr());
        let dy = e.mem.u32(direction.addr() + 4);
        let dz = e.mem.u32(direction.addr() + 8);
        let one = 1.0f32.to_bits();
        let shader = e
            .call(
                START_EFFECT_SHADER,
                &args![
                    location,
                    one,
                    model,
                    dx,
                    dy,
                    dz,
                    position[0],
                    position[1],
                    position[2],
                    one,
                    7u32,
                    0u32
                ],
            )
            .u32();
        e.call(SET_IDLE, &args![shader, TEXT_SPECIAL_IDLE_AREA_EFFECT]);
        if e.call(SHADER_NODE, &args![shader]).u32() != 0 {
            let area = e.call(EFFECT_ITEM_GET_AREA, &args![explosion]).i32();
            let scale = setting_value(e, AREA_SCALE);
            let mut size = x87_store32(x87_mul(x87_load32(scale), f64::from(area)));
            let maximum = setting_value(e, AREA_SCALE_MAX);
            // `FCOMPP; TEST AH,5; JP`: clamped when the maximum is below.
            if x87_load32(maximum) < x87_m32(size) {
                size = x87_quiet_bits(setting_value(e, AREA_SCALE_MAX));
            } else {
                let minimum = setting_value(e, AREA_SCALE_MIN);
                // `TEST AH,0x41; JNZ`: raised when the minimum is above.
                if x87_load32(minimum) > x87_m32(size) {
                    size = x87_quiet_bits(setting_value(e, AREA_SCALE_MIN));
                }
            }
            let node = e.call(SHADER_NODE, &args![shader]).u32();
            e.call(NODE_SET_SCALE, &args![node, size]);
        }
    });
}

// Typed from 00816f10
/// `MagicCaster::FindTargetsInArea` (Xbox PDB; `thiscall`, `RET 0x2C`: spell, active
/// effect, location, a point by value, the touch target, the projectile, the reference
/// list, a found flag's address, a scale). With a location and an area (the effect item's,
/// times the setting at `011d15e0` times the scale truncated): for each reference of the
/// list (stopping at an empty entry) whose magic target (slot +0x19C) exists, is not the
/// caster actor's, not the touch target, with 3D, within the area (`00572380`), not an
/// excluded actor, accepted by the projectile (slot +0x318) and hit
/// ([`fn_00817940`] with 1): the projectile's slot +0x308; and once (no touch target, not yet
/// found, an actor caster, spell type 0 or 5) the caster's skill advances (slot +0x480).
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_find_targets_in_area(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    effect: u32,
    location: u32,
    x: u32,
    y: u32,
    z: u32,
    touch_target: u32,
    projectile: u32,
    list: u32,
    found: u32,
    scale: f32,
) {
    if location == 0 {
        return;
    }
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
    let mut area = e.call(EFFECT_ITEM_GET_AREA, &args![item]).i32();
    if area <= 0 {
        return;
    }
    let factor = x87_mul(setting_load(e, AREA_FACTOR), x87_m32(scale.to_bits()));
    area = ftol(e, factor).wrapping_mul(area);
    let actor = actor_of(e, this);
    let mut already_found = e.mem.u8(found) != 0;
    e.with_stack(0x0c, |e, point| {
        let point = point.addr();
        for (i, word) in [x, y, z].iter().enumerate() {
            let at = u32::try_from(i).expect("three words");
            e.mem.set_u32(point.wrapping_add(4 * at), *word);
        }
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                return;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            if reference != 0 {
                let target = e.vcall(reference, 0x19c, &[]).u32();
                let target_actor = if target != 0 {
                    e.call(GET_TARGET_AS_ACTOR, &args![target]).u32()
                } else {
                    0
                };
                let is_caster = actor != 0 && target_actor == actor;
                if target != 0
                    && !is_caster
                    && target != touch_target
                    && e.vcall(reference, 0x1d0, &[]).u32() != 0
                {
                    let distance =
                        x87_store32(e.call(DISTANCE_TO_POINT, &args![reference, point]).f64());
                    // FCOMPP (the distance against the area) / TEST AH,0x41 / JP: within
                    // when below or equal.
                    let within = x87_load32(distance) <= f64::from(area);
                    if within
                        && !(target_actor != 0
                            && e.call(ACTOR_EXCLUDED, &args![target_actor]).bool())
                        && (projectile == 0
                            || e.vcall(projectile, 0x318, &args![target, effect]).bool())
                        && typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, target, x, y, z, spell, effect, 1)
                        ) & 0xff
                            != 0
                    {
                        if projectile != 0 {
                            e.vcall(projectile, 0x308, &args![target, effect]);
                        }
                        if touch_target == 0 && !already_found && actor != 0 {
                            let kind = e.vcall(spell, 0x18, &[]).u32();
                            if kind == 0 || e.vcall(spell, 0x18, &[]).u32() == 5 {
                                already_found = true;
                                e.mem.set_u8(found, 1);
                                let skill = e
                                    .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                                    .u32();
                                e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32]);
                            }
                        }
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`).
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;

// Typed from 00817160
/// `MagicCaster::FindTargets_ov2` (Xbox PDB; `thiscall`, `RET 0x28`: spell, location, a point
/// by value, the projectile, the reference hit, a word it never reads, effectiveness, scale):
/// a projectile's targets. The effectiveness is the caster's (slot +0x3C, for a spell of
/// type 0; `1.0` otherwise) times the argument; the targets near the point are collected
/// (`00818ce0` with range 2) into a local list. For each target-range effect item an active
/// effect is created (slot +0x4C), marked secondary unless it is the costliest, scaled, and
/// applied to the hit reference's magic target (when it is not the caster's, the projectile
/// accepts it and [`fn_00817940`] hits: the projectile caster's skill advances once for
/// spell types 0 and 5), then to the area ([`magic_caster_find_targets_in_area`]) and
/// deleted. Then, unless the projectile form's `004086a0` is 3: [`magic_caster_do_explosion`]
/// for the costliest area effect, or, for an actor hit by a costliest effect whose setting
/// has flag `0x20000000` and which would kill it ([`magic_caster_check_will_kill`]),
/// [`magic_caster_explode_actor`] with the effect's raw cost.
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_find_targets_ov2(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    location: u32,
    x: u32,
    y: u32,
    z: u32,
    projectile: u32,
    reference: u32,
    _unused_8: u32,
    effectiveness: f32,
    scale: f32,
) {
    let base = this.addr();
    let mut entry = if spell != 0 {
        spell.wrapping_add(0xc)
    } else {
        0
    };
    let factor = if e.vcall(spell, 0x18, &[]).u32() == 0 {
        x87_store32(e.vcall(base, 0x3c, &args![0u32, 0.0f32]).f64())
    } else {
        1.0f32.to_bits()
    };
    let factor = x87_store32(x87_mul(
        x87_load32(factor),
        x87_m32(effectiveness.to_bits()),
    ));
    let costliest = e
        .call(
            GET_COSTLIEST_EFFECT,
            &args![spell.wrapping_add(0xc), 2u32, 0u32],
        )
        .u32();
    e.with_stack(0x10, |e, locals| {
        let list = locals.addr();
        let found = list.wrapping_add(8);
        e.call(LOCAL_LIST_CONSTRUCT, &args![list]);
        e.call(LOCAL_LIST_REMOVE_ALL, &args![list]);
        typed_call!(
            FAMILY,
            0x0081_8ce0,
            fn_00818ce0(e, this, spell, 2, x, y, z, list)
        );
        e.mem.set_u8(found, 0);
        while entry != 0 {
            let item_slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, entry.wrapping_add(4))
            );
            let item = e.mem.u32(item_slot);
            if item != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == 2 {
                let effect = e.vcall(base, 0x4c, &args![spell, item, 0u32]).u32();
                if item != costliest {
                    flag_secondary(e, effect);
                }
                e.call(
                    ACTIVE_EFFECT_ADJUST_EFFECTIVENESS,
                    &args![effect, x87_quiet_bits(factor)],
                );
                if reference != 0
                    && e.vcall(reference, 0x19c, &[]).u32() != 0
                    && reference != e.vcall(base, 0x2c, &[]).u32()
                {
                    let accepted = projectile == 0 || {
                        let target = e.vcall(reference, 0x19c, &[]).u32();
                        e.vcall(projectile, 0x318, &args![target, effect]).bool()
                    };
                    if accepted {
                        let target = e.vcall(reference, 0x19c, &[]).u32();
                        if typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, target, x, y, z, spell, effect, 0)
                        ) & 0xff
                            != 0
                        {
                            let caster = e.call(PROJECTILE_CASTER, &args![projectile]).u32();
                            let actor = if caster != 0 {
                                actor_of(e, Ptr::new(caster))
                            } else {
                                0
                            };
                            let advance = if actor != 0
                                && e.mem.u8(found) == 0
                                && e.vcall(spell, 0x18, &[]).u32() == 0
                            {
                                true
                            } else {
                                e.vcall(spell, 0x18, &[]).u32() == 5
                            };
                            if advance {
                                e.mem.set_u8(found, 1);
                                let skill = e
                                    .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                                    .u32();
                                e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32]);
                            }
                        }
                    }
                }
                let target = if reference != 0 {
                    e.vcall(reference, 0x19c, &[]).u32()
                } else {
                    0
                };
                typed_call!(
                    FAMILY,
                    0x0081_6f10,
                    magic_caster_find_targets_in_area(
                        e,
                        this,
                        spell,
                        effect,
                        location,
                        x,
                        y,
                        z,
                        target,
                        projectile,
                        list,
                        found,
                        f32::from_bits(x87_quiet_bits(scale.to_bits()))
                    )
                );
                if effect != 0 {
                    e.vcall(effect, 0, &args![1u32]);
                }
            }
            let next = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, entry.wrapping_add(4))
            );
            entry = if next != 0 { next.wrapping_sub(4) } else { 0 };
        }
        let form = e.call(BASE_FORM, &args![projectile]).u32();
        let no_explosion = e.call(PROJECTILE_KIND_OF_FORM, &args![form]).u32() == 3;
        let area_effect = e
            .call(
                GET_COSTLIEST_EFFECT,
                &args![spell.wrapping_add(0xc), 2u32, 1u32],
            )
            .u32();
        if !no_explosion {
            if area_effect != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_7b90,
                    magic_caster_do_explosion(
                        e,
                        this,
                        x,
                        y,
                        z,
                        location,
                        spell,
                        area_effect,
                        list,
                        f32::from_bits(x87_quiet_bits(effectiveness.to_bits())),
                        f32::from_bits(x87_quiet_bits(scale.to_bits()))
                    )
                );
            } else if reference != 0 && e.vcall(reference, 0x100, &[]).bool() && costliest != 0 {
                let setting = e.call(EFFECT_ITEM_SETTING, &args![costliest]).u32();
                if e.call(SETTING_HAS_FLAG, &args![setting, 0x2000_0000u32])
                    .bool()
                {
                    let target = if reference != 0 {
                        reference.wrapping_add(0x94)
                    } else {
                        0
                    };
                    if typed_call!(
                        FAMILY,
                        0x0081_7970,
                        magic_caster_check_will_kill(e, this, target, spell)
                    ) {
                        let cost =
                            x87_store32(e.call(EFFECT_ITEM_GET_RAW_COST, &args![costliest]).f64());
                        typed_call!(
                            FAMILY,
                            0x0081_8310,
                            magic_caster_explode_actor(
                                e,
                                this,
                                reference,
                                x,
                                y,
                                z,
                                costliest,
                                f32::from_bits(cost)
                            )
                        );
                    }
                }
            }
        }
        e.call(LOCAL_LIST_REMOVE_ALL, &args![list]);
        e.call(LOCAL_LIST_DESTRUCT, &args![list]);
    });
}

/// `009185e0` (`thiscall`): the projectile's magic caster; `004fd400` its base form;
/// `004086a0` (`thiscall`): the projectile form's kind.
const PROJECTILE_CASTER: u32 = 0x0091_85e0;
const BASE_FORM: u32 = 0x004f_d400;
const PROJECTILE_KIND_OF_FORM: u32 = 0x0040_86a0;

/// [`magic_caster_get_touch_target`]'s test of one candidate against the best so far.
#[allow(clippy::too_many_arguments)]
fn consider_touch_candidate(
    e: &mut Engine,
    actor: u32,
    caster: u32,
    candidate: u32,
    reach: u32,
    best: &mut u32,
    best_distance: &mut u32,
) {
    let distance = e
        .call(
            DISTANCE_BETWEEN_FACING_ACTORS,
            &args![caster, candidate, 0u32],
        )
        .f64();
    // FCOMPP / TEST AH,1 / JNZ: on when the reach is not below (ordered).
    if !(x87_load32(reach) >= distance) {
        return;
    }
    e.with_stack(4, |e, out| {
        e.mem
            .set_u32(out.addr(), x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
        let reaches = if actor != 0 {
            e.call(ACTOR_REACHES, &args![actor, candidate, out]).bool()
        } else {
            true
        };
        let measured = e.mem.u32(out.addr());
        if reaches && x87_load32(*best_distance) >= x87_load32(measured) {
            *best = candidate;
            *best_distance = x87_quiet_bits(measured);
        }
    });
}

// Typed from 00817620
/// `MagicCaster::GetTouchTarget` (Xbox PDB): the nearest actor in reach: the reach is an
/// actor caster's slot +0x380 times its scale (or the setting at `011cf84c`); the
/// candidates are the player and every high actor (`00717e50`: alive by slot +0x22C, with
/// 3D, not the caster) within the reach (`009a64d0`) that the caster actor reaches
/// (`009a6ae0`) nearer than the best so far. Answers the best's magic target (+0x94), or
/// null. (An inner walk over a list the exe starts empty is translated as the exe has it.)
pub fn magic_caster_get_touch_target(e: &mut Engine, this: Ptr) -> u32 {
    let actor = actor_of(e, this);
    let reach = if actor != 0 {
        let own = e.vcall(actor, 0x380, &[]).f64();
        let scale = e.call(GET_SCALE, &args![actor]).f64();
        x87_store32(x87_mul(scale, own))
    } else {
        x87_store32(setting_load(e, DEFAULT_TOUCH_SETTING))
    };
    let caster = if actor != 0 {
        actor
    } else {
        e.vcall(this.addr(), 0x2c, &[]).u32()
    };
    let mut best = 0u32;
    let mut best_distance = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    let player = e.mem.u32(PLAYER);
    consider_touch_candidate(
        e,
        actor,
        caster,
        player,
        reach,
        &mut best,
        &mut best_distance,
    );
    let actors = e.call(HIGH_ACTORS, &args![PROCESS_LISTS]).u32();
    let mut index = 0u32;
    while index < e.call(ACTOR_COUNT, &args![actors, 0u32]).u32() {
        let item = e.call(ACTOR_AT, &args![actors, index]).u32();
        let mut candidate = if item != 0 && e.vcall(item, 0x100, &[]).bool() {
            item
        } else {
            0
        };
        let mut node = 0u32;
        while candidate != 0 {
            if candidate != caster
                && !e.vcall(candidate, 0x22c, &args![0u32]).bool()
                && e.vcall(candidate, 0x1d0, &[]).u32() != 0
            {
                consider_touch_candidate(
                    e,
                    actor,
                    caster,
                    candidate,
                    reach,
                    &mut best,
                    &mut best_distance,
                );
            }
            candidate = next_live_character(e, &mut node);
        }
        index = index.wrapping_add(1);
    }
    if best != 0 {
        best.wrapping_add(0x94)
    } else {
        0
    }
}

/// The exe's walk to the next `Character` of a list whose process is idle; the list starts
/// empty in both callers, so it answers null at once.
fn next_live_character(e: &mut Engine, node: &mut u32) -> u32 {
    if *node == 0 {
        return 0;
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
    if e.mem.u32(item) == 0 {
        return 0;
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
    let reference = e.mem.u32(item);
    let mut candidate = rtti_cast(e, reference, TYPE_ACTOR, TYPE_CHARACTER);
    *node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, *node));
    while candidate != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, candidate));
        if process != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, candidate));
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
                return candidate;
            }
        }
        candidate = 0;
        if *node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
            let reference = e.mem.u32(item);
            candidate = rtti_cast(e, reference, TYPE_ACTOR, TYPE_CHARACTER);
        }
        if *node != 0 {
            *node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, *node));
        }
    }
    0
}

// Typed from 00818ce0
/// Unnamed in the engine map (`thiscall`, `RET 0x18`: spell, range, a point by value, the
/// target list): collects the targets of the spell's largest area of that range (times the
/// setting at `011d15e0`) around the point: each high actor and the player within it (with
/// 3D, a magic target, not the caster actor, not excluded) that the explosion's line of
/// sight reaches ([`magic_caster_run_explosion_los_pick`]; not asked for a spell with flag
/// 0x10) is added (`005ae3d0`, as a `MobileObject` cast to `Actor`). (An inner walk over a
/// list the exe starts empty is translated as the exe has it.)
#[allow(clippy::too_many_arguments)]
pub fn fn_00818ce0(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    range: u32,
    x: u32,
    y: u32,
    z: u32,
    list: u32,
) {
    if list == 0 {
        return;
    }
    let mut largest = 0i32;
    let mut entry = if spell != 0 {
        spell.wrapping_add(0xc)
    } else {
        0
    };
    while entry != 0
        && !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, entry.wrapping_add(4))
        )
    {
        let item_slot = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, entry.wrapping_add(4))
        );
        let item = e.mem.u32(item_slot);
        if item != 0
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == range
            && e.call(EFFECT_ITEM_GET_AREA, &args![item]).i32() > largest
        {
            largest = e.call(EFFECT_ITEM_GET_AREA, &args![item]).i32();
        }
        let next = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, entry.wrapping_add(4))
        );
        entry = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
    if largest == 0 {
        return;
    }
    let spell_item = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
    let no_sight = spell_item != 0 && e.call(SPELL_HAS_FLAG, &args![spell_item, 0x10u32]).bool();
    let radius = x87_store32(x87_mul(setting_load(e, AREA_FACTOR), f64::from(largest)));
    let caster_actor = actor_of(e, this);
    let actors = e.call(HIGH_ACTORS, &args![PROCESS_LISTS]).u32();
    e.with_stack(0x10, |e, locals| {
        let point = locals.addr();
        let slot = point.wrapping_add(0xc);
        for (i, word) in [x, y, z].iter().enumerate() {
            let at = u32::try_from(i).expect("three words");
            e.mem.set_u32(point.wrapping_add(4 * at), *word);
        }
        let mut index = 0u32;
        while index < e.call(ACTOR_COUNT, &args![actors, 0u32]).u32() {
            let mut item = e.call(ACTOR_AT, &args![actors, index]).u32();
            let mut node = 0u32;
            while item != 0 {
                let target = e.vcall(item, 0x19c, &[]).u32();
                let actor = rtti_cast(e, item, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
                let is_caster = caster_actor != 0 && actor == caster_actor;
                if target != 0 && !is_caster && e.vcall(item, 0x1d0, &[]).u32() != 0 {
                    let distance =
                        x87_store32(e.call(DISTANCE_TO_POINT, &args![item, point]).f64());
                    // FCOMPP (the radius against the distance) / TEST AH,1 / JNZ: on when
                    // not below.
                    if x87_load32(radius) >= x87_load32(distance)
                        && !(actor != 0 && e.call(ACTOR_EXCLUDED, &args![actor]).bool())
                        && (no_sight
                            || typed_call!(
                                FAMILY,
                                0x0081_90d0,
                                magic_caster_run_explosion_los_pick(e, this, x, y, z, actor)
                            ))
                    {
                        e.mem.set_u32(slot, actor);
                        e.call(LIST_ADD, &args![list, slot]);
                    }
                }
                item = next_live_character(e, &mut node);
            }
            index = index.wrapping_add(1);
        }
        let player = e.mem.u32(PLAYER);
        if player == caster_actor || e.vcall(player, 0x1d0, &[]).u32() == 0 {
            return;
        }
        let player = e.mem.u32(PLAYER);
        let distance = x87_store32(e.call(DISTANCE_TO_POINT, &args![player, point]).f64());
        if !(x87_load32(radius) >= x87_load32(distance)) {
            return;
        }
        let player = e.mem.u32(PLAYER);
        if e.call(ACTOR_EXCLUDED, &args![player]).bool() {
            return;
        }
        let player = e.mem.u32(PLAYER);
        if no_sight
            || typed_call!(
                FAMILY,
                0x0081_90d0,
                magic_caster_run_explosion_los_pick(e, this, x, y, z, player)
            )
        {
            let player = e.mem.u32(PLAYER);
            e.mem.set_u32(slot, player);
            e.call(LIST_ADD, &args![list, slot]);
        }
    });
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_5d00,
            magic_caster_find_targets(Ptr, f32, u32, u8, f32, u8)
        ),
        entry!(
            0x0081_6f10,
            magic_caster_find_targets_in_area(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32
            )
        ),
        entry!(
            0x0081_7160,
            magic_caster_find_targets_ov2(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, f32, f32)
        ),
        entry!(0x0081_7620, magic_caster_get_touch_target(Ptr) -> u32),
        entry!(0x0081_8ce0, fn_00818ce0(Ptr, u32, u32, u32, u32, u32, u32)),
    ]
}
