//! The `BSSimpleArray` wrappers of `navmesh_util`: the word and dword arrays' remove, sort, find,
//! reallocate and append helpers, the boolean and edge-handle arrays' constructors, destructors
//! and scalar-deleting destructors, and the vector-deleting destructor's wrapper.

use super::layout::{MeshEdge, SimpleArray};
use super::FAMILY;
use crate::{dispatch, extra_data};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `0072ba80(this, first, count)`: destroys `count` word elements from `first` (`RET 8`).
const DESTROY_WORDS: u32 = 0x0072_ba80;
/// `005efdd0(this, destination, source, count)`: moves `count` word elements (`RET 0xc`).
const MOVE_WORDS: u32 = 0x005e_fdd0;
/// `00ec6f20(base, count, size, comparator)`: the C runtime's `qsort`.
const QSORT: u32 = 0x00ec_6f20;
/// `00822820(this, first, count)`: destroys `count` dword elements from `first` (`RET 8`).
const DESTROY_DWORDS: u32 = 0x0082_2820;
/// `0069ba70(this, capacity, size)`: the `BSSimpleArray` set-up the edge arrays take.
const ARRAY_INIT: u32 = 0x0069_ba70;
/// `00845460(this)`: the next free slot of a 6-byte-element array.
const NEXT_HANDLE_SLOT: u32 = 0x0084_5460;
/// `00978bc0(this)`: the next free slot of a 12-byte-element array.
const NEXT_EDGE_SLOT: u32 = 0x0097_8bc0;
/// `0069b9d0(this, element, count)`: constructs `count` 12-byte elements at `element`.
const CONSTRUCT_EDGES: u32 = 0x0069_b9d0;

/// Vtables in the exe's data.
/// `0106abe4`: the vector-deleting destructor's array.
const VECTOR_DELETE_ARRAY_VTABLE: u32 = 0x0106_abe4;
/// `0106b1b8`: the `BSSimpleArray<NavMeshEdgeHandle>`.
const EDGE_HANDLE_ARRAY_VTABLE: u32 = 0x0106_b1b8;
/// `0106b1cc`: the `BSSimpleArray<bool>`.
const BOOLEAN_ARRAY_VTABLE: u32 = 0x0106_b1cc;

// Typed from 0069ada0
/// The vector-deleting destructor's wrapper (`thiscall(this, array, count) -> this`): the vtable
/// `0106abe4`, then the embedded array's set-up (`00692290`) with `array` and `count`.
pub fn vector_delete(e: &mut Engine, this: Ptr, array: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VECTOR_DELETE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x0069_2290,
        super::search::init_indices(e, this.cast::<SimpleArray>(), array.addr(), count)
    );
    this
}

// Typed from 0069add0
/// Removes `count` 16-bit elements starting at `index` from the array (`thiscall(this, index,
/// count)`): the tail's `moved` words (`0042f5a0` of the tail length and `count`) moved down over
/// the removed ones, after the removed ones are destroyed (`0072ba80`); the size reduced.
pub fn remove_words(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    let size = e.mem.u32(this.addr() + 8);
    let moved = typed_call!(
        extra_data::FAMILY,
        0x0042_f5a0,
        extra_data::arrays::min_word(e, size - index - count, count)
    );
    let buffer = e.mem.u32(this.addr() + 4);
    let destination = buffer + index * 2;
    e.call(
        DESTROY_WORDS,
        &args![this, Ptr::<()>::new(destination), count],
    );
    e.call(
        MOVE_WORDS,
        &args![
            this,
            Ptr::<()>::new(destination),
            Ptr::<()>::new(buffer + size * 2 - moved * 2),
            moved,
        ],
    );
    e.mem.set_u32(this.addr() + 8, size - count);
}

// Typed from 0069aeb0
/// Sorts the array's 16-bit elements with the C comparison function (`thiscall(this, comparator)`):
/// the C runtime's `qsort` (`00ec6f20`) over the buffer, `count` elements of size 2.
pub fn sort_words(e: &mut Engine, this: Ptr, comparator: Ptr) {
    let buffer = e.mem.u32(this.addr() + 4);
    let count = e.mem.u32(this.addr() + 8);
    e.call(
        QSORT,
        &args![Ptr::<()>::new(buffer), count, 2u32, comparator],
    );
}

// Typed from 0069af30
/// Constructs the `BSSimpleArray<NavMeshEdgeHandle>` storage at `this` (`thiscall(this) -> this`):
/// the vtable `0106b1b8`, then the set-up (`0069ba70`) with no buffer.
pub fn edge_handle_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), EDGE_HANDLE_ARRAY_VTABLE);
    e.call(ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0069af60
/// Destroys the `BSSimpleArray<NavMeshEdgeHandle>` storage at `this`: the vtable `0106b1b8`, then
/// the clear-and-free (`008454f0`).
pub fn edge_handle_array_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EDGE_HANDLE_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 0069b030
/// Appends the six-byte edge handle at `value` to the array (`thiscall(this, value) -> old size`):
/// the next slot (`00845460`), constructed (`006927d0`), then copied (`0069a690`, re-reading the
/// buffer the constructor may have moved).
pub fn append_edge_handle(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    let index = e.call(NEXT_HANDLE_SLOT, &args![this]).u32();
    let target = e.mem.u32(this.addr() + 4) + index * 8;
    typed_call!(
        FAMILY,
        0x0069_27d0,
        super::search::construct_small_elements(e, this, target, 1)
    );
    // The constructor call may relocate the backing buffer; PC reloads +4.
    let target = e.mem.u32(this.addr() + 4) + index * 8;
    typed_call!(
        FAMILY,
        0x0069_a690,
        super::pov::triangle_ref_copy(
            e,
            Ptr::<()>::new(target).cast::<MeshEdge>(),
            value.cast::<MeshEdge>()
        )
    );
    index
}

// Typed from 0069b120
/// Removes `count` four-byte entries at `index` (`thiscall(this, index, count)`): the removed ones
/// destroyed (`00822820`), the tail's `moved` words (`0042f5a0` of the tail length and `count`)
/// moved down (`0042fb60`); the size reduced.
pub fn remove_dwords(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    let size = e.mem.u32(this.addr() + 8);
    let tail = size.wrapping_sub(index).wrapping_sub(count);
    let moved = typed_call!(
        extra_data::FAMILY,
        0x0042_f5a0,
        extra_data::arrays::min_word(e, tail, count)
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        DESTROY_DWORDS,
        &args![this, Ptr::<()>::new(buffer + index * 4), count],
    );
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb60,
        extra_data::arrays::move_words(
            e,
            this.addr(),
            buffer + index * 4,
            buffer + size * 4 - moved * 4,
            moved
        )
    );
    e.mem.set_u32(this.addr() + 8, size.wrapping_sub(count));
}

// Typed from 0069b1b0
/// Cdecl equality comparator for pointers to 16-bit triangle indices (`cdecl(a, b)`).
pub fn words_equal(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    e.mem.u16(first.addr()) == e.mem.u16(second.addr())
}

// Typed from 0069b1d0
/// Destroys the `BSSimpleArray<bool>` storage at `this`: the vtable `0106b1cc`, then the
/// clear-and-free (`008454f0`).
pub fn boolean_array_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BOOLEAN_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 0069b1f0
/// Allocates storage for `count` bools (`thiscall(_this, count) -> block`): `count` bytes from
/// `operator new` (`00401000`).
pub fn allocate_bools(e: &mut Engine, _this: Ptr, count: u32) -> Ptr {
    Ptr::<()>::new(e.call(OPERATOR_NEW, &args![count]).u32())
}

// Typed from 0069b220
/// The array's `_Reallocate` (its vtable slot `+0xC`): the memory manager's reallocation
/// (`0042f5d0`) of `first` to `second` bytes; `this` unused by the body.
pub fn reallocate_buffer(e: &mut Engine, _this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    Ptr::<()>::new(typed_call!(
        extra_data::FAMILY,
        0x0042_f5d0,
        extra_data::arrays::reallocate(e, first.addr(), second.addr())
    ))
}

// Typed from 0069b240
/// Finds a 16-bit value in the array (`thiscall(this, key, start, comparator) -> index or -1`): from
/// `start`, the first element the comparator accepts (`cdecl(element, key)`); a null buffer answers
/// -1 without calling.
pub fn find_word(e: &mut Engine, this: Ptr, key: Ptr, start: u32, comparator: u32) -> i32 {
    let count = e.mem.u32(this.addr() + 8);
    let buffer = e.mem.u32(this.addr() + 4);
    if buffer == 0 {
        return -1;
    }
    for index in start..count {
        if e.call(comparator, &args![Ptr::<()>::new(buffer + index * 2), key])
            .bool()
        {
            return index as i32;
        }
    }
    -1
}

// Typed from 0069b2a0
/// Compares the unsigned 16-bit value at `first` with the 32-bit value at `second` (`cdecl(a, b)`).
pub fn word_equals_dword(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    u32::from(e.mem.u16(first.addr())) == e.mem.u32(second.addr())
}

// Typed from 0069b310
/// Appends a 12-byte fast edge handle to the array (`thiscall(this, value) -> old size`): the next
/// slot (`00978bc0`), constructed (`0069b9d0`), then copied (`006bc870`).
pub fn append_fast_edge(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    let index = e.call(NEXT_EDGE_SLOT, &args![this]).u32();
    let element = e.mem.u32(this.addr() + 4) + index * 12;
    e.call(CONSTRUCT_EDGES, &args![this, Ptr::<()>::new(element), 1u32]);
    typed_call!(
        FAMILY,
        0x006b_c870,
        super::pov::mesh_edge_copy(
            e,
            Ptr::<()>::new(element).cast::<MeshEdge>(),
            value.cast::<MeshEdge>()
        )
    );
    index
}

// Typed from 0069b7b0
/// Scalar-deleting destructor for `BSSimpleArray<NavMeshInfo*>` (`thiscall(this, flags) -> this`):
/// the destructor (`0069af10`), the object freed (`00401030`) when bit 0 of `flags` is set.
pub fn info_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0069_af10,
        dispatch::refs::info_array_drop(e, this)
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0069b7e0
/// Scalar-deleting destructor for `BSSimpleArray<NavMeshEdgeHandle>` (`thiscall(this, flags) ->
/// this`): the destructor (`0069af60`), the object freed when bit 0 of `flags` is set.
pub fn edge_handle_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0069_af60, edge_handle_array_drop(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0069b810
/// Scalar-deleting destructor for `BSSimpleArray<bool>` (`thiscall(this, flags) -> this`): the
/// destructor (`0069b1d0`), the object freed when bit 0 of `flags` is set.
pub fn boolean_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0069_b1d0, boolean_array_drop(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0069b840
/// Scalar-deleting destructor for `BSSimpleArray<FastNavMeshEdgeHandle>` (`thiscall(this, flags)
/// -> this`): the destructor (`0069b2f0`), the object freed when bit 0 of `flags` is set.
pub fn fast_edge_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0069_b2f0,
        super::search::edge_array_drop(e, this.cast::<SimpleArray>())
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
