//! The `hkdataobject` handles, second group: `hkDataObject`'s value accessors and setters and its
//! member iteration, forwarded to the implementation object's vtable slots. A handle is one word
//! (the implementation at +0); a `hkDataObject::Value` is two (the implementation at +0 and the
//! member at +4). The slots are byte offsets into the implementation's vtable.
//!
//! Threads: both, as the rest of the family. Floats: nothing here computes on floats; `asReal`
//! only passes the slot's result through, and the int assignment sign-extends exactly.

use super::{hkdataobject_a, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `hkDataObject::Value`'s member selector: the second word of the handle.
fn member(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00dba890
/// `hkDataObject::operator_` second overload (engine map name `operator__ov2`, the operator
/// unconfirmed): the implementation's slot `0xc` called with `out` and `key`. Returns `out`.
pub fn hk_data_object_operator_ov2(e: &mut Engine, this: Ptr, out: Ptr, key: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0xc, &args![out, key]);
    out
}

// Typed from 00dba8b0
/// Not named by the engine map. The implementation's slot `0x14` called with no arguments (the
/// start of a member iteration); its result is returned.
pub fn fn_00dba8b0(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x14, &args![]).u32()
}

// Typed from 00dba8c0
/// Not named by the engine map. Forwards `iterator` to the implementation's slot `0x18`; its
/// result is returned.
pub fn fn_00dba8c0(e: &mut Engine, this: Ptr, iterator: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x18, &args![iterator]).u32()
}

// Typed from 00dba8d0
/// Not named by the engine map. Forwards `iterator` to the implementation's slot `0x1c`; its
/// result is returned.
pub fn fn_00dba8d0(e: &mut Engine, this: Ptr, iterator: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x1c, &args![iterator]).u32()
}

// Typed from 00dba8e0
/// Not named by the engine map. Forwards `iterator` to the implementation's slot `0x20`; its
/// result is returned.
pub fn fn_00dba8e0(e: &mut Engine, this: Ptr, iterator: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x20, &args![iterator]).u32()
}

// Typed from 00dba8f0
/// Not named by the engine map. The implementation's slot `0x24` is called with `out` and
/// `iterator`. Returns `out`.
pub fn fn_00dba8f0(e: &mut Engine, this: Ptr, out: Ptr, iterator: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x24, &args![out, iterator]);
    out
}

// Typed from 00dba910
/// `hkDataObject::hasMember` (Xbox PDB): forwards `name` to the implementation's slot `0x10`;
/// its result (all of `EAX`) is returned.
pub fn hk_data_object_has_member(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x10, &args![name]).u32()
}

// Typed from 00dba920
/// `hkDataObject::Value::getType` (Xbox PDB): 0 without an implementation. Otherwise the class
/// from the implementation's slot `0x8`, the member's index from the class's slot `0x2c` given
/// the member (this + 4), and the class's slot `0x28` fills a zeroed 0x14-byte record from that
/// index; the record's third word (+8) is returned.
pub fn hk_data_object_value_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    if implementation == 0 {
        return 0;
    }
    let class = e.vcall(implementation, 0x8, &args![]).u32();
    let member = member(e, this);
    e.with_stack(0x14, |e, record| {
        let index = e.vcall(class, 0x2c, &args![member]).u32();
        e.vcall(class, 0x28, &args![index, record]);
        e.mem.u32(record.addr().wrapping_add(8))
    })
}

// Typed from 00dba980
/// `hkDataObject::isNull` (Xbox PDB): whether the implementation pointer at this + 0 is null.
pub fn hk_data_object_is_null(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) == 0
}

// Typed from 00dba990
/// `hkDataObject::Value::asInt` (Xbox PDB): the implementation's slot `0x30` called with the
/// member (this + 4); its result is returned.
pub fn hk_data_object_value_as_int(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x30, &args![member]).u32()
}

// Typed from 00dba9a0
/// `hkDataObject::Value::asVec` (Xbox PDB): the implementation's slot `0x38` called with the
/// member (this + 4) and `count`; its result is returned.
pub fn hk_data_object_value_as_vec(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x38, &args![member, count]).u32()
}

// Typed from 00dba9c0
/// `hkDataObject::Value::asString` (Xbox PDB): the implementation's slot `0x2c` called with the
/// member (this + 4); its result is returned.
pub fn hk_data_object_value_as_string(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x2c, &args![member]).u32()
}

// Typed from 00dba9d0
/// `hkDataObject::Value::asObject` (Xbox PDB): builds an object handle in `out` (`00dba760`,
/// which takes a reference) from the implementation's slot `0x34` result for the member
/// (this + 4). Returns `out`.
pub fn hk_data_object_value_as_object(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    let object = e.vcall(implementation, 0x34, &args![member]).u32();
    typed_call!(
        FAMILY,
        0x00db_a760,
        hkdataobject_a::hk_data_object_constructor(e, out, object)
    );
    out
}

// Typed from 00dbaa00
/// `hkDataObject::Value::asReal` (Xbox PDB): the implementation's slot `0x3c` called with the
/// member (this + 4); the value it leaves in `ST0` is returned.
pub fn hk_data_object_value_as_real(e: &mut Engine, this: Ptr) -> f32 {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x3c, &args![member]).f32()
}

// Typed from 00dbaa10
/// Not named by the engine map (a `hkDataObject::Value` setter). The implementation's slot
/// `0x5c` is called with the member (this + 4) and `value`.
pub fn fn_00dbaa10(e: &mut Engine, this: Ptr, value: u32) {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x5c, &args![member, value]);
}

// Typed from 00dbaa30
/// `hkDataObject::Value::operator_` (engine map name; an assignment of an `int`): the
/// implementation's slot `0x40` is called with the member (this + 4) and `value`
/// sign-extended to 64 bits (low word, then high word).
pub fn hk_data_object_value_operator(e: &mut Engine, this: Ptr, value: i32) {
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(
        implementation,
        0x40,
        &args![member, value as u32, (value >> 31) as u32],
    );
}

// Typed from 00dbaa50
/// `hkDataObject::Value::operator_` second overload (engine map name `operator__ov2`): reads the
/// first word of the object at `other` and calls the implementation's slot `0x58` with the
/// member (this + 4) and that word.
pub fn hk_data_object_value_operator_ov2(e: &mut Engine, this: Ptr, other: Ptr) {
    let referenced = e.mem.u32(other.addr());
    let implementation = e.mem.u32(this.addr());
    let member = member(e, this);
    e.vcall(implementation, 0x58, &args![member, referenced]);
}
