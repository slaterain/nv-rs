//! The cover-location and path arrays of `pathfind`: the 0x10-byte entry append, the
//! `BSSimpleArray<PathingCoverLocation,1024>` constructor, destructor and reserved size, its
//! buffer allocation and reallocation, the path array's reserved size, the candidate array's
//! constructor and destructor, and the 0xC-byte tri-fan array's constructor.
//!
//! No floats: every function moves words or calls another function by address.

use super::layout::SimpleArray;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The vtable of `BSSimpleArray<PathingCoverLocation,1024>` (`0106cbec`).
const COVER_LOCATION_ARRAY_VTABLE: u32 = 0x0106_cbec;
/// The vtable of the candidate array (`0106cc28`).
const CANDIDATE_ARRAY_VTABLE: u32 = 0x0106_cc28;
/// The vtable of the array of 0xC-byte entries (`0106cc3c`).
const TRI_FAN_ARRAY_VTABLE: u32 = 0x0106_cc3c;

/// Callees.
const DOOR_ARRAY_ADD_SLOT: u32 = 0x006f_31f0;
const DOOR_ELEMENTS_CONSTRUCT: u32 = 0x006d_bcf0;
const COVER_LOCATION_ARRAY_INIT: u32 = 0x006d_c070;
const COVER_LOCATION_ARRAY_CLEAR: u32 = 0x006d_bde0;
const COVER_LOCATIONS_DESTROY_RANGE: u32 = 0x006d_bee0;
const COVER_LOCATIONS_REALLOCATE: u32 = 0x006d_bfc0;
const MEMORY_ALLOCATE: u32 = 0x0040_1000;
const REALLOCATE_BLOCK: u32 = 0x0042_f5d0;
const PATH_ELEMENTS_DESTROY_RANGE: u32 = 0x0072_ba80;
const PATH_ELEMENTS_REALLOCATE: u32 = 0x009a_3c50;
const CANDIDATE_ARRAY_INIT: u32 = 0x006d_c1d0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const TRI_FAN_ARRAY_INIT: u32 = 0x0069_ba70;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 006dae00
/// `BSSimpleArray::Add` for 0x10-byte entries: reserves a slot (`006f31f0`), constructs the entry
/// (`006dbcf0`), copies the four words of `item` into it and returns its index.
pub fn add_entry_16(e: &mut Engine, this: Ptr<SimpleArray>, item: Ptr) -> u32 {
    let index = e.call(DOOR_ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    e.call(
        DOOR_ELEMENTS_CONSTRUCT,
        &args![this, (index << 4).wrapping_add(buffer), 1u32],
    );
    let buffer = e.get(this, SimpleArray::data);
    copy_words(e, buffer.wrapping_add(index << 4), item.addr(), 4);
    index
}

// Typed from 006dae60
/// The constructor of `BSSimpleArray<PathingCoverLocation,1024>`: stores the vtable and initializes
/// the empty array (`006dc070`). Returns `this`.
pub fn cover_location_array_ctor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, COVER_LOCATION_ARRAY_VTABLE);
    e.call(COVER_LOCATION_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006dae90
/// The destructor of `BSSimpleArray<PathingCoverLocation,1024>`: stores the vtable and clears the
/// array with its buffer (`006dbde0` with 1).
pub fn cover_location_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, COVER_LOCATION_ARRAY_VTABLE);
    e.call(COVER_LOCATION_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006daeb0
/// The `SetReservedSize` of `BSSimpleArray<PathingCoverLocation,1024>`: moves the array to a buffer
/// of `capacity` entries (0x54 bytes each), after destroying the entries that no longer fit and
/// cutting the size down.
pub fn cover_location_array_set_reserved_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
) {
    if capacity == e.get(this, SimpleArray::capacity) {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if capacity < size {
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            COVER_LOCATIONS_DESTROY_RANGE,
            &args![
                this,
                capacity.wrapping_mul(0x54).wrapping_add(buffer),
                size - capacity
            ],
        );
        e.set(this, SimpleArray::size, capacity);
    }
    let size = e.get(this, SimpleArray::size);
    e.call(COVER_LOCATIONS_REALLOCATE, &args![this, capacity, size]);
    e.set(this, SimpleArray::capacity, capacity);
}

// Typed from 006db060
/// `BSSimpleArray<PathingCoverLocation,1024>::_Allocate`: the memory for `count` entries of 0x54
/// bytes.
pub fn cover_location_array_allocate(e: &mut Engine, _this: Ptr<SimpleArray>, count: u32) -> Ptr {
    e.call(MEMORY_ALLOCATE, &args![count.wrapping_mul(0x54)])
        .ptr()
}

// Typed from 006db0b0
/// `BSSimpleArray<PathingCoverLocation,1024>::_Reallocate`: the resize of `block` to `count`
/// entries of 0x54 bytes (`0042f5d0`).
pub fn cover_location_array_reallocate(
    e: &mut Engine,
    _this: Ptr<SimpleArray>,
    block: Ptr,
    count: u32,
) -> u32 {
    e.call(REALLOCATE_BLOCK, &args![block, count.wrapping_mul(0x54)])
        .u32()
}

// Typed from 006db0d0
/// `SetReservedSize` of the array of 0x14-byte entries (the path array): like `006daeb0`, with
/// `0072ba80` destroying the cut entries and `009a3c50` moving to the new buffer.
pub fn path_array_set_reserved_size(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32) {
    if capacity == e.get(this, SimpleArray::capacity) {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if capacity < size {
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            PATH_ELEMENTS_DESTROY_RANGE,
            &args![
                this,
                capacity.wrapping_mul(0x14).wrapping_add(buffer),
                size - capacity
            ],
        );
        e.set(this, SimpleArray::size, capacity);
    }
    let size = e.get(this, SimpleArray::size);
    e.call(PATH_ELEMENTS_REALLOCATE, &args![this, capacity, size]);
    e.set(this, SimpleArray::capacity, capacity);
}

// Typed from 006db3b0
/// The constructor of the candidate array: the vtable and the base initialization (`006dc1d0`
/// with 0, 0). Returns `this`.
pub fn candidate_array_ctor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, CANDIDATE_ARRAY_VTABLE);
    e.call(CANDIDATE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006db3e0
/// The destructor of the candidate array: the vtable, then the clearing of the array with its
/// buffer (`008454f0` with 1).
pub fn candidate_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, CANDIDATE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006db4a0
/// The constructor of the array of 0xC-byte entries: the vtable and the base initialization
/// (`0069ba70` with 0, 0). Returns `this`.
pub fn tri_fan_array_ctor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, TRI_FAN_ARRAY_VTABLE);
    e.call(TRI_FAN_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}
