//! The path-finding arrays' small helpers: the element constructors and deleting destructors, the
//! placement-`new` construct loops and the element moves of the `BSSimpleArray` buffers, and the
//! concrete arrays' constructors, sized initialisers, grows and next-slot pushes.

use super::layout::{PathingLocation, SimpleArray};
use super::search::{init_array, next_of};
use super::FAMILY;
use crate::extra_data;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `006e6da0` (`cdecl`: size, place): placement `new`, answers the place.
const PLACEMENT_NEW: u32 = 0x006e_6da0;
/// `00438b90` (`ECX` = array): a byte; nonzero makes room.
const IS_FULL: u32 = 0x0043_8b90;
/// `009a3910` (`ECX` = array): the capacity to grow to.
const GROWN_CAPACITY: u32 = 0x009a_3910;
/// `005efa80` (`ECX` = array; capacity, count; `RET 8`): the grow of `006925b0`.
const GROW_5EFA80: u32 = 0x005e_fa80;
/// `00633c90` (`thiscall`): the member constructor of `006c8b30`.
const MEMBER_CTOR: u32 = 0x0063_3c90;
/// `0069b940` (`thiscall`, `RET 8`): the empty initialisation of `006d0420`.
const ARRAY_B_INIT: u32 = 0x0069_b940;
/// `operator delete` (`00401030`, cdecl).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The array vtable of `006d03a0` (`0106c9b8`), of `006d0420` (`0106b1cc`), and the
/// `BSSimpleArray<FastNavMeshTriHandle,1024>` destructor body's (`0106c9e0`).
const ARRAY_A_VTABLE: u32 = 0x0106_c9b8;
const ARRAY_B_VTABLE: u32 = 0x0106_b1cc;
const FAST_TRI_ARRAY_VTABLE: u32 = 0x0106_c9e0;
/// An array vtable's allocate slot.
const SLOT_ALLOCATE: u32 = 0x4;

/// Moves `count` elements of `stride` bytes from `source` to `destination`, one `memmove` each:
/// first to last when the destination is below the source, last to first (a signed index, so
/// nothing for a count above 0x8000_0000) when it is above, nothing when they are the same.
fn move_elements(e: &mut Engine, destination: u32, source: u32, count: u32, stride: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        let mut index = 0u32;
        while index < count {
            let offset = index.wrapping_mul(stride);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    destination.wrapping_add(offset),
                    source.wrapping_add(offset),
                    stride
                )
            );
            index += 1;
        }
    } else if source < destination {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let offset = (index as u32).wrapping_mul(stride);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    destination.wrapping_add(offset),
                    source.wrapping_add(offset),
                    stride
                )
            );
            index = index.wrapping_sub(1);
        }
    }
}

// Typed from 006c8b30
/// A 0x10-byte element's constructor (`thiscall(this) -> this`): `00633c90(this, 0)`, then
/// `0042fb00(this + 0xc)`.
pub fn element_ctor_8b30(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MEMBER_CTOR, &args![this, 0u32]);
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb00,
        extra_data::arrays::navmesh_ptr_null(e, this.addr().wrapping_add(0xc))
    );
    this
}

// Typed from 006c8a90
/// Constructs `count` 0x10-byte elements from `elements` on: placement `new` at each slot and,
/// when it gives an address back, the element constructor `006c8b30` (`thiscall`, `RET 8`).
pub fn construct_8a90(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    for index in 0..count {
        let slot = index.wrapping_shl(4).wrapping_add(elements);
        let placed = e.call(PLACEMENT_NEW, &args![0x10, slot]).u32();
        if placed != 0 {
            typed_call!(FAMILY, 0x006c_8b30, element_ctor_8b30(e, Ptr::new(placed)));
        }
    }
}

// Typed from 006c8b90
/// Destroys `count` 0x10-byte elements from `elements` on, each through the element destructor
/// `006c8d00` with flags 0 (`thiscall`, `RET 8`).
pub fn destruct_8b90(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    for index in 0..count {
        let slot = index.wrapping_shl(4).wrapping_add(elements);
        typed_call!(
            FAMILY,
            0x006c_8d00,
            super::pathbuilder::builder_delete(e, Ptr::new(slot), 0u32)
        );
    }
}

// Typed from 006c8bd0
/// Moves `count` 0x10-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_8bd0(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x10);
}

// Typed from 006d03a0
/// An array constructor: the vtable `0106c9b8` and the empty initialisation `006b3f40(this, 0, 0)`
/// (`thiscall(this) -> this`).
pub fn array_a_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, ARRAY_A_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3f40,
        super::search::init_nodes(e, this, 0, 0)
    );
    this
}

// Typed from 006d0420
/// An array constructor: the vtable `0106b1cc` and the empty initialisation `0069b940(this, 0, 0)`
/// (`thiscall(this) -> this`).
pub fn array_b_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, ARRAY_B_VTABLE);
    e.call(ARRAY_B_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006d0450
/// Takes the next slot of the array (`thiscall(array) -> u32`): when the array must grow
/// (`00438b90`), a first buffer of 4 from the allocate slot when it has no capacity, otherwise
/// the grown capacity (`009a3910`) through `006e12c0` with the size; then the size (+8) goes up by
/// one and the old size is the answer.
pub fn next_slot_0450(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    if e.call(IS_FULL, &args![this]).bool() {
        if e.get(this, SimpleArray::capacity) == 0 {
            let n = 4u32;
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![n]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, n);
        } else {
            let n = e.call(GROWN_CAPACITY, &args![this]).u32();
            let count = e.get(this, SimpleArray::size);
            typed_call!(
                FAMILY,
                0x006e_12c0,
                super::search::array_grow(e, this, n, count)
            );
            e.set(this, SimpleArray::capacity, n);
        }
    }
    let size = e.get(this, SimpleArray::size).wrapping_add(1);
    e.set(this, SimpleArray::size, size);
    e.get(this, SimpleArray::size).wrapping_sub(1)
}

// Typed from 006d0510
/// An element's scalar deleting destructor (`thiscall(this, flags) -> this`): the destructor body
/// `006e22d0`, then `00401030` when bit 0 of `flags` is set.
pub fn element_delete_0510(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_22d0, super::requests::destruct_22d0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006d04e0
/// The `BSSimpleArray<FastNavMeshTriHandle,1024>` destructor body (`thiscall(this) -> this`): the
/// class's vtable `0106c9e0`, then `006dc440(this, 0, 0)`.
pub fn array_dtor_04e0(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, FAST_TRI_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006d_c440, init_dc440(e, this, 0, 0));
    this
}

// Typed from 006d0540
/// Moves `count` 0x30-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_0540(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x30);
}

// Typed from 006d05e0
/// Constructs `count` 0x18-byte elements at `first` (`thiscall`, `RET 8`): each through placement
/// `new` (`006e6da0` with 0x18) and, when that gives memory, `006a0480`.
pub fn construct_05e0(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    for index in 0..count {
        let place = e
            .call(
                PLACEMENT_NEW,
                &args![0x18, index.wrapping_mul(0x18).wrapping_add(first)],
            )
            .u32();
        if place != 0 {
            typed_call!(
                FAMILY,
                0x006a_0480,
                super::pov::vertex_new(e, Ptr::new(place))
            );
        }
    }
}

// Typed from 006d0680
/// Gives the array of 0x18-byte elements (buffer `+4`, capacity `+0xc`) a buffer of `capacity`
/// (`thiscall(this, capacity, count)`): without a buffer, the allocate slot with the capacity,
/// which is also stored; when `count` equals the capacity, slot 0xc with the old buffer and the
/// capacity; else a new buffer from the allocate slot, the `count` elements moved (`006d0730`),
/// `006a8500` on the array and the new buffer kept.
pub fn grow_0680(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    let base = this.addr();
    if e.get(this, SimpleArray::data) == 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if count == e.get(this, SimpleArray::capacity) {
        let old = e.get(this, SimpleArray::data);
        let buffer = e.vcall(base, 0xc, &args![old, capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_0730,
            move_0730(e, this.cast(), buffer, old, count)
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
    }
}

// Typed from 006d0730
/// Moves `count` 0x18-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_0730(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x18);
}

// Typed from 006d07d0
/// Moves `count` bytes from `source` to `destination` in the safe direction, one 1-byte `memmove`
/// each (`thiscall`, `RET 0xc`).
pub fn move_07d0(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 1);
}

// Typed from 00692320
/// Constructs `count` 0xc-byte elements at `storage` (`thiscall`, `RET 8`): each through placement
/// `new` (`006e6da0` with 0xc) and, when that gives memory, `006923c0`.
pub fn construct_2320(e: &mut Engine, _unused: Ptr, storage: u32, count: u32) {
    let mut index = 0u32;
    while index < count {
        let memory = e
            .call(
                PLACEMENT_NEW,
                &args![0xc, index.wrapping_mul(0xc).wrapping_add(storage)],
            )
            .u32();
        if memory != 0 {
            typed_call!(FAMILY, 0x0069_23c0, element_ctor_23c0(e, Ptr::new(memory)));
        }
        index += 1;
    }
}

// Typed from 006923c0
/// Constructs a 0xc-byte element (`thiscall(this) -> this`): `00692870` on its +4, then the word
/// at +0 is -1.
pub fn element_ctor_23c0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0069_2870,
        super::navmesh::portal_new(e, Ptr::new(this.addr().wrapping_add(4)))
    );
    e.mem.set_u32(this.addr(), 0xffff_ffff);
    this
}

// Typed from 006923f0
/// Initialises the array (`thiscall(this, capacity, count)`; `RET 8`): storage for the larger of
/// the two, then `count` 0xc-byte elements constructed by `00692320`.
pub fn init_23f0(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    init_array(e, this, capacity, count, |e, data, count| {
        typed_call!(
            FAMILY,
            0x0069_2320,
            construct_2320(e, this.cast(), data, count)
        );
    });
}

// Typed from 00692480
/// Moves `count` 8-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_2480(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 8);
}

// Typed from 00692520
/// Initialises the array (`thiscall(this, capacity, count)`; `RET 8`): storage for the larger of
/// the two, then `006927d0` with the storage and the count.
pub fn init_2520(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    init_array(e, this, capacity, count, |e, data, count| {
        typed_call!(
            FAMILY,
            0x0069_27d0,
            super::search::construct_small_elements(e, this.cast(), data, count)
        );
    });
}

// Typed from 006925b0
/// Makes room for one more element and returns its index (the old count): when `00438b90` reports
/// true, an empty array gets storage for 4 (the allocate slot) and capacity 4, any other grows to
/// `009a3910`'s capacity (`005efa80` with the capacity and the count); then the count (+8) goes up
/// by one (`thiscall(array) -> u32`).
pub fn push_25b0(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    next_of(e, this, GROW_5EFA80)
}

// Typed from 00692710
/// Runs `006815c0` on `this` and on `this + 0xc` (`thiscall(this) -> this`).
pub fn element_ctor_2710(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.addr().wrapping_add(0xc))
    );
    this
}

// Typed from 00692640
/// Constructs `count` 0x28-byte elements at `storage` (`thiscall`, `RET 8`): each through placement
/// `new` (`006e6da0` with 0x28) and, when that gives memory, `006926e0`.
pub fn construct_2640(e: &mut Engine, _unused: Ptr, storage: u32, count: u32) {
    let mut index = 0u32;
    while index < count {
        let memory = e
            .call(
                PLACEMENT_NEW,
                &args![0x28, index.wrapping_mul(0x28).wrapping_add(storage)],
            )
            .u32();
        if memory != 0 {
            typed_call!(FAMILY, 0x0069_26e0, element_ctor_26e0(e, Ptr::new(memory)));
        }
        index += 1;
    }
}

// Typed from 006926e0
/// Constructs a 0x28-byte element (`thiscall(this) -> this`): `00692710` on it, then the 16-bit
/// word at +0x24 is 0xFFFF.
pub fn element_ctor_26e0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0069_2710, element_ctor_2710(e, this));
    e.mem.set_u16(this.addr().wrapping_add(0x24), 0xffff);
    this
}

/// The 0x54-byte element constructor of `006dbe40` (`006d3200`).
const ELEMENT_CTOR_6D3200: u32 = 0x006d_3200;
// Typed from 006dbde0
/// Destroys the elements of the 0x54-byte array ([`destruct_bde0`]) and sets its size to 0; with
/// `free_buffer` nonzero it also frees the buffer (`006a8500`) and clears the buffer pointer and
/// the capacity. An array without a buffer is left alone (`thiscall(this, free_buffer)`).
pub fn clear_54(e: &mut Engine, this: Ptr<SimpleArray>, free_buffer: u8) {
    let buffer = e.get(this, SimpleArray::data);
    if buffer == 0 {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    typed_call!(
        FAMILY,
        0x006d_bee0,
        destruct_bde0(e, this.cast(), buffer, size)
    );
    if free_buffer != 0 {
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, 0);
        e.set(this, SimpleArray::capacity, 0);
    }
    e.set(this, SimpleArray::size, 0);
}

// Typed from 006dbe40
/// Constructs `count` 0x54-byte elements in place from `elements` on: placement `new` at each slot
/// and, when it gives an address back, the element constructor `006d3200` (`thiscall`, `RET 8`).
pub fn construct_bde0(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    for index in 0..count {
        let slot = index.wrapping_mul(0x54).wrapping_add(elements);
        let placed = e.call(PLACEMENT_NEW, &args![0x54, slot]).u32();
        if placed != 0 {
            e.call(ELEMENT_CTOR_6D3200, &args![placed]);
        }
    }
}

// Typed from 006dbee0
/// Destroys `count` 0x54-byte elements from `elements` on, each through the element destructor
/// `006dc4d0` with flags 0 (`thiscall`, `RET 8`).
pub fn destruct_bde0(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    for index in 0..count {
        let slot = index.wrapping_mul(0x54).wrapping_add(elements);
        typed_call!(
            FAMILY,
            0x006d_c4d0,
            element_dc4d0_delete(e, Ptr::new(slot), 0)
        );
    }
}

// Typed from 006dbf20
/// Moves `count` 0x54-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_bf20(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x54);
}

// Typed from 006dbfc0
/// Makes room for `capacity` 0x54-byte elements: without a buffer, the allocate slot with the
/// capacity (also stored); with a buffer and `kept` equal to the capacity, slot 0xc with the old
/// buffer and the capacity; else a new buffer from the allocate slot, the `kept` elements moved
/// (`006dbf20`), `006a8500` on the array and the new buffer kept (`thiscall(this, capacity, kept)`).
pub fn grow_bfc0(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, kept: u32) {
    let base = this.addr();
    if e.get(this, SimpleArray::data) == 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if kept == e.get(this, SimpleArray::capacity) {
        let old = e.get(this, SimpleArray::data);
        let buffer = e.vcall(base, 0xc, &args![old, capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_bf20,
            move_bf20(e, this.cast(), buffer, old, kept)
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
    }
}

/// The obstacle vertex and edge array vtables (`0106c324`, `0106c34c`).
const OBSTACLE_VERTEX_ARRAY_VTABLE: u32 = 0x0106_c324;
const OBSTACLE_EDGE_ARRAY_VTABLE: u32 = 0x0106_c34c;

// Typed from 006bfe70
/// A `BSSimpleArray` initialisation (`thiscall(this, reserve, size)`): buffer, size and reserve
/// cleared; with a non-zero reserve (raised to `size` when that is larger) the buffer comes from
/// the allocate slot and the reserve is kept; with a non-zero size the elements are filled
/// (`006bfdd0`) and the size kept.
pub fn init_1c(e: &mut Engine, this: Ptr<SimpleArray>, reserve: u32, size: u32) {
    init_array(e, this, reserve, size, |e, data, size| {
        typed_call!(
            FAMILY,
            0x006b_fdd0,
            construct_1c(e, this.cast(), data, size)
        );
    });
}

// Typed from 006bff00
/// `BSSimpleArray<NavMeshObstacleVertex *, 1024>`'s destructor body (`thiscall(this) -> this`): the
/// class's vtable `0106c324`, then `006b3eb0(this, 0, 0)`.
pub fn obstacle_vertex_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, OBSTACLE_VERTEX_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006bff30
/// `BSSimpleArray<NavMeshObstacleEdge *, 1024>`'s destructor body (`thiscall(this) -> this`): the
/// class's vtable `0106c34c`, then `006b3eb0(this, 0, 0)`.
pub fn obstacle_edge_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, OBSTACLE_EDGE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006bfd40
/// Makes room for one more 0x1c-byte element and returns its index (the old size)
/// (`thiscall(this) -> u32`): when `00438b90` reports true, an empty reserve gets a buffer of 4
/// (the allocate slot) and reserve 4, any other grows to `009a3910`'s capacity (`006bff60` with the
/// capacity and the size); then the size goes up by one and the old size is the answer.
pub fn push_bfd40(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    if e.call(IS_FULL, &args![this]).bool() {
        if e.get(this, SimpleArray::capacity) == 0 {
            let n = 4u32;
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![n]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, n);
        } else {
            let n = e.call(GROWN_CAPACITY, &args![this]).u32();
            let size = e.get(this, SimpleArray::size);
            typed_call!(FAMILY, 0x006b_ff60, grow_bff60(e, this, n, size));
            e.set(this, SimpleArray::capacity, n);
        }
    }
    let size = e.get(this, SimpleArray::size).wrapping_add(1);
    e.set(this, SimpleArray::size, size);
    e.get(this, SimpleArray::size).wrapping_sub(1)
}

// Typed from 006bfdd0
/// Constructs `count` 0x1c-byte elements at `buffer` (`thiscall`, `RET 8`): each through placement
/// `new` (`006e6da0` with 0x1c) and, when that gives memory, `006bc8b0`.
pub fn construct_1c(e: &mut Engine, _unused: Ptr, buffer: u32, count: u32) {
    let mut index = 0u32;
    while index < count {
        let memory = e
            .call(
                PLACEMENT_NEW,
                &args![0x1c, index.wrapping_mul(0x1c).wrapping_add(buffer)],
            )
            .u32();
        if memory != 0 {
            typed_call!(
                FAMILY,
                0x006b_c8b0,
                super::pov::queue_pair_new(e, Ptr::new(memory))
            );
        }
        index += 1;
    }
}

// Typed from 006bff60
/// Gives the `BSSimpleArray` a buffer of `capacity` elements (`thiscall(this, capacity, size)`):
/// without a buffer, the allocate slot with the capacity (also stored as the reserve); when
/// `size` equals the reserve, slot 0xc with the old buffer and the capacity; else a new buffer
/// from the allocate slot, the `size` elements moved (`006c0010`), `006a8500` on the array and the
/// new buffer kept.
pub fn grow_bff60(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    let base = this.addr();
    if e.get(this, SimpleArray::data) == 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if size == e.get(this, SimpleArray::capacity) {
        let old = e.get(this, SimpleArray::data);
        let buffer = e.vcall(base, 0xc, &args![old, capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006c_0010,
            move_c0010(e, this.cast(), buffer, old, size)
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
    }
}

// Typed from 006c0010
/// Moves `count` 0x1c-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_c0010(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x1c);
}

/// Destroys `count` elements of `stride` bytes from `first` on with `006d0510(element, 0)`.
fn destroy_elements(e: &mut Engine, first: u32, count: u32, stride: u32) {
    for index in 0..count {
        let element = index.wrapping_mul(stride).wrapping_add(first);
        typed_call!(
            FAMILY,
            0x006d_0510,
            element_delete_0510(e, Ptr::new(element), 0)
        );
    }
}

// Typed from 006cfe30
/// Destroys `count` 0x30-byte elements (`VirtualPathingNode`s) from `first` on (`thiscall`,
/// `RET 8`).
pub fn destruct_fe30(e: &mut Engine, _unused: Ptr, first: u32, count: u32) {
    destroy_elements(e, first, count, 0x30);
}

// Typed from 006cfe70
/// Reallocates the 0x30-byte-element array (`thiscall(this, capacity, count)`): with no buffer,
/// the buffer is the array's slot +4 with `capacity` and the capacity becomes `capacity`; when
/// `count` equals the capacity, slot +0xc reallocates the buffer; otherwise slot +4 gives a new
/// buffer, `006d0540` moves the `count` elements, `006a8500` frees the old buffer and the new one
/// is stored.
pub fn grow_fe70(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    let base = this.addr();
    if e.get(this, SimpleArray::data) == 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if count == e.get(this, SimpleArray::capacity) {
        let old = e.get(this, SimpleArray::data);
        let buffer = e.vcall(base, 0xc, &args![old, capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_0540,
            move_0540(e, this.cast(), buffer, old, count)
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
    }
}

// Typed from 006cff20
/// Destroys `count` 0x3c-byte elements from `first` on (`thiscall`, `RET 8`).
pub fn destruct_ff20(e: &mut Engine, _unused: Ptr, first: u32, count: u32) {
    destroy_elements(e, first, count, 0x3c);
}

// Typed from 006d00a0
/// Constructs `count` `PathingLocation`s (0x28 bytes) from `first` on (`thiscall`, `RET 8`):
/// placement `new` (`006e6da0`) and, when it gives an address, the `PathingLocation` constructor
/// (`006dcbb0`).
pub fn construct_d00a0(e: &mut Engine, _unused: Ptr, first: u32, count: u32) {
    for index in 0..count {
        let place = e
            .call(
                PLACEMENT_NEW,
                &args![0x28, index.wrapping_mul(0x28).wrapping_add(first)],
            )
            .u32();
        if place != 0 {
            typed_call!(
                FAMILY,
                0x006d_cbb0,
                super::location::new(e, Ptr::<PathingLocation>::new(place))
            );
        }
    }
}

// Typed from 006d0140
/// The `PathingLocation` array's initialisation (`thiscall(this, size, used)`): clears the
/// buffer, size and capacity; `size` is raised to `used` (unsigned); with a non-zero size the
/// buffer is slot +4 (allocate) and the capacity `size`; with a non-zero `used` that many
/// locations are constructed (`006d00a0`) and the size is `used`.
pub fn init_d0140(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, used: u32) {
    init_array(e, this, size, used, |e, data, used| {
        typed_call!(
            FAMILY,
            0x006d_00a0,
            construct_d00a0(e, this.cast(), data, used)
        );
    });
}

/// The shared body of [`set_size_cff60`] and [`set_size_d01d0`]: sets the size of the array whose
/// buffer is at `+4`, size at `+8` and capacity at `+0xc` to `size`, with elements of `stride`
/// bytes.
/// Constructs `count` elements from `first` on through the registered `construct`.
fn construct_range(e: &mut Engine, this: Ptr<SimpleArray>, construct: u32, first: u32, count: u32) {
    match construct {
        0x006d_00a0 => {
            typed_call!(
                FAMILY,
                0x006d_00a0,
                construct_d00a0(e, this.cast(), first, count)
            );
        }
        0x006d_05e0 => {
            typed_call!(
                FAMILY,
                0x006d_05e0,
                construct_05e0(e, this.cast(), first, count)
            );
        }
        _ => {
            e.call(construct, &args![this, first, count]);
        }
    }
}

/// Destroys `count` elements from `first` on through the registered `destroy`.
fn destroy_range(e: &mut Engine, this: Ptr<SimpleArray>, destroy: u32, first: u32, count: u32) {
    if destroy == 0x006a_c070 {
        typed_call!(
            FAMILY,
            0x006a_c070,
            super::search::destruct_elements_28(e, this.cast(), first, count)
        );
    } else {
        e.call(destroy, &args![this, first, count]);
    }
}

#[allow(clippy::too_many_arguments)] // The two element layouts share the body.
fn set_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    size: u32,
    shrink: u8,
    stride: u32,
    empty: u32,
    grow: u32,
    construct: u32,
    destroy: u32,
) {
    let base = this.addr();
    if size == 0 {
        if empty == 0x006a_c010 {
            typed_call!(
                FAMILY,
                0x006a_c010,
                super::search::array_clear_sized(e, this, shrink)
            );
        } else if empty == 0x0084_54f0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0084_54f0,
                crate::dispatch::refs::array_clear(e, this.cast(), shrink)
            );
        } else {
            e.call(empty, &args![this, u32::from(shrink)]);
        }
    } else if size > e.get(this, SimpleArray::capacity) {
        if e.get(this, SimpleArray::capacity) == 0 {
            let buffer = e.vcall(base, SLOT_ALLOCATE, &args![size]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, size);
        } else {
            let count = e.get(this, SimpleArray::size);
            if grow == 0x006d_0680 {
                typed_call!(FAMILY, 0x006d_0680, grow_0680(e, this, size, count));
            } else {
                e.call(grow, &args![this, size, count]);
            }
            e.set(this, SimpleArray::capacity, size);
        }
        let added = size.wrapping_sub(e.get(this, SimpleArray::size));
        let first = e
            .get(this, SimpleArray::size)
            .wrapping_mul(stride)
            .wrapping_add(e.get(this, SimpleArray::data));
        construct_range(e, this, construct, first, added);
        e.set(this, SimpleArray::size, size);
    } else if size < e.get(this, SimpleArray::size) {
        let removed = e.get(this, SimpleArray::size).wrapping_sub(size);
        let first = size
            .wrapping_mul(stride)
            .wrapping_add(e.get(this, SimpleArray::data));
        destroy_range(e, this, destroy, first, removed);
        e.set(this, SimpleArray::size, size);
        if shrink != 0 && size <= e.get(this, SimpleArray::capacity) >> 2 {
            if grow == 0x006d_0680 {
                typed_call!(FAMILY, 0x006d_0680, grow_0680(e, this, size, size));
            } else {
                e.call(grow, &args![this, size, size]);
            }
            e.set(this, SimpleArray::capacity, size);
        }
    } else {
        let added = size.wrapping_sub(e.get(this, SimpleArray::size));
        let first = e
            .get(this, SimpleArray::size)
            .wrapping_mul(stride)
            .wrapping_add(e.get(this, SimpleArray::data));
        construct_range(e, this, construct, first, added);
        e.set(this, SimpleArray::size, size);
    }
}

// Typed from 006cff60
/// Sets the size of the `PathingLocation` array (`thiscall(this, size, shrink)`): size 0 empties
/// it (`006ac010` with the byte); a size above the capacity first gets a buffer (slot +4, when
/// the capacity is 0) or grows it (`005efa80` with the size and the old count), the capacity
/// becoming the size; growing constructs the new locations (`006d00a0`); shrinking destroys the
/// dropped ones (`006ac070`) and, when the byte is set and the size is at most a quarter of the
/// capacity, reallocates to the size (`005efa80`).
pub fn set_size_cff60(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, shrink: u8) {
    set_size(
        e,
        this,
        size,
        shrink,
        0x28,
        0x006a_c010,
        0x005e_fa80,
        0x006d_00a0,
        0x006a_c070,
    );
}

// Typed from 006d01d0
/// The same for an array of 0x18-byte elements (`thiscall(this, size, shrink)`): emptying through
/// `008454f0`, growing through `006d0680`, constructing through `006d05e0` and the dropped range
/// through `0072ba80`.
pub fn set_size_d01d0(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, shrink: u8) {
    set_size(
        e,
        this,
        size,
        shrink,
        0x18,
        0x0084_54f0,
        0x006d_0680,
        0x006d_05e0,
        0x0072_ba80,
    );
}

/// The `BSSimpleArray<PathingNode*,1024>` (`0106cc14`), `<float,1024>` (`0106cc64`) and
/// `<CrossedTriangle,1024>` (`0106cc8c`) vtables.
const PATHING_NODE_ARRAY_VTABLE: u32 = 0x0106_cc14;
const FLOAT_ARRAY_VTABLE: u32 = 0x0106_cc64;
const CROSSED_TRIANGLE_ARRAY_VTABLE: u32 = 0x0106_cc8c;
/// `006d4550` (`thiscall`): the 0x20-byte element constructor.
const WIDE_ELEMENT_CTOR: u32 = 0x006d_4550;
/// `00761540` (`thiscall`): reserves one more slot of the array and returns its index.
const ADD_SLOT: u32 = 0x0076_1540;
/// `006d32c0` (`thiscall`): the destructor `006dc4d0` runs.
const ELEMENT_DTOR_6D32C0: u32 = 0x006d_32c0;

// Typed from 006dc100
/// The `BSSimpleArray<PathingNode*,1024>` constructor (`thiscall(this) -> this`): stores its
/// vtable (`0106cc14`) and runs `006b3eb0(this, 0, 0)`.
pub fn node_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, PATHING_NODE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006dc130
/// Constructs `count` 0x20-byte elements from `array` (`thiscall`, `RET 8`): `006e6da0(0x20,
/// element)`, then `006d4550` unless that returned 0.
pub fn construct_dc130(e: &mut Engine, _this: Ptr, array: Ptr, count: u32) {
    for index in 0..count {
        let address = array.addr().wrapping_add(index.wrapping_mul(0x20));
        let element = e.call(PLACEMENT_NEW, &args![0x20, address]).u32();
        if element != 0 {
            e.call(WIDE_ELEMENT_CTOR, &args![element]);
        }
    }
}

// Typed from 006dc1d0
/// Clears the array and reserves `max(capacity, count)` 0x20-byte elements through vtable slot
/// +4; when `count` is not zero, constructs that many (`006dc130`) and sets the size to it
/// (`thiscall(this, capacity, count)`).
pub fn init_dc1d0(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    init_array(e, this, capacity, count, |e, data, count| {
        typed_call!(
            FAMILY,
            0x006d_c130,
            construct_dc130(e, this.cast(), Ptr::new(data), count)
        );
    });
}

// Typed from 006dc260
/// Reserves one more element and returns its index (`thiscall(this) -> u32`): when full
/// (`00438b90`), an array without capacity gets 4 elements through vtable slot +4, otherwise
/// `006d0680(this, grown, size)` resizes it to the grown capacity (`009a3910`); then the size
/// grows by one and its old value is returned.
pub fn add_slot_dc260(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    if e.call(IS_FULL, &args![this]).u8() != 0 {
        if e.get(this, SimpleArray::capacity) == 0 {
            let n = 4u32;
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![n]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, n);
        } else {
            let n = e.call(GROWN_CAPACITY, &args![this]).u32();
            let count = e.get(this, SimpleArray::size);
            typed_call!(FAMILY, 0x006d_0680, grow_0680(e, this, n, count));
            e.set(this, SimpleArray::capacity, n);
        }
    }
    let size = e.get(this, SimpleArray::size).wrapping_add(1);
    e.set(this, SimpleArray::size, size);
    e.get(this, SimpleArray::size).wrapping_sub(1)
}

// Typed from 006dc2f0
/// The `BSSimpleArray<float,1024>` constructor (`thiscall(this) -> this`): stores its vtable
/// (`0106cc64`) and runs `006b3eb0(this, 0, 0)`.
pub fn float_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, FLOAT_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006dc320
/// Appends the 4-byte value at `value` to the array and returns its index
/// (`thiscall(this, value) -> u32`): the slot comes from `00761540`, is initialized by
/// `00726bf0(this, &buffer[index], 1)`, then the value is copied quieted (as the exe's FLD/FSTP
/// quiets a signalling NaN).
pub fn push_float(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let slot = buffer.wrapping_add(index.wrapping_mul(4));
    typed_call!(
        crate::interface::FAMILY,
        0x0072_6bf0,
        crate::interface::small_units::fn_00726bf0(e, this.cast(), slot, 1u32)
    );
    let buffer = e.get(this, SimpleArray::data);
    let bits = x87_quiet_bits(e.mem.u32(value.addr()));
    e.mem
        .set_u32(buffer.wrapping_add(index.wrapping_mul(4)), bits);
    index
}

// Typed from 006dc370
/// The `BSSimpleArray<CrossedTriangle,1024>` constructor (`thiscall(this) -> this`): stores its
/// vtable (`0106cc8c`) and runs `006dc440(this, 0, 0)`.
pub fn crossed_triangle_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, CROSSED_TRIANGLE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006d_c440, init_dc440(e, this, 0, 0));
    this
}

// Typed from 006dc3a0
/// Constructs `count` 8-byte elements from `array` (`thiscall`, `RET 8`): `006e6da0(8, element)`,
/// then `006815c0` unless that returned 0.
pub fn construct_dc3a0(e: &mut Engine, _this: Ptr, array: Ptr, count: u32) {
    for index in 0..count {
        let address = array.addr().wrapping_add(index.wrapping_mul(8));
        let element = e.call(PLACEMENT_NEW, &args![8, address]).u32();
        if element != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, element));
        }
    }
}

// Typed from 006dc440
/// Clears the array and reserves `max(capacity, count)` 8-byte elements through vtable slot +4;
/// when `count` is not zero, constructs that many (`006dc3a0`) and sets the size to it
/// (`thiscall(this, capacity, count)`).
pub fn init_dc440(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    init_array(e, this, capacity, count, |e, data, count| {
        typed_call!(
            FAMILY,
            0x006d_c3a0,
            construct_dc3a0(e, this.cast(), Ptr::new(data), count)
        );
    });
}

// Typed from 006dc4d0
/// A scalar deleting destructor (`thiscall(this, flags) -> this`): runs `006d32c0` on `this` and
/// frees it with `operator delete` when bit 0 of `flags` is set.
pub fn element_dc4d0_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ELEMENT_DTOR_6D32C0, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006dc500
/// Reserves one more element and returns its index (`thiscall(this) -> u32`), like `006dc260`
/// but resizing a full array with `006dbfc0(this, grown, size)`.
pub fn add_slot_dc500(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    if e.call(IS_FULL, &args![this]).u8() != 0 {
        if e.get(this, SimpleArray::capacity) == 0 {
            let n = 4u32;
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![n]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, n);
        } else {
            let n = e.call(GROWN_CAPACITY, &args![this]).u32();
            let count = e.get(this, SimpleArray::size);
            typed_call!(FAMILY, 0x006d_bfc0, grow_bfc0(e, this, n, count));
            e.set(this, SimpleArray::capacity, n);
        }
    }
    let size = e.get(this, SimpleArray::size).wrapping_add(1);
    e.set(this, SimpleArray::size, size);
    e.get(this, SimpleArray::size).wrapping_sub(1)
}

// Typed from 006dc590
/// Reallocates a 12-byte-element array to `capacity` (`thiscall(this, capacity, count)`): without
/// a buffer, a new buffer from vtable slot +4 and the reserved size = `capacity`; when `count`
/// equals the reserved size, the buffer is replaced by vtable slot +0xc; otherwise a new buffer
/// from slot +4, the `count` old elements moved (`006dc6e0`), the old buffer freed (`006a8500`)
/// and the new one stored.
pub fn grow_dc590(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    let base = this.addr();
    if e.get(this, SimpleArray::data) == 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if count == e.get(this, SimpleArray::capacity) {
        let old = e.get(this, SimpleArray::data);
        let buffer = e.vcall(base, 0xc, &args![old, capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_c6e0,
            move_dc6e0(e, this.cast(), buffer, old, count)
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
    }
}

// Typed from 006dc640
/// Moves `count` 0x20-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_dc640(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x20);
}

// Typed from 006dc6e0
/// Moves `count` 0xc-byte elements from `source` to `destination` in the safe direction
/// (`thiscall`, `RET 0xc`).
pub fn move_dc6e0(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0xc);
}
