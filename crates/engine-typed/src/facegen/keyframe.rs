//! `BSFaceGenKeyframe` (0xc bytes: vtable, `eType` +4, `fTime` +8) and `BSFaceGenKeyframeMultiple`
//! (0x14 bytes: plus `pQuantities` +0xc, `iNumQuantities` +0x10): a face's array of morph weights,
//! which `BSFaceGenAnimationData::Update` moves toward its targets, copies and merges for every head
//! every frame, and the keyframe lists hold copies of. The translations make a call by address for
//! every weight they read or write (the folded getter `005dd4e0`, the setter `0064a4d0`, the count
//! `0044edb0`) and a virtual call for every validity test; here those are direct (`typed_call!`), and
//! the class's own virtual functions are called directly when the slot holds them (any other target
//! is called as the exe calls it).
//!
//! Here: the weight getter, setter and count; the base class's constructor, destructors, type and
//! time (`GetTime` `00488d50` is a folded body: every caller of the address gets it); the multiple
//! keyframe's constructors (`0064eb60`, the copy `0064ec10`), destructors, assignment (`0064fcd0`),
//! `ResetQuantityArray`, `ClearData`, `SetToZero`, `IsEmpty`, `CreateCopy`, `AddToList`, the copy,
//! compare, strength, availability, the move toward a target with its two settings (`0064fb10`,
//! `0064fb50`) and the two merges (`0064eea0`, `0064f0b0`). `operator new` and `delete`, the
//! manager's array fills (`00653dc0`, `00653e20`) and the list's item and add (`007b5370`,
//! `004ed8c0`) stay calls by address.
//!
//! The translations of `AddToList` and the multiple keyframe's scalar deleting destructor also take
//! notes for the speech diagnostic (`NV_SPEECH_CHECK`, not exe behaviour); while this family is on
//! they take none here (`NV_TYPED=facegen:off` for them).
//!
//! Native floats (ADR-0014's float rule): the compares are exact in any width; a result that is one
//! operation on two floats, stored, is plain `f32`; the three chains (`UpdateToTarget`'s step and the
//! two merges' blends) run in `f64`, each step rounded to the running thread's precision with the
//! x87's exponent range ([`x87_step`]), and are stored once, where the exe stores them.

use super::FAMILY;
use crate::native::{float_precision, round_to_24_bits, to_float};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, Engine};

/// The fields.
const TYPE: u32 = 0x4;
const TIME: u32 = 0x8;
const QUANTITIES: u32 = 0xc;
const COUNT: u32 = 0x10;
/// The vtables: `BSFaceGenKeyframe`'s and `BSFaceGenKeyframeMultiple`'s.
const KEYFRAME_VTABLE: u32 = 0x0106_53fc;
const MULTIPLE_VTABLE: u32 = 0x0106_544c;
/// The virtual slots: the scalar deleting destructor (+0), `GetType` (+0x4), `SetType` (+0x8),
/// `GetTime` (+0xc), `SetTime` (+0x10), `Compare` (+0x2c), `GetStrength` (+0x30), `IsMultiple`
/// (+0x44), `IsValidQuantity` (+0x4c), `ResetQuantityArray` (+0x50); and this class's own functions
/// in them.
const SLOT_DELETE: u32 = 0x0;
const SLOT_GET_TYPE: u32 = 0x4;
const SLOT_SET_TYPE: u32 = 0x8;
const SLOT_GET_TIME: u32 = 0xc;
const SLOT_SET_TIME: u32 = 0x10;
const SLOT_COMPARE: u32 = 0x2c;
const SLOT_GET_STRENGTH: u32 = 0x30;
const SLOT_IS_MULTIPLE: u32 = 0x44;
const SLOT_IS_VALID_QUANTITY: u32 = 0x4c;
const SLOT_RESET_QUANTITY_ARRAY: u32 = 0x50;
const OWN_DELETE: u32 = 0x0064_ebe0;
const OWN_SET_TYPE: u32 = 0x0064_eb00;
const OWN_GET_TIME: u32 = 0x0048_8d50;
const OWN_SET_TIME: u32 = 0x0064_eb30;
const OWN_RESET_QUANTITY_ARRAY: u32 = 0x0064_fc00;
const OWN_COMPARE: u32 = 0x0064_f690;
const OWN_GET_STRENGTH: u32 = 0x0064_f760;
const OWN_IS_VALID_QUANTITY: u32 = 0x0064_fb90;
/// `FLT_MAX` (the exe compares with it as a double, `010231b0`, and stores the float `01016970`;
/// both are `f32::MAX`), the merge's tolerance 0.001 (float, `01017d00`). The exe's 0.0 and 1.0
/// doubles (`01012060`, `01012070`) are the literals.
const TOLERANCE: u32 = 0x0101_7d00;
/// The nearly-equal test (`0040eb10`, cdecl, three floats), by address.
const NEARLY_EQUAL: u32 = 0x0040_eb10;
/// `operator new` and `operator delete` (cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The manager's fills (cdecl, not native yet): `00653dc0` (array, count, flag: zeros with the flag,
/// else `FLT_MAX`) and `SetToZero` (`00653e20`: array, count).
const FILL: u32 = 0x0065_3dc0;
const SET_TO_ZERO: u32 = 0x0065_3e20;
/// The keyframe list's item at its head (`007b5370`, its slot's address) and its add (`004ed8c0`,
/// the address of the item's word), both `thiscall`.
const LIST_ITEM: u32 = 0x007b_5370;
const LIST_ADD: u32 = 0x004e_d8c0;
/// The settings `UpdateToTarget`'s step reads (`00403e20` gives a float setting's address).
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_OFFSET: u32 = 0x011d_57c4;
const SETTING_SCALE: u32 = 0x011d_577c;

// Typed from 005dd4e0
/// Element `index` of the float array (`thiscall(this, index)`: pointer at +0xc, count at +0x10), or
/// 0.0 when the index is out of range (unsigned). A folded body: every caller of the address gets it.
pub fn quantity(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    let t = this.addr();
    if index < e.mem.u32(t.wrapping_add(COUNT)) {
        let data = e.mem.u32(t.wrapping_add(QUANTITIES));
        e.mem.f32(data.wrapping_add(index.wrapping_mul(4)))
    } else {
        0.0
    }
}

// Typed from 0064a4d0
/// Sets weight `index` to `value` (`thiscall(this, index, value)`): false when the index is out of
/// range or the value already equal (a NaN never is), true after storing it (quieted, as `FSTP`).
pub fn set_quantity(e: &mut Engine, this: Ptr, index: u32, value: f32) -> bool {
    let t = this.addr();
    if index >= e.mem.u32(t.wrapping_add(COUNT)) {
        return false;
    }
    let slot = e
        .mem
        .u32(t.wrapping_add(QUANTITIES))
        .wrapping_add(index.wrapping_mul(4));
    if value == e.mem.f32(slot) {
        return false;
    }
    e.mem.set_u32(slot, x87_quiet_bits(value.to_bits()));
    true
}

// Typed from 0044edb0
/// The word at +0x10 (`thiscall`): a keyframe's weight count. A folded body: every caller of the
/// address gets it.
pub fn word_at_10(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(COUNT))
}

#[inline(always)]
fn get(e: &mut Engine, keyframe: u32, index: u32) -> f32 {
    typed_call!(FAMILY, 0x005d_d4e0, quantity(e, Ptr::new(keyframe), index))
}

#[inline(always)]
fn set(e: &mut Engine, keyframe: u32, index: u32, value: f32) -> u8 {
    u8::from(typed_call!(
        FAMILY,
        0x0064_a4d0,
        set_quantity(e, Ptr::new(keyframe), index, value)
    ))
}

#[inline(always)]
fn count(e: &mut Engine, keyframe: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_edb0, word_at_10(e, Ptr::new(keyframe)))
}

/// Weight `index` read in place.
#[inline(always)]
fn weight_at(e: &Engine, keyframe: u32, index: u32) -> f32 {
    let array = e.mem.u32(keyframe.wrapping_add(QUANTITIES));
    e.mem.f32(array.wrapping_add(index.wrapping_mul(4)))
}

/// `IsValidQuantity` (+0x4c): this class's directly when the slot holds it.
fn valid(e: &mut Engine, keyframe: u32, index: u32) -> bool {
    if crate::slot_target(e, keyframe, SLOT_IS_VALID_QUANTITY) == OWN_IS_VALID_QUANTITY {
        typed_call!(
            FAMILY,
            0x0064_fb90,
            is_valid_quantity(e, Ptr::new(keyframe), index)
        )
    } else {
        e.vcall(keyframe, SLOT_IS_VALID_QUANTITY, &args![index])
            .bool()
    }
}

/// `other` when it is a multiple keyframe (+0x44), else null.
fn as_multiple(e: &mut Engine, other: u32) -> u32 {
    if other != 0 && e.vcall(other, SLOT_IS_MULTIPLE, &[]).bool() {
        other
    } else {
        0
    }
}

/// Whether `other` has this keyframe's type and weight count.
fn same_shape(e: &mut Engine, this: u32, other: u32) -> bool {
    let first = e.vcall(this, SLOT_GET_TYPE, &[]).u32();
    let second = e.vcall(other, SLOT_GET_TYPE, &[]).u32();
    first == second && count(e, this) == count(e, other)
}

/// `GetTime` (+0xc, `ST0`): this class's directly when the slot holds it.
fn time_of(e: &mut Engine, keyframe: u32) -> f64 {
    if crate::slot_target(e, keyframe, SLOT_GET_TIME) == OWN_GET_TIME {
        typed_call!(FAMILY, 0x0048_8d50, get_time(e, Ptr::new(keyframe)))
    } else {
        e.vcall(keyframe, SLOT_GET_TIME, &[]).f64()
    }
}

/// `SetTime` (+0x10): this class's directly when the slot holds it.
fn set_time_of(e: &mut Engine, keyframe: u32, time: f32) {
    if crate::slot_target(e, keyframe, SLOT_SET_TIME) == OWN_SET_TIME {
        typed_call!(FAMILY, 0x0064_eb30, set_time(e, Ptr::new(keyframe), time));
    } else {
        e.vcall(keyframe, SLOT_SET_TIME, &args![time]);
    }
}

/// `SetType` (+0x8): this class's directly when the slot holds it.
fn set_type_of(e: &mut Engine, keyframe: u32, kind: u32) {
    if crate::slot_target(e, keyframe, SLOT_SET_TYPE) == OWN_SET_TYPE {
        typed_call!(FAMILY, 0x0064_eb00, set_type(e, Ptr::new(keyframe), kind));
    } else {
        e.vcall(keyframe, SLOT_SET_TYPE, &args![kind]);
    }
}

/// `ResetQuantityArray` (+0x50): this class's directly when the slot holds it.
fn reset_array_of(e: &mut Engine, keyframe: u32, count: u32, flag: u8) {
    if crate::slot_target(e, keyframe, SLOT_RESET_QUANTITY_ARRAY) == OWN_RESET_QUANTITY_ARRAY {
        typed_call!(
            FAMILY,
            0x0064_fc00,
            reset_quantity_array(e, Ptr::new(keyframe), count, flag)
        );
    } else {
        e.vcall(
            keyframe,
            SLOT_RESET_QUANTITY_ARRAY,
            &args![count, u32::from(flag)],
        );
    }
}

/// The scalar deleting destructor (+0) with 1: this class's directly when the slot holds it.
fn delete_of(e: &mut Engine, keyframe: u32) {
    if crate::slot_target(e, keyframe, SLOT_DELETE) == OWN_DELETE {
        typed_call!(
            FAMILY,
            0x0064_ebe0,
            delete_multiple(e, Ptr::new(keyframe), 1u32)
        );
    } else {
        e.vcall(keyframe, SLOT_DELETE, &args![1u32]);
    }
}

/// A new copy of the multiple keyframe `source` (0x14 bytes, the copy constructor), or null when
/// the allocation fails.
fn new_copy(e: &mut Engine, source: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0064_ec10,
            construct_copy(e, Ptr::new(block), source)
        )
        .addr()
    }
}

// Typed from 00488d50
/// `BSFaceGenKeyframe::GetTime` (`thiscall(this)`): the float at +8, loaded (`ST0`). A folded body:
/// every caller of the address gets it.
pub fn get_time(e: &mut Engine, this: Ptr) -> f64 {
    f64::from(e.mem.f32(this.addr().wrapping_add(TIME)))
}

// Typed from 0064ea80
/// `BSFaceGenKeyframe`'s constructor (`thiscall(this, kind)`, `RET 4`): its vtable, the type and a
/// time of 0. Returns `this`.
pub fn construct_base(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, KEYFRAME_VTABLE);
    e.mem.set_u32(t.wrapping_add(TYPE), kind);
    e.mem.set_u32(t.wrapping_add(TIME), 0);
    this
}

// Typed from 0064eab0
/// `BSFaceGenKeyframe`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`): the
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn delete_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0064_eae0, destroy_base(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0064eae0
/// `BSFaceGenKeyframe`'s destructor body (`thiscall(this)`): its vtable.
pub fn destroy_base(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), KEYFRAME_VTABLE);
}

// Typed from 0064eb00
/// `BSFaceGenKeyframe::SetType` (`thiscall(this, kind)`, `RET 4`): sets the type; whether it
/// changed.
pub fn set_type(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let field = this.addr().wrapping_add(TYPE);
    if kind == e.mem.u32(field) {
        return false;
    }
    e.mem.set_u32(field, kind);
    true
}

// Typed from 0064eb30
/// `BSFaceGenKeyframe::SetTime` (`thiscall(this, time)`, `RET 4`): sets the time (quieted, as
/// `FSTP`) unless it equals `time` (a NaN never does); whether it changed.
pub fn set_time(e: &mut Engine, this: Ptr, time: f32) -> bool {
    let field = this.addr().wrapping_add(TIME);
    if e.mem.f32(field) == time {
        return false;
    }
    e.mem.set_u32(field, x87_quiet_bits(time.to_bits()));
    true
}

// Typed from 0064eb60
/// `BSFaceGenKeyframeMultiple`'s constructor (`thiscall(this, kind, count)`, `RET 8`): the base with
/// `kind`, its vtable, no weights, then `ResetQuantityArray(count, 1)`. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, kind: u32, count: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0064_ea80, construct_base(e, this, kind));
    e.mem.set_u32(t, MULTIPLE_VTABLE);
    e.mem.set_u32(t.wrapping_add(QUANTITIES), 0);
    e.mem.set_u32(t.wrapping_add(COUNT), 0);
    typed_call!(
        FAMILY,
        0x0064_fc00,
        reset_quantity_array(e, this, count, 1u8)
    );
    this
}

// Typed from 0064ebe0
/// `BSFaceGenKeyframeMultiple`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`): the
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Returns `this`. The
/// translation's speech diagnostic notes (a keyframe deleted while listed) are not taken here.
pub fn delete_multiple(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0064_ed00, destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0064ec10
/// `BSFaceGenKeyframeMultiple`'s copy constructor (`thiscall(this, other)`, `RET 4`): the base with
/// type -1, the vtable, `other`'s type and time (this class's `SetType` and `SetTime`, called
/// directly as the exe does), a weight array of `other`'s count (`ResetQuantityArray(count, 1)`) and
/// each of its weights. Returns `this`.
pub fn construct_copy(e: &mut Engine, this: Ptr, other: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0064_ea80, construct_base(e, this, 0xffff_ffff));
    e.mem.set_u32(t, MULTIPLE_VTABLE);
    let kind = e.vcall(other, SLOT_GET_TYPE, &[]).u32();
    typed_call!(FAMILY, 0x0064_eb00, set_type(e, this, kind));
    let time = to_float(time_of(e, other));
    typed_call!(FAMILY, 0x0064_eb30, set_time(e, this, time));
    e.mem.set_u32(t.wrapping_add(QUANTITIES), 0);
    e.mem.set_u32(t.wrapping_add(COUNT), 0);
    let n = count(e, other);
    typed_call!(FAMILY, 0x0064_fc00, reset_quantity_array(e, this, n, 1u8));
    let mut i = 0u32;
    while i < e.mem.u32(t.wrapping_add(COUNT)) {
        let value = get(e, other, i);
        set(e, t, i, value);
        i += 1;
    }
    this
}

// Typed from 0064ed00
/// `BSFaceGenKeyframeMultiple`'s destructor body (`thiscall(this)`): the vtable,
/// `ResetQuantityArray(0, 1)` (which frees the array), then the base's destructor body.
pub fn destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MULTIPLE_VTABLE);
    typed_call!(
        FAMILY,
        0x0064_fc00,
        reset_quantity_array(e, this, 0u32, 1u8)
    );
    typed_call!(FAMILY, 0x0064_eae0, destroy_base(e, this));
}

// Typed from 0064ed60
/// `BSFaceGenKeyframeMultiple::AddToList` (`thiscall(this, list)`, `RET 4`): adds a copy of this
/// keyframe (null when the allocation fails) to `list` and returns true. Refused (false) without a
/// list, for a time below zero (a NaN is not), or when the list is not empty (its word at +8,
/// `0044ddc0`) and its head item is not a multiple keyframe of this type. The translation's speech
/// diagnostic notes (the list watched while this runs) are not taken here.
pub fn add_to_list(e: &mut Engine, this: Ptr, list: u32) -> bool {
    let base = this.addr();
    if list == 0 {
        return false;
    }
    if time_of(e, base) < 0.0 {
        return false;
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) != 0 {
        let slot = e.call(LIST_ITEM, &args![list]).u32();
        let item = e.mem.u32(slot);
        let multiple = as_multiple(e, item);
        if multiple == 0 {
            return false;
        }
        let kind = e.vcall(multiple, SLOT_GET_TYPE, &[]).u32();
        if kind != e.vcall(base, SLOT_GET_TYPE, &[]).u32() {
            return false;
        }
    }
    let copy = new_copy(e, base);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), copy);
        e.call(LIST_ADD, &args![list, slot]);
    });
    true
}

// Typed from 0064f480
/// `BSFaceGenKeyframeMultiple::ClearData` (`thiscall(this, flag)`, `RET 4`): sets the time to 0 and
/// resets the weight array (`ResetQuantityArray(count, flag)`); whether there was anything to clear
/// (a time other than 0, a NaN included, or a valid weight).
pub fn clear_data(e: &mut Engine, this: Ptr, flag: u8) -> bool {
    let base = this.addr();
    let mut had_data = time_of(e, base) != 0.0;
    set_time_of(e, base, 0.0);
    let mut i = 0u32;
    while i < count(e, base) {
        if valid(e, base, i) {
            had_data = true;
            break;
        }
        i += 1;
    }
    let n = count(e, base);
    reset_array_of(e, base, n, flag);
    had_data
}

// Typed from 0064f530
/// `BSFaceGenKeyframeMultiple::CreateCopy` (`thiscall(this)`): a new copy of this keyframe, or null
/// when the allocation fails.
pub fn create_copy(e: &mut Engine, this: Ptr) -> u32 {
    new_copy(e, this.addr())
}

// Typed from 0064f7e0
/// `BSFaceGenKeyframeMultiple::IsEmpty` (`thiscall(this)`): false when any valid weight is above 0,
/// else true.
pub fn is_empty(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        if valid(e, base, i) && weight_at(e, base, i) > 0.0 {
            return false;
        }
        i += 1;
    }
    true
}

// Typed from 0064f850
/// `BSFaceGenKeyframeMultiple::SetToZero` (`thiscall(this)`): `BSFaceGenManager::SetToZero` on the
/// weight array.
pub fn set_to_zero(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let array = e.mem.u32(t.wrapping_add(QUANTITIES));
    let n = e.mem.u32(t.wrapping_add(COUNT));
    e.call(SET_TO_ZERO, &args![array, n]);
}

// Typed from 0064fc00
/// `BSFaceGenKeyframeMultiple::ResetQuantityArray` (`thiscall(this, count, flag)`, `RET 8`): for a
/// new count, frees the array and allocates `count` floats (`operator new`, the size all ones when
/// `count * 4` overflows), filled by `00653dc0` with `flag`; then fills the array again whenever
/// there are weights.
pub fn reset_quantity_array(e: &mut Engine, this: Ptr, count: u32, flag: u8) {
    let t = this.addr();
    let array_field = t.wrapping_add(QUANTITIES);
    let count_field = t.wrapping_add(COUNT);
    if count != e.mem.u32(count_field) {
        let array = e.mem.u32(array_field);
        if array != 0 {
            e.call(OPERATOR_DELETE, &args![array]);
            e.mem.set_u32(array_field, 0);
        }
        e.mem.set_u32(count_field, count);
        if count != 0 {
            let size = count.saturating_mul(4);
            let block = e.call(OPERATOR_NEW, &args![size]).u32();
            e.mem.set_u32(array_field, block);
            e.call(FILL, &args![block, count, u32::from(flag)]);
        }
    }
    let n = e.mem.u32(count_field);
    if n != 0 {
        let array = e.mem.u32(array_field);
        e.call(FILL, &args![array, n, u32::from(flag)]);
    }
}

// Typed from 0064fcd0
/// The multiple keyframe's assignment from `other` (`thiscall(this, other)`, `RET 4`): only when
/// both answer the same type (+0x4), this one takes `other`'s time (+0xc into +0x10, stored as a
/// float), a weight array of `other`'s count (+0x50 with 1) and each of `other`'s weights. Returns
/// `this`.
pub fn assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let t = this.addr();
    let o = other.addr();
    let mine = e.vcall(t, SLOT_GET_TYPE, &[]).u32();
    let theirs = e.vcall(o, SLOT_GET_TYPE, &[]).u32();
    if mine != theirs {
        return this;
    }
    let time = to_float(time_of(e, o));
    set_time_of(e, t, time);
    let n = count(e, o);
    reset_array_of(e, t, n, 1);
    let mut i = 0u32;
    while i < e.mem.u32(t.wrapping_add(COUNT)) {
        let value = get(e, o, i);
        set(e, t, i, value);
        i += 1;
    }
    this
}

// Typed from 0064fb90
/// `IsValidQuantity` (`thiscall(this, index)`, `RET 4`): the index in range and its weight in
/// `[0, 1]` (a NaN is not).
pub fn is_valid_quantity(e: &mut Engine, this: Ptr, index: u32) -> bool {
    let t = this.addr();
    if index >= e.mem.u32(t.wrapping_add(COUNT)) {
        return false;
    }
    let value = weight_at(e, t, index);
    (0.0..=1.0).contains(&value)
}

// Typed from 0064f5b0
/// `CopyFrom` (`thiscall(this, other)`, `RET 4`): from a multiple keyframe, its type and time, a
/// weight array of its count (`ResetQuantityArray(count, 1)`) and each weight.
pub fn copy_from(e: &mut Engine, this: Ptr, other: u32) {
    let base = this.addr();
    let source = as_multiple(e, other);
    if source == 0 {
        return;
    }
    let kind = e.vcall(source, SLOT_GET_TYPE, &[]).u32();
    e.vcall(base, SLOT_SET_TYPE, &args![kind]);
    let time = to_float(e.vcall(source, SLOT_GET_TIME, &[]).f64());
    e.vcall(base, SLOT_SET_TIME, &args![time]);
    let n = count(e, source);
    e.vcall(base, SLOT_RESET_QUANTITY_ARRAY, &args![n, 1u32]);
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        let value = get(e, source, i);
        set(e, base, i, value);
        i += 1;
    }
}

// Typed from 0064f690
/// `Compare` (`thiscall(this, other)`, `RET 4`): true when `other` is not a multiple keyframe of
/// the same type and count or any weight differs (a NaN differs); false when all are equal.
pub fn compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let base = this.addr();
    let source = as_multiple(e, other);
    if source == 0 || !same_shape(e, source, base) {
        return true;
    }
    let mut i = 0u32;
    while i < count(e, base) {
        let from = get(e, source, i);
        let current = get(e, base, i);
        if from != current {
            return true;
        }
        i += 1;
    }
    false
}

// Typed from 0064f760
/// `GetStrength` (`thiscall(this)`): the largest valid weight, at least 0 (`ST0`).
pub fn get_strength(e: &mut Engine, this: Ptr) -> f64 {
    let base = this.addr();
    let mut strength = 0.0f32;
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        if valid(e, base, i) {
            let value = weight_at(e, base, i);
            if strength < value {
                strength = value;
            }
        }
        i += 1;
    }
    f64::from(strength)
}

// Typed from 0064f880
/// `IsTargetAvailable` (`thiscall(this)`): whether any weight is in `(0, 1]` (a NaN never is).
pub fn is_target_available(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        let value = weight_at(e, base, i);
        i += 1;
        if value > 0.0 && value <= 1.0 {
            return true;
        }
    }
    false
}

/// A float setting's value when above zero, else 0 (the setting's address asked again for the
/// value, as the exe does).
fn positive_setting(e: &mut Engine, setting: u32) -> f32 {
    let address = e.call(SETTING_VALUE, &args![setting]).u32();
    if e.mem.f32(address) > 0.0 {
        let address = e.call(SETTING_VALUE, &args![setting]).u32();
        e.mem.f32(address)
    } else {
        0.0
    }
}

// Typed from 0064fb10
/// The float setting at `011d57c4` when above zero, else 0 (`ST0`): `UpdateToTarget`'s step offset.
pub fn offset_setting(e: &mut Engine) -> f64 {
    f64::from(positive_setting(e, SETTING_OFFSET))
}

// Typed from 0064fb50
/// The float setting at `011d577c` when above zero, else 0 (`ST0`): `UpdateToTarget`'s step scale.
pub fn scale_setting(e: &mut Engine) -> f64 {
    f64::from(positive_setting(e, SETTING_SCALE))
}

/// One x87 step's rounding on the running thread ([`float_precision`]): to 24 bits under the main
/// thread's word, the exponent kept as the x87 keeps it (in a float's own range a product below the
/// smallest denormal would be lost, or a large one overflow, before the store); nothing beyond the
/// `f64`'s 53 bits under the other threads'.
fn x87_step() -> fn(f64) -> f64 {
    if float_precision() {
        round_to_24_bits
    } else {
        |value| value
    }
}

/// `(strength * scale + offset) * time`, each step rounded by `round`, stored as a float.
#[inline(always)]
fn step_of(round: fn(f64) -> f64, strength: f32, scale: f32, offset: f32, time: f32) -> f32 {
    let product = round(f64::from(strength) * f64::from(scale));
    to_float(round(round(product + f64::from(offset)) * f64::from(time)))
}

// Typed from 0064f900
/// `UpdateToTarget` (`thiscall(this, time, target)`, `RET 8`): for a positive time (or a NaN) and a
/// multiple target of the same type and count that differs, each valid weight moves toward the
/// target's by at most `step = (strength * scale + offset) * time`, reaching it when nearer; whether
/// it ran.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn update_to_target(e: &mut Engine, this: Ptr, time: f32, target: u32) -> bool {
    let base = this.addr();
    let source = as_multiple(e, target);
    if time <= 0.0 {
        return false;
    }
    if source == 0 || !same_shape(e, source, base) {
        return false;
    }
    let differs = if crate::slot_target(e, base, SLOT_COMPARE) == OWN_COMPARE {
        typed_call!(FAMILY, 0x0064_f690, compare(e, this, source))
    } else {
        e.vcall(base, SLOT_COMPARE, &args![source]).bool()
    };
    if !differs {
        return false;
    }
    // Floats loaded (`ST0`), so these narrowings are exact.
    let offset = to_float(typed_call!(FAMILY, 0x0064_fb10, offset_setting(e)));
    let scale = to_float(typed_call!(FAMILY, 0x0064_fb50, scale_setting(e)));
    // A strength is a float loaded (`ST0`), so this narrowing is exact.
    let strength = to_float(
        if crate::slot_target(e, target, SLOT_GET_STRENGTH) == OWN_GET_STRENGTH {
            typed_call!(FAMILY, 0x0064_f760, get_strength(e, Ptr::new(target)))
        } else {
            e.vcall(target, SLOT_GET_STRENGTH, &[]).f64()
        },
    );
    let step = step_of(x87_step(), strength, scale, offset, time);
    let mut i = 0u32;
    while i < count(e, base) {
        if !valid(e, base, i) {
            i += 1;
            continue;
        }
        let goal = get(e, source, i);
        let current = get(e, base, i);
        let difference = goal - current;
        // `00408860`: `fabs` of the float (exact). For a NaN difference the exe's `fabs` also sets
        // the C runtime's `errno`, which nothing on this path reads; that is left out.
        if step > difference.abs() {
            let value = get(e, source, i);
            set(e, base, i, value);
        } else if difference < 0.0 {
            let value = get(e, base, i) - step;
            set(e, base, i, value);
        } else if difference > 0.0 {
            let value = get(e, base, i) + step;
            set(e, base, i, value);
        }
        i += 1;
    }
    true
}

/// `from * w + current * (1 - w)`, each step rounded by `round`, stored as a float.
#[inline(always)]
fn blend(round: fn(f64) -> f64, from: f32, current: f32, w: f32) -> f32 {
    let w = f64::from(w);
    let kept = round(f64::from(current) * round(1.0 - w));
    to_float(round(round(f64::from(from) * w) + kept))
}

// Typed from 0064eea0
/// `MergeMorphDataFrom` (`thiscall(this, other, weight, skip_unset, keep_unset)`, `RET 0x10`):
/// blends the weights of `other` (a multiple keyframe of the same type and count, not this one) into
/// this one with `weight` clamped to 0..1: `other * w + this * (1 - w)`, or `other`'s when the weight
/// is at least 1 (or a NaN) or this one is `FLT_MAX`; without `skip_unset`, `other`'s weights within
/// 0.001 of 0 are left alone; an `other` weight of `FLT_MAX` sets `FLT_MAX` only with `keep_unset`.
/// Whether any weight changed.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn merge_morph_data_from(
    e: &mut Engine,
    this: Ptr,
    other: u32,
    weight: f32,
    skip_unset: u8,
    keep_unset: u8,
) -> bool {
    let base = this.addr();
    let source = as_multiple(e, other);
    let mut changed = 0u8;
    if source == 0 || source == base || !same_shape(e, base, source) {
        return false;
    }
    let clamped = if weight < 0.0 {
        0.0
    } else if !(weight > 1.0) {
        weight
    } else {
        1.0
    };
    let round = x87_step();
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        if skip_unset == 0 {
            let value = get(e, source, i);
            let tolerance = e.global::<u32>(TOLERANCE);
            if e.call(NEARLY_EQUAL, &args![value, 0.0f32, tolerance])
                .bool()
            {
                i += 1;
                continue;
            }
        }
        let from = get(e, source, i);
        if from < f32::MAX {
            let copy = !(weight < 1.0) || !(get(e, base, i) < f32::MAX);
            let value = if copy {
                get(e, source, i)
            } else {
                let current = get(e, base, i);
                let from = get(e, source, i);
                blend(round, from, current, clamped)
            };
            changed |= set(e, base, i, value);
        } else if keep_unset != 0 {
            changed |= set(e, base, i, f32::MAX);
        }
        i += 1;
    }
    changed != 0
}

// Typed from 0064f0b0
/// `MergeMorphDataFrom_ov2` (`thiscall(this, first, second, weight)`, `RET 0xc`): makes this keyframe
/// a blend of the multiple keyframes `first` and `second` (of one type, not the same one; a copy
/// stands in for either when it is this one, deleted afterwards): this keyframe takes `first`'s
/// type, then each of its weights becomes `first`'s when `weight` (clamped to 0..1; a NaN stays) is
/// 0 or `second`'s is not valid, `second`'s when it is 1 or `first`'s is not valid, else
/// `second * w + first * (1 - w)` when both are valid. The weight counts of both are asked for and
/// not used, as in the exe. Whether the last weight set changed (false when refused).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn merge_morph_data_from_two(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    weight: f32,
) -> bool {
    let base = this.addr();
    let mut from_first = as_multiple(e, first);
    let mut from_second = as_multiple(e, second);
    if from_first == 0 || from_second == 0 || from_first == from_second {
        return false;
    }
    let first_kind = e.vcall(from_first, SLOT_GET_TYPE, &[]).u32();
    let second_kind = e.vcall(from_second, SLOT_GET_TYPE, &[]).u32();
    if first_kind != second_kind {
        return false;
    }
    let mut first_copied = false;
    let mut second_copied = false;
    if from_first == base {
        from_first = new_copy(e, base);
        first_copied = true;
    } else if from_second == base {
        from_second = new_copy(e, base);
        second_copied = true;
    }
    let w = if weight < 0.0 {
        0.0
    } else if !(weight > 1.0) {
        f32::from_bits(x87_quiet_bits(weight.to_bits()))
    } else {
        1.0
    };
    let first_count = count(e, from_first);
    let second_count = count(e, from_second);
    count(
        e,
        if first_count < second_count {
            from_second
        } else {
            from_first
        },
    );
    let kind = e.vcall(from_first, SLOT_GET_TYPE, &[]).u32();
    set_type_of(e, base, kind);
    let round = x87_step();
    let mut changed = 0u8;
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(COUNT)) {
        if w == 0.0 || !valid(e, from_second, i) {
            if valid(e, from_first, i) {
                let value = get(e, from_first, i);
                changed = set(e, base, i, value);
            }
        } else if w == 1.0 || !valid(e, from_first, i) {
            if valid(e, from_second, i) {
                let value = get(e, from_second, i);
                changed = set(e, base, i, value);
            }
        } else if valid(e, from_first, i) && valid(e, from_second, i) {
            let current = get(e, from_first, i);
            let from = get(e, from_second, i);
            let value = blend(round, from, current, w);
            changed = set(e, base, i, value);
        }
        i += 1;
    }
    if first_copied && from_first != 0 {
        delete_of(e, from_first);
    }
    if second_copied && from_second != 0 {
        delete_of(e, from_second);
    }
    changed != 0
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0048_8d50, get_time(Ptr) -> f64),
        entry!(0x0064_ea80, construct_base(Ptr, u32) -> Ptr),
        entry!(0x0064_eab0, delete_base(Ptr, u32) -> Ptr),
        entry!(0x0064_eae0, destroy_base(Ptr)),
        entry!(0x0064_eb00, set_type(Ptr, u32) -> bool),
        entry!(0x0064_eb30, set_time(Ptr, f32) -> bool),
        entry!(0x0064_eb60, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0064_ebe0, delete_multiple(Ptr, u32) -> Ptr),
        entry!(0x0064_ec10, construct_copy(Ptr, u32) -> Ptr),
        entry!(0x0064_ed00, destroy(Ptr)),
        entry!(0x0064_ed60, add_to_list(Ptr, u32) -> bool),
        entry!(0x0064_f0b0, merge_morph_data_from_two(Ptr, u32, u32, f32) -> bool),
        entry!(0x0064_f480, clear_data(Ptr, u8) -> bool),
        entry!(0x0064_f530, create_copy(Ptr) -> u32),
        entry!(0x0064_f7e0, is_empty(Ptr) -> bool),
        entry!(0x0064_f850, set_to_zero(Ptr)),
        entry!(0x0064_fb10, offset_setting() -> f64),
        entry!(0x0064_fb50, scale_setting() -> f64),
        entry!(0x0064_fc00, reset_quantity_array(Ptr, u32, u8)),
        entry!(0x0064_fcd0, assign(Ptr, Ptr) -> Ptr),
    ]
}
