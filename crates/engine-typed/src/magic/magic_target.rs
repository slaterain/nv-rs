//! `MagicTarget` (the Xbox PDB unit `fallout/magic/magictarget`, `magictarget.rs`), native: the part
//! of the base of every object that spells can affect (an actor's is at `+0x94`) that updates its
//! active effects and removes the finished ones, dispels them by spell or by spell type, merges an
//! effect into one the target already has, and rolls for addiction.
//!
//! Each function walks the target's list of active effects (a `BSSimpleList<ActiveEffect *>`, which
//! the target's slot `+8` answers).
//!
//! Floats: the sums and the addiction chance are computed at the running thread's precision
//! (engine-core's x87 helpers) and stored as a float where the exe stores one.

use super::alchemy_item::{self, AlchemyItem};
use super::{effect_item_list, FAMILY};
use crate::dispatch::layout::{ListNode, ListNodeImage};
use crate::{
    ai, ai_queries, animation, dispatch, extra_data, forms, game_update, image, interface,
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
}

/// The target's slots: its stats object, its list of active effects, whether it is an actor, and
/// `EffectRemoved(effect)`.
const SLOT_STATS_OBJECT: u32 = 0x04;
const SLOT_EFFECT_LIST: u32 = 0x08;
const SLOT_IS_ACTOR: u32 = 0x0c;
const SLOT_EFFECT_REMOVED: u32 = 0x18;
/// An active effect's deleting destructor (flags).
const SLOT_EFFECT_DELETE: u32 = 0x00;
/// A magic item's spell type.
const SLOT_SPELL_TYPE: u32 = 0x18;
/// An actor's slots: whether an addiction is counted and shown, and the one that takes a spell off it.
const SLOT_ACTOR_SHOWS_ADDICTION: u32 = 0x360;
const SLOT_ACTOR_REMOVE_SPELL: u32 = 0x3e4;
/// The magic caster's cast (item, word), and the slot of the player's base at `+0xa4` asked with
/// [`WITHDRAWAL_VALUE`].
const SLOT_CASTER_CAST: u32 = 0x04;
const SLOT_PLAYER_VALUE: u32 = 0x08;
const WITHDRAWAL_VALUE: u32 = 0x48;

/// The spell types: 1 (an actor's own spells), 5 (poison too) and 7 (an alchemy item).
const TYPE_ACTOR_SPELL: u32 = 1;
const TYPE_POISON: u32 = 5;
const TYPE_ALCHEMY: u32 = 7;
/// The word at `+0xa0` of the alchemy items whose effects all extend each other.
const EXTENDS_ANY: u32 = 0xd;
/// The effect setting flag (2) of the effects [`update_target`] may leave alone once started.
const SETTING_FLAG_2: u32 = 2;

/// An actor's magic caster and magic target, and the player's base with [`SLOT_PLAYER_VALUE`].
const ACTOR_CASTER: u32 = 0x88;
const ACTOR_TARGET: u32 = 0x94;
const PLAYER_VALUES: u32 = 0xa4;
/// A magic item's effect list, an alchemy item's magic item and effect list, and a spell item's magic
/// item (which the actor's spell lists reach too).
const MAGIC_ITEM_LIST: u32 = 0x0c;
const ALCHEMY_MAGIC_ITEM: u32 = 0x30;
const ALCHEMY_LIST: u32 = 0x3c;
const SPELL_MAGIC_ITEM: u32 = 0x18;

/// An active effect (thiscall): its active byte (`+0x10`), started byte (`+0x11`), target (`+0x24`)
/// and source (`+0x3c`).
const EFFECT_IS_ACTIVE: u32 = 0x0083_3c20;
const EFFECT_HAS_STARTED: u32 = 0x0082_4060;
const EFFECT_TARGET: u32 = 0x0059_bb30;
const EFFECT_SOURCE: u32 = 0x0063_9b40;
/// An active effect's flags (`+0x18`, thiscall): bit 0x200, the mark for removal stored (a byte) and
/// asked.
const EFFECT_FLAG_200: u32 = 0x0082_4080;
const EFFECT_MARK_REMOVED: u32 = 0x0082_40a0;
const EFFECT_IS_MARKED_REMOVED: u32 = 0x0082_40f0;
/// `ActiveEffect::Dispel(now)`, its update (seconds) and the store of its elapsed seconds (all
/// thiscall), and whether a spell type is 1, 4 or 10 (cdecl).
const EFFECT_DISPEL: u32 = 0x0080_4210;
const EFFECT_UPDATE: u32 = 0x0080_4560;
const EFFECT_SET_ELAPSED: u32 = 0x004f_5d90;
const TYPE_IS_LASTING: u32 = 0x0080_4b30;
/// Thiscall: whether an effect item differs from another, and an effect setting's flag of a mask.
const ITEM_DIFFERS: u32 = 0x0040_42a0;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
/// `MagicTarget` (thiscall), the functions that stay translated: `GetTargetAsActor`,
/// `IsSpellTarget(spell, inactive too)`, `IsLastEffect(spell, effect)`, the queueing of a dispel
/// (spell, caster, effect), `DispelQueuedSpells`, `Dispel(item, spell, caster)`, the displacement of
/// a spell's effects (displacing spell, spell), the update of the displaced effects, and whether a
/// withdrawal runs (spell, inactive too).
const TARGET_AS_ACTOR: u32 = 0x0082_2b40;
const IS_SPELL_TARGET: u32 = 0x0082_2b90;
const IS_LAST_EFFECT: u32 = 0x0082_2c30;
const QUEUE_DISPEL: u32 = 0x0082_4290;
const DISPEL_QUEUED_SPELLS: u32 = 0x0082_4370;
const DISPEL_ITEM: u32 = 0x0082_4570;
const DISPLACE_SPELL: u32 = 0x0082_4df0;
const UPDATE_DISPLACED: u32 = 0x0082_55a0;
const WITHDRAWAL_RUNS: u32 = 0x0082_5610;
/// The removal of an item from a list (thiscall, the address of the item), and the address `+4`.
const LIST_REMOVE: u32 = 0x0090_5330;
const ADDRESS_PLUS_4: u32 = 0x0071_7e50;
/// The float at `+0xc4` (an alchemy item's addiction chance, `ST0`) and a magic item's name.
const ADDICTION_CHANCE: u32 = 0x0064_4a50;
const MAGIC_ITEM_NAME: u32 = 0x0040_8da0;
/// `__RTDynamicCast` and the descriptors of `MagicItem`, `AlchemyItem`, `TESObjectREFR`, `Actor`,
/// `TESForm` and `TESImageSpaceModifier`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_INFO_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_INFO_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_INFO_REFERENCE: u32 = 0x0118_41cc;
const TYPE_INFO_ACTOR: u32 = 0x0118_46d4;
const TYPE_INFO_FORM: u32 = 0x0118_3028;
const TYPE_INFO_IMAGE_SPACE_MODIFIER: u32 = 0x0118_62b8;
/// Cdecl: the format into a buffer (buffer, size, format, ...) and the HUD message (text, word, word,
/// sound, seconds, byte).
const BUFFER_FORMAT: u32 = 0x0040_6d00;
const SHOW_HUD_MESSAGE: u32 = 0x0070_52f0;
/// `BGSEntryPoint::HandleEntryPoint` (cdecl: entry point, actor, address of the float), the random
/// number (cdecl) and the count of a misc stat (cdecl).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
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

/// The player, and the setting object whose value says whether effects are deleted by task.
const PLAYER: u32 = 0x011d_ea3c;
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
/// The doubles `0.0` and `100.0`, and the float of the messages' seconds.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// The size of the message's buffer.
const MESSAGE_SIZE: u32 = 0x104;

/// The target's list of active effects (its first node).
fn effect_list(e: &mut Engine, this: Ptr<MagicTarget>) -> u32 {
    e.vcall(this.addr(), SLOT_EFFECT_LIST, &[]).u32()
}

/// Whether the walk of a list ends at `node`: no node, or an empty one (`008256d0`).
fn at_end(e: &mut Engine, node: u32) -> bool {
    node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The item of a list node (`006815c0`: the node is its item's slot).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The node after `node` (`00726070`), 0 at the end.
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// An active effect's spell (`+8`).
fn spell_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect))
}

/// An active effect's effect item (`+0xc`).
fn item_of(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect))
}

/// Whether an active effect is done (the byte at `+0x13`).
fn is_done(e: &mut Engine, effect: u32) -> bool {
    typed_call!(
        interface::FAMILY,
        0x0070_5cf0,
        interface::interface_cpp_p2::fn_00705cf0(e, effect)
    ) != 0
}

/// An active effect's duration (`+0x20`), as the x87 stack holds it.
fn duration_of(e: &mut Engine, effect: u32) -> f64 {
    let duration = typed_call!(
        process::FAMILY,
        0x007d_f1f0,
        process::levels::hour_last_processed(e, Ptr::new(effect))
    );
    x87_load32(duration.to_bits())
}

/// Whether an active effect is marked for removal.
fn is_marked_removed(e: &mut Engine, effect: u32) -> bool {
    e.call(EFFECT_IS_MARKED_REMOVED, &args![effect]).bool()
}

/// Whether an effect's caster (`+0x28`) is `caster`; a null `caster` takes any.
fn from_caster(e: &mut Engine, effect: u32, caster: u32) -> bool {
    caster == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, effect)) == caster
}

/// Whether the effect items of `existing` and `effect` are alike (`004042a0` says they do not
/// differ); a null `effect` is like any.
fn alike(e: &mut Engine, existing: u32, effect: u32) -> bool {
    if effect == 0 {
        return true;
    }
    let item = item_of(e, effect);
    let existing_item = item_of(e, existing);
    !e.call(ITEM_DIFFERS, &args![existing_item, item]).bool()
}

/// A magic item's spell type.
fn spell_type(e: &mut Engine, spell: u32) -> u32 {
    e.vcall(spell, SLOT_SPELL_TYPE, &[]).u32()
}

/// `object` as a `to` (`__RTDynamicCast` from a `from`), 0 when it is none.
fn cast(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

/// A magic item as an alchemy item, 0 when it is none.
fn as_alchemy_item(e: &mut Engine, spell: u32) -> u32 {
    cast(e, spell, TYPE_INFO_MAGIC_ITEM, TYPE_INFO_ALCHEMY_ITEM)
}

/// Whether the word at `+0xa0` of an alchemy item is [`EXTENDS_ANY`].
fn extends_any(e: &mut Engine, alchemy: u32) -> bool {
    next_node(e, alchemy.wrapping_add(0x9c)) == EXTENDS_ANY
}

/// A base of an object (`object + offset`); a null object stays null.
fn base_of(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object.wrapping_add(offset)
    }
}

/// An alchemy item's withdrawal effect ([`alchemy_item::addiction_item`]).
fn withdrawal_of(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0040_30b0,
        alchemy_item::addiction_item(e, Ptr::<AlchemyItem>::new(item))
    )
}

/// The usage monitor effect of an effect list ([`effect_item_list::usage_monitor_effect`]).
fn usage_monitor(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0040_6200,
        effect_item_list::usage_monitor_effect(e, Ptr::new(list))
    )
}

/// Formats the text of `setting` with the name of `spell` into `buffer`.
fn format_message(e: &mut Engine, buffer: Ptr, setting: u32, spell: u32) {
    let name = e.call(MAGIC_ITEM_NAME, &args![spell]).u32();
    let format = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    );
    e.call(BUFFER_FORMAT, &args![buffer, MESSAGE_SIZE, format, name]);
}

/// Shows the HUD message in `buffer` with its sound; `kind` is the message's second word.
fn show_message(e: &mut Engine, buffer: Ptr, kind: u32, sound: u32) {
    let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
    e.call(
        SHOW_HUD_MESSAGE,
        &args![buffer, kind, 0u32, sound, seconds, 0u32],
    );
}

// Typed from 00822eb0
/// `MagicTarget::GetUsageMonitorEffectMagnitude` (Xbox PDB): the sum of the magnitudes of the target's
/// effects of `spell`'s usage monitor effect. 0 for a null spell, one without such an effect, or one
/// that is not on the target (`IsSpellTarget`, inactive effects too).
pub fn usage_monitor_magnitude(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32) -> f32 {
    let monitor = if spell == 0 {
        0
    } else {
        usage_monitor(e, spell.wrapping_add(MAGIC_ITEM_LIST))
    };
    if monitor == 0 || !e.call(IS_SPELL_TARGET, &args![this, spell, true]).bool() {
        return 0.0;
    }
    let mut total = 0.0f32.to_bits();
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let effect = node_item(e, node);
        if effect != 0 && item_of(e, effect) == monitor {
            let magnitude = typed_call!(
                animation::FAMILY,
                0x0049_5460,
                animation::transform::scale_of(e, Ptr::new(effect))
            );
            total = x87_store32(x87_add(x87_load32(magnitude.to_bits()), x87_m32(total)));
        }
        node = next_node(e, node);
    }
    f32::from_bits(x87_quiet_bits(total))
}

/// Whether [`update_target`] updates an effect that is not marked for removal: not when its spell type
/// is 1, 4 or 10, its setting has flag 2 and it has started, unless its flag 0x80 is set or it has a
/// displacement spell (`+0x44`).
fn needs_update(e: &mut Engine, effect: u32) -> bool {
    let kind = typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, effect)
    );
    if !e.call(TYPE_IS_LASTING, &args![kind]).bool() {
        return true;
    }
    let setting = typed_call!(
        interface::FAMILY,
        0x007d_f1d0,
        interface::stats_menu::fn_007df1d0(e, Ptr::new(effect))
    );
    if !e
        .call(SETTING_HAS_FLAG, &args![setting, SETTING_FLAG_2])
        .bool()
        || !e.call(EFFECT_HAS_STARTED, &args![effect]).bool()
    {
        return true;
    }
    typed_call!(
        interface::FAMILY,
        0x007d_f210,
        interface::stats_menu::fn_007df210(e, Ptr::new(effect))
    ) != 0
        || typed_call!(
            ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(effect))
        ) != 0
}

// Typed from 00823c40
/// `MagicTarget::UpdateTarget` (Xbox PDB): updates each active effect by `seconds` and removes those
/// marked for removal. Nothing for an actor without a process (`+0x68`). `bUpdating` is set during the
/// walk, so that dispels wait; they run at the end (`DispelQueuedSpells`).
///
/// An effect not marked yet is updated when it [`needs_update`], and marked once it is done; an active
/// one without flag 0x200 that was the player's last of an alchemy item tells them
/// ([`show_wear_off`]). A marked effect is removed ([`remove_effect`]): the list's first node then
/// holds the next effect, so the walk looks at it again.
pub fn update_target(e: &mut Engine, this: Ptr<MagicTarget>, seconds: f32) {
    let first = effect_list(e, this);
    if e.vcall(this.addr(), SLOT_IS_ACTOR, &[]).bool() {
        e.vcall(this.addr(), SLOT_STATS_OBJECT, &[]);
        let actor = base_of(this.addr(), ACTOR_TARGET.wrapping_neg());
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
            if !is_marked_removed(e, effect) {
                if needs_update(e, effect) {
                    e.call(
                        EFFECT_UPDATE,
                        &args![effect, x87_quiet_bits(seconds.to_bits())],
                    );
                }
                if is_done(e, effect) {
                    finish_effect(e, effect);
                }
            }
            if is_marked_removed(e, effect) {
                if node == first {
                    next = node;
                }
                typed_call!(FAMILY, 0x0082_51c0, remove_effect(e, this, effect, true));
            }
        }
        node = next;
    }
    e.set(this, MagicTarget::updating, 0);
    e.call(DISPEL_QUEUED_SPELLS, &args![this]);
}

/// Marks a done effect for removal, and shows the wear-off message when it was the player's last of an
/// alchemy item.
fn finish_effect(e: &mut Engine, effect: u32) {
    let spell = spell_of(e, effect);
    let target = e.call(EFFECT_TARGET, &args![effect]).u32();
    e.call(EFFECT_MARK_REMOVED, &args![effect, true]);
    if e.call(EFFECT_IS_ACTIVE, &args![effect]).bool()
        && !e.call(EFFECT_FLAG_200, &args![effect]).bool()
        && target == base_of(e.mem.u32(PLAYER), ACTOR_TARGET)
        && spell_type(e, spell) == TYPE_ALCHEMY
        && e.call(IS_LAST_EFFECT, &args![target, spell, effect]).bool()
    {
        show_wear_off(e, target, spell);
    }
}

/// The message that `spell` wore off, with its sound: another text while a withdrawal of it runs, and
/// nothing then when the player's value 0x48 is not 0. An alchemy item with a withdrawal effect also
/// triggers the image space modifier of the default object 0x14.
fn show_wear_off(e: &mut Engine, target: u32, spell: u32) {
    e.with_stack(MESSAGE_SIZE, |e, buffer| {
        let mut message = WEAR_OFF_MESSAGE;
        if e.call(WITHDRAWAL_RUNS, &args![target, spell, true]).bool() {
            let values = e.mem.u32(PLAYER).wrapping_add(PLAYER_VALUES);
            if e.vcall(values, SLOT_PLAYER_VALUE, &args![WITHDRAWAL_VALUE])
                .u32()
                != 0
            {
                return;
            }
            message = WEAR_OFF_WITHDRAWAL_MESSAGE;
        }
        format_message(e, buffer, message, spell);
        show_message(e, buffer, 0, WEAR_OFF_SOUND);
        let alchemy = as_alchemy_item(e, spell);
        if alchemy == 0 || withdrawal_of(e, alchemy) == 0 {
            return;
        }
        let form = e.call(DEFAULT_OBJECT, &args![WEAR_OFF_MODIFIER]).u32();
        let modifier = cast(e, form, TYPE_INFO_FORM, TYPE_INFO_IMAGE_SPACE_MODIFIER);
        if modifier != 0 {
            e.call(
                MODIFIER_TRIGGER_IF_NOT_ACTIVE,
                &args![modifier, 1.0f32, 0u32],
            );
        }
    });
}

// Typed from 00824400
/// `MagicTarget::Dispel` (Xbox PDB): dispels the effects of `spell` (from `caster`, unless it is null)
/// that are not done. With an `effect`, only the first one of the same source (`+0x3c`) whose effect
/// item is [`alike`]. While the target updates, each dispel is queued instead.
pub fn dispel(e: &mut Engine, this: Ptr<MagicTarget>, spell: u32, caster: u32, effect: u32) {
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let existing = node_item(e, node);
        node = next_node(e, node);
        if existing == 0
            || is_done(e, existing)
            || spell_of(e, existing) != spell
            || !from_caster(e, existing, caster)
            || !same_source(e, effect, existing)
            || !alike(e, existing, effect)
        {
            continue;
        }
        if e.get(this, MagicTarget::updating) != 0 {
            e.call(QUEUE_DISPEL, &args![this, spell, caster, existing]);
        } else {
            e.call(EFFECT_DISPEL, &args![existing, true]);
        }
        if effect != 0 {
            return;
        }
    }
}

/// Whether `effect` and `existing` have the same source; a null `effect` takes any.
fn same_source(e: &mut Engine, effect: u32, existing: u32) -> bool {
    effect == 0
        || e.call(EFFECT_SOURCE, &args![effect]).u32()
            == e.call(EFFECT_SOURCE, &args![existing]).u32()
}

// Typed from 00824630
/// Dispels by spell type (no Xbox PDB name; the cure effect's). Type 1 takes the spells of that type
/// off the actor ([`remove_actor_spells`]). Any other type dispels, without an update, the effects not
/// done whose spell has it; type 5 also those of an alchemy item that can be poison.
pub fn dispel_type(e: &mut Engine, this: Ptr<MagicTarget>, kind: u32) {
    if kind == TYPE_ACTOR_SPELL {
        remove_actor_spells(e, this);
        return;
    }
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let effect = node_item(e, node);
        node = next_node(e, node);
        if effect == 0 || is_done(e, effect) {
            continue;
        }
        let spell = spell_of(e, effect);
        let alchemy = as_alchemy_item(e, spell);
        let poison = alchemy != 0
            && typed_call!(
                FAMILY,
                0x0040_5da0,
                effect_item_list::can_be_poison(e, Ptr::new(alchemy.wrapping_add(ALCHEMY_LIST)))
            );
        let spell = spell_of(e, effect);
        if spell_type(e, spell) == kind || (poison && kind == TYPE_POISON) {
            e.call(EFFECT_DISPEL, &args![effect, false]);
        }
    }
}

/// Takes the first spell of type 1 off the target's actor (its slot 0x3e4) until its base form's
/// spell list (`+0x7c`) has none. Nothing when the target's stats object is no actor.
fn remove_actor_spells(e: &mut Engine, this: Ptr<MagicTarget>) {
    let stats = e.vcall(this.addr(), SLOT_STATS_OBJECT, &[]).u32();
    let actor = cast(e, stats, TYPE_INFO_REFERENCE, TYPE_INFO_ACTOR);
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
        .call(ADDRESS_PLUS_4, &args![base.wrapping_add(0x7c)])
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

// Typed from 00824af0
/// Starts over the first effect of `spell` (from `caster`, unless it is null) that is not done and
/// whose effect item is [`alike`] `effect`'s: its elapsed seconds become 0. Answers whether there was
/// one. No Xbox PDB name.
pub fn reset_matching(
    e: &mut Engine,
    this: Ptr<MagicTarget>,
    spell: u32,
    caster: u32,
    effect: u32,
) -> bool {
    let mut node = effect_list(e, this);
    while !at_end(e, node) {
        let existing = node_item(e, node);
        node = next_node(e, node);
        if existing != 0
            && !is_done(e, existing)
            && spell_of(e, existing) == spell
            && from_caster(e, existing, caster)
            && alike(e, existing, effect)
        {
            e.call(EFFECT_SET_ELAPSED, &args![existing, 0.0f32]);
            return true;
        }
    }
    false
}

// Typed from 00824c00
/// Adds the duration of `effect` to that of the first effect of `spell` (from `caster`, unless it is
/// null) that is not done and whose effect item is [`alike`]. For an alchemy item whose word at
/// `+0xa0` is 0xd an effect of any spell will do. Answers whether there was one. No Xbox PDB name.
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
    while !at_end(e, node) {
        let existing = node_item(e, node);
        node = next_node(e, node);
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
            let total = x87_quiet_bits(x87_store32(x87_add(added, duration)));
            typed_call!(
                dispatch::FAMILY,
                0x0069_3d50,
                dispatch::refs::set_hour(e, Ptr::new(existing), f32::from_bits(total))
            );
            return true;
        }
    }
    false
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
/// alchemy item `item`, and makes it so ([`addict`]). False without an item, a withdrawal effect or a
/// chance (`+0xc4`) other than 0.
///
/// An item with a usage monitor effect takes its chance from the usage instead
/// ([`usage_monitor_magnitude`]): the part above the setting at `011d1878`, divided by 100, and no
/// addiction up to it. The entry point 0x17 changes the chance; a random number of 0 to 99 that is not
/// below 100 times it updates the displaced effects (`008255a0`) and answers false.
pub fn check_addiction(e: &mut Engine, this: Ptr<MagicTarget>, item: u32) -> bool {
    if item == 0 {
        return false;
    }
    let chance = e.call(ADDICTION_CHANCE, &args![item]).f32();
    let chance = x87_quiet_bits(chance.to_bits());
    if withdrawal_of(e, item) == 0 || x87_load32(chance) == e.mem.f64(ZERO_DOUBLE) {
        return false;
    }
    let actor = e.call(TARGET_AS_ACTOR, &args![this]).u32();
    if actor == 0 {
        return false;
    }
    let monitor = usage_monitor(e, item.wrapping_add(ALCHEMY_LIST));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), chance);
        if monitor != 0 {
            let spell = item.wrapping_add(ALCHEMY_MAGIC_ITEM);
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

/// The addiction itself: the usage monitor's effects are dispelled, the withdrawal effect is cast by
/// the actor's magic caster, and `item` displaces it (`00824df0`). When the actor's slot
/// 0x360 says yes and no withdrawal of `item` ran before, the addiction is counted (misc stat 10) and shown:
/// the HUD message with its sound and the image space modifier 0x19482. True only then.
fn addict(e: &mut Engine, this: Ptr<MagicTarget>, item: u32, actor: u32, monitor: u32) -> bool {
    let spell = item.wrapping_add(ALCHEMY_MAGIC_ITEM);
    let is_new = e.vcall(actor, SLOT_ACTOR_SHOWS_ADDICTION, &[]).bool()
        && !e
            .call(
                WITHDRAWAL_RUNS,
                &args![actor.wrapping_add(ACTOR_TARGET), spell, true],
            )
            .bool();
    if monitor != 0 {
        e.call(DISPEL_ITEM, &args![this, monitor, spell, 0u32]);
    }
    let withdrawal = withdrawal_of(e, item);
    e.vcall(
        actor.wrapping_add(ACTOR_CASTER),
        SLOT_CASTER_CAST,
        &args![withdrawal, 0u32],
    );
    let withdrawal = withdrawal_of(e, item);
    e.call(
        DISPLACE_SPELL,
        &args![this, spell, base_of(withdrawal, SPELL_MAGIC_ITEM)],
    );
    if !is_new {
        return false;
    }
    e.call(COUNT_MISC_STAT, &args![STAT_ADDICTIONS]);
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, ADDICTED_MODIFIER_ID)
    );
    let modifier = cast(e, form, TYPE_INFO_FORM, TYPE_INFO_IMAGE_SPACE_MODIFIER);
    e.with_stack(MESSAGE_SIZE, |e, buffer| {
        format_message(e, buffer, ADDICTED_MESSAGE, spell);
        show_message(e, buffer, 1, ADDICTED_SOUND);
    });
    e.call(MODIFIER_TRIGGER, &args![modifier, 1.0f32, 0u32]);
    true
}

// Typed from 008251c0
/// `MagicTarget::RemoveEffect` (Xbox PDB): without `now`, only marks the effect for removal. With it,
/// takes the effect off the list, tells the target (`EffectRemoved`) and deletes the effect: by a task
/// (`TaskQueueInterface::QueueDeleteActiveEffect`) when the setting at `011c3ea4` is above 1 and the
/// byte at `011dfa19` is set, else at once.
pub fn remove_effect(e: &mut Engine, this: Ptr<MagicTarget>, effect: u32, now: bool) {
    if !now {
        e.call(EFFECT_MARK_REMOVED, &args![effect, true]);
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

/// This file's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0082_2eb0,
            usage_monitor_magnitude(Ptr<MagicTarget>, u32) -> f32
        ),
        entry!(0x0082_3c40, update_target(Ptr<MagicTarget>, f32)),
        entry!(0x0082_4400, dispel(Ptr<MagicTarget>, u32, u32, u32)),
        entry!(0x0082_4630, dispel_type(Ptr<MagicTarget>, u32)),
        entry!(
            0x0082_4af0,
            reset_matching(Ptr<MagicTarget>, u32, u32, u32) -> bool
        ),
        entry!(
            0x0082_4c00,
            extend_matching(Ptr<MagicTarget>, u32, u32, u32) -> bool
        ),
        entry!(0x0082_4e70, check_addiction(Ptr<MagicTarget>, u32) -> bool),
        entry!(0x0082_51c0, remove_effect(Ptr<MagicTarget>, u32, bool)),
    ]
}
