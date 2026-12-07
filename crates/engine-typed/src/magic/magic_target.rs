//! `MagicTarget` (the Xbox PDB unit `fallout/magic/magictarget`, `magictarget.rs`), native: the base of
//! every object that spells can affect (an actor's is at `+0x94`), with its list of active effects (a
//! `BSSimpleList<ActiveEffect *>` that the slot `+8` answers).
//!
//! [`super::magic_target_adding`] has the functions that add an effect.
//!
//! Every function is `thiscall` on the target, unless its comment says otherwise.
//!
//! Floats: each x87 step is computed at the running thread's precision (engine-core's x87 helpers) and
//! stored as a float where the exe stores one.

use super::alchemy_item::{self, TYPE_ALCHEMY_ITEM};
use super::effect_item_list::{
    self, list_is_empty, next_node, node_item, ANY_ACTOR_VALUE, BUFFER_FORMAT, DETRIMENTAL_FLAG,
    HANDLE_ENTRY_POINT, ITEM_DIFFERS, ITEM_IS_HOSTILE, ITEM_IS_USAGE_MONITOR, PLAYER,
    SETTING_ARCHETYPE, SETTING_HAS_ACTOR_VALUE, ZERO_DOUBLE,
};
use super::effect_setting::{form_by_id, form_id, LIST_ADD, LIST_CLEAR};
use super::enchantment_item::{
    as_enchantment, cast, casting_type, effect_has, MAGIC_ITEM as SPELL_MAGIC_ITEM,
    TYPE_MAGIC_ITEM, TYPE_TES_FORM, WORD_AT_3C as EFFECT_SOURCE,
};
use super::FAMILY;
use crate::dispatch::layout::{ListNode, ListNodeImage};
use crate::{
    ai, ai_queries, animation, crt, dispatch, draw_f, extra_data, game_update, image, interface,
    multibound, process,
};
use engine_core::prelude::*;

image! {
    /// `MagicTarget` (Xbox PDB): `bUpdating` is set while [`update_target`] walks the effects, and the
    /// dispels asked for meanwhile wait in `PostUpdateDispelList`.
    pub struct MagicTarget / MagicTargetImage: 0x10 {
        0x00 vtable: u32,
        0x04 _pad04: [u8; 1],
        0x05 updating: u8,
        0x06 _pad06: [u8; 2],
        0x08 post_update_dispels: Inline<ListNode> = ListNodeImage,
    }

    /// `SpellDispelData` (Xbox PDB): a dispel that waits for the end of the update.
    pub struct SpellDispelData / SpellDispelDataImage: 0xc {
        0x0 spell: u32,
        0x4 caster: u32,
        0x8 effect: u32,
    }
}

/// The target's slots (Xbox PDB): `GetTargetStatsObject`, `GetActiveEffectList`, `MagicTargetIsActor`
/// and `EffectRemoved(effect)`.
const SLOT_STATS_OBJECT: u32 = 0x04;
const SLOT_EFFECT_LIST: u32 = 0x08;
const SLOT_IS_ACTOR: u32 = 0x0c;
const SLOT_EFFECT_REMOVED: u32 = 0x18;
/// An active effect's deleting destructor (flags).
pub(super) const SLOT_EFFECT_DELETE: u32 = 0x00;
/// A magic item's spell type.
const SLOT_SPELL_TYPE: u32 = 0x18;
/// An actor's slots: a `bool` without a known name, and the removal of a spell.
const SLOT_ACTOR_360: u32 = 0x360;
const SLOT_ACTOR_REMOVE_SPELL: u32 = 0x3e4;
/// The magic caster's cast (item, word), and the player's actor value (index).
const SLOT_CASTER_CAST: u32 = 0x04;
const SLOT_PLAYER_VALUE: u32 = 0x08;
const WITHDRAWAL_VALUE: u32 = 0x48;
/// A form's slots: whether it is a magic target, and as which.
const SLOT_FORM_IS_TARGET: u32 = 0xf0;
const SLOT_FORM_AS_TARGET: u32 = 0x19c;

/// The spell types with a rule of their own.
const TYPE_ACTOR_SPELL: u32 = 1;
pub(super) const TYPE_4: u32 = 4;
pub(super) const TYPE_POISON: u32 = 5;
pub(super) const TYPE_ALCHEMY: u32 = 7;
pub(super) const TYPE_8: u32 = 8;
pub(super) const TYPE_WITHDRAWAL: u32 = 10;
/// The spell types [`dispel_listed_types`] dispels, in the order it asks.
const DISPELLED_TYPES: [u32; 5] = [0, 2, 3, TYPE_ALCHEMY, TYPE_8];
/// The word at `+0xa0` of the alchemy items whose effects all extend each other.
const EXTENDS_ANY: u32 = 0xd;
/// An effect setting's flag without a known name.
const SETTING_FLAG_2: u32 = 2;
/// The actor value index of health, and the word for no actor value.
const VALUE_HEALTH: u32 = 0x10;
const NO_ACTOR_VALUE: u32 = 0xffff_ffff;

/// An active effect's flags, and two of them.
const EFFECT_FLAGS: u32 = 0x18;
const EFFECT_FLAG_200: u32 = 0x200;
const EFFECT_MARKED_REMOVED: u32 = 0x8000_0000;

/// An actor's magic caster and magic target, and the player's base with [`SLOT_PLAYER_VALUE`].
const ACTOR_CASTER: u32 = 0x88;
const ACTOR_TARGET: u32 = 0x94;
const PLAYER_VALUES: u32 = 0xa4;
/// A magic item's effect list, and the spell list of an actor's base form.
pub(super) const MAGIC_ITEM_LIST: u32 = 0x0c;
const BASE_SPELL_LIST: u32 = 0x7c;
/// 4 before the word [`EXTENDS_ANY`] is compared with.
const ALCHEMY_9C: u32 = 0x9c;

/// An active effect (thiscall): its active byte (`+0x10`), started byte (`+0x11`), and target
/// (`+0x24`).
const EFFECT_IS_ACTIVE: u32 = 0x0083_3c20;
const EFFECT_HAS_STARTED: u32 = 0x0082_4060;
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `ActiveEffect` (thiscall): `Dispel(byte)`, the update (seconds), the stores of the elapsed seconds
/// (`+4`) and the displacement spell (`+0x44`), and the check of its conditions (seconds, byte).
const EFFECT_DISPEL: u32 = 0x0080_4210;
const EFFECT_UPDATE: u32 = 0x0080_4560;
pub(super) const EFFECT_SET_ELAPSED: u32 = 0x004f_5d90;
const EFFECT_SET_DISPLACEMENT: u32 = 0x008d_8040;
const EFFECT_CHECK_CONDITIONS: u32 = 0x0080_43f0;
/// Cdecl: whether a spell type is 1, 4 or 10.
const TYPE_IS_LASTING: u32 = 0x0080_4b30;
/// An effect item's actor value (thiscall), [`NO_ACTOR_VALUE`] without one.
const ITEM_ACTOR_VALUE: u32 = 0x0040_3ea0;
/// The update of the displaced effects (thiscall on the target).
const UPDATE_DISPLACED: u32 = 0x0082_55a0;
/// `SpellDispelData`'s constructor (thiscall).
const DISPEL_DATA_CONSTRUCT: u32 = 0x0082_4340;
/// Lists (thiscall): the removal of an item (its address), and the address `+4`.
const LIST_REMOVE: u32 = 0x0090_5330;
const ADDRESS_PLUS_4: u32 = 0x0071_7e50;
/// The float at `+0xc4` (an alchemy item's addiction chance, `ST0`) and a magic item's name.
const ADDICTION_CHANCE: u32 = 0x0064_4a50;
const MAGIC_ITEM_NAME: u32 = 0x0040_8da0;
/// The RTTI type descriptors beside the family's.
const TYPE_REFERENCE: u32 = 0x0118_41cc;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_IMAGE_SPACE_MODIFIER: u32 = 0x0118_62b8;
/// The HUD message (cdecl: text, word, word, sound, seconds, byte), which an extender may replace.
const SHOW_HUD_MESSAGE: u32 = 0x0070_52f0;
/// Cdecl: the random number and the count of a misc stat.
const RANDOM: u32 = 0x0048_7f50;
const COUNT_MISC_STAT: u32 = 0x004d_5c60;
/// The default object of an index, and an image space modifier's `Trigger` and `TriggerIfNotActive`
/// (modifier, strength, word), all cdecl.
const DEFAULT_OBJECT: u32 = 0x0058_db10;
const MODIFIER_TRIGGER: u32 = 0x0052_99a0;
const MODIFIER_TRIGGER_IF_NOT_ACTIVE: u32 = 0x0052_9ae0;
/// `TaskQueueInterface::QueueDeleteActiveEffect(effect)` (thiscall).
const QUEUE_DELETE_EFFECT: u32 = 0x0087_b890;

/// The entry point of the addiction chance, the misc stat of the addictions, the default object of
/// the wear-off's image space modifier and the form id of the addiction's.
const ENTRY_POINT_ADDICTION: u32 = 0x17;
const STAT_ADDICTIONS: u32 = 10;
const WEAR_OFF_MODIFIER: u32 = 0x14;
const ADDICTED_MODIFIER_ID: u32 = 0x0001_9482;

/// The setting that says whether effects are deleted by task.
const TASK_SETTING: u32 = 0x011c_3ea4;
/// The message settings (worn off in withdrawal, worn off, addicted) and the usage the addiction
/// starts above.
const WEAR_OFF_WITHDRAWAL_MESSAGE: u32 = 0x011d_1fc8;
const WEAR_OFF_MESSAGE: u32 = 0x011d_3c04;
const ADDICTED_MESSAGE: u32 = 0x011d_4cf0;
const ADDICTION_USAGE: u32 = 0x011d_1878;
/// The sounds `"UIHealthChemsWearOff"` and `"UIHealthChemsAddicted"`.
const WEAR_OFF_SOUND: u32 = 0x0107_bd00;
const ADDICTED_SOUND: u32 = 0x0107_bd18;
/// The double `100.0` and the float of the messages' seconds.
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// The size of a text buffer.
pub(super) const TEXT_SIZE: u32 = 0x104;

/// The target's list of active effects (its first node).
pub(super) fn effect_list(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    e.vcall(this.addr(), SLOT_EFFECT_LIST, &[]).u32()
}

/// Whether the walk of a list ends at `node`: no node, or an empty one.
pub(super) fn at_end(e: &mut Engine, node: u32) -> bool {
    node == 0 || list_is_empty(e, node)
}

/// The effect at `node`, which may be null, with `node` moved on first: a dispel may free the node.
fn take_effect(e: &mut Engine, node: &mut u32) -> Option<u32> {
    if at_end(e, *node) {
        return None;
    }
    let effect = node_item(e, *node);
    *node = next_node(e, *node);
    Some(effect)
}

/// Whether one of the target's effects passes `test`. `ends` says where the list ends: some callers
/// stop at an empty node and some do not. The exe takes the next node after a match too.
pub(super) fn has_effect(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    ends: fn(&mut Engine, u32) -> bool,
    test: impl Fn(&mut Engine, u32) -> bool,
) -> bool {
    let mut node = effect_list(e, this);
    let mut found = false;
    while !ends(e, node) && !found {
        let effect = node_item(e, node);
        found = effect != 0 && test(e, effect);
        node = next_node(e, node);
    }
    found
}

/// The end of a walk that goes on past an empty node.
fn is_null(_e: &mut Engine, node: u32) -> bool {
    node == 0
}

/// An active effect's spell (`+8`).
pub(super) fn spell_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect))
}

/// An active effect's effect item (`+0xc`).
pub(super) fn item_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect))
}

/// An active effect's effect setting.
pub(super) fn setting_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(
        interface::FAMILY,
        0x007d_f1d0,
        interface::stats_menu::fn_007df1d0(e, Ptr::new(effect))
    )
}

/// The archetype of an active effect's setting.
pub(super) fn archetype_of(e: &mut Engine, effect: u32) -> u32 {
    let setting = setting_of(e, effect);
    e.call(SETTING_ARCHETYPE, &args![setting]).u32()
}

/// Whether an active effect's setting has a flag of `mask`.
fn setting_has(e: &mut Engine, effect: u32, mask: u32) -> bool {
    let setting = setting_of(e, effect);
    effect_has(e, setting, mask)
}

/// The actor value of an active effect's effect item.
fn actor_value_of(e: &mut Engine, effect: u32) -> u32 {
    let item = item_of(e, effect);
    e.call(ITEM_ACTOR_VALUE, &args![item]).u32()
}

/// An active effect's spell type (`+0x2c`).
fn type_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, effect)
    )
}

/// An active effect's source (`+0x3c`).
pub(super) fn source_of(e: &mut Engine, effect: u32) -> u32 {
    e.call(EFFECT_SOURCE, &args![effect]).u32()
}

/// An active effect's displacement spell (`+0x44`).
fn displacement_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, Ptr::new(effect))
    )
}

/// An active effect's magnitude (`+0x1c`), as the x87 stack holds it.
pub(super) fn magnitude_of(e: &mut Engine, effect: u32) -> f64 {
    let magnitude = typed_call!(
        animation::FAMILY,
        0x0049_5460,
        animation::transform::scale_of(e, Ptr::new(effect))
    );
    x87_load32(magnitude.to_bits())
}

/// An active effect's duration (`+0x20`), as the x87 stack holds it.
pub(super) fn duration_of(e: &mut Engine, effect: u32) -> f64 {
    let duration = typed_call!(
        process::FAMILY,
        0x007d_f1f0,
        process::levels::hour_last_processed(e, Ptr::new(effect))
    );
    x87_load32(duration.to_bits())
}

/// The store of an active effect's duration, given as its bits.
pub(super) fn set_duration(e: &mut Engine, effect: u32, duration: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0069_3d50,
        dispatch::refs::set_hour(
            e,
            Ptr::new(effect),
            f32::from_bits(x87_quiet_bits(duration))
        )
    );
}

/// Whether an active effect is done (the byte at `+0x13`).
fn is_done(e: &mut Engine, effect: u32) -> bool {
    typed_call!(
        interface::FAMILY,
        0x0070_5cf0,
        interface::interface_cpp_p2::fn_00705cf0(e, effect)
    ) != 0
}

/// Whether an active effect is active.
fn is_active(e: &mut Engine, effect: u32) -> bool {
    e.call(EFFECT_IS_ACTIVE, &args![effect]).bool()
}

/// Whether an active effect's flag 0x80 is set.
fn has_flag_80(e: &mut Engine, effect: u32) -> bool {
    typed_call!(
        interface::FAMILY,
        0x007d_f210,
        interface::stats_menu::fn_007df210(e, Ptr::new(effect))
    ) != 0
}

/// Whether an active effect's effect item is a usage monitor effect.
fn is_usage_monitor(e: &mut Engine, effect: u32) -> bool {
    let item = item_of(e, effect);
    e.call(ITEM_IS_USAGE_MONITOR, &args![item]).bool()
}

/// Whether an active effect's effect item is hostile.
pub(super) fn is_hostile(e: &mut Engine, effect: u32) -> bool {
    let item = item_of(e, effect);
    e.call(ITEM_IS_HOSTILE, &args![item]).bool()
}

/// Whether an effect's caster (`+0x28`) is `caster`; a null `caster` takes any.
fn from_caster(e: &mut Engine, effect: u32, caster: u32) -> bool {
    caster == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, effect)) == caster
}

/// Whether `existing` and `effect` have the same source; a null `effect` takes any.
fn same_source(e: &mut Engine, effect: u32, existing: u32) -> bool {
    effect == 0 || source_of(e, effect) == source_of(e, existing)
}

/// Whether the effect items of `existing` and `effect` do not differ; a null `effect` is like any.
fn alike(e: &mut Engine, existing: u32, effect: u32) -> bool {
    if effect == 0 {
        return true;
    }
    let item = item_of(e, effect);
    let existing_item = item_of(e, existing);
    !e.call(ITEM_DIFFERS, &args![existing_item, item]).bool()
}

/// Whether `effect` is of `spell` and `caster` (a null one takes any) and not done.
fn is_running(e: &mut Engine, effect: u32, spell: u32, caster: u32) -> bool {
    effect != 0
        && !is_done(e, effect)
        && spell_of(e, effect) == spell
        && from_caster(e, effect, caster)
}

/// `ActiveEffect::Dispel`.
fn dispel_effect(e: &mut Engine, effect: u32, now: bool) {
    e.call(EFFECT_DISPEL, &args![effect, now]);
}

/// A magic item's spell type.
pub(super) fn spell_type(e: &mut Engine, spell: u32) -> u32 {
    e.vcall(spell, SLOT_SPELL_TYPE, &[]).u32()
}

/// A magic item as an alchemy item, 0 when it is none.
pub(super) fn as_alchemy_item(e: &mut Engine, spell: u32) -> u32 {
    cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM)
}

/// Whether the word at `+0xa0` of an alchemy item is [`EXTENDS_ANY`].
fn extends_any(e: &mut Engine, alchemy: u32) -> bool {
    next_node(e, alchemy.wrapping_add(ALCHEMY_9C)) == EXTENDS_ANY
}

/// A base of an object (`object + offset`); a null object stays null.
pub(super) fn base_of(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object.wrapping_add(offset)
    }
}

/// The actor whose base `this` is, without asking whether it is one.
fn actor_of(this: Ptr<MagicTarget>) -> u32 {
    base_of(this.addr(), ACTOR_TARGET.wrapping_neg())
}

/// [`target_as_actor`], which the exe has in place in some functions.
pub(super) fn as_actor(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    if e.vcall(this.addr(), SLOT_IS_ACTOR, &[]).bool() {
        actor_of(this)
    } else {
        0
    }
}

/// The target's stats object.
pub(super) fn stats_object(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    e.vcall(this.addr(), SLOT_STATS_OBJECT, &[]).u32()
}

/// The usage monitor effect of an effect list.
pub(super) fn usage_monitor(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0040_6200,
        effect_item_list::usage_monitor_effect(e, Ptr::new(list))
    )
}

/// [`withdrawal_runs`] for `spell`, with the inactive effects.
pub(super) fn in_withdrawal(e: &mut Engine, target: u32, spell: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0082_5610,
        withdrawal_runs(e, Ptr::new(target), spell, true)
    )
}

/// The call of [`remove_effect`].
fn remove(e: &mut Engine, this: Ptr<MagicTarget>, effect: u32, now: bool) {
    typed_call!(FAMILY, 0x0082_51c0, remove_effect(e, this, effect, now));
}

/// The call of [`is_marked_removed`].
fn marked_removed(e: &mut Engine, effect: u32) -> bool {
    typed_call!(FAMILY, 0x0082_40f0, is_marked_removed(e, effect))
}

/// The call of [`mark_removed`], which sets the mark.
fn mark(e: &mut Engine, effect: u32) {
    typed_call!(FAMILY, 0x0082_40a0, mark_removed(e, effect, true));
}

/// The call of [`dispel`].
pub(super) fn dispel_spell(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    caster: u32,
    effect: u32,
) {
    typed_call!(FAMILY, 0x0082_4400, dispel(e, this, spell, caster, effect));
}

/// A magic item's name.
pub(super) fn spell_name(e: &mut Engine, spell: u32) -> u32 {
    e.call(MAGIC_ITEM_NAME, &args![spell]).u32()
}

/// Formats the text of `setting` with the name of `spell` into `buffer`.
fn format_message(e: &mut Engine, buffer: Ptr, setting: u32, spell: u32) {
    let name = spell_name(e, spell);
    let format = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    );
    e.call(BUFFER_FORMAT, &args![buffer, TEXT_SIZE, format, name]);
}

/// Shows the HUD message in `buffer` with its sound; `kind` is the message's second word.
fn show_message(e: &mut Engine, buffer: Ptr, kind: u32, sound: u32) {
    let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
    e.call(
        SHOW_HUD_MESSAGE,
        &args![buffer, kind, 0u32, sound, seconds, 0u32],
    );
}

// Typed from 00822b40
/// `MagicTarget::GetTargetAsActor` (Xbox PDB): null when the target is no actor.
pub fn target_as_actor(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    as_actor(e, this)
}

// Typed from 00822b90
/// `MagicTarget::IsSpellTarget` (Xbox PDB): whether the target has an effect of `spell` that is no usage
/// monitor effect.
pub fn is_spell_target(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    inactive_too: bool,
) -> bool {
    has_effect(e, this, is_null, |e, effect| {
        spell_of(e, effect) == spell
            && (inactive_too || is_active(e, effect))
            && !is_usage_monitor(e, effect)
    })
}

// Typed from 00822c30
/// `MagicTarget::IsLastEffect` (Xbox PDB): whether no other active effect of `spell` is left. Usage
/// monitor effects do not count, and are never the last.
pub fn is_last_effect(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32, effect: u32) -> bool {
    if is_usage_monitor(e, effect) {
        return false;
    }
    let mut node = effect_list(e, this);
    let mut last = true;
    while node != 0 {
        let other = node_item(e, node);
        if other != 0
            && spell_of(e, other) == spell
            && is_active(e, other)
            && !is_usage_monitor(e, other)
            && other != effect
        {
            last = false;
        }
        node = next_node(e, node);
    }
    last
}

// Typed from 00822cf0
/// Whether the target has an effect of `archetype`. No Xbox PDB name.
pub fn has_archetype(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    archetype: u32,
    inactive_too: bool,
) -> bool {
    has_effect(e, this, is_null, |e, effect| {
        archetype_of(e, effect) == archetype && (inactive_too || is_active(e, effect))
    })
}

// Typed from 00822d80
/// Whether the target has an effect of the effect setting `setting`. No Xbox PDB name.
pub fn has_setting(e: &mut Engine, this: Ptr<MagicTarget>, setting: u32) -> bool {
    has_effect(e, this, at_end, |e, effect| {
        setting_of(e, effect) == setting
    })
}

// Typed from 00822e00
/// Whether the target has an effect that harms its health. No Xbox PDB name.
pub fn loses_health(e: &mut Engine, this: Ptr<MagicTarget>) -> bool {
    has_effect(e, this, at_end, |e, effect| {
        let setting = setting_of(e, effect);
        e.call(SETTING_HAS_ACTOR_VALUE, &args![setting]).bool()
            && actor_value_of(e, effect) == VALUE_HEALTH
            && setting_has(e, effect, DETRIMENTAL_FLAG)
    })
}

// Typed from 00822eb0
/// `MagicTarget::GetUsageMonitorEffectMagnitude` (Xbox PDB): the sum of the magnitudes of `spell`'s
/// usage monitor effect. 0 while the target has no other effect of `spell`.
pub fn usage_monitor_magnitude(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32) -> f32 {
    let monitor = if spell == 0 {
        0
    } else {
        usage_monitor(e, spell.wrapping_add(MAGIC_ITEM_LIST))
    };
    if monitor == 0 || !typed_call!(FAMILY, 0x0082_2b90, is_spell_target(e, this, spell, true)) {
        return 0.0;
    }
    let mut total = 0.0f32.to_bits();
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let effect = node_item(e, node);
        if effect != 0 && item_of(e, effect) == monitor {
            total = x87_store32(x87_add(magnitude_of(e, effect), x87_m32(total)));
        }
        node = next_node(e, node);
    }
    f32::from_bits(x87_quiet_bits(total))
}

// Typed from 00822f70
/// Whether the target, an actor, has an effect on `actor_value` whose setting has flag 2. Where the
/// actor's slot 0x360 says yes, one of spell type 4 counts only with flag 0x80. No Xbox PDB name.
pub fn has_value_effect(e: &mut Engine, this: Ptr<MagicTarget>, actor_value: u32) -> bool {
    let actor = as_actor(e, this);
    if actor == 0 || actor_value == NO_ACTOR_VALUE || actor_value == ANY_ACTOR_VALUE {
        return false;
    }
    let mut node = effect_list(e, this);
    let mut found = false;
    while node != 0 && !found && !list_is_empty(e, node) {
        let effect = node_item(e, node);
        if effect != 0 && actor_value_of(e, effect) == actor_value {
            let may_skip = type_of(e, effect) == TYPE_4 && !has_flag_80(e, effect);
            let skips = e.vcall(actor, SLOT_ACTOR_360, &[]).bool()
                && may_skip
                && setting_has(e, effect, SETTING_FLAG_2);
            found = !skips && setting_has(e, effect, SETTING_FLAG_2);
        }
        node = next_node(e, node);
    }
    found
}

/// Whether [`update_target`] updates an effect: a started one of a lasting spell type whose setting has
/// flag 2 only with flag 0x80 or a displacement spell.
fn needs_update(e: &mut Engine, effect: u32) -> bool {
    let kind = type_of(e, effect);
    !e.call(TYPE_IS_LASTING, &args![kind]).bool()
        || !setting_has(e, effect, SETTING_FLAG_2)
        || !e.call(EFFECT_HAS_STARTED, &args![effect]).bool()
        || has_flag_80(e, effect)
        || displacement_of(e, effect) != 0
}

// Typed from 00823c40
/// `MagicTarget::UpdateTarget` (Xbox PDB): updates each active effect by `seconds` and removes those
/// done or marked for removal. Nothing for an actor without a process (`+0x68`).
pub fn update_target(e: &mut Engine, this: Ptr<MagicTarget>, seconds: f32) {
    let first = effect_list(e, this);
    if e.vcall(this.addr(), SLOT_IS_ACTOR, &[]).bool() {
        stats_object(e, this);
        let actor = actor_of(this);
        if actor == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
            return;
        }
    }
    e.set(this, MagicTarget::updating, 1);
    let mut node = first;
    while !at_end(e, node) {
        let mut next = next_node(e, node);
        let effect = node_item(e, node);
        if effect != 0 {
            if !marked_removed(e, effect) {
                if needs_update(e, effect) {
                    let seconds = x87_quiet_bits(seconds.to_bits());
                    e.call(EFFECT_UPDATE, &args![effect, seconds]);
                }
                if is_done(e, effect) {
                    finish_effect(e, effect);
                }
            }
            if marked_removed(e, effect) {
                // The removal from the list's first node moves the next effect into it.
                if node == first {
                    next = node;
                }
                remove(e, this, effect, true);
            }
        }
        node = next;
    }
    e.set(this, MagicTarget::updating, 0);
    typed_call!(FAMILY, 0x0082_4370, dispel_queued_spells(e, this));
}

/// Marks a done effect for removal, and tells the player when it was their last of an alchemy item.
fn finish_effect(e: &mut Engine, effect: u32) {
    let spell = spell_of(e, effect);
    let target = e.call(EFFECT_TARGET, &args![effect]).u32();
    mark(e, effect);
    if is_active(e, effect)
        && !typed_call!(FAMILY, 0x0082_4080, has_flag_200(e, effect))
        && target == base_of(e.mem.u32(PLAYER), ACTOR_TARGET)
        && spell_type(e, spell) == TYPE_ALCHEMY
        && typed_call!(
            FAMILY,
            0x0082_2c30,
            is_last_effect(e, Ptr::new(target), spell, effect)
        )
    {
        show_wear_off(e, target, spell);
    }
}

/// The message that `spell` wore off, with its sound and, where `spell` is addictive, its image space
/// modifier. While a withdrawal of it runs the text is another, and the player's actor value 0x48 turns
/// it all off.
fn show_wear_off(e: &mut Engine, target: u32, spell: u32) {
    e.with_stack(TEXT_SIZE, |e, buffer| {
        let mut message = WEAR_OFF_MESSAGE;
        if in_withdrawal(e, target, spell) {
            let values = e.mem.u32(PLAYER).wrapping_add(PLAYER_VALUES);
            let value = e.vcall(values, SLOT_PLAYER_VALUE, &args![WITHDRAWAL_VALUE]);
            if value.u32() != 0 {
                return;
            }
            message = WEAR_OFF_WITHDRAWAL_MESSAGE;
        }
        format_message(e, buffer, message, spell);
        show_message(e, buffer, 0, WEAR_OFF_SOUND);
        let alchemy = as_alchemy_item(e, spell);
        if alchemy == 0 || alchemy_item::addiction(e, Ptr::new(alchemy)) == 0 {
            return;
        }
        let form = e.call(DEFAULT_OBJECT, &args![WEAR_OFF_MODIFIER]).u32();
        let modifier = cast(e, form, TYPE_TES_FORM, TYPE_IMAGE_SPACE_MODIFIER);
        if modifier != 0 {
            e.call(
                MODIFIER_TRIGGER_IF_NOT_ACTIVE,
                &args![modifier, 1.0f32, 0u32],
            );
        }
    });
}

// Typed from 00824080
/// Whether an active effect's flag 0x200 is set (thiscall on the effect).
pub fn has_flag_200(e: &mut Engine, effect: u32) -> bool {
    e.mem.u32(effect.wrapping_add(EFFECT_FLAGS)) & EFFECT_FLAG_200 != 0
}

// Typed from 008240a0
/// Sets or clears an active effect's mark for removal (thiscall on the effect).
pub fn mark_removed(e: &mut Engine, effect: u32, marked: bool) {
    let at = effect.wrapping_add(EFFECT_FLAGS);
    let others = e.mem.u32(at) & !EFFECT_MARKED_REMOVED;
    let mark = if marked { EFFECT_MARKED_REMOVED } else { 0 };
    e.mem.set_u32(at, others | mark);
}

// Typed from 008240f0
/// Whether an active effect is marked for removal (thiscall on the effect).
pub fn is_marked_removed(e: &mut Engine, effect: u32) -> bool {
    e.mem.u32(effect.wrapping_add(EFFECT_FLAGS)) & EFFECT_MARKED_REMOVED != 0
}

// Typed from 00824290
/// Queues a [`dispel`] for the end of the update. A failed allocation stores through null.
pub fn queue_dispel(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32, caster: u32, effect: u32) {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, SpellDispelData::SIZE)
    );
    let data: Ptr<SpellDispelData> = if block.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(e.call(DISPEL_DATA_CONSTRUCT, &args![block]).u32())
    };
    e.set(data, SpellDispelData::spell, spell);
    e.set(data, SpellDispelData::caster, caster);
    e.set(data, SpellDispelData::effect, effect);
    let list = this.at(MagicTarget::post_update_dispels);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), data.addr());
        e.call(LIST_ADD, &args![list, local]);
    });
}

// Typed from 00824370
/// `MagicTarget::DispelQueuedSpells` (Xbox PDB): runs the queued dispels and empties the queue.
pub fn dispel_queued_spells(e: &mut Engine, this: Ptr<MagicTarget>) {
    let list = this.at(MagicTarget::post_update_dispels).addr();
    let mut node = list;
    while !at_end(e, node) {
        let data: Ptr<SpellDispelData> = Ptr::new(node_item(e, node));
        if !data.is_null() {
            let effect = e.get(data, SpellDispelData::effect);
            let caster = e.get(data, SpellDispelData::caster);
            let spell = e.get(data, SpellDispelData::spell);
            dispel_spell(e, this, spell, caster, effect);
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, data.cast())
            );
        }
        node = next_node(e, node);
    }
    e.call(LIST_CLEAR, &args![list]);
}

// Typed from 00824400
/// `MagicTarget::Dispel` (Xbox PDB): dispels the running effects of `spell` (from `caster`, unless it is
/// null). With an `effect`, only the first one of the same source and whose item does not differ.
/// While the target updates, each dispel is queued instead.
pub fn dispel(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32, caster: u32, effect: u32) {
    let mut node = effect_list(e, this);
    while let Some(existing) = take_effect(e, &mut node) {
        if !is_running(e, existing, spell, caster)
            || !same_source(e, effect, existing)
            || !alike(e, existing, effect)
        {
            continue;
        }
        if e.get(this, MagicTarget::updating) != 0 {
            typed_call!(
                FAMILY,
                0x0082_4290,
                queue_dispel(e, this, spell, caster, existing)
            );
        } else {
            dispel_effect(e, existing, true);
        }
        if effect != 0 {
            return;
        }
    }
}

// Typed from 00824570
/// `MagicTarget::Dispel` (Xbox PDB), for one effect item: dispels the running effects of `item` and
/// `spell` (from `caster`, unless it is null).
pub fn dispel_item(e: &mut Engine, this: Ptr<MagicTarget>, item: u32, spell: u32, caster: u32) {
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if is_running(e, effect, spell, caster) && item_of(e, effect) == item {
            dispel_effect(e, effect, true);
        }
    }
}

// Typed from 00824630
/// Dispels the effects of a spell type, as the cure effect does; type 5 includes the alchemy items that
/// can be poison. For type 1, takes the spells of that type off the actor. No Xbox PDB name.
pub fn dispel_type(e: &mut Engine, this: Ptr<MagicTarget>, kind: u32) {
    if kind == TYPE_ACTOR_SPELL {
        remove_actor_spells(e, this);
        return;
    }
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if effect == 0 || is_done(e, effect) {
            continue;
        }
        let spell = spell_of(e, effect);
        let alchemy = as_alchemy_item(e, spell);
        let poison = alchemy != 0 && {
            let list = Ptr::new(alchemy.wrapping_add(alchemy_item::EFFECT_LIST));
            typed_call!(
                FAMILY,
                0x0040_5da0,
                effect_item_list::can_be_poison(e, list)
            )
        };
        let spell = spell_of(e, effect);
        if spell_type(e, spell) == kind || (poison && kind == TYPE_POISON) {
            dispel_effect(e, effect, false);
        }
    }
}

/// Takes the spells of type 1 off the target's actor. Each removal changes the list, so the search
/// starts over after it.
fn remove_actor_spells(e: &mut Engine, this: Ptr<MagicTarget>) {
    let stats = stats_object(e, this);
    let actor = cast(e, stats, TYPE_REFERENCE, TYPE_ACTOR);
    if actor == 0 {
        return;
    }
    while let Some(spell) = first_actor_spell(e, actor) {
        e.vcall(actor, SLOT_ACTOR_REMOVE_SPELL, &args![spell]);
    }
}

/// The first spell of type 1 in the spell list of the actor's base form.
fn first_actor_spell(e: &mut Engine, actor: u32) -> Option<u32> {
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    let mut node = e
        .call(ADDRESS_PLUS_4, &args![base.wrapping_add(BASE_SPELL_LIST)])
        .u32();
    while !at_end(e, node) {
        let next = next_node(e, node);
        let spell = node_item(e, node);
        if spell != 0 && spell_type(e, spell.wrapping_add(SPELL_MAGIC_ITEM)) == TYPE_ACTOR_SPELL {
            return Some(spell);
        }
        node = next;
    }
    None
}

// Typed from 00824800
/// `MagicTarget::Dispel` (Xbox PDB), for an archetype: dispels its effects that are not done (from
/// `caster`, unless it is null) and marks them for removal. With a `caster`, a null effect in the list
/// is read through.
pub fn dispel_archetype(e: &mut Engine, this: Ptr<MagicTarget>, archetype: u32, caster: u32) {
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let effect = node_item(e, node);
        let from = from_caster(e, effect, caster);
        if effect != 0 && !is_done(e, effect) && archetype_of(e, effect) == archetype && from {
            dispel_effect(e, effect, true);
            remove(e, this, effect, false);
            // The same node again, whose effect is done now.
            continue;
        }
        node = next_node(e, node);
    }
}

// Typed from 008248e0
/// Dispels the effects of `source` that are not done; nothing for a null one. No Xbox PDB name.
pub fn dispel_source(e: &mut Engine, this: Ptr<MagicTarget>, source: u32, now: bool) {
    if source == 0 {
        return;
    }
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if effect != 0 && !is_done(e, effect) && source_of(e, effect) == source {
            dispel_effect(e, effect, now);
        }
    }
}

// Typed from 00824970
/// `MagicTarget::Dispel` (Xbox PDB), for every effect, done or not.
pub fn dispel_all(e: &mut Engine, this: Ptr<MagicTarget>) {
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if effect != 0 {
            dispel_effect(e, effect, true);
        }
    }
}

// Typed from 008249d0
/// Dispels the effects of the spell types 0, 2, 3, 7 and 8 and of the enchantments of casting type
/// 0. No Xbox PDB name.
pub fn dispel_listed_types(e: &mut Engine, this: Ptr<MagicTarget>, now: bool) {
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if effect == 0 {
            continue;
        }
        let spell = spell_of(e, effect);
        // The exe asks the spell again for each type.
        let listed = DISPELLED_TYPES
            .iter()
            .any(|&kind| spell_type(e, spell) == kind);
        if listed || {
            let enchantment = as_enchantment(e, spell);
            enchantment != 0 && casting_type(e, enchantment) == 0
        } {
            dispel_effect(e, effect, now);
        }
    }
}

// Typed from 00824af0
/// Starts over the first running effect of `spell` (from `caster`, unless it is null) whose item does
/// not differ from that of `effect`. Answers whether there was one. No Xbox PDB name.
pub fn reset_matching(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    caster: u32,
    effect: u32,
) -> bool {
    let mut node = effect_list(e, this);
    while let Some(existing) = take_effect(e, &mut node) {
        if is_running(e, existing, spell, caster) && alike(e, existing, effect) {
            e.call(EFFECT_SET_ELAPSED, &args![existing, 0.0f32]);
            return true;
        }
    }
    false
}

// Typed from 00824c00
/// Adds the duration of `effect` to that of the first running effect of `spell` (from `caster`, unless
/// it is null) whose item does not differ. For some alchemy items (the word 0xd at `+0xa0`) an effect of
/// any spell will do. Answers whether there was one. No Xbox PDB name.
pub fn extend_matching(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    caster: u32,
    effect: u32,
) -> bool {
    let mut node = effect_list(e, this);
    let mut any_spell = false;
    if spell_type(e, spell) == TYPE_ALCHEMY {
        let alchemy = as_alchemy_item(e, spell);
        any_spell = alchemy != 0 && extends_any(e, alchemy);
    }
    while let Some(existing) = take_effect(e, &mut node) {
        let mut matches = existing != 0 && spell_of(e, existing) == spell;
        if any_spell {
            let alchemy = as_alchemy_item(e, spell);
            if alchemy != 0 {
                matches = extends_any(e, alchemy);
            }
        }
        if existing != 0
            && !is_done(e, existing)
            && matches
            && from_caster(e, existing, caster)
            && alike(e, existing, effect)
        {
            let duration = duration_of(e, existing);
            let added = duration_of(e, effect);
            set_duration(e, existing, x87_store32(x87_add(added, duration)));
            return true;
        }
    }
    false
}

// Typed from 00824df0
/// Makes `displacing` the displacement spell of the effects of `spell`, and checks their conditions. No
/// Xbox PDB name.
pub fn displace_spell(e: &mut Engine, this: Ptr<MagicTarget>, displacing: u32, spell: u32) {
    let mut node = effect_list(e, this);
    while let Some(effect) = take_effect(e, &mut node) {
        if effect != 0 && spell_of(e, effect) == spell {
            e.call(EFFECT_SET_DISPLACEMENT, &args![effect, displacing]);
            e.call(EFFECT_CHECK_CONDITIONS, &args![effect, 0.0f32, true]);
        }
    }
}

/// The usage an addiction starts above, as its bits.
fn addiction_usage(e: &mut Engine) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, ADDICTION_USAGE)
    );
    e.mem.u32(value)
}

// Typed from 00824e70
/// `MagicTarget::CheckAddiction` (Xbox PDB): rolls whether the target, an actor, gets addicted to the
/// alchemy item `item`, and makes it so. The chance is the item's or, where it has a usage monitor
/// effect, the percentage by which the usage is above the setting. Answers whether the player was told
/// of a new addiction.
pub fn check_addiction(e: &mut Engine, this: Ptr<MagicTarget>, item: u32) -> bool {
    if item == 0 {
        return false;
    }
    let chance = e.call(ADDICTION_CHANCE, &args![item]).f32();
    let chance = x87_quiet_bits(chance.to_bits());
    if alchemy_item::addiction(e, Ptr::new(item)) == 0
        || x87_load32(chance) == e.mem.f64(ZERO_DOUBLE)
    {
        return false;
    }
    let actor = typed_call!(FAMILY, 0x0082_2b40, target_as_actor(e, this));
    if actor == 0 {
        return false;
    }
    let monitor = usage_monitor(e, item.wrapping_add(alchemy_item::EFFECT_LIST));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), chance);
        if monitor != 0 {
            let spell = item.wrapping_add(alchemy_item::MAGIC_ITEM);
            let usage = typed_call!(FAMILY, 0x0082_2eb0, usage_monitor_magnitude(e, this, spell));
            let usage = x87_load32(usage.to_bits());
            if x87_load32(addiction_usage(e)) >= usage {
                return false;
            }
            let above = x87_sub(usage, x87_m32(addiction_usage(e)));
            let chance = x87_div(above, e.mem.f64(HUNDRED_DOUBLE));
            e.mem.set_u32(local.addr(), x87_store32(chance));
        }
        e.call(
            HANDLE_ENTRY_POINT,
            &args![ENTRY_POINT_ADDICTION, actor, local],
        );
        let roll = e.call(RANDOM, &[]).u32() % 100;
        let chance = x87_load32(e.mem.u32(local.addr()));
        // A chance that is no number addicts, as the exe's comparison has it.
        if f64::from(roll) >= x87_mul(chance, e.mem.f64(HUNDRED_DOUBLE)) {
            e.call(UPDATE_DISPLACED, &args![this]);
            return false;
        }
        true
    }) && addict(e, this, item, actor, monitor)
}

/// The addiction itself: the usage monitor's effects end, the actor casts the withdrawal effect on
/// itself, and `item` displaces it. Where the actor's slot 0x360 says yes, a new one is counted and
/// shown, and the answer is true.
fn addict(e: &mut Engine, this: Ptr<MagicTarget>, item: u32, actor: u32, monitor: u32) -> bool {
    let spell = item.wrapping_add(alchemy_item::MAGIC_ITEM);
    let is_new = e.vcall(actor, SLOT_ACTOR_360, &[]).bool()
        && !in_withdrawal(e, actor.wrapping_add(ACTOR_TARGET), spell);
    if monitor != 0 {
        typed_call!(FAMILY, 0x0082_4570, dispel_item(e, this, monitor, spell, 0));
    }
    let withdrawal = alchemy_item::addiction(e, Ptr::new(item));
    e.vcall(
        actor.wrapping_add(ACTOR_CASTER),
        SLOT_CASTER_CAST,
        &args![withdrawal, 0u32],
    );
    let withdrawal = alchemy_item::addiction(e, Ptr::new(item));
    let withdrawal = base_of(withdrawal, SPELL_MAGIC_ITEM);
    typed_call!(
        FAMILY,
        0x0082_4df0,
        displace_spell(e, this, spell, withdrawal)
    );
    if !is_new {
        return false;
    }
    e.call(COUNT_MISC_STAT, &args![STAT_ADDICTIONS]);
    let form = form_by_id(e, ADDICTED_MODIFIER_ID);
    let modifier = cast(e, form, TYPE_TES_FORM, TYPE_IMAGE_SPACE_MODIFIER);
    e.with_stack(TEXT_SIZE, |e, buffer| {
        format_message(e, buffer, ADDICTED_MESSAGE, spell);
        show_message(e, buffer, 1, ADDICTED_SOUND);
    });
    e.call(MODIFIER_TRIGGER, &args![modifier, 1.0f32, 0u32]);
    true
}

// Typed from 008251c0
/// `MagicTarget::RemoveEffect` (Xbox PDB): marks the effect for removal or, with `now`, takes it off the
/// list and deletes it, by a task where the setting and the flag for that are on.
pub fn remove_effect(e: &mut Engine, this: Ptr<MagicTarget>, effect: u32, now: bool) {
    if !now {
        mark(e, effect);
        return;
    }
    // The list's removal takes the address of the argument, which is read again after it.
    let effect = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), effect);
        let list = effect_list(e, this);
        e.call(LIST_REMOVE, &args![list, local]);
        e.mem.u32(local.addr())
    });
    e.vcall(this.addr(), SLOT_EFFECT_REMOVED, &args![effect]);
    let value = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(TASK_SETTING))
    );
    if e.mem.i32(value) > 1
        && typed_call!(ai::FAMILY, 0x0071_3d90, ai::actor_update::enabled_flag(e)) != 0
    {
        let queue = typed_call!(ai::FAMILY, 0x0045_37b0, ai::actor_update::current_object(e));
        e.call(QUEUE_DELETE_EFFECT, &args![queue, effect]);
    } else if effect != 0 {
        e.vcall(effect, SLOT_EFFECT_DELETE, &args![1u32]);
    }
}

// Typed from 008254c0
/// `MagicTarget::GetMagicTargetFormID` (Xbox PDB): the form id of the actor, or of the stats object.
pub fn target_form_id(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    let form = if e.vcall(this.addr(), SLOT_IS_ACTOR, &[]).bool() {
        actor_of(this)
    } else {
        stats_object(e, this)
    };
    form_id(e, form)
}

// Typed from 00825550
/// `MagicTarget::GetMagicTargetByNumericID` (Xbox PDB), cdecl: null without such a form, or when it is
/// no magic target.
pub fn target_by_form_id(e: &mut Engine, id: u32) -> u32 {
    let form = form_by_id(e, id);
    if form != 0 && e.vcall(form, SLOT_FORM_IS_TARGET, &[]).bool() {
        e.vcall(form, SLOT_FORM_AS_TARGET, &[]).u32()
    } else {
        0
    }
}

// Typed from 00825610
/// Whether a withdrawal (a spell of type 10) runs on the target: that of `spell`, which displaces it, or
/// any for a null `spell`. No Xbox PDB name.
pub fn withdrawal_runs(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    inactive_too: bool,
) -> bool {
    has_effect(e, this, is_null, |e, effect| {
        let withdrawal = spell_of(e, effect);
        withdrawal != 0
            && spell_type(e, withdrawal) == TYPE_WITHDRAWAL
            && (spell == 0 || displacement_of(e, effect) == spell)
            && (inactive_too || is_active(e, effect))
    })
}

/// This file's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_2b40, target_as_actor(Ptr<MagicTarget>) -> u32),
        entry!(
            0x0082_2b90,
            is_spell_target(Ptr<MagicTarget>, u32, bool) -> bool
        ),
        entry!(
            0x0082_2c30,
            is_last_effect(Ptr<MagicTarget>, u32, u32) -> bool
        ),
        entry!(
            0x0082_2cf0,
            has_archetype(Ptr<MagicTarget>, u32, bool) -> bool
        ),
        entry!(0x0082_2d80, has_setting(Ptr<MagicTarget>, u32) -> bool),
        entry!(0x0082_2e00, loses_health(Ptr<MagicTarget>) -> bool),
        entry!(
            0x0082_2eb0,
            usage_monitor_magnitude(Ptr<MagicTarget>, u32) -> f32
        ),
        entry!(0x0082_2f70, has_value_effect(Ptr<MagicTarget>, u32) -> bool),
        entry!(0x0082_3c40, update_target(Ptr<MagicTarget>, f32)),
        entry!(0x0082_4080, has_flag_200(u32) -> bool),
        entry!(0x0082_40a0, mark_removed(u32, bool)),
        entry!(0x0082_40f0, is_marked_removed(u32) -> bool),
        entry!(0x0082_4290, queue_dispel(Ptr<MagicTarget>, u32, u32, u32)),
        entry!(0x0082_4370, dispel_queued_spells(Ptr<MagicTarget>)),
        entry!(0x0082_4400, dispel(Ptr<MagicTarget>, u32, u32, u32)),
        entry!(0x0082_4570, dispel_item(Ptr<MagicTarget>, u32, u32, u32)),
        entry!(0x0082_4630, dispel_type(Ptr<MagicTarget>, u32)),
        entry!(0x0082_4800, dispel_archetype(Ptr<MagicTarget>, u32, u32)),
        entry!(0x0082_48e0, dispel_source(Ptr<MagicTarget>, u32, bool)),
        entry!(0x0082_4970, dispel_all(Ptr<MagicTarget>)),
        entry!(0x0082_49d0, dispel_listed_types(Ptr<MagicTarget>, bool)),
        entry!(
            0x0082_4af0,
            reset_matching(Ptr<MagicTarget>, u32, u32, u32) -> bool
        ),
        entry!(
            0x0082_4c00,
            extend_matching(Ptr<MagicTarget>, u32, u32, u32) -> bool
        ),
        entry!(0x0082_4df0, displace_spell(Ptr<MagicTarget>, u32, u32)),
        entry!(0x0082_4e70, check_addiction(Ptr<MagicTarget>, u32) -> bool),
        entry!(0x0082_51c0, remove_effect(Ptr<MagicTarget>, u32, bool)),
        entry!(0x0082_54c0, target_form_id(Ptr<MagicTarget>) -> u32),
        entry!(0x0082_5550, target_by_form_id(u32) -> u32),
        entry!(
            0x0082_5610,
            withdrawal_runs(Ptr<MagicTarget>, u32, bool) -> bool
        ),
    ]
}
