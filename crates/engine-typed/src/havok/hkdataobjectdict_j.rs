//! The `hkdataobjectdict` pieces typed natively: a tuple view's real, int, 64-bit, object and
//! array setters, the world dictionary's contents and object lookups, an object dictionary's
//! self-destruct, the vector array's `setVec`, and the pointer array's destructor.
//!
//! **Threads.** These are the dictionary and array helpers the Havok step and the scene's update
//! reach on both the main and the Havok threads: [`Threads::Both`] through the family.
//! **Floats.** The tuple view's real setter and the vector array's `setVec` only move a stored
//! `f32` through an `FLD`/`FSTP` pair (`x87_quiet`, `x87_quiet_bits`), as the exe does: no
//! arithmetic and no rounding is added here.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, Engine};

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator freed through.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkDataObject::hkDataObject(impl)` (`0x00db_a760`).
const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
/// `hkDataClassDict::getMemberInfoByName` (`0x00dc_8e50`).
const CLASS_DICT_MEMBER_INFO: u32 = 0x00dc_8e50;
/// `_anonymous_namespace_::Union::clearArray` (`0x00dc_88c0`).
const UNION_CLEAR_ARRAY: u32 = 0x00dc_88c0;

/// The allocator of the memory router (`router + 0x10`).
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router.wrapping_add(0x10))
}

/// The inline `hkArray` destructor: size 0, the buffer returned through the router's allocator
/// (slot `0x10`) unless bit 31 of the capacity word says the array does not own it, then data 0
/// and capacity word `0x8000_0000`. `element_size` is the exe's per-element byte multiplier.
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

/// Drops one reference of the counted object at `object` (field `+8`) and runs its deleting
/// destructor (slot `0`, argument `1`) when the count reaches zero.
fn release_object(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(object.wrapping_add(8), count);
    if count == 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

/// [`release_object`] for a pointer that may be null.
fn release_object_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        release_object(e, object);
    }
}

/// The array implementation behind a tuple view (`view.tuples.elements`).
fn view_elements(e: &Engine, this: u32) -> u32 {
    let tuples = e.mem.u32(this.wrapping_add(0xc));
    e.mem.u32(tuples.wrapping_add(0x20))
}

/// The element index `index` of a tuple view in the element array.
fn view_element_index(e: &Engine, this: u32, index: i32) -> i32 {
    e.mem.i32(this.wrapping_add(0x10)).wrapping_add(index)
}

// Typed from 00dc7130
/// `ArrayOfTuplesImplementation::View::setReal` (Xbox PDB): slot `0x34` of the element array with
/// the element index and the float, which goes through an `FLD`/`FSTP` pair.
pub fn array_of_tuples_view_set_real(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    let elements = view_elements(e, this.addr());
    let index = view_element_index(e, this.addr(), index);
    e.vcall(elements, 0x34, &args![index, x87_quiet(value)]);
}

// Typed from 00dc7180
/// `ArrayOfTuplesImplementation::View::setInt` (Xbox PDB): slot `0x44` of the element array with
/// the element index and `value`.
pub fn array_of_tuples_view_set_int(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    let elements = view_elements(e, this.addr());
    let index = view_element_index(e, this.addr(), index);
    e.vcall(elements, 0x44, &args![index, value]);
}

// Typed from 00dc71d0
/// `ArrayOfTuplesImplementation::View::setInt64` (Xbox PDB): slot `0x4c` of the element array
/// with the element index and the value as two words (low, high).
pub fn array_of_tuples_view_set_int64(e: &mut Engine, this: Ptr, index: i32, low: u32, high: u32) {
    let elements = view_elements(e, this.addr());
    let index = view_element_index(e, this.addr(), index);
    e.vcall(elements, 0x4c, &args![index, low, high]);
}

// Typed from 00dc7220
/// `ArrayOfTuplesImplementation::View::setObject` (Xbox PDB): slot `0x54` of the element array
/// with the element index and `value`.
pub fn array_of_tuples_view_set_object(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    let elements = view_elements(e, this.addr());
    let index = view_element_index(e, this.addr(), index);
    e.vcall(elements, 0x54, &args![index, value]);
}

// Typed from 00dc7270
/// `ArrayOfTuplesImplementation::View::setArray` (Xbox PDB): slot `0x5c` of the element array
/// with the element index and `value`.
pub fn array_of_tuples_view_set_array(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    let elements = view_elements(e, this.addr());
    let index = view_element_index(e, this.addr(), index);
    e.vcall(elements, 0x5c, &args![index, value]);
}

// Typed from 00dc72a0
/// `hkDataWorldDict::getContents` (Xbox PDB): constructs the `hkDataObject` at `out` over the
/// tracker's first object (`tracker + 0x2c`) and returns `out`.
pub fn hk_data_world_dict_get_contents(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let tracker = e.mem.u32(this.addr().wrapping_add(8));
    let contents = e.mem.u32(tracker.wrapping_add(0x2c));
    e.call(DATA_OBJECT_CONSTRUCT, &args![out, contents]);
    out
}

// Typed from 00dc72c0
/// `hkDataWorldDict::findObject` (Xbox PDB): constructs the `hkDataObject` at `out` over the
/// implementation held by the handle at `handle` and returns `out`. `this` is not read.
pub fn hk_data_world_dict_find_object(e: &mut Engine, _this: Ptr, out: u32, handle: u32) -> u32 {
    let implementation = e.mem.u32(handle);
    e.call(DATA_OBJECT_CONSTRUCT, &args![out, implementation]);
    out
}

// Typed from 00dc90a0
/// `hkDataObjectDict::selfDestruct` (Xbox PDB): for every value record (0x10 bytes) the member
/// info of its name is looked up in the class (and its parents); when there is one, the value
/// (`record + 8`, one entry) is cleared by `Union::clearArray` with the info's type (`+0x10`).
/// Then the member count is set to 0.
pub fn hk_data_object_dict_self_destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut index = 0;
    while index < e.mem.i32(at.wrapping_add(0x14)) {
        let records = e.mem.u32(at.wrapping_add(0x10));
        let record = records.wrapping_add((index as u32).wrapping_mul(0x10));
        let class = e.mem.u32(at.wrapping_add(0xc));
        let name = e.mem.u32(record);
        let info = e.call(CLASS_DICT_MEMBER_INFO, &args![class, name]).u32();
        if info != 0 {
            let member_type = e.mem.u32(info.wrapping_add(0x10));
            e.call(
                UNION_CLEAR_ARRAY,
                &args![member_type, record.wrapping_add(8), 1i32],
            );
        }
        index += 1;
    }
    e.mem.set_i32(at.wrapping_add(0x14), 0);
}

// Typed from 00dc9ad0
/// `VecArrayImplementation::setVec` (Xbox PDB): copies the `stride` floats at `values` to the
/// elements `stride * index + n` of the data, one at a time through an `FLD`/`FSTP` pair.
pub fn vec_array_implementation_set_vec(e: &mut Engine, this: u32, index: i32, values: u32) {
    let mut stride = e.mem.i32(this.wrapping_add(0x18));
    let mut n = 0i32;
    if stride > 0 {
        loop {
            let bits = x87_quiet_bits(e.mem.u32(values.wrapping_add((n as u32).wrapping_mul(4))));
            let data = e.mem.u32(this.wrapping_add(0xc));
            let position = stride.wrapping_mul(index).wrapping_add(n);
            n += 1;
            e.mem
                .set_u32(data.wrapping_add((position as u32).wrapping_mul(4)), bits);
            stride = e.mem.i32(this.wrapping_add(0x18));
            if n >= stride {
                break;
            }
        }
    }
}

// Typed from 00dca0f0
/// Destructor body of `PointerArrayImplementation` (the map gives it only a range; the deleting
/// destructor `0x00dc_a190` runs it): sets the vtable to `0x010d_6fe4`, lets every non-null
/// element lose a reference, releases the element class at `+0x18` (cleared), frees the element
/// array (4-byte elements, unless it does not own its buffer) and sets the vtable to
/// `0x010d_62f4`.
pub fn pointer_array_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_6fe4);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0x10)) {
        let data = e.mem.u32(this.wrapping_add(0xc));
        let element = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        release_object_if_set(e, element);
        index += 1;
    }
    let class = e.mem.u32(this.wrapping_add(0x18));
    release_object_if_set(e, class);
    e.mem.set_u32(this.wrapping_add(0x18), 0);
    array_free(e, this.wrapping_add(0xc), 4);
    e.mem.set_u32(this, 0x010d_62f4);
}
