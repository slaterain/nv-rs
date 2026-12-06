//! The Havok data-object dictionary's remaining pieces: the tuple view's setters and its real,
//! int, int64, object and array getters, the array of tuples' reserve and setSize, and the struct
//! array object's 64-bit assignment. The main thread runs them; the only float is the tuple view's
//! real getter, which passes the callee's `ST0` through unchanged.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

// Typed from 00dc7090
/// `ArrayOfTuplesImplementation::View::setVec` (Xbox PDB): slot `0x24` of the element array
/// (`setVec`) with the element index and `value`.
pub fn array_of_tuples_view_set_vec(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x24, &args![index, value]);
}

// Typed from 00dc70e0
/// `ArrayOfTuplesImplementation::View::setString` (Xbox PDB): slot `0x2c` of the element array
/// (`setString`) with the element index and `value`.
pub fn array_of_tuples_view_set_string(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x2c, &args![index, value]);
}

// Typed from 00dc7110
/// `ArrayOfTuplesImplementation::View::asReal` (Xbox PDB): tail-calls slot `0x30` of the element
/// array with the element index. The callee's `ST0` result is passed through unchanged, hence the
/// `f64` result.
pub fn array_of_tuples_view_as_real(e: &mut Engine, this: Ptr, index: i32) -> f64 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x30, &args![index]).f64()
}

// Typed from 00dc7160
/// `ArrayOfTuplesImplementation::View::asInt` (Xbox PDB): tail-calls slot `0x40` of the element
/// array with the element index; its result is passed through.
pub fn array_of_tuples_view_as_int(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x40, &args![index]).u32()
}

// Typed from 00dc71b0
/// `ArrayOfTuplesImplementation::View::asInt64` (Xbox PDB): tail-calls slot `0x48` of the element
/// array with the element index; its `EDX:EAX` result is passed through.
pub fn array_of_tuples_view_as_int64(e: &mut Engine, this: Ptr, index: i32) -> u64 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x48, &args![index]).u64()
}

// Typed from 00dc7200
/// `ArrayOfTuplesImplementation::View::asObject` (Xbox PDB): tail-calls slot `0x50` of the element
/// array with the element index; its result is passed through.
pub fn array_of_tuples_view_as_object(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x50, &args![index]).u32()
}

// Typed from 00dc7250
/// `ArrayOfTuplesImplementation::View::asArray` (Xbox PDB): tail-calls slot `0x58` of the element
/// array with the element index; its result is passed through.
pub fn array_of_tuples_view_as_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x58, &args![index]).u32()
}

// Typed from 00dc8a00
/// `ArrayOfTuplesImplementation::reserve` (Xbox PDB): tail-calls slot `0xc` of the element array
/// with `count * tuple_size` elements.
pub fn array_of_tuples_implementation_reserve(e: &mut Engine, this: Ptr, count: i32) {
    let elements = e.mem.u32(this.addr().wrapping_add(0x20));
    let tuple_size = e.mem.i32(this.addr().wrapping_add(0x24));
    e.vcall(elements, 0xc, &args![tuple_size.wrapping_mul(count)]);
}

// Typed from 00dc8a20
/// `ArrayOfTuplesImplementation::setSize` (Xbox PDB): tail-calls slot `0x10` of the element array
/// with `count * tuple_size` elements.
pub fn array_of_tuples_implementation_set_size(e: &mut Engine, this: Ptr, count: i32) {
    let elements = e.mem.u32(this.addr().wrapping_add(0x20));
    let tuple_size = e.mem.i32(this.addr().wrapping_add(0x24));
    e.vcall(elements, 0x10, &args![tuple_size.wrapping_mul(count)]);
}

// Typed from 00dcb850
/// `StructArrayImplementation::Object::assign_ov11` (Xbox PDB): slot `0x4c` (`setInt64`) of the
/// array of the record `_findOrAdd(name)` gives, with the object's index and the two words of
/// `value`.
#[allow(clippy::cast_possible_truncation)] // The low and high words of value, as the exe passes them.
pub fn struct_array_object_assign_ov11(e: &mut Engine, this: u32, name: u32, value: u64) {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let found = e.call(0x00dc_b5d0, &args![array, name]).i32();
    let array = e.mem.u32(this.wrapping_add(0xc));
    let records = e.mem.u32(array.wrapping_add(0xc));
    let implementation = e
        .mem
        .u32(records.wrapping_add((found as u32).wrapping_mul(8)) + 4);
    let object_index = e.mem.u32(this.wrapping_add(0x10));
    e.vcall(
        implementation,
        0x4c,
        &args![object_index, value as u32, (value >> 32) as u32],
    );
}
