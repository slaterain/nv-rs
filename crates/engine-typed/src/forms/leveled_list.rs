//! `TESLeveledList`'s functions and its entries' (`LEVELED_OBJECT`, Xbox PDB) in the run after
//! `TESForm`'s unit (`run_00487620`), each as the exe does it: the constructors and destructors,
//! the flag getters and setters, the chance of none, the entries' add, remove and pick, the fill of
//! a container (for a level and for a reference), and the record's save.
//!
//! `TESLeveledList` (Xbox PDB, 0x1c bytes): its vtable, `leveledList` at +4 (a
//! `BSSimpleList<LEVELED_OBJECT *>` whose head node is inside the object: the item, then the next
//! node), `cChanceNone` at +0xc, `cLLFlags` at +0xd, `pChanceGlobal` at +0x10 and
//! `ScriptAddedList` at +0x14. `LEVELED_OBJECT` (0xc bytes): `pForm`, `sCount` at +4, `sLevel` at
//! +6, `pItemExtra` at +8.
//!
//! **Native.** The one-line bodies the exe calls are done in place, each the body it holds
//! (checked in the exe): the list head (`00717e50`, `this + 4`), the list head's constructor
//! (`0096a2d0`, both words zeroed), the base component's constructor (`00402d30`, whose vtable the
//! class's own replaces at once), a form's type (`00401170`, its byte at +4), the big-endian byte
//! (`00401500`) and the byte swaps (`00407a90`, `00401080`). A node's item slot, next node and empty
//! test and a form's id are the leaves' typed calls. This unit's functions call each other as typed
//! calls, and the chunk writers are this family's; `_ftol2` is the C runtime's.
//! What stays a call by address: the allocator and free, the list's removals, inserts and
//! destructor, the entry's deleting destructor, the global's value, the random number's object and
//! call, the container's functions, the reference's calculated level and extra data, the level
//! modifiers, `00406cc0`, and the extra data's save. Every virtual call goes through its slot.
//!
//! Floats: the chance global's value made an integer by `x87::fistp_chop` (the exe's `FISTP` under
//! the truncating control word it sets); the reference's level times its scale through `x87_mul`
//! under the running thread's control word, stored as the `f32` the exe stores.

use super::{tesform, FAMILY};
use crate::crt;
use crate::{cell_refs, draw_f, extra_data, scene};
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, x87_m32, x87_mul, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

const LEVELED_LIST_VTABLE: u32 = 0x0101_cd04;
/// `TESLeveledList`'s fields.
const LEVELED_LIST: u32 = 0x04;
const CHANCE_NONE: u32 = 0x0c;
const FLAGS: u32 = 0x0d;
const CHANCE_GLOBAL: u32 = 0x10;
const SCRIPT_ADDED_LIST: u32 = 0x14;
/// `cLLFlags`: from all levels up to the wanted one, each item in the count, use all.
const FLAG_ALL_LEVELS: u8 = 0x01;
const FLAG_EACH_ITEM: u8 = 0x02;
const FLAG_USE_ALL: u8 = 0x04;
/// `LEVELED_OBJECT`'s fields and size.
const OBJECT_FORM: u32 = 0x0;
const OBJECT_COUNT: u32 = 0x4;
const OBJECT_LEVEL: u32 = 0x6;
const OBJECT_EXTRA: u32 = 0x8;
const OBJECT_SIZE: u32 = 0xc;
/// A list node's next node: the second word of the head inside the list.
const NODE_NEXT: u32 = 4;
/// The list's operations (`ECX` = the list or node): its destructor, the removal of all nodes
/// after the head, the removal of the head's item, the insert before the node's item and the append
/// of the item a word holds, the removal of the item a word holds.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_INSERT_BEFORE: u32 = 0x005a_e3d0;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
/// `LEVELED_OBJECT`'s deleting destructor (`thiscall`, the delete flag).
const OBJECT_DELETE: u32 = 0x0048_1760;
const DELETE_FLAG: u32 = 1;
/// `TESGlobal`'s value (`ST0`).
const GLOBAL_VALUE: u32 = 0x0052_6ac0;
/// The random number's object (a function-local static) and its call (`00aa5230(this, -1)`).
const RANDOM_OBJECT: u32 = 0x0047_6c00;
const RANDOM_NEXT: u32 = 0x0047_6be0;
const PERCENT: u32 = 100;
/// The form vtable slot asked before an item goes into a container (a `bool`).
const SLOT_CAN_BE_ADDED: u32 = 0xe4;
/// `TESForm::AddChange` (Xbox PDB) and the change flag a script's addition sets.
const SLOT_ADD_CHANGE: u32 = 0x48;
const CHANGE_LEVELED_LIST_ADDED: u32 = 0x8000_0000;
/// `TESLeveledList`'s vtable slots (Xbox PDB): `GetChanceNone`, `GetMultCalc`,
/// `GetMaxLevelDifference`.
const SLOT_CHANCE_NONE: u32 = 0x10;
const SLOT_MULT_CALC: u32 = 0x14;
const SLOT_MAX_LEVEL_DIFFERENCE: u32 = 0x18;
/// The form types whose form holds a leveled list at +0x30 (leveled creature, leveled character,
/// leveled item, leveled list 0x4c).
const LEVELED_TYPES: [u32; 4] = [0x2c, 0x2d, 0x34, 0x4c];
const FORM_TYPE: u32 = 4;
const FORM_LEVELED_LIST: u32 = 0x30;
/// `TESContainer`: its constructor, destructor, add (form, count, extra), the counts' multiply and
/// the merge of another one; 0xc bytes on the stack.
const CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const CONTAINER_DESTRUCT: u32 = 0x0048_1680;
const CONTAINER_ADD: u32 = 0x0048_18e0;
const CONTAINER_MULTIPLY: u32 = 0x0048_2040;
const CONTAINER_MERGE: u32 = 0x0048_1fd0;
const CONTAINER_SIZE: u32 = 0xc;
/// `TESObjectREFR::GetCalcLevel` (`RET 4`), the reference's extra data list (`005d43c0`), its
/// level scale and level-difference mode (`004214f0`, to two addresses) and the level's rounding
/// (`00406cc0`, cdecl, one float word, `ST0`).
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
const LEVEL_ROUND: u32 = 0x0040_6cc0;
/// The record's chunks: `LVLD`, `LVLF`, `LVLG`, `LVLO`, and an `LVLO` record's fields and size.
const CHUNK_LVLD: u32 = 0x444c_564c;
const CHUNK_LVLF: u32 = 0x464c_564c;
const CHUNK_LVLG: u32 = 0x474c_564c;
const CHUNK_LVLO: u32 = 0x4f4c_564c;
const RECORD_LEVEL: u32 = 0;
const RECORD_FORM_ID: u32 = 4;
const RECORD_COUNT: u32 = 8;
const RECORD_SIZE: u32 = 0xc;
/// The target's byte order: not 0 when it is big-endian (`00401500`).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// `ContainerItemExtra`'s save (`0040e6c0`).
const ITEM_EXTRA_SAVE: u32 = 0x0040_e6c0;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

fn item_of(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, Ptr::<()>::new(node))
    );
    e.mem.u32(slot)
}

fn next_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, Ptr::<()>::new(node))
    )
}

fn is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, Ptr::<()>::new(node))
    )
}

fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0084_e3a0,
        leaf::word_at_c(e, Ptr::<()>::new(form))
    )
}

fn level_of(e: &Engine, object: u32) -> u16 {
    e.mem.u16(at(object, OBJECT_LEVEL))
}

fn swap_half(e: &mut Engine, at_half: u32) {
    let half = e.mem.u16(at_half).swap_bytes();
    e.mem.set_u16(at_half, half);
}

fn has_flag(e: &Engine, this: u32, flag: u8) -> bool {
    e.mem.u8(at(this, FLAGS)) & flag != 0
}

/// Sets or clears `flag` of `cLLFlags` by `value` (`thiscall`, `RET 4`).
fn set_flag(e: &mut Engine, this: u32, flag: u8, value: u8) {
    let flags = e.mem.u8(at(this, FLAGS));
    let flags = if value != 0 {
        flags | flag
    } else {
        flags & !flag
    };
    e.mem.set_u8(at(this, FLAGS), flags);
}

/// Whether the level wanted is lowered by `GetMaxLevelDifference` (or, in the container's fill,
/// capped at the highest item level): with `FLAG_ALL_LEVELS` and mode 0, or a mode above 0.
fn uses_level_range(e: &mut Engine, this: u32, mode: i32) -> bool {
    (typed_call!(FAMILY, 0x0048_77e0, all_levels(e, this)) && mode == 0) || mode > 0
}

fn random(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x0048_7f50, self::random_number(e))
}

// Typed from 00487620
/// `LEVELED_OBJECT`'s destructor: frees `pItemExtra`.
pub fn destruct_object(e: &mut Engine, this: u32) {
    let extra = e.mem.u32(at(this, OBJECT_EXTRA));
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(extra))
    );
}

// Typed from 00487650
/// `TESLeveledList`'s constructor. Returns `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, LEVELED_LIST_VTABLE);
    for list in [LEVELED_LIST, SCRIPT_ADDED_LIST] {
        e.mem.set_u32(at(this, list), 0);
        e.mem.set_u32(at(this, list + NODE_NEXT), 0);
    }
    typed_call!(FAMILY, 0x0048_7740, clear_fields(e, this));
    this
}

// Typed from 004876d0
/// `TESLeveledList`'s destructor: the lists emptied, then destroyed.
pub fn destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, LEVELED_LIST_VTABLE);
    typed_call!(FAMILY, 0x0048_7770, clear_data_component(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, SCRIPT_ADDED_LIST)))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, LEVELED_LIST)))
    );
}

// Typed from 00487740
/// Clears `cChanceNone`, `cLLFlags` and `pChanceGlobal`.
pub fn clear_fields(e: &mut Engine, this: u32) {
    e.mem.set_u8(at(this, CHANCE_NONE), 0);
    e.mem.set_u8(at(this, FLAGS), 0);
    e.mem.set_u32(at(this, CHANCE_GLOBAL), 0);
}

// Typed from 00487770
/// `ClearDataComponent`: the lists emptied (`00487900`).
pub fn clear_data_component(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_7900, empty_lists(e, this));
}

// Typed from 00487790
/// The chance of none: the chance global's value cut to an integer's low byte when there is one,
/// else `cChanceNone`.
pub fn chance_none(e: &mut Engine, this: u32) -> u8 {
    let global = e.mem.u32(at(this, CHANCE_GLOBAL));
    if global != 0 {
        let value = e.call(GLOBAL_VALUE, &args![global]).f64();
        fistp_chop(value).to_le_bytes()[0]
    } else {
        e.mem.u8(at(this, CHANCE_NONE))
    }
}

// Typed from 004877e0
pub fn all_levels(e: &mut Engine, this: u32) -> bool {
    has_flag(e, this, FLAG_ALL_LEVELS)
}

// Typed from 00487800
pub fn set_all_levels(e: &mut Engine, this: u32, value: u8) {
    set_flag(e, this, FLAG_ALL_LEVELS, value);
}

// Typed from 00487840
pub fn each_item(e: &mut Engine, this: u32) -> bool {
    has_flag(e, this, FLAG_EACH_ITEM)
}

// Typed from 00487860
pub fn set_each_item(e: &mut Engine, this: u32, value: u8) {
    set_flag(e, this, FLAG_EACH_ITEM, value);
}

// Typed from 004878a0
pub fn use_all(e: &mut Engine, this: u32) -> bool {
    has_flag(e, this, FLAG_USE_ALL)
}

// Typed from 004878c0
pub fn set_use_all(e: &mut Engine, this: u32, value: u8) {
    set_flag(e, this, FLAG_USE_ALL, value);
}

// Typed from 00487900
/// Empties the lists: each entry of `leveledList` deleted and its node's item removed (the walk
/// stays on that node), then `ScriptAddedList`'s nodes removed.
pub fn empty_lists(e: &mut Engine, this: u32) {
    let mut node = at(this, LEVELED_LIST);
    while node != 0 {
        let item = item_of(e, node);
        if item != 0 {
            e.call(OBJECT_DELETE, &args![item, DELETE_FLAG]);
            e.call(LIST_REMOVE_HEAD, &args![node]);
        } else {
            node = next_of(e, node);
        }
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(at(this, SCRIPT_ADDED_LIST)))
    );
}

// Typed from 00487980
/// Takes each entry of `ScriptAddedList` out of both lists and deletes it.
pub fn remove_script_added(e: &mut Engine, this: u32) {
    let added = at(this, SCRIPT_ADDED_LIST);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        while !is_empty(e, added) {
            let item = item_of(e, added);
            e.mem.set_u32(slot, item);
            e.call(LIST_REMOVE_HEAD, &args![added]);
            e.call(LIST_REMOVE_ITEM, &args![at(this, LEVELED_LIST), slot]);
            let item = e.mem.u32(slot);
            if item != 0 {
                e.call(OBJECT_DELETE, &args![item, DELETE_FLAG]);
            }
        }
    });
}

// Typed from 00487a00
/// A script's addition (`thiscall`, `RET 0x14`: the form that owns the list, level, count, form,
/// extra): the entry added, also put first in `ScriptAddedList`, and the owner's change flagged.
pub fn add_script_object(
    e: &mut Engine,
    this: u32,
    owner: u32,
    level: u16,
    count: u16,
    form: u32,
    extra: u32,
) {
    let object = typed_call!(
        FAMILY,
        0x0048_7a60,
        add_object(e, this, level, count, form, extra)
    );
    if object != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), object);
            e.call(
                LIST_INSERT_BEFORE,
                &args![at(this, SCRIPT_ADDED_LIST), slot],
            );
        });
        e.vcall(owner, SLOT_ADD_CHANGE, &args![CHANGE_LEVELED_LIST_ADDED]);
    }
}

// Typed from 00487a60
/// Adds an entry in level order (`thiscall`, `RET 0x10`: level, count, form, extra): before the
/// first item above `level`, else after the last item, else at the head. A failed allocation leaves
/// null, which the exe then writes through. Returns the entry.
pub fn add_object(e: &mut Engine, this: u32, level: u16, count: u16, form: u32, extra: u32) -> u32 {
    let mut node = at(this, LEVELED_LIST);
    let mut last = 0;
    while node != 0 {
        let item = item_of(e, node);
        if item != 0 {
            if level_of(e, item) > level {
                break;
            }
            last = node;
        }
        node = next_of(e, node);
    }
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, OBJECT_SIZE)
    )
    .addr();
    let object = if block != 0 {
        typed_call!(FAMILY, 0x0048_7ba0, construct_object(e, block))
    } else {
        0
    };
    e.mem.set_u32(at(object, OBJECT_FORM), form);
    e.mem.set_u16(at(object, OBJECT_LEVEL), level);
    e.mem.set_u16(at(object, OBJECT_COUNT), count);
    e.mem.set_u32(at(object, OBJECT_EXTRA), extra);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object);
        if node != 0 {
            e.call(LIST_INSERT_BEFORE, &args![node, slot]);
        } else if last != 0 {
            e.call(LIST_APPEND, &args![last, slot]);
        } else {
            e.call(LIST_APPEND, &args![at(this, LEVELED_LIST), slot]);
        }
        e.mem.u32(slot.addr())
    })
}

// Typed from 00487ba0
/// `LEVELED_OBJECT`'s constructor: no form, no extra, count 1, level 1. Returns `this`.
pub fn construct_object(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(at(this, OBJECT_FORM), 0);
    e.mem.set_u32(at(this, OBJECT_EXTRA), 0);
    e.mem.set_u16(at(this, OBJECT_COUNT), 1);
    e.mem.set_u16(at(this, OBJECT_LEVEL), 1);
    this
}

// Typed from 00487be0
/// The leveled list inside `form` (`cdecl`), or 0 for a null form or one of another type.
pub fn leveled_list_of(e: &mut Engine, form: u32) -> u32 {
    if form == 0 {
        return 0;
    }
    let form_type = u32::from(e.mem.u8(at(form, FORM_TYPE)));
    if LEVELED_TYPES.contains(&form_type) {
        at(form, FORM_LEVELED_LIST)
    } else {
        0
    }
}

/// An entry as `00487d00` hands it out: form, count, extra.
type Entry = (u32, u16, u32);

/// `00487d00` without recursion into three stack locals (form, count, extra); answers them.
fn pick_into_locals(e: &mut Engine, this: u32, level: u16, mode: i32) -> Entry {
    e.with_stack(0xc, |e, locals| {
        let base = locals.addr();
        typed_call!(
            FAMILY,
            0x0048_7d00,
            pick(e, this, level, base, at(base, 4), at(base, 8), 0, mode)
        );
        (
            e.mem.u32(base),
            e.mem.u16(at(base, 4)),
            e.mem.u32(at(base, 8)),
        )
    })
}

// Typed from 00487d00
/// Picks one entry for `level` (`thiscall`, `RET 0x18`: level, the addresses that receive the
/// form, the count and the extra, the recursion flag, the level-difference mode). The outputs start
/// cleared; the chance of none may leave them so. The walk stops at the first item above `level`;
/// it keeps the node of the highest level until one at or above the lowest wanted is reached, and
/// counts the items from it on, of which a random one is picked. An entry whose form holds a
/// leveled list is picked from that list when the flag is set: its form, the counts multiplied, its
/// extra when it has one.
#[allow(clippy::too_many_arguments)]
pub fn pick(
    e: &mut Engine,
    this: u32,
    level: u16,
    form_out: u32,
    count_out: u32,
    extra_out: u32,
    recurse: u8,
    mode: i32,
) {
    e.mem.set_u32(form_out, 0);
    e.mem.set_u16(count_out, 0);
    e.mem.set_u32(extra_out, 0);
    let chance = e.vcall(this, SLOT_CHANCE_NONE, &args![]).u8();
    if chance > 0 && random(e) % PERCENT < u32::from(chance) {
        return;
    }
    let mut lowest = i32::from(level);
    if uses_level_range(e, this, mode) {
        let difference = e.vcall(this, SLOT_MAX_LEVEL_DIFFERENCE, &args![]).i32();
        lowest = if difference != 0 {
            i32::from(level).wrapping_sub(difference)
        } else {
            -1
        };
    }
    let mut candidates: u32 = 1;
    let mut best_level: i32 = 0;
    let mut best_node: u32 = 0;
    let mut reached = false;
    let mut node = at(this, LEVELED_LIST);
    while node != 0 {
        let item = item_of(e, node);
        if item != 0 {
            let item_level = i32::from(level_of(e, item));
            if item_level > i32::from(level) {
                break;
            }
            if item_level > best_level && (best_level == 0 || !reached) {
                if item_level >= lowest {
                    reached = true;
                }
                candidates = 1;
                best_node = node;
                best_level = item_level;
            } else {
                candidates = candidates.wrapping_add(1);
            }
        }
        node = next_of(e, node);
    }
    if best_node == 0 {
        return;
    }
    let mut steps = random(e) % candidates;
    let mut node = best_node;
    while steps != 0 {
        node = next_of(e, node);
        steps -= 1;
        if node == 0 {
            return;
        }
    }
    let item = item_of(e, node);
    let mut form = e.mem.u32(at(item, OBJECT_FORM));
    let mut count = e.mem.u16(at(item, OBJECT_COUNT));
    let mut extra = e.mem.u32(at(item, OBJECT_EXTRA));
    let inner_form = e.mem.u32(at(item, OBJECT_FORM));
    let inner = typed_call!(FAMILY, 0x0048_7be0, leveled_list_of(e, inner_form));
    if inner != 0 && recurse != 0 {
        // The exe's locals here: the extra at `ebp-0x50`, the form at `-0x4c`, the count at `-0x48`.
        let (inner_form, inner_count, inner_extra) = e.with_stack(0xc, |e, locals| {
            let base = locals.addr();
            typed_call!(
                FAMILY,
                0x0048_7d00,
                pick(
                    e,
                    inner,
                    level,
                    at(base, 4),
                    at(base, 8),
                    base,
                    recurse,
                    mode
                )
            );
            (
                e.mem.u32(at(base, 4)),
                e.mem.u16(at(base, 8)),
                e.mem.u32(base),
            )
        });
        form = inner_form;
        count = inner_count.wrapping_mul(count);
        if inner_extra != 0 {
            extra = inner_extra;
        }
    }
    e.mem.set_u32(form_out, form);
    e.mem.set_u16(count_out, count);
    e.mem.set_u32(extra_out, extra);
}

// Typed from 00487f50
/// A random number: the static generator's next (`00476c00`, then `00476be0` on it).
pub fn random_number(e: &mut Engine) -> u32 {
    let generator = e.call(RANDOM_OBJECT, &args![]).u32();
    e.call(RANDOM_NEXT, &args![generator]).u32()
}

/// One entry into the temporary container of `00487f70`: a form holding a leveled list fills it
/// with `level`; any other whose slot `+0xe4` answers true is added. Nothing for a null form or a
/// count of 0.
fn add_entry(e: &mut Engine, level: u16, container: u32, entry: Entry, mode: i32) {
    let (form, count, extra) = entry;
    if form == 0 || count == 0 {
        return;
    }
    let inner = typed_call!(FAMILY, 0x0048_7be0, leveled_list_of(e, form));
    if inner != 0 {
        typed_call!(
            FAMILY,
            0x0048_7f70,
            add_to_container(e, inner, level, count, container, mode)
        );
    } else if e.vcall(form, SLOT_CAN_BE_ADDED, &args![]).bool() && form != 0 {
        e.call(
            CONTAINER_ADD,
            &args![container, form, u32::from(count), extra],
        );
    }
}

// Typed from 00487f70
/// The list's result for `level` put into a container (`thiscall`, `RET 0x10`: level, count, the
/// container, the level-difference mode). Level 0 counts as 1; nothing for no container or count
/// 0. With a level range the pick's level is at most the highest item level. A temporary
/// `TESContainer` collects: with `GetMultCalc` one pick per count; otherwise, with "use all", every
/// entry unless the chance of none wins, or else one pick, and then the counts multiplied by
/// `count`. The temporary is merged into the container and destroyed.
pub fn add_to_container(
    e: &mut Engine,
    this: u32,
    level: u16,
    count: u16,
    container: u32,
    mode: i32,
) {
    let level = level.max(1);
    if container == 0 || count == 0 {
        return;
    }
    let mut pick_level = level;
    if uses_level_range(e, this, mode) {
        let mut highest: u16 = 0;
        let mut node = at(this, LEVELED_LIST);
        while node != 0 && !is_empty(e, node) {
            let item = item_of(e, node);
            highest = highest.max(level_of(e, item));
            node = next_of(e, node);
        }
        pick_level = pick_level.min(highest);
    }
    e.with_stack(CONTAINER_SIZE, |e, temporary| {
        let temporary = temporary.addr();
        e.call(CONTAINER_CONSTRUCT, &args![temporary]);
        if e.vcall(this, SLOT_MULT_CALC, &args![]).bool() {
            for _ in 0..count {
                let entry = pick_into_locals(e, this, pick_level, mode);
                add_entry(e, level, temporary, entry, mode);
            }
        } else {
            if typed_call!(FAMILY, 0x0048_78a0, use_all(e, this)) {
                let chance = e.vcall(this, SLOT_CHANCE_NONE, &args![]).u8();
                if random(e) % PERCENT >= u32::from(chance) {
                    let mut node = at(this, LEVELED_LIST);
                    while node != 0 && !is_empty(e, node) {
                        let item = item_of(e, node);
                        node = next_of(e, node);
                        let entry = (
                            e.mem.u32(at(item, OBJECT_FORM)),
                            e.mem.u16(at(item, OBJECT_COUNT)),
                            e.mem.u32(at(item, OBJECT_EXTRA)),
                        );
                        add_entry(e, level, temporary, entry, mode);
                    }
                }
            } else {
                let entry = pick_into_locals(e, this, pick_level, mode);
                add_entry(e, level, temporary, entry, mode);
            }
            e.call(CONTAINER_MULTIPLY, &args![temporary, u32::from(count)]);
        }
        e.call(CONTAINER_MERGE, &args![container, temporary]);
        e.call(CONTAINER_DESTRUCT, &args![temporary]);
    });
}

// Typed from 00488350
/// The list's result for a reference put into a container (`thiscall`, `RET 8`): the level is the
/// reference's calculated level times its level scale, rounded (`00406cc0`, `_ftol2`), at least 1;
/// count 1, with the reference's level-difference mode.
pub fn add_for_reference(e: &mut Engine, this: u32, reference: u32, container: u32) {
    if reference == 0 || container == 0 {
        return;
    }
    e.with_stack(8, |e, locals| {
        let scale_at = locals.addr();
        let mode_at = at(scale_at, 4);
        e.mem.set_u32(scale_at, x87_store32(1.0));
        e.mem.set_u32(mode_at, 0);
        let extra_list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
        typed_call!(
            extra_data::FAMILY,
            0x0042_14f0,
            extra_data::followers::lev_crea_modifier(e, extra_list, scale_at, mode_at)
        );
        let calc_level = typed_call!(
            cell_refs::FAMILY,
            0x0056_7e10,
            cell_refs::refr_ownership::calc_level(e, reference, 1)
        );
        let scaled = x87_store32(x87_mul(f64::from(calc_level), x87_m32(e.mem.u32(scale_at))));
        let rounded = e.call(LEVEL_ROUND, &args![scaled]).f64();
        let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, rounded));
        let [b0, b1, b2, b3, ..] = whole.to_le_bytes();
        let level = i32::from_le_bytes([b0, b1, b2, b3]).max(1).to_le_bytes();
        let mode = e.mem.i32(mode_at);
        typed_call!(
            FAMILY,
            0x0048_7f70,
            add_to_container(
                e,
                this,
                u16::from_le_bytes([level[0], level[1]]),
                1,
                container,
                mode
            )
        );
    });
}

// Typed from 00488400
/// `TESLeveledList`'s record save: `LVLD`, `LVLF`, `LVLG` when there is a chance global, then an
/// `LVLO` record (level, form id, count) for each entry until a node without one, byte-swapped
/// around its write on a big-endian target, each followed by its extra data's save. The record's
/// padding bytes are uninitialised stack in the exe.
pub fn save(e: &mut Engine, this: u32) {
    let chance = e.mem.u8(at(this, CHANCE_NONE));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, CHUNK_LVLD, u32::from(chance))
    );
    let flags = e.mem.u8(at(this, FLAGS));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, CHUNK_LVLF, u32::from(flags))
    );
    let global = e.mem.u32(at(this, CHANCE_GLOBAL));
    if global != 0 {
        let id = form_id(e, global);
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_LVLG, id)
        );
    }
    let mut node = at(this, LEVELED_LIST);
    e.with_stack(RECORD_SIZE, |e, record| {
        let record = record.addr();
        while node != 0 {
            let item = item_of(e, node);
            if item == 0 {
                break;
            }
            let form = e.mem.u32(at(item, OBJECT_FORM));
            let id = form_id(e, form);
            e.mem.set_u32(at(record, RECORD_FORM_ID), id);
            let level = level_of(e, item);
            e.mem.set_u16(at(record, RECORD_LEVEL), level);
            let count = e.mem.u16(at(item, OBJECT_COUNT));
            e.mem.set_u16(at(record, RECORD_COUNT), count);
            if e.mem.u8(BIG_ENDIAN) != 0 {
                typed_call!(FAMILY, 0x0048_8510, swap_record(e, record));
            }
            typed_call!(
                FAMILY,
                0x0048_5990,
                tesform::add_chunk_data(e, CHUNK_LVLO, record, RECORD_SIZE)
            );
            if e.mem.u8(BIG_ENDIAN) != 0 {
                typed_call!(FAMILY, 0x0048_8510, swap_record(e, record));
            }
            let extra = e.mem.u32(at(item, OBJECT_EXTRA));
            if extra != 0 {
                e.call(ITEM_EXTRA_SAVE, &args![extra]);
            }
            node = next_of(e, node);
        }
    });
}

// Typed from 00488510
/// An `LVLO` record byte-swapped in place: the level, the form id and the count.
pub fn swap_record(e: &mut Engine, this: u32) {
    swap_half(e, at(this, RECORD_LEVEL));
    let at_id = at(this, RECORD_FORM_ID);
    let id = e.mem.u32(at_id).swap_bytes();
    e.mem.set_u32(at_id, id);
    swap_half(e, at(this, RECORD_COUNT));
}
