//! The path code's `BSSimpleArray` and `BSScrapArray` members: destructors, the scrap array's
//! constructor, element appends, the byte-array search and the copies of the path-building arrays.

use super::layout::SimpleArray;
use super::smoother_arrays::destroy_array;
use super::{location, pov, search, FAMILY};
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees.
const ARRAY_BASE_DESTRUCTOR: u32 = 0x005e_0540;
const SCRAP_BASE_DESTRUCTOR: u32 = 0x0069_b1d0;
const FLOAT_ARRAY_CONSTRUCT: u32 = 0x006d_c2f0;
const MEMORY_MANAGER_OF: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const NEW_INDEX: u32 = 0x0097_8bc0;
const NEXT_INDEX: u32 = 0x0084_5460;
const CONSTRUCT_ELEMENTS: u32 = 0x006d_c3a0;
const RESIZE_SIZE_18: u32 = 0x006d_01d0;
const ELEMENT_AT_SIZE_18: u32 = 0x006c_ee10;
const RESIZE_SIZE_28: u32 = 0x006c_ff60;
const ELEMENT_AT_SIZE_28: u32 = 0x0069_1750;

/// The vtables.
const ARRAY_WITH_BASE_VTABLE: u32 = 0x0106_c968;
const SCRAP_BOOL_ARRAY_VTABLE: u32 = 0x0106_c990;
const VIRTUAL_NODE_SEGMENT_ARRAY_VTABLE: u32 = 0x0106_c9b8;
const TRI_HANDLE_ARRAY_VTABLE: u32 = 0x0106_c9e0;
const PATHING_NODE_ARRAY_VTABLE: u32 = 0x0106_cc14;
const SCRAP_FLOAT_ARRAY_VTABLE: u32 = 0x0106_cc50;
const CROSSED_TRIANGLE_ARRAY_VTABLE: u32 = 0x0106_cc8c;

/// The scrap array's heap (+0x10).
const SCRAP_HEAP: u32 = 0x10;

// Typed from 006cf340
/// An array destructor body (no name in the engine map): stores the vtable `0106c968`, releases the
/// buffer (`008454f0` with 1), then runs the base destructor `005e0540`.
pub fn array_drop_with_base(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, ARRAY_WITH_BASE_VTABLE);
    e.call(ARRAY_BASE_DESTRUCTOR, &args![this]);
}

// Typed from 006cf610
/// The `BSScrapArray<bool, 1024>` destructor: `008454f0(1)`, then the base destructor (`0069b1d0`).
pub fn scrap_bool_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, SCRAP_BOOL_ARRAY_VTABLE);
    e.call(SCRAP_BASE_DESTRUCTOR, &args![this]);
}

// Typed from 006cf820
/// The `BSSimpleArray<PathBuilder::VirtualNodeSegment,1024>` destructor body: the vtable, then
/// `008454f0(this, 1)`.
pub fn virtual_node_segment_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, VIRTUAL_NODE_SEGMENT_ARRAY_VTABLE);
}

// Typed from 006cfaa0
/// The `BSSimpleArray<FastNavMeshTriHandle,1024>` destructor: the vtable, then `008454f0(1)`.
pub fn tri_handle_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, TRI_HANDLE_ARRAY_VTABLE);
}

// Typed from 006db330
/// The `BSSimpleArray<PathingNode*,1024>` destructor: the vtable, then `008454f0(1)`.
pub fn pathing_node_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, PATHING_NODE_ARRAY_VTABLE);
}

// Typed from 006db930
/// The `BSSimpleArray<CrossedTriangle,1024>` destructor: the vtable, then `008454f0(1)`.
pub fn crossed_triangle_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, CROSSED_TRIANGLE_ARRAY_VTABLE);
}

// Typed from 006db680
/// The `BSScrapArray<float,1024>` constructor (`thiscall(this, first, second, heap)`): the
/// `BSSimpleArray<float,1024>` base (`006dc2f0`), the vtable, the heap at +0x10 (the thread's scrap
/// heap from `00aa42e0` when `heap` is null), then the set-up ([`search::init_vertices`]). Returns
/// `this`.
pub fn scrap_float_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    first: u32,
    second: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    e.call(FLOAT_ARRAY_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), SCRAP_FLOAT_ARRAY_VTABLE);
    let heap = if heap != 0 {
        heap
    } else {
        let manager = e.call(MEMORY_MANAGER_OF, &args![]).u32();
        e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32()
    };
    e.mem.set_u32(this.addr() + SCRAP_HEAP, heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        search::init_vertices(e, this, first, second)
    );
    this
}

// Typed from 006db740
/// The `BSScrapArray<float,1024>` destructor body: the vtable, `008454f0(this, 1)`, then the
/// `BSSimpleArray<float,1024>` destructor body (`006db720`).
pub fn scrap_float_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, SCRAP_FLOAT_ARRAY_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x006d_b720,
        scene::frame::float_array_destruct(e, this.cast())
    );
}

// Typed from 006cf4c0
/// Appends a 12-byte element (`thiscall(array, value)`): the index from `00978bc0`, the element
/// constructed ([`search::construct_12s`]) and the three words of `value` copied in. Returns the
/// index.
pub fn append_12(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(NEW_INDEX, &args![this]).u32();
    let element = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(0xc));
    typed_call!(
        FAMILY,
        0x006d_03d0,
        search::construct_12s(e, this.cast(), element, 1)
    );
    let element = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(0xc));
    for i in 0..3 {
        let word = e.mem.u32(value.addr() + 4 * i);
        e.mem.set_u32(element + 4 * i, word);
    }
    index
}

// Typed from 006db840
/// Appends an 8-byte element (`thiscall(array, value)`): the index from `00845460`, the element
/// constructed (`006dc3a0`) and the two words of `value` copied in. Returns the index.
pub fn append_8(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(NEXT_INDEX, &args![this]).u32();
    let at = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(8));
    e.call(CONSTRUCT_ELEMENTS, &args![this, at, 1u32]);
    let first = e.mem.u32(value.addr());
    let second = e.mem.u32(value.addr() + 4);
    let at = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(8));
    e.mem.set_u32(at, first);
    e.mem.set_u32(at.wrapping_add(4), second);
    index
}

// Typed from 006dba30
/// Appends to an array of 8-byte slots (`thiscall(array, value)`): the index from `00845460`, the
/// slot constructed (`006dc3a0`) and given `value` ([`pov::triangle_ref_copy`]). Returns the index.
pub fn append_triangle_ref(e: &mut Engine, this: Ptr<SimpleArray>, value: u32) -> u32 {
    let index = e.call(NEXT_INDEX, &args![this]).u32();
    let slot = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(8));
    e.call(CONSTRUCT_ELEMENTS, &args![this, slot, 1u32]);
    let slot = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(8));
    typed_call!(
        FAMILY,
        0x0069_a690,
        pov::triangle_ref_copy(e, Ptr::new(slot), Ptr::new(value))
    );
    index
}

// Typed from 006cf700
/// The index of the first byte at or after `start` that `compare(address of the byte, item)` (a
/// `cdecl` function) accepts, in a byte array (buffer at +4, size at +8); `0xffffffff` when none
/// does or the buffer is null.
pub fn byte_array_find(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    item: u32,
    start: u32,
    compare: u32,
) -> u32 {
    let mut index = start;
    while index < e.get(this, SimpleArray::size) {
        let buffer = e.get(this, SimpleArray::data);
        if buffer != 0
            && e.call(compare, &args![buffer.wrapping_add(index), item])
                .bool()
        {
            return index;
        }
        index = index.wrapping_add(1);
    }
    0xffff_ffff
}

// Typed from 006cf760
/// Whether the bytes at `a` and `b` are equal (`cdecl`): the default comparison of
/// [`byte_array_find`].
pub fn bytes_equal(e: &mut Engine, a: Ptr, b: Ptr) -> bool {
    e.mem.u8(a.addr()) == e.mem.u8(b.addr())
}

// Typed from 006cf900
/// A path point's assignment (`thiscall(this, other)`): the base part ([`pov::mesh_edge_copy`]),
/// then the three words at +0xc. Returns `this`.
pub fn path_point_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x006b_c870,
        pov::mesh_edge_copy(e, this.cast(), other.cast())
    );
    for i in 0..3 {
        let word = e.mem.u32(other.addr() + 0xc + 4 * i);
        e.mem.set_u32(this.addr() + 0xc + 4 * i, word);
    }
    this
}

/// The copy of one array into `destination`: resized to the count (`resize(count, 1)`), then each
/// element assigned to the destination's element at its index (`element_at`).
fn copy_into(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    destination: u32,
    element: u32,
    (resize, element_at): (u32, u32),
    copy_element: &dyn Fn(&mut Engine, u32, u32),
) {
    let count = e.get(this, SimpleArray::size);
    e.call(resize, &args![destination, count, 1u32]);
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let source = index
            .wrapping_mul(element)
            .wrapping_add(e.get(this, SimpleArray::data));
        let target = e.call(element_at, &args![destination, index]).u32();
        copy_element(e, target, source);
        index += 1;
    }
}

// Typed from 006cf8a0
/// Copies this array of 0x18-byte elements into `destination` (resize `006d01d0`, element address
/// `006cee10`, assignment [`path_point_assign`]).
pub fn copy_path_points(e: &mut Engine, this: Ptr<SimpleArray>, destination: u32) {
    copy_into(
        e,
        this,
        destination,
        0x18,
        (RESIZE_SIZE_18, ELEMENT_AT_SIZE_18),
        &|e, target, source| {
            typed_call!(
                FAMILY,
                0x006c_f900,
                path_point_assign(e, Ptr::new(target), Ptr::new(source))
            );
        },
    );
}

// Typed from 006cf940
/// Copies this array of 0x28-byte elements into `destination` (resize `006cff60`, element address
/// `00691750`, assignment [`location::assign`]).
pub fn copy_locations(e: &mut Engine, this: Ptr<SimpleArray>, destination: u32) {
    copy_into(
        e,
        this,
        destination,
        0x28,
        (RESIZE_SIZE_28, ELEMENT_AT_SIZE_28),
        &|e, target, source| {
            typed_call!(
                FAMILY,
                0x006d_cce0,
                location::assign(e, Ptr::new(target), Ptr::new(source))
            );
        },
    );
}
