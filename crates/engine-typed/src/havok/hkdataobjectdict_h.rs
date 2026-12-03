//! The Havok data-object dictionary's pieces: the tuple view's vector and string getters, the pointer
//! array's constructor, the byte and real arrays' `setAll`, the multi-map index lookup, the object
//! dictionary's access by name and its object assignment, the struct array object's member value
//! and the object dictionary's integer getter. The main thread runs them; they hold no float
//! maths (the array copies move bytes).

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `hkMapBase<unsigned long,unsigned long>::getWithDefault(key, default)`.
const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil::_reserve(allocator, array, count, element size)`.
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// The C runtime's `memcpy(dst, src, n)`.
const MEM_COPY: u32 = 0x00cb_1260;
/// `hkCachedHashMap<hkStringMapOperations,hkContainerHeapAllocator>`'s lookup, `hkString::strDup`
/// and its insert.
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_DUP: u32 = 0x00cb_1410;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
/// `hkDataObjectDict::_writeAccess` and `_readAccess`.
const WRITE_ACCESS: u32 = 0x00dc_9710;
const READ_ACCESS: u32 = 0x00dc_ba40;

/// `hkArray::reserve` growth as the exe inlines it: when the capacity (without its flag bits) is
/// below `wanted`, `hkArrayUtil::_reserve` gets the larger of `wanted` and twice the capacity.
fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        e.call(
            ARRAY_RESERVE,
            &args![allocator, array, new_capacity, element_size],
        );
    }
}

/// The inlined string interning: the copy of `name` kept in `map`, made with `hkString::strDup`
/// and inserted when missing. `name` must not be null.
fn intern_string(e: &mut Engine, map: u32, name: u32) -> u32 {
    let mut interned = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
        .u32();
    if interned == 0 {
        interned = e.call(STRING_DUP, &args![name]).u32();
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    interned
}

/// [`intern_string`] through a tracker, with the null name staying null.
fn intern_name(e: &mut Engine, tracker: u32, name: u32) -> u32 {
    if name == 0 {
        0
    } else {
        intern_string(e, tracker.wrapping_add(0x4c), name)
    }
}

// Typed from 00dc7070
/// `ArrayOfTuplesImplementation::View::asVec` (Xbox PDB): tail-calls slot `0x20` of the element
/// array with the element index; its result is passed through.
pub fn array_of_tuples_view_as_vec(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x20, &args![index]).u32()
}

// Typed from 00dc70c0
/// `ArrayOfTuplesImplementation::View::asString` (Xbox PDB): tail-calls slot `0x28` of the
/// element array with the element index; its result is passed through.
pub fn array_of_tuples_view_as_string(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    let elements = e.mem.u32(tuples.wrapping_add(0x20));
    let index = e
        .mem
        .i32(this.addr().wrapping_add(0x10))
        .wrapping_add(index);
    e.vcall(elements, 0x28, &args![index]).u32()
}

// Typed from 00dc8e30
/// Unnamed method of a multi-map (the map gives it only a range): the first entry index of
/// `key`, `-1` when missing (`hkMapBase::getWithDefault` on the index map at `+0xc`).
pub fn fn_00dc8e30(e: &mut Engine, this: u32, key: u32) -> i32 {
    e.call(
        POINTER_MAP_GET_WITH_DEFAULT,
        &args![this.wrapping_add(0xc), key, 0xffff_ffffu32],
    )
    .i32()
}

// Typed from 00dc9640
/// `hkDataObjectDict::accessByName` (Xbox PDB): stores `this` at `out` and the interned copy of
/// `name` (through the tracker of the class's world; null stays null) at `out + 4`. `EAX` still
/// holds `out` on return.
pub fn hk_data_object_dict_access_by_name(e: &mut Engine, this: Ptr, out: u32, name: u32) -> u32 {
    let class = e.mem.u32(this.addr().wrapping_add(0xc));
    let world = e.mem.u32(class.wrapping_add(0xc));
    let tracker = e.mem.u32(world.wrapping_add(8));
    let interned = intern_name(e, tracker, name);
    e.mem.set_u32(out.wrapping_add(4), interned);
    e.mem.set_u32(out, this.addr());
    out
}

// Typed from 00dc97f0
/// `hkDataObjectDict::assign` (Xbox PDB): stores the object `object` (one more reference when
/// not null) as the value of the member `name`.
pub fn hk_data_object_dict_assign(e: &mut Engine, this: Ptr, name: u32, object: u32) {
    if object != 0 {
        let count = e.mem.u32(object.wrapping_add(8)).wrapping_add(1);
        e.mem.set_u32(object.wrapping_add(8), count);
    }
    e.with_stack(8, |e, access| {
        e.call(WRITE_ACCESS, &args![this, access.addr(), name, 8u32]);
        let index = e.mem.u32(access.addr().wrapping_add(4));
        let records = e.mem.u32(this.addr().wrapping_add(0x10));
        let slot = (index << 4).wrapping_add(records) + 8;
        e.mem.set_u32(slot, object);
    });
}

// Typed from 00dca040
/// Constructor of `PointerArrayImplementation` (the map gives it only a range; the vtable
/// `0x010d_6fe4` belongs to it): `+6` 0, reference count `+8` 0, an empty element array (`+0xc`
/// data 0, `+0x10` size 0, `+0x14` capacity word `0x8000_0000`), vtable `0x010d_6fe4`, and the
/// element class `class` at `+0x18` (one more reference when not null). Returns `this`.
pub fn pointer_array_implementation_construct(e: &mut Engine, this: u32, class: u32) -> u32 {
    e.mem.set_u16(this.wrapping_add(6), 0);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x8000_0000);
    e.mem.set_u32(this, 0x010d_6fe4);
    if class != 0 {
        let count = e.mem.u32(class.wrapping_add(8)).wrapping_add(1);
        e.mem.set_u32(class.wrapping_add(8), count);
    }
    e.mem.set_u32(this.wrapping_add(0x18), class);
    this
}

// Typed from 00dca210
/// `ByteArrayImplementation::setAll` (Xbox PDB): reserves `count` bytes, stores `count` as the
/// size and copies `count` bytes from `source` with `memcpy`.
pub fn byte_array_implementation_set_all(e: &mut Engine, this: u32, source: u32, count: i32) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, count, 1);
    e.mem.set_i32(array.wrapping_add(4), count);
    let data = e.mem.u32(array);
    e.call(MEM_COPY, &args![data, source, count]);
}

// Typed from 00dca5f0
/// `RealArrayImplementation::setAll` (Xbox PDB): reserves `count` floats, stores `count` as the
/// size and copies `count * 4` bytes from `source` with `memcpy`.
pub fn real_array_implementation_set_all(e: &mut Engine, this: u32, source: u32, count: i32) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, count, 4);
    let bytes = (count as u32).wrapping_mul(4);
    e.mem.set_i32(array.wrapping_add(4), count);
    let data = e.mem.u32(array);
    e.call(MEM_COPY, &args![data, source, bytes]);
}

// Typed from 00dcb1a0
/// `StructArrayImplementation::Object::getMemberValue` (Xbox PDB): stores `this` at `out` and the
/// name word of the array's record `index` at `out + 4`; returns `out`.
pub fn struct_array_object_get_member_value(
    e: &mut Engine,
    this: u32,
    out: u32,
    index: i32,
) -> u32 {
    e.mem.set_u32(out, this);
    let array = e.mem.u32(this.wrapping_add(0xc));
    let records = e.mem.u32(array.wrapping_add(0xc));
    let name = e
        .mem
        .u32(records.wrapping_add((index as u32).wrapping_mul(8)));
    e.mem.set_u32(out.wrapping_add(4), name);
    out
}

// Typed from 00dcbc50
/// `hkDataObjectDict::asInt` (Xbox PDB): `_readAccess(name)` (third word 0), then, when the member
/// info's type (`+0x10`; with no info the exe reads address `0x10`) is 1 or 2, the 64-bit value at
/// the value slot of the record it names; any other type gives 0.
pub fn hk_data_object_dict_as_int(e: &mut Engine, this: Ptr, name: u32) -> u64 {
    e.with_stack(8, |e, access| {
        e.call(READ_ACCESS, &args![this, access.addr(), name, 0u32]);
        let info = e.mem.u32(access.addr());
        let member_type = e.mem.u32(info.wrapping_add(0x10));
        if member_type.wrapping_sub(1) <= 1 {
            let index = e.mem.u32(access.addr().wrapping_add(4));
            let records = e.mem.u32(this.addr().wrapping_add(0x10));
            let slot = (index << 4).wrapping_add(records) + 8;
            let low = e.mem.u32(slot);
            let high = e.mem.u32(slot.wrapping_add(4));
            u64::from(low) | u64::from(high) << 32
        } else {
            0
        }
    })
}
