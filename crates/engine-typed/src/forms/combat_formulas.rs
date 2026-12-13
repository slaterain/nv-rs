//! `CombatFormulas`' unit (the Xbox PDB's `combatformulas` source unit, `00644520` to `00647920`,
//! with `00525ae0`): the combat style's block, attack, power attack and dodge scores and its field
//! getters, the weapon damage (`CalcWeaponDamage`, its display figure, the hand to hand damage),
//! the rate of fire and the shots a second, the damage figure for the combat rating, the
//! knock-down and knock-back, the arrow gravity and the death force, the limb and arm conditions,
//! the gun spread, the dismemberment roll, the V.A.T.S. chance to hit, the jam settings, the
//! strength and skill penalties and the explosion power. Three stay translated, as JIP LN NVSE
//! replaces them (`overridable.tsv`): the damage to the weapon (`00646260`), `CalcArmorRating`
//! (`00646360`) and the weapon condition's damage factor (`00646d00`); those are called by
//! address. `006450c0`, the melee test, is the game update family's (`readers::is_melee`).
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers (the
//! floats `HandleEntryPoint` and the mod effect test update, the clamped words). Natives are called
//! with `typed_call!`, the folded getters the unit borrows from other classes too (`00408840`,
//! `0040ebd0`, `00404010`, `0045cd80`, `00525430`, `00566950`, `005f2370`, `005f2440`,
//! `005f3780`, `00663b60`, `006b05d0`, `006ca4e0`, `006d2c40`, `006d6d90`, `00798420`,
//! `0084d030`, `008d85e0`, `00923000`, `00950a60`), `__RTDynamicCast` and `_ftol2_sse`. Called by
//! address: what has no native body and the overridable addresses (`00525980`, `00525a90`,
//! `004bda70`, `00646d00`). Virtual calls stay
//! virtual. The one-line bodies are done in place: a float setting's value (`00403e20`, the
//! setting's +4) and an integer setting's (`0043d4d0`, the same) for the fixed settings, and the
//! form type (`00401170`, the byte at +4).
//!
//! **Which thread.** Main, and the AI threads for the combat scores. The float code is the exe's
//! x87 arithmetic under the running thread's control word ([`x87_add`], [`x87_sub`], [`x87_mul`],
//! [`x87_div`]), each `FSTP dword` the float the exe stores ([`x87_store32`]); a float the exe
//! loads with `FLD` is quiet ([`x87_load32`]), one it takes as an operand is not ([`x87_m32`]).
//! The truncations are the exe's `FISTP` under the chopping control word it sets
//! ([`x87_fistp64_chop`]) or the C runtime's typed `_ftol2_sse`.

use super::FAMILY;
use crate::{ai, animation, crt, draw_f, facegen, game_update, interface, pathing, scripts};
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits,
    x87_store32, x87_sub, X87Ext,
};
use engine_core::{args, typed_call, Engine, Ptr};
use std::cmp::Ordering::{Equal, Greater, Less};

// ---- callees by address ----
/// `rand()`'s wrapper.
const RANDOM: u32 = 0x0048_7f50;
/// `BGSEntryPoint::HandleEntryPoint` (`cdecl`: the entry point, its forms, the float it updates).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The damage figure (13 words, translated by address in its own unit).
const DAMAGE_FIGURE: u32 = 0x0064_5380;
/// A perk entry's float (`cdecl(entry, form, float)`).
const APPLY_PERK_ENTRY_FLOAT: u32 = 0x0059_a030;
/// `RandomFloat(low, high)`.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// A float rounded (`00476b20`).
const ROUND_FLOAT: u32 = 0x0047_6b20;
/// The clamps of the word a pointer addresses (`cdecl(&word, low, high)`): signed, unsigned.
const CLAMP_INT: u32 = 0x0064_7ba0;
const CLAMP_UINT: u32 = 0x0064_7bd0;
/// The weapon's current ammunition (`thiscall(weapon, holder)`; JIP LN may replace it) and its
/// ammunition object (`00525a90`, the same).
const WEAPON_CURRENT_AMMO: u32 = 0x0052_5980;
const WEAPON_AMMO_OBJECT: u32 = 0x0052_5a90;
/// The weapon's projectiles a shot (`thiscall(weapon, mod, 0, actor)`, a byte).
const WEAPON_PROJECTILES: u32 = 0x0052_5b20;
/// The weapon's flag byte +0x100 bit 1 test, and its spread (`thiscall(weapon, 0)`).
const WEAPON_FLAG_2: u32 = 0x0052_4b40;
const WEAPON_SPREAD: u32 = 0x0052_4b80;
/// The weapon's type (signed byte +0xf4).
const WEAPON_TYPE: u32 = 0x0044_6390;
/// The weapon type tests: 3 to 13, 3 to 9, thrown.
const WEAPON_IS_GUN: u32 = 0x004c_0c30;
const WEAPON_IS_GUN_3_TO_9: u32 = 0x004c_0c60;
const WEAPON_IS_THROWN: u32 = 0x004c_0bf0;
/// The weapon's skill requirement (`008d8160`), its float getters `008d1eb0` and `00821640`, its
/// speed (`004e4620`, +0xf8), its mod effect value (`thiscall(weapon, effect, 0)`), its clip
/// (`thiscall(weapon, mod)`), its class (`00522c80`).
const WEAPON_SKILL_REQUIREMENT: u32 = 0x008d_8160;
const WEAPON_FLOAT_8D1EB0: u32 = 0x008d_1eb0;
const WEAPON_FLOAT_821640: u32 = 0x0082_1640;
const WEAPON_SPEED: u32 = 0x004e_4620;
const WEAPON_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const WEAPON_CLIP_ROUNDS: u32 = 0x004f_e160;
const WEAPON_CLASS: u32 = 0x0052_2c80;
/// The inventory entry's mod effect tests: with its value (`004bd8d0`), and the plain one (JIP LN
/// may replace it).
const ITEM_MOD_EFFECT_VALUE: u32 = 0x004b_d8d0;
const ITEM_HAS_MOD_EFFECT: u32 = 0x004b_da70;
/// The weapon's attack animation groups and their lookups (`00645dc0`).
const WEAPON_ATTACK_GROUP: u32 = 0x0051_e2a0;
const WEAPON_ATTACK_GROUP_2: u32 = 0x0051_f5f0;
const ANIMATIONS_FIND_GROUP: u32 = 0x0049_5740;
const ANIMATIONS_SEQUENCE: u32 = 0x0049_6500;
/// The table of the weapon types' animation entries.
const WEAPON_TYPE_ANIMATIONS: u32 = 0x0118_a838;
/// The ammunition's value word (`004fd3c0`), the factor of it (`006479e0`), the projectile's byte
/// (`005dc980`), an actor's ammunition (`008a7f80`), the dismemberment override (`008a16b0`), the
/// reference's flag test (`00452370`), the tangent (`0057dd70`).
const AMMO_VALUE: u32 = 0x004f_d3c0;
const AMMO_FACTOR: u32 = 0x0064_79e0;
const PROJECTILE_BYTE: u32 = 0x005d_c980;
const ACTOR_AMMO: u32 = 0x008a_7f80;
const DISMEMBER_OVERRIDE: u32 = 0x008a_16b0;
const REFERENCE_FLAG_TEST: u32 = 0x0045_2370;
const TANGENT: u32 = 0x0057_dd70;
/// An actor value (`thiscall(owner, index)`, a float in `ST0`; `0066ef20` an integer).
const ACTOR_VALUE: u32 = 0x0066_ef50;
const ACTOR_VALUE_INT: u32 = 0x0066_ef20;
/// The weapon condition's damage factor (JIP LN replaces it).
const CONDITION_DAMAGE_FACTOR: u32 = 0x0064_6d00;
/// The combat style's getters of other classes' units (folded bodies, one field each).
const STYLE_POWER_ATTACK_CHANCE: u32 = 0x0055_24b0;
const STYLE_BLOCK_SKILL_MULT: u32 = 0x0088_5d70;
const STYLE_BLOCK_DURING_ATTACK_MULT: u32 = 0x009a_5480;
const STYLE_BLOCK_NO_ATTACK_MULT: u32 = 0x004e_45e0;
const STYLE_ATTACK_HAND_BONUS: u32 = 0x0051_b8e0;
const STYLE_ATTACK_SKILL_BASE: u32 = 0x004e_4600;
const STYLE_ATTACK_SKILL_MULT: u32 = 0x0096_6a20;
const STYLE_ATTACK_NO_ATTACK_MULT: u32 = 0x004e_4620;
const STYLE_DODGE_SPEED_BASE: u32 = 0x0099_e040;
const STYLE_DODGE_FATIGUE_BASE: u32 = 0x0048_ee50;
const STYLE_DODGE_NO_ATTACK_MULT: u32 = 0x009a_1260;
const STYLE_DODGE_BACK_DURING_ATTACK_MULT: u32 = 0x0045_36e0;
const STYLE_DODGE_BACK_NO_ATTACK_MULT: u32 = 0x0045_3700;
const STYLE_DODGE_FORWARD_ATTACKING_MULT: u32 = 0x0097_9260;
const STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT: u32 = 0x0088_5bd0;

// ---- globals ----
/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The `ActorValueOwner` inside an actor.
const ACTOR_VALUE_OWNER: u32 = 0xa4;
/// The type descriptors the casts name.
const TYPE_ACTOR_VALUE_OWNER: u32 = 0x0119_9c1c;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_REFERENCE: u32 = 0x0118_41cc;
/// The objects `00525430` and `0084d030` are asked about in `CalcWeaponDamage`.
const VATS_MODE: u32 = 0x011f_2250;
const MELEE_SCALE: u32 = 0x011f_6394;
/// The doubles and floats the code reads.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_THREE: u32 = 0x0102_1928;
const DOUBLE_TEN: u32 = 0x0102_0758;
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
const DOUBLE_THOUSAND: u32 = 0x0101_7b70;
const DOUBLE_TEN_THOUSAND: u32 = 0x0102_f078;
const DOUBLE_ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const DOUBLE_FORTY_EIGHT: u32 = 0x0103_57a0;
const DOUBLE_HUNDREDTH: u32 = 0x0101_6408;
const DOUBLE_FIVE_HUNDREDTHS: u32 = 0x0103_c7c8;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOUBLE_SPLIT_BEAM: u32 = 0x0105_1678;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
/// The V.A.T.S. log's texts.
const EMPTY_TEXT: u32 = 0x0101_1584;
const LOG_TWO_TEXTS: u32 = 0x0101_996c;
const LOG_GRENADE_TARGET: u32 = 0x0105_1878;
const LOG_DESTRUCTIBLE_TARGET: u32 = 0x0105_1860;
const LOG_OUT_OF_EXPLOSION_RANGE: u32 = 0x0105_1840;
const LOG_OUT_OF_THROWN_RANGE: u32 = 0x0105_181c;
const LOG_MOD_MAX_RANGE: u32 = 0x0105_17e4;
const LOG_ARM_CONDITION: u32 = 0x0105_17ac;
const LOG_BOUND_SIZE: u32 = 0x0105_1788;
const LOG_SPREAD_FACTOR: u32 = 0x0105_175c;
const LOG_TARGET_AREA: u32 = 0x0105_1720;
const LOG_GRENADE_CHANCE: u32 = 0x0105_16f4;
const LOG_MELEE_ASSUME_100: u32 = 0x0105_16d0;
const LOG_MELEE_OUT_OF_RANGE: u32 = 0x0105_16a8;
const LOG_STEALTH_BONUS: u32 = 0x0105_1688;
/// The log's variadic slot, and its two leading words.
const SLOT_LOG: u32 = 0x14;

// ---- game settings ----
const KNOCKDOWN_AGIL_MULT: u32 = 0x011c_e064;
const VATS_MAX_CHANCE: u32 = 0x011c_e10c;
const COMBAT_EXPLODE_PART_CHANCE: u32 = 0x011c_e2fc;
const DAMAGE_WEAPON_MULT: u32 = 0x011c_e2c0;
const AI_MELEE_WEAPON_MULT: u32 = 0x011c_e448;
const WEAP_STRENGTH_REQ_PENALTY: u32 = 0x011c_e534;
const CRIPPLED_ARMS_1H_SPREAD_PENALTY: u32 = 0x011c_e60c;
const KNOCKBACK_AGIL_BASE: u32 = 0x011c_e660;
const DAMAGE_POWER_ATTACK_BONUS: u32 = 0x011c_e678;
const VATS_DESTRUCTIBLE_MULT: u32 = 0x011c_e6fc;
const KNOCKDOWN_AGIL_BASE: u32 = 0x011c_e78c;
const KNOCKDOWN_CHANCE: u32 = 0x011c_e808;
const RUNNING_SPREAD_PENALTY: u32 = 0x011c_e830;
const BLOCK_SKILL_BASE: u32 = 0x011c_e840;
const VATS_SKILL_FACTOR: u32 = 0x011c_e99c;
const KNOCKBACK_AGIL_MULT: u32 = 0x011c_ea68;
const VATS_GRENADE_TARGET_AREA: u32 = 0x011c_eb20;
const MIN_GUN_SPREAD_VALUE: u32 = 0x011c_eb8c;
const KNOCKDOWN_CURRENT_HEALTH_THRESHOLD: u32 = 0x011c_ebc8;
const AI_MELEE_HAND_MULT: u32 = 0x011c_ec70;
const ARROW_GRAVITY_MULT: u32 = 0x011c_ec88;
const KNOCKDOWN_DAMAGE_MULT: u32 = 0x011c_ecd0;
const DAMAGE_SKILL_BASE: u32 = 0x011c_ece8;
const VATS_GRENADE_RANGE_MULT: u32 = 0x011c_ed00;
const UNAIMED_SPREAD_PENALTY: u32 = 0x011c_edd0;
const VATS_STEALTH_MULT: u32 = 0x011c_ee54;
const KNOCKDOWN_DAMAGE_BASE: u32 = 0x011c_eecc;
const CRIPPLED_ARMS_2H_SPREAD_PENALTY: u32 = 0x011c_ef38;
const VATS_THROWN_WEAPON_RANGE_MULT: u32 = 0x011c_ef80;
const CRIPPLED_ARM_2H_SPREAD_PENALTY: u32 = 0x011c_f008;
const ARROW_GRAVITY_BASE: u32 = 0x011c_f044;
const CRIPPLED_ARM_1H_SPREAD_PENALTY: u32 = 0x011c_f068;
const DAMAGE_TO_ARMOR_PERCENTAGE: u32 = 0x011c_f0fc;
const KNOCKDOWN_BASE_HEALTH_THRESHOLD: u32 = 0x011c_f1a4;
const BLOCK_SCORE_NO_SHIELD_MULT: u32 = 0x011c_f258;
const AI_DODGE_FAVOR_LEFT_RIGHT_MULT: u32 = 0x011c_f288;
const COMBAT_DISMEMBER_PART_CHANCE: u32 = 0x011c_f2ec;
const DAMAGE_SKILL_MULT: u32 = 0x011c_f350;
const VATS_HIT_CHANCE_MULT: u32 = 0x011c_f504;
const VATS_GRENADE_SKILL_FACTOR: u32 = 0x011c_f528;
const DEATH_FORCE_DAMAGE_MIN: u32 = 0x011c_f618;
const DEATH_FORCE_RANGED_DAMAGE_MAX: u32 = 0x011c_f624;
const STANDING_SPREAD_PENALTY: u32 = 0x011c_f648;
const WALKING_SPREAD_PENALTY: u32 = 0x011c_f654;
const VATS_MELEE_MAX_DISTANCE: u32 = 0x011c_f678;
const DEATH_FORCE_FORCE_MIN: u32 = 0x011c_f724;
const WOBBLE_TO_SKILL_CONVERSION: u32 = 0x011c_f7f8;
const COMBAT_DISTANCE: u32 = 0x011c_f84c;
const VATS_GRENADE_CHANCE_MULT: u32 = 0x011c_f8bc;
const AI_DODGE_DECISION_BASE: u32 = 0x011c_f8f8;
const DEATH_FORCE_RANGED_FORCE_MAX: u32 = 0x011c_f950;
const KNOCKBACK_DAMAGE_BASE: u32 = 0x011c_f9bc;
const KNOCKBACK_DAMAGE_MULT: u32 = 0x011c_fa1c;
const VATS_SCREEN_PERCENT_FACTOR: u32 = 0x011c_fab0;
const DAMAGE_ARM_CONDITION_MULT: u32 = 0x011c_faec;
const DEATH_FORCE_FORCE_MAX: u32 = 0x011c_fb9c;
const VATS_GRENADE_RANGE_MIN: u32 = 0x011c_fba8;
const DAMAGE_ARM_CONDITION_BASE: u32 = 0x011c_fcb0;
const DEATH_FORCE_RANGED_FORCE_MIN: u32 = 0x011c_fd04;
const DEATH_FORCE_RANGED_DAMAGE_MIN: u32 = 0x011c_fd58;
const BLOCK_SKILL_MULT: u32 = 0x011c_fd8c;
const ARROW_WEAK_GRAVITY: u32 = 0x011c_fdf0;
const VATS_SPREAD_MULT: u32 = 0x011c_fe08;
const VATS_RANGE_SPREAD_MAX: u32 = 0x011c_fe50;
const DEATH_FORCE_DAMAGE_MAX: u32 = 0x011c_fe74;
/// The ten `fWeaponConditionJam` and `fWeaponConditionReloadJam` settings, by condition decile.
const JAM_SETTINGS: u32 = 0x0119_b26c;
const RELOAD_JAM_SETTINGS: u32 = 0x0119_b2bc;

// ---- fields ----
/// `TESCombatStyle` (Xbox PDB): the dodge chance and its left/right chance, the block chance,
/// the attack's recoil-stagger and unconscious bonuses, the power attack's unconscious bonus, the
/// dodge-during-attack multiplier, the block skill base, the attack's during-attack and
/// during-block multipliers, the power attack's fatigue base and multiplier.
const STYLE_DODGE_CHANCE: u32 = 0x58;
const STYLE_DODGE_LEFT_RIGHT_CHANCE: u32 = 0x59;
const STYLE_BLOCK_CHANCE: u32 = 0x7c;
const STYLE_ATTACK_RECOIL_STAGGER_BONUS: u32 = 0x80;
const STYLE_ATTACK_UNCONSCIOUS_BONUS: u32 = 0x84;
const STYLE_POWER_ATTACK_UNCONSCIOUS_BONUS: u32 = 0x94;
const STYLE_DODGE_DURING_ATTACK_MULT: u32 = 0xc4;
const STYLE_BLOCK_SKILL_BASE: u32 = 0xe0;
const STYLE_ATTACK_DURING_ATTACK_MULT: u32 = 0xf4;
const STYLE_ATTACK_DURING_BLOCK_MULT: u32 = 0xfc;
const STYLE_POWER_ATTACK_FATIGUE_BASE: u32 = 0x100;
const STYLE_POWER_ATTACK_FATIGUE_MULT: u32 = 0x104;
/// `TESObjectWEAP`: the type (signed byte), the flag byte, the byte +0x11c, the range float, the
/// flags word +0x12c, the attack speed float; the sub-object at +0x9c whose slot 0x10 gives the
/// damage.
const WEAPON_TYPE_BYTE: u32 = 0xf4;
const WEAPON_FLAGS: u32 = 0x100;
const WEAPON_BYTE_11C: u32 = 0x11c;
const WEAPON_RANGE: u32 = 0x124;
const WEAPON_FLAGS_12C: u32 = 0x12c;
const WEAPON_ATTACK_SPEED: u32 = 0x130;
const WEAPON_DAMAGE_OBJECT: u32 = 0x9c;
const SLOT_DAMAGE: u32 = 0x10;
/// A reference's slots: whether it is an actor, whether it is a grenade target, its ammunition.
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_IS_GRENADE: u32 = 0x224;
const SLOT_AMMO: u32 = 0x188;
/// An actor value owner's slots: an integer value, a value's base, a value.
const SLOT_VALUE_INT: u32 = 0x8;
const SLOT_VALUE_BASE: u32 = 0x4;
const SLOT_VALUE: u32 = 0xc;

// ---- helpers ----
fn at(base: u32, offset: u32) -> u32 {
    base.wrapping_add(offset)
}

/// `FLD dword`: a float in memory as the x87 loads it (a signalling NaN quieted).
fn load(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// A float in memory as an arithmetic instruction's operand (a signalling NaN still signalling).
fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

/// `FSTP dword`, then `FLD` of it: the value rounded to a float.
fn store(value: f64) -> f64 {
    f64::from(f32::from_bits(x87_store32(value)))
}

/// The same as the `f32` a function answers.
fn store32(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// A float field the exe answers with `FLD dword` (quiet).
fn float_field(e: &Engine, this: u32, offset: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at(this, offset))))
}

/// A fixed float setting's value's address (`00403e20` in place: the setting's +4).
fn setting_at(setting: u32) -> u32 {
    at(setting, 4)
}

/// A fixed float setting's value, loaded (`FLD dword [EAX]`).
fn setting(e: &Engine, setting: u32) -> f64 {
    load(e, setting_at(setting))
}

/// A fixed float setting's value as an operand (`FMUL dword [EAX]` and the like).
fn setting_operand(e: &Engine, setting: u32) -> f64 {
    operand(e, setting_at(setting))
}

/// A fixed integer setting's value (`0043d4d0` in place: the setting's +4).
fn integer_setting(e: &Engine, setting: u32) -> i32 {
    e.mem.i32(setting_at(setting))
}

fn double(e: &Engine, addr: u32) -> f64 {
    e.mem.f64(addr)
}

fn random(e: &mut Engine) -> u32 {
    e.call(RANDOM, &[]).u32()
}

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

/// `actor ? actor + 0xa4 : 0`.
fn actor_value_owner(actor: u32) -> u32 {
    if actor == 0 {
        0
    } else {
        at(actor, ACTOR_VALUE_OWNER)
    }
}

/// `owner ? owner - 0xa4 : 0`.
fn owner_actor(owner: u32) -> u32 {
    if owner == 0 {
        0
    } else {
        owner.wrapping_sub(ACTOR_VALUE_OWNER)
    }
}

fn weapon_type(e: &mut Engine, weapon: u32) -> i32 {
    e.call(WEAPON_TYPE, &args![weapon]).i32()
}

fn is_melee(e: &mut Engine, weapon: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0064_50c0,
        game_update::readers::is_melee(e, weapon)
    )
}

fn runtime_cast(e: &mut Engine, object: u32, to: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0, TYPE_ACTOR_VALUE_OWNER, to, 0)
    )
}

fn float_min(e: &mut Engine, a: f32, b: f32) -> f32 {
    typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, a, b)
    )
}

fn float_max(e: &mut Engine, a: f32, b: f32) -> f32 {
    typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, a, b)
    )
}

fn has_mod_effect(e: &mut Engine, item: u32, effect: u32) -> u8 {
    e.call(ITEM_HAS_MOD_EFFECT, &args![item, effect]).u8()
}

fn actor_value(e: &mut Engine, owner: u32, index: u32) -> f64 {
    e.call(ACTOR_VALUE, &args![owner, index]).f64()
}

/// `HandleEntryPoint(entry, forms.., &value)` over a float local starting at `start`: the value
/// after.
fn entry_point(e: &mut Engine, entry: u32, forms: &[u32], start: f32) -> f32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), start);
        let mut words = vec![entry];
        words.extend_from_slice(forms);
        words.push(slot.addr());
        e.call(HANDLE_ENTRY_POINT, &words);
        e.mem.f32(slot.addr())
    })
}

/// `FISTP qword` under the chopping control word, its low word.
fn chop(value: f64) -> u32 {
    crt::low_word(u64::from_ne_bytes(
        x87_fistp64_chop(X87Ext::from(value)).to_ne_bytes(),
    ))
}

/// The V.A.T.S. log's line (`log->Print(1, 3, format, ..)`, a variadic member taking `this`).
fn log_line(e: &mut Engine, log: u32, format: u32, values: &[f64]) {
    let mut words = vec![1, 3, format];
    for value in values {
        let bits = value.to_bits();
        words.push(crt::low_word(bits));
        words.push((bits >> 32) as u32);
    }
    e.vcall(log, SLOT_LOG, &words);
}

// ---- the weapon's ammunition object ----
// Typed from 00525ae0
/// `CombatFormulas::GetArmCondition` (the engine map's name; `thiscall(weapon, owner)`): the actor
/// of the `ActorValueOwner` (null stays null) handed to `00525a90`, and what that answers.
pub fn ammo_object(e: &mut Engine, this: u32, owner: u32) -> u32 {
    let actor = owner_actor(owner);
    e.call(WEAPON_AMMO_OBJECT, &args![this, actor]).u32()
}

// ---- the combat style ----
// Typed from 00644520
/// `CombatFormulas::GetPowerAttackDamageMultiplier` (Xbox PDB): `fDamagePowerAttackBonus`. Both
/// stack words are unused.
pub fn power_attack_damage_multiplier(e: &mut Engine, _unused_0: u32, _unused_1: u32) -> f32 {
    store32(setting(e, DAMAGE_POWER_ATTACK_BONUS))
}

// Typed from 00644540
/// `value` times `fAIMeleeHandMult` when `hand`, else `fAIMeleeWeaponMult`. The second word is
/// unused.
pub fn melee_mult(e: &mut Engine, value: f32, _unused_1: u32, hand: bool) -> f32 {
    let mult = if hand {
        store(setting(e, AI_MELEE_HAND_MULT))
    } else {
        store(setting(e, AI_MELEE_WEAPON_MULT))
    };
    store32(x87_mul(f64::from(value), mult))
}

// Typed from 00644580
/// The combat style's block score for a skill: `(fBlockSkillMult * skill / 100 + fBlockSkillBase +
/// cBlockChance)` times `fBlockDuringAttackMult` or `fBlockNoAttackMult`; unless `no_shield_scale`
/// is set also times `fBlockScoreNoShieldMult` and 1 when attacking, 0.25 otherwise. The third
/// word is unused.
pub fn block_score(
    e: &mut Engine,
    style: u32,
    skill: i32,
    _unused_2: u32,
    no_shield_scale: bool,
    attacking: bool,
) -> f32 {
    let fraction = store(x87_div(f64::from(skill), double(e, DOUBLE_HUNDRED)));
    let chance = typed_call!(FAMILY, 0x0064_4640, block_chance(e, style));
    let base = typed_call!(FAMILY, 0x0064_4660, block_skill_base(e, style));
    let base_and_chance = x87_add(f64::from(base), f64::from(chance));
    let mult = e.call(STYLE_BLOCK_SKILL_MULT, &args![style]).f64();
    let mut score = store(x87_add(x87_mul(mult, fraction), base_and_chance));
    let situation = if attacking {
        e.call(STYLE_BLOCK_DURING_ATTACK_MULT, &args![style]).f64()
    } else {
        e.call(STYLE_BLOCK_NO_ATTACK_MULT, &args![style]).f64()
    };
    score = store(x87_mul(score, store(situation)));
    let result = if no_shield_scale {
        score
    } else {
        let attack_factor = if attacking {
            1.0
        } else {
            store(load(e, FLOAT_QUARTER))
        };
        let no_shield = setting_operand(e, BLOCK_SCORE_NO_SHIELD_MULT);
        x87_mul(x87_mul(score, no_shield), attack_factor)
    };
    store32(result)
}

// Typed from 00644640
/// `cBlockChance` (Xbox PDB; the byte at +0x7c, `AL`).
pub fn block_chance(e: &mut Engine, this: u32) -> i8 {
    e.mem.i8(at(this, STYLE_BLOCK_CHANCE))
}

// Typed from 00644660
/// `fBlockSkillBase` (Xbox PDB; the float at +0xe0).
pub fn block_skill_base(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_BLOCK_SKILL_BASE)
}

// Typed from 00644680
/// The combat style's attack score for a skill: the bonuses each flag adds
/// (`fAttackDuringRecoilStaggerBonus`, `fAttackDuringUnconsciousBonus`, `fAttackHandBonus`),
/// `cAttackChance` and `fAttackSkillMult * skill / 100 + fAttackSkillBase`; times
/// `fAttackDuringAttackMult` or `fAttackNoAttackMult`, and `fAttackDuringBlockMult` when
/// `blocking`. The third word is unused.
#[allow(clippy::too_many_arguments)]
pub fn attack_score(
    e: &mut Engine,
    style: u32,
    skill: i32,
    _unused_2: u32,
    attacking: bool,
    hand: bool,
    recoil_stagger: bool,
    unconscious: bool,
    blocking: bool,
) -> f32 {
    let fraction = store(x87_div(f64::from(skill), double(e, DOUBLE_HUNDRED)));
    let recoil_bonus = if recoil_stagger {
        store(f64::from(typed_call!(
            FAMILY,
            0x0064_4790,
            attack_recoil_stagger_bonus(e, style)
        )))
    } else {
        0.0
    };
    let unconscious_bonus = if unconscious {
        store(f64::from(typed_call!(
            FAMILY,
            0x0064_47b0,
            attack_unconscious_bonus(e, style)
        )))
    } else {
        0.0
    };
    let hand_bonus = if hand {
        store(e.call(STYLE_ATTACK_HAND_BONUS, &args![style]).f64())
    } else {
        0.0
    };
    let base = e.call(STYLE_ATTACK_SKILL_BASE, &args![style]).f64();
    let mult = e.call(STYLE_ATTACK_SKILL_MULT, &args![style]).f64();
    let skill_term = store(x87_add(x87_mul(mult, fraction), base));
    let chance = typed_call!(
        interface::FAMILY,
        0x0079_8420,
        interface::map_menu_p2::fn_00798420(e, Ptr::new(style))
    ) as i8;
    let sum = x87_add(f64::from(chance), recoil_bonus);
    let sum = x87_add(sum, unconscious_bonus);
    let sum = x87_add(sum, hand_bonus);
    let mut score = store(x87_add(sum, skill_term));
    let situation = if attacking {
        f64::from(typed_call!(
            FAMILY,
            0x0064_47d0,
            attack_during_attack_mult(e, style)
        ))
    } else {
        e.call(STYLE_ATTACK_NO_ATTACK_MULT, &args![style]).f64()
    };
    score = store(x87_mul(score, store(situation)));
    let block_mult = if blocking {
        store(f64::from(typed_call!(
            FAMILY,
            0x0064_47f0,
            attack_during_block_mult(e, style)
        )))
    } else {
        1.0
    };
    store32(x87_mul(score, block_mult))
}

// Typed from 00644790
/// `fAttackDuringRecoilStaggerBonus` (Xbox PDB; the float at +0x80).
pub fn attack_recoil_stagger_bonus(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_ATTACK_RECOIL_STAGGER_BONUS)
}

// Typed from 006447b0
/// `fAttackDuringUnconsciousBonus` (Xbox PDB; the float at +0x84).
pub fn attack_unconscious_bonus(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_ATTACK_UNCONSCIOUS_BONUS)
}

// Typed from 006447d0
/// `fAttackDuringAttackMult` (Xbox PDB; the float at +0xf4).
pub fn attack_during_attack_mult(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_ATTACK_DURING_ATTACK_MULT)
}

// Typed from 006447f0
/// `fAttackDuringBlockMult` (Xbox PDB; the float at +0xfc).
pub fn attack_during_block_mult(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_ATTACK_DURING_BLOCK_MULT)
}

// Typed from 00644810
/// Whether the combat style makes a power attack: never when `suppress`; with `cPowerAttackChance`
/// 0 never and 100 or more always; otherwise the chance plus `fPowerAttackRecoilStaggerBonus`
/// (`recoil_stagger`), `fPowerAttackUnconsciousBonus` (`unconscious`) and
/// `fPowerAttackFatigueMult * (1 - fatigue) + fPowerAttackFatigueBase` must not be below a
/// `rand() % 100` roll.
pub fn power_attack_roll(
    e: &mut Engine,
    style: u32,
    fatigue: f32,
    recoil_stagger: bool,
    unconscious: bool,
    suppress: bool,
) -> bool {
    if suppress {
        return false;
    }
    let chance = e.call(STYLE_POWER_ATTACK_CHANCE, &args![style]).u8() as i8;
    let chance = f64::from(chance);
    if chance == double(e, DOUBLE_ZERO) {
        return false;
    }
    if chance >= double(e, DOUBLE_HUNDRED) {
        return true;
    }
    let recoil_bonus = if recoil_stagger {
        store(f64::from(typed_call!(
            pathing::FAMILY,
            0x006c_a4e0,
            pathing::builder_accessors::initial_heading(e, style)
        )))
    } else {
        0.0
    };
    let unconscious_bonus = if unconscious {
        store(f64::from(typed_call!(
            FAMILY,
            0x0064_4930,
            power_attack_unconscious_bonus(e, style)
        )))
    } else {
        0.0
    };
    let base = f64::from(typed_call!(
        FAMILY,
        0x0064_4950,
        power_attack_fatigue_base(e, style)
    ));
    let rest = x87_sub(1.0, x87_load32(fatigue.to_bits()));
    let mult = f64::from(typed_call!(
        FAMILY,
        0x0064_4970,
        power_attack_fatigue_mult(e, style)
    ));
    let fatigue_term = store(x87_add(x87_mul(mult, rest), base));
    let sum = x87_add(x87_add(recoil_bonus, unconscious_bonus), fatigue_term);
    let chance = store(x87_add(sum, chance));
    let roll = store(f64::from(random(e) % 100));
    chance >= roll
}

// Typed from 00644930
/// `fPowerAttackUnconsciousBonus` (Xbox PDB; the float at +0x94).
pub fn power_attack_unconscious_bonus(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_POWER_ATTACK_UNCONSCIOUS_BONUS)
}

// Typed from 00644950
/// `fPowerAttackFatigueBase` (Xbox PDB; the float at +0x100).
pub fn power_attack_fatigue_base(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_POWER_ATTACK_FATIGUE_BASE)
}

// Typed from 00644970
/// `fPowerAttackFatigueMult` (Xbox PDB; the float at +0x104).
pub fn power_attack_fatigue_mult(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_POWER_ATTACK_FATIGUE_MULT)
}

// Typed from 00644990
/// The combat style's dodge score: `cDodgeChance + (fDodgeSpeedMult * skill + fDodgeSpeedBase) +
/// (fDodgeFatigueMult * (1 - fatigue) + fDodgeFatigueBase)`, times `fDodgeDuringAttackMult` or
/// `fDodgeNoAttackMult`.
pub fn dodge_score(e: &mut Engine, style: u32, skill: i32, fatigue: f32, attacking: bool) -> f32 {
    let skill = f64::from(skill);
    let speed_mult = typed_call!(
        pathing::FAMILY,
        0x006d_6d90,
        pathing::pathfind_request_fields::crouch_height(e, Ptr::new(style))
    );
    let speed_term = x87_mul(f64::from(speed_mult), skill);
    let speed_base = e.call(STYLE_DODGE_SPEED_BASE, &args![style]).f64();
    let speed = store(x87_add(speed_base, speed_term));
    let rest = x87_sub(1.0, x87_load32(fatigue.to_bits()));
    let fatigue_mult = typed_call!(
        pathing::FAMILY,
        0x006d_2c40,
        pathing::pathfind_accessors::max_distance(e, Ptr::new(style))
    );
    let fatigue_term = x87_mul(f64::from(fatigue_mult), rest);
    let fatigue_base = e.call(STYLE_DODGE_FATIGUE_BASE, &args![style]).f64();
    let fatigue_part = store(x87_add(fatigue_base, fatigue_term));
    let chance = typed_call!(FAMILY, 0x0064_4a30, dodge_chance(e, style));
    let mut score = store(x87_add(x87_add(f64::from(chance), speed), fatigue_part));
    let situation = if attacking {
        f64::from(typed_call!(
            FAMILY,
            0x0064_4a50,
            dodge_during_attack_mult(e, style)
        ))
    } else {
        e.call(STYLE_DODGE_NO_ATTACK_MULT, &args![style]).f64()
    };
    score = store(x87_mul(score, store(situation)));
    store32(score)
}

// Typed from 00644a30
/// `cDodgeChance` (Xbox PDB; the byte at +0x58, `AL`).
pub fn dodge_chance(e: &mut Engine, this: u32) -> i8 {
    e.mem.i8(at(this, STYLE_DODGE_CHANCE))
}

// Typed from 00644a50
/// `fDodgeDuringAttackMult` (Xbox PDB; the float at +0xc4).
pub fn dodge_during_attack_mult(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, STYLE_DODGE_DURING_ATTACK_MULT)
}

/// One of the dodge decision's scores: `(rand() % 5 + 1) * (fAIDodgeDecisionBase * mult)`.
fn dodge_roll(e: &mut Engine, mult: f64) -> f64 {
    let scale = x87_mul(setting(e, AI_DODGE_DECISION_BASE), mult);
    let roll = f64::from(random(e) % 5 + 1);
    store(x87_mul(roll, scale))
}

// Typed from 00644a70
/// The combat style's dodge decision (0, 1, 2, 4 or 8): three rolled scores, back
/// (`fDodgeBackDuringAttackMult` or `fDodgeBackNoAttackMult` by `back_attacking`), forward
/// (`fDodgeForwardWhileAttackingMult` or `fDodgeForwardNotAttackingMult` by `forward_attacking`)
/// and sideways (`fAIDodgeFavorLeftRightMult` when `favor_sides`); `mask` bit 1 or `no_back` zeroes
/// the back score, bit 0 the forward one. 2 when back leads, or when `second * 0.5` is above
/// `first`; 1 when forward leads and `second * 1.5` is below `first`; else two `rand() % 100` rolls
/// against `cDodgeLeftRightChance` and 48 pick 4 or 8 unless `mask` bit 2 or 3 forbids it.
#[allow(clippy::too_many_arguments)]
pub fn dodge_decision(
    e: &mut Engine,
    style: u32,
    forward_attacking: bool,
    back_attacking: bool,
    first: f32,
    second: f32,
    favor_sides: bool,
    no_back: bool,
    mask: u16,
) -> u16 {
    let back_mult = if back_attacking {
        e.call(STYLE_DODGE_BACK_DURING_ATTACK_MULT, &args![style])
            .f64()
    } else {
        e.call(STYLE_DODGE_BACK_NO_ATTACK_MULT, &args![style]).f64()
    };
    let mut back = dodge_roll(e, store(back_mult));
    let forward_mult = if forward_attacking {
        e.call(STYLE_DODGE_FORWARD_ATTACKING_MULT, &args![style])
            .f64()
    } else {
        e.call(STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT, &args![style])
            .f64()
    };
    let mut forward = dodge_roll(e, store(forward_mult));
    if mask & 2 != 0 || no_back {
        back = 0.0;
    }
    if mask & 1 != 0 {
        forward = 0.0;
    }
    let favor = if favor_sides {
        store(setting(e, AI_DODGE_FAVOR_LEFT_RIGHT_MULT))
    } else {
        1.0
    };
    let sideways = dodge_roll(e, favor);
    let first = x87_load32(first.to_bits());
    let second = x87_load32(second.to_bits());
    if (forward <= back && sideways < back) || x87_mul(second, double(e, DOUBLE_HALF)) > first {
        return 2;
    }
    if back < forward
        && sideways < forward
        && x87_mul(second, double(e, DOUBLE_ONE_AND_A_HALF)) < first
    {
        return 1;
    }
    let roll = store(f64::from(random(e) % 100));
    let sides = typed_call!(FAMILY, 0x0064_4cc0, dodge_left_right_chance(e, style));
    if !matches!(roll.partial_cmp(&f64::from(sides)), Some(Less | Equal)) {
        return 0;
    }
    let roll = store(f64::from(random(e) % 100));
    if roll <= double(e, DOUBLE_FORTY_EIGHT) {
        if mask & 4 == 0 {
            return 4;
        }
    } else if mask & 8 == 0 {
        return 8;
    }
    0
}

// Typed from 00644cc0
/// `cDodgeLeftRightChance` (Xbox PDB; the byte at +0x59, `AL`).
pub fn dodge_left_right_chance(e: &mut Engine, this: u32) -> i8 {
    e.mem.i8(at(this, STYLE_DODGE_LEFT_RIGHT_CHANCE))
}

// ---- the weapon's damage ----
/// The float a `cdecl` call gets as a stack word through `FLD dword` and `FSTP dword` (quiet).
fn quiet(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

// Typed from 00644ce0
/// `CombatFormulas::CalcWeaponDamage` (Xbox PDB, `cdecl`, 8 words): `owner` the attacker's
/// `ActorValueOwner` or null, `weapon` the weapon or null for fists, the condition, a scale,
/// `no_ammo` leaving out the ammunition's share, the inventory entry (its mod effect 1 adds to the
/// attack bonus) and `owner_holds` handing the owner to the ammunition lookups. The weapon's type
/// (by the exe's jump table: -1 and 0, 1, 2 and 13) picks the owner's value 0x38 or 0x11 added to
/// the bonus. The fifth word is unused.
#[allow(clippy::too_many_arguments)]
pub fn calc_weapon_damage(
    e: &mut Engine,
    owner: u32,
    weapon: u32,
    health_ratio: f32,
    scale: f32,
    _unused_4: u32,
    no_ammo: bool,
    item: u32,
    owner_holds: bool,
) -> f32 {
    let skill = if weapon != 0 {
        typed_call!(
            ai::FAMILY,
            0x008d_85e0,
            ai::actor_steps::word_15c(e, Ptr::new(weapon))
        )
    } else {
        0x2d
    };
    let quality = if weapon != 0 {
        let damage = e
            .vcall(at(weapon, WEAPON_DAMAGE_OBJECT), SLOT_DAMAGE, &args![])
            .u16();
        f64::from(damage)
    } else {
        1.0
    };
    let weapon_damage = store(x87_mul(setting(e, DAMAGE_WEAPON_MULT), quality));
    // The attack bonus local, as its bits: the mod effect test writes it.
    let mut bonus: u32 = 0;
    if item != 0 {
        bonus = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), 0);
            e.call(ITEM_MOD_EFFECT_VALUE, &args![item, 1u32, slot.addr()]);
            e.mem.u32(slot.addr())
        });
    }
    let bonus_index = if weapon != 0 {
        match weapon_type(e, weapon).wrapping_add(1) as u32 {
            0 | 1 => Some(0x38u32),
            2 | 3 | 14 => Some(0x11),
            _ => None,
        }
    } else {
        Some(0x38)
    };
    if let Some(index) = bonus_index {
        if owner != 0 {
            let value = e.vcall(owner, SLOT_VALUE, &args![index]).f64();
            bonus = x87_store32(x87_add(value, x87_m32(bonus)));
        }
    }
    let mut arm = 1.0;
    if owner != 0 && (weapon == 0 || is_melee(e, weapon)) {
        let kind = if weapon != 0 {
            weapon_type(e, weapon)
        } else {
            0
        };
        let arms = typed_call!(FAMILY, 0x0064_6880, arm_condition(e, owner, kind));
        let product = x87_mul(setting(e, DAMAGE_ARM_CONDITION_MULT), f64::from(arms));
        arm = store(x87_add(setting(e, DAMAGE_ARM_CONDITION_BASE), product));
    }
    let skill_value = if owner != 0 {
        store(actor_value(e, owner, skill))
    } else {
        store(load(e, FLOAT_HUNDRED))
    };
    let mut factor = arm;
    if weapon != 0 && weapon_type(e, weapon) != 0 {
        let product = x87_mul(skill_value, double(e, DOUBLE_HUNDREDTH));
        let product = x87_mul(product, setting_operand(e, DAMAGE_SKILL_MULT));
        let product = x87_mul(product, arm);
        factor = store(x87_add(product, setting_operand(e, DAMAGE_SKILL_BASE)));
    }
    let scaled = store(x87_mul(factor, x87_m32(scale.to_bits())));
    let mut ammo_bonus = 0.0;
    if !no_ammo && weapon != 0 {
        let holder = if owner_holds { owner } else { 0 };
        if typed_call!(FAMILY, 0x0052_5ae0, ammo_object(e, weapon, holder)) != 0 {
            let ammo = typed_call!(FAMILY, 0x0052_5ae0, ammo_object(e, weapon, holder));
            if e.call(AMMO_VALUE, &args![ammo]).u32() != 0 {
                let actor = if owner_holds {
                    runtime_cast(e, owner, TYPE_ACTOR)
                } else {
                    0
                };
                let has_mod = if item != 0 {
                    has_mod_effect(e, item, 0xc)
                } else {
                    0
                };
                let ammo = typed_call!(FAMILY, 0x0052_5ae0, ammo_object(e, weapon, holder));
                let value = e.call(AMMO_VALUE, &args![ammo]).u32();
                let ammo_factor = e.call(AMMO_FACTOR, &args![value]).f64();
                let projectiles = e
                    .call(
                        WEAPON_PROJECTILES,
                        &args![weapon, u32::from(has_mod), 0u32, actor],
                    )
                    .u8();
                ammo_bonus = store(x87_mul(f64::from(projectiles), ammo_factor));
            }
        }
    }
    let condition = store(
        e.call(CONDITION_DAMAGE_FACTOR, &args![quiet(health_ratio)])
            .f64(),
    );
    let mut perk = 1.0;
    let attacker = runtime_cast(e, owner, TYPE_ACTOR);
    if attacker != 0
        && typed_call!(
            ai::FAMILY,
            0x0056_6950,
            ai::movement::force_next_update(e, Ptr::new(attacker))
        ) != 0
    {
        let value = store(actor_value(e, at(player(e), ACTOR_VALUE_OWNER), 8));
        perk = store(x87_add(
            x87_mul(value, double(e, DOUBLE_FIVE_HUNDREDTHS)),
            1.0,
        ));
    }
    let mut weapon_mult = 1.0;
    if weapon != 0 && e.call(WEAPON_FLAG_2, &args![weapon]).bool() && is_melee(e, weapon) {
        let vats = typed_call!(
            game_update::FAMILY,
            0x0052_5430,
            game_update::readers::word_8_set(e, VATS_MODE)
        );
        if !vats || attacker != player(e) {
            weapon_mult = store(typed_call!(
                scripts::FAMILY,
                0x0084_d030,
                scripts::run::float_at_c(e, Ptr::new(MELEE_SCALE))
            ));
        }
    }
    let damage = x87_mul(x87_add(weapon_damage, ammo_bonus), scaled);
    let damage = x87_mul(x87_add(damage, x87_m32(bonus)), condition);
    store32(x87_mul(x87_mul(damage, weapon_mult), perk))
}

// Typed from 006450f0
/// `CombatFormulas::CalcWeaponDamageForDisplay` (Xbox PDB, `cdecl`): after the damage figure
/// (`00645380`, the player's, its answer replaced), `CalcWeaponDamage` with the player as owner (the
/// weapon's flag bit 1 cleared around it for a melee weapon that has it), the ammunition's perk
/// entry 0 (`0059a030`), the split beam mod (`x 1.3`), and the player's `HandleEntryPoint` 0.
pub fn calc_weapon_damage_for_display(
    e: &mut Engine,
    weapon: u32,
    condition: f32,
    item: u32,
    ammo: u32,
) -> f32 {
    let holder = actor_value_owner(player(e));
    let condition = quiet(condition);
    e.call(
        DAMAGE_FIGURE,
        &args![
            holder,
            weapon,
            condition,
            1u32,
            item,
            0u32,
            0u32,
            0xffff_ffffu32,
            0.0f32,
            0.0f32,
            0u32,
            0u32,
            ammo
        ],
    );
    let flagged_melee =
        weapon != 0 && e.call(WEAPON_FLAG_2, &args![weapon]).bool() && is_melee(e, weapon);
    if flagged_melee {
        typed_call!(FAMILY, 0x0064_5320, set_flag_2(e, weapon, false));
    }
    let holder = actor_value_owner(player(e));
    let mut result = f64::from(typed_call!(
        FAMILY,
        0x0064_4ce0,
        calc_weapon_damage(e, holder, weapon, condition, 1.0, 0, false, item, ammo != 0)
    ));
    if flagged_melee {
        typed_call!(FAMILY, 0x0064_5320, set_flag_2(e, weapon, true));
    }
    let mut ammo_form = 0;
    if weapon != 0 {
        ammo_form = if ammo != 0 {
            ammo
        } else {
            let current_player = player(e);
            e.call(WEAPON_CURRENT_AMMO, &args![weapon, current_player])
                .u32()
        };
    }
    if ammo_form == 0 {
        ammo_form = e.call(WEAPON_CURRENT_AMMO, &args![weapon, 0u32]).u32();
    }
    if ammo_form != 0 && weapon != 0 && ammo_form != weapon {
        let effect = typed_call!(
            ai::FAMILY,
            0x0092_3000,
            ai::actor_step::member_at_d4(e, ammo_form)
        );
        result = store(
            e.call(
                APPLY_PERK_ENTRY_FLOAT,
                &args![0u32, effect, store32(result)],
            )
            .f64(),
        );
    }
    if item != 0 && has_mod_effect(e, item, 0xc) != 0 {
        result = store(x87_mul(result, double(e, DOUBLE_SPLIT_BEAM)));
    }
    let current_player = player(e);
    let value = entry_point(
        e,
        0,
        &[current_player, weapon, current_player],
        store32(result),
    );
    quiet(value)
}

// Typed from 00645320
/// Sets (`on`) or clears bit 1 of the weapon's flag byte at +0x100 (`OBJ_WEAP::cFlags`, Xbox PDB).
pub fn set_flag_2(e: &mut Engine, this: u32, on: bool) {
    let flags = e.mem.u8(at(this, WEAPON_FLAGS));
    let flags = if on { flags | 2 } else { flags & !2 };
    e.mem.set_u8(at(this, WEAPON_FLAGS), flags);
}

// ---- the rate of fire ----
// Typed from 00645d00
/// `CombatFormulas::GetWeaponRateOfFire` (Xbox PDB, `cdecl`): a melee weapon's speed (+0xf8), else
/// `GetWeaponShotsPerSecond` with the owner cast to a reference; times the projectiles a shot.
pub fn rate_of_fire(e: &mut Engine, owner: u32, weapon: u32, item: u32) -> f32 {
    let holder = owner_actor(owner);
    let rate = if is_melee(e, weapon) {
        store(e.call(WEAPON_SPEED, &args![weapon]).f64())
    } else {
        let reference = runtime_cast(e, owner, TYPE_REFERENCE);
        f64::from(typed_call!(
            FAMILY,
            0x0064_5dc0,
            shots_per_second(e, reference, weapon, true, item)
        ))
    };
    let has_mod = if item != 0 {
        has_mod_effect(e, item, 0xc)
    } else {
        0
    };
    let projectiles = e
        .call(
            WEAPON_PROJECTILES,
            &args![weapon, u32::from(has_mod), 0u32, holder],
        )
        .u8();
    store32(x87_mul(f64::from(projectiles), rate))
}

/// The player's animation sequence of an attack group for the weapon's type: the group looked up
/// in the type's animation entry, found in the animations, and when the group found is `group`, its
/// sequence (which may be null).
fn attack_sequence(e: &mut Engine, weapon: u32, animations: u32, group: u32) -> Option<u32> {
    let kind = weapon_type(e, weapon) as u32;
    let entry = e
        .mem
        .u32(WEAPON_TYPE_ANIMATIONS.wrapping_add(kind.wrapping_mul(4)));
    let [low, high, ..] = typed_call!(
        animation::FAMILY,
        0x005f_2370,
        animation::anim_group::pack(e, 0, entry, group, 0)
    )
    .to_le_bytes();
    let lookup = u16::from_le_bytes([low, high]);
    let found = e
        .call(
            ANIMATIONS_FIND_GROUP,
            &args![animations, u32::from(lookup), 0u32],
        )
        .u16();
    let found_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, found)
    );
    if found_type != group {
        return None;
    }
    Some(
        e.call(ANIMATIONS_SEQUENCE, &args![animations, u32::from(found)])
            .u32(),
    )
}

// Typed from 00645dc0
/// `CombatFormulas::GetWeaponShotsPerSecond` (Xbox PDB, `cdecl`): with `use_animations` and the
/// player's animations, the reload time from the attack animation's time 1 times the speed; the
/// shots a second from the weapon's float `00821640` times the attack speed (flag bit 1 or no
/// animations) or one over the attack animation's time 3; the reload spread over the clip; times
/// the speed and the attack speed. The inventory entry's mod effects 2 and 8 pick the groups, the
/// clip and the attack speed's mod. The first word is unused.
pub fn shots_per_second(
    e: &mut Engine,
    _unused_0: u32,
    weapon: u32,
    use_animations: bool,
    item: u32,
) -> f32 {
    let mut shots = 0.0;
    let mut reload = 0.0;
    let mut mod_2 = 0u8;
    let mut mod_8 = 0u8;
    let current_player = player(e);
    let animations = typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, current_player, 0)
    );
    if item != 0 {
        mod_2 = has_mod_effect(e, item, 2);
        mod_8 = has_mod_effect(e, item, 8);
    }
    if animations != 0 && use_animations {
        let mut group = e
            .call(WEAPON_ATTACK_GROUP, &args![weapon, u32::from(mod_2)])
            .u32();
        if group == 0xff {
            group = 0xb1;
        }
        if let Some(sequence) = attack_sequence(e, weapon, animations, group) {
            if sequence != 0 {
                let time = typed_call!(
                    animation::FAMILY,
                    0x005f_3780,
                    animation::anim_group::time_at(e, Ptr::new(sequence), 1)
                );
                let speed = e.call(WEAPON_SPEED, &args![weapon]).f64();
                reload = store(x87_mul(speed, f64::from(time)));
            }
        }
    }
    if e.call(WEAPON_FLAG_2, &args![weapon]).bool() || animations == 0 {
        let rate = e.call(WEAPON_FLOAT_821640, &args![weapon]).f64();
        let speed = typed_call!(FAMILY, 0x0064_6020, attack_speed(e, weapon, mod_8 != 0));
        shots = store(x87_mul(f64::from(speed), rate));
    } else {
        let mut group = e.call(WEAPON_ATTACK_GROUP_2, &args![weapon]).u32();
        if group == 0xff {
            group = 0x20;
        }
        if let Some(sequence) = attack_sequence(e, weapon, animations, group) {
            let time = typed_call!(
                animation::FAMILY,
                0x005f_3780,
                animation::anim_group::time_at(e, Ptr::new(sequence), 3)
            );
            shots = store(x87_div(1.0, f64::from(time)));
        }
    }
    let zero = double(e, DOUBLE_ZERO);
    if use_animations && reload > zero && shots > zero {
        let clip = if e.call(WEAPON_IS_THROWN, &args![weapon]).bool() {
            1
        } else {
            e.call(WEAPON_CLIP_ROUNDS, &args![weapon, u32::from(mod_2)])
                .i32()
        };
        let per_clip = store(x87_div(reload, f64::from(clip)));
        let combined = store(x87_add(x87_div(1.0, shots), per_clip));
        shots = store(x87_div(1.0, combined));
    }
    let speed = e.call(WEAPON_SPEED, &args![weapon]).f64();
    let scaled = x87_mul(speed, shots);
    let attack = typed_call!(FAMILY, 0x0064_6020, attack_speed(e, weapon, mod_8 != 0));
    store32(x87_mul(f64::from(attack), scaled))
}

// Typed from 00646020
/// `TESObjectWEAP::GetAttackSpeed` (the engine map's name; `thiscall(weapon, with_mod)`): the float
/// at +0x130, plus the weapon's mod effect value 8 when `with_mod`.
pub fn attack_speed(e: &mut Engine, this: u32, with_mod: bool) -> f32 {
    if with_mod {
        let value = e
            .call(WEAPON_MOD_EFFECT_VALUE, &args![this, 8u32, 0u32])
            .f64();
        store32(x87_add(value, operand(e, at(this, WEAPON_ATTACK_SPEED))))
    } else {
        float_field(e, this, WEAPON_ATTACK_SPEED)
    }
}

/// The form type (`00401170` in place: the byte at +4).
fn form_type(e: &Engine, form: u32) -> u8 {
    e.mem.u8(at(form, 4))
}

// Typed from 00646060
/// The damage figure of a weapon for the combat rating (`cdecl`): 0 for a weapon with bit 6 of its
/// flags word +0x12c; else the damage figure (`00645380`; the holder's +0x100 for a form of type
/// 0x2a or 0x2b, its `ActorValueOwner` otherwise), a tenth of it for weapon class 3 and 0 for class
/// 4 (`00522c80`), and divided by 10000 for ammunition of class 1 with a gun or class 2 without
/// one. A null `ammo` is the holder's (its slot 0x188, or `008a7f80`).
pub fn combat_damage_figure(
    e: &mut Engine,
    holder: u32,
    weapon: u32,
    health: f32,
    ammo: u32,
    item: u32,
    ammo_override: u32,
) -> f32 {
    if weapon != 0 && typed_call!(FAMILY, 0x0064_6230, flag_12c_40(e, weapon)) {
        return 0.0;
    }
    let actor_like = form_type(e, holder) == 0x2b || form_type(e, holder) == 0x2a;
    let figure_holder = if !actor_like {
        actor_value_owner(holder)
    } else if holder == 0 {
        0
    } else {
        at(holder, 0x100)
    };
    let mut figure = store(
        e.call(
            DAMAGE_FIGURE,
            &args![
                figure_holder,
                weapon,
                quiet(health),
                0u32,
                item,
                0u32,
                0u32,
                0xffff_ffffu32,
                0.0f32,
                0.0f32,
                0u32,
                0u32,
                ammo_override
            ],
        )
        .f64(),
    );
    let mut ammo = ammo;
    if ammo == 0 {
        ammo = if actor_like {
            e.vcall(holder, SLOT_AMMO, &args![]).u32()
        } else {
            e.call(ACTOR_AMMO, &args![holder]).u32()
        };
    }
    let class = if weapon != 0 {
        e.call(WEAPON_CLASS, &args![weapon]).u32()
    } else {
        6
    };
    if class == 3 {
        figure = store(x87_div(figure, double(e, DOUBLE_TEN)));
    } else if class == 4 {
        figure = 0.0;
    }
    if ammo != 0 {
        let ammo_class = typed_call!(
            pathing::FAMILY,
            0x006b_05d0,
            pathing::search::byte_at_40(e, Ptr::new(ammo))
        ) as i8;
        if (ammo_class == 1 && weapon != 0 && e.call(WEAPON_IS_GUN, &args![weapon]).bool())
            || (ammo_class == 2 && (weapon == 0 || !e.call(WEAPON_IS_GUN, &args![weapon]).bool()))
        {
            figure = store(x87_div(figure, double(e, DOUBLE_TEN_THOUSAND)));
        }
    }
    store32(figure)
}

// Typed from 00646230
/// Whether bit 6 (0x40) of the weapon's word at +0x12c is set.
pub fn flag_12c_40(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, WEAPON_FLAGS_12C)) & 0x40 != 0
}

// Typed from 00646250
/// The second word as a float (`FILD` into `ST0`). The first word is unused.
pub fn int_as_float(_e: &mut Engine, _unused_0: u32, value: i32) -> f64 {
    f64::from(value)
}

// Typed from 006462e0
/// `fDamageToArmorPercentage * (first * second)`.
pub fn damage_to_armor(e: &mut Engine, first: f32, second: f32) -> f32 {
    let product = x87_mul(x87_load32(first.to_bits()), x87_m32(second.to_bits()));
    store32(x87_mul(setting(e, DAMAGE_TO_ARMOR_PERCENTAGE), product))
}

// Typed from 00646310
/// `CombatFormulas::CalcHandToHandDamage` (Xbox PDB, `cdecl`): `CalcWeaponDamage` of fists (no
/// weapon, condition and scale 1) stored at `damage`, and, unless `no_half`, half of it at `half`.
pub fn hand_to_hand_damage(e: &mut Engine, owner: u32, no_half: bool, damage: u32, half: u32) {
    let value = typed_call!(
        FAMILY,
        0x0064_4ce0,
        calc_weapon_damage(e, owner, 0, 1.0, 1.0, 0, false, 0, false)
    );
    e.mem.set_u32(damage, value.to_bits());
    if !no_half {
        let halved = x87_mul(load(e, damage), double(e, DOUBLE_HALF));
        e.mem.set_u32(half, x87_store32(halved));
    }
}

// Typed from 006463a0
/// `fBlockSkillMult * value + fBlockSkillBase`, the value made a float first.
pub fn block_skill(e: &mut Engine, value: i32) -> f32 {
    let value = store(f64::from(value));
    let product = x87_mul(setting(e, BLOCK_SKILL_MULT), value);
    store32(x87_add(product, setting_operand(e, BLOCK_SKILL_BASE)))
}

// Typed from 006463e0
/// `CombatFormulas::CalcWeaponReach` (Xbox PDB, `cdecl`): `reach * fCombatDistance`.
pub fn weapon_reach(e: &mut Engine, reach: f32) -> f32 {
    store32(x87_mul(
        x87_load32(reach.to_bits()),
        setting_operand(e, COMBAT_DISTANCE),
    ))
}

// ---- knock-down and knock-back ----
// Typed from 00646400
/// Whether `amount` of damage knocks the actor down: with its health (its value 0x10, slot 0xc)
/// above 0 before and after, true when the amount is more than `fKnockdownBaseHealthThreshold`
/// percent of the value's base (slot 4); else, when it is more than
/// `fKnockdownCurrentHealthThreshold` percent of the health, a `rand() % 1000` roll below 1000
/// times the chance (`(amount * fKnockdownDamageMult + fKnockdownDamageBase) / (fKnockdownAgilMult *
/// agility * 10 + fKnockdownAgilBase)`, at most `fKnockdownChance`), truncated by `_ftol2_sse`.
pub fn knocks_down(e: &mut Engine, target: u32, amount: i32) -> bool {
    let zero = double(e, DOUBLE_ZERO);
    let hundred = double(e, DOUBLE_HUNDRED);
    let health = store(e.vcall(target, SLOT_VALUE, &args![0x10u32]).f64());
    if health.partial_cmp(&zero) != Some(Greater) {
        return false;
    }
    let remaining = store(x87_sub(health, f64::from(amount)));
    if remaining.partial_cmp(&zero) != Some(Greater) {
        return false;
    }
    let amount = f64::from(amount);
    let maximum = e.vcall(target, SLOT_VALUE_BASE, &args![0x10u32]).f64();
    let fraction = store(x87_div(amount, maximum));
    let of_maximum = store(x87_mul(fraction, hundred));
    if setting(e, KNOCKDOWN_BASE_HEALTH_THRESHOLD) < of_maximum {
        return true;
    }
    let fraction = store(x87_div(amount, health));
    let of_health = store(x87_mul(fraction, hundred));
    if setting(e, KNOCKDOWN_CURRENT_HEALTH_THRESHOLD).partial_cmp(&of_health) != Some(Less) {
        return false;
    }
    let agility = store(x87_mul(actor_value(e, target, 10), double(e, DOUBLE_TEN)));
    let resistance = store(x87_add(
        x87_mul(setting(e, KNOCKDOWN_AGIL_MULT), agility),
        setting_operand(e, KNOCKDOWN_AGIL_BASE),
    ));
    let force = store(x87_add(
        x87_mul(amount, setting_operand(e, KNOCKDOWN_DAMAGE_MULT)),
        setting_operand(e, KNOCKDOWN_DAMAGE_BASE),
    ));
    let mut chance = store(x87_div(force, resistance));
    if setting(e, KNOCKDOWN_CHANCE) <= chance {
        chance = store(setting(e, KNOCKDOWN_CHANCE));
    }
    chance = store(x87_mul(chance, double(e, DOUBLE_THOUSAND)));
    let roll = random(e) % 1000;
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, chance));
    (roll as i32) < i32::from_le_bytes(crt::low_word(whole).to_le_bytes())
}

// Typed from 00646580
/// `CombatFormulas::GetKnockbackSpeed` (Xbox PDB, `cdecl`): `(fKnockbackAgilMult * agility * 10 +
/// fKnockbackAgilBase) * (amount * fKnockbackDamageMult + fKnockbackDamageBase)`, the agility the
/// target's value 10.
pub fn knockback_speed(e: &mut Engine, target: u32, amount: i32) -> f32 {
    let agility = store(x87_mul(actor_value(e, target, 10), double(e, DOUBLE_TEN)));
    let from_agility = store(x87_add(
        x87_mul(setting(e, KNOCKBACK_AGIL_MULT), agility),
        setting_operand(e, KNOCKBACK_AGIL_BASE),
    ));
    let from_damage = store(x87_add(
        x87_mul(f64::from(amount), setting_operand(e, KNOCKBACK_DAMAGE_MULT)),
        setting_operand(e, KNOCKBACK_DAMAGE_BASE),
    ));
    store32(x87_mul(from_agility, from_damage))
}

// Typed from 006465f0
/// `CombatFormulas::GetRandomBetween` (Xbox PDB, `cdecl`): the smaller of the two floats when they
/// are equal, else `RandomFloat(smaller, greater)` (also for a NaN).
pub fn random_between(e: &mut Engine, first: f32, second: f32) -> f32 {
    let low = float_min(e, quiet(first), quiet(second));
    let high = float_max(e, quiet(first), quiet(second));
    if high == low {
        return low;
    }
    e.call(RANDOM_FLOAT, &args![low, high]).f32()
}

// Typed from 00646660
/// `fArrowWeakGravity * (1 - weight) + weight * (fArrowGravityBase - second * fArrowGravityMult)`,
/// 0 when negative.
pub fn arrow_gravity(e: &mut Engine, weight: f32, second: f32) -> f32 {
    let second = store(x87_load32(second.to_bits()));
    let gravity = store(x87_sub(
        setting_operand(e, ARROW_GRAVITY_BASE),
        x87_mul(second, setting_operand(e, ARROW_GRAVITY_MULT)),
    ));
    let weight = x87_load32(weight.to_bits());
    let strong = x87_mul(weight, gravity);
    let rest = x87_sub(1.0, weight);
    let mut result = store(x87_add(
        x87_mul(setting(e, ARROW_WEAK_GRAVITY), rest),
        strong,
    ));
    if result < double(e, DOUBLE_ZERO) {
        result = 0.0;
    }
    store32(result)
}

// Typed from 006466e0
/// The death force (`ranged` picks the `fDeathForceRanged` settings): `t = min(1, max((|value| -
/// damage min) / (damage max - damage min), 0))` (`00408840` the absolute value) gives `(force max -
/// force min) * t + force min`.
pub fn death_force(e: &mut Engine, value: f32, ranged: bool) -> f32 {
    let pick = |ranged_setting, other| if ranged { ranged_setting } else { other };
    let damage_min = store(setting(
        e,
        pick(DEATH_FORCE_RANGED_DAMAGE_MIN, DEATH_FORCE_DAMAGE_MIN),
    ));
    let damage_max = store(setting(
        e,
        pick(DEATH_FORCE_RANGED_DAMAGE_MAX, DEATH_FORCE_DAMAGE_MAX),
    ));
    let force_min = store(setting(
        e,
        pick(DEATH_FORCE_RANGED_FORCE_MIN, DEATH_FORCE_FORCE_MIN),
    ));
    let force_max = store(setting(
        e,
        pick(DEATH_FORCE_RANGED_FORCE_MAX, DEATH_FORCE_FORCE_MAX),
    ));
    let absolute = typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, quiet(value))
    );
    let absolute = store(f64::from(absolute));
    let fraction = store(x87_div(
        x87_sub(absolute, damage_min),
        x87_sub(damage_max, damage_min),
    ));
    let at_least_zero = float_max(e, store32(fraction), 0.0);
    let parameter = store(f64::from(float_min(e, 1.0, at_least_zero)));
    store32(x87_add(
        x87_mul(x87_sub(force_max, force_min), parameter),
        force_min,
    ))
}

// ---- limbs and spread ----
// Typed from 00646800
/// `CombatFormulas::GetBodyPartCondition` (Xbox PDB, `cdecl`): for a value 0x19 to 0x1f (the
/// limbs) `min(100, the owner's value)`, made 1 or 0 (above 0 or not) unless `keep_value`; 1 for
/// any other.
pub fn body_part_condition(e: &mut Engine, owner: u32, index: i32, keep_value: bool) -> f32 {
    let mut condition = 1.0;
    if (0x19..=0x1f).contains(&index) {
        let value = e.vcall(owner, SLOT_VALUE, &args![index as u32]).f64();
        let hundred = store32(load(e, FLOAT_HUNDRED));
        condition = store(f64::from(float_min(e, hundred, store32(value))));
        if !keep_value {
            condition = if condition > double(e, DOUBLE_ZERO) {
                1.0
            } else {
                0.0
            };
        }
    }
    store32(condition)
}

// Typed from 00646880
/// The arms' condition for a weapon type (by the exe's jump table): for 0, 2 and 5 to 9 the mean
/// of limbs 0x1b and 0x1c, for the others (1, 3, 4 and past 9, unsigned) limb 0x1c, both through
/// `GetBodyPartCondition`.
pub fn arm_condition(e: &mut Engine, owner: u32, kind: i32) -> f32 {
    match kind as u32 {
        0 | 2 | 5..=9 => {
            let first = typed_call!(
                FAMILY,
                0x0064_6800,
                body_part_condition(e, owner, 0x1b, false)
            );
            let second = typed_call!(
                FAMILY,
                0x0064_6800,
                body_part_condition(e, owner, 0x1c, false)
            );
            let sum = x87_add(f64::from(second), f64::from(first));
            store32(x87_div(sum, double(e, DOUBLE_TWO)))
        }
        _ => typed_call!(
            FAMILY,
            0x0064_6800,
            body_part_condition(e, owner, 0x1c, false)
        ),
    }
}

// Typed from 00646910
/// The shooter's gun spread: the stance penalties (`fStandingSpreadPenalty` unless `moving`,
/// `fWalkingSpreadPenalty` or `fRunningSpreadPenalty` divided by the player's perk factor (entry
/// point 0x36, at least 1), `fUnaimedSpreadPenalty` unless `aimed`), with the actor's value 0x48 at
/// 0 the crippled arm penalties (limbs 0x1b and 0x1c at 0; one or both, one or two handed by
/// `00646cb0`), the strength term (`00647810`: the weapon's grouping, the strength truncated and
/// entry point 0x35's bonus) and the skill term (`00647870`), times `1 - skill *
/// fWobbleToSkillConversion / 100`, and not below `fMinGunSpreadValue`. The third word is unused.
#[allow(clippy::too_many_arguments)]
pub fn gun_spread(
    e: &mut Engine,
    actor: u32,
    weapon: u32,
    _unused_2: u32,
    aimed: bool,
    moving: bool,
    walking: bool,
    running: bool,
) -> f32 {
    let mut perk_bits = 1.0f32.to_bits();
    let mut spread = 0.0;
    if actor == player(e) {
        let current_player = player(e);
        perk_bits = entry_point(e, 0x36, &[current_player, weapon], 1.0).to_bits();
        if x87_load32(perk_bits) < double(e, DOUBLE_ONE) {
            perk_bits = 1.0f32.to_bits();
        }
    }
    if !moving {
        spread = store(x87_add(spread, setting_operand(e, STANDING_SPREAD_PENALTY)));
    }
    if walking {
        let penalty = x87_div(setting(e, WALKING_SPREAD_PENALTY), x87_m32(perk_bits));
        spread = store(x87_add(penalty, spread));
    } else if running {
        let penalty = x87_div(setting(e, RUNNING_SPREAD_PENALTY), x87_m32(perk_bits));
        spread = store(x87_add(penalty, spread));
    }
    if !aimed {
        spread = store(x87_add(spread, setting_operand(e, UNAIMED_SPREAD_PENALTY)));
    }
    let owner = actor_value_owner(actor);
    let first = typed_call!(
        FAMILY,
        0x0064_6800,
        body_part_condition(e, owner, 0x1b, false)
    );
    let owner = actor_value_owner(actor);
    let second = typed_call!(
        FAMILY,
        0x0064_6800,
        body_part_condition(e, owner, 0x1c, false)
    );
    // Limb 0x19's condition is stored and never read.
    let owner = actor_value_owner(actor);
    typed_call!(
        FAMILY,
        0x0064_6800,
        body_part_condition(e, owner, 0x19, false)
    );
    let owner = at(actor, ACTOR_VALUE_OWNER);
    if e.vcall(owner, SLOT_VALUE_INT, &args![0x48u32]).u32() == 0 {
        let zero = double(e, DOUBLE_ZERO);
        let first_lost = f64::from(first) == zero;
        let second_lost = f64::from(second) == zero;
        let penalty = if first_lost && second_lost {
            if typed_call!(FAMILY, 0x0064_6cb0, two_handed(e, weapon)) {
                Some(CRIPPLED_ARMS_2H_SPREAD_PENALTY)
            } else {
                Some(CRIPPLED_ARMS_1H_SPREAD_PENALTY)
            }
        } else if first_lost || second_lost {
            if typed_call!(FAMILY, 0x0064_6cb0, two_handed(e, weapon)) {
                Some(CRIPPLED_ARM_2H_SPREAD_PENALTY)
            } else if second_lost {
                Some(CRIPPLED_ARM_1H_SPREAD_PENALTY)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(penalty) = penalty {
            spread = store(x87_add(spread, setting_operand(e, penalty)));
        }
    }
    let strength = chop(actor_value(e, at(actor, ACTOR_VALUE_OWNER), 5));
    let bonus = entry_point(e, 0x35, &[actor, weapon], 0.0);
    let bonus = chop(x87_load32(bonus.to_bits()));
    let grouping = typed_call!(
        facegen::FAMILY,
        0x0066_3b60,
        facegen::ninode::grouping(e, Ptr::new(weapon))
    );
    let strength_term = typed_call!(
        FAMILY,
        0x0064_7810,
        strength_penalty(e, grouping, strength, bonus)
    );
    spread = store(x87_add(spread, f64::from(strength_term)));
    let skill = if weapon != 0 {
        typed_call!(
            ai::FAMILY,
            0x008d_85e0,
            ai::actor_steps::word_15c(e, Ptr::new(weapon))
        )
    } else {
        0x2d
    };
    let skill_value = e
        .call(ACTOR_VALUE_INT, &args![at(actor, ACTOR_VALUE_OWNER), skill])
        .i32();
    let skill_value = store(f64::from(skill_value));
    let skill_truncated = chop(skill_value);
    let requirement = e.call(WEAPON_SKILL_REQUIREMENT, &args![weapon]).u32();
    let skill_term = typed_call!(
        FAMILY,
        0x0064_7870,
        skill_penalty(e, requirement, skill_truncated, 0)
    );
    spread = store(x87_add(spread, f64::from(skill_term)));
    let wobble = x87_mul(skill_value, setting_operand(e, WOBBLE_TO_SKILL_CONVERSION));
    let wobble = store(x87_sub(1.0, x87_mul(wobble, double(e, DOUBLE_HUNDREDTH))));
    spread = store(x87_mul(spread, wobble));
    let minimum = setting(e, MIN_GUN_SPREAD_VALUE);
    if minimum > spread {
        spread = store(setting(e, MIN_GUN_SPREAD_VALUE));
    }
    store32(spread)
}

// Typed from 00646cb0
/// Whether the weapon's type (the signed byte at +0xf4) is 2, 5, 6, 8 or 9 (the exe's jump table
/// over the type less 2): the two-handed types.
pub fn two_handed(e: &mut Engine, this: u32) -> bool {
    matches!(e.mem.i8(at(this, WEAPON_TYPE_BYTE)), 2 | 5 | 6 | 8 | 9)
}

// Typed from 00646d40
/// 1 for a condition above 0.5, else `1 - (0.5 - condition) * 1`.
pub fn half_condition_factor(e: &mut Engine, condition: f32) -> f32 {
    let condition = x87_load32(condition.to_bits());
    let half = double(e, DOUBLE_HALF);
    if condition > half {
        return 1.0;
    }
    let below = x87_mul(x87_sub(half, condition), double(e, DOUBLE_ONE));
    store32(x87_sub(1.0, below))
}

// Typed from 00646d80
/// The owner's value 0xe divided by the weapon's float `00821640` (when its flag bit 1 is set, and
/// not 0), times the weapon's float `008d1eb0` when that is not negative. The weapon's type is read
/// and not used.
pub fn value_per_weapon_float(e: &mut Engine, owner: u32, weapon: u32) -> f32 {
    if weapon != 0 {
        weapon_type(e, weapon);
    }
    let mut divisor = 1.0;
    if weapon != 0 && e.call(WEAPON_FLAG_2, &args![weapon]).bool() {
        divisor = store(e.call(WEAPON_FLOAT_821640, &args![weapon]).f64());
    }
    if divisor == double(e, DOUBLE_ZERO) {
        divisor = 1.0;
    }
    let value = if owner != 0 {
        store(e.vcall(owner, SLOT_VALUE, &args![0xeu32]).f64())
    } else {
        0.0
    };
    let mut result = store(x87_div(value, divisor));
    if weapon != 0 {
        let factor = e.call(WEAPON_FLOAT_8D1EB0, &args![weapon]).f64();
        if factor >= double(e, DOUBLE_ZERO) {
            let factor = e.call(WEAPON_FLOAT_8D1EB0, &args![weapon]).f64();
            result = store(x87_mul(factor, result));
        }
    }
    store32(result)
}

// Typed from 00646e50
/// The dismemberment roll: a `rand() % 100` roll sets the byte at `explode` when below the explode
/// chance (`explode_base + extra` when `direct`, else `(extra + iCombatExplodePartChance) *
/// explode_base / 100` by `_ftol2_sse`), else the byte at `dismember` when below `dismember_base +
/// iCombatDismemberPartChance` (both cleared first). With a target and one of them set, the
/// target's override (`008a16b0`) 1, 2 or 3 makes it dismember only, explode only or neither. The
/// first word is unused.
#[allow(clippy::too_many_arguments)]
pub fn dismember_roll(
    e: &mut Engine,
    _unused_0: u32,
    target: u32,
    explode_base: i32,
    dismember_base: i32,
    extra: i32,
    direct: bool,
    dismember: u32,
    explode: u32,
) {
    e.mem.set_u8(dismember, 0);
    e.mem.set_u8(explode, 0);
    let roll = (random(e) % 100) as i32;
    let explode_chance = if direct {
        explode_base.wrapping_add(extra)
    } else {
        let sum = extra.wrapping_add(integer_setting(e, COMBAT_EXPLODE_PART_CHANCE));
        let scale = x87_mul(f64::from(explode_base), double(e, DOUBLE_HUNDREDTH));
        let chance = x87_mul(f64::from(sum), scale);
        let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, chance));
        i32::from_le_bytes(crt::low_word(whole).to_le_bytes())
    };
    let dismember_chance =
        dismember_base.wrapping_add(integer_setting(e, COMBAT_DISMEMBER_PART_CHANCE));
    if roll < explode_chance {
        e.mem.set_u8(explode, 1);
    } else if roll < dismember_chance {
        e.mem.set_u8(dismember, 1);
    }
    if target != 0 && (e.mem.u8(explode) != 0 || e.mem.u8(dismember) != 0) {
        let (explode_value, dismember_value) =
            match e.call(DISMEMBER_OVERRIDE, &args![target]).u32() {
                1 => (0, 1),
                2 => (1, 0),
                3 => (0, 0),
                _ => return,
            };
        e.mem.set_u8(explode, explode_value);
        e.mem.set_u8(dismember, dismember_value);
    }
}

// Typed from 00646f50
/// The weapon's range (the float at +0x124).
pub fn weapon_range(e: &mut Engine, this: u32) -> f32 {
    float_field(e, this, WEAPON_RANGE)
}

// Typed from 00646f70
/// `CombatFormulas::GetVATSChanceToHit` (Xbox PDB, `cdecl`, 12 words): the chance (a fraction) that
/// an attack on `target` hits in V.A.T.S. A weapon that is not melee: 0 out of a fused
/// projectile's range; a thrown one by its range odds, the arm condition and the grenade skill; a
/// gun (0 beyond the range of one with flag 0x20) by its spread cone against the target's area and
/// the visible share; destructible and grenade targets as a percentage below 1 made 1. Melee: 100
/// within `fVATSMeleeMaxDistance`. Then the stealth bonus (the target's value 0x31 or the
/// shooter's 0x30 above 0, and the player's entry point 0x45 not above 0), at most
/// `fVATSMaxChance`, over 100. `log`, when not null, gets the exe's debug lines. The fourth and
/// fifth words are unused.
#[allow(clippy::too_many_arguments)]
pub fn vats_chance_to_hit(
    e: &mut Engine,
    shooter: u32,
    target: u32,
    weapon: u32,
    _unused_3: u32,
    _unused_4: u32,
    spread_bonus: f32,
    projectile: u32,
    ammo: u32,
    base_chance: f32,
    distance: f32,
    bound_size: f32,
    log: u32,
) -> f32 {
    let mut chance = 0.0;
    let destructible = target != 0
        && e.call(REFERENCE_FLAG_TEST, &args![target]).bool()
        && !e.vcall(target, SLOT_IS_ACTOR, &[]).bool();
    let grenade = e.vcall(target, SLOT_IS_GRENADE, &[]).bool();
    let target_owner = if target != 0 && e.vcall(target, SLOT_IS_ACTOR, &[]).bool() {
        actor_value_owner(target)
    } else {
        0
    };
    let mut base_value = if projectile != 0 {
        f64::from(e.call(PROJECTILE_BYTE, &args![projectile]).u8())
    } else if ammo != 0 {
        f64::from(typed_call!(
            FAMILY,
            0x0064_7730,
            ammo_projectiles(e, ammo, false)
        ))
    } else {
        1.0
    };
    if grenade {
        base_value = 1.0;
    }
    if log != 0 && (destructible || grenade) {
        let grenade_text = if grenade {
            LOG_GRENADE_TARGET
        } else {
            EMPTY_TEXT
        };
        let destructible_text = if destructible {
            LOG_DESTRUCTIBLE_TARGET
        } else {
            EMPTY_TEXT
        };
        e.vcall(
            log,
            SLOT_LOG,
            &args![1u32, 3u32, LOG_TWO_TEXTS, destructible_text, grenade_text],
        );
    }
    let screen = store32(setting(e, VATS_SCREEN_PERCENT_FACTOR));
    let visible_share = store(f64::from(float_min(e, screen, 1.0)));
    let seen = x87_mul(visible_share, x87_m32(base_chance.to_bits()));
    let visible = store(x87_add(seen, x87_sub(1.0, visible_share)));
    let zero = double(e, DOUBLE_ZERO);
    let hundred = double(e, DOUBLE_HUNDRED);
    let distance_loaded = x87_load32(distance.to_bits());
    if weapon != 0 && !is_melee(e, weapon) {
        if typed_call!(FAMILY, 0x0052_5ae0, ammo_object(e, weapon, shooter)) != 0 {
            let fused = typed_call!(FAMILY, 0x0052_5ae0, ammo_object(e, weapon, shooter));
            let height = typed_call!(
                game_update::FAMILY,
                0x0045_cd80,
                game_update::tes_settings::world_space_water_height(e, Ptr::new(fused))
            );
            if f64::from(height) != zero {
                if log != 0 {
                    log_line(e, log, LOG_OUT_OF_EXPLOSION_RANGE, &[]);
                }
                return 0.0;
            }
        }
        if e.call(WEAPON_IS_THROWN, &args![weapon]).bool() {
            let range = store(f64::from(typed_call!(
                FAMILY,
                0x0064_6f50,
                weapon_range(e, weapon)
            )));
            let thrown_range = x87_mul(range, setting_operand(e, VATS_THROWN_WEAPON_RANGE_MULT));
            if distance_loaded > thrown_range {
                if log != 0 {
                    log_line(e, log, LOG_OUT_OF_THROWN_RANGE, &[]);
                }
                return 0.0;
            }
            let max_range = store(x87_mul(range, setting_operand(e, VATS_GRENADE_RANGE_MULT)));
            let gap = store(x87_sub(
                max_range,
                setting_operand(e, VATS_GRENADE_RANGE_MIN),
            ));
            let beyond = store32(x87_sub(
                distance_loaded,
                setting_operand(e, VATS_GRENADE_RANGE_MIN),
            ));
            let beyond = f64::from(float_max(e, beyond, 0.0));
            let odds = store(x87_sub(1.0, x87_div(beyond, gap)));
            let kind = if weapon != 0 {
                weapon_type(e, weapon)
            } else {
                0
            };
            let arms = typed_call!(FAMILY, 0x0064_6880, arm_condition(e, shooter, kind));
            let arm = if f64::from(arms) <= zero {
                store(x87_sub(1.0, setting(e, CRIPPLED_ARM_1H_SPREAD_PENALTY)))
            } else {
                1.0
            };
            let skill = typed_call!(
                ai::FAMILY,
                0x008d_85e0,
                ai::actor_steps::word_15c(e, Ptr::new(weapon))
            );
            let skill = actor_value(e, shooter, skill);
            let skill_term = x87_div(
                x87_mul(setting(e, VATS_GRENADE_SKILL_FACTOR), skill),
                hundred,
            );
            let base = x87_sub(1.0, setting(e, VATS_SKILL_FACTOR));
            let skill_part = store(x87_mul(x87_add(base, skill_term), arm));
            let sum = x87_add(odds, skill_part);
            let sum = x87_mul(sum, setting_operand(e, VATS_GRENADE_CHANCE_MULT));
            chance = store(x87_mul(sum, hundred));
            if log != 0 {
                log_line(e, log, LOG_MOD_MAX_RANGE, &[max_range, gap, odds]);
                log_line(e, log, LOG_ARM_CONDITION, &[arm, skill_part, chance]);
            }
        } else {
            if e.call(WEAPON_IS_GUN_3_TO_9, &args![weapon]).bool()
                && typed_call!(FAMILY, 0x0064_7790, flag_12c_20(e, weapon))
            {
                let range = typed_call!(FAMILY, 0x0064_6f50, weapon_range(e, weapon));
                if distance_loaded > f64::from(range) {
                    return 0.0;
                }
            }
            let mut spread_factor = 1.0;
            if e.call(WEAPON_IS_GUN_3_TO_9, &args![weapon]).bool() {
                let spread = e.call(WEAPON_SPREAD, &args![weapon, 0u32]).f64();
                spread_factor = store(x87_add(spread, x87_m32(spread_bonus.to_bits())));
            }
            let angle = x87_mul(spread_factor, setting_operand(e, VATS_SPREAD_MULT));
            let angle = store32(x87_mul(angle, double(e, DOUBLE_DEGREES_TO_RADIANS)));
            let tangent = e.call(TANGENT, &args![angle]).f64();
            let radius = store(x87_mul(tangent, x87_m32(distance.to_bits())));
            let area = store(x87_mul(x87_mul(radius, radius), double(e, DOUBLE_PI)));
            let bound = x87_load32(bound_size.to_bits());
            let mut target_area = store(x87_mul(
                x87_div(bound, double(e, DOUBLE_THREE)),
                x87_m32(bound_size.to_bits()),
            ));
            if grenade {
                target_area = store(setting(e, VATS_GRENADE_TARGET_AREA));
            } else {
                let diameter = x87_add(radius, radius);
                if bound > diameter {
                    let share = x87_div(diameter, x87_m32(bound_size.to_bits()));
                    target_area = store(x87_mul(share, target_area));
                }
                if destructible {
                    target_area = store(x87_mul(
                        target_area,
                        setting_operand(e, VATS_DESTRUCTIBLE_MULT),
                    ));
                }
            }
            let mut range_spread = 0.0;
            if area > zero {
                let maximum = store32(setting(e, VATS_RANGE_SPREAD_MAX));
                let ratio = store32(x87_div(target_area, area));
                range_spread = store(f64::from(float_min(e, ratio, maximum)));
            }
            let product = x87_mul(setting(e, VATS_HIT_CHANCE_MULT), visible);
            let product = x87_mul(x87_mul(product, range_spread), base_value);
            chance = store(product);
            if log != 0 {
                log_line(e, log, LOG_BOUND_SIZE, &[bound, base_value]);
                log_line(e, log, LOG_SPREAD_FACTOR, &[spread_factor, radius, area]);
                log_line(
                    e,
                    log,
                    LOG_TARGET_AREA,
                    &[target_area, range_spread, chance],
                );
            }
        }
        if destructible || grenade {
            chance = store(x87_mul(chance, hundred));
            if chance > zero && chance < double(e, DOUBLE_ONE) {
                chance = 1.0;
            }
            if log != 0 {
                log_line(e, log, LOG_GRENADE_CHANCE, &[chance]);
            }
        }
    } else if setting(e, VATS_MELEE_MAX_DISTANCE) >= distance_loaded {
        if log != 0 {
            log_line(e, log, LOG_MELEE_ASSUME_100, &[]);
        }
        chance = store(load(e, FLOAT_HUNDRED));
    } else if log != 0 {
        log_line(e, log, LOG_MELEE_OUT_OF_RANGE, &[]);
    }
    if target_owner != 0
        && (e.vcall(target_owner, SLOT_VALUE_INT, &args![0x31u32]).i32() > 0
            || e.vcall(shooter, SLOT_VALUE_INT, &args![0x30u32]).i32() > 0)
    {
        if log != 0 {
            let bonus = x87_mul(chance, setting_operand(e, VATS_STEALTH_MULT));
            log_line(e, log, LOG_STEALTH_BONUS, &[chance, bonus]);
        }
        let current_player = player(e);
        let perk = entry_point(e, 0x45, &[current_player], 0.0);
        if x87_load32(perk.to_bits()) <= zero {
            chance = store(x87_mul(chance, setting_operand(e, VATS_STEALTH_MULT)));
        }
    }
    let maximum = store32(setting(e, VATS_MAX_CHANCE));
    let limited = float_min(e, store32(chance), maximum);
    store32(x87_div(f64::from(limited), hundred))
}

// Typed from 00647730
/// The projectiles a shot of the ammunition's weapon: the byte at +0x11c, plus, when `with_mod`,
/// the mod effect value 13 truncated (`FISTP dword`; the sum is `AL`, wrapping at 8 bits).
pub fn ammo_projectiles(e: &mut Engine, this: u32, with_mod: bool) -> u8 {
    if with_mod {
        let value = e
            .call(WEAPON_MOD_EFFECT_VALUE, &args![this, 0xdu32, 0u32])
            .f64();
        let whole = fistp_chop(value).to_le_bytes()[0];
        whole.wrapping_add(e.mem.u8(at(this, WEAPON_BYTE_11C)))
    } else {
        e.mem.u8(at(this, WEAPON_BYTE_11C))
    }
}

// Typed from 00647790
/// Whether bit 5 (0x20) of the weapon's word at +0x12c is set.
pub fn flag_12c_20(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, WEAPON_FLAGS_12C)) & 0x20 != 0
}

/// The setting `table[index]`'s value for an index 0 to 9, else 0.
fn decile_setting(e: &mut Engine, table: u32, index: i32) -> f32 {
    if !(0..10).contains(&index) {
        return 0.0;
    }
    let setting_object = e.mem.u32(at(table, (index as u32).wrapping_mul(4)));
    store32(setting(e, setting_object))
}

// Typed from 006477b0
/// `CombatFormulas::GetWeaponConditionJamMult` (Xbox PDB, `cdecl`): `fWeaponConditionJam<index>`
/// for a condition decile 0 to 9, else 0.
pub fn condition_jam_mult(e: &mut Engine, index: i32) -> f32 {
    decile_setting(e, JAM_SETTINGS, index)
}

// Typed from 006477e0
/// The same for `fWeaponConditionReloadJam<index>`.
pub fn condition_reload_jam_mult(e: &mut Engine, index: i32) -> f32 {
    decile_setting(e, RELOAD_JAM_SETTINGS, index)
}

// Typed from 00647810
/// `fWeapStrengthReqPenalty * clamp(required - strength - bonus, 0, 10)` (signed clamp `00647ba0`
/// on a stack word), the difference 0 when `strength` is above `required` (unsigned).
pub fn strength_penalty(e: &mut Engine, required: u32, strength: u32, bonus: u32) -> f32 {
    let missing = if strength > required {
        0
    } else {
        required.wrapping_sub(strength).wrapping_sub(bonus)
    };
    let clamped = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), missing);
        e.call(CLAMP_INT, &args![slot.addr(), 0u32, 10u32]);
        e.mem.i32(slot.addr())
    });
    store32(x87_mul(
        setting(e, WEAP_STRENGTH_REQ_PENALTY),
        f64::from(clamped),
    ))
}

// Typed from 00647870
/// The skill's: the shortfall `required - skill - bonus` (when `skill` is not above `required`,
/// unsigned) made a float, divided by 10, rounded (`00476b20`) and truncated (`FISTP qword`),
/// clamped to 0 to 10 (unsigned, `00647bd0`), times `fWeapStrengthReqPenalty`.
pub fn skill_penalty(e: &mut Engine, required: u32, skill: u32, bonus: u32) -> f32 {
    let mut steps = 0u32;
    if skill <= required {
        let shortfall = required.wrapping_sub(skill).wrapping_sub(bonus);
        let shortfall = store(f64::from(shortfall));
        let tenths = store32(x87_div(shortfall, double(e, DOUBLE_TEN)));
        let rounded = e.call(ROUND_FLOAT, &args![tenths]).f64();
        steps = chop(store(rounded));
        steps = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), steps);
            e.call(CLAMP_UINT, &args![slot.addr(), 0u32, 10u32]);
            e.mem.u32(slot.addr())
        });
    }
    store32(x87_mul(
        setting(e, WEAP_STRENGTH_REQ_PENALTY),
        f64::from(steps),
    ))
}

// Typed from 00647920
/// `CombatFormulas::CalcExplosionPower` (Xbox PDB, `cdecl`): `1 - (second / first)^2` when `second`
/// is not above `first` (ordered), else 0.
pub fn explosion_power(_e: &mut Engine, first: f32, second: f32) -> f32 {
    let first_loaded = x87_load32(first.to_bits());
    let second_loaded = x87_load32(second.to_bits());
    if !matches!(second_loaded.partial_cmp(&first_loaded), Some(Less | Equal)) {
        return 0.0;
    }
    let ratio = store(x87_div(second_loaded, x87_m32(first.to_bits())));
    let square = store(x87_mul(ratio, ratio));
    store32(x87_sub(1.0, square))
}
