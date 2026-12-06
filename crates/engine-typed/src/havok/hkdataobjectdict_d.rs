//! `hkdataobjectdict`'s array implementations and dictionary accessors, typed natively: a
//! tuple array's view, the vector array's type and size, the byte array's constructor, the class
//! dictionary's version setter and member count, the world dictionary's object lookups by class and
//! its cast, the class dictionary's string interning, an object dictionary's real accessor and the
//! int array's four setters.
//!
//! **Threads.** These are the dictionary and array helpers the Havok step and the scene's update
//! reach on both the main and the Havok threads: [`Threads::Both`] through the family.
//! **Floats.** The only float is the real accessor's: it loads the stored `f32` through the x87
//! (`x87_quiet`) and hands it back as `f64`, as the exe does, so no rounding is added here.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// The memory router (`0x00c8_5750`).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil::_reserve` (`0x00c9_08c0`).
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// `hkCachedHashMap<...>` lookup and insert (`0x00d8_7800`, `0x00d8_74d0`).
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
/// `hkString::strDup` (`0x00cb_1410`).
const STRING_DUP: u32 = 0x00cb_1410;
/// `ObjectTracker::findTrackedObjectsByBase` (`0x00dc_92d0`).
const TRACKER_FIND_OBJECTS_BY_BASE: u32 = 0x00dc_92d0;
/// `ObjectTracker::retractCastedObject` (`0x00dc_ab50`).
const TRACKER_RETRACT_CASTED_OBJECT: u32 = 0x00dc_ab50;
/// `hkDataObjectDict::_readAccess` (`0x00dc_ba40`).
const OBJECT_DICT_READ_ACCESS: u32 = 0x00dc_ba40;

/// The interned copy of `name` through the tracker's interned-name map (`+0x4c`): the copy already
/// there, or a `strDup` of it inserted into the map. A null name stays null.
fn intern_name(e: &mut Engine, tracker: u32, name: u32) -> u32 {
    if name == 0 {
        return 0;
    }
    let map = tracker.wrapping_add(0x4c);
    let mut interned = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
        .u32();
    if interned == 0 {
        interned = e.call(STRING_DUP, &args![name]).u32();
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    interned
}

/// The inline `hkArray::reserve` growth: the router's allocator is always taken first; when the
/// capacity word's low 30 bits are below `wanted`, `_reserve` gets the larger of `wanted` and twice
/// the capacity.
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

/// The loop the exe repeats in the int array's `setAll` overloads: reserves `count` 8-byte
/// elements at `this + 0xc`, stores `count` as the size and writes each element as the `(low,
/// high)` words `read` makes of the source element `index`.
fn int_array_fill(
    e: &mut Engine,
    this: u32,
    count: i32,
    value_at: impl Fn(&Engine, i32) -> (u32, u32),
) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, count, 8);
    e.mem.set_i32(array.wrapping_add(4), count);
    let mut index = 0i32;
    while index < count {
        let (low, high) = value_at(e, index);
        let data = e.mem.u32(array);
        let element = data.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(element, low);
        e.mem.set_u32(element.wrapping_add(4), high);
        index += 1;
    }
}

// Typed from 00dc8a60
/// `ArrayOfTuplesImplementation::asArray` (Xbox PDB): points the embedded view at tuple `index`
/// (`+0x1c` = `tuple_size * index`) and returns the view (`this + 0xc`).
pub fn as_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let at = this.addr();
    let tuple_size = e.mem.i32(at.wrapping_add(0x24));
    e.mem
        .set_i32(at.wrapping_add(0x1c), tuple_size.wrapping_mul(index));
    at.wrapping_add(0xc)
}

// Typed from 00dc9a80
/// `VecArrayImplementation::getType` (Xbox PDB): the type code for the stride at `+0x18`: 4
/// gives 4, 0xc gives 6, 0x10 gives 7 and anything else gives 0.
pub fn vec_get_type(e: &mut Engine, this: u32) -> u32 {
    match e.mem.u32(this.wrapping_add(0x18)) {
        4 => 4,
        0xc => 6,
        0x10 => 7,
        _ => 0,
    }
}

// Typed from 00dc9b00
/// `VecArrayImplementation::getSize` (Xbox PDB): the element count (`+0x10`) divided, signed, by
/// the stride (`+0x18`). A zero divisor (or `i32::MIN / -1`) is the divide error `IDIV` raises.
pub fn vec_get_size(e: &mut Engine, this: u32) -> i32 {
    let count = e.mem.i32(this.wrapping_add(0x10));
    let stride = e.mem.i32(this.wrapping_add(0x18));
    match count.checked_div(stride) {
        Some(size) => size,
        None => panic!("00dc9b00: IDIV faults (divide error)"),
    }
}

// Typed from 00dca1c0
/// Constructor of `ByteArrayImplementation` (the vtable `0x010d_707c` belongs to it): `+6` 0,
/// reference count `+8` 0, an empty element array (`+0xc` data 0, `+0x10` size 0, `+0x14` capacity
/// word `0x8000_0000`) and the vtable. Returns `this`.
pub fn byte_array_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this.wrapping_add(6), 0);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x8000_0000);
    e.mem.set_u32(this, 0x010d_707c);
    this
}

// Typed from 00dc72e0
/// `hkDataWorldDict::setClassVersion` (Xbox PDB): stores `version` in the class implementation
/// held by the handle at `class_handle`. `this` is not read.
pub fn set_class_version(e: &mut Engine, _this: Ptr, class_handle: u32, version: i32) {
    let class = e.mem.u32(class_handle);
    e.mem.set_i32(class.wrapping_add(0x14), version);
}

// Typed from 00dc73a0
/// `hkDataWorldDict::findObjectsByExactClass` (Xbox PDB): empties the result array `out` (size 0),
/// then `ObjectTracker::findTrackedObjectsByBase(name, 0, 1, out)`.
pub fn find_objects_by_exact_class(e: &mut Engine, this: Ptr, class_name: u32, out: u32) {
    let tracker = e.mem.u32(this.addr().wrapping_add(8));
    e.mem.set_u32(out.wrapping_add(4), 0);
    e.call(
        TRACKER_FIND_OBJECTS_BY_BASE,
        &args![tracker, class_name, 0u32, 1u32, out],
    );
}

// Typed from 00dc73c0
/// `hkDataWorldDict::findObjectsByBaseClass` (Xbox PDB): empties the result array `out` (size 0),
/// then `ObjectTracker::findTrackedObjectsByBase(name, 1, 1, out)`.
pub fn find_objects_by_base_class(e: &mut Engine, this: Ptr, class_name: u32, out: u32) {
    let tracker = e.mem.u32(this.addr().wrapping_add(8));
    e.mem.set_u32(out.wrapping_add(4), 0);
    e.call(
        TRACKER_FIND_OBJECTS_BY_BASE,
        &args![tracker, class_name, 1u32, 1u32, out],
    );
}

// Typed from 00dc9570
/// `StructArrayImplementation::Object::intern`'s helper (the map names it
/// `hkDataWorldDict::ObjectTracker::intern`, but it reads the tracker through `this + 0xc` (a
/// world) and then `+8`): stores the interned copy of `name` (null stays null) at `out` and
/// returns `out`.
pub fn intern(e: &mut Engine, this: Ptr, out: u32, name: u32) -> u32 {
    let world = e.mem.u32(this.addr().wrapping_add(0xc));
    let tracker = e.mem.u32(world.wrapping_add(8));
    let interned = intern_name(e, tracker, name);
    e.mem.set_u32(out, interned);
    out
}

// Typed from 00dcad80
/// `hkDataClassDict::getNumMembers` (Xbox PDB): the declared member count of this class plus
/// those of every ancestor.
pub fn get_num_members(e: &mut Engine, this: Ptr) -> i32 {
    let at = this.addr();
    let mut total = e.mem.i32(at.wrapping_add(0x2c));
    let mut parent = e.mem.u32(at.wrapping_add(0x18));
    while parent != 0 {
        total = total.wrapping_add(e.mem.i32(parent.wrapping_add(0x2c)));
        parent = e.mem.u32(parent.wrapping_add(0x18));
    }
    total
}

// Typed from 00dcbd10
/// `hkDataObjectDict::asReal` (Xbox PDB): `_readAccess(name)` for a real member (third word 3),
/// then the float at the value slot of the record it names, loaded with `FLD` and handed back in
/// `ST0` (hence the `f64` result).
pub fn as_real(e: &mut Engine, this: Ptr, name: u32) -> f64 {
    e.with_stack(8, |e, access| {
        let access = access.addr();
        e.call(OBJECT_DICT_READ_ACCESS, &args![this, access, name, 3u32]);
        let index = e.mem.u32(access.wrapping_add(4));
        let records = e.mem.u32(this.addr().wrapping_add(0x10));
        let slot = (index << 4).wrapping_add(records) + 8;
        let bits = e.mem.u32(slot);
        f64::from(x87_quiet(f32::from_bits(bits)))
    })
}

// Typed from 00dca420
/// `IntArrayImplementation::setAll_ov4` (Xbox PDB): sets the array to the `count` 16-bit values at
/// `source` read as signed, sign-extended to 64-bit values.
pub fn int_array_set_all_ov4(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_fill(e, this, count, |e, index| {
        let value = i32::from(
            e.mem
                .i16(source.wrapping_add((index as u32).wrapping_mul(2))),
        );
        (value as u32, (value >> 31) as u32)
    });
}

// Typed from 00dca480
/// `IntArrayImplementation::setAll_ov5` (Xbox PDB): sets the array to the `count` 16-bit values at
/// `source` read as unsigned, zero-extended to 64-bit values.
pub fn int_array_set_all_ov5(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_fill(e, this, count, |e, index| {
        let value = u32::from(
            e.mem
                .u16(source.wrapping_add((index as u32).wrapping_mul(2))),
        );
        (value, 0)
    });
}

// Typed from 00dca4e0
/// `IntArrayImplementation::setAll_ov6` (Xbox PDB): sets the array to the `count` 32-bit values at
/// `source` read as signed, sign-extended to 64-bit values.
pub fn int_array_set_all_ov6(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_fill(e, this, count, |e, index| {
        let value = e
            .mem
            .i32(source.wrapping_add((index as u32).wrapping_mul(4)));
        (value as u32, (value >> 31) as u32)
    });
}

// Typed from 00dca540
/// `IntArrayImplementation::setAll_ov7` (Xbox PDB): sets the array from the `count` 64-bit values
/// at `source`, of which only the low 32 bits are read, sign-extended to 64-bit values.
pub fn int_array_set_all_ov7(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_fill(e, this, count, |e, index| {
        let value = e
            .mem
            .i32(source.wrapping_add((index as u32).wrapping_mul(8)));
        (value as u32, (value >> 31) as u32)
    });
}

// Typed from 00dc7dc0
/// `hkDataWorldDict::castObject` (Xbox PDB): tail-calls `ObjectTracker::retractCastedObject` with
/// the tracker and the words the two pointers `first` and `second` point at.
pub fn cast_object(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let tracker = e.mem.u32(this.addr().wrapping_add(8));
    let first_word = e.mem.u32(first);
    let second_word = e.mem.u32(second);
    e.call(
        TRACKER_RETRACT_CASTED_OBJECT,
        &args![tracker, first_word, second_word],
    );
}
