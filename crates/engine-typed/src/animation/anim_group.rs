//! `TESAnimGroup` (Xbox PDB): what an animation's group is. Its id (a word: the type in the low
//! byte, the weapon in bits 8-11, the movement in bits 12-14, a flag in bit 15) and the type
//! table's columns answer what kind of action it is (an attack, a reload, iron sights, a jump),
//! which the actors' animation and AI ask for every slot of every actor each frame; its times (one
//! float per stage of the group's sections), its notes (16 bytes each: a time, a priority, a weight
//! and a word), its blend frames, parent name and speed; the file name's prefixes; the bone
//! priorities a sequence gives. The note text parser that fills a group when it loads
//! (`005f3a20`) stays translated (load time only), as does `00493800` (kNVSE's).

use super::FAMILY;
use crate::native::{float_precision, Real};
use crate::{crt, dispatch, extra_data, forms, pathing};
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp_chop, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The group's vtable.
const VTABLE: u32 = 0x0104_84e8;
/// The bone priorities (eight bytes from +8).
const PRIORITIES: u32 = 0x8;
/// The group id (`sType`, a word).
const GROUP: u32 = 0x10;
/// The count of times and the times (one float each).
const FRAME_COUNT: u32 = 0x14;
const TIMES: u32 = 0x18;
/// The speed vector (three floats).
const SPEED: u32 = 0x1c;
/// Five bytes cleared by the constructor (+0x28 .. +0x2c): the blend frames at +0x29, the blend
/// out frames at +0x2b.
const FLAG_BYTES: u32 = 0x28;
const BLEND_FRAMES: u32 = 0x29;
const BLEND_OUT_FRAMES: u32 = 0x2b;
const PARENT_NAME: u32 = 0x30;
/// The count of notes and the notes (16 bytes each).
const NOTE_COUNT: u32 = 0x34;
const NOTES: u32 = 0x38;
const NOTE_SIZE: u32 = 0x10;
const NOTE_PRIORITY: u32 = 0x4;
const NOTE_WEIGHT: u32 = 0x8;
const NOTE_WORD: u32 = 0xc;
/// A new note's priority byte.
const NOTE_PRIORITY_DEFAULT: u8 = 0xfa;
/// A controller sequence's item count (+0xc) and its 16-byte interpolator items (+0x14), each with
/// the controlled block's priority byte at +0xd (after the blend index at +0xc).
const ITEM_COUNT: u32 = 0xc;
const ITEMS: u32 = 0x14;
const ITEM_PRIORITY: u32 = 0xd;
/// The size the deleting destructor frees.
const SIZE: u32 = 0x3c;

/// The type table (0x24 bytes a type): its name (+0) and its category (+0xc).
const TYPE_NAMES: u32 = 0x0119_77d8;
const TYPE_CATEGORIES: u32 = 0x0119_77e4;
const TYPE_ROW: u32 = 0x24;
/// The sections' names (0x2c bytes a section, one name a category).
const SECTION_NAMES: u32 = 0x0119_9a50;
const SECTION_ROW: u32 = 0x2c;
/// The movement names (1-3), the weapon names (1-11) and the power armour prefix.
const MOVE_NAMES: u32 = 0x0119_7794;
const WEAPON_NAMES: u32 = 0x0119_77a4;
const PA_PREFIX: u32 = 0x0104_85c4;
/// The eight bone names a sequence gives priorities for.
const PRIORITY_BONES: u32 = 0x0119_9bcc;
/// The note priority's scale (the double 250.0).
const NOTE_PRIORITY_SCALE: u32 = 0x0104_84f0;
/// The zero point the constructor copies into the speed.
const ZERO_POINT: u32 = 0x011f_426c;
/// The invalid group id (its type 0xff).
const NONE: u16 = 0xff;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const STRCHR: u32 = 0x0043_b9d0;
const STRRCHR: u32 = 0x00ec_6e30;
/// The game's log of invalid actions (xNVSE and YUP replace it: by address).
const LOG: u32 = 0x005b_5e40;
const LOG_INDEX_LOW: u32 = 0x0104_8578;
const LOG_INDEX_HIGH: u32 = 0x0104_8528;
const LOG_TIME_NAN: u32 = 0x0104_84f8;
/// A controller sequence's priority for a bone name (`thiscall(sequence, name, 0)`).
const SEQUENCE_PRIORITY: u32 = 0x004e_f9a0;

fn at(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// The type's category (the type table's +0xc), the type the id's low byte.
fn category(e: &Engine, group: u32) -> u32 {
    e.mem
        .u32(TYPE_CATEGORIES.wrapping_add((group & 0xff).wrapping_mul(TYPE_ROW)))
}

/// The type's name (the type table's +0).
fn type_name(e: &Engine, group: u32) -> u32 {
    e.mem
        .u32(TYPE_NAMES.wrapping_add((group & 0xff).wrapping_mul(TYPE_ROW)))
}

/// A note's address.
fn note(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem
        .u32(at(this, NOTES))
        .wrapping_add(index.wrapping_mul(NOTE_SIZE))
}

/// Whether `index` names a note of an allocated array.
fn note_valid(e: &Engine, this: Ptr, index: u32) -> bool {
    index < e.mem.u32(at(this, NOTE_COUNT)) && e.mem.u32(at(this, NOTES)) != 0
}

// Typed from 005f21c0
/// `TESAnimGroup`'s constructor (`thiscall(this, group)`): the base's constructor (`004968b0`), the
/// vtable, the times none, the five flag bytes 0, the speed the zero point (the point's own
/// constructor, `006815c0`, does nothing: in place), the parent name none, [`set_type`], the notes
/// none. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, group: u16) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0049_68b0,
        dispatch::refs::ref_object_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(at(this, TIMES), 0);
    for i in 0..5 {
        e.mem.set_u8(at(this, FLAG_BYTES + i), 0);
    }
    for i in 0..3 {
        let word = e.mem.u32(ZERO_POINT + 4 * i);
        e.mem.set_u32(at(this, SPEED + 4 * i), word);
    }
    e.mem.set_u32(at(this, PARENT_NAME), 0);
    typed_call!(FAMILY, 0x005f_2450, set_type(e, this, u32::from(group)));
    e.mem.set_u32(at(this, NOTES), 0);
    e.mem.set_u32(at(this, NOTE_COUNT), 0);
    this
}

// Typed from 005f22d0
/// `TESAnimGroup`'s destructor (`thiscall(this)`): the vtable, the times and the notes freed and
/// cleared (the note count 0), then the base's destructor (`00496910`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    let times = e.mem.u32(at(this, TIMES));
    e.call(OPERATOR_DELETE, &args![times]);
    e.mem.set_u32(at(this, TIMES), 0);
    let notes = e.mem.u32(at(this, NOTES));
    e.call(OPERATOR_DELETE, &args![notes]);
    e.mem.set_u32(at(this, NOTES), 0);
    e.mem.set_u32(at(this, NOTE_COUNT), 0);
    typed_call!(
        dispatch::FAMILY,
        0x0049_6910,
        dispatch::refs::ref_object_drop(e, this.cast())
    );
}

// Typed from 005f22a0
/// The deleting destructor (`thiscall(this, flags)`): [`destruct`], then the sized free of its
/// 0x3c bytes (`00aa1460`) when bit 0 of `flags` is set. Returns `this`.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005f_22d0, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 005f2450
/// The group id set (`thiscall(this, group)`, the id a word): the count of times is the number of
/// the type's category's section names (up to five) before the first empty one; the old times are
/// freed and the new ones allocated and zeroed (none for a count of 0).
pub fn set_type(e: &mut Engine, this: Ptr, group: u32) {
    let group = group & 0xffff;
    e.mem.set_u16(at(this, GROUP), group as u16);
    let column = category(e, group).wrapping_mul(4);
    let mut count = 0u32;
    while count < 5 {
        let name = e.mem.u32(
            SECTION_NAMES
                .wrapping_add(count * SECTION_ROW)
                .wrapping_add(column),
        );
        if e.mem.u8(name) == 0 {
            break;
        }
        count += 1;
    }
    e.mem.set_u32(at(this, FRAME_COUNT), count);
    let old = e.mem.u32(at(this, TIMES));
    if old != 0 {
        e.call(OPERATOR_DELETE, &args![old]);
    }
    if e.mem.u32(at(this, FRAME_COUNT)) == 0 {
        e.mem.set_u32(at(this, TIMES), 0);
        return;
    }
    // The byte count saturates at 0xffffffff on overflow (`SETO`, `NEG`, `OR`).
    let bytes = e.mem.u32(at(this, FRAME_COUNT)).saturating_mul(4);
    let times = e.call(OPERATOR_NEW, &args![bytes]).u32();
    e.mem.set_u32(at(this, TIMES), times);
    let (times, size) = (
        e.mem.u32(at(this, TIMES)),
        e.mem.u32(at(this, FRAME_COUNT)) << 2,
    );
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(times), 0, size)
    );
}

/// New notes from `from` to the count: time 0, priority 0xfa, weight 1, word 0.
fn clear_notes(e: &mut Engine, this: Ptr, from: u32) {
    let mut i = from;
    while i < e.mem.u32(at(this, NOTE_COUNT)) {
        let n = note(e, this, i);
        e.mem.set_u32(n.wrapping_add(NOTE_WORD), 0);
        e.mem.set_u32(n, 0);
        e.mem
            .set_u8(n.wrapping_add(NOTE_PRIORITY), NOTE_PRIORITY_DEFAULT);
        e.mem.set_u32(n.wrapping_add(NOTE_WEIGHT), 1.0f32.to_bits());
        i += 1;
    }
}

// Typed from 005f2820
/// The note count set (`thiscall(this, count)`): 0 frees the notes; from none, a new array of new
/// notes; otherwise the old notes are copied aside, the array reallocated (`0042f5d0`), the old
/// ones (up to the new count) copied back and the copy freed, the added ones new.
pub fn set_note_count(e: &mut Engine, this: Ptr, count: u32) {
    let old_count = e.mem.u32(at(this, NOTE_COUNT));
    e.mem.set_u32(at(this, NOTE_COUNT), count);
    if e.mem.u32(at(this, NOTE_COUNT)) == 0 {
        let notes = e.mem.u32(at(this, NOTES));
        e.call(OPERATOR_DELETE, &args![notes]);
        e.mem.set_u32(at(this, NOTES), 0);
        return;
    }
    if old_count == 0 {
        let bytes = e.mem.u32(at(this, NOTE_COUNT)) << 4;
        let notes = e.call(OPERATOR_NEW, &args![bytes]).u32();
        e.mem.set_u32(at(this, NOTES), notes);
        clear_notes(e, this, 0);
        return;
    }
    let old_bytes = old_count << 4;
    let kept = e.call(OPERATOR_NEW, &args![old_bytes]).u32();
    let notes = e.mem.u32(at(this, NOTES));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(kept), Ptr::new(notes), old_bytes)
    );
    let (notes, bytes) = (
        e.mem.u32(at(this, NOTES)),
        e.mem.u32(at(this, NOTE_COUNT)) << 4,
    );
    let notes = typed_call!(
        extra_data::FAMILY,
        0x0042_f5d0,
        extra_data::arrays::reallocate(e, notes, bytes)
    );
    e.mem.set_u32(at(this, NOTES), notes);
    let copied = old_count.min(e.mem.u32(at(this, NOTE_COUNT)));
    let notes = e.mem.u32(at(this, NOTES));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(notes), Ptr::new(kept), copied << 4)
    );
    e.call(OPERATOR_DELETE, &args![kept]);
    clear_notes(e, this, old_count);
}

// Typed from 005f29f0
/// A note's time set (`thiscall(this, index, time)`) for a note of an allocated array, through
/// `FLD`/`FSTP` (a signalling NaN is stored quiet).
pub fn set_note_time(e: &mut Engine, this: Ptr, index: u32, time: f32) {
    if note_valid(e, this, index) {
        let n = note(e, this, index);
        e.mem.set_u32(n, x87_quiet_bits(time.to_bits()));
    }
}

// Typed from 005f2a30
/// A note's word set (`thiscall(this, index, word)`) for a note of an allocated array.
pub fn set_note_word(e: &mut Engine, this: Ptr, index: u32, word: u32) {
    if note_valid(e, this, index) {
        let n = note(e, this, index);
        e.mem.set_u32(n.wrapping_add(NOTE_WORD), word);
    }
}

// Typed from 005f2a70
/// A note's priority and weight set (`thiscall(this, index, priority, weight)`, the weight's word
/// copied): the index may equal the count (`JBE`), the array allocated.
pub fn set_note_priority_weight(e: &mut Engine, this: Ptr, index: u32, priority: u8, weight: u32) {
    if index <= e.mem.u32(at(this, NOTE_COUNT)) && e.mem.u32(at(this, NOTES)) != 0 {
        let n = note(e, this, index);
        e.mem.set_u8(n.wrapping_add(NOTE_PRIORITY), priority);
        let n = note(e, this, index);
        e.mem.set_u32(n.wrapping_add(NOTE_WEIGHT), weight);
    }
}

// Typed from 005f2ac0
/// A note's priority from a float (`thiscall(this, index, value)`) for a note of an allocated
/// array: the value times 250 (the double at `010484f0`, rounded at the thread's precision),
/// truncated to an integer (`FISTP` under a chopping control word; NaN and out of range give the
/// integer indefinite, whose low byte is 0), its low byte.
pub fn set_note_priority(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    if !note_valid(e, this, index) {
        return;
    }
    let scale = f64::from_bits(e.mem.u64(NOTE_PRIORITY_SCALE));
    let product = if float_precision() {
        f64::from(f32::load(value.to_bits()) * f32::narrow(scale))
    } else {
        f64::from(value) * scale
    };
    let byte = fistp_chop(product).to_le_bytes()[0];
    let n = note(e, this, index);
    e.mem.set_u8(n.wrapping_add(NOTE_PRIORITY), byte);
}

// Typed from 005f2b20
/// A note's weight set (`thiscall(this, index, weight)`) for a note of an allocated array, through
/// `FLD`/`FSTP` (a signalling NaN is stored quiet).
pub fn set_note_weight(e: &mut Engine, this: Ptr, index: u32, weight: u32) {
    if note_valid(e, this, index) {
        let n = note(e, this, index);
        e.mem
            .set_u32(n.wrapping_add(NOTE_WEIGHT), x87_quiet_bits(weight));
    }
}

// Typed from 005f3740
/// A time set (`thiscall(this, index, time)`): false without times or for an index past the
/// count; else the time stored through `FLD`/`FSTP` (quiet) and true.
pub fn set_time(e: &mut Engine, this: Ptr, index: u32, time: f32) -> bool {
    let times = e.mem.u32(at(this, TIMES));
    if times == 0 || index >= e.mem.u32(at(this, FRAME_COUNT)) {
        return false;
    }
    e.mem.set_u32(
        times.wrapping_add(index.wrapping_mul(4)),
        x87_quiet_bits(time.to_bits()),
    );
    true
}

// Typed from 005f3780
/// A time (`thiscall(this, index)`, in `ST0`): 0 after logging a negative index or one past the
/// count (with the type's name and the id), 0 without times, 0 after logging a NaN time (the C
/// runtime's `_isnan`, in place), else the time.
pub fn time_at(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    let group = u32::from(e.mem.u16(at(this, GROUP)));
    if (index as i32) < 0 {
        let name = type_name(e, group);
        e.call(LOG, &args![LOG_INDEX_LOW, index, name, group]);
        return 0.0;
    }
    let count = e.mem.u32(at(this, FRAME_COUNT));
    if index >= count {
        let name = type_name(e, group);
        e.call(LOG, &args![LOG_INDEX_HIGH, index, count, name, group]);
        return 0.0;
    }
    let times = e.mem.u32(at(this, TIMES));
    if times == 0 {
        return 0.0;
    }
    let time = f32::from_bits(e.mem.u32(times.wrapping_add(index.wrapping_mul(4))));
    if time.is_nan() {
        e.call(LOG, &args![LOG_TIME_NAN, index, group]);
        return 0.0;
    }
    time
}

// Typed from 005f2370
/// A group id from its parts (`cdecl(movement, weapon, type, flag)`): `type + movement << 12 +
/// flag << 15` in the word's upper half, its low half plus `weapon << 8` in the lower (`MOV
/// AX,DX`).
pub fn pack(_e: &mut Engine, movement: u32, weapon: u32, group: u32, flag: u8) -> u32 {
    let sum = (u32::from(flag) << 15)
        .wrapping_add(movement << 12)
        .wrapping_add(group);
    let low = (weapon << 8).wrapping_add(sum) & 0xffff;
    (sum & 0xffff_0000) | low
}

// Typed from 005f23c0
/// The movement of a group id (`cdecl(group)`): bits 12-14.
pub fn movement_of(_e: &mut Engine, group: u16) -> u32 {
    (u32::from(group) & 0x7000) >> 12
}

// Typed from 005f2400
/// The weapon of a group id (`cdecl(group)`): bits 8-11.
pub fn weapon_of(_e: &mut Engine, group: u16) -> u32 {
    (u32::from(group) & 0xf00) >> 8
}

// Typed from 005f2440
/// The type of a group id (`cdecl(group)`): its low byte.
pub fn type_of(_e: &mut Engine, group: u16) -> u32 {
    u32::from(group) & 0xff
}

// Typed from 005f23a0
/// The group's movement (`thiscall(this)`): [`movement_of`] its id.
pub fn movement(e: &mut Engine, this: Ptr) -> u32 {
    (u32::from(e.mem.u16(at(this, GROUP))) & 0x7000) >> 12
}

// Typed from 005f23e0
/// The group's weapon (`thiscall(this)`): [`weapon_of`] its id.
pub fn weapon(e: &mut Engine, this: Ptr) -> u32 {
    (u32::from(e.mem.u16(at(this, GROUP))) & 0xf00) >> 8
}

// Typed from 005f2420
/// The group's type (`thiscall(this)`): [`type_of`] its id.
pub fn kind(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(at(this, GROUP))) & 0xff
}

// Typed from 005f2610
/// Whether a category is 9 (`cdecl(category)`).
pub fn category_is_9(_e: &mut Engine, category: u32) -> bool {
    category == 9
}

// Typed from 005f26b0
/// Whether a category is 6 (`cdecl(category)`).
pub fn category_is_6(_e: &mut Engine, category: u32) -> bool {
    category == 6
}

// Typed from 005f25a0
/// Whether a category is 5 to 9 (`cdecl(category)`, signed).
pub fn category_5_to_9(_e: &mut Engine, category: i32) -> bool {
    (5..=9).contains(&category)
}

// Typed from 005f2700
/// Whether a type is a reload's, 0xb1 to 0xc7 (`cdecl(type)`, signed).
pub fn is_reload_type(_e: &mut Engine, ty: i32) -> bool {
    (0xb1..=0xc7).contains(&ty)
}

// Typed from 005f25d0
/// Whether a group id's category is 9 (`cdecl(group)`): false for the id 0xff.
pub fn category_9(e: &mut Engine, group: u16) -> bool {
    group != NONE && category(e, u32::from(group)) == 9
}

// Typed from 005f26c0
/// Whether the group's type is 0x5c to 0x65 (`thiscall(this)`).
pub fn kind_5c_to_65(e: &mut Engine, this: Ptr) -> bool {
    let ty = u32::from(e.mem.u16(at(this, GROUP))) & 0xff;
    (0x5c..=0x65).contains(&ty)
}

// Typed from 005f2540
/// Whether a group id is an attack's (`cdecl(group)`): not for type 0xff; true for types 0x4a to
/// 0x4f; else whether its category is 5 to 9.
pub fn is_attack(e: &mut Engine, group: u16) -> bool {
    let ty = u32::from(group) & 0xff;
    if ty == 0xff {
        return false;
    }
    if (0x4a..=0x4f).contains(&ty) {
        return true;
    }
    (5..=9).contains(&(category(e, ty) as i32))
}

// Typed from 005f2630
/// Whether a group id is an aim's (`cdecl(group)`): false for the id 0xff; its type 0x11 to 0x16.
pub fn is_aim(_e: &mut Engine, group: u16) -> bool {
    group != NONE && (0x11..=0x16).contains(&(u32::from(group) & 0xff))
}

// Typed from 005f2670
/// Whether a group id's category is 6 (`cdecl(group)`): false for the id 0xff.
pub fn category_6(e: &mut Engine, group: u16) -> bool {
    group != NONE && category(e, u32::from(group)) == 6
}

// Typed from 005f2720
/// Whether a group id is an iron sights one (`cdecl(group)`): false for the id 0xff; else
/// [`is_iron_sights_type`] of its type.
pub fn is_iron_sights(_e: &mut Engine, group: u16) -> bool {
    group != NONE && iron_sights(u32::from(group) & 0xff)
}

/// The iron sights types (the exe's byte table at `005f2790`, 60 types): 0x14 to 0x16, then the
/// first three of every six from 0x1d to 0x5b and from 0x69 to 0x95.
fn iron_sights(ty: u32) -> bool {
    match ty {
        0x14..=0x16 => true,
        0x1d..=0x5b => (ty - 0x1d) % 6 < 3,
        0x69..=0x95 => (ty - 0x69) % 6 < 3,
        _ => false,
    }
}

// Typed from 005f2750
/// Whether a type is an iron sights one (`cdecl(type)`).
pub fn is_iron_sights_type(_e: &mut Engine, ty: u32) -> bool {
    iron_sights(ty)
}

// Typed from 005f4b70
/// The blend frames set (`thiscall(this, frames)`, +0x29).
pub fn set_blend_frames(e: &mut Engine, this: Ptr, frames: u8) {
    e.mem.set_u8(at(this, BLEND_FRAMES), frames);
}

// Typed from 005f4b90
/// The blend out frames set (`thiscall(this, frames)`, +0x2b).
pub fn set_blend_out_frames(e: &mut Engine, this: Ptr, frames: u8) {
    e.mem.set_u8(at(this, BLEND_OUT_FRAMES), frames);
}

// Typed from 005f4bb0
/// The parent name set (`thiscall(this, name)`, +0x30).
pub fn set_parent_name(e: &mut Engine, this: Ptr, name: u32) {
    e.mem.set_u32(at(this, PARENT_NAME), name);
}

// Typed from 005f4bd0
/// A controller sequence's item priority set (`thiscall(sequence, index, priority)`) for an index
/// below the item count: the note parser copies `Bip01`'s priority to `Bip01 NonAccum`'s item.
pub fn set_item_priority(e: &mut Engine, this: Ptr, index: u32, priority: u8) {
    if index < e.mem.u32(at(this, ITEM_COUNT)) {
        let items = e.mem.u32(at(this, ITEMS));
        e.mem.set_u8(
            items
                .wrapping_add(index.wrapping_mul(0x10))
                .wrapping_add(ITEM_PRIORITY),
            priority,
        );
    }
}

// Typed from 005f4c00
/// A controller sequence's item priority (`thiscall(sequence, index)`): 0xff for an index not below
/// the item count.
pub fn item_priority(e: &mut Engine, this: Ptr, index: u32) -> u8 {
    if index >= e.mem.u32(at(this, ITEM_COUNT)) {
        return 0xff;
    }
    let items = e.mem.u32(at(this, ITEMS));
    e.mem.u8(items
        .wrapping_add(index.wrapping_mul(0x10))
        .wrapping_add(ITEM_PRIORITY))
}

// Typed from 005f4c40
/// The speed set (`thiscall(this, point)`): the point's three words copied to +0x1c.
pub fn set_speed(e: &mut Engine, this: Ptr, point: Ptr) {
    for i in 0..3 {
        let word = e.mem.u32(point.addr().wrapping_add(4 * i));
        e.mem.set_u32(at(this, SPEED + 4 * i), word);
    }
}

// Typed from 005f4c70
/// The speed's length (`thiscall(this)`, in `ST0`): `NiPoint3::Length` of +0x1c.
pub fn speed_length(e: &mut Engine, this: Ptr) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, Ptr::new(at(this, SPEED)))
    )
}

// Typed from 005f4c90
/// The speed (`thiscall(this, out)`): its three words copied to `out`, which it returns.
pub fn speed(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    for i in 0..3 {
        let word = e.mem.u32(at(this, SPEED + 4 * i));
        e.mem.set_u32(out.addr().wrapping_add(4 * i), word);
    }
    out
}

// Typed from 005f4cc0
/// Whether a group id's type is 0, 1 or 0xaa (`cdecl(group)`).
pub fn is_idle_type(_e: &mut Engine, group: u16) -> bool {
    matches!(u32::from(group) & 0xff, 0 | 1 | 0xaa)
}

// Typed from 005f4d00
/// `TESAnimGroup::FillPriorityArray` (Xbox PDB; `thiscall(this, sequence)`): for each of the eight
/// bone names that is set, the sequence's priority for it (`004ef9a0`) into the byte at +8 + i.
pub fn fill_priorities(e: &mut Engine, this: Ptr, sequence: Ptr) {
    for i in 0..8u32 {
        let name = e.mem.u32(PRIORITY_BONES + 4 * i);
        if name != 0 {
            let name = e.mem.u32(PRIORITY_BONES + 4 * i);
            let priority = e
                .call(SEQUENCE_PRIORITY, &args![sequence, name, 0u32])
                .u32();
            e.mem
                .set_u8(at(this, PRIORITIES + i), priority.to_le_bytes()[0]);
        }
    }
}

// Typed from 005f3870
/// The next line of a text (`cdecl(text)`): after the next line feed (`strchr`, by address) and
/// the carriage returns and line feeds that follow; null without one or at the text's end.
pub fn next_line(e: &mut Engine, text: Ptr) -> Ptr {
    let mut p = e.call(STRCHR, &args![text, 10u32]).u32();
    while p != 0 && matches!(e.mem.u8(p), b'\r' | b'\n') {
        p = p.wrapping_add(1);
    }
    if p == 0 || e.mem.u8(p) == 0 {
        Ptr::NULL
    } else {
        Ptr::new(p)
    }
}

/// `strlen` of a string (the forms family's).
fn length(e: &mut Engine, text: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0044_a670,
        forms::debug_string::text_length(e, text)
    )
}

/// Whether `text` starts with the name at `table + 4 * index` (`_strnicmp` over the name's
/// length, the C runtime family's).
fn starts_with(e: &mut Engine, text: u32, table: u32, index: u32) -> bool {
    let name = e.mem.u32(table + 4 * index);
    let n = length(e, name);
    let name = e.mem.u32(table + 4 * index);
    typed_call!(
        crt::FAMILY,
        0x00ec_7ec0,
        crt::string::strnicmp(e, text, name, n)
    ) == 0
}

// Typed from 005f38d0
/// The movement, weapon and power armour prefix of an animation's file name (`cdecl(name,
/// &movement, &weapon, &prefixed)`): all 0, and nothing more without a backslash (`strrchr`, by
/// address); after the last one, the power armour prefix (skipped when there), then the first
/// movement name (1-3) it starts with (skipped too), then the first weapon name (1-11).
pub fn parse_file_name(e: &mut Engine, name: Ptr, movement: Ptr, weapon: Ptr, prefixed: Ptr) {
    let slash = e.call(STRRCHR, &args![name, 0x5cu32]).u32();
    e.mem.set_u8(prefixed.addr(), 0);
    e.mem.set_u32(movement.addr(), 0);
    e.mem.set_u32(weapon.addr(), 0);
    if slash == 0 {
        return;
    }
    let mut cursor = slash.wrapping_add(1);
    let n = length(e, PA_PREFIX);
    if typed_call!(
        crt::FAMILY,
        0x00ec_7ec0,
        crt::string::strnicmp(e, cursor, PA_PREFIX, n)
    ) == 0
    {
        e.mem.set_u8(prefixed.addr(), 1);
        cursor = cursor.wrapping_add(length(e, PA_PREFIX));
    }
    for i in 1..4u32 {
        if starts_with(e, cursor, MOVE_NAMES, i) {
            e.mem.set_u32(movement.addr(), i);
            let name = e.mem.u32(MOVE_NAMES + 4 * i);
            cursor = cursor.wrapping_add(length(e, name));
            break;
        }
    }
    for i in 1..12u32 {
        if starts_with(e, cursor, WEAPON_NAMES, i) {
            e.mem.set_u32(weapon.addr(), i);
            break;
        }
    }
}
