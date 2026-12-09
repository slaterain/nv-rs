//! `EffectItemList` (the Xbox PDB unit `fallout shared/magic/effectitemlist`, `effectitemlist.rs`),
//! native: a magic item's effects, a `BSSimpleList<EffectItem *>` with its first node embedded, and
//! how many of them are hostile. Its constructor (and the `MagicItem` constructor that builds it),
//! the load of its effects and their conditions from a plugin's `EFID` and `CTDA` chunks, adding,
//! copying and deleting effects, the queries over them (hostile, poison, an effect of a range, of a
//! script or of a setting's flag, the usage monitor effect, the costliest effect and its skill, the
//! total cost, an archetype's score), the effects by index, the text the menus show for the list
//! (`BuildMenuString`, with its three JIP LN NVSE seams), and the deleting destructors of the effect
//! item and of the stats menu's status data list.
//!
//! Floats: the cost and the score add floats, each step at the running thread's precision
//! (engine-core's x87 helpers) and stored as a float where the exe stores one; the menu text's
//! durations and scaled magnitudes the same, each to an integer through `_ftol2` (the CRT family's).

use super::{effect_setting_collection, enchantment_item, FAMILY};
use crate::dispatch::layout::{ListNode, ListNodeImage};
use crate::{crt, forms, image, interface, scene};
use engine_core::prelude::*;

image! {
    /// `EffectItemData` (Xbox PDB): an effect's magnitude, area, duration, range and actor value. The
    /// stats menu's status entries are one too.
    pub struct EffectItemData / EffectItemDataImage: 0x14 {
        0x00 magnitude: i32,
        0x04 area: i32,
        0x08 duration: i32,
        0x0c range: u32,
        0x10 actor_value: u32,
    }

    /// `EffectItem` (Xbox PDB): its data, its effect setting, its raw cost and its conditions (a
    /// `BSSimpleList` with its first node embedded).
    pub struct EffectItem / EffectItemImage: 0x24 {
        0x00 data: Inline<EffectItemData> = EffectItemDataImage,
        0x14 setting: u32,
        0x18 raw_cost: f32,
        0x1c conditions: Inline<ListNode> = ListNodeImage,
    }

    /// `EffectItemList` (Xbox PDB): the vtable, the list of effect items with its first node
    /// embedded, and `iHostileCount`.
    pub struct EffectItemList / EffectItemListImage: 0x10 {
        0x00 vtable: u32,
        0x04 effects: Inline<ListNode> = ListNodeImage,
        0x0c hostile_count: i32,
    }
}

/// `EffectItemList`'s vtable, and the `MagicItem` vtables its constructor stores at `+0` and at the
/// list (`+0xc`).
const EFFECT_ITEM_LIST_VTABLE: u32 = 0x0101_2508;
const MAGIC_ITEM_VTABLE: u32 = 0x0101_1d0c;
const MAGIC_ITEM_LIST_VTABLE: u32 = 0x0101_1cf4;
/// The effect setting flag (`0x400000`) whose effects the list's queries leave out.
const LEFT_OUT_FLAG: u32 = 0x0040_0000;
/// The effect setting flag (`0x2000`) of the effects `BuildMenuString` writes by name.
const NAMED_FLAG: u32 = 0x2000;
/// The actor value flag (`0x200`) that negates a status entry's magnitude.
const NEGATED_VALUE_FLAG: u32 = 0x200;
/// The actor values `BuildMenuString` treats apart: 0x10 (the entry point 0xc after a scaling) and
/// 0x36 (radiation: no food scaling, the radiation resistance and the entry point 0x2c).
const VALUE_ENTRY_POINT: u32 = 0x10;
const VALUE_RADIATION: u32 = 0x36;
const ENTRY_POINT_SCALED: u32 = 0xc;
const ENTRY_POINT_RADIATION: u32 = 0x2c;
/// `GetCostliestEffect`'s range that takes any range.
const ANY_RANGE: u32 = 3;
/// `GetEffectScore`'s actor value that takes any actor value.
pub(super) const ANY_ACTOR_VALUE: u32 = 0x4d;
/// The setting flag (4) that makes an effect's score count against the total.
pub(super) const DETRIMENTAL_FLAG: u32 = 4;
/// The archetype flags `004064b0` asks of the `00403c80` table.
const ARCHETYPE_FLAGS: u32 = 0x7c;
/// The size of an effect item.
const EFFECT_ITEM_SIZE: u32 = 0x24;
/// The size of `BuildMenuString`'s line buffer as its formatting calls give it.
const LINE_SIZE: u32 = 0x80;

/// The list's constructor (`BSSimpleList`, thiscall), its append (thiscall, the address of the
/// item) and the removal of its first node (thiscall).
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_REMOVE_FIRST: u32 = 0x0063_f7b0;
/// Thiscall on a list: the number of its nodes holding an item.
const LIST_COUNT: u32 = 0x005a_e380;
/// The `MagicItem` base constructor (thiscall).
const MAGIC_ITEM_BASE_CONSTRUCT: u32 = 0x0040_2d00;
/// The effect item's destructor body (thiscall).
const EFFECT_ITEM_DESTRUCT: u32 = 0x0040_3d50;
/// The allocator and `operator delete` (cdecl).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `EffectItem` (thiscall): `IsUsageMonitorEffect`, `IsHostile`, `GetArea`, `GetAssociatedSkill`,
/// `GetDuration`, `GetMagnitude`, `GetCost(actor)` (`ST0`), `GetEffectName(string)`,
/// `Load(file, name)`, whether it differs from another, the word `HasScript` compares, the
/// constructor (`setting`) and the copy constructor (`source`).
pub(super) const ITEM_IS_USAGE_MONITOR: u32 = 0x0040_4730;
pub(super) const ITEM_IS_HOSTILE: u32 = 0x0040_4710;
const ITEM_GET_AREA: u32 = 0x0040_4420;
const ITEM_GET_ASSOCIATED_SKILL: u32 = 0x0040_4650;
pub(super) const ITEM_GET_DURATION: u32 = 0x0040_44d0;
pub(super) const ITEM_GET_MAGNITUDE: u32 = 0x0040_4390;
const ITEM_GET_COST: u32 = 0x0040_3f80;
pub(super) const ITEM_GET_EFFECT_NAME: u32 = 0x0040_4670;
const ITEM_LOAD: u32 = 0x0040_4120;
pub(super) const ITEM_DIFFERS: u32 = 0x0040_42a0;
const ITEM_SCRIPT_WORD: u32 = 0x0040_45e0;
const ITEM_CONSTRUCT: u32 = 0x0040_3b30;
const ITEM_COPY: u32 = 0x0040_3ca0;
/// `TESCondition::IsTrue_ov2` (thiscall: object, word, address of a result byte, word): `AL`.
const CONDITION_IS_TRUE: u32 = 0x0068_0c60;
/// An effect setting (thiscall): a flag of a mask (`AL`), its name into a string, whether it has an
/// actor value, the actor value (`+0x9c`) and the archetype (`+0x98`).
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const SETTING_NAME: u32 = 0x0040_46b0;
pub(super) const SETTING_HAS_ACTOR_VALUE: u32 = 0x0040_3c60;
const SETTING_ACTOR_VALUE: u32 = 0x0058_6150;
pub(super) const SETTING_ARCHETYPE: u32 = 0x0081_0fd0;
/// Cdecl (archetype, mask): whether the archetype's row has a flag of the mask.
const ARCHETYPE_HAS_FLAG: u32 = 0x0040_3c80;
/// Cdecl (float): the effect cost's rounding (`ST0`).
const COST_ROUND: u32 = 0x0040_4040;
/// Cdecl (text, ...): the warning print.
const PRINT_WARNING: u32 = 0x005b_5e40;
/// `TESFile` (thiscall): the current chunk's tag, its data (into a buffer) and the next chunk.
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// `__RTDynamicCast` and the descriptors of `TESForm` and `EffectSetting`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_EFFECT_SETTING: u32 = 0x0118_37c4;
/// The 8-byte string's destructor (thiscall).
pub(super) const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// Cdecl (buffer, size, format, ...): formats.
pub(super) const BUFFER_FORMAT: u32 = 0x0040_6d00;
/// The actor value infos, a pointer per actor value (`011d61c8`), and an info's flag word.
const ACTOR_VALUE_INFOS: u32 = 0x011d_61c8;
const ACTOR_VALUE_INFO_FLAGS: u32 = 0x44;
/// `EffectItem::Save` (Xbox PDB, `thiscall`).
const EFFECT_ITEM_SAVE: u32 = 0x0040_40b0;
/// The player (thiscall): the medicine and the food multipliers and the radiation resistance
/// (`ST0`).
const PLAYER_MEDICINE_MULT: u32 = 0x008b_ebb0;
const PLAYER_FOOD_MULT: u32 = 0x008b_ec80;
const PLAYER_RADIATION_RESISTANCE_MULT: u32 = 0x008c_4330;
/// `BGSEntryPoint::HandleEntryPoint` (cdecl: entry point, actor, address of the float).
pub(super) const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// `ActorValue::GetActorValueAbbreviation` (cdecl).
const ACTOR_VALUE_ABBREVIATION: u32 = 0x0066_eb00;
/// The player, and the effect item `Load` made last (its conditions follow it).
pub(super) const PLAYER: u32 = 0x011d_ea3c;
const CURRENT_EFFECT_ITEM: u32 = 0x011c_33d4;
/// `"{unknown}"`, the warnings and the menu text's pieces (`"\n"`, `", "`, `"%s %+i"`,
/// `"%s %+i(%d%c)"`, `"%s %+i(%.1f%c)"`).
const UNKNOWN_TEXT: u32 = 0x0101_20d8;
const NO_EFFECT_ITEM_TEXT: u32 = 0x0101_2520;
const NO_EFFECT_SETTING_TEXT: u32 = 0x0101_2578;
const LOAD_FAILED_TEXT: u32 = 0x0101_25c0;
const NOT_IN_LIST_TEXT: u32 = 0x0101_2658;
const NO_ITEM_AT_INDEX_TEXT: u32 = 0x0101_26c8;
const NEWLINE_TEXT: u32 = 0x0101_2648;
const COMMA_TEXT: u32 = 0x0101_2630;
const VALUE_FORMAT: u32 = 0x0101_2608;
const VALUE_WHOLE_DURATION_FORMAT: u32 = 0x0101_2610;
const VALUE_DURATION_FORMAT: u32 = 0x0101_2620;
/// The doubles `0.0`, `3600.0` and `60.0`.
pub(super) const ZERO_DOUBLE: u32 = 0x0101_2060;
const HOUR_DOUBLE: u32 = 0x0101_2640;
const MINUTE_DOUBLE: u32 = 0x0101_2638;
/// The chunk tags `Load` reads: `"CTDA"` (a condition) and `"EFID"` (an effect).
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_EFID: u32 = 0x4449_4645;

/// Whether an embedded list is empty (`008256d0`: both its words zero).
pub(super) fn list_is_empty(e: &mut Engine, list: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
}

/// The item of a list node (`006815c0`: the node is its item's slot).
pub(super) fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The node after `node` (`00726070`), 0 at the end.
pub(super) fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The item of the walk's cursor: the cursor is the address 4 before its node, the list itself
/// for the embedded node.
fn cursor_item(e: &mut Engine, cursor: u32) -> u32 {
    node_item(e, cursor.wrapping_add(4))
}

/// The cursor after `cursor`: its node's next, back by 4, or 0 at the end.
fn next_cursor(e: &mut Engine, cursor: u32) -> u32 {
    let next = next_node(e, cursor.wrapping_add(4));
    if next == 0 {
        0
    } else {
        next.wrapping_sub(4)
    }
}

/// An effect item's range (`0084e3a0`: the word at `+0xc`).
pub(super) fn item_range(e: &mut Engine, item: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
}

/// An effect item's setting (`00825c00`: the word at `+0x14`).
pub(super) fn item_setting(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(item))
    )
}

/// Whether an effect item's setting has [`LEFT_OUT_FLAG`] ([`item_setting_flagged`]).
fn left_out(e: &mut Engine, item: u32) -> bool {
    typed_call!(FAMILY, 0x0040_5e40, item_setting_flagged(e, Ptr::new(item)))
}

/// The characters of a string (`00559450`: its word at +0).
pub(super) fn characters(e: &mut Engine, string: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string))
}

/// `_ftol2` of `ST0` (the CRT family's): its `EAX`.
fn ftol2(e: &mut Engine, value: f64) -> i32 {
    crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, value)
    )) as i32
}

/// The effect item deleted through [`delete_effect_item`] with 1.
fn delete_item(e: &mut Engine, item: u32) {
    typed_call!(
        FAMILY,
        0x0040_59d0,
        delete_effect_item(e, Ptr::new(item), 1)
    );
}

/// The hostile count plus one (wrapping).
fn count_hostile(e: &mut Engine, this: Ptr<EffectItemList>) {
    let count = e.get(this, EffectItemList::hostile_count);
    e.set(this, EffectItemList::hostile_count, count.wrapping_add(1));
}

// Typed from 00402c90
/// The `MagicItem` constructor (the engine map calls it `EffectItemList::EffectItemList`): the base
/// (`00402d00`), the effect item list at `+0xc` ([`new`]), then the vtables `01011d0c` at `+0` and
/// `01011cf4` at `+0xc`. Answers `this`.
pub fn magic_item_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MAGIC_ITEM_BASE_CONSTRUCT, &args![this]);
    let list = this.addr().wrapping_add(0xc);
    typed_call!(FAMILY, 0x0040_56a0, new(e, Ptr::new(list)));
    e.mem.set_u32(this.addr(), MAGIC_ITEM_VTABLE);
    e.mem.set_u32(list, MAGIC_ITEM_LIST_VTABLE);
    this
}

// Typed from 004056a0
/// The `EffectItemList` constructor: the list (`+4`, `0096a2d0`), the vtable, a hostile count of 0.
/// Answers `this`.
pub fn new(e: &mut Engine, this: Ptr<EffectItemList>) -> Ptr<EffectItemList> {
    e.call(LIST_CONSTRUCT, &args![this.at(EffectItemList::effects)]);
    e.set(this, EffectItemList::vtable, EFFECT_ITEM_LIST_VTABLE);
    e.set(this, EffectItemList::hostile_count, 0);
    this
}

/// A name for the warnings: `name`, or `"{unknown}"` when it is null.
fn name_or_unknown(name: u32) -> u32 {
    if name == 0 {
        UNKNOWN_TEXT
    } else {
        name
    }
}

// Typed from 00405760
/// `EffectItemList::Load` (Xbox PDB): reads the current chunk of `file`. A `"CTDA"` chunk loads into
/// the effect item read last (`011c33d4`, `EffectItem::Load`), counted hostile when it is, or warns
/// without one. An `"EFID"` chunk reads the setting's form id, adds the file's compile index and looks
/// the form up (`__RTDynamicCast` to `EffectSetting`); without a setting it warns. Otherwise a new
/// effect item (0x24 bytes, `00403b30`, 0 when the allocation failed) is made for it, the file moves on
/// (`004726f0`), the setting's actor value is read when it has one, and the item loads: added on
/// success ([`add_effect`]); on failure the warning names the setting, the item is deleted
/// ([`delete_effect_item`] with 1) and 0 kept. The item (or 0) becomes the one read last. Any other
/// chunk does nothing.
pub fn load(e: &mut Engine, this: Ptr<EffectItemList>, file: u32, name: u32) {
    let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
    if chunk == CHUNK_CTDA {
        let current = e.mem.u32(CURRENT_EFFECT_ITEM);
        if current == 0 {
            e.call(
                PRINT_WARNING,
                &args![NO_EFFECT_ITEM_TEXT, name_or_unknown(name)],
            );
            return;
        }
        e.call(ITEM_LOAD, &args![current, file, name]);
        let current = e.mem.u32(CURRENT_EFFECT_ITEM);
        if e.call(ITEM_IS_HOSTILE, &args![current]).bool() {
            count_hostile(e, this);
        }
        return;
    }
    if chunk != CHUNK_EFID {
        return;
    }
    let (form_id, setting) = e.with_stack(4, |e, id| {
        e.call(FILE_GET_CHUNK_DATA, &args![file, id]);
        typed_call!(
            forms::FAMILY,
            0x0048_5d50,
            forms::tesform::add_compile_index(e, id.addr(), file)
        );
        let form_id = e.mem.u32(id.addr());
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, form_id)
        );
        let setting = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_EFFECT_SETTING, 0u32],
            )
            .u32();
        (form_id, setting)
    });
    if setting == 0 {
        e.call(
            PRINT_WARNING,
            &args![NO_EFFECT_SETTING_TEXT, form_id, name_or_unknown(name)],
        );
        return;
    }
    let block = e.call(ALLOCATE, &args![EFFECT_ITEM_SIZE]).u32();
    let mut item = if block == 0 {
        0
    } else {
        e.call(ITEM_CONSTRUCT, &args![block, setting]).u32()
    };
    e.call(FILE_NEXT_CHUNK, &args![file]);
    if e.call(SETTING_HAS_ACTOR_VALUE, &args![setting]).bool() {
        e.call(SETTING_ACTOR_VALUE, &args![setting]);
    }
    if e.call(ITEM_LOAD, &args![item, file, name]).bool() {
        typed_call!(FAMILY, 0x0040_5d20, add_effect(e, this, item));
    } else {
        let effect_name = name_or_unknown(name);
        e.with_stack(8, |e, text| {
            let string = e.call(SETTING_NAME, &args![setting, text]).u32();
            let setting_name = characters(e, string);
            e.call(
                PRINT_WARNING,
                &args![LOAD_FAILED_TEXT, setting_name, effect_name],
            );
            e.call(STRING_DESTRUCT, &args![text]);
        });
        if item != 0 {
            delete_item(e, item);
        }
        item = 0;
    }
    e.mem.set_u32(CURRENT_EFFECT_ITEM, item);
}

// Typed from 004059d0
/// The effect item's scalar deleting destructor: its destructor body (`00403d50`), then `this`
/// freed (`00401030`) when bit 0 of `flags` is set. Answers `this`.
pub fn delete_effect_item(e: &mut Engine, this: Ptr<EffectItem>, flags: u32) -> Ptr<EffectItem> {
    e.call(EFFECT_ITEM_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00405a00
/// Whether the list differs from `other` (`thiscall`, `RET 4`): true when their counts of effects
/// (`005ae380`, `other`'s first) differ; false for an empty list; otherwise both are walked side by
/// side, as long as this one has nodes, and the answer is true at the first pair of effects (both
/// non-null) that `004042a0` says differ, false at the end.
pub fn differs(e: &mut Engine, this: Ptr<EffectItemList>, other: u32) -> bool {
    let other_count = e.call(LIST_COUNT, &args![other.wrapping_add(4)]).u32();
    let count = e
        .call(LIST_COUNT, &args![this.at(EffectItemList::effects)])
        .u32();
    if other_count != count {
        return true;
    }
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut cursor = this.addr();
    let mut other_cursor = other;
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        let other_item = cursor_item(e, other_cursor);
        if item != 0 && other_item != 0 && e.call(ITEM_DIFFERS, &args![item, other_item]).bool() {
            return true;
        }
        cursor = next_cursor(e, cursor);
        other_cursor = next_cursor(e, other_cursor);
    }
    false
}

// Typed from 00405b10
/// Makes the list a copy of `source`'s (`thiscall`, `RET 4`): empties it ([`clear`]), then for each
/// effect of `source` allocates 0x24 bytes, copies the effect into them (`00403ca0`; 0 when the
/// allocation failed) and adds that ([`add_effect`]).
pub fn copy_from(e: &mut Engine, this: Ptr<EffectItemList>, source: u32) {
    typed_call!(FAMILY, 0x0040_6340, clear(e, this));
    let mut cursor = source;
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if item != 0 {
            let block = e.call(ALLOCATE, &args![EFFECT_ITEM_SIZE]).u32();
            let copy = if block == 0 {
                0
            } else {
                e.call(ITEM_COPY, &args![block, item]).u32()
            };
            typed_call!(FAMILY, 0x0040_5d20, add_effect(e, this, copy));
        }
        cursor = next_cursor(e, cursor);
    }
}

// Typed from 00405c00
/// `EffectItemList::GetEffectScore` (engine map; `thiscall`, `RET 0xc`, a float in `ST0`): the sum,
/// stored as a float at each step, of magnitude times duration (`EffectItem::GetMagnitude` and
/// `GetDuration`, a duration not above 0 counting as 1; an `IMUL`, stored as a float) over the effects
/// whose setting's archetype (`00810fd0`) is `archetype`, whose setting's actor value (`00586150`,
/// asked only when the setting has one, `00403c60`) is `actor_value` unless that is 0x4d, and whose
/// range is `range` unless that is 3. Effects whose setting has flag 4 are subtracted.
pub fn effect_score(
    e: &mut Engine,
    this: Ptr<EffectItemList>,
    archetype: u32,
    range: u32,
    actor_value: u32,
) -> f32 {
    let mut total = 0.0f32.to_bits();
    let mut cursor = this.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if item != 0 {
            let setting = item_setting(e, item);
            if e.call(SETTING_ARCHETYPE, &args![setting]).u32() == archetype
                && (actor_value == ANY_ACTOR_VALUE
                    || !e.call(SETTING_HAS_ACTOR_VALUE, &args![setting]).bool()
                    || e.call(SETTING_ACTOR_VALUE, &args![setting]).u32() == actor_value)
                && (range == ANY_RANGE || item_range(e, item) == range)
            {
                let duration = if e.call(ITEM_GET_DURATION, &args![item]).i32() > 0 {
                    e.call(ITEM_GET_DURATION, &args![item]).i32()
                } else {
                    1
                };
                let magnitude = e.call(ITEM_GET_MAGNITUDE, &args![item]).i32();
                let value = x87_store32(f64::from(magnitude.wrapping_mul(duration)));
                let sum = if e
                    .call(SETTING_HAS_FLAG, &args![setting, DETRIMENTAL_FLAG])
                    .bool()
                {
                    x87_sub(x87_load32(total), x87_m32(value))
                } else {
                    x87_add(x87_load32(total), x87_m32(value))
                };
                total = x87_store32(sum);
            }
        }
        cursor = next_cursor(e, cursor);
    }
    f32::from_bits(x87_quiet_bits(total))
}

// Typed from 00405d20
/// `EffectItemList::AddEffect` (Xbox PDB): unless `item` is a usage monitor effect and the list
/// already has one ([`usage_monitor_effect`]), appends it (`00905820` with the address of the
/// argument) and counts it hostile when it is.
pub fn add_effect(e: &mut Engine, this: Ptr<EffectItemList>, item: u32) {
    if e.call(ITEM_IS_USAGE_MONITOR, &args![item]).bool()
        && typed_call!(FAMILY, 0x0040_6200, usage_monitor_effect(e, this)) != 0
    {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(LIST_APPEND, &args![this.at(EffectItemList::effects), slot]);
    });
    if e.call(ITEM_IS_HOSTILE, &args![item]).bool() {
        count_hostile(e, this);
    }
}

// Typed from 00405d80
/// `EffectItemList::IsHostile` (Xbox PDB): the hostile count above 0 (signed).
pub fn is_hostile(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    e.get(this, EffectItemList::hostile_count) > 0
}

// Typed from 00405da0
/// `EffectItemList::CanBePoison` (Xbox PDB): false for an empty list; otherwise false at the first
/// effect that is neither left out ([`item_setting_flagged`]) nor hostile (`EffectItem::IsHostile`),
/// true when none is (null effects stepped over).
pub fn can_be_poison(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut cursor = this.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if item != 0 && !left_out(e, item) && !e.call(ITEM_IS_HOSTILE, &args![item]).bool() {
            return false;
        }
        cursor = next_cursor(e, cursor);
    }
    true
}

// Typed from 00405e40
/// Whether an effect item's setting (`+0x14`) has [`LEFT_OUT_FLAG`] ([`setting_flagged`]).
pub fn item_setting_flagged(e: &mut Engine, this: Ptr<EffectItem>) -> bool {
    let setting = e.get(this, EffectItem::setting);
    typed_call!(FAMILY, 0x0040_5e60, setting_flagged(e, Ptr::new(setting)))
}

// Typed from 00405e60
/// Whether an effect setting has [`LEFT_OUT_FLAG`] (`00403e60`).
pub fn setting_flagged(e: &mut Engine, this: Ptr) -> bool {
    e.call(SETTING_HAS_FLAG, &args![this, LEFT_OUT_FLAG]).bool()
}

/// `HasTargetEffect`, `HasTouchEffect` and `00406090`: whether an effect of range `range` is not
/// left out; false for an empty list. The walk stops once one is found.
fn has_effect_of_range(e: &mut Engine, this: Ptr<EffectItemList>, range: u32) -> bool {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut found = false;
    let mut cursor = this.addr();
    while cursor != 0 && !found {
        let item = cursor_item(e, cursor);
        if item != 0 && item_range(e, item) == range && !left_out(e, item) {
            found = true;
        }
        cursor = next_cursor(e, cursor);
    }
    found
}

// Typed from 00405e80
/// `EffectItemList::HasScript` (engine map; `thiscall`, `RET 4`): false for an empty list; otherwise
/// whether an effect's `004045e0` word is `script` and the effect is not left out.
pub fn has_script(e: &mut Engine, this: Ptr<EffectItemList>, script: u32) -> bool {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut found = false;
    let mut cursor = this.addr();
    while cursor != 0 && !found {
        let item = cursor_item(e, cursor);
        if item != 0 && e.call(ITEM_SCRIPT_WORD, &args![item]).u32() == script && !left_out(e, item)
        {
            found = true;
        }
        cursor = next_cursor(e, cursor);
    }
    found
}

// Typed from 00405f30
/// `EffectItemList::HasTargetEffect` (Xbox PDB): an effect of range 2 not left out.
pub fn has_target_effect(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    has_effect_of_range(e, this, 2)
}

// Typed from 00405fe0
/// `EffectItemList::HasTouchEffect` (Xbox PDB): an effect of range 1 not left out.
pub fn has_touch_effect(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    has_effect_of_range(e, this, 1)
}

// Typed from 00406090
/// An effect of range 0 (self) not left out (`thiscall`, plain `RET`); false for an empty list.
pub fn has_self_effect(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    has_effect_of_range(e, this, 0)
}

// Typed from 00406140
/// Whether an effect's setting (`00825c00`) has a flag of `mask` (`00403e60`) and the effect is not
/// left out (`thiscall`, `RET 4`); false for an empty list.
pub fn has_effect_with_flag(e: &mut Engine, this: Ptr<EffectItemList>, mask: u32) -> bool {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut found = false;
    let mut cursor = this.addr();
    while cursor != 0 && !found {
        let item = cursor_item(e, cursor);
        if item != 0 {
            let setting = item_setting(e, item);
            if e.call(SETTING_HAS_FLAG, &args![setting, mask]).bool() && !left_out(e, item) {
                found = true;
            }
        }
        cursor = next_cursor(e, cursor);
    }
    found
}

// Typed from 00406200
/// `EffectItemList::GetUsageMonitorEffect` (Xbox PDB): the first effect whose setting is the usage
/// monitor effect setting (`00408b50`, asked after the effect's setting), or 0. The walk ends at an
/// empty list (`008256d0` on each cursor).
pub fn usage_monitor_effect(e: &mut Engine, this: Ptr<EffectItemList>) -> u32 {
    let mut found = 0;
    let mut cursor = this.addr();
    while cursor != 0 && !list_is_empty(e, cursor.wrapping_add(4)) && found == 0 {
        let item = cursor_item(e, cursor);
        let setting = item_setting(e, item);
        let monitor = typed_call!(
            FAMILY,
            0x0040_8b50,
            effect_setting_collection::usage_monitor_effect(e)
        );
        if setting == monitor {
            found = item;
        } else {
            cursor = next_cursor(e, cursor);
        }
    }
    found
}

// Typed from 004062a0
/// Whether an effect is left out (`thiscall`, plain `RET`); false for an empty list.
pub fn has_left_out_effect(e: &mut Engine, this: Ptr<EffectItemList>) -> bool {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return false;
    }
    let mut found = false;
    let mut cursor = this.addr();
    while cursor != 0 && !found {
        let item = cursor_item(e, cursor);
        if item != 0 && left_out(e, item) {
            found = true;
        }
        cursor = next_cursor(e, cursor);
    }
    found
}

// Typed from 00406340
/// Deletes every effect ([`delete_effect_item`] with 1) and removes its node (`0063f7b0` on the
/// cursor's node, the first one left); a node without an effect is stepped over.
pub fn clear(e: &mut Engine, this: Ptr<EffectItemList>) {
    let mut cursor = this.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if item == 0 {
            cursor = next_cursor(e, cursor);
        } else {
            delete_item(e, item);
            e.call(LIST_REMOVE_FIRST, &args![cursor.wrapping_add(4)]);
        }
    }
}

// Typed from 004063e0
/// `EffectItemList::GetCost` (Xbox PDB; vtable +8): 0.0 for an empty list; otherwise the sum, stored
/// as a float at each step, of the costs (`EffectItem::GetCost(actor)`, `ST0` plus the sum) of the
/// effects not left out; 0.0 when that is below the double 0.0 (`01012060`, an ordered compare), else
/// the sum through `00404040`, stored as a float.
pub fn cost(e: &mut Engine, this: Ptr<EffectItemList>, actor: u32) -> f32 {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return 0.0;
    }
    let mut total = 0.0f32.to_bits();
    let mut cursor = this.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if !left_out(e, item) {
            let cost = e.call(ITEM_GET_COST, &args![item, actor]).f64();
            total = x87_store32(x87_add(cost, x87_m32(total)));
        }
        cursor = next_cursor(e, cursor);
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let result = if x87_load32(total) < zero {
        0.0f32.to_bits()
    } else {
        let rounded = e.call(COST_ROUND, &args![x87_quiet_bits(total)]).f64();
        x87_store32(rounded)
    };
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 004064b0
/// Whether an effect setting's archetype (`00810fd0`) has a flag of `0x7c` in the `00403c80` table.
pub fn archetype_flagged(e: &mut Engine, this: Ptr) -> bool {
    let archetype = e.call(SETTING_ARCHETYPE, &args![this]).u32();
    e.call(ARCHETYPE_HAS_FLAG, &args![archetype, ARCHETYPE_FLAGS])
        .bool()
}

// Typed from 004064d0
/// `EffectItemList::GetCostliestEffect` (Xbox PDB): of the effects not left out (and with an area
/// above 0 when `need_area` is set) whose range is `range` (any range for 3), the first with the
/// highest cost (`EffectItem::GetCost(0)` through `_ftol2`, asked of every effect first; above -1 to
/// count); 0 for an empty list or when none counts.
pub fn costliest_effect(
    e: &mut Engine,
    this: Ptr<EffectItemList>,
    range: u32,
    need_area: u8,
) -> u32 {
    if list_is_empty(e, this.at(EffectItemList::effects).addr()) {
        return 0;
    }
    let mut costliest = 0;
    let mut highest = -1i32;
    let mut cursor = this.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        let cost = e.call(ITEM_GET_COST, &args![item, 0u32]).f64();
        let cost = ftol2(e, cost);
        if !left_out(e, item)
            && cost > highest
            && (need_area == 0 || e.call(ITEM_GET_AREA, &args![item]).i32() > 0)
            && (range == ANY_RANGE || item_range(e, item) == range)
        {
            costliest = item;
            highest = cost;
        }
        cursor = next_cursor(e, cursor);
    }
    costliest
}

// Typed from 004065e0
/// `EffectItemList::GetAssociatedSkill` (Xbox PDB): the associated skill of the costliest effect of
/// any range ([`costliest_effect`] with 3 and 0), -1 without one.
pub fn associated_skill(e: &mut Engine, this: Ptr<EffectItemList>) -> u32 {
    let costliest = typed_call!(FAMILY, 0x0040_64d0, costliest_effect(e, this, ANY_RANGE, 0));
    if costliest == 0 {
        return u32::MAX;
    }
    e.call(ITEM_GET_ASSOCIATED_SKILL, &args![costliest]).u32()
}

/// `BuildMenuString`'s usage-monitor test (`0x406720`, `CALL 0x404730`). JIP LN NVSE's G86 (a fix,
/// the row `NV_JIP_GAME_PATCHES`; `WriteRelCall(0x406720, GetEffectHiddenHook)`) answers it instead
/// (words: the effect item; 1 leaves the effect out: no setting, the usage monitor, or a hidden
/// setting). With the word's `FIXES` bit clear: one load, then the exe's call.
#[inline]
fn usage_monitor_or_hidden(e: &mut Engine, item: u32) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(hidden) = e.site(0x0040_6720, &[item]) {
            return hidden != 0;
        }
    }
    e.call(ITEM_IS_USAGE_MONITOR, &args![item]).bool()
}

/// Before `BuildMenuString`'s call of `StatsMenu::StatusDataList::Register` (`0x40686D`): JIP LN
/// NVSE's G107 (a fix; `EffectItemGetModifiedDuration` at `0x7E0C1F` inside `Register` reads this
/// function's `this` from its frame, `[[EBP]-0xD4]`) is handed the list here (words: the list; the
/// answer is not read). With the word's `FIXES` bit clear: one load, nothing else.
#[inline]
fn jip_menu_list(e: &mut Engine, list: u32) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0040_686d, &[list]);
    }
}

/// `BuildMenuString`'s Medicine and Survival scaling (`0x4069D4` to `0x406A9D`). JIP LN NVSE's G67
/// (a fix; `WriteRelJump(0x4069D4, EffectSkillModifiers1Hook)`) replaces both blocks (words: the
/// status entry's own magnitude, the magnitude so far, the actor value, the Medicine and Survival
/// flags; answered: the magnitude). `None`: the exe's blocks run (with the `FIXES` bit clear: one
/// load).
#[inline]
fn jip_skill_modifiers(
    e: &mut Engine,
    node: u32,
    magnitude: i32,
    actor_value: u32,
    medicine: bool,
    food: bool,
) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0 {
        return None;
    }
    let entry = entry_word(e, node, EffectItemData::magnitude.off);
    e.site(
        0x0040_69d4,
        &[
            entry,
            magnitude as u32,
            actor_value,
            u32::from(medicine),
            u32::from(food),
        ],
    )
}

// Typed from 00406620
/// `EffectItemList::BuildMenuString` (Xbox PDB): writes the effects into `text` (`size` bytes). Each
/// effect that is no usage monitor (the G86 seam) and whose conditions (`00409140`, when not null)
/// hold for the player goes in: by name (`EffectItem::GetEffectName`, copied into a 0x80-byte line)
/// when its setting has flag 0x2000, separated by `"\n"`; else into a `StatsMenu::StatusDataList`
/// (`Register`, after the G107 seam). Then each status entry with a magnitude and an actor value is
/// written ([`write_effect_line`]). The status list is destroyed at the end.
pub fn build_menu_string(e: &mut Engine, this: Ptr<EffectItemList>, text: u32, size: u32) {
    // The frame: the condition result byte (+0), the status list (+4, 12 bytes), the name string
    // (+0x10, 8 bytes), the line (+0x18, 0x84 bytes).
    e.with_stack(0x9c, |e, frame| {
        let condition_result = frame.addr();
        let status_list = frame.addr() + 4;
        let name_string = frame.addr() + 0x10;
        let line = frame.addr() + 0x18;
        e.mem.set_u8(condition_result, 0);
        typed_call!(
            interface::FAMILY,
            0x0040_6db0,
            interface::stats_menu::status_data_list_new(e, Ptr::new(status_list))
        );
        let medicine = e.vcall(this.addr(), 0, &args![]).bool();
        let food = e.vcall(this.addr(), 4, &args![]).bool();
        let mut named = false;
        e.mem.set_u8(text, 0);
        e.mem.set_u8(line, 0);
        let mut node = if this.is_null() {
            0
        } else {
            this.at(EffectItemList::effects).addr()
        };
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            let mut listed = !usage_monitor_or_hidden(e, item);
            if listed {
                let item = node_item(e, node);
                if typed_call!(FAMILY, 0x0040_9140, enchantment_item::plus_1c(e, item)) != 0 {
                    let player = e.mem.u32(PLAYER);
                    let item = node_item(e, node);
                    let conditions =
                        typed_call!(FAMILY, 0x0040_9140, enchantment_item::plus_1c(e, item));
                    listed = e
                        .call(
                            CONDITION_IS_TRUE,
                            &args![conditions, player, 0u32, condition_result, 0u32],
                        )
                        .bool();
                }
            }
            if listed {
                let item = node_item(e, node);
                let setting = item_setting(e, item);
                if e.call(SETTING_HAS_FLAG, &args![setting, NAMED_FLAG]).bool() {
                    let item = node_item(e, node);
                    let name = e
                        .call(ITEM_GET_EFFECT_NAME, &args![item, name_string])
                        .u32();
                    let name = characters(e, name);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(line),
                            LINE_SIZE,
                            Ptr::new(name)
                        )
                    );
                    e.call(STRING_DESTRUCT, &args![name_string]);
                    if named {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d50,
                            crate::crt::game_wrappers::strcat_s(
                                e,
                                Ptr::new(text),
                                size,
                                Ptr::new(NEWLINE_TEXT)
                            )
                        );
                    } else {
                        named = true;
                    }
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            Ptr::new(text),
                            size,
                            Ptr::new(line)
                        )
                    );
                } else {
                    let item = node_item(e, node);
                    jip_menu_list(e, this.addr());
                    typed_call!(
                        interface::FAMILY,
                        0x007e_0b20,
                        interface::stats_menu::stats_menu_status_data_list_register(
                            e,
                            Ptr::new(status_list),
                            item
                        )
                    );
                }
            }
            node = next_node(e, node);
        }
        let mut node = status_list + 4;
        while node != 0 && node_item(e, node) != 0 {
            if entry_word(e, node, EffectItemData::magnitude.off) != 0
                && entry_word(e, node, EffectItemData::actor_value.off) != u32::MAX
            {
                write_effect_line(e, node, medicine, food, text, size, line);
            }
            node = next_node(e, node);
        }
        typed_call!(
            interface::FAMILY,
            0x0040_6de0,
            interface::stats_menu::fn_00406de0(e, Ptr::new(status_list))
        );
    });
}

/// The word at `offset` of a status list node's entry, read through `006815c0` as the code does each
/// time.
fn entry_word(e: &mut Engine, node: u32, offset: u32) -> u32 {
    let entry = node_item(e, node);
    e.mem.u32(entry.wrapping_add(offset))
}

/// `FCOMP; TEST AH,1; JNZ` falling through: the value is not below the limit, and ordered.
fn not_below(value: f64, limit: f64) -> bool {
    matches!(
        value.partial_cmp(&limit),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    )
}

/// `FILD` of the magnitude times a multiplier (`FMUL qword`), stored as a float, given to the entry
/// point 0xc for actor value 0x10, then through `_ftol2`.
fn scaled_magnitude(e: &mut Engine, magnitude: i32, factor: f64, actor_value: u32) -> i32 {
    e.with_stack(4, |e, value| {
        let scaled = x87_store32(x87_mul(factor, f64::from(magnitude)));
        e.mem.set_u32(value.addr(), scaled);
        if actor_value == VALUE_ENTRY_POINT {
            let player = e.mem.u32(PLAYER);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![ENTRY_POINT_SCALED, player, value],
            );
        }
        let scaled = x87_load32(e.mem.u32(value.addr()));
        ftol2(e, scaled)
    })
}

/// One status entry of `BuildMenuString` (`node` holds it: a magnitude and an actor value), appended
/// to `text` after `", "` when `text` is not empty. The duration in seconds becomes hours (from
/// 3600) or minutes (from 60), divided as a float. The magnitude is negated for an actor value
/// flagged 0x200; scaled (the G67 seam) by the player's medicine multiplier and, unless the actor
/// value is radiation (0x36), the food multiplier; for radiation, when positive, by the radiation
/// resistance (through `00406cc0`) and, with food, by the entry point 0x2c; then at least 1 when
/// not negative. The line is `"%s %+i"` (the actor value's abbreviation, the magnitude) without a
/// duration, else with `"(%d%c)"` when the duration is whole (`00406cc0`) or `"(%.1f%c)"`.
fn write_effect_line(
    e: &mut Engine,
    node: u32,
    medicine: bool,
    food: bool,
    text: u32,
    size: u32,
    line: u32,
) {
    let actor_value = entry_word(e, node, EffectItemData::actor_value.off);
    let mut magnitude = entry_word(e, node, EffectItemData::magnitude.off) as i32;
    let seconds_word = entry_word(e, node, EffectItemData::duration.off);
    let seconds = seconds_word as i32;
    let mut duration = x87_store32(f64::from(seconds));
    let mut unit = b's';
    let hour: f64 = e.global(HOUR_DOUBLE);
    let minute: f64 = e.global(MINUTE_DOUBLE);
    if not_below(x87_load32(duration), hour) {
        duration = x87_store32(x87_div(x87_load32(duration), hour));
        unit = b'h';
    } else if not_below(x87_load32(duration), minute) {
        duration = x87_store32(x87_div(x87_load32(duration), minute));
        unit = b'm';
    }
    if typed_call!(
        FAMILY,
        0x0040_6d70,
        value_has_flag(
            e,
            i32::from_ne_bytes(actor_value.to_ne_bytes()),
            NEGATED_VALUE_FLAG
        )
    ) {
        magnitude = magnitude.wrapping_neg();
    }
    if let Some(modified) = jip_skill_modifiers(e, node, magnitude, actor_value, medicine, food) {
        magnitude = modified as i32;
    } else {
        if medicine {
            let player = e.mem.u32(PLAYER);
            let factor = e.call(PLAYER_MEDICINE_MULT, &args![player]).f64();
            magnitude = scaled_magnitude(e, magnitude, factor, actor_value);
        }
        if food && actor_value != VALUE_RADIATION {
            let player = e.mem.u32(PLAYER);
            let factor = e.call(PLAYER_FOOD_MULT, &args![player]).f64();
            magnitude = scaled_magnitude(e, magnitude, factor, actor_value);
        }
    }
    if actor_value == VALUE_RADIATION && magnitude > 0 {
        let player = e.mem.u32(PLAYER);
        let factor = e
            .call(PLAYER_RADIATION_RESISTANCE_MULT, &args![player])
            .f64();
        let scaled = x87_store32(x87_mul(factor, f64::from(magnitude)));
        let value = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x0040_6cc0,
            crate::crt::game_wrappers::floor_float_copy(e, f32::from_bits(x87_quiet_bits(scaled)))
        ));
        magnitude = ftol2(e, value);
    }
    if food && actor_value == VALUE_RADIATION {
        magnitude = e.with_stack(4, |e, factor| {
            e.mem.set_u32(factor.addr(), 1.0f32.to_bits());
            let player = e.mem.u32(PLAYER);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![ENTRY_POINT_RADIATION, player, factor],
            );
            let factor = e.mem.u32(factor.addr());
            let scaled = x87_mul(f64::from(magnitude), x87_m32(factor));
            ftol2(e, scaled)
        });
    }
    if magnitude == 0 {
        magnitude = 1;
    }
    if e.mem.u8(text) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(e, Ptr::new(text), LINE_SIZE, Ptr::new(COMMA_TEXT))
        );
    }
    if entry_word(e, node, EffectItemData::duration.off) == 0 {
        let abbreviation = e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32();
        e.call(
            BUFFER_FORMAT,
            &args![line, LINE_SIZE, VALUE_FORMAT, abbreviation, magnitude],
        );
    } else {
        let whole = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x0040_6cc0,
            crate::crt::game_wrappers::floor_float_copy(
                e,
                f32::from_bits(x87_quiet_bits(duration))
            )
        ));
        if x87_load32(duration) == whole {
            let whole = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(
                    e,
                    f32::from_bits(x87_quiet_bits(duration))
                )
            ) as u32;
            let abbreviation = e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32();
            e.call(
                BUFFER_FORMAT,
                &args![
                    line,
                    LINE_SIZE,
                    VALUE_WHOLE_DURATION_FORMAT,
                    abbreviation,
                    magnitude,
                    whole,
                    u32::from(unit)
                ],
            );
        } else {
            let abbreviation = e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32();
            e.call(
                BUFFER_FORMAT,
                &args![
                    line,
                    LINE_SIZE,
                    VALUE_DURATION_FORMAT,
                    abbreviation,
                    magnitude,
                    x87_load32(duration),
                    u32::from(unit)
                ],
            );
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(e, Ptr::new(text), size, Ptr::new(line))
    );
}

// Typed from 00406e40
/// The `StatsMenu::StatusDataList` scalar deleting destructor: its destructor (`00406de0`), then
/// `this` freed (`00401030`) when bit 0 of `flags` is set. Answers `this`.
pub fn status_list_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        interface::FAMILY,
        0x0040_6de0,
        interface::stats_menu::fn_00406de0(e, this)
    );
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00406e70
/// `EffectItemList::GetEffectItemIndex` (Xbox PDB): the index (a byte, wrapping) of `item` in the
/// list; warns (`01012658`) and answers 0 when it is not there.
pub fn effect_item_index(e: &mut Engine, this: Ptr<EffectItemList>, item: u32) -> u8 {
    let mut index = 0u8;
    let mut node = if this.is_null() {
        0
    } else {
        this.at(EffectItemList::effects).addr()
    };
    while node != 0 {
        if item == node_item(e, node) {
            return index;
        }
        index = index.wrapping_add(1);
        node = next_node(e, node);
    }
    e.call(PRINT_WARNING, &args![NOT_IN_LIST_TEXT]);
    0
}

// Typed from 00406ee0
/// `EffectItemList::GetEffectItemByIndex` (engine map; `thiscall`, `RET 4`): the effect at `index`
/// (a byte) of the list; warns (`010126c8`) and answers 0 when the list is shorter.
pub fn effect_item_at(e: &mut Engine, this: Ptr<EffectItemList>, index: u8) -> u32 {
    let mut position = 0u8;
    let mut node = if this.is_null() {
        0
    } else {
        this.at(EffectItemList::effects).addr()
    };
    while node != 0 {
        if position == index {
            return node_item(e, node);
        }
        position = position.wrapping_add(1);
        node = next_node(e, node);
    }
    e.call(PRINT_WARNING, &args![NO_ITEM_AT_INDEX_TEXT]);
    0
}

// Typed from 004056d0
/// Writes the effects of the list at `list` to the open form record (`thiscall`, called by
/// `0040c1d0` and `0040c5f0`): for each item, an `EFID` chunk (`00485910`) with its setting's form
/// id (`00825c00`, then `0084e3a0`), then `EffectItem::Save` (`004040b0`). An empty node is passed
/// over.
pub fn save_items(e: &mut Engine, list: Ptr) {
    let mut cursor = list.addr();
    while cursor != 0 {
        let item = cursor_item(e, cursor);
        if item != 0 {
            let setting = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(item))
            );
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, setting));
            typed_call!(
                forms::FAMILY,
                0x0048_5910,
                forms::tesform::add_chunk_word(e, CHUNK_EFID, id)
            );
            e.call(EFFECT_ITEM_SAVE, &args![item]);
        }
        cursor = next_cursor(e, cursor);
    }
}

// Typed from 00406d70
/// `cdecl(index, mask)`: whether the flag word (+0x44) of the actor value info at `index` of the
/// table at `011d61c8` has a bit of `mask` (`NEG`, `SBB`, `NEG`: 1 or 0 in `EAX`).
pub fn value_has_flag(e: &mut Engine, index: i32, mask: u32) -> bool {
    let slot = ACTOR_VALUE_INFOS.wrapping_add(crt::unsigned(index).wrapping_mul(4));
    let info = e.mem.u32(slot);
    e.mem.u32(info.wrapping_add(ACTOR_VALUE_INFO_FLAGS)) & mask != 0
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_56d0, save_items(Ptr)),
        entry!(0x0040_6d70, value_has_flag(i32, u32) -> bool),
        entry!(0x0040_2c90, magic_item_new(Ptr) -> Ptr),
        entry!(0x0040_56a0, new(Ptr<EffectItemList>) -> Ptr<EffectItemList>),
        entry!(0x0040_5760, load(Ptr<EffectItemList>, u32, u32)),
        entry!(
            0x0040_59d0,
            delete_effect_item(Ptr<EffectItem>, u32) -> Ptr<EffectItem>
        ),
        entry!(0x0040_5a00, differs(Ptr<EffectItemList>, u32) -> bool),
        entry!(0x0040_5b10, copy_from(Ptr<EffectItemList>, u32)),
        entry!(
            0x0040_5c00,
            effect_score(Ptr<EffectItemList>, u32, u32, u32) -> f32
        ),
        entry!(0x0040_5d20, add_effect(Ptr<EffectItemList>, u32)),
        entry!(0x0040_5d80, is_hostile(Ptr<EffectItemList>) -> bool),
        entry!(0x0040_5da0, can_be_poison(Ptr<EffectItemList>) -> bool),
        entry!(0x0040_5e40, item_setting_flagged(Ptr<EffectItem>) -> bool),
        entry!(0x0040_5e60, setting_flagged(Ptr) -> bool),
        entry!(0x0040_5e80, has_script(Ptr<EffectItemList>, u32) -> bool),
        entry!(0x0040_5f30, has_target_effect(Ptr<EffectItemList>) -> bool),
        entry!(0x0040_5fe0, has_touch_effect(Ptr<EffectItemList>) -> bool),
        entry!(0x0040_6090, has_self_effect(Ptr<EffectItemList>) -> bool),
        entry!(
            0x0040_6140,
            has_effect_with_flag(Ptr<EffectItemList>, u32) -> bool
        ),
        entry!(
            0x0040_6200,
            usage_monitor_effect(Ptr<EffectItemList>) -> u32
        ),
        entry!(
            0x0040_62a0,
            has_left_out_effect(Ptr<EffectItemList>) -> bool
        ),
        entry!(0x0040_6340, clear(Ptr<EffectItemList>)),
        entry!(0x0040_63e0, cost(Ptr<EffectItemList>, u32) -> f32),
        entry!(0x0040_64b0, archetype_flagged(Ptr) -> bool),
        entry!(
            0x0040_64d0,
            costliest_effect(Ptr<EffectItemList>, u32, u8) -> u32
        ),
        entry!(0x0040_65e0, associated_skill(Ptr<EffectItemList>) -> u32),
        entry!(
            0x0040_6620,
            build_menu_string(Ptr<EffectItemList>, u32, u32)
        ),
        entry!(0x0040_6e40, status_list_delete(Ptr, u32) -> Ptr),
        entry!(
            0x0040_6e70,
            effect_item_index(Ptr<EffectItemList>, u32) -> u8
        ),
        entry!(0x0040_6ee0, effect_item_at(Ptr<EffectItemList>, u8) -> u32),
    ]
}
