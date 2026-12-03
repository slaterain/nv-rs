//! The `StructArrayImplementation::Object` accessors of `hkDataObjectDict`: reading a member as a
//! vector, integer, real, half or object, and assigning one as an object, array, string, 64-bit
//! word or integer. Each finds (or finds or adds) the record of the member name in the object's
//! array and forwards to one slot of that record's array at the object's own index.

use engine_core::{args, Engine};

/// The record implementation and index a reading accessor forwards to: `_find(name)` in the
/// object's array, then that record's array and the object's index.
fn object_target(e: &mut Engine, this: u32, name: u32) -> (u32, u32) {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let found = e.call(0x00dc_b2b0, &args![array, name]).i32();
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

/// The record implementation and index an assigning accessor forwards to: `_findOrAdd(name)` in
/// the object's array, then that record's array and the object's index.
fn object_assign_target(e: &mut Engine, this: u32, name: u32) -> (u32, u32) {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let found = e.call(0x00dc_b5d0, &args![array, name]).i32();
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

// Typed from 00dcb340
/// `StructArrayImplementation::Object::asVec` (Xbox PDB; the second stack word is not read):
/// slot `0x20` (`asVec`) of the record's array with the object's index.
pub fn as_vec(e: &mut Engine, this: u32, name: u32, _unused_2: u32) -> u32 {
    let (implementation, object_index) = object_target(e, this, name);
    e.vcall(implementation, 0x20, &args![object_index]).u32()
}

// Typed from 00dcb3d0
/// `StructArrayImplementation::Object::asInt` (Xbox PDB): slot `0x40` (`asInt`) of the record's
/// array with the object's index, sign-extended to 64 bits (`CDQ`).
pub fn as_int(e: &mut Engine, this: u32, name: u32) -> u64 {
    let (implementation, object_index) = object_target(e, this, name);
    let value = e.vcall(implementation, 0x40, &args![object_index]).u32();
    i64::from(value as i32) as u64
}

// Typed from 00dcb400
/// `StructArrayImplementation::Object::asReal` (Xbox PDB): slot `0x30` (`asReal`) of the record's
/// array with the object's index; the `ST0` result is passed through (hence `f64`).
pub fn as_real(e: &mut Engine, this: u32, name: u32) -> f64 {
    let (implementation, object_index) = object_target(e, this, name);
    e.vcall(implementation, 0x30, &args![object_index]).f64()
}

// Typed from 00dcb430
/// `StructArrayImplementation::Object::asHalf` (Xbox PDB): slot `0x38` of the record's array,
/// given `out` and the object's index; returns `out`.
pub fn as_half(e: &mut Engine, this: u32, out: u32, name: u32) -> u32 {
    let (implementation, object_index) = object_target(e, this, name);
    e.vcall(implementation, 0x38, &args![out, object_index]);
    out
}

// Typed from 00dcb460
/// `StructArrayImplementation::Object::asObject` (Xbox PDB): slot `0x50` (`asObject`) of the
/// record's array with the object's index.
pub fn as_object(e: &mut Engine, this: u32, name: u32) -> u32 {
    let (implementation, object_index) = object_target(e, this, name);
    e.vcall(implementation, 0x50, &args![object_index]).u32()
}

// Typed from 00dcb690
/// `StructArrayImplementation::Object::assign_ov2` (Xbox PDB): slot `0x54` (`setObject`) of the
/// record's array with the object's index and `object`.
pub fn assign_ov2(e: &mut Engine, this: u32, name: u32, object: u32) {
    let (implementation, object_index) = object_assign_target(e, this, name);
    e.vcall(implementation, 0x54, &args![object_index, object]);
}

// Typed from 00dcb6c0
/// `StructArrayImplementation::Object::assign_ov3` (Xbox PDB): slot `0x5c` (`setArray`) of the
/// record's array with the object's index and `array`.
pub fn assign_ov3(e: &mut Engine, this: u32, name: u32, array: u32) {
    let (implementation, object_index) = object_assign_target(e, this, name);
    e.vcall(implementation, 0x5c, &args![object_index, array]);
}

// Typed from 00dcb6f0
/// `StructArrayImplementation::Object::assign_ov4` (Xbox PDB): slot `0x2c` (`setString`) of the
/// record's array with the object's index and `text`.
pub fn assign_ov4(e: &mut Engine, this: u32, name: u32, text: u32) {
    let (implementation, object_index) = object_assign_target(e, this, name);
    e.vcall(implementation, 0x2c, &args![object_index, text]);
}

// Typed from 00dcb760
/// `StructArrayImplementation::Object::assign_ov6` (Xbox PDB): slot `0x3c` of the record's array
/// with the object's index and `value`.
pub fn assign_ov6(e: &mut Engine, this: u32, name: u32, value: u32) {
    let (implementation, object_index) = object_assign_target(e, this, name);
    e.vcall(implementation, 0x3c, &args![object_index, value]);
}

// Typed from 00dcb820
/// `StructArrayImplementation::Object::assign_ov10` (Xbox PDB): slot `0x44` (`setInt`) of the
/// record's array with the object's index and `value`.
pub fn assign_ov10(e: &mut Engine, this: u32, name: u32, value: u32) {
    let (implementation, object_index) = object_assign_target(e, this, name);
    e.vcall(implementation, 0x44, &args![object_index, value]);
}
