//! The Havok data objects' array implementations: the element accessors and size setters of the
//! `VecArrayImplementation`, `BasicArrayImplementation`, `PointerArrayImplementation`,
//! `ByteArrayImplementation` and `IntArrayImplementation` classes, and an `ArrayOfTuples` view's
//! tuple size. The arrays are an `hkArray` at `+0xc` of their object (data, size, capacity and
//! flags); reserving goes through the memory router's allocator and `hkArrayUtil::_reserve` by
//! address, exactly as the translation does.
//!
//! **Threads.** [`Threads::Both`](engine_core::typed::Threads): the arrays are made and read on
//! the main thread and on the Havok threads. **Floats.** None of these functions does float maths.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator an array grows through.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil::_reserve` (`0x00c9_08c0`).
const ARRAY_RESERVE: u32 = 0x00c9_08c0;

/// The allocator of the memory router (`router + 0x10`).
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + 0x10)
}

/// `hkArray::reserve` growth as the translation inlines it: when the capacity (without its flag
/// bits) is below `wanted`, `hkArrayUtil::_reserve` gets the larger of `wanted` and twice the
/// capacity.
fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        e.call(
            ARRAY_RESERVE,
            &args![allocator, array, new_capacity, element_size],
        );
    }
}

/// `setSize` of an array of 4-byte elements at `array` as the translation inlines it: the capacity
/// grows if needed, new elements are zeroed and the size is stored.
fn word_array_set_size(e: &mut Engine, array: u32, size: i32) {
    array_reserve(e, array, size, 4);
    let old_size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let added = size.wrapping_sub(old_size);
    if added > 0 {
        let mut destination = data.wrapping_add((old_size as u32).wrapping_mul(4));
        for _ in 0..added {
            e.mem.set_u32(destination, 0);
            destination = destination.wrapping_add(4);
        }
    }
    e.mem.set_i32(array + 4, size);
}

// Typed from 00dc6fe0
/// `ArrayOfTuplesImplementation::View::getSize` (Xbox PDB): the number of elements per tuple
/// (`+0xc` the owning array of tuples, `+0x24` its tuple size).
pub fn array_of_tuples_view_get_size(e: &mut Engine, this: Ptr) -> i32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0x0c));
    e.mem.i32(tuples.wrapping_add(0x24))
}

// Typed from 00dc9b10
/// `VecArrayImplementation::clear` (Xbox PDB): sets the element count (`+0x10`) to 0.
pub fn vec_array_implementation_clear(e: &mut Engine, this: u32) {
    e.mem.set_u32(this + 0x10, 0);
}

// Typed from 00dc9bc0
/// Unnamed function (the map gives it only a range) that answers 8 and reads nothing.
pub fn fn_00dc9bc0(_e: &mut Engine) -> u32 {
    8
}

// Typed from 00dc9bd0
/// `BasicArrayImplementation<hkDataObjectImpl*,8>::setSize` (Xbox PDB): sets the element count
/// of the 4-byte element array at `+0xc` to `size`, growing it and zeroing the new elements.
pub fn basic_array_implementation_object_set_size(e: &mut Engine, this: u32, size: i32) {
    word_array_set_size(e, this + 0xc, size);
}

// Typed from 00dc9cd0
/// `BasicArrayImplementation<unsigned char,1>::reserve` (Xbox PDB): reserves `count` bytes of the
/// element array at `+0xc`.
pub fn basic_array_implementation_u8_reserve(e: &mut Engine, this: u32, count: i32) {
    array_reserve(e, this + 0xc, count, 1);
}

// Typed from 00dc9d70
/// `BasicArrayImplementation<__int64,2>::reserve` (Xbox PDB): reserves `count` 8-byte elements of
/// the element array at `+0xc`.
pub fn basic_array_implementation_i64_reserve(e: &mut Engine, this: u32, count: i32) {
    array_reserve(e, this + 0xc, count, 8);
}

// Typed from 00dc9e20
/// `BasicArrayImplementation<hkDataObjectImpl*,8>::reserve` (Xbox PDB): reserves `count` 4-byte
/// elements of the element array at `+0xc`.
pub fn basic_array_implementation_object_reserve(e: &mut Engine, this: u32, count: i32) {
    array_reserve(e, this + 0xc, count, 4);
}

// Typed from 00dca080
/// `PointerArrayImplementation::asObject` (Xbox PDB): the pointer at element `index`.
pub fn pointer_array_implementation_as_object(e: &mut Engine, this: u32, index: i32) -> u32 {
    let data = e.mem.u32(this + 0xc);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00dca1e0
/// `ByteArrayImplementation::asInt` (Xbox PDB): the byte at `index`, zero-extended.
pub fn byte_array_implementation_as_int(e: &mut Engine, this: u32, index: i32) -> u32 {
    let data = e.mem.u32(this + 0xc);
    u32::from(e.mem.u8(data.wrapping_add(index as u32)))
}

// Typed from 00dca1f0
/// `ByteArrayImplementation::setInt` (Xbox PDB): stores the low byte of `value` at `index`.
pub fn byte_array_implementation_set_int(e: &mut Engine, this: u32, index: i32, value: u8) {
    let data = e.mem.u32(this + 0xc);
    e.mem.set_u8(data.wrapping_add(index as u32), value);
}

// Typed from 00dca280
/// `IntArrayImplementation::asInt` (Xbox PDB): the low word of the 8-byte element `index`.
pub fn int_array_implementation_as_int(e: &mut Engine, this: u32, index: i32) -> u32 {
    let data = e.mem.u32(this + 0xc);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8)))
}
