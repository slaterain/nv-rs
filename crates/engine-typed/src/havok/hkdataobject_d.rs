//! `hkDataObject`, `hkDataArray` and `hkDataClass` handles and values (the `hkdataobject.rs`
//! translations from `00dbaca0` to `00dbafe0`): the two-word handles' accessors, the value
//! getters and setters, the member iteration, the equality of two objects, and the class
//! description. A handle is `(implementation, member or element)` and every operation is a call
//! through the implementation's vtable; the class description also grows an `hkArray` through the
//! memory router's allocator.
//!
//! Calls to functions outside this module stay by address (`e.call`); the one call inside it (the
//! inequality to the equality) is direct (`typed_call!`). No float maths is done: the `f32`
//! argument of `00dbad20` is only quieted as the x87 does (`x87_quiet_bits`) and passed on as bits.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `hkDataObject::hkDataObject` (`00dba760`).
const OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;
/// `hkDataArray::hkDataArray` (`00dbab50`).
const ARRAY_CONSTRUCTOR: u32 = 0x00db_ab50;
/// `hkDataClass::getNumMembers` (`00dba730`).
const CLASS_NUM_MEMBERS: u32 = 0x00db_a730;
/// `hkDataClass::getNumDeclaredMembers` (`00dba6f0`).
const CLASS_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
/// `hkDataObject::getHandle` (`00dba810`).
const OBJECT_GET_HANDLE: u32 = 0x00db_a810;
/// The memory router (`00c85750`) and `hkArrayUtil::_reserve` (`00c908c0`).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;

// Typed from 00dbaca0
/// `hkDataArray::Value::asObject` (Xbox PDB): builds an object handle in `out` (`00dba760`,
/// which takes a reference) from the implementation's slot `0x50` result for the element
/// (`this + 4`). Returns `out`.
pub fn data_array_value_as_object(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    let object = e.vcall(implementation, 0x50, &args![element]).u32();
    e.call(OBJECT_CONSTRUCTOR, &args![out, object]);
    out
}

// Typed from 00dbacd0
/// `hkDataArray::Value::asArray` (Xbox PDB): builds an array handle in `out` (`00dbab50`,
/// which takes a reference) from the implementation's slot `0x58` result for the element
/// (`this + 4`). Returns `out`.
pub fn data_array_value_as_array(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    let array = e.vcall(implementation, 0x58, &args![element]).u32();
    e.call(ARRAY_CONSTRUCTOR, &args![out, array]);
    out
}

// Typed from 00dbad00
/// `hkDataArray::Value::operator_` (engine map name; an assignment from an array handle):
/// reads the first word of the handle at `other` and calls the implementation's slot `0x54`
/// with the element (`this + 4`) and that word.
pub fn data_array_value_operator(e: &mut Engine, this: Ptr, other: Ptr) {
    let referenced = e.mem.u32(other.addr());
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x54, &args![element, referenced]);
}

// Typed from 00dbad20
/// `hkDataArray::Value::operator_` second overload (engine map name `operator__ov2`; an
/// assignment of a `float`): the float goes through the x87 stack (`FLD`/`FSTP`, which quiets
/// a signalling NaN) and the implementation's slot `0x34` is called with the element
/// (`this + 4`) and the float's bit pattern.
pub fn data_array_value_operator_ov2(e: &mut Engine, this: Ptr, value: f32) {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(
        implementation,
        0x34,
        &args![element, x87_quiet_bits(value.to_bits())],
    );
}

// Typed from 00dbad60
/// `hkDataArray::Value::setVec` (Xbox PDB): the implementation's slot `0x24` is called with
/// the element (`this + 4`) and `values`. The function takes a second word (`RET 8`) that it
/// never reads (`_unused_2`).
pub fn data_array_value_set_vec(e: &mut Engine, this: Ptr, values: u32, _unused_2: u32) {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x24, &args![element, values]);
}

// Typed from 00dbada0
/// `hkDataArray::Value::operator_` third overload (engine map name `operator__ov3`): the
/// implementation's slot `0x44` is called with the element (`this + 4`) and `value`.
pub fn data_array_value_operator_ov3(e: &mut Engine, this: Ptr, value: u32) {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x44, &args![element, value]);
}

// Typed from 00dbadc0
/// `hkDataArray::Value::operator_` fourth overload (engine map name `operator__ov4`): the
/// implementation's slot `0x2c` is called with the element (`this + 4`) and `value`.
pub fn data_array_value_operator_ov4(e: &mut Engine, this: Ptr, value: u32) {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x2c, &args![element, value]);
}

// Typed from 00dbae10
/// Not named by the engine map. Forwards to the implementation's slot `0x80` the two words
/// every caller pushes (`first`, `second`); its result is returned.
pub fn forward_80(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x80, &args![first, second]).u32()
}

// Typed from 00dbae80
/// Not named by the engine map. Forwards to the implementation's slot `0x64` the two words
/// every caller pushes (`first`, `second`); its result is returned.
pub fn forward_64(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x64, &args![first, second]).u32()
}

// Typed from 00dbaea0
/// Engine map name `hkDataArray::swizzleObjectMember`, which does not fit the body: builds an
/// array handle in `out` (`00dbab50`, which takes a reference) from the implementation's slot
/// `0x1c` result for `argument`. Returns `out`.
pub fn array_slot_1c_handle(e: &mut Engine, this: Ptr, out: Ptr, argument: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let array = e.vcall(implementation, 0x1c, &args![argument]).u32();
    e.call(ARRAY_CONSTRUCTOR, &args![out, array]);
    out
}

// Typed from 00dbaed0
/// `hkDataClass::getAllMemberInfo` (Xbox PDB): for each of the class's members
/// (`getNumMembers`, `00dba730`) calls the implementation's slot `0x28` with the member index
/// and the address of that member's 0x14-byte record in the array whose first word is at
/// `*records`.
pub fn class_get_all_member_info(e: &mut Engine, this: Ptr, records: Ptr) {
    let count = e.call(CLASS_NUM_MEMBERS, &args![this]).i32();
    let mut index = 0i32;
    while index < count {
        let base = e.mem.u32(records.addr());
        let implementation = e.mem.u32(this.addr());
        let record = base.wrapping_add((index as u32).wrapping_mul(0x14));
        e.vcall(implementation, 0x28, &args![index, record]);
        index += 1;
    }
}

// Typed from 00dbaf10
/// `hkDataClass::getAllDeclaredMemberInfo` (Xbox PDB): for each of the class's declared
/// members (`getNumDeclaredMembers`, `00dba6f0`) calls the implementation's slot `0x1c` with
/// the member index and the address of that member's 0x14-byte record in the array whose
/// first word is at `*records`.
pub fn class_get_all_declared_member_info(e: &mut Engine, this: Ptr, records: Ptr) {
    let count = e.call(CLASS_NUM_DECLARED_MEMBERS, &args![this]).i32();
    let mut index = 0i32;
    while index < count {
        let base = e.mem.u32(records.addr());
        let implementation = e.mem.u32(this.addr());
        let record = base.wrapping_add((index as u32).wrapping_mul(0x14));
        e.vcall(implementation, 0x1c, &args![index, record]);
        index += 1;
    }
}

// Typed from 00dbaf50
/// Not named by the engine map (the equality of two `hkDataObject`s): whether the two-word
/// handles (`00dba810`) of `this` and of the object at `other` are equal.
pub fn object_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.with_stack(0x10, |e, scratch| {
        e.call(OBJECT_GET_HANDLE, &args![this, scratch]);
        e.call(OBJECT_GET_HANDLE, &args![other, scratch.byte_add(8)]);
        e.mem.u32(scratch.addr()) == e.mem.u32(scratch.addr().wrapping_add(8))
            && e.mem.u32(scratch.addr().wrapping_add(4))
                == e.mem.u32(scratch.addr().wrapping_add(12))
    })
}

// Typed from 00dbaf90
/// Not named by the engine map (the inequality of two `hkDataObject`s): the negation of
/// `00dbaf50` for `this` and the object at `other`.
pub fn object_not_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    !typed_call!(FAMILY, 0x00db_af50, object_equal(e, this, other))
}

// Typed from 00dbafb0
/// `hkDataObject::Value::asArray` (Xbox PDB): builds an array handle in `out` (`00dbab50`,
/// which takes a reference) from the implementation's slot `0x28` result for the member
/// (`this + 4`). Returns `out`.
pub fn object_value_as_array(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let member = e.mem.u32(this.addr().wrapping_add(4));
    let array = e.vcall(implementation, 0x28, &args![member]).u32();
    e.call(ARRAY_CONSTRUCTOR, &args![out, array]);
    out
}

// Typed from 00dbafe0
/// `hkDataClass::getCinfo` (Xbox PDB): fills the class description at `out`: `+0` the name
/// (implementation slot `0x8`), `+4` the version (slot `0xc`), `+8` the parent's name (the
/// parent from slot `0x10`, then its own slot `0x8`; 0 without a parent) and, from `+0xc`,
/// a `hkArray` of 16-byte member records (data `+0xc`, size `+0x10`, capacity and flags
/// `+0x14`). The array is reserved (`hkArrayUtil::_reserve`, `00c908c0`, through the memory
/// router's allocator) to the larger of twice its capacity and the member count when it is
/// too small, its size set to `getNumDeclaredMembers` (slot `0x18`), and each record `i`
/// built from the 0x14-byte info slot `0x1c` writes: info words `0`, `2`, `4` go to record
/// words `0`, `1`, `2`, and record word `3` is the slot `0x8` result of the object at info
/// word `3` (0 when null).
pub fn class_get_cinfo(e: &mut Engine, this: Ptr, out: Ptr) {
    let o = out.addr();
    let implementation = e.mem.u32(this.addr());
    let name = e.vcall(implementation, 0x8, &args![]).u32();
    e.mem.set_u32(o, name);
    let implementation = e.mem.u32(this.addr());
    let version = e.vcall(implementation, 0xc, &args![]).u32();
    e.mem.set_u32(o.wrapping_add(4), version);
    let implementation = e.mem.u32(this.addr());
    let parent = e.vcall(implementation, 0x10, &args![]).u32();
    let parent_name = if parent != 0 {
        let implementation = e.mem.u32(this.addr());
        let parent = e.vcall(implementation, 0x10, &args![]).u32();
        e.vcall(parent, 0x8, &args![]).u32()
    } else {
        0
    };
    e.mem.set_u32(o.wrapping_add(8), parent_name);
    let implementation = e.mem.u32(this.addr());
    let count = e.vcall(implementation, 0x18, &args![]).i32();
    let array = o.wrapping_add(0xc);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity + capacity;
        let wanted = if count < doubled { doubled } else { count };
        e.call(ARRAY_RESERVE, &args![allocator, array, wanted, 0x10u32]);
    }
    e.mem.set_u32(array.wrapping_add(4), count as u32);
    let mut index = 0i32;
    let mut offset = 0u32;
    while index < count {
        let implementation = e.mem.u32(this.addr());
        e.with_stack(0x14, |e, info| {
            e.vcall(implementation, 0x1c, &args![index, info]);
            let record = e.mem.u32(array).wrapping_add(offset);
            let object = e.mem.u32(info.addr().wrapping_add(0xc));
            let object_name = if object != 0 {
                e.vcall(object, 0x8, &args![]).u32()
            } else {
                0
            };
            let word0 = e.mem.u32(info.addr());
            let word1 = e.mem.u32(info.addr().wrapping_add(8));
            let word2 = e.mem.u32(info.addr().wrapping_add(0x10));
            e.mem.set_u32(record.wrapping_add(4), word1);
            e.mem.set_u32(record, word0);
            e.mem.set_u32(record.wrapping_add(0xc), object_name);
            e.mem.set_u32(record.wrapping_add(8), word2);
        });
        index += 1;
        offset = offset.wrapping_add(0x10);
    }
}
