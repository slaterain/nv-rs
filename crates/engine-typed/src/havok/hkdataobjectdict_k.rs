//! More pieces of the Havok data-object dictionary: the tuple implementation's size, the vector
//! array's deleting destructor, the world dictionary's class lookup, rename and destructor, the
//! struct array implementation's object maker, clear, reserve and find, and the struct array
//! object's vector assign. The main thread runs them; they hold no float maths (the array frees
//! and the record walks are integer work). The dictionary's callees stay by address; the records
//! are read at the offsets the translation reads them.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `ArrayOfTuplesImplementation::elements` (`+0x20`) and `tuple_size` (`+0x24`).
const TUPLES_ELEMENTS: u32 = 0x20;
const TUPLES_TUPLE_SIZE: u32 = 0x24;

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkCachedHashMap`'s lookup, `hkString::strDup` and its insert.
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_DUP: u32 = 0x00cb_1410;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
/// `hkDataClass::getName`.
const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
/// The object tracker's rename method (`0x00dc_8f20`) and its teardown (`0x00dc_7750`).
const TRACKER_RENAME: u32 = 0x00dc_8f20;
const TRACKER_TEARDOWN: u32 = 0x00dc_7750;
/// `StructArrayImplementation::_findOrAdd`.
const FIND_OR_ADD: u32 = 0x00dc_b5d0;
/// `hkDataWorldDict::tracker` (`+8`) and the tracker's interned names map (`+0x4c`).
const WORLD_TRACKER: u32 = 0x08;
const TRACKER_INTERNED_NAMES: u32 = 0x4c;

/// The allocator of the memory router (`router + 0x10`).
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router.wrapping_add(0x10))
}

/// The inline `hkArray` destructor: size 0, the buffer returned through the router's allocator
/// (slot `0x10`) unless bit 31 of the capacity word says the array does not own it, then data 0
/// and capacity word `0x8000_0000`.
fn array_free(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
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
        intern_string(e, tracker.wrapping_add(TRACKER_INTERNED_NAMES), name)
    }
}

// Typed from 00dc8a40
/// `ArrayOfTuplesImplementation::getSize` (Xbox PDB): the size of the element array (slot
/// `0x14`) divided, signed, by the tuple size. A zero divisor (or `i32::MIN / -1`) is the
/// divide error the `IDIV` raises.
pub fn array_of_tuples_implementation_get_size(e: &mut Engine, this: Ptr) -> i32 {
    let elements = e.mem.u32(this.addr().wrapping_add(TUPLES_ELEMENTS));
    let size = e.vcall(elements, 0x14, &args![]).i32();
    let tuple_size = e.mem.i32(this.addr().wrapping_add(TUPLES_TUPLE_SIZE));
    match size.checked_div(tuple_size) {
        Some(count) => count,
        None => panic!("00dc8a40: IDIV faults (divide error)"),
    }
}

// Typed from 00dc9fd0
/// `VecArrayImplementation::_scalar_deleting_destructor_` (Xbox PDB): frees the element array at
/// `+0xc` (4-byte elements, unless it does not own its buffer), sets the vtable to
/// `0x010d_62f4` and, when bit 0 of `flags` is set, returns the block to the router's allocator
/// (slot `8`) with the 16-bit size kept at `+4`. Returns `this`.
pub fn vec_array_implementation_deleting_destructor(e: &mut Engine, this: u32, flags: u8) -> u32 {
    array_free(e, this.wrapping_add(0xc), 4);
    e.mem.set_u32(this, 0x010d_62f4);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(this.wrapping_add(4)));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dc7300
/// `hkDataWorldDict::findClass` (Xbox PDB): the class implementation registered under `name` in
/// the tracker's class map, or 0 (also for a null `name`).
pub fn hk_data_world_dict_find_class(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let tracker = e.mem.u32(this.addr().wrapping_add(WORLD_TRACKER));
    if name == 0 {
        return 0;
    }
    e.call(STRING_MAP_GET_WITH_DEFAULT, &args![tracker, name, 0u32])
        .u32()
}

// Typed from 00dc7320
/// `hkDataWorldDict::renameClass` (Xbox PDB): interns the current name of the class at
/// `class_handle` (`hkDataClass::getName`; a null name stays null) and hands it, with
/// `new_name`, to the tracker's unnamed method `0x00dc_8f20`.
pub fn hk_data_world_dict_rename_class(
    e: &mut Engine,
    this: Ptr,
    class_handle: u32,
    new_name: u32,
) {
    let old_name = e.call(DATA_CLASS_GET_NAME, &args![class_handle]).u32();
    let tracker = e.mem.u32(this.addr().wrapping_add(WORLD_TRACKER));
    let interned = intern_name(e, tracker, old_name);
    let tracker = e.mem.u32(this.addr().wrapping_add(WORLD_TRACKER));
    e.call(TRACKER_RENAME, &args![tracker, interned, new_name]);
}

// Typed from 00dc8080
/// `hkDataWorldDict::~hkDataWorldDict` (Xbox PDB): with a tracker, runs its teardown and
/// returns the block to the router's allocator (slot `8`, size 0x88); the vtable goes to
/// `0x010d_7510` first and `0x0102_e388` last.
pub fn hk_data_world_dict_destruct(e: &mut Engine, this: Ptr) {
    let tracker = e.mem.u32(this.addr().wrapping_add(WORLD_TRACKER));
    e.mem.set_u32(this.addr(), 0x010d_7510);
    if tracker != 0 {
        e.call(TRACKER_TEARDOWN, &args![tracker]);
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![tracker, 0x88u32]);
    }
    e.mem.set_u32(this.addr(), 0x0102_e388);
}

// Typed from 00dcb0e0
/// `StructArrayImplementation::asObject` (Xbox PDB): makes a `StructArrayImplementation::Object`
/// (0x14 bytes from the router's allocator, slot `4`: vtable `0x010d_7494`, no references, the
/// array at `+0xc`, `index` at `+0x10`) and returns it.
pub fn struct_array_implementation_as_object(e: &mut Engine, this: u32, index: i32) -> u32 {
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![0x14u32]).u32();
    e.mem.set_u16(object.wrapping_add(4), 0x14);
    e.mem.set_u32(object.wrapping_add(0xc), this);
    e.mem.set_u16(object.wrapping_add(6), 0);
    e.mem.set_u32(object.wrapping_add(8), 0);
    e.mem.set_u32(object, 0x010d_7494);
    e.mem.set_i32(object.wrapping_add(0x10), index);
    object
}

// Typed from 00dcb210
/// `StructArrayImplementation::clear` (Xbox PDB): calls slot `8` (`clear`) of the array of each
/// record, then sets the size (`+0x1c`) to 0.
pub fn struct_array_implementation_clear(e: &mut Engine, this: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(this.wrapping_add(0x10)) {
        let records = e.mem.u32(this.wrapping_add(0xc));
        let array = e.mem.u32(
            records
                .wrapping_add((index as u32).wrapping_mul(8))
                .wrapping_add(4),
        );
        e.vcall(array, 8, &args![]);
        index += 1;
    }
    e.mem.set_u32(this.wrapping_add(0x1c), 0);
}

// Typed from 00dcb250
/// `StructArrayImplementation::reserve` (Xbox PDB): calls slot `0xc` (`reserve`) of the array
/// of each record with `count`.
pub fn struct_array_implementation_reserve(e: &mut Engine, this: u32, count: i32) {
    let mut index = 0i32;
    while index < e.mem.i32(this.wrapping_add(0x10)) {
        let records = e.mem.u32(this.wrapping_add(0xc));
        let array = e.mem.u32(
            records
                .wrapping_add((index as u32).wrapping_mul(8))
                .wrapping_add(4),
        );
        e.vcall(array, 0xc, &args![count]);
        index += 1;
    }
}

// Typed from 00dcb2b0
/// `StructArrayImplementation::_find` (Xbox PDB): interns `name` through the tracker of the
/// array's class's world (null stays null) and gives the index of the first record with that
/// name word, or `-1`.
pub fn struct_array_implementation_find(e: &mut Engine, this: u32, name: u32) -> i32 {
    let class = e.mem.u32(this.wrapping_add(0x18));
    let world = e.mem.u32(class.wrapping_add(0xc));
    let tracker = e.mem.u32(world.wrapping_add(8));
    let interned = intern_name(e, tracker, name);
    let count = e.mem.i32(this.wrapping_add(0x10));
    let mut index = 0;
    if count > 0 {
        let mut record = e.mem.u32(this.wrapping_add(0xc));
        while index < count {
            if e.mem.u32(record) == interned {
                return index;
            }
            index += 1;
            record = record.wrapping_add(8);
        }
    }
    -1
}

// Typed from 00dcb790
/// `StructArrayImplementation::Object::assign_ov7` (Xbox PDB; the third stack word is not
/// read): slot `0x24` (`setVec`) of the array of the record `_findOrAdd(name)` gives, with the
/// object's index and `values`.
pub fn struct_array_object_assign_ov7(
    e: &mut Engine,
    this: u32,
    name: u32,
    values: u32,
    _unused_3: u32,
) {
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
    e.vcall(implementation, 0x24, &args![object_index, values]);
}
