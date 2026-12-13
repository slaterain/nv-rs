//! The actor value unit of `fallout shared` (batch forms-001): `ActorValueInfo` (form type
//! 0x59) and the actor value tables, each as the exe does it.
//!
//! `ActorValueInfo` is 0xc4 bytes: the component vtables (at +0, +0x18, +0x24 and +0x2c), the
//! full name at +0x18, the description at +0x24, the icon at +0x2c, the script name at +0x38,
//! the abbreviation string at +0x3c, the flags at +0x44, the section at +0x48, the derivation
//! function at +0x4c, the mapping function at +0x50, the modified callback at +0x54, the count
//! of dependent actor values at +0x58 and their 15 words from +0x5c, the enum count at +0x98
//! and the 10 enum names from +0x9c. The registered infos are the words at `011d61c8`, one per
//! of the 0x4d actor values; `011d6154` is set once they are registered.
//!
//! **Native.** The pure bodies (the badge, section, entry and range tables) are done in place,
//! and so is every one-line read and write of the forms. Calls inside this batch are
//! `typed_call!`s; the addresses outside it stay calls by address, exactly as the translation
//! makes them: the table's lookup (`0066e920`), the components' text (`00408da0`), the string
//! length (`0044a670` is this family's), the flag test (`00406d70`), the float min and max
//! (`0040ebd0`, `00404010`), `_ftol2` (`00ec62c0`), and the constructor's, destructor's, loader's
//! and writer's helpers. The two seams inside the unit run where they do: JohnnyGuitar NVSE's
//! after the name format (`0066ff57`) and JIP LN's DamageActorValue before the modified callback
//! (`0066ee72`), the callback called with the words as the hook leaves them.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too,
//! so the float maths is the exe's x87 maths (`x87::*`), each result stored as the `f32` the
//! exe stores, and the two `_ftol2` conversions stay calls by address.

use super::{ai_form, debug_string, fallout_shared, tesform, FAMILY};
use engine_core::abi::Ret;
use engine_core::extend::Hook;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The fields of `ActorValueInfo` (Xbox PDB names; 0xc4 bytes on PC).
const FULL_NAME: u32 = 0x18;
const DESCRIPTION: u32 = 0x24;
const ICON: u32 = 0x2c;
const SCRIPT_NAME: u32 = 0x38;
const ABBREVIATION: u32 = 0x3c;
const FLAGS: u32 = 0x44;
const SECTION: u32 = 0x48;
const DERIVATION_FUNCTION: u32 = 0x4c;
const MAPPING_FUNCTION: u32 = 0x50;
const MODIFIED_CALLBACK: u32 = 0x54;
const NUM_DEPENDENT_ACTOR_VALUES: u32 = 0x58;
const DEPENDENT_ACTOR_VALUES: u32 = 0x5c;
const ENUM_COUNT: u32 = 0x98;
const ENUM_NAMES: u32 = 0x9c;
/// How many actor values there are.
const ACTOR_VALUE_COUNT: u32 = 0x4d;
/// The registered `ActorValueInfo*` of each actor value.
const ACTOR_VALUE_INFOS: u32 = 0x011d_61c8;
/// Set once the actor values are registered.
const ACTOR_VALUES_REGISTERED: u32 = 0x011d_6154;
/// The size of an `ActorValueInfo`.
const ACTOR_VALUE_INFO_SIZE: u32 = 0xc4;
/// `0066e920` (`cdecl`, one word): the info of an actor value, 0 outside `0..0x4d`.
const ACTOR_VALUE_INFO: u32 = 0x0066_e920;
/// `00408da0` (`thiscall`): the text of a name or texture component.
const COMPONENT_NAME: u32 = 0x0040_8da0;
/// `00406d70` (`cdecl`: actor value, flag mask): whether the info has the flag.
const HAS_FLAG: u32 = 0x0040_6d70;
/// `0040ebd0` and `00404010` (`cdecl`, two floats): the smaller and the larger, in ST0.
const MIN_FLOAT: u32 = 0x0040_ebd0;
const MAX_FLOAT: u32 = 0x0040_4010;
/// `float` 100.0 (`01016410`) and 10.0 (`01017b78`).
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const TEN_FLOAT: u32 = 0x0101_7b78;
/// The `double` 0.0 at `01012060`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `_ftol2` (`00ec62c0`): ST0 truncated to an integer.
const FTOL: u32 = 0x00ec_62c0;
/// `00401000` and `00401030`: the allocator and the deallocator.
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `004a8f20` (`cdecl`): the smaller of two `int`s.
const MIN_INT: u32 = 0x004a_8f20;
/// `00404dc0`: a string compare (0 when equal).
const STRING_COMPARE: u32 = 0x0040_4dc0;
/// The weapon-skill badge textures `0066ea20` answers.
const BADGE_BIG_GUNS: u32 = 0x0106_755c;
const BADGE_ENERGY: u32 = 0x0106_7524;
const BADGE_EXPLOSIVES: u32 = 0x0106_74e8;
const BADGE_MELEE: u32 = 0x0106_74b4;
const BADGE_SMALL_ARMS: u32 = 0x0106_747c;
const BADGE_UNARMED: u32 = 0x0106_7444;
/// The chunks `ActorValueInfo`'s loader and writer know, as little-endian words.
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_ICON: u32 = 0x4e4f_4349;
/// The empty string's address (`01011584`).
const EMPTY_STRING: u32 = 0x0101_1584;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The low byte of a word (the exe truncates to `AL`).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The info of actor value `index` through `0066e920`.
fn info_of(e: &mut Engine, index: u32) -> u32 {
    e.call(ACTOR_VALUE_INFO, &args![index]).u32()
}

// Typed from 0066e950
/// `ActorValue::GetActorValueName` (Xbox PDB): the full name (the text of the component at
/// +0x18) when it is set and not empty, otherwise the script name (+0x38); 0 without an info.
pub fn actor_value_get_actor_value_name(e: &mut Engine, index: u32) -> u32 {
    let info = info_of(e, index);
    if info == 0 {
        return 0;
    }
    let full = at(info, FULL_NAME);
    if e.call(COMPONENT_NAME, &args![full]).u32() != 0 {
        let name = e.call(COMPONENT_NAME, &args![full]).u32();
        if typed_call!(FAMILY, 0x0044_a670, debug_string::text_length(e, name)) != 0 {
            return e.call(COMPONENT_NAME, &args![full]).u32();
        }
    }
    e.mem.u32(at(info, SCRIPT_NAME))
}

// Typed from 0066e9b0
/// `ActorValue::GetActorValueDesc` (Xbox PDB): the description of the component at +0x24 (its
/// virtual slot 0x10 with 0 and the chunk `DESC`); 0 without an info.
pub fn actor_value_get_actor_value_desc(e: &mut Engine, index: u32) -> u32 {
    let info = info_of(e, index);
    if info == 0 {
        return 0;
    }
    e.vcall(at(info, DESCRIPTION), 0x10, &args![0u32, CHUNK_DESC])
        .u32()
}

// Typed from 0066e9f0
/// `ActorValue::GetActorValueIcon` (Xbox PDB): the icon path of the component at +0x2c; 0
/// without an info.
pub fn actor_value_get_actor_value_icon(e: &mut Engine, index: u32) -> u32 {
    let info = info_of(e, index);
    if info == 0 {
        return 0;
    }
    e.call(COMPONENT_NAME, &args![at(info, ICON)]).u32()
}

// Typed from 0066ea20
/// `ActorValue::GetItemWeaponTypeBadge`: the badge texture path of a weapon skill's actor value
/// (the jump table over `index - 0x21` as `match` arms): 0x21 big guns, 0x22 energy weapons,
/// 0x23 explosives, 0x26 melee, 0x29 small arms, 0x2d unarmed; null for any other.
pub fn actor_value_get_item_weapon_type_badge(_e: &mut Engine, index: u32) -> u32 {
    match index.wrapping_sub(0x21) {
        0 => BADGE_BIG_GUNS,
        1 => BADGE_ENERGY,
        2 => BADGE_EXPLOSIVES,
        5 => BADGE_MELEE,
        8 => BADGE_SMALL_ARMS,
        0xc => BADGE_UNARMED,
        _ => 0,
    }
}

// Typed from 0066eac0
/// `ActorValue::GetActorValueScriptName`: the script name (+0x38) of the actor value's info,
/// null without one.
pub fn actor_value_get_actor_value_script_name(e: &mut Engine, index: u32) -> u32 {
    let info = info_of(e, index);
    if info == 0 {
        0
    } else {
        e.mem.u32(at(info, SCRIPT_NAME))
    }
}

// Typed from 0066eb00
/// `ActorValue::GetActorValueAbbreviation`: the characters of the abbreviation string (+0x3c);
/// 0 without an info.
pub fn actor_value_get_actor_value_abbreviation(e: &mut Engine, index: u32) -> u32 {
    let info = info_of(e, index);
    if info == 0 {
        return 0;
    }
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(info, ABBREVIATION))
    )
}

// Typed from 0066eb40
/// Unnamed: the first actor value whose registered info's script name (+0x38, the infos read
/// without a null test) compares equal to `name`, else 0x4d.
pub fn fn_0066eb40(e: &mut Engine, name: u32) -> u32 {
    let mut found = ACTOR_VALUE_COUNT;
    let mut index = 0u32;
    while (index as i32) < ACTOR_VALUE_COUNT as i32 && found == ACTOR_VALUE_COUNT {
        let info = e
            .mem
            .u32(ACTOR_VALUE_INFOS.wrapping_add(index.wrapping_mul(4)));
        let script_name = e.mem.u32(at(info, SCRIPT_NAME));
        if e.call(STRING_COMPARE, &args![script_name, name]).u32() == 0 {
            found = index;
        }
        index += 1;
    }
    found
}

// Typed from 0066eba0
/// Unnamed: true for the actor value indices 0x12 to 0x14, 0x34 and 0x3a to 0x3d (a jump table
/// over `index - 0x12`, 44 entries), false for every other.
pub fn fn_0066eba0(_e: &mut Engine, index: u32) -> bool {
    matches!(index, 0x12..=0x14 | 0x34 | 0x3a..=0x3d)
}

// Typed from 0066ec10
/// `ActorValue::ToActorValue` (Xbox PDB): the actor value of entry `index` of `section`:
/// 0 -> `index + 5`, 1 -> `+ 0xc`, 2 -> `+ 0x20`, 3 -> `index`, 4 -> `+ 0x19`, 5 -> `+ 0x2e`;
/// any other section 0. `index` is a `char`.
pub fn actor_value_to_actor_value(_e: &mut Engine, section: u32, index: i8) -> i32 {
    let index = i32::from(index);
    match section {
        0 => index + 5,
        1 => index + 0xc,
        2 => index + 0x20,
        3 => index,
        4 => index + 0x19,
        5 => index + 0x2e,
        _ => 0,
    }
}

// Typed from 0066ec80
/// The inverse of [`actor_value_to_actor_value`]: the entry of actor value `value` in `section`,
/// as a `char` in `AL` (`value - 5`, `- 0xc`, `- 0x20`, itself, `- 0x19`, `- 0x2e` for sections
/// 0 to 5), 0 for any other section.
pub fn fn_0066ec80(_e: &mut Engine, section: u32, value: u32) -> u8 {
    match section {
        0 => low_byte(value.wrapping_sub(5)),
        1 => low_byte(value.wrapping_sub(0xc)),
        2 => low_byte(value.wrapping_sub(0x20)),
        3 => low_byte(value),
        4 => low_byte(value.wrapping_sub(0x19)),
        5 => low_byte(value.wrapping_sub(0x2e)),
        _ => 0,
    }
}

// Typed from 0066ecf0
/// `ActorValue::GetSectionCount` (Xbox PDB): the number of actor values of a section (7, 0x14,
/// 0xe, 5, 7, 0x10 for sections 0 to 5), 0 otherwise.
pub fn actor_value_get_section_count(_e: &mut Engine, section: u32) -> u32 {
    match section {
        0 => 7,
        1 => 0x14,
        2 => 0xe,
        3 => 5,
        4 => 7,
        5 => 0x10,
        _ => 0,
    }
}

// Typed from 0066ed60
/// Derives an actor value (owner, actor value, `float*` result): `*result` becomes 0, and when
/// the info has a derivation function (+0x4c), its `float` for `(owner, index)`, answering true.
pub fn fn_0066ed60(e: &mut Engine, owner: u32, index: u32, result: u32) -> bool {
    e.mem.set_u32(result, x87_store32(0.0));
    let info = info_of(e, index);
    if info == 0 {
        return false;
    }
    let derive = e.mem.u32(at(info, DERIVATION_FUNCTION));
    if derive == 0 {
        return false;
    }
    let value = e.call(derive, &args![owner, index]).f64();
    e.mem.set_u32(result, x87_store32(value));
    true
}

// Typed from 0066edc0
/// `ActorValue::GetDependentActorValues` (Xbox PDB): the address of the info's dependent list
/// (+0x5c) with its count in `*count`; 0 and a count of 0 without an info.
pub fn actor_value_get_dependent_actor_values(e: &mut Engine, index: u32, count: u32) -> u32 {
    e.mem.set_u32(count, 0);
    let info = info_of(e, index);
    if info == 0 {
        return 0;
    }
    let n = e.mem.u32(at(info, NUM_DEPENDENT_ACTOR_VALUES));
    e.mem.set_u32(count, n);
    at(info, DEPENDENT_ACTOR_VALUES)
}

// Typed from 0066ee10
/// Whether the actor value has a modified callback (+0x54).
pub fn fn_0066ee10(e: &mut Engine, index: u32) -> bool {
    let info = info_of(e, index);
    info != 0 && e.mem.u32(at(info, MODIFIED_CALLBACK)) != 0
}

// Typed from 0066ee50
/// Runs the actor value's modified callback (+0x54) when it has one.
///
/// The seam before the callback (`0x66EE72`, ADR-0016): JIP LN NVSE's DamageActorValue hook,
/// asked with the owner, the actor value, both values' bits and the last word; it runs the
/// health and crippled-limb events and then makes the call itself, passing the values' bits as
/// they are (no x87 load): an answer does that. While the hook has no user: one load.
pub fn fn_0066ee50(e: &mut Engine, owner: u32, index: u32, old: f32, delta: f32, extra: u32) {
    let info = info_of(e, index);
    if info == 0 {
        return;
    }
    // JohnnyGuitar observes the original callback and can change it before dispatch.
    if e.jg_events() {
        let callback = e.mem.u32(at(info, MODIFIED_CALLBACK));
        e.site(
            0x0066_ee50,
            &[owner, index, old.to_bits(), delta.to_bits(), callback],
        );
    }
    let callback = e.mem.u32(at(info, MODIFIED_CALLBACK));
    if callback == 0 {
        return;
    }
    if e.hook_users(Hook::DamageActorValue) != 0 {
        let (old, delta) = (old.to_bits(), delta.to_bits());
        if e.site(0x0066_ee72, &[owner, index, old, delta, extra])
            .is_some()
        {
            e.call(callback, &args![owner, index, old, delta, extra]);
            return;
        }
    }
    let old = x87_quiet_bits(old.to_bits());
    let delta = x87_quiet_bits(delta.to_bits());
    e.call(callback, &args![owner, index, old, delta, extra]);
}

// Typed from 0066eea0
/// `ActorValue::CheckClampDamageModifier`: `delta`, unless it is below 0.0 (the `double` at
/// `01012060`; false on NaN) for an actor value with flag 0x20: then the owner's slot 5 (+0x14)
/// plus slot 1 (+0x4) value for it (a float) is, when below `-delta`, negated and answered
/// instead.
pub fn actor_value_check_clamp_damage_modifier(
    e: &mut Engine,
    owner: u32,
    index: u32,
    delta: f32,
) -> f32 {
    let mut result = x87_quiet_bits(delta.to_bits());
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    if x87_load32(delta.to_bits()) < zero && e.call(HAS_FLAG, &args![index, 0x20u32]).bool() {
        let first = e.vcall(owner, 0x4, &args![index]).f64();
        let second = e.vcall(owner, 0x14, &args![index]).f64();
        let sum = x87_store32(x87_add(second, first));
        if x87_load32(sum) < -x87_load32(delta.to_bits()) {
            result = x87_store32(-x87_load32(sum));
        }
    }
    f32::from_bits(result)
}

// Typed from 0066ef20
/// `ActorValueOwner::GetClampedActorValue` (Xbox PDB):
/// [`actor_value_owner_get_clamped_actor_float_value`] stored to a `float`, through
/// `00406ce0`, truncated to an `int` (`_ftol2`).
pub fn actor_value_owner_get_clamped_actor_value(e: &mut Engine, this: u32, index: u32) -> i32 {
    let value = typed_call!(
        FAMILY,
        0x0066_ef50,
        actor_value_owner_get_clamped_actor_float_value(e, this, index)
    );
    let rounded = e.call(0x0040_6ce0, &args![x87_store32(value)]).f64();
    e.call(FTOL, &args![rounded]).i32()
}

// Typed from 0066ef50
/// `ActorValueOwner::GetClampedActorFloatValue` (Xbox PDB): the owner's value (virtual slot
/// 0xc) clamped by [`actor_value_clamp_actor_value`], as a `float` in ST0.
pub fn actor_value_owner_get_clamped_actor_float_value(
    e: &mut Engine,
    this: u32,
    index: u32,
) -> f64 {
    let value = e.vcall(this, 0xc, &args![index]).f64();
    let bits = x87_quiet_bits(x87_store32(value));
    let clamped = typed_call!(
        FAMILY,
        0x0066_f190,
        actor_value_clamp_actor_value(e, index, f32::from_bits(bits))
    );
    x87_load32(x87_store32(clamped))
}

// Typed from 0066ef90
/// Unnamed: clears the first 0x4d words (0x134 bytes) of `this`. Returns `this`.
pub fn fn_0066ef90(e: &mut Engine, this: u32) -> u32 {
    for index in 0..ACTOR_VALUE_COUNT {
        e.mem.set_u32(at(this, index.wrapping_mul(4)), 0);
    }
    this
}

// Typed from 0066efd0
/// Unnamed: [`fn_0066f110`] (it takes no arguments; `ECX` is passed on unused).
pub fn fn_0066efd0(e: &mut Engine, _this: u32) {
    typed_call!(FAMILY, 0x0066_f110, fn_0066f110(e));
}

/// Registers an actor value (variadic): when the table at `011d61c8` has no info for `index`,
/// a 0xc4-byte block is constructed as `ActorValueInfo(index, name)` ([`fn_0066fe40`]; null
/// when the allocation fails, and then the stores below write at low addresses as in the exe)
/// with its section, flags, derivation, mapping and modified callback, and up to 15 dependent
/// actor values from the words after `count` (only when `count` is positive); the info goes
/// into the table.
#[allow(clippy::too_many_arguments)]
pub fn fn_0066efe0(
    e: &mut Engine,
    index: u32,
    name: u32,
    section: u32,
    flags: u32,
    derivation: u32,
    mapping: u32,
    callback: u32,
    count: u32,
    dependents: &[u32],
) {
    let slot = ACTOR_VALUE_INFOS.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(slot) != 0 {
        return;
    }
    let block = e.call(ALLOCATE, &args![ACTOR_VALUE_INFO_SIZE]).u32();
    let info = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0066_fe40, fn_0066fe40(e, block, index, name))
    };
    e.mem.set_u32(at(info, SECTION), section);
    e.mem.set_u32(at(info, FLAGS), flags);
    e.mem.set_u32(at(info, DERIVATION_FUNCTION), derivation);
    e.mem.set_u32(at(info, MAPPING_FUNCTION), mapping);
    e.mem.set_u32(at(info, MODIFIED_CALLBACK), callback);
    let n = e.call(MIN_INT, &args![count, 0xfu32]).u32();
    e.mem.set_u32(at(info, NUM_DEPENDENT_ACTOR_VALUES), n);
    if (count as i32) > 0 {
        let mut i = 0i32;
        while i < e.mem.u32(at(info, NUM_DEPENDENT_ACTOR_VALUES)) as i32 {
            let word = at(info, DEPENDENT_ACTOR_VALUES).wrapping_add((i as u32).wrapping_mul(4));
            e.mem.set_u32(word, dependents[i as usize]);
            i += 1;
        }
    }
    e.mem.set_u32(slot, info);
}

// Typed from 0066efe0
/// [`fn_0066efe0`] in the uniform form: eight fixed words, then the dependent actor values.
pub fn register_actor_value_variadic(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(words.len() >= 8, "0066efe0 needs 8 argument words");
    fn_0066efe0(
        e,
        words[0],
        words[1],
        words[2],
        words[3],
        words[4],
        words[5],
        words[6],
        words[7],
        &words[8..],
    );
    Ret::default()
}

// Typed from 0066f110
/// Unregisters every actor value: each info in the table is deleted (virtual slot 0x10 with 1)
/// and its entry cleared, then the registered flag (`011d6154`) is cleared.
pub fn fn_0066f110(e: &mut Engine) {
    for i in 0..ACTOR_VALUE_COUNT {
        let slot = ACTOR_VALUE_INFOS.wrapping_add(4u32.wrapping_mul(i));
        if e.mem.u32(slot) != 0 {
            let info = e.mem.u32(slot);
            if info != 0 {
                e.vcall(info, 0x10, &args![1u32]);
            }
            e.mem.set_u32(slot, 0);
        }
    }
    e.mem.set_u8(ACTOR_VALUES_REGISTERED, 0);
}

// Typed from 0066f190
/// `ActorValue::ClampActorValue` (Xbox PDB): with flag 0x10, `max(0, min(value, 100))`;
/// otherwise with flag 8, `max(low, min(value, 10))` where `low` is 1 with flag 0x8000 and 0
/// without; any other value is kept. In ST0, as a `float`.
pub fn actor_value_clamp_actor_value(e: &mut Engine, index: u32, value: f32) -> f64 {
    let mut local = x87_quiet_bits(value.to_bits());
    let ld = |e: &Engine, a: u32| x87_store32(x87_load32(e.mem.u32(a)));
    if e.call(HAS_FLAG, &args![index, 0x10u32]).bool() {
        let limit = ld(e, HUNDRED_FLOAT);
        let low = e.call(MIN_FLOAT, &args![local, limit]).f64();
        let r = e
            .call(MAX_FLOAT, &args![x87_store32(0.0), x87_store32(low)])
            .f64();
        local = x87_store32(r);
    } else if e.call(HAS_FLAG, &args![index, 8u32]).bool() {
        let floor = if e.call(HAS_FLAG, &args![index, 0x8000u32]).bool() {
            x87_store32(1.0)
        } else {
            x87_store32(0.0)
        };
        let limit = ld(e, TEN_FLOAT);
        let low = e.call(MIN_FLOAT, &args![local, limit]).f64();
        let r = e
            .call(MAX_FLOAT, &args![x87_quiet_bits(floor), x87_store32(low)])
            .f64();
        local = x87_store32(r);
    }
    x87_load32(local)
}

/// One `0066efe0` registration of [`actor_value_register_actor_values`].
#[allow(clippy::too_many_arguments)]
fn register_actor_value(
    e: &mut Engine,
    index: u32,
    name: u32,
    section: u32,
    flags: u32,
    derivation: u32,
    mapping: u32,
    callback: u32,
    count: u32,
    dependents: &[u32],
) {
    let mut words = vec![
        index, name, section, flags, derivation, mapping, callback, count,
    ];
    words.extend_from_slice(dependents);
    e.call(0x0066_efe0, &words);
}

/// One `00670120` call of [`actor_value_register_actor_values`], on the info of `index` when
/// there is one.
fn register_enum_names(e: &mut Engine, index: u32, count: u32, names: &[u32]) {
    let info = info_of(e, index);
    if info != 0 {
        let mut words = vec![info, count];
        words.extend_from_slice(names);
        e.call(0x0067_0120, &words);
    }
}

// Typed from 0066f260
/// `ActorValue::RegisterActorValues` (Xbox PDB): once (flag `011d6154`), registers the 0x4d
/// actor values in the exe's order, with their names, sections, flags, functions and
/// dependents as the code pushes them, and the enumeration names of Aggression, Assistance,
/// Confidence and Mood ([`fn_00670120`]). An empty loop over the 0x4d values (left by the
/// compiler) runs before the flag is set.
pub fn actor_value_register_actor_values(e: &mut Engine) {
    if e.mem.u8(ACTOR_VALUES_REGISTERED) != 0 {
        return;
    }
    register_actor_value(e, 0x0, 0x10679c4, 0x3, 0x101, 0x0, 0x0, 0x8ba140, 0x0, &[]);
    register_enum_names(e, 0x0, 0x4, &[0x1067998, 0x10679a8, 0x10679b4, 0x1064d04]);
    register_actor_value(e, 0x39, 0x106798c, 0x3, 0x101, 0x0, 0x0, 0x8ba210, 0x0, &[]);
    register_enum_names(e, 0x39, 0x3, &[0x1067950, 0x1067960, 0x1067970]);
    register_actor_value(e, 0x1, 0x1067944, 0x3, 0x101, 0x0, 0x0, 0x0, 0x0, &[]);
    register_enum_names(
        e,
        0x1,
        0x5,
        &[0x1067918, 0x1067924, 0x1016118, 0x1067930, 0x1067938],
    );
    register_actor_value(e, 0x2, 0x1067910, 0x3, 0x1, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3, 0x1067900, 0x3, 0x1, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x4, 0x10678f8, 0x3, 0x101, 0x0, 0x0, 0x0, 0x0, &[]);
    register_enum_names(
        e,
        0x4,
        0x9,
        &[
            0x101b090, 0x10678b8, 0x10678c0, 0x10678c8, 0x10678d0, 0x10678d8, 0x10678e4, 0x104c920,
            0x10678ec,
        ],
    );
    register_actor_value(
        e,
        0x5,
        0x10678ac,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0x3,
        &[0xd, 0x26, 0x11],
    );
    register_actor_value(
        e,
        0x6,
        0x10678a0,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0x3,
        &[0x22, 0x24, 0x23],
    );
    register_actor_value(
        e,
        0x7,
        0x1067894,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x8b9ea0,
        0x7,
        &[0x10, 0xf, 0x13, 0x14, 0x21, 0x2d, 0x2c],
    );
    register_actor_value(
        e,
        0x8,
        0x1067888,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0x2,
        &[0x20, 0x2b],
    );
    register_actor_value(
        e,
        0x9,
        0x1067878,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0x3,
        &[0x28, 0x27, 0x25],
    );
    register_actor_value(
        e,
        0xa,
        0x1067870,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0x3,
        &[0xc, 0x29, 0x2a],
    );
    register_actor_value(
        e,
        0xb,
        0x1067868,
        0x0,
        0x8009,
        0x0,
        0x0,
        0x0,
        0xf,
        &[
            0xe, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2d, 0x2c,
        ],
    );
    register_actor_value(e, 0xc, 0x1067858, 0x1, 0x0, 0x6439d0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0xd, 0x106784c, 0x1, 0x801, 0x643a10, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0xe, 0x1067840, 0x1, 0x800, 0x643b10, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0xf,
        0x1067834,
        0x1,
        0x801,
        0x643a70,
        0x0,
        0x8b9db0,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x10,
        0x105ac74,
        0x1,
        0x10c1,
        0x643670,
        0x0,
        0x8b9960,
        0x0,
        &[],
    );
    register_actor_value(e, 0x11, 0x1067828, 0x1, 0x800, 0x643b50, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x12,
        0x1067818,
        0x6,
        0x800,
        0x8a0a90,
        0x0,
        0x8ba270,
        0x0,
        &[],
    );
    register_actor_value(e, 0x13, 0x1067808, 0x6, 0x800, 0x643e40, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x14,
        0x10677fc,
        0x6,
        0x800,
        0x643e40,
        0x0,
        0x8ba2b0,
        0x0,
        &[],
    );
    register_actor_value(e, 0x34, 0x10677f0, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3a, 0x10677e0, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3b, 0x10677d4, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3c, 0x10677c4, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3d, 0x10677b8, 0x6, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x15, 0x10677ac, 0x1, 0x801, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x16,
        0x10677a4,
        0x1,
        0x1841,
        0x643820,
        0x0,
        0x8b9960,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x19,
        0x1067790,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9240,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1a,
        0x106777c,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9240,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1b,
        0x1067768,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9240,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1c,
        0x1067750,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9240,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1d,
        0x1067738,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9830,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1e,
        0x1067720,
        0x4,
        0x821,
        0x643a50,
        0x0,
        0x8b9830,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x1f,
        0x1067710,
        0x4,
        0x820,
        0x643a50,
        0x0,
        0x8b9240,
        0x0,
        &[],
    );
    register_actor_value(e, 0x17, 0x1067708, 0x1, 0x4000, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x18,
        0x105f298,
        0x1,
        0x4000,
        0x0,
        0x0,
        0x8d53f0,
        0x0,
        &[],
    );
    register_actor_value(e, 0x38, 0x10676f8, 0x1, 0x800, 0x643ed0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x20, 0x10676f0, 0x2, 0x10, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x21, 0x101a9d4, 0x2, 0x2000, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x22, 0x101a9c4, 0x2, 0x410, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x23, 0x10676e4, 0x2, 0x410, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x24, 0x10676d8, 0x2, 0x10, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x25,
        0x10676cc,
        0x2,
        0x10,
        0x643bd0,
        0x0,
        0x8b9ab0,
        0x0,
        &[],
    );
    register_actor_value(e, 0x26, 0x101a9a8, 0x2, 0x410, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x27, 0x104ce58, 0x2, 0x10, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x28, 0x10676c4, 0x2, 0x10, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x29, 0x10676bc, 0x2, 0x410, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x2a, 0x1044fd8, 0x2, 0x11, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x2b, 0x10676b4, 0x2, 0x10, 0x643bd0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(
        e,
        0x2c,
        0x10676a8,
        0x2,
        0x10,
        0x643bd0,
        0x0,
        0x8b9b10,
        0x0,
        &[],
    );
    register_actor_value(
        e,
        0x2d,
        0x10676a0,
        0x2,
        0x410,
        0x643bd0,
        0x0,
        0x0,
        0x1,
        &[0x38],
    );
    register_actor_value(
        e,
        0x2e,
        0x1067690,
        0x1,
        0x1,
        0x8a0cd0,
        0x0,
        0x8ba2f0,
        0x0,
        &[],
    );
    register_actor_value(e, 0x2f, 0x1011ec8, 0x5, 0x1, 0x0, 0x0, 0x8b9cc0, 0x0, &[]);
    register_actor_value(e, 0x30, 0x1011f6c, 0x5, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x31, 0x1011f60, 0x5, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x32, 0x1067684, 0x5, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x33, 0x1011e2c, 0x5, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x35, 0x1067674, 0x5, 0x1, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x36, 0x1067664, 0x5, 0x220, 0x0, 0x0, 0x8c5350, 0x0, &[]);
    register_actor_value(e, 0x37, 0x1067658, 0x5, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3e, 0x106764c, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x3f, 0x1067640, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x40, 0x1067634, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x41, 0x1067628, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x42, 0x106761c, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x43, 0x1067610, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x44, 0x1067604, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x45, 0x10675f8, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x46, 0x10675ec, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x47, 0x10675e0, 0x7, 0x0, 0x0, 0x0, 0x0, 0x0, &[]);
    register_actor_value(e, 0x48, 0x10675cc, 0x7, 0x1, 0x0, 0x0, 0x8b9240, 0x0, &[]);
    register_actor_value(e, 0x49, 0x10675c0, 0x5, 0x221, 0x0, 0x0, 0x8c5610, 0x0, &[]);
    register_actor_value(e, 0x4a, 0x10675b8, 0x5, 0x221, 0x0, 0x0, 0x8c5890, 0x0, &[]);
    register_actor_value(e, 0x4b, 0x10675a4, 0x5, 0x221, 0x0, 0x0, 0x8c5b10, 0x0, &[]);
    register_actor_value(
        e,
        0x4c,
        0x1067594,
        0x6,
        0x800,
        0x8a0ad0,
        0x0,
        0x8ba270,
        0x0,
        &[],
    );
    // The compiler left an empty loop over the 0x4d values here.
    for _ in 0..ACTOR_VALUE_COUNT {}
    e.mem.set_u8(ACTOR_VALUES_REGISTERED, 1);
}

// Typed from 0066fd20
/// The section of an actor value: 0 when `005d1260` says so, 1 for 0xc to 0x1f, 2 when
/// `0047f060` says so, 3 for 0 to 4, otherwise 5.
pub fn fn_0066fd20(e: &mut Engine, index: u32) -> u32 {
    if e.call(0x005d_1260, &args![index]).bool() {
        0
    } else if typed_call!(FAMILY, 0x0066_fd90, fn_0066fd90(e, index)) {
        1
    } else if typed_call!(FAMILY, 0x0047_f060, ai_form::is_skill(e, index as i32)) {
        2
    } else if typed_call!(FAMILY, 0x0066_fdc0, fn_0066fdc0(e, index)) {
        3
    } else {
        5
    }
}

// Typed from 0066fd90
/// Whether `index` is from 0xc to 0x1f (signed).
pub fn fn_0066fd90(_e: &mut Engine, index: u32) -> bool {
    (0xc..0x20).contains(&(index as i32))
}

// Typed from 0066fdc0
/// Whether `index` is from 0 to 4 (signed).
pub fn fn_0066fdc0(_e: &mut Engine, index: u32) -> bool {
    (0..5).contains(&(index as i32))
}

// Typed from 0066fdf0
/// The form ID of an actor value's info: `section * 100 + 1000` plus the entry in the section
/// ([`fn_0066ec80`], sign-extended).
pub fn fn_0066fdf0(e: &mut Engine, index: u32) -> u32 {
    let section = typed_call!(FAMILY, 0x0066_fd20, fn_0066fd20(e, index));
    let base = section.wrapping_mul(100).wrapping_add(1000);
    let entry = typed_call!(FAMILY, 0x0066_ec80, fn_0066ec80(e, section, index)) as i8;
    base.wrapping_add(i32::from(entry) as u32)
}

// Typed from 0066fe40
/// Constructor of `ActorValueInfo` (form type 0x59, 0xc4 bytes; `id` the actor value index,
/// `name` the name string pointer): the base and component constructors by address, the four
/// vtable pointers, the form type, the form ID from `id` (unless -1), the name (and with one,
/// the formatted `"AV%s"` name given to `00401290` unless JohnnyGuitar NVSE's seam at
/// `0066ff57` answers), the abbreviation string set empty, then the flags, the dependent
/// words (0x4d each), the enum count and the enum names cleared. Returns `this`.
pub fn fn_0066fe40(e: &mut Engine, this: u32, id: u32, name: u32) -> u32 {
    let base = this;
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this));
    e.call(0x0040_2d00, &args![at(base, 0x18)]);
    e.call(0x0048_2c50, &args![at(base, 0x24)]);
    e.call(0x0040_2c20, &args![at(base, 0x2c)]);
    e.mem.set_u32(base, 0x0106_7a2c);
    e.mem.set_u32(at(base, 0x18), 0x0106_7a14);
    e.mem.set_u32(at(base, 0x24), 0x0106_79fc);
    e.mem.set_u32(at(base, 0x2c), 0x0106_79dc);
    e.call(0x0040_37b0, &args![at(base, 0x3c)]);
    e.call(0x004f_15a0, &args![this, 0x59u32]);
    if id != 0xffff_ffff {
        let form_id = typed_call!(FAMILY, 0x0066_fdf0, fn_0066fdf0(e, id));
        typed_call!(
            FAMILY,
            0x0048_5c10,
            tesform::set_form_id(e, this, form_id, false)
        );
    }
    e.mem.set_u32(at(base, SCRIPT_NAME), name);
    if name != 0 {
        e.with_stack(0x64, |e, buffer| {
            e.call(0x0040_6d00, &args![buffer, 0x64u32, 0x0106_79d0u32, name]);
            if e.site(0x0066_ff57, &[this, buffer.addr()]).is_none() {
                e.call(0x0040_1290, &args![this, buffer]);
            }
        });
    }
    e.call(0x0043_8390, &args![at(base, ABBREVIATION), EMPTY_STRING]);
    e.mem.set_u32(at(base, FLAGS), 0);
    e.mem.set_u32(at(base, DERIVATION_FUNCTION), 0);
    e.mem.set_u32(at(base, MAPPING_FUNCTION), 0);
    e.mem.set_u32(at(base, MODIFIED_CALLBACK), 0);
    e.mem.set_u32(at(base, NUM_DEPENDENT_ACTOR_VALUES), 0);
    for i in 0..15 {
        e.mem
            .set_u32(at(base, DEPENDENT_ACTOR_VALUES + i * 4), 0x4d);
    }
    e.mem.set_u32(at(base, ENUM_COUNT), 0);
    for i in 0..10 {
        e.mem.set_u32(at(base, ENUM_NAMES + i * 4), 0);
    }
    this
}

// Typed from 00670050
/// `ActorValueInfo`'s deleting destructor: the destructor ([`fn_00670080`]), then with bit 0
/// of `flags` the block freed. Returns `this`.
pub fn fn_00670050(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0067_0080, fn_00670080(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00670080
/// `ActorValueInfo`'s destructor: the four vtables of the constructor stored back, then the
/// abbreviation string (+0x3c), the icon (+0x2c), the full name (+0x18) and `TESForm`'s
/// destructor.
pub fn fn_00670080(e: &mut Engine, this: u32) {
    let base = this;
    e.mem.set_u32(base, 0x0106_7a2c);
    e.mem.set_u32(at(base, 0x18), 0x0106_7a14);
    e.mem.set_u32(at(base, 0x24), 0x0106_79fc);
    e.mem.set_u32(at(base, 0x2c), 0x0106_79dc);
    e.call(0x0040_37d0, &args![at(base, ABBREVIATION)]);
    e.call(0x0040_2c40, &args![at(base, ICON)]);
    typed_call!(
        FAMILY,
        0x0059_1300,
        fallout_shared::destruct_music_component(e, at(base, FULL_NAME))
    );
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this));
}

/// Sets an actor value's enumeration names (variadic): `iEnumCount` becomes `min(count, 10)`
/// and that many words after `count` go to `sEnumNames`.
pub fn fn_00670120(e: &mut Engine, info: u32, count: u32, names: &[u32]) {
    let n = e.call(MIN_INT, &args![count, 10u32]).u32();
    e.mem.set_u32(at(info, ENUM_COUNT), n);
    let mut i = 0i32;
    while i < e.mem.u32(at(info, ENUM_COUNT)) as i32 {
        let word = at(info, ENUM_NAMES).wrapping_add((i as u32).wrapping_mul(4));
        e.mem.set_u32(word, names[i as usize]);
        i += 1;
    }
}

// Typed from 00670120
/// [`fn_00670120`] in the uniform form: two fixed words, then the names.
pub fn set_enum_names_variadic(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(words.len() >= 2, "00670120 needs 2 argument words");
    fn_00670120(e, words[0], words[1], &words[2..]);
    Ret::default()
}

// Typed from 006701a0
/// `ActorValueInfo::Load` (Xbox PDB; `RET 4`): false unless the file's current form type is
/// 0x59; otherwise `TESForm::LoadForm`, `00484ab0(0)`, then every chunk: `FULL` (full name at
/// +0x18), `DESC` (+0x24), `EDID` (read into a stack buffer of the chunk's size, at most 0x200
/// bytes, and given to virtual slot 0x134), `OBND` (virtual slot 0xe0 with the file), `ANAM`
/// (the abbreviation at +0x3c set from the chunk, or to the empty string for an empty chunk),
/// `ICON` (+0x2c); true at the end.
pub fn actor_value_info_load(e: &mut Engine, this: u32, file: u32) -> bool {
    let base = this;
    let component = |offset: u32| if base != 0 { base + offset } else { 0 };
    if e.call(0x0047_2660, &args![file]).u8() != 0x59 {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = e.call(0x0047_26b0, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_FULL => {
                e.call(0x0048_7050, &args![component(FULL_NAME), file]);
            }
            CHUNK_DESC => {
                e.call(0x0048_2d50, &args![component(DESCRIPTION), file]);
            }
            CHUNK_EDID => {
                let size = e.call(0x0040_1660, &args![file]).u32();
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    e.call(0x0047_2890, &args![file, text, 0x200u32]);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_ANAM => {
                if e.call(0x0040_1660, &args![file]).u32() != 0 {
                    let size = e.call(0x0040_1660, &args![file]).u32();
                    e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                        e.call(0x0047_2890, &args![file, text, 0u32]);
                        e.call(0x0043_8390, &args![at(base, ABBREVIATION), text]);
                    });
                } else {
                    e.call(0x0043_8390, &args![at(base, ABBREVIATION), EMPTY_STRING]);
                }
            }
            CHUNK_ICON => {
                e.call(0x0048_e3d0, &args![component(ICON), file]);
            }
            _ => {}
        }
        if !e.call(0x0047_26f0, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 006703b0
/// `ActorValueInfo::Save`: starts the form, saves the full name (+0x18), the description
/// (+0x24) and the icon (+0x2c, with `ICON`); when the abbreviation string (+0x3c) is not
/// empty, it is added as `ANAM` with its terminator; then closes the form.
pub fn actor_value_info_save(e: &mut Engine, this: u32) {
    let base = this;
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    e.call(0x0048_7010, &args![at(base, FULL_NAME)]);
    e.call(0x0048_2cb0, &args![at(base, DESCRIPTION)]);
    e.call(0x0048_e370, &args![at(base, ICON), CHUNK_ICON]);
    if e.call(0x0040_48e0, &args![at(base, ABBREVIATION)]).u32() != 0 {
        let length = e.call(0x0040_48e0, &args![at(base, ABBREVIATION)]).u32();
        let chars = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, at(base, ABBREVIATION))
        );
        typed_call!(
            FAMILY,
            0x0048_56f0,
            tesform::add_chunk_array(e, CHUNK_ANAM, chars, length.wrapping_add(1))
        );
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

/// This unit's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_e950, actor_value_get_actor_value_name(u32) -> u32),
        entry!(0x0066_e9b0, actor_value_get_actor_value_desc(u32) -> u32),
        entry!(0x0066_e9f0, actor_value_get_actor_value_icon(u32) -> u32),
        entry!(0x0066_ea20, actor_value_get_item_weapon_type_badge(u32) -> u32),
        entry!(0x0066_eac0, actor_value_get_actor_value_script_name(u32) -> u32),
        entry!(0x0066_eb00, actor_value_get_actor_value_abbreviation(u32) -> u32),
        entry!(0x0066_eb40, fn_0066eb40(u32) -> u32),
        entry!(0x0066_eba0, fn_0066eba0(u32) -> bool),
        entry!(0x0066_ec10, actor_value_to_actor_value(u32, i8) -> i32),
        entry!(0x0066_ec80, fn_0066ec80(u32, u32) -> u8),
        entry!(0x0066_ecf0, actor_value_get_section_count(u32) -> u32),
        entry!(0x0066_ed60, fn_0066ed60(u32, u32, u32) -> bool),
        entry!(0x0066_edc0, actor_value_get_dependent_actor_values(u32, u32) -> u32),
        entry!(0x0066_ee10, fn_0066ee10(u32) -> bool),
        entry!(0x0066_ee50, fn_0066ee50(u32, u32, f32, f32, u32)),
        entry!(0x0066_eea0, actor_value_check_clamp_damage_modifier(u32, u32, f32) -> f32),
        entry!(0x0066_ef20, actor_value_owner_get_clamped_actor_value(u32, u32) -> i32),
        entry!(0x0066_ef50, actor_value_owner_get_clamped_actor_float_value(u32, u32) -> f64),
        entry!(0x0066_ef90, fn_0066ef90(u32) -> u32),
        entry!(0x0066_efd0, fn_0066efd0(u32)),
        (0x0066_efe0, register_actor_value_variadic as AbiFn),
        entry!(0x0066_f110, fn_0066f110()),
        entry!(0x0066_f190, actor_value_clamp_actor_value(u32, f32) -> f64),
        entry!(0x0066_f260, actor_value_register_actor_values()),
        entry!(0x0066_fd20, fn_0066fd20(u32) -> u32),
        entry!(0x0066_fd90, fn_0066fd90(u32) -> bool),
        entry!(0x0066_fdc0, fn_0066fdc0(u32) -> bool),
        entry!(0x0066_fdf0, fn_0066fdf0(u32) -> u32),
        entry!(0x0066_fe40, fn_0066fe40(u32, u32, u32) -> u32),
        entry!(0x0067_0050, fn_00670050(u32, u32) -> u32),
        entry!(0x0067_0080, fn_00670080(u32)),
        (0x0067_0120, set_enum_names_variadic as AbiFn),
        entry!(0x0067_01a0, actor_value_info_load(u32, u32) -> bool),
        entry!(0x0067_03b0, actor_value_info_save(u32)),
    ]
}
