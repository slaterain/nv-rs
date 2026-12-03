//! The Havok data handles: `hkDataObject::Value`'s and `hkDataArray::Value`'s assignments and
//! accessors, `hkDataArray`'s constructor, destructor, element handle, size, type and class, all
//! of them a word from the handle and a call through the implementation's vtable. The handles are
//! two words (`implementation` at +0, `member` or `element` at +4), the implementation object
//! reference-counted (16-bit count at +6, 32-bit at +8). This file's floats are only the bit
//! pattern an assignment passes on (quieted as `FLD`/`FSTP` quiets it) and the value a getter
//! answers in `ST0`: no arithmetic, so both threads run it alike.

use super::{hkdataobject_a, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// Adds a reference to a handle's implementation (the code inlined in `00dba760` and `00dbab50`):
/// the 16-bit count at +6 and the 32-bit count at +8 both go up by one, when there is one.
fn add_reference(e: &mut Engine, implementation: u32) {
    if implementation != 0 {
        let small = e.mem.u16(implementation.wrapping_add(6)).wrapping_add(1);
        e.mem.set_u16(implementation.wrapping_add(6), small);
        let big = e.mem.u32(implementation.wrapping_add(8)).wrapping_add(1);
        e.mem.set_u32(implementation.wrapping_add(8), big);
    }
}

/// Drops a reference of a handle's implementation (the code inlined in `00dba7f0` and `00dbab70`):
/// both counts go down by one and, when the 32-bit count reaches zero, the implementation's
/// deleting destructor (slot 0) runs with flag 1.
fn release_reference(e: &mut Engine, implementation: u32) {
    if implementation != 0 {
        let small = e
            .mem
            .u16(implementation.wrapping_add(6))
            .wrapping_add(0xffff);
        e.mem.set_u16(implementation.wrapping_add(6), small);
        let big = e
            .mem
            .u32(implementation.wrapping_add(8))
            .wrapping_add(0xffff_ffff);
        e.mem.set_u32(implementation.wrapping_add(8), big);
        if big == 0 {
            e.vcall(implementation, 0, &args![1u32]);
        }
    }
}

// Typed from 00dbaa90
/// Not named by the engine map (a `hkDataObject::Value` assignment of a 64-bit value): the
/// implementation's slot 0x40 with the member (`this + 4`) and the two words `low`, `high`.
pub fn fn_00dbaa90(e: &mut Engine, this: Ptr, low: u32, high: u32) {
    let implementation = e.mem.u32(this.addr());
    let member = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x40, &args![member, low, high]);
}

// Typed from 00dbaab0
/// `hkDataObject::Value::operator_` third overload (an assignment of a `float`): the float's bit
/// pattern after the x87 round trip (`FLD`/`FSTP`, which quiets a signalling NaN) to the
/// implementation's slot 0x4c with the member (`this + 4`).
pub fn hk_data_object_value_operator_ov3(e: &mut Engine, this: Ptr, value: f32) {
    let implementation = e.mem.u32(this.addr());
    let member = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(
        implementation,
        0x4c,
        &args![member, x87_quiet_bits(value.to_bits())],
    );
}

// Typed from 00dbab10
/// `hkDataObject::Value::setVec` (Xbox PDB): the implementation's slot 0x44 with the member
/// (`this + 4`), `values` and `count`.
pub fn hk_data_object_value_set_vec(e: &mut Engine, this: Ptr, values: u32, count: u32) {
    let implementation = e.mem.u32(this.addr());
    let member = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x44, &args![member, values, count]);
}

// Typed from 00dbab30
/// `hkDataObject::Value::operator_` fourth overload: the implementation's slot 0x50 with the
/// member (`this + 4`) and `value`.
pub fn hk_data_object_value_operator_ov4(e: &mut Engine, this: Ptr, value: u32) {
    let implementation = e.mem.u32(this.addr());
    let member = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x50, &args![member, value]);
}

// Typed from 00dbab50
/// `hkDataArray::hkDataArray` (Xbox PDB): stores the implementation pointer at `this + 0` and,
/// when it is not null, adds a reference (16-bit count at +6, 32-bit count at +8). Returns `this`.
pub fn hk_data_array_constructor(e: &mut Engine, this: Ptr, implementation: u32) -> Ptr {
    e.mem.set_u32(this.addr(), implementation);
    add_reference(e, implementation);
    this
}

// Typed from 00dbab70
/// `hkDataArray::~hkDataArray` (Xbox PDB): drops the reference on the implementation at
/// `this + 0` when it is not null; at zero the implementation's slot 0 (deleting destructor) runs
/// with flag 1.
pub fn hk_data_array_destructor(e: &mut Engine, this: Ptr) {
    let implementation = e.mem.u32(this.addr());
    release_reference(e, implementation);
}

// Typed from 00dbab90
/// `hkDataArray::operator_` (engine map name; the operator is unconfirmed): builds a
/// `hkDataArray::Value` in `out`, the implementation (`this + 0`) and `index`. Returns `out`.
pub fn hk_data_array_operator(e: &mut Engine, this: Ptr, out: Ptr, index: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.mem.set_u32(out.addr(), implementation);
    e.mem.set_u32(out.addr().wrapping_add(4), index);
    out
}

// Typed from 00dbabb0
/// `hkDataArray::operator_` second overload: the same body as `00dbab90`, the implementation
/// (`this + 0`) and `index` stored into `out`. Returns `out`.
pub fn hk_data_array_operator_ov2(e: &mut Engine, this: Ptr, out: Ptr, index: u32) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    e.mem.set_u32(out.addr(), implementation);
    e.mem.set_u32(out.addr().wrapping_add(4), index);
    out
}

// Typed from 00dbabe0
/// `hkDataArray::setSize` (Xbox PDB): forwards `size` to the implementation's slot 0x10; its
/// result is returned.
pub fn hk_data_array_set_size(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x10, &args![size]).u32()
}

// Typed from 00dbac00
/// `hkDataArray::getSize` (Xbox PDB): the implementation's slot 0x14 with no arguments; its
/// result is returned.
pub fn hk_data_array_get_size(e: &mut Engine, this: Ptr) -> i32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x14, &args![]).i32()
}

// Typed from 00dbac10
/// `hkDataArray::getType` (Xbox PDB): the implementation's slot 0x4 with no arguments; its
/// result is returned.
pub fn hk_data_array_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x4, &args![]).u32()
}

// Typed from 00dbac20
/// `hkDataArray::getClass` (Xbox PDB): builds a class handle in `out` from the implementation's
/// slot 0x18 result (`00dba650`). Returns `out`.
pub fn hk_data_array_get_class(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let implementation = e.mem.u32(this.addr());
    let class = e.vcall(implementation, 0x18, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00db_a650,
        hkdataobject_a::hk_data_class_constructor(e, out, class)
    );
    out
}

// Typed from 00dbac40
/// `hkDataArray::Value::getType` (Xbox PDB): the implementation's slot 0x4 with no arguments
/// (the element index at `this + 4` is not passed); its result is returned.
pub fn hk_data_array_value_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    e.vcall(implementation, 0x4, &args![]).u32()
}

// Typed from 00dbac50
/// `hkDataArray::Value::asVec` (Xbox PDB): one word that the exe overwrites on its stack
/// (`_unused_1`) is replaced by the element at `this + 4`, and the implementation's slot 0x20 is
/// called with the element only; its result is returned.
pub fn hk_data_array_value_as_vec(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x20, &args![element]).u32()
}

// Typed from 00dbac70
/// `hkDataArray::Value::asString` (Xbox PDB): the implementation's slot 0x28 with the element
/// (`this + 4`); its result is returned.
pub fn hk_data_array_value_as_string(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x28, &args![element]).u32()
}

// Typed from 00dbac80
/// `hkDataArray::Value::asReal` (Xbox PDB): the implementation's slot 0x30 with the element
/// (`this + 4`); the value it leaves in `ST0` is returned.
pub fn hk_data_array_value_as_real(e: &mut Engine, this: Ptr) -> f32 {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x30, &args![element]).f32()
}

// Typed from 00dbac90
/// `hkDataArray::Value::asInt` (Xbox PDB): the implementation's slot 0x40 with the element
/// (`this + 4`); its result is returned.
pub fn hk_data_array_value_as_int(e: &mut Engine, this: Ptr) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let element = e.mem.u32(this.addr().wrapping_add(4));
    e.vcall(implementation, 0x40, &args![element]).u32()
}
