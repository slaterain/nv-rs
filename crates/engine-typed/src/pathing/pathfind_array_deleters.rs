//! The small array constructors, destructors and deleting destructors of `pathfind`, and the
//! assignment of the 0x20-byte candidate entry.
//!
//! No floats: every function stores a vtable or a word and calls another function by address.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `0106cc3c`: the vtable of the array of 0xC-byte triangle-fan entries.
const TRI_FAN_ARRAY_VTABLE: u32 = 0x0106_cc3c;
/// `0106cc78`: the vtable of the crossed-triangle scrap-heap array.
const CROSSED_TRIANGLE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_cc78;
/// `0106cca0`: the vtable of the array of triangle handles.
const TRI_HANDLE_ARRAY_VTABLE: u32 = 0x0106_cca0;
/// `008454f0`: clears a `BSSimpleArray`, freeing its buffer when the second word is set.
const ARRAY_CLEAR: u32 = 0x0084_54f0;
/// `006db930`: the crossed-triangle scrap-heap array's base destructor.
const CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b930;
/// `006dc440`: the array initialization (capacity, size).
const CROSSED_TRIANGLE_ARRAY_INIT: u32 = 0x006d_c440;
/// `006dae90`: the `PathingCoverLocation` array's destructor.
const COVER_LOCATION_ARRAY_DESTRUCT: u32 = 0x006d_ae90;
/// `006db330`: the `BSSimpleArray<PathingNode*>` base destructor.
const SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b330;
/// `006db350`: the `BSScrapArray<PathingNode*>` destructor.
const SCRAP_ARRAY_DESTRUCT: u32 = 0x006d_b350;
/// `006db3e0`: the `FastNavMeshEdgeLocationProxy` array's destructor.
const EDGE_PROXY_ARRAY_DESTRUCT: u32 = 0x006d_b3e0;
/// `00401030`: `operator delete`.
const MEMORY_FREE: u32 = 0x0040_1030;
/// `006cf900`: the base assignment of a path point.
const PATH_POINT_ASSIGN: u32 = 0x006c_f900;

// Typed from 006db4d0
/// The destructor of the array of 0xC-byte entries: the vtable, then the clearing of the array
/// with its buffer (`008454f0` with 1).
pub fn tri_fan_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_FAN_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006db950
/// The destructor of the crossed-triangle scrap-heap array: the vtable, the clearing of the array
/// with its buffer (`008454f0` with 1) and the base destructor (`006db930`).
pub fn crossed_triangle_scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr(), CROSSED_TRIANGLE_SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
    e.call(CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
}

// Typed from 006db9e0
/// The constructor of the triangle handle array: the vtable and the array initialization
/// (`006dc440` with 0, 0). Returns `this`.
pub fn tri_handle_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), TRI_HANDLE_ARRAY_VTABLE);
    e.call(CROSSED_TRIANGLE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006dba10
/// The destructor of the triangle handle array: the vtable, then the clearing of the array with
/// its buffer (`008454f0` with 1).
pub fn tri_handle_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_HANDLE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006dba80
/// `BSSimpleArray<PathingCoverLocation_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006dae90` and, when bit 0 of `flags` is set, frees the object (`00401030`). Returns
/// `this`.
pub fn pathing_cover_location_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(COVER_LOCATION_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbab0
/// `BSSimpleArray<PathingNode_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db330` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn pathing_node_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbae0
/// `BSScrapArray<PathingNode_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db350` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn pathing_node_scrap_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SCRAP_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbb10
/// `BSSimpleArray<FastNavMeshEdgeLocationProxy_1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// runs the destructor `006db3e0` and, when bit 0 of `flags` is set, frees the object. Returns
/// `this`.
pub fn fast_navmesh_edge_proxy_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(EDGE_PROXY_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbcc0
/// `BSSimpleArray<NavMeshTriHandle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006dba10` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn navmesh_tri_handle_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006d_ba10, tri_handle_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbb40
/// Assignment of the 0x20-byte candidate entry: the base copy (`006cf900`, a path point) and the
/// words at +0x18 and +0x1C. Returns `this`.
pub fn candidate_entry_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(PATH_POINT_ASSIGN, &args![this, other]);
    // The game moves both words through the x87 stack; the bits are copied.
    let first = e.mem.u32(other.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x18, first);
    let second = e.mem.u32(other.addr() + 0x1c);
    e.mem.set_u32(this.addr() + 0x1c, second);
    this
}
