//! More of the Havok SDK's data object dictionary: the data-object dictionary's world and
//! tracker accessors, the array implementations' reserve, set-size and element reads, and the
//! unnamed count helper. The Havok family runs on both threads (`Threads::Both`); the one float
//! here is only loaded and returned in `ST0` (`FLD`), never computed with, so its signalling
//! NaNs are quieted on the bits as the x87 load does.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil`'s growth step and `_reserve` (`0x00c9_0940`, `0x00c9_08c0`), both cdecl.
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// `hkCachedHashMap` iteration (the string map): `getIterator`, `getValue`, `getNext` and
/// `isValid(out, iterator)`.
const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

/// The allocator of the memory router (`router + 0x10`), as the translation reads it.
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + 0x10)
}

/// `hkArray::reserve` growth as the exe inlines it: when the capacity (without its flag bits)
/// is below `wanted`, `hkArrayUtil::_reserve` gets the larger of `wanted` and twice the capacity.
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

/// First half of `hkArray::pushBack`: when `size` equals the capacity the array grows through
/// `hkArrayUtil` with the router's allocator.
fn array_grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        e.call(ARRAY_GROW, &args![allocator, array, element_size]);
    }
}

/// `hkArray<void*>::pushBack` as the exe inlines it.
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

/// `hkCachedHashMap::isValid(&out, iterator)`: the flag byte it stores.
fn string_map_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        e.call(STRING_MAP_IS_VALID, &args![map, flag.addr(), iterator]);
        e.mem.u8(flag.addr()) != 0
    })
}

/// The iteration loop the exe inlines: `getIterator`, then while `isValid` calls `body` on the
/// entry's `getValue` and moves on with `getNext`.
fn string_map_for_each(e: &mut Engine, map: u32, mut body: impl FnMut(&mut Engine, u32)) {
    let mut iterator = e.call(STRING_MAP_GET_ITERATOR, &args![map]).u32();
    while string_map_is_valid(e, map, iterator) {
        let value = e.call(STRING_MAP_GET_VALUE, &args![map, iterator]).u32();
        body(e, value);
        iterator = e.call(STRING_MAP_GET_NEXT, &args![map, iterator]).u32();
    }
}

/// `setSize` of an array of 4-byte elements at `array` as the exe inlines it: the capacity
/// grows if needed, new elements are zeroed (`REP STOSD`) and the size is stored.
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

/// The shared body of the int array's `setAll`s: reserve `count` 8-byte elements, store the
/// count and convert the `count` bytes at `source`.
fn int_array_set_all_with(
    e: &mut Engine,
    this: u32,
    source: u32,
    count: i32,
    convert: impl Fn(u8) -> (u32, u32),
) {
    let array = this + 0xc;
    array_reserve(e, array, count, 8);
    e.mem.set_i32(array + 4, count);
    let mut index = 0i32;
    while index < count {
        let byte = e.mem.u8(source.wrapping_add(index as u32));
        let (low, high) = convert(byte);
        let data = e.mem.u32(array);
        let element = data.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(element, low);
        e.mem.set_u32(element + 4, high);
        index += 1;
    }
}

// Typed from 00dca2f0
/// `IntArrayImplementation::setAll` (Xbox PDB): sets the array to the `count` bytes at `source`
/// read as booleans (non-zero is 1, zero is 0), as 64-bit values.
pub fn int_array_implementation_set_all(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_set_all_with(e, this, source, count, |byte| (u32::from(byte != 0), 0));
}

// Typed from 00dc72f0
/// `hkDataWorldDict::getType` (Xbox PDB): stores the type code `1` at `out` and returns `out`
/// (left in `EAX`). `this` (ECX) is not read.
pub fn hk_data_world_dict_get_type(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u32(out, 1);
    out
}

// Typed from 00dc7390
/// `hkDataWorldDict::findAllClasses` (Xbox PDB): tail-calls `ObjectTracker::findTrackedClasses`
/// with the tracker and the result array `out`.
pub fn hk_data_world_dict_find_all_classes(e: &mut Engine, this: Ptr, out: u32) {
    let tracker_address = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        FAMILY,
        0x00dc_9240,
        object_tracker_find_tracked_classes(e, tracker_address, out)
    );
}

// Typed from 00dc73e0
/// Unnamed fragment of this unit (the map gives it only a range): `(EAX >> 2) + 3`, with the
/// input in the register `EAX`, which is the first word here.
pub fn fn_00dc73e0(_e: &mut Engine, eax: u32) -> u32 {
    (eax >> 2).wrapping_add(3)
}

// Typed from 00dc9b20
/// `VecArrayImplementation::reserve` (Xbox PDB): reserves `stride * count` elements (4 bytes
/// each) of the element array at `+0xc`.
pub fn vec_array_implementation_reserve(e: &mut Engine, this: u32, count: i32) {
    let wanted = e.mem.i32(this + 0x18).wrapping_mul(count);
    array_reserve(e, this + 0xc, wanted, 4);
}

// Typed from 00dc9b60
/// `VecArrayImplementation::setSize` (Xbox PDB): sets the element count to `stride * count`,
/// growing the array and zeroing the new elements.
pub fn vec_array_implementation_set_size(e: &mut Engine, this: u32, count: i32) {
    let size = e.mem.i32(this + 0x18).wrapping_mul(count);
    word_array_set_size(e, this + 0xc, size);
}

// Typed from 00dcb170
/// `StructArrayImplementation::Object::isValid` (Xbox PDB): whether `index` (signed) is below
/// the array's record count.
pub fn struct_array_object_is_valid(e: &mut Engine, this: u32, index: i32) -> bool {
    let array = e.mem.u32(this + 0xc);
    index < e.mem.i32(array + 0x10)
}

// Typed from 00dc9240
/// `hkDataWorldDict::ObjectTracker::findTrackedClasses` (Xbox PDB): appends every value of the
/// class map (`this` is the string map at the start of the tracker) to the `hkArray` `out`.
pub fn object_tracker_find_tracked_classes(e: &mut Engine, this: u32, out: u32) {
    string_map_for_each(e, this, |e, class| {
        array_push_word(e, out, class);
    });
}

// Typed from 00dc9ab0
/// `VecArrayImplementation::asVec` (Xbox PDB): the address of the vector `index`: the data
/// pointer plus `stride * index * 4` bytes (a signed 32-bit product).
pub fn vec_array_implementation_as_vec(e: &mut Engine, this: u32, index: i32) -> u32 {
    let stride = e.mem.i32(this + 0x18);
    let data = e.mem.u32(this + 0xc);
    data.wrapping_add((stride.wrapping_mul(index) as u32).wrapping_mul(4))
}

// Typed from 00dca5c0
/// `RealArrayImplementation::asReal` (Xbox PDB): the float at `index`, loaded with `FLD` and
/// handed back in `ST0` (hence the `f64` result).
pub fn real_array_implementation_as_real(e: &mut Engine, this: u32, index: i32) -> f64 {
    let data = e.mem.u32(this + 0xc);
    let bits = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
    f64::from(f32::from_bits(x87_quiet_bits(bits)))
}

// Typed from 00dcac10
/// `hkDataClassDict::getName` (Xbox PDB): the name in the class-name handle at `+0x10`
/// (its field `+8`).
pub fn hk_data_class_dict_get_name(e: &mut Engine, this: Ptr) -> u32 {
    let handle = e.mem.u32(this.addr().wrapping_add(0x10));
    e.mem.u32(handle + 8)
}
