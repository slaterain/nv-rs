//! The Havok data-object dictionary and struct-array accessors: the tuple implementation's type,
//! class and clear, a multi-map's clear, the dictionary's vector read and short assign, and the
//! struct array object's assigns of a value, a float, a byte and a short. The dictionary's callees
//! (its access helpers and the array setter) stay by address; the records are read at the offsets
//! the translation reads them.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, Engine};

/// `ArrayOfTuplesImplementation::elements` (`+0x20`).
const TUPLES_ELEMENTS: u32 = 0x20;
/// `hkDataObjectDict::members` (`+0x10`): the `hkArray` of 0x10-byte value records.
const DICT_MEMBERS: u32 = 0x10;
/// `hkSerializeMultiMap`'s entry count (`+4`), index map (`+0xc`) and free head (`+0x18`).
const MULTI_MAP_COUNT: u32 = 0x04;
const MULTI_MAP_MAP: u32 = 0x0c;
const MULTI_MAP_FREE_HEAD: u32 = 0x18;

/// `hkDataObjectDict::_writeAccess` (`00dc9710`).
const WRITE_ACCESS: u32 = 0x00dc_9710;
/// `hkDataObjectDict::_readAccess` (`00dc_ba40`).
const READ_ACCESS: u32 = 0x00dc_ba40;
/// The member type from a count (`00dc73e0`).
const MEMBER_TYPE: u32 = 0x00dc_73e0;
/// `StructArrayImplementation::_findOrAdd` (`00dcb5d0`).
const FIND_OR_ADD: u32 = 0x00dc_b5d0;
/// `hkDataArrayImpl::set` (`00dcaf70`).
const ARRAY_SET: u32 = 0x00dc_af70;
/// The pointer map reset (`00cb1a60`).
const MAP_RESET: u32 = 0x00cb_1a60;

// Typed from 00dc89d0
/// `ArrayOfTuplesImplementation::getType`: the type of the element array (slot `4`) with the array
/// bit `0x20` set.
pub fn array_of_tuples_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let elements = e.mem.u32(this.addr().wrapping_add(TUPLES_ELEMENTS));
    e.vcall(elements, 4, &args![]).u32() | 0x20
}

// Typed from 00dc89e0
/// `ArrayOfTuplesImplementation::getClass`: slot `0x18` of the element array, passed through.
pub fn array_of_tuples_get_class(e: &mut Engine, this: Ptr) -> u32 {
    let elements = e.mem.u32(this.addr().wrapping_add(TUPLES_ELEMENTS));
    e.vcall(elements, 0x18, &args![]).u32()
}

// Typed from 00dc89f0
/// `ArrayOfTuplesImplementation::clear`: slot `8` of the element array.
pub fn array_of_tuples_clear(e: &mut Engine, this: Ptr) {
    let elements = e.mem.u32(this.addr().wrapping_add(TUPLES_ELEMENTS));
    e.vcall(elements, 8, &args![]);
}

// Typed from 00dc8fc0
/// Unnamed method of a multi-map: empties it. The entry count becomes 0, the index map is reset
/// and the free list head becomes `-1`.
pub fn multi_map_clear(e: &mut Engine, this: u32) {
    e.mem.set_u32(this.wrapping_add(MULTI_MAP_COUNT), 0);
    e.call(MAP_RESET, &args![this.wrapping_add(MULTI_MAP_MAP)]);
    e.mem
        .set_u32(this.wrapping_add(MULTI_MAP_FREE_HEAD), 0xffff_ffff);
}

// Typed from 00dc9910
/// `hkDataObjectDict::assign_ov5`: `_writeAccess(name)` and the value record's slot gets the
/// sign-extended short in its high half, through the x87 quiet.
pub fn data_object_dict_assign_ov5(e: &mut Engine, this: Ptr, name: u32, value: i16) {
    e.with_stack(8, |e, access| {
        e.call(WRITE_ACCESS, &args![this.addr(), access.addr(), name, 3u32]);
        let bits = (i32::from(value) as u32) << 16;
        let slot = value_slot(e, this, access.addr());
        e.mem.set_u32(slot, x87_quiet_bits(bits));
    });
}

// Typed from 00dcbcd0
/// `hkDataObjectDict::asVec`: `_readAccess(name)` for a vector member (the member type from
/// `count`), then the word at the value record's slot.
pub fn data_object_dict_as_vec(e: &mut Engine, this: Ptr, name: u32, count: u32) -> u32 {
    let member_type = e.call(MEMBER_TYPE, &args![count]).u32();
    e.with_stack(8, |e, access| {
        e.call(
            READ_ACCESS,
            &args![this.addr(), access.addr(), name, member_type],
        );
        let slot = value_slot(e, this, access.addr());
        e.mem.u32(slot)
    })
}

/// The value slot (`record + 8`) of the record `{info, index}` at `access` names:
/// `index * 0x10 + records + 8`.
fn value_slot(e: &Engine, this: Ptr, access: u32) -> u32 {
    let index = e.mem.u32(access.wrapping_add(4));
    let records = e.mem.u32(this.addr().wrapping_add(DICT_MEMBERS));
    (index << 4).wrapping_add(records).wrapping_add(8)
}

/// The array implementation and index an assigning accessor of a `StructArrayImplementation::
/// Object` forwards to: `_findOrAdd(name)` in the object's array, then that record's array and
/// the object's index.
fn assign_target(e: &mut Engine, this: u32, name: u32) -> (u32, u32) {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let found = e.call(FIND_OR_ADD, &args![array, name]).i32();
    let array = e.mem.u32(this.wrapping_add(0xc));
    let records = e.mem.u32(array.wrapping_add(0xc));
    let implementation = e.mem.u32(
        records
            .wrapping_add((found as u32).wrapping_mul(8))
            .wrapping_add(4),
    );
    let object_index = e.mem.u32(this.wrapping_add(0x10));
    (implementation, object_index)
}

// Typed from 00dcb650
/// `StructArrayImplementation::Object::assign`: `hkDataArrayImpl::set` on the record's array, at
/// the object's index, with the two words of the value at `value`.
pub fn struct_array_object_assign(e: &mut Engine, this: u32, name: u32, value: u32) {
    let (implementation, object_index) = assign_target(e, this, name);
    let value_first = e.mem.u32(value);
    let value_second = e.mem.u32(value.wrapping_add(4));
    e.call(
        ARRAY_SET,
        &args![
            implementation,
            object_index as i32,
            value_first,
            value_second
        ],
    );
}

// Typed from 00dcb720
/// `StructArrayImplementation::Object::assign_ov5`: slot `0x34` (`setReal`) of the record's
/// array, with the object's index and the quieted float `value`.
pub fn struct_array_object_assign_ov5(e: &mut Engine, this: u32, name: u32, value: f32) {
    let (implementation, object_index) = assign_target(e, this, name);
    e.vcall(implementation, 0x34, &args![object_index, x87_quiet(value)]);
}

// Typed from 00dcb7c0
/// `StructArrayImplementation::Object::assign_ov8`: slot `0x44` (`setInt`) of the record's
/// array, with the object's index and the sign-extended byte `value`.
pub fn struct_array_object_assign_ov8(e: &mut Engine, this: u32, name: u32, value: i8) {
    let (implementation, object_index) = assign_target(e, this, name);
    e.vcall(implementation, 0x44, &args![object_index, i32::from(value)]);
}

// Typed from 00dcb7f0
/// `StructArrayImplementation::Object::assign_ov9`: slot `0x44` (`setInt`) of the record's
/// array, with the object's index and the sign-extended short `value`.
pub fn struct_array_object_assign_ov9(e: &mut Engine, this: u32, name: u32, value: i16) {
    let (implementation, object_index) = assign_target(e, this, name);
    e.vcall(implementation, 0x44, &args![object_index, i32::from(value)]);
}
