//! The navmesh unit's member containers (batch 27b): the two `NiTMap` base constructors, the
//! obstacle map's `SetValue` and scalar deleting destructor, the POV map's base constructor,
//! `SetValue`, item release, destructors and scalar deleting destructor, and the mesh's concrete
//! `BSSimpleArray` instances — vertices, triangles, extra edge infos, door portals, closed doors,
//! obstacles and static avoid nodes — with their constructors, destructors, appends, the
//! avoid-node array's sized initialiser and their scalar deleting destructors.
//!
//! Every callee goes by address (`e.call`), also the ones of this batch, so the differential runs
//! log the same calls as the translations.

use super::layout::{Counter, SimpleArray};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// Callees.
/// `00aa1070` (cdecl, size): the memory manager's allocate.
const MM_ALLOCATE: u32 = 0x00aa_1070;
/// `00403d30` (cdecl, destination, value, size): `memset`.
const MEMORY_SET: u32 = 0x0040_3d30;
/// `008454f0` (thiscall, array, free): the `BSSimpleArray` clear.
const ARRAY_CLEAR: u32 = 0x0084_54f0;
/// `006c6200` (thiscall, array, free): the obstacle array's clear.
const OBSTACLES_CLEAR: u32 = 0x006c_6200;
/// The member arrays' empty initialisers `(thiscall(array, 0, 0))`.
const VERTEX_INIT: u32 = 0x0069_ba70;
const TRIANGLE_INIT: u32 = 0x0064_4400;
const EDGE_INFO_INIT: u32 = 0x0069_23f0;
const DOOR_INIT: u32 = 0x0069_2520;
const OBSTACLES_INIT: u32 = 0x0082_2860;
/// The appends' grow and construct-element callees.
const VERTEX_GROW: u32 = 0x0097_8bc0;
const VERTEX_CONSTRUCT: u32 = 0x0069_b9d0;
const TRIANGLE_GROW: u32 = 0x006f_31f0;
const TRIANGLE_CONSTRUCT: u32 = 0x0064_4490;
const EDGE_INFO_GROW: u32 = 0x0097_8bc0;
const EDGE_INFO_CONSTRUCT: u32 = 0x0069_2320;
const EDGE_INFO_COPY_CONSTRUCT: u32 = 0x0069_1c60;
const AVOID_NODE_GROW: u32 = 0x0069_25b0;
const AVOID_NODE_CONSTRUCT: u32 = 0x0069_2640;
/// `006e5cc0` and `0045cec0`: the `NiPointer` assignment and release.
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
const POINTER_RELEASE: u32 = 0x0045_cec0;
/// `00438af0` (thiscall, map): removes every item; `00aa10f0` (cdecl): frees the bucket table.
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE_TABLE: u32 = 0x00aa_10f0;
/// `0065de30` (one word, 0) and `006b8310`: the POV item's value reset and free.
const POV_RESET_VALUE: u32 = 0x0065_de30;
const POV_FREE_ITEM: u32 = 0x006b_8310;
/// `00691a00` (thiscall, map): the obstacle map's destructor body.
const OBSTACLE_MAP_BASE_DTOR: u32 = 0x0069_1a00;
/// `00401030` (cdecl): `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// An array vtable's allocate slot.
const SLOT_ALLOCATE: u32 = 0x4;

/// The vtables the constructors and destructors store (RTTI read from the exe).
const MAP_BASE_VTABLE: u32 = 0x0106_abf8;
const MAP_ITEM_BASE_VTABLE: u32 = 0x0106_ac7c;
const POV_MAP_VTABLE: u32 = 0x0106_abc4;
const VERTEX_ARRAY_VTABLE: u32 = 0x0106_ac18;
const TRIANGLE_ARRAY_VTABLE: u32 = 0x0106_ac2c;
const EDGE_INFO_ARRAY_VTABLE: u32 = 0x0106_ac40;
const DOOR_PORTAL_ARRAY_VTABLE: u32 = 0x0106_ac54;
const CLOSED_DOOR_ARRAY_VTABLE: u32 = 0x0106_ac68;
const OBSTACLE_ARRAY_VTABLE: u32 = 0x0106_ac9c;
const AVOID_NODE_ARRAY_VTABLE: u32 = 0x0106_acb0;

/// The item count of a `NiTMap` (the word at +0xc).
const MAP_COUNT: u32 = 0xc;

/// The shared body of the two `NiTMap` base constructors: the vtable, the bucket count, a zero
/// item count, a zeroed bucket table of `buckets * 4` bytes (`00aa1070`).
fn map_base_body(e: &mut Engine, this: Ptr<Counter>, vtable: u32, buckets: u32) -> Ptr<Counter> {
    e.set(this, Counter::vtable, vtable);
    e.set(this, Counter::buckets, buckets);
    e.mem.set_u32(this.addr() + MAP_COUNT, 0);
    let size = buckets.wrapping_shl(2);
    let table = e.call(MM_ALLOCATE, &args![size]).u32();
    e.set(this, Counter::bucket_array, table);
    e.call(MEMORY_SET, &args![table, 0u32, size]);
    this
}

// Typed from 006918c0
/// The `NiTMap` base constructor (`thiscall(map, buckets) -> map`): the base vtable `0106abf8`,
/// then the shared body.
pub fn map_base_new(e: &mut Engine, this: Ptr<Counter>, buckets: u32) -> Ptr<Counter> {
    map_base_body(e, this, MAP_BASE_VTABLE, buckets)
}

// Typed from 00691de0
/// The `NavMeshPOVData` map's base constructor (`thiscall(map, buckets) -> map`): the base vtable
/// `0106ac7c`, then the shared body.
pub fn pov_map_base_new(e: &mut Engine, this: Ptr<Counter>, buckets: u32) -> Ptr<Counter> {
    map_base_body(e, this, MAP_ITEM_BASE_VTABLE, buckets)
}

// Typed from 00691930
/// The obstacle map's `SetValue` (`thiscall(map, item, key, value)`): the key at `item + 4`, then
/// the `NiPointer` at `value` assigned to the item's value at `item + 8` (`006e5cc0`, through a
/// temporary) and released (`0045cec0`). `this` is not used.
pub fn obstacle_map_set_value(
    e: &mut Engine,
    _this: Ptr<Counter>,
    item: Ptr,
    key: u16,
    value: Ptr,
) {
    e.mem.set_u16(item.addr() + 4, key);
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), value.addr());
        e.call(POINTER_ASSIGN, &args![item.byte_add(8), argument]);
        e.call(POINTER_RELEASE, &args![argument]);
    });
}

// Typed from 00691e70
/// The POV map's `SetValue` (`thiscall(map, item, key, value)`): the key at `item + 4` and the
/// packed 4-byte value at `item + 6`. `this` is not used.
pub fn pov_map_set_value(e: &mut Engine, _this: Ptr<Counter>, item: Ptr, key: u16, value: u32) {
    e.mem.set_u16(item.addr() + 4, key);
    e.mem.set_u32(item.addr() + 6, value);
}

// Typed from 00691ea0
/// The POV map's destructor (`thiscall(map)`): the map's vtable `0106abc4`, every item removed
/// (`00438af0`), then the base destructor (`00691f00`).
pub fn pov_map_drop(e: &mut Engine, this: Ptr<Counter>) {
    e.set(this, Counter::vtable, POV_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    e.call(0x0069_1f00, &args![this]);
}

// Typed from 00691f00
/// The POV map's base destructor (`thiscall(map)`): the base vtable `0106ac7c`, every item removed
/// (`00438af0`), then the bucket table freed (`00aa10f0`).
pub fn pov_map_base_drop(e: &mut Engine, this: Ptr<Counter>) {
    e.set(this, Counter::vtable, MAP_ITEM_BASE_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    let table = e.get(this, Counter::bucket_array);
    e.call(FREE_TABLE, &args![table]);
}

// Typed from 00691f30
/// The POV map's item release (`thiscall(map, item)`): the value at `item + 6` reset (`0065de30`
/// with 0), then the item handed to the map's allocator (`006b8310` on `map + 0xc`).
pub fn pov_map_release_item(e: &mut Engine, this: Ptr<Counter>, item: Ptr) {
    e.call(POV_RESET_VALUE, &args![item.byte_add(6), 0u32]);
    e.call(POV_FREE_ITEM, &args![this.byte_add(0xc), item]);
}

/// The shared body of the member array constructors: the vtable, then the empty initialisation
/// `(thiscall(array, 0, 0))`.
fn array_new(e: &mut Engine, this: Ptr<SimpleArray>, vtable: u32, init: u32) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, vtable);
    e.call(init, &args![this, 0u32, 0u32]);
    this
}

/// The shared body of the member array destructors: the vtable, then the clear with the buffer
/// freed.
fn array_drop(e: &mut Engine, this: Ptr<SimpleArray>, vtable: u32, clear: u32) {
    e.set(this, SimpleArray::vtable, vtable);
    e.call(clear, &args![this, 1u32]);
}

// Typed from 00691a60
/// The vertex array's constructor (`thiscall(array) -> array`).
pub fn vertex_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, VERTEX_ARRAY_VTABLE, VERTEX_INIT)
}

// Typed from 00691a90
/// The vertex array's destructor (`thiscall(array)`).
pub fn vertex_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, VERTEX_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00691ab0
/// Appends a copy of the 12-byte vertex at `value` (`thiscall(array, value) -> u32`): the next
/// index (`00978bc0`), the element constructed (`0069b9d0`), then the three words copied.
pub fn vertex_array_add(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(VERTEX_GROW, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(12).wrapping_add(buffer);
    e.call(VERTEX_CONSTRUCT, &args![this, element, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(12).wrapping_add(buffer);
    for word in 0..3 {
        let copied = e.mem.u32(value.addr() + 4 * word);
        e.mem.set_u32(element + 4 * word, copied);
    }
    index
}

// Typed from 00691b10
/// The triangle array's constructor (`thiscall(array) -> array`).
pub fn triangle_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, TRIANGLE_ARRAY_VTABLE, TRIANGLE_INIT)
}

// Typed from 00691b40
/// The triangle array's destructor (`thiscall(array)`).
pub fn triangle_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, TRIANGLE_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00691b60
/// Appends a copy of the 16-byte triangle at `value` (`thiscall(array, value) -> u32`): the next
/// index (`006f31f0`), the element constructed (`00644490`), then the four words copied.
pub fn triangle_array_add(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(TRIANGLE_GROW, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_shl(4).wrapping_add(buffer);
    e.call(TRIANGLE_CONSTRUCT, &args![this, element, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_shl(4).wrapping_add(buffer);
    for word in 0..4 {
        let copied = e.mem.u32(value.addr() + 4 * word);
        e.mem.set_u32(element + 4 * word, copied);
    }
    index
}

// Typed from 00691bc0
/// The extra edge info array's constructor (`thiscall(array) -> array`).
pub fn edge_info_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, EDGE_INFO_ARRAY_VTABLE, EDGE_INFO_INIT)
}

// Typed from 00691bf0
/// The extra edge info array's destructor (`thiscall(array)`).
pub fn edge_info_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, EDGE_INFO_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00691c10
/// Appends a copy of the 12-byte `EdgeExtraInfo` at `value` (`thiscall(array, value) -> u32`): the
/// next index (`00978bc0`), the element constructed (`00692320`), then copy-constructed from
/// `value` (`00691c60`).
pub fn edge_info_array_add(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(EDGE_INFO_GROW, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(12).wrapping_add(buffer);
    e.call(EDGE_INFO_CONSTRUCT, &args![this, element, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(12).wrapping_add(buffer);
    e.call(EDGE_INFO_COPY_CONSTRUCT, &args![element, value]);
    index
}

// Typed from 00691d40
/// The door portal array's constructor (`thiscall(array) -> array`).
pub fn door_portal_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, DOOR_PORTAL_ARRAY_VTABLE, DOOR_INIT)
}

// Typed from 00691d70
/// The door portal array's destructor (`thiscall(array)`).
pub fn door_portal_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, DOOR_PORTAL_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00691d90
/// The closed door array's constructor (`thiscall(array) -> array`).
pub fn closed_door_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, CLOSED_DOOR_ARRAY_VTABLE, DOOR_INIT)
}

// Typed from 00691dc0
/// The closed door array's destructor (`thiscall(array)`).
pub fn closed_door_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, CLOSED_DOOR_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00691f60
/// The obstacle array's constructor (`thiscall(array) -> array`).
pub fn obstacle_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    array_new(e, this, OBSTACLE_ARRAY_VTABLE, OBSTACLES_INIT)
}

// Typed from 00691f90
/// The obstacle array's destructor (`thiscall(array)`): the clear is `006c6200`.
pub fn obstacle_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, OBSTACLE_ARRAY_VTABLE, OBSTACLES_CLEAR)
}

// Typed from 00691fb0
/// The static avoid node array's constructor (`thiscall(array) -> array`): the vtable, then the
/// sized initialiser (`00692740` with 0, 0).
pub fn avoid_node_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, AVOID_NODE_ARRAY_VTABLE);
    e.call(0x0069_2740, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00691fe0
/// The static avoid node array's destructor (`thiscall(array)`).
pub fn avoid_node_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    array_drop(e, this, AVOID_NODE_ARRAY_VTABLE, ARRAY_CLEAR)
}

// Typed from 00692000
/// Appends a copy of the 40-byte avoid node at `value` (`thiscall(array, value) -> u32`): the next
/// index (`006925b0`), the element constructed (`00692640`), then the ten words copied.
pub fn avoid_node_array_add(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(AVOID_NODE_GROW, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(0x28).wrapping_add(buffer);
    e.call(AVOID_NODE_CONSTRUCT, &args![this, element, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let element = index.wrapping_mul(0x28).wrapping_add(buffer);
    for word in 0..10 {
        let copied = e.mem.u32(value.addr() + 4 * word);
        e.mem.set_u32(element + 4 * word, copied);
    }
    index
}

// Typed from 00692740
/// The static avoid node array's sized initialiser (`thiscall(array, capacity, count)`): empties
/// the array, raises `capacity` to at least `count`, allocates that many elements through the
/// allocate slot and constructs `count` of them (`00692640`), setting the size.
pub fn avoid_node_array_init(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let capacity = capacity.max(count);
    if capacity > 0 {
        let block = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, block);
        e.set(this, SimpleArray::capacity, capacity);
    }
    if count > 0 {
        let buffer = e.get(this, SimpleArray::data);
        e.call(AVOID_NODE_CONSTRUCT, &args![this, buffer, count]);
        e.set(this, SimpleArray::size, count);
    }
}

/// The shared tail of the scalar deleting destructors: frees the object when bit 0 of `flags` is
/// set (`00401030`).
fn delete_if_flagged(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00692050
/// The obstacle map's scalar deleting destructor (`thiscall(map, flags) -> map`): the destructor
/// body (`00691a00`), then the free when bit 0 of `flags` is set.
pub fn obstacle_map_scalar_delete(e: &mut Engine, this: Ptr<Counter>, flags: u32) -> Ptr<Counter> {
    e.call(OBSTACLE_MAP_BASE_DTOR, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 00692080
/// The vertex array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn vertex_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1a90, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 006920b0
/// The triangle array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn triangle_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1b40, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 006920e0
/// The extra edge info array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn edge_info_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1bf0, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 00692110
/// The door portal array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn door_portal_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1d70, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 00692140
/// The closed door array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn closed_door_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1dc0, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 00692170
/// The POV map's base scalar deleting destructor (`thiscall(map, flags) -> map`): the base
/// destructor (`00691f00`), then the free when bit 0 of `flags` is set.
pub fn pov_map_base_scalar_delete(e: &mut Engine, this: Ptr<Counter>, flags: u32) -> Ptr<Counter> {
    e.call(0x0069_1f00, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 006921a0
/// The obstacle array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn obstacle_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1f90, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}

// Typed from 006921d0
/// The static avoid node array's scalar deleting destructor (`thiscall(array, flags) -> array`).
pub fn avoid_node_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(0x0069_1fe0, &args![this]);
    delete_if_flagged(e, this.cast(), flags);
    this
}
