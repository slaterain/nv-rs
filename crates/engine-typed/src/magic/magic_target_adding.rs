//! How an effect gets on a `MagicTarget` (the Xbox PDB unit `fallout/magic/magictarget`,
//! `magictarget.rs`), native: `AddTarget`, `CheckAddEffect` and the order of the target's effects. The
//! unit's other functions and the target's layout are in [`super::magic_target`].
//!
//! `thiscall` on the target and the x87 steps as there.

use super::effect_item_list::{
    characters, item_setting, next_node, node_item, EffectItem, HANDLE_ENTRY_POINT,
    ITEM_GET_DURATION, ITEM_GET_EFFECT_NAME, ITEM_GET_MAGNITUDE, PLAYER, STRING_DESTRUCT,
    ZERO_DOUBLE,
};
use super::effect_setting::TEST_DATA_FLAGS;
use super::enchantment_item::{
    cast, effect_has, form_type, FLAGS_HAVE, MAGIC_ITEM as SPELL_MAGIC_ITEM, TYPE_MAGIC_ITEM,
};
use super::magic_target::{
    archetype_of, as_actor, as_alchemy_item, at_end, base_of, dispel_spell, duration_of,
    effect_list, extend_matching, has_effect, in_withdrawal, is_hostile, item_of, magnitude_of,
    reset_matching, set_duration, setting_of, source_of, spell_name, spell_of, spell_type,
    stats_object, usage_monitor, MagicTarget, EFFECT_SET_ELAPSED, MAGIC_ITEM_LIST,
    SLOT_EFFECT_DELETE, TEXT_SIZE, TYPE_4, TYPE_8, TYPE_ALCHEMY, TYPE_POISON, TYPE_WITHDRAWAL,
};
use super::FAMILY;
use crate::{dispatch, interface};
use engine_core::extend::jip_patches;
use engine_core::prelude::*;

/// The target's slots (Xbox PDB): `IsInvulnerable`, `EffectAdded(effect)`,
/// `EffectReflected(caster, effect)`, `EffectAbsorbed(caster, effect)`,
/// `CheckResistance(caster, spell, effect)` (`ST0`), `CheckAbsorb(caster, spell, effect, word)` and
/// `CheckReflect(caster, spell, effect)`.
const SLOT_IS_INVULNERABLE: u32 = 0x10;
const SLOT_EFFECT_ADDED: u32 = 0x14;
const SLOT_EFFECT_REFLECTED: u32 = 0x1c;
const SLOT_EFFECT_ABSORBED: u32 = 0x20;
const SLOT_CHECK_RESISTANCE: u32 = 0x24;
const SLOT_CHECK_ABSORB: u32 = 0x28;
const SLOT_CHECK_REFLECT: u32 = 0x2c;
/// An active effect's slots (Xbox PDB): `Copy`, `Finalize` and `CheckTarget(target)`.
const SLOT_EFFECT_COPY: u32 = 0x04;
const SLOT_EFFECT_FINALIZE: u32 = 0x08;
const SLOT_EFFECT_CHECK_TARGET: u32 = 0x4c;
/// Two `bool` slots of a magic item without a known name.
const SLOT_SPELL_1C: u32 = 0x1c;
const SLOT_SPELL_20: u32 = 0x20;

/// The spell type of enchantments.
const TYPE_ENCHANTMENT: u32 = 6;
/// An effect setting's flags: no duration, no magnitude, and the two [`ITEMS_EXCLUDE`] asks.
const SETTING_NO_DURATION: u32 = 0x80;
const SETTING_NO_MAGNITUDE: u32 = 0x100;
const SETTING_EXCLUDES: u32 = 0x3_0000;
/// The archetypes of `ValueAndConditionsEffect` and `LimbConditionEffect`.
const ARCHETYPE_VALUE_AND_CONDITIONS: u32 = 0x22;
const ARCHETYPE_LIMB_CONDITION: u32 = 0x23;
/// The form type of an effect's source that keeps the spell's other effects.
const FORM_TYPE_19: u32 = 0x19;
/// The spell item flag that [`spell_item_flag_2`] asks.
const SPELL_FLAG_2: u32 = 2;
/// The entry points of a withdrawal's duration and of an alchemy item's.
const ENTRY_POINT_WITHDRAWAL_DURATION: u32 = 0x18;
const ENTRY_POINT_CHEM_DURATION: u32 = 0x19;

/// `ActiveEffect` (thiscall): its flag 0x100, the store of the magnitude (`+0x1c`),
/// `AdjustEffectiveness(factor)`, and the store of the limb (`+0x4c`) in the effects of the two
/// archetypes above.
const EFFECT_FLAG_100: u32 = 0x0080_4b60;
const EFFECT_SET_MAGNITUDE: u32 = 0x0080_4cb0;
const EFFECT_ADJUST: u32 = 0x0080_4bc0;
const EFFECT_SET_LIMB: u32 = 0x0058_9f50;
/// Cdecl (item, item): whether the settings of two effect items both have flag 0x10000, or flag 0x20000
/// with forms worn in a shared slot.
const ITEMS_EXCLUDE: u32 = 0x0040_dfa0;
/// The list's sorted insert of an effect (thiscall: effect, comparison), and [`compare_effects`] as it
/// gets it.
const LIST_INSERT_SORTED: u32 = 0x007a_7eb0;
const COMPARE_EFFECTS: u32 = 0x0082_5270;
/// Thiscall: a reference's extra data list, and its name.
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
const REFERENCE_NAME: u32 = 0x0055_d520;
/// `Script::SetActionFlag` (cdecl: form, extra data list, flag), which an extender may replace, and the
/// flag of a magic effect that hits.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const ACTION_MAGIC_EFFECT_HIT: u32 = 0x2000;
/// The RTTI type descriptors beside the family's.
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_VALUE_AND_CONDITIONS_EFFECT: u32 = 0x011a_13d0;
const TYPE_LIMB_CONDITION_EFFECT: u32 = 0x011a_118c;
/// Cdecl: whether the log is on, the console's print (format, ...), `sprintf` (buffer, format, ...) and
/// the comparison of two texts.
const LOG_IS_ON: u32 = 0x005b_9210;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SPRINTF: u32 = 0x00ec_623a;
const COMPARE_TEXTS: u32 = 0x0046_fd30;
/// `"{NULL}"`, the log's formats and the sort key's (`"%c%.30s%.1f%.1f"`).
const NULL_NAME: u32 = 0x0107_bcf8;
const RESISTED_FORMAT: u32 = 0x0107_bcc8;
const INVALID_TARGET_FORMAT: u32 = 0x0107_bc98;
const ADDED_FORMAT: u32 = 0x0107_bc58;
const SORT_KEY_FORMAT: u32 = 0x0107_bd30;
/// The float (1000.0) that sorts an effect without a magnitude or duration.
const NO_VALUE_SORT_KEY: u32 = 0x0101_3974;
/// The size of a string object.
const STRING_SIZE: u32 = 8;

/// Runs `then` with the characters of an effect item's name, in a string that is destroyed after it.
fn with_effect_name(e: &mut Engine, item: u32, then: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(STRING_SIZE, |e, string| {
        let name = e.call(ITEM_GET_EFFECT_NAME, &args![item, string]).u32();
        let text = characters(e, name);
        then(e, text);
        e.call(STRING_DESTRUCT, &args![string]);
    });
}

/// Whether the archetype of `effect`'s item has flag 0x40 and the spell's slot 0x1c says yes: such an
/// effect is neither resisted nor reflected nor absorbed.
fn ignores_defences(e: &mut Engine, spell: u32, effect: u32) -> bool {
    let item = item_of(e, effect);
    typed_call!(FAMILY, 0x0082_31f0, item_archetype_flag_40(e, item))
        && e.vcall(spell, SLOT_SPELL_1C, &[]).bool()
}

// Typed from 008230f0
/// `MagicTarget::AddTarget` (Xbox PDB): [`check_add_effect`], unless the target reflects or absorbs the
/// effect, which it can when the effect item's range (`+0xc`) is not 0. The exe never reads the last
/// word.
pub fn add_target(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    caster: u32,
    spell: u32,
    effect: u32,
    _unread: u32,
) -> bool {
    let item = item_of(e, effect);
    let range = item_of(e, item);
    if range != 0
        && !ignores_defences(e, spell, effect)
        && !e.vcall(spell, SLOT_SPELL_20, &[]).bool()
    {
        let target = this.addr();
        let reflects = e.vcall(target, SLOT_CHECK_REFLECT, &args![caster, spell, effect]);
        if reflects.bool() {
            e.vcall(target, SLOT_EFFECT_REFLECTED, &args![caster, effect]);
            return false;
        }
        let absorbs = e.vcall(
            target,
            SLOT_CHECK_ABSORB,
            &args![caster, spell, effect, 0u32],
        );
        if absorbs.bool() {
            e.vcall(target, SLOT_EFFECT_ABSORBED, &args![caster, effect]);
            return false;
        }
    }
    typed_call!(
        FAMILY,
        0x0082_3210,
        check_add_effect(e, this, caster, spell, effect)
    )
}

// Typed from 008231f0
/// Whether the archetype of an effect item's setting has flag 0x40 (thiscall on the item).
pub fn item_archetype_flag_40(e: &mut Engine, item: u32) -> bool {
    let setting = e.get(Ptr::<EffectItem>::new(item), EffectItem::setting);
    typed_call!(
        interface::FAMILY,
        0x007d_f1b0,
        interface::stats_menu::fn_007df1b0(e, Ptr::new(setting))
    )
}

// Typed from 00823210
/// `MagicTarget::CheckAddEffect` (Xbox PDB): adds a copy of `effect`, scaled by the target's resistance,
/// or merges the effect into one the target has. Answers whether it did.
pub fn check_add_effect(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    caster: u32,
    spell: u32,
    effect: u32,
) -> bool {
    let stats = stats_object(e, this);
    if stats != 0 {
        let extra_list = e.call(REFERENCE_EXTRA_LIST, &args![stats]).u32();
        let item = item_of(e, effect);
        let setting = item_setting(e, item);
        e.call(
            SET_ACTION_FLAG,
            &args![setting, extra_list, ACTION_MAGIC_EFFECT_HIT],
        );
    }
    let resistance = resistance_to(e, this, caster, spell, effect);
    // A resistance that is no number goes on, as the exe's comparison has it.
    if x87_load32(resistance) <= e.mem.f64(ZERO_DOUBLE) {
        // The exe reads the player here and does nothing with it.
        let _ = e.mem.u32(PLAYER);
        log_refusal(e, this, spell, effect, RESISTED_FORMAT, Some(resistance));
        return false;
    }
    if e.vcall(this.addr(), SLOT_IS_INVULNERABLE, &[]).bool() && is_hostile(e, effect) {
        return false;
    }
    if !e
        .vcall(effect, SLOT_EFFECT_CHECK_TARGET, &args![this])
        .bool()
    {
        log_refusal(e, this, spell, effect, INVALID_TARGET_FORMAT, None);
        return false;
    }
    let monitor = usage_monitor(e, spell.wrapping_add(MAGIC_ITEM_LIST));
    if item_of(e, effect) == monitor {
        if in_withdrawal(e, this.addr(), spell) {
            return false;
        }
        if add_usage(e, this, effect, monitor) {
            return true;
        }
    }
    change_duration(e, this, spell, effect);
    set_limb(e, effect);
    if merges(e, this, caster, spell, effect) {
        return true;
    }
    add_copy(e, this, stats, spell, effect, resistance)
}

/// The factor (as its bits) of the target's resistance: 1 for spell type 4 and where the effect
/// [`ignores_defences`].
fn resistance_to(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    let ignored = ignores_defences(e, spell, effect);
    if spell_type(e, spell) == TYPE_4 || ignored {
        return 1.0f32.to_bits();
    }
    let resistance = e.vcall(
        this.addr(),
        SLOT_CHECK_RESISTANCE,
        &args![caster, spell, effect],
    );
    x87_quiet_bits(resistance.f32().to_bits())
}

/// Logs, when the log is on, that the target does not get `effect`, with the resistance when given.
fn log_refusal(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    effect: u32,
    format: u32,
    resistance: Option<u32>,
) {
    if !e.call(LOG_IS_ON, &[]).bool() {
        return;
    }
    let target = if stats_object(e, this) == 0 {
        NULL_NAME
    } else {
        let stats = stats_object(e, this);
        e.call(REFERENCE_NAME, &args![stats]).u32()
    };
    let item = item_of(e, effect);
    with_effect_name(e, item, |e, effect_name| {
        let mut words = args![format, target, spell_name(e, spell), effect_name];
        if let Some(resistance) = resistance {
            words.extend_from_slice(&args![x87_load32(resistance)]);
        }
        e.call(CONSOLE_PRINT, &words);
    });
}

/// Adds the magnitude of `effect` to the first effect of the usage monitor item, whose time starts over.
/// Answers whether there was one.
fn add_usage(e: &mut Engine, this: Ptr<MagicTarget>, effect: u32, monitor: u32) -> bool {
    has_effect(e, this, at_end, |e, existing| {
        if item_of(e, existing) != monitor {
            return false;
        }
        let magnitude = magnitude_of(e, existing);
        let added = magnitude_of(e, effect);
        let total = x87_quiet_bits(x87_store32(x87_add(added, magnitude)));
        e.call(EFFECT_SET_MAGNITUDE, &args![existing, total]);
        e.call(EFFECT_SET_ELAPSED, &args![existing, 0.0f32]);
        true
    })
}

/// Lets the actor's perks change the duration of a withdrawal, or of an alchemy item's effect that is
/// not hostile.
fn change_duration(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32, effect: u32) {
    let entry_point = if spell_type(e, spell) == TYPE_WITHDRAWAL {
        ENTRY_POINT_WITHDRAWAL_DURATION
    } else {
        if spell_type(e, spell) != TYPE_ALCHEMY {
            return;
        }
        let alchemy = as_alchemy_item(e, spell);
        if alchemy == 0 || skips_chem_duration(e, alchemy, effect) {
            return;
        }
        ENTRY_POINT_CHEM_DURATION
    };
    let actor = as_actor(e, this);
    if actor == 0 {
        return;
    }
    let duration = duration_of(e, effect);
    let duration = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), x87_store32(duration));
        e.call(HANDLE_ENTRY_POINT, &args![entry_point, actor, local]);
        e.mem.u32(local.addr())
    });
    set_duration(e, effect, duration);
}

/// Whether an alchemy item's effect keeps its duration: a hostile one does. JIP LN NVSE's fix at
/// `008236fd` answers instead when it is on.
#[inline]
fn skips_chem_duration(e: &mut Engine, alchemy: u32, effect: u32) -> bool {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(skips) = e.site(0x0082_36fd, &[alchemy, effect]) {
            return skips != 0;
        }
    }
    is_hostile(e, effect)
}

/// Gives an effect of the two archetypes that heal a limb the one picked in the stats menu.
fn set_limb(e: &mut Engine, effect: u32) {
    let class = if archetype_of(e, effect) == ARCHETYPE_VALUE_AND_CONDITIONS {
        TYPE_VALUE_AND_CONDITIONS_EFFECT
    } else if archetype_of(e, effect) == ARCHETYPE_LIMB_CONDITION {
        TYPE_LIMB_CONDITION_EFFECT
    } else {
        return;
    };
    let limb_effect = cast(e, effect, TYPE_ACTIVE_EFFECT, class);
    if limb_effect != 0 {
        let limb = typed_call!(
            interface::FAMILY,
            0x007e_06b0,
            interface::stats_menu::fn_007e06b0(e)
        );
        e.call(EFFECT_SET_LIMB, &args![limb_effect, limb]);
    }
}

/// Makes room for `effect`: dispels what it replaces, or merges it into an effect the target has.
/// Answers whether it merged it.
fn merges(e: &mut Engine, this: Ptr<MagicTarget>, caster: u32, spell: u32, effect: u32) -> bool {
    if e.call(EFFECT_FLAG_100, &args![effect]).bool() {
        dispel_excluded(e, this, effect);
        return false;
    }
    match spell_type(e, spell) {
        TYPE_POISON | TYPE_ALCHEMY => {
            return duration_of(e, effect) > e.mem.f64(ZERO_DOUBLE)
                && typed_call!(
                    FAMILY,
                    0x0082_4c00,
                    extend_matching(e, this, spell, caster, effect)
                );
        }
        TYPE_ENCHANTMENT => {
            let spell_item = base_of(spell, SPELL_MAGIC_ITEM.wrapping_neg());
            let resets = typed_call!(FAMILY, 0x0082_3c20, spell_item_flag_2(e, spell_item));
            let source = source_of(e, effect);
            let keeps = source != 0 && form_type(e, source) == FORM_TYPE_19;
            if resets {
                return typed_call!(
                    FAMILY,
                    0x0082_4af0,
                    reset_matching(e, this, spell, caster, effect)
                );
            }
            if keeps {
                return false;
            }
        }
        TYPE_8 => return false,
        _ => {}
    }
    dispel_spell(e, this, spell, caster, effect);
    false
}

/// Dispels the effects that cannot run beside `effect` ([`ITEMS_EXCLUDE`]), where its setting has one of
/// the flags for that.
fn dispel_excluded(e: &mut Engine, this: Ptr<MagicTarget>, effect: u32) {
    let setting = setting_of(e, effect);
    if !e
        .call(TEST_DATA_FLAGS, &args![setting, SETTING_EXCLUDES])
        .bool()
    {
        return;
    }
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let existing = node_item(e, node);
        if existing != 0 {
            let existing_item = item_of(e, existing);
            let item = item_of(e, effect);
            if e.call(ITEMS_EXCLUDE, &args![item, existing_item]).bool() {
                let spell = spell_of(e, existing);
                dispel_spell(e, this, spell, 0, existing);
            }
        }
        node = next_node(e, node);
    }
}

/// Adds a copy of `effect`, scaled by the resistance unless the spell is an ingredient. Answers whether
/// there was a copy and a list for it.
fn add_copy(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    stats: u32,
    spell: u32,
    effect: u32,
    resistance: u32,
) -> bool {
    let copy = e.vcall(effect, SLOT_EFFECT_COPY, &[]).u32();
    if copy == 0 {
        return false;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0070_37c0,
        dispatch::refs::set_date(e, Ptr::new(copy), this.addr())
    );
    if cast(e, spell, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM) == 0 {
        e.call(EFFECT_ADJUST, &args![copy, resistance]);
    }
    if effect_list(e, this) == 0 {
        e.vcall(copy, SLOT_EFFECT_DELETE, &args![1u32]);
        return false;
    }
    let list = effect_list(e, this);
    e.call(LIST_INSERT_SORTED, &args![list, copy, COMPARE_EFFECTS]);
    e.vcall(this.addr(), SLOT_EFFECT_ADDED, &args![copy]);
    e.vcall(copy, SLOT_EFFECT_FINALIZE, &[]);
    if e.call(LOG_IS_ON, &[]).bool() {
        log_added(e, stats, spell, copy);
    }
    true
}

/// Logs an added effect, with its magnitude and duration beside its item's.
fn log_added(e: &mut Engine, stats: u32, spell: u32, effect: u32) {
    let target = if stats == 0 {
        NULL_NAME
    } else {
        e.call(REFERENCE_NAME, &args![stats]).u32()
    };
    let item = item_of(e, effect);
    let item_duration = e.call(ITEM_GET_DURATION, &args![item]).u32();
    let duration = duration_of(e, effect);
    let item = item_of(e, effect);
    let item_magnitude = e.call(ITEM_GET_MAGNITUDE, &args![item]).u32();
    let magnitude = magnitude_of(e, effect);
    let spell_name = spell_name(e, spell);
    let item = item_of(e, effect);
    with_effect_name(e, item, |e, effect_name| {
        e.call(
            CONSOLE_PRINT,
            &args![
                ADDED_FORMAT,
                effect_name,
                spell_name,
                target,
                magnitude,
                item_magnitude,
                duration,
                item_duration
            ],
        );
    });
}

// Typed from 00823c20
/// Whether a spell item has flag 2 (thiscall on the item).
pub fn spell_item_flag_2(e: &mut Engine, spell_item: u32) -> bool {
    e.call(FLAGS_HAVE, &args![spell_item, SPELL_FLAG_2]).bool()
}

// Typed from 00825270
/// `MagicTarget::ActiveEffectListCompareFn` (Xbox PDB), cdecl: the order of two active effects, that of
/// their sort keys.
pub fn compare_effects(e: &mut Engine, first: u32, second: u32) -> i32 {
    e.with_stack(TEXT_SIZE, |e, first_key| {
        format_sort_key(e, first, first_key);
        e.with_stack(TEXT_SIZE, |e, second_key| {
            format_sort_key(e, second, second_key);
            e.call(COMPARE_TEXTS, &args![first_key, second_key]).i32()
        })
    })
}

/// Formats an effect's sort key: its name, magnitude and duration after an `A`.
fn format_sort_key(e: &mut Engine, effect: u32, buffer: Ptr) {
    let item = item_of(e, effect);
    let duration = sort_value(e, item, SETTING_NO_DURATION, effect, duration_of);
    let magnitude = sort_value(e, item, SETTING_NO_MAGNITUDE, effect, magnitude_of);
    with_effect_name(e, item, |e, name| {
        let prefix = u32::from(b'A');
        e.call(
            SPRINTF,
            &args![buffer, SORT_KEY_FORMAT, prefix, name, magnitude, duration],
        );
    });
}

/// The magnitude or duration (`value_of`) an effect sorts by, or the constant where its setting has the
/// flag that it has none.
fn sort_value(
    e: &mut Engine,
    item: u32,
    none_flag: u32,
    effect: u32,
    value_of: fn(&mut Engine, u32) -> f64,
) -> f64 {
    let setting = item_setting(e, item);
    if effect_has(e, setting, none_flag) {
        x87_load32(e.mem.u32(NO_VALUE_SORT_KEY))
    } else {
        value_of(e, effect)
    }
}

/// This file's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0082_30f0,
            add_target(Ptr<MagicTarget>, u32, u32, u32, u32) -> bool
        ),
        entry!(0x0082_31f0, item_archetype_flag_40(u32) -> bool),
        entry!(
            0x0082_3210,
            check_add_effect(Ptr<MagicTarget>, u32, u32, u32) -> bool
        ),
        entry!(0x0082_3c20, spell_item_flag_2(u32) -> bool),
        entry!(0x0082_5270, compare_effects(u32, u32) -> i32),
    ]
}
