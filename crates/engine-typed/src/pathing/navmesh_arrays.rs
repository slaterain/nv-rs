//! Small arrays of the navmesh code: the door entry's constructor wrapper, the constructor bodies of
//! a byte array and of the 12-byte edge entries' array, and the cell's array of navmesh smart
//! pointers (`NavMeshArray`): find, remove and clear.

use super::layout::SimpleArray;
use super::{location, search, FAMILY};
use crate::{dispatch, extra_data};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `006e1280(array, first, count)`: builds `count` bytes of the byte array in place.
const CONSTRUCT_BYTES: u32 = 0x006e_1280;
/// `006240d0(entry)`: the 12-byte entry's constructor.
const CONSTRUCT_ENTRY: u32 = 0x0062_40d0;
/// `00868790(element)`: `GarbageCollector::Add_ov6` (engine map).
const GARBAGE_COLLECTOR_ADD: u32 = 0x0086_8790;

// Typed from 0069b920
/// Constructs a door entry (`thiscall(entry)`, [`location::world_location_new`]); returns `this`.
pub fn door_entry_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006d_5320, location::world_location_new(e, this));
    this
}

// Typed from 0069b940
/// `BSSimpleArray<char>::BSSimpleArray(reserve, size)` (`thiscall`): the elements built by
/// `006e1280`.
pub fn byte_array_init(e: &mut Engine, this: Ptr<SimpleArray>, reserve: u32, size: u32) {
    search::init_array(e, this, reserve, size, |e, data, size| {
        e.call(CONSTRUCT_BYTES, &args![this, data, size]);
    });
}

// Typed from 0069b9d0
/// Builds `count` 12-byte entries from `first` on (`thiscall(array, first, count)`): each placement
/// that isn't null runs the entry constructor `006240d0`.
pub fn construct_entries(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    search::construct_elements(e, first, count, 0xc, CONSTRUCT_ENTRY);
}

// Typed from 0069ba70
/// `BSSimpleArray::BSSimpleArray(reserve, size)` of the 12-byte entries (`thiscall`), the elements
/// built by [`construct_entries`].
pub fn entry_array_init(e: &mut Engine, this: Ptr<SimpleArray>, reserve: u32, size: u32) {
    search::init_array(e, this, reserve, size, |e, data, size| {
        typed_call!(
            FAMILY,
            0x0069_b9d0,
            construct_entries(e, this.cast(), data, size)
        );
    });
}

// Typed from 0069bb00
/// Removes a navmesh pointer (`thiscall(array, pointer)`, the smart pointer by value): finds a copy
/// of it ([`find`]) and removes that element ([`remove_at`]); the argument is released at the end.
pub fn remove(e: &mut Engine, this: Ptr<SimpleArray>, pointer: u32) {
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, pointer);
        let index = e.with_stack(4, |e, copy| {
            let copy = copy.addr();
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa20,
                extra_data::arrays::navmesh_ptr_copy_new(e, copy, argument)
            );
            let value = e.mem.u32(copy);
            typed_call!(FAMILY, 0x0069_bb90, find(e, this, value))
        });
        if index != u32::MAX {
            typed_call!(FAMILY, 0x0069_bc50, remove_at(e, this, index));
        }
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, argument)
        );
    });
}

// Typed from 0069bb90
/// The index of the first element equal to `pointer` (`thiscall(array, pointer)`, the smart pointer
/// by value, compared by `0042ff30`), or `0xffffffff`; the argument is released before returning.
pub fn find(e: &mut Engine, this: Ptr<SimpleArray>, pointer: u32) -> u32 {
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, pointer);
        let mut index = 0u32;
        let found = loop {
            if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
                break u32::MAX;
            }
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, this, index)
            );
            let equal = typed_call!(
                extra_data::FAMILY,
                0x0042_ff30,
                extra_data::arrays::navmesh_ptr_equal(e, element, argument)
            );
            if equal & 0xff != 0 {
                break index;
            }
            index = index.wrapping_add(1);
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, argument)
        );
        found
    })
}

// Typed from 0069bc50
/// Removes element `index` (`thiscall(array, index)`): clears the word at +0x24 of the navmesh it
/// points to (`007037c0`), hands the element to `00868790` and removes it, shrinking (`0042f8a0`).
pub fn remove_at(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) {
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this, index)
    );
    let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element));
    typed_call!(
        dispatch::FAMILY,
        0x0070_37c0,
        dispatch::refs::set_date(e, Ptr::new(navmesh), 0)
    );
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this, index)
    );
    e.call(GARBAGE_COLLECTOR_ADD, &args![element]);
    typed_call!(
        extra_data::FAMILY,
        0x0042_f8a0,
        extra_data::arrays::navmesh_array_remove_at(e, this.addr(), index, 1)
    );
}

// Typed from 0069bca0
/// Clears the array (`thiscall(array)`): hands every element to `00868790`, then releases them and
/// frees the buffer (`0042f9c0` with 1).
pub fn clear(e: &mut Engine, this: Ptr<SimpleArray>) {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this, index)
        );
        e.call(GARBAGE_COLLECTOR_ADD, &args![element]);
        index = index.wrapping_add(1);
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_f9c0,
        extra_data::arrays::navmesh_array_clear(e, this.addr(), 1)
    );
}
