//! Small members the linker placed between the forms' units (`00456540` to `00461310`), and
//! `TESLeveledList`'s copy, compare and save of its entries (`004887a0` to `00488c50`).
//!
//! **Native.** The exe's order of reads, stores and calls stays. Called with `typed_call!`: the
//! leaves (a node's item and next, the empty-list test, the flag test at +0x30, the word at 0), the
//! actor base data's fatigue (this family's), the allocator (the C runtime family's), the extra data
//! byte setter and the save buffer's kind and mask test (the extra data family's) and the form id
//! save (the save family's). Called by address: the functions with no native body (the leveled
//! list's own helpers, the container extra data's, the list inserts, the save buffer's writes, the
//! keyframe's time) and `__RTDynamicCast`, as `TESObjectREFR`'s members call it. Virtual calls stay
//! virtual.
//!
//! **Which thread.** Main and the loaders' threads. Floats: the float at +0xa0 and the keyframe's
//! time go through the x87's load and store (a signalling NaN comes out quiet); no arithmetic.

use super::{actor_base_data, leveled_list, tesform, FAMILY};
use crate::{crt, extra_data, save};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

/// The record's two three-word members (+8, +0x14), the defaults copied into both
/// (`011f426c`), its byte at +0x20 and the words +0x24 to +0x30.
const RECORD_MEMBERS: [u32; 2] = [8, 0x14];
const DEFAULT_TRIPLE: u32 = 0x011f_426c;
const TRIPLE_WORDS: u32 = 3;
const RECORD_BYTE: u32 = 0x20;
const RECORD_WORDS: [u32; 4] = [0x24, 0x28, 0x2c, 0x30];
/// The float at +0xa0, the flag word's bit 0 and the member at +0xb8.
const FLOAT_A0: u32 = 0xa0;
const FLAG_BIT_0: u32 = 1;
const MEMBER_B8: u32 = 0xb8;
/// The form-type table: rows of 12 bytes, a row's first word the name; 0x79 types; `""` past it.
const FORM_TYPE_TABLE: u32 = 0x0118_7004;
const FORM_TYPE_ROW: u32 = 12;
const FORM_TYPE_COUNT: u32 = 0x79;
const EMPTY_STRING: u32 = 0x0101_1584;
/// The byte `00461300` sets and the byte `00461310` stores at.
const LOAD_ERROR_SEEN: u32 = 0x0120_2d63;
const BYTE_24: u32 = 0x24;

/// `__RTDynamicCast(object, 0, BaseFormComponent, TESLeveledList, 0)`.
const RTTI_FORM_COMPONENT: u32 = 0x0118_3040;
const RTTI_LEVELED_LIST: u32 = 0x0118_6c1c;
/// The leveled list's first node (`00717e50`, taken in place) and the word at +0x10.
const LIST_HEAD: u32 = 4;
const LIST_WORD_10: u32 = 0x10;
/// An entry (0xc bytes, `00487ba0`): its form (+0), two 16-bit fields (+4, +6), its extra data
/// (+8; a `ContainerItemExtra` of 0xc bytes, `0040e690`).
const ENTRY_SIZE: u32 = 0xc;
const ENTRY_CONSTRUCT: u32 = 0x0048_7ba0;
const ENTRY_FIELD_4: u32 = 4;
const ENTRY_FIELD_6: u32 = 6;
const ENTRY_EXTRA: u32 = 8;
const EXTRA_SIZE: u32 = 0xc;
const EXTRA_CONSTRUCT: u32 = 0x0040_e690;
const EXTRA_EMPTY: u32 = 0x0040_e9c0;
const EXTRA_COPY: u32 = 0x0040_e980;
const EXTRA_DIFFER: u32 = 0x0040_e920;
/// The list's store into an empty list and insert after a node.
const LIST_SET_FIRST: u32 = 0x005a_e3d0;
const LIST_INSERT_AFTER: u32 = 0x0090_5820;
/// The leveled list's flags: vtable slots 0x10 and 0x14, getters `004877e0` and `004878a0`,
/// setters `00487800`, `00487860` and `004878c0` (`0042e680` is the extra data family's).
const SLOT_FLAG_10: u32 = 0x10;
const SLOT_FLAG_14: u32 = 0x14;
/// The save: change flag bit 31, the list at +0x14, the byte writes, the counted value's start and
/// finish, the keyframe's time and the `-1.0` (`01012054`) saved without a keyframe.
const CHANGED_LIST: u32 = 0x8000_0000;
const SAVED_LIST: u32 = 0x14;
const SAVE_BYTES: u32 = 0x0086_5e50;
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const FINISH_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
const KEYFRAME_GET_TIME: u32 = 0x0048_8d50;
const NO_TIME: u32 = 0x0101_2054;
const FIELD_BYTES: u32 = 2;
const FLOAT_BYTES: u32 = 4;
const WORD: u32 = 4;

// Typed from 00456540
/// The 0x34-byte record's constructor (`thiscall`); answers `this`.
pub fn construct_record(e: &mut Engine, this: u32) -> u32 {
    for member in RECORD_MEMBERS {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.wrapping_add(member))
        );
    }
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this.wrapping_add(4), 0);
    for member in RECORD_MEMBERS {
        let at = this.wrapping_add(member);
        for i in 0..TRIPLE_WORDS {
            let word = e.mem.u32(DEFAULT_TRIPLE + WORD * i);
            e.mem.set_u32(at.wrapping_add(WORD * i), word);
        }
    }
    e.mem.set_u8(this.wrapping_add(RECORD_BYTE), 0);
    for word in RECORD_WORDS {
        e.mem.set_u32(this.wrapping_add(word), 0);
    }
    this
}

// Typed from 004565f0
/// The float at +0xa0 (`thiscall`, in `ST0`).
pub fn float_a0(e: &mut Engine, this: u32) -> f32 {
    x87_quiet(e.mem.f32(this.wrapping_add(FLOAT_A0)))
}

// Typed from 00456610
/// Whether the flag word at +0x30 has bit 0 (`thiscall`).
pub fn flag_bit_0(e: &mut Engine, this: u32) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, FLAG_BIT_0)
    )
}

// Typed from 00456650
/// The fatigue of the actor base data the member at +0xb8 holds (`thiscall`, in `AX`).
pub fn member_fatigue(e: &mut Engine, this: u32) -> u16 {
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.wrapping_add(MEMBER_B8))
    );
    typed_call!(FAMILY, 0x004a_8ae0, actor_base_data::fatigue(e, data))
}

// Typed from 00460fb0
/// The member at +0x178 (`thiscall`).
pub fn member_178(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x178)
}

// Typed from 00461070
/// The member at +0x128 (`thiscall`).
pub fn member_128(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x128)
}

// Typed from 004610d0
/// The member at +0x28 (`thiscall`).
pub fn member_28(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x28)
}

// Typed from 004610f0
/// The member at +0x70 (`thiscall`).
pub fn member_70(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x70)
}

// Typed from 00461110
/// The member at +0x78 (`thiscall`).
pub fn member_78(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x78)
}

// Typed from 00461130
/// The member at +0x68 (`thiscall`).
pub fn member_68(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x68)
}

// Typed from 00461150
/// The member at +0x98 (`thiscall`).
pub fn member_98(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x98)
}

// Typed from 00461190
/// The member at +0xe8 (`thiscall`).
pub fn member_e8(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0xe8)
}

// Typed from 004612b0
/// A form type's name (`cdecl`, one byte word): its row's string, or `""` from 0x79 up.
pub fn form_type_name(e: &mut Engine, form_type: u8) -> u32 {
    let form_type = u32::from(form_type);
    if form_type < FORM_TYPE_COUNT {
        e.mem.u32(FORM_TYPE_TABLE + form_type * FORM_TYPE_ROW)
    } else {
        EMPTY_STRING
    }
}

// Typed from 00461300
/// Notes that a load met an error: sets the byte at `01202d63` (`TESDataHandler::CleanUpBadForms`
/// and the file loads set it before they report); no arguments.
pub fn set_load_error_seen(e: &mut Engine) {
    e.mem.set_u8(LOAD_ERROR_SEEN, 1);
}

// Typed from 00461310
/// The byte at +0x24 set (`thiscall`, `RET 4`).
pub fn set_byte_24(e: &mut Engine, this: u32, value: u8) {
    e.mem.set_u8(this.wrapping_add(BYTE_24), value);
}

/// `source` cast to a `TESLeveledList`, or null.
fn as_leveled_list(e: &mut Engine, source: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            source,
            0u32,
            RTTI_FORM_COMPONENT,
            RTTI_LEVELED_LIST,
            0u32
        )
    )
}

/// A block of `size` bytes from `operator new`, built by `constructor`, or null.
fn construct(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr();
    if block == 0 {
        0
    } else {
        e.call(constructor, &args![block]).u32()
    }
}

/// The flag a getter (by address) answers for `list`.
/// The entry a node holds.
fn item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

// Typed from 004887a0
/// `TESLeveledList`'s `CopyComponent` (`thiscall`, `RET 4`): its entries up to the first null one,
/// the word at +0x10 and the four flags copied from `source`.
pub fn copy_leveled_list(e: &mut Engine, this: u32, source: u32) {
    let list = as_leveled_list(e, source);
    if list == 0 {
        return;
    }
    typed_call!(FAMILY, 0x0048_7900, leveled_list::empty_lists(e, this));
    let mut from = list.wrapping_add(LIST_HEAD);
    let mut to = this.wrapping_add(LIST_HEAD);
    e.with_stack(WORD, |e, copy_slot| {
        let copy_slot = copy_slot.addr();
        while from != 0 {
            let entry = item(e, from);
            if entry == 0 {
                break;
            }
            let copy = construct(e, ENTRY_SIZE, ENTRY_CONSTRUCT);
            e.mem.set_u32(copy_slot, copy);
            let form = e.mem.u32(entry);
            e.mem.set_u32(copy, form);
            for field in [ENTRY_FIELD_6, ENTRY_FIELD_4] {
                let value = e.mem.u16(entry.wrapping_add(field));
                e.mem.set_u16(copy.wrapping_add(field), value);
            }
            let extra = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
            if extra != 0 && e.call(EXTRA_EMPTY, &args![extra]).u8() == 0 {
                let new_extra = construct(e, EXTRA_SIZE, EXTRA_CONSTRUCT);
                e.mem.set_u32(copy.wrapping_add(ENTRY_EXTRA), new_extra);
                let extra = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
                let new_extra = e.mem.u32(copy.wrapping_add(ENTRY_EXTRA));
                e.call(EXTRA_COPY, &args![new_extra, extra]);
            }
            let head = this.wrapping_add(LIST_HEAD);
            if tesform::list_node_empty(e, head) {
                e.call(LIST_SET_FIRST, &args![to, copy_slot]);
            } else {
                e.call(LIST_INSERT_AFTER, &args![to, copy_slot]);
                to = actor_base_data::node_next(e, to);
            }
            from = actor_base_data::node_next(e, from);
        }
    });
    let word = e.mem.u32(list.wrapping_add(LIST_WORD_10));
    e.mem.set_u32(this.wrapping_add(LIST_WORD_10), word);
    let flag = e.vcall(list, SLOT_FLAG_10, &args![]).u8();
    typed_call!(
        extra_data::FAMILY,
        0x0042_e680,
        extra_data::more_setters::set_byte_c(e, this, flag)
    );
    let flag = u8::from(typed_call!(
        FAMILY,
        0x0048_77e0,
        leveled_list::all_levels(e, list)
    ));
    typed_call!(
        FAMILY,
        0x0048_7800,
        leveled_list::set_all_levels(e, this, flag)
    );
    let flag = e.vcall(list, SLOT_FLAG_14, &args![]).u8();
    typed_call!(
        FAMILY,
        0x0048_7860,
        leveled_list::set_each_item(e, this, flag)
    );
    let flag = u8::from(typed_call!(
        FAMILY,
        0x0048_78a0,
        leveled_list::use_all(e, list)
    ));
    typed_call!(
        FAMILY,
        0x0048_78c0,
        leveled_list::set_use_all(e, this, flag)
    );
}

/// Whether two entries differ in form, the fields at +6 and +4, or their extra data.
fn entries_differ(e: &mut Engine, entry: u32, other: u32) -> bool {
    if e.mem.u32(entry) != e.mem.u32(other) {
        return true;
    }
    for field in [ENTRY_FIELD_6, ENTRY_FIELD_4] {
        if e.mem.u16(entry.wrapping_add(field)) != e.mem.u16(other.wrapping_add(field)) {
            return true;
        }
    }
    let extra = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
    if extra != 0 && e.mem.u32(other.wrapping_add(ENTRY_EXTRA)) == 0 {
        let extra = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
        if e.call(EXTRA_EMPTY, &args![extra]).u8() == 0 {
            return true;
        }
    }
    if e.mem.u32(entry.wrapping_add(ENTRY_EXTRA)) == 0 {
        let other_extra = e.mem.u32(other.wrapping_add(ENTRY_EXTRA));
        if other_extra != 0 && e.call(EXTRA_EMPTY, &args![other_extra]).u8() == 0 {
            return true;
        }
    }
    if e.mem.u32(entry.wrapping_add(ENTRY_EXTRA)) != 0 {
        let other_extra = e.mem.u32(other.wrapping_add(ENTRY_EXTRA));
        if other_extra != 0 {
            let extra = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
            return e.call(EXTRA_DIFFER, &args![extra, other_extra]).u8() != 0;
        }
    }
    false
}

// Typed from 004889d0
/// `TESLeveledList`'s `CompareComponent` (`thiscall`, `RET 4`): whether `other` differs (true when
/// it is no `TESLeveledList`).
pub fn compare_leveled_list(e: &mut Engine, this: u32, other: u32) -> bool {
    let list = as_leveled_list(e, other);
    if list == 0 {
        return true;
    }
    if u8::from(typed_call!(
        FAMILY,
        0x0048_77e0,
        leveled_list::all_levels(e, this)
    )) != u8::from(typed_call!(
        FAMILY,
        0x0048_77e0,
        leveled_list::all_levels(e, list)
    )) {
        return true;
    }
    for slot in [SLOT_FLAG_14, SLOT_FLAG_10] {
        let mine = e.vcall(this, slot, &args![]).u8();
        if mine != e.vcall(list, slot, &args![]).u8() {
            return true;
        }
    }
    if u8::from(typed_call!(
        FAMILY,
        0x0048_78a0,
        leveled_list::use_all(e, this)
    )) != u8::from(typed_call!(
        FAMILY,
        0x0048_78a0,
        leveled_list::use_all(e, list)
    )) {
        return true;
    }
    if e.mem.u32(this.wrapping_add(LIST_WORD_10)) != e.mem.u32(list.wrapping_add(LIST_WORD_10)) {
        return true;
    }
    let mut node = this.wrapping_add(LIST_HEAD);
    let mut other_node = list.wrapping_add(LIST_HEAD);
    if tesform::list_node_empty(e, node) != tesform::list_node_empty(e, other_node) {
        return true;
    }
    if tesform::list_node_empty(e, node) {
        return !tesform::list_node_empty(e, other_node);
    }
    while node != 0 && other_node != 0 {
        let entry = item(e, node);
        let other_entry = item(e, other_node);
        if entry != 0 && other_entry != 0 && entries_differ(e, entry, other_entry) {
            return true;
        }
        node = actor_base_data::node_next(e, node);
        other_node = actor_base_data::node_next(e, other_node);
    }
    node != 0 || other_node != 0
}

// Typed from 00488c50
/// The leveled list's save game (`thiscall`, `RET 4`), when the buffer's change flags have bit 31:
/// the count of non-null entries and, for each, its form id, the fields at +6 and +4 and the
/// keyframe's time (+8; -1.0 without one).
pub fn save_leveled_list(e: &mut Engine, this: u32, buffer: u32) {
    let wanted = e.with_stack(WORD, |e, local| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer, local.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, flags, CHANGED_LIST)
        )
    });
    if !wanted {
        return;
    }
    let mut count = 0u32;
    let start = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = this.wrapping_add(SAVED_LIST);
    while node != 0 {
        let entry = item(e, node);
        if entry != 0 {
            let form = e.mem.u32(entry);
            typed_call!(
                save::FAMILY,
                0x0086_5df0,
                save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(form), 0)
            );
            for field in [ENTRY_FIELD_6, ENTRY_FIELD_4] {
                let at = entry.wrapping_add(field);
                e.call(SAVE_BYTES, &args![buffer, at, FIELD_BYTES, 0u32]);
            }
            let mut time = x87_quiet_bits(e.mem.u32(NO_TIME));
            let keyframe = e.mem.u32(entry.wrapping_add(ENTRY_EXTRA));
            if keyframe != 0 {
                time = x87_store32(e.call(KEYFRAME_GET_TIME, &args![keyframe]).f64());
            }
            e.with_stack(FLOAT_BYTES, |e, local| {
                e.mem.set_u32(local.addr(), time);
                e.call(SAVE_BYTES, &args![buffer, local, FLOAT_BYTES, 0u32]);
            });
            count = count.wrapping_add(1);
        }
        node = actor_base_data::node_next(e, node);
    }
    e.call(FINISH_VARIABLE_SIZED_VALUE, &args![buffer, count, start]);
}
