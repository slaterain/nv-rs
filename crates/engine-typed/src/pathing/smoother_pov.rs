//! The path smoother's POV search arrays: the constructors, destructor bodies and buffer
//! allocations of its `BSSimpleArray`s, and the reference-counted pointer holder's constructor
//! and destructor.

use super::FAMILY;
use crate::archives;
use crate::forms;
use crate::game_update;
use engine_core::abi::{Ret, RetVal};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The vtable of `BSSimpleArray<PathSmootherPOV*,1024>` (`0106ba1c`).
const POV_ARRAY_VTABLE: u32 = 0x0106_ba1c;
/// The vtable of `BSSimpleArray<PathSmootherPOVNode,1024>` (`0106ba30`).
const NODE_ARRAY_VTABLE: u32 = 0x0106_ba30;
/// The vtable of `BSSimpleArray<PathSmootherPOVLink,1024>` (`0106ba44`).
const LINK_ARRAY_VTABLE: u32 = 0x0106_ba44;

/// Callees.
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ALLOCATE: u32 = 0x0040_1000;
const LINK_ARRAY_INIT: u32 = 0x006a_2130;
const INTERLOCKED_INCREMENT: u32 = 0x0040_f6e0;
const INTERLOCKED_DECREMENT: u32 = 0x0040_1970;

/// A reference count, at `+0x10` of the held object.
const COUNT: u32 = 0x10;

// Typed from 006b3570
/// The `BSSimpleArray<PathSmootherPOV*,1024>` constructor (by the vtable it sets): its vtable
/// `0106ba1c`, then `006b3eb0(this, 0, 0)`. Answers `this`.
pub fn pov_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), POV_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006b35a0
/// The `BSSimpleArray<PathSmootherPOV*,1024>` destructor body (by the vtable it sets): its
/// vtable `0106ba1c`, then the array's release (`008454f0(this, 1)`).
pub fn pov_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), POV_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006b35c0
/// The `BSSimpleArray<PathSmootherPOVNode,1024>` constructor (by the vtable it sets): its
/// vtable `0106ba30`, then `006b3f40(this, 0, 0)`. Answers `this`.
pub fn node_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3f40,
        super::search::init_nodes(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006b35f0
/// The `BSSimpleArray<PathSmootherPOVNode,1024>` destructor body: its vtable `0106ba30`, then
/// the release (`008454f0(this, 1)`).
pub fn node_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006b3610
/// The `BSSimpleArray<PathSmootherPOVLink,1024>` constructor (by the vtable it sets): its
/// vtable `0106ba44`, then `006a2130(this, 0, 0)`. Answers `this`.
pub fn link_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), LINK_ARRAY_VTABLE);
    e.call(LINK_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006b3640
/// The `BSSimpleArray<PathSmootherPOVLink,1024>` destructor body: its vtable `0106ba44`, then
/// the release (`008454f0(this, 1)`).
pub fn link_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LINK_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006b36b0
/// The link array's buffer allocation: `00401000(count << 6)` (0x40-byte links).
pub fn link_buffer_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(ALLOCATE, &args![count << 6]).u32()
}

// Typed from 006b3780
/// The `PathEdgeVert` array's buffer allocation: `00401000(count << 5)` (0x20-byte elements).
pub fn edge_vert_buffer_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(ALLOCATE, &args![count << 5]).u32()
}

// Typed from 006b37b0
/// A holder of a reference-counted pointer: stores `object` at `+0` and, when it is not null,
/// increments its count at `+0x10` (`0040f6e0`). Answers `this`.
pub fn holder_new(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    e.mem.set_u32(this.addr(), object);
    if e.mem.u32(this.addr()) != 0 {
        let held = e.mem.u32(this.addr());
        e.call(INTERLOCKED_INCREMENT, &args![held + COUNT]);
    }
    this
}

// Typed from 006b37e0
/// That holder's destructor: when the pointer is not null, `00401970` on its count at `+0x10`.
pub fn holder_drop(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr());
    if held != 0 {
        let held = e.mem.u32(this.addr());
        e.call(INTERLOCKED_DECREMENT, &args![held + COUNT]);
    }
}

// ---- Batch 29a: the `PathSmootherPOVSearch` and `PathSmootherPOV` members ----

/// `PathSmootherPOVSearch`'s vtable (`0106b9cc`).
const VTABLE_SEARCH: u32 = 0x0106_b9cc;

/// `PathSmootherPOVSearch` fields the code reads and writes.
const REQUEST: u32 = 0x2058;
const SOLUTION: u32 = 0x205c;
const START: u32 = 0x2060;
const GOAL: u32 = 0x206c;
const UNDER_WATER: u32 = 0x2078;
const TRIANGLES: u32 = 0x207c;
const EDGES: u32 = 0x2080;
const LEFT_POVS: u32 = 0x2084;
const RIGHT_POVS: u32 = 0x2094;
const AVOID_NODE_POVS: u32 = 0x20a4;
const ALL_POVS: u32 = 0x20b4;
const START_POV: u32 = 0x20c4;
const GOAL_POV: u32 = 0x20c8;
const NODES: u32 = 0x20cc;
const LINKS: u32 = 0x20dc;
const LEFT_VERTS: u32 = 0x20ec;
const RIGHT_VERTS: u32 = 0x20fc;

/// `PathSmootherPOV` fields the code reads and writes (the size is 0x4c).
const POV_CENTER: u32 = 0x04;
const POV_RADIUS: u32 = 0x10;
const POV_EDGE_HANDLE: u32 = 0x14;
const POV_EDGE1: u32 = 0x20;
const POV_EDGE2: u32 = 0x2c;
const POV_COST: u32 = 0x38;
const POV_THIS_SIDE: u32 = 0x3c;
const POV_OTHER_SIDE: u32 = 0x40;
const POV_AVOID: u32 = 0x44;
const POV_VERTEX: u32 = 0x48;

/// Callees.
const DEALLOCATE: u32 = 0x0040_1030;
const ASTAR_DTOR: u32 = 0x006b_3270;
const EDGE_VERT_ARRAY_DROP: u32 = 0x006b_3710;
const LINK_ARRAY_DTOR: u32 = 0x006b_3640;
const NODE_ARRAY_DTOR: u32 = 0x006b_35f0;
const POV_ARRAY_DTOR: u32 = 0x006b_35a0;
const POV_CTOR: u32 = 0x006a_e120;
const SEARCH_DTOR_BODY: u32 = 0x006a_d690;
const EDGE_HANDLE_CONSTRUCT: u32 = 0x0062_40d0;
const EDGE_VERT_CTOR: u32 = 0x006a_eb70;
const VERT_HANDLE_COPY: u32 = 0x0069_a690;
const EDGE_HANDLE_COPY: u32 = 0x006b_c870;
const VERT_ARRAY_APPEND: u32 = 0x006b_3730;
const ARRAY_APPEND_WORD: u32 = 0x007c_b2e0;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const ARRAY_LAST: u32 = 0x006e_8fe0;
const NODE_DATA: u32 = 0x0041_3f40;
const LOCATION_RECORD_CONSTRUCT: u32 = 0x006a_0480;

/// The zero point (`NiPoint3::ZERO` shape: three floats).
const ZERO_POINT: u32 = 0x011f_426c;

/// The game's stack frame of a function: `at(off)` is `[EBP - off]`, as in the translation.
#[derive(Clone, Copy)]
struct Frame {
    top: u32,
}

impl Frame {
    fn at(self, off: u32) -> u32 {
        self.top - off
    }
}

/// Runs `f` with a zeroed frame of `size` bytes, as the translation's `with_frame` does.
fn with_frame<R>(e: &mut Engine, size: u32, f: impl FnOnce(&mut Engine, Frame) -> R) -> R {
    e.with_stack(size, |e, p| {
        f(
            e,
            Frame {
                top: p.addr() + size,
            },
        )
    })
}

/// Copies three words (a point) with `MOV`s.
fn copy3(e: &mut Engine, dst: u32, src: u32) {
    for k in 0..3 {
        let w = e.mem.u32(src + 4 * k);
        e.mem.set_u32(dst + 4 * k, w);
    }
}

/// `0044ddc0(array)`: the array's word at +8 (its element count).
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `new PathSmootherPOV`: `00401000(0x4c)` and, when that is not null, the constructor
/// `006ae120`; null otherwise.
fn new_pov(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    if block != 0 {
        e.call(POV_CTOR, &args![block]).u32()
    } else {
        0
    }
}

/// Appends the POV pointer held in the frame slot `slot` to the search's array at `s + array`.
fn append_pov(e: &mut Engine, s: u32, array: u32, slot: u32) {
    e.call(ARRAY_APPEND_WORD, &args![s + array, slot]);
}

// Typed from 006ad660
/// `PathSmootherPOVSearch::`scalar deleting destructor'` (Xbox PDB): runs the destructor
/// `006ad690` and frees the object when bit 0 of `flags` is set; returns `this`.
pub fn search_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SEARCH_DTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006ad690
/// The `PathSmootherPOVSearch` destructor body: sets the class's vtable, destroys the arrays
/// from the last to the first (`RightVerts`, `LeftVerts`, `Links`, `Nodes`, `allPOVs`,
/// `AvoidNodePOVs`, `RightPOVs`, `LeftPOVs`) and then the `AStarSearch` base (`006b3270`).
pub fn search_dtor_body(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    e.mem.set_u32(s, VTABLE_SEARCH);
    e.call(EDGE_VERT_ARRAY_DROP, &args![s + RIGHT_VERTS]);
    e.call(EDGE_VERT_ARRAY_DROP, &args![s + LEFT_VERTS]);
    e.call(LINK_ARRAY_DTOR, &args![s + LINKS]);
    e.call(NODE_ARRAY_DTOR, &args![s + NODES]);
    e.call(POV_ARRAY_DTOR, &args![s + ALL_POVS]);
    e.call(POV_ARRAY_DTOR, &args![s + AVOID_NODE_POVS]);
    e.call(POV_ARRAY_DTOR, &args![s + RIGHT_POVS]);
    e.call(POV_ARRAY_DTOR, &args![s + LEFT_POVS]);
    astar_dtor(e, this);
}

// Typed from 006ae120
/// The `PathSmootherPOV` constructor: type -1, center = the zero point, radius 0, the edge
/// handle and both edge points constructed (`006240d0`, `006815c0`), cost factor 1.
/// Returns `this`.
pub fn pov_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.mem.set_u32(p, 0xffff_ffff);
    copy3(e, p + POV_CENTER, ZERO_POINT);
    e.mem.set_f32(p + POV_RADIUS, 0.0);
    e.call(EDGE_HANDLE_CONSTRUCT, &args![p + POV_EDGE_HANDLE]);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + POV_EDGE1));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + POV_EDGE2));
    e.mem.set_f32(p + POV_COST, 1.0);
    this
}

/// `006ae190` / `006ae280`: a new POV of `kind` at the point `s + point` (radius 0,
/// `iVertexIndex` 0xffff) stored at `s + slot` and added to `allPOVs`.
fn end_pov(e: &mut Engine, s: u32, slot: u32, kind: u32, point: u32) {
    let pov = new_pov(e);
    e.mem.set_u32(s + slot, pov);
    let pov = e.mem.u32(s + slot);
    e.mem.set_u32(pov, kind);
    let pov = e.mem.u32(s + slot);
    copy3(e, pov + POV_CENTER, s + point);
    let pov = e.mem.u32(s + slot);
    e.mem.set_f32(pov + POV_RADIUS, 0.0);
    let pov = e.mem.u32(s + slot);
    e.mem.set_u16(pov + POV_VERTEX, 0xffff);
    e.call(ARRAY_APPEND_WORD, &args![s + ALL_POVS, s + slot]);
}

// Typed from 006ae190
/// Creates the start POV (`pStartPov`, type 2, at the start point) and adds it to `allPOVs`.
pub fn start_pov(e: &mut Engine, this: Ptr) {
    end_pov(e, this.addr(), START_POV, 2, START);
}

// Typed from 006ae280
/// Creates the goal POV (`pGoalPov`, type 3, at the goal point) and adds it to `allPOVs`.
pub fn goal_pov(e: &mut Engine, this: Ptr) {
    end_pov(e, this.addr(), GOAL_POV, 3, GOAL);
}

/// `006aea90` / `006aeb00`: a `PathEdgeVert` for `vert` and `edge`, with `iOtherSideIndex` =
/// the other array's size, `iThisSideIndex` = this array's size and `iPOVIndex` -1, added to
/// `s + side` (`006b3730`).
fn add_edge_vert(e: &mut Engine, s: u32, side: u32, other: u32, vert: Ptr, edge: Ptr) {
    with_frame(e, 0x24, |e, l| {
        e.call(EDGE_VERT_CTOR, &args![l.at(0x20)]);
        e.call(VERT_HANDLE_COPY, &args![l.at(0x20), vert]);
        e.call(EDGE_HANDLE_COPY, &args![l.at(0x18), edge]);
        let other_size = array_size(e, s + other);
        e.mem.set_u32(l.at(0xc), other_size);
        let this_size = array_size(e, s + side);
        e.mem.set_u32(l.at(0x8), this_size);
        e.mem.set_u32(l.at(0x4), 0xffff_ffff);
        let _: u32 = e
            .call(VERT_ARRAY_APPEND, &args![s + side, l.at(0x20)])
            .u32();
    });
}

// Typed from 006aea90
/// Adds a left `PathEdgeVert` (`LeftVerts`) for `vert` and `edge`: `iOtherSideIndex` =
/// `RightVerts`' size, `iThisSideIndex` = `LeftVerts`' size, `iPOVIndex` -1.
pub fn add_left_vert(e: &mut Engine, this: Ptr, vert: Ptr, edge: Ptr) {
    add_edge_vert(e, this.addr(), LEFT_VERTS, RIGHT_VERTS, vert, edge);
}

// Typed from 006aeb00
/// The right-side twin of `006aea90` (`RightVerts`, other side `LeftVerts`).
pub fn add_right_vert(e: &mut Engine, this: Ptr, vert: Ptr, edge: Ptr) {
    add_edge_vert(e, this.addr(), RIGHT_VERTS, LEFT_VERTS, vert, edge);
}

// Typed from 006aeb70
/// The `PathEdgeVert` constructor: `006815c0` on the vertex handle and `006240d0` on the edge
/// handle (+8). Returns `this`.
pub fn edge_vert_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.call(EDGE_HANDLE_CONSTRUCT, &args![this.addr() + 8]);
    this
}

// Typed from 006b0570
/// Copies the three words at `point` to the object's +0x2c (the point `005d8a70` returns).
pub fn set_node_point(e: &mut Engine, this: Ptr, point: Ptr) {
    copy3(e, this.addr() + 0x2c, point.addr());
}

// Typed from 006b05a0
/// The last element of the array at +0x20 (`006e8fe0`), or null when it is empty (`0076b610`).
pub fn last_node(e: &mut Engine, this: Ptr) -> Ptr {
    let array = this.addr() + 0x20;
    if e.call(ARRAY_IS_EMPTY, &args![array]).bool() {
        Ptr::NULL
    } else {
        e.call(ARRAY_LAST, &args![array]).ptr()
    }
}

// Typed from 006b1d80
/// The `PathSmootherPOVLink` constructor: `006815c0` on both angles (+0, +8), `006a0480` on
/// both locations (+0x10, +0x28). Returns `this`.
pub fn link_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 8));
    e.call(LOCATION_RECORD_CONSTRUCT, &args![p + 0x10]);
    e.call(LOCATION_RECORD_CONSTRUCT, &args![p + 0x28]);
    this
}

// Typed from 006b1dc0
/// `PathSmootherPOVSearch::IsGoalNode` (Xbox PDB): whether the node's POV (its `NodeData`,
/// `00413f40`) is of type 3, the goal.
pub fn is_goal_node(e: &mut Engine, _this: Ptr, node: Ptr) -> bool {
    let data = e.call(NODE_DATA, &args![node]).u32();
    let pov = e.mem.u32(data);
    e.mem.u32(pov) == 3
}

// Typed from 006b0a60
/// The side direction of an angle (`angle`: its two floats): `(-y, x, 0)` when `direction`
/// is 0, `(y, -x, 0)` otherwise, written to `out`; returns `out`. (`this` is only kept.)
pub fn side_direction(e: &mut Engine, _this: Ptr, out: Ptr, angle: Ptr, direction: u32) -> Ptr {
    with_frame(e, 0x10, |e, l| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0xc)));
        let x = x87_quiet_bits(e.mem.u32(angle.addr()));
        let y = x87_quiet_bits(e.mem.u32(angle.addr() + 4));
        let (first, second) = if direction == 0 {
            (y ^ 0x8000_0000, x)
        } else {
            (y, x ^ 0x8000_0000)
        };
        e.mem.set_u32(out.addr(), first);
        e.mem.set_u32(out.addr() + 4, second);
        e.mem.set_f32(out.addr() + 8, 0.0);
    });
    out
}

// ---- Batch 29a (continued): the POV builders and the search's entry ----

/// Callees.
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_SUB: u32 = 0x0043_9ef0;
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_CROSS: u32 = 0x004b_3800;
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const POINT_ADD_ASSIGN: u32 = 0x0063_c8a0;
const POINT_SCALE_ASSIGN: u32 = 0x0043_9180;
const POINT_LENGTH_SQUARED: u32 = 0x004a_7290;
const NAVMESH_CELL: u32 = 0x0059_bb30;
const NAVMESH_INFO: u32 = 0x0068_efb0;
const NAVMESH_EDGE_VERTEX_INDEXES: u32 = 0x0068_efd0;
const NAVMESH_VERTEX: u32 = 0x0068_f0a0;
const NAVMESH_GET_EDGE_VERTICES: u32 = 0x0068_f040;
const NAVMESH_EDGE_ENDS: u32 = 0x0068_f0c0;
const NAVMESH_GET_MATCHING_EDGE: u32 = 0x0068_f460;
const NAVMESH_GET_MATCHING_EDGE_HANDLE: u32 = 0x0068_f670;
const NAVMESH_COMPUTE_TRIANGLE_Z: u32 = 0x0069_7980;
const NAVMESH_EXIT_EDGE: u32 = 0x0069_8320;
const NAVMESH_TRIANGLE_VECTOR: u32 = 0x0069_71e0;
const NAVMESH_CLOSED_DOOR_INFO: u32 = 0x0069_9af0;
const TRIANGLE_HAS_FLAG: u32 = 0x0069_1140;
const NAVMESH_AVOID_NODE_COUNT: u32 = 0x0069_1620;
const NAVMESH_AVOID_NODE: u32 = 0x0069_1640;
const VERT_HANDLE_SET: u32 = 0x0069_a660;
const EDGE_HANDLE_SET: u32 = 0x0069_a6c0;
const HANDLES_EQUAL: u32 = 0x006d_4ca0;
const EDGE_ARRAY_AT: u32 = 0x006a_7af0;
const TRIANGLE_ARRAY_AT: u32 = 0x006d_ad90;
const TRIANGLE_ELEMENT_TRIANGLE: u32 = 0x006a_78d0;
const TRIANGLE_ELEMENT_POINT: u32 = 0x006a_6eb0;
const TES_SINGLETON: u32 = 0x011d_ea10;
const REQUEST_RADIUS: u32 = 0x0069_ef80;
const REQUEST_OBSTACLES: u32 = 0x0069_e390;
const REQUEST_BYTE_A2: u32 = 0x006a_7980;
const REQUEST_FIELD_34: u32 = 0x006a_9540;
const BYTE_26_BIT_1: u32 = 0x006a_9520;
const SUM_OF_TWO: u32 = 0x0069_f900;
const NODE_ARRAY_LAST: u32 = 0x006c_ed90;
const RECORD_FROM_HANDLE: u32 = 0x006c_4350;
const ADD_RECORD: u32 = 0x006c_f4c0;
const FLOAT_18: u32 = 0x004a_7bd0;
const OBSTACLE_AT: u32 = 0x006a_1400;
const PATHING_LOCATION_CONSTRUCT: u32 = 0x006d_d010;
const PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const FIND_POINT_NEAR: u32 = 0x006d_4570;
const ARRAY_FIND: u32 = 0x0071_9b20;
const FIND_COMPARE: u32 = 0x009a_3830;
const SOLUTION_ADD: u32 = 0x0069_f920;
const ARRAY_SET_RESERVED: u32 = 0x0084_b5c0;
const NAVMESH_ARRAY_NEW: u32 = 0x006b_3800;
const NAVMESH_ARRAY_DROP: u32 = 0x006b_3830;
const HOLDER_NEW: u32 = 0x006b_37b0;
const HOLDER_DROP: u32 = 0x006b_37e0;
/// The batch's own functions, called by address like every other callee.
const BUILD_POVS: u32 = 0x006a_dcb0;
const EDGE_VERTS: u32 = 0x006a_e370;
const CORNER_POV: u32 = 0x006a_eba0;
const OBSTACLE_POVS: u32 = 0x006a_efc0;
const AVOID_POVS: u32 = 0x006a_f2b0;
const SIDE_POVS: u32 = 0x006a_f500;
const WRITE_SOLUTION: u32 = 0x006a_fcc0;
const ADD_LEFT_VERT: u32 = 0x006a_ea90;
const ADD_RIGHT_VERT: u32 = 0x006a_eb00;
const LINK_TO_GOAL: u32 = 0x006b_1970;
const NARROW_EDGES: u32 = 0x006b_2fc0;
/// Array element getters the translations reach with plain Rust calls.
const TRI_AT: u32 = 0x006b_3160;
const LINK_AT: u32 = 0x006b_30e0;
const ADD_START_NODE: u32 = 0x006b_32f0;
const RUN_ASTAR: u32 = 0x006b_3380;

/// Constants read from the exe.
const HALF: u32 = 0x0101_6248;
const HUNDRED: u32 = 0x0101_6410;
const FIFTH: u32 = 0x0101_df44;
const SEARCH_BELOW: u32 = 0x0101_e6ec;
const SEARCH_ABOVE: u32 = 0x0106_b158;
const TEN: u32 = 0x0101_7b78;
const OFFSET_FACTOR: u32 = 0x0106_b9e0;
const UP_AXIS: u32 = 0x011a_9484;
const D_0_4: u32 = 0x0102_90c0;
const D_0_25: u32 = 0x0102_90b0;
const D_0_75: u32 = 0x0101_de30;
const D_50: u32 = 0x0101_e2c0;
const D_ZERO: u32 = 0x0101_2060;
const D_0_05: u32 = 0x0103_c7c8;
const D_MINUS_0_05: u32 = 0x0106_b9d8;
const D_1_2: u32 = 0x0102_90f0;

/// `a < b`, false when either is NaN (the x87 flag tests the code makes: a negated `less`
/// is "not below", NaN included).
fn less(a: f64, b: f64) -> bool {
    a < b
}

/// A `float` constant pushed with `FLD`/`FSTP`: its bits, quieted.
fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// A `double` in the exe's data.
fn f64_at(e: &Engine, addr: u32) -> f64 {
    e.mem.f64(addr)
}

/// The request's walker radius (`0069ef80`, ST0).
fn request_radius(e: &mut Engine, s: u32) -> f64 {
    let request = e.mem.u32(s + REQUEST);
    e.call(REQUEST_RADIUS, &args![request]).f64()
}

/// `FLD1; FSTP [pov + 0x38]`.
fn set_cost_factor_one(e: &mut Engine, pov: u32) {
    e.mem.set_f32(pov + POV_COST, 1.0);
}

/// The zero point copied into `Edge1` and `Edge2`.
fn zero_edges(e: &mut Engine, pov: u32) {
    copy3(e, pov + POV_EDGE1, ZERO_POINT);
    copy3(e, pov + POV_EDGE2, ZERO_POINT);
}

/// The edge array element `index` (`006a7af0` on `Edges`): its navmesh word (+0), triangle
/// `u16` (+4) and edge word (+8), each read through a fresh element call as the game does.
fn edge_navmesh(e: &mut Engine, edges: u32, index: u32) -> u32 {
    let element = e.call(EDGE_ARRAY_AT, &args![edges, index]).u32();
    e.mem.u32(element)
}

fn edge_triangle(e: &mut Engine, edges: u32, index: u32) -> u32 {
    let element = e.call(EDGE_ARRAY_AT, &args![edges, index]).u32();
    u32::from(e.mem.u16(element + 4))
}

fn edge_edge(e: &mut Engine, edges: u32, index: u32) -> u32 {
    let element = e.call(EDGE_ARRAY_AT, &args![edges, index]).u32();
    e.mem.u32(element + 8)
}

fn handles_equal(e: &mut Engine, a: u32, b: u32) -> bool {
    e.call(HANDLES_EQUAL, &args![a, b]).bool()
}

/// Whether `vert` names the last vertex of the side array at `s + side` (`006b3140`, then
/// `006d4ca0`).
fn equals_last(e: &mut Engine, s: u32, vert: u32, side: u32) -> bool {
    let last = e.call(EDGE_VERT_LAST, &args![s + side]).u32();
    handles_equal(e, vert, last)
}

/// A vertex position of `verts` element `index`: `0068f0a0` on its navmesh and `u16` vertex.
fn vert_position(e: &mut Engine, verts: u32, index: u32) -> u32 {
    let element = edge_vert_at(e, Ptr::new(verts), index).addr();
    let vertex = u32::from(e.mem.u16(element + 4));
    let element = edge_vert_at(e, Ptr::new(verts), index).addr();
    let navmesh = e.mem.u32(element);
    e.call(NAVMESH_VERTEX, &args![navmesh, vertex]).u32()
}

/// `006ae190` / `006ae280`-style POV stored at `s + slot`; the corner loop's `link_other_side`:
/// for every vertex of `side` with a POV, the first vertex of `other` from its
/// `iOtherSideIndex` on that has a POV gives the POV's `iOtherSideIndex`.
fn link_other_side(e: &mut Engine, s: u32, side: u32, other: u32, povs: u32) {
    let mut i = 0u32;
    while i < array_size(e, s + side) {
        let vert = edge_vert_at(e, Ptr::new(s + side), i).addr();
        if e.mem.u32(vert + 0x1c) != 0xffff_ffff {
            let vert = edge_vert_at(e, Ptr::new(s + side), i).addr();
            let mut j = e.mem.u32(vert + 0x14);
            while j < array_size(e, s + other) {
                let candidate = edge_vert_at(e, Ptr::new(s + other), j).addr();
                if e.mem.u32(candidate + 0x1c) != 0xffff_ffff {
                    let candidate = edge_vert_at(e, Ptr::new(s + other), j).addr();
                    let vert = edge_vert_at(e, Ptr::new(s + side), i).addr();
                    let index = e.mem.u32(vert + 0x1c);
                    let slot = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, s + povs, index)
                    );
                    let pov = e.mem.u32(slot);
                    let value = e.mem.u32(candidate + 0x1c);
                    e.mem.set_u32(pov + POV_OTHER_SIDE, value);
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }
}

// Typed from 006ae370
/// Collects the corridor's edge vertices by side. For every edge of `Edges` it builds the
/// edge handle and the two vertex handles. The first edge's vertices go left / right by the
/// sign of the z of `(v0 - v1) x (v0 - start)` (> 0: `v1` left, `v0` right); a later edge
/// adds the vertex that is new: one equal to the last right (left) vertex puts the other on
/// the left (right); when neither matches, the edge shared with the previous triangle
/// (`NavMesh::GetMatchingEdge`) decides the same way. Then the corner POVs are made for
/// every left and right vertex (`006aeba0`), and each vertex POV's `iOtherSideIndex` is set
/// to the POV of the first later vertex on the other side that has one.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the products in floats.
pub fn edge_verts(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    with_frame(e, 0x90, |e, l| {
        e.call(ARRAY_CLEAR, &args![s + LEFT_VERTS, 0u32]);
        e.call(ARRAY_CLEAR, &args![s + RIGHT_VERTS, 0u32]);
        let mut i = 0u32;
        loop {
            let edges = e.mem.u32(s + EDGES);
            if i >= array_size(e, edges) {
                break;
            }
            let edge = edge_edge(e, edges, i);
            let triangle = edge_triangle(e, edges, i);
            let navmesh = edge_navmesh(e, edges, i);
            e.call(EDGE_HANDLE_SET, &args![l.at(0x18), navmesh, triangle, edge]);
            let edge = edge_edge(e, edges, i);
            let triangle = edge_triangle(e, edges, i);
            let navmesh = edge_navmesh(e, edges, i);
            e.call(
                NAVMESH_EDGE_VERTEX_INDEXES,
                &args![navmesh, l.at(0x24), triangle, edge],
            );
            let first = u32::from(e.mem.u16(l.at(0x24)));
            let navmesh = edge_navmesh(e, edges, i);
            e.call(VERT_HANDLE_SET, &args![l.at(0xc), navmesh, first]);
            let second = u32::from(e.mem.u16(l.at(0x22)));
            let navmesh = edge_navmesh(e, edges, i);
            e.call(VERT_HANDLE_SET, &args![l.at(0x20), navmesh, second]);
            let (v0, v1, edge_handle) = (l.at(0xc), l.at(0x20), l.at(0x18));
            if i == 0 {
                let mesh1 = e.mem.u32(v1);
                let index1 = u32::from(e.mem.u16(v1 + 4));
                let p1 = e.call(NAVMESH_VERTEX, &args![mesh1, index1]).u32();
                let mesh0 = e.mem.u32(v0);
                let index0 = u32::from(e.mem.u16(v0 + 4));
                let p0 = e.call(NAVMESH_VERTEX, &args![mesh0, index0]).u32();
                e.call(POINT_SUB, &args![p0, l.at(0x30), p1]);
                let p0 = e.call(NAVMESH_VERTEX, &args![mesh0, index0]).u32();
                e.call(POINT_SUB, &args![p0, l.at(0x8c), s + START]);
                e.call(POINT_CROSS, &args![l.at(0x30), l.at(0x3c), l.at(0x8c)]);
                let z = f64::from(e.mem.f32(l.at(0x34)));
                if z > f64_at(e, D_ZERO) {
                    e.call(ADD_LEFT_VERT, &args![this, v1, edge_handle]);
                    e.call(ADD_RIGHT_VERT, &args![this, v0, edge_handle]);
                } else {
                    e.call(ADD_LEFT_VERT, &args![this, v0, edge_handle]);
                    e.call(ADD_RIGHT_VERT, &args![this, v1, edge_handle]);
                }
            } else {
                if equals_last(e, s, v0, LEFT_VERTS) {
                    e.call(ADD_RIGHT_VERT, &args![this, v1, edge_handle]);
                } else if equals_last(e, s, v0, RIGHT_VERTS) {
                    e.call(ADD_LEFT_VERT, &args![this, v1, edge_handle]);
                } else if equals_last(e, s, v1, LEFT_VERTS) {
                    e.call(ADD_RIGHT_VERT, &args![this, v0, edge_handle]);
                } else if equals_last(e, s, v1, RIGHT_VERTS) {
                    e.call(ADD_LEFT_VERT, &args![this, v0, edge_handle]);
                } else {
                    // The edge shared with the previous triangle.
                    e.mem.set_u32(l.at(0x68), 0);
                    e.mem.set_u16(l.at(0x44), 0xffff);
                    e.mem.set_u32(l.at(0x54), 0xffff_ffff);
                    let edge = edge_edge(e, edges, i - 1);
                    let triangles = e.mem.u32(s + TRIANGLES);
                    let element = e.call(TRIANGLE_ARRAY_AT, &args![triangles, i - 1]).u32();
                    let triangle = u32::from(e.mem.u16(element + 4));
                    let element = e.call(TRIANGLE_ARRAY_AT, &args![triangles, i - 1]).u32();
                    let navmesh = e.mem.u32(element);
                    e.call(
                        NAVMESH_GET_MATCHING_EDGE,
                        &args![navmesh, triangle, edge, l.at(0x68), l.at(0x44), l.at(0x54)],
                    );
                    let mesh = e.mem.u32(l.at(0x68));
                    let tri = u32::from(e.mem.u16(l.at(0x44)));
                    let shared_edge = e.mem.u32(l.at(0x54));
                    e.call(EDGE_HANDLE_SET, &args![l.at(0x50), mesh, tri, shared_edge]);
                    e.call(
                        NAVMESH_EDGE_VERTEX_INDEXES,
                        &args![mesh, l.at(0x40), tri, shared_edge],
                    );
                    let first = u32::from(e.mem.u16(l.at(0x40)));
                    let navmesh = edge_navmesh(e, edges, i);
                    e.call(VERT_HANDLE_SET, &args![l.at(0x64), navmesh, first]);
                    let second = u32::from(e.mem.u16(l.at(0x3e)));
                    let navmesh = edge_navmesh(e, edges, i);
                    e.call(VERT_HANDLE_SET, &args![l.at(0x5c), navmesh, second]);
                    let shared = l.at(0x50);
                    if handles_equal(e, v0, l.at(0x64)) {
                        e.call(ADD_RIGHT_VERT, &args![this, v1, shared]);
                    } else if handles_equal(e, v0, l.at(0x5c)) {
                        e.call(ADD_LEFT_VERT, &args![this, v1, shared]);
                    } else if handles_equal(e, v1, l.at(0x64)) {
                        e.call(ADD_RIGHT_VERT, &args![this, v0, shared]);
                    } else if handles_equal(e, v1, l.at(0x5c)) {
                        e.call(ADD_LEFT_VERT, &args![this, v0, shared]);
                    }
                }
            }
            i += 1;
        }

        let mut i = 0u32;
        while i < array_size(e, s + LEFT_VERTS) {
            e.call(CORNER_POV, &args![this, s + LEFT_VERTS, i, 1u32]);
            i += 1;
        }
        let mut i = 0u32;
        while i < array_size(e, s + RIGHT_VERTS) {
            e.call(CORNER_POV, &args![this, s + RIGHT_VERTS, i, 0u32]);
            i += 1;
        }
        link_other_side(e, s, LEFT_VERTS, RIGHT_VERTS, LEFT_POVS);
        link_other_side(e, s, RIGHT_VERTS, LEFT_VERTS, RIGHT_POVS);
    });
}

// Typed from 006aeba0
/// Decides whether vertex `index` of `verts` (a side's `PathEdgeVert` array; `left` says
/// which) is a corner and makes its POV. `prev` = previous vertex (the start for the first) -
/// vertex, `next` = next vertex (the goal for the last) - vertex, both flattened (z 0) and
/// normalized; the turn is `prev x next` (left) or `next x prev` (right). The first and last
/// vertices are corners; others are when the turn's z is under 0.05 (`next . prev` > 0) or
/// under -0.05 (otherwise). A corner gets a POV of type 0 (right) or 1 (left) at the vertex
/// with the vertex's edge handle, `Edge1` = prev, `Edge2` = next, cost factor 1, radius =
/// walker radius x 1.2, the vertex index, `iOtherSideIndex` -1, `iThisSideIndex` = the side's
/// POV count (also stored as the vertex's `iPOVIndex`), added to `allPOVs` and the side's
/// POV array.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the products in floats.
pub fn corner_pov(e: &mut Engine, this: Ptr, verts: Ptr, index: u32, left: u8) {
    let s = this.addr();
    with_frame(e, 0xa0, |e, l| {
        let p = vert_position(e, verts.addr(), index);
        copy3(e, l.at(0x18), p);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x44)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x38)));
        if index == 0 {
            e.call(POINT_SUB, &args![s + START, l.at(0x54), l.at(0x18)]);
            copy3(e, l.at(0x44), l.at(0x54));
        } else {
            let p = vert_position(e, verts.addr(), index - 1);
            e.call(POINT_SUB, &args![p, l.at(0x60), l.at(0x18)]);
            copy3(e, l.at(0x44), l.at(0x60));
        }
        let last = array_size(e, verts.addr()).wrapping_sub(1);
        if index == last {
            e.call(POINT_SUB, &args![s + GOAL, l.at(0x6c), l.at(0x18)]);
            copy3(e, l.at(0x38), l.at(0x6c));
        } else {
            let p = vert_position(e, verts.addr(), index + 1);
            e.call(POINT_SUB, &args![p, l.at(0x78), l.at(0x18)]);
            copy3(e, l.at(0x38), l.at(0x78));
        }
        e.mem.set_f32(l.at(0x3c), 0.0);
        e.mem.set_f32(l.at(0x30), 0.0);
        e.call(POINT_NORMALIZE, &args![l.at(0x44)]);
        e.call(POINT_NORMALIZE, &args![l.at(0x38)]);
        let turn = if left != 0 {
            e.call(POINT_CROSS, &args![l.at(0x44), l.at(0x88), l.at(0x38)])
                .u32()
        } else {
            e.call(POINT_CROSS, &args![l.at(0x38), l.at(0x94), l.at(0x44)])
                .u32()
        };
        copy3(e, l.at(0x2c), turn);
        let dot: f32 = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, l.at(0x38), l.at(0x44))
        );
        let turn_z = f64::from(e.mem.f32(l.at(0x24)));
        let corner = if index == 0 || index == array_size(e, verts.addr()).wrapping_sub(1) {
            true
        } else if f64::from(dot) > f64_at(e, D_ZERO) {
            turn_z < f64_at(e, D_0_05)
        } else {
            turn_z < f64_at(e, D_MINUS_0_05)
        };
        if !corner {
            return;
        }
        let pov = new_pov(e);
        e.mem.set_u32(l.at(0x48), pov);
        e.mem.set_u32(pov, u32::from(left == 0));
        let vert = edge_vert_at(e, Ptr::new(verts.addr()), index).addr();
        e.call(EDGE_HANDLE_COPY, &args![pov + POV_EDGE_HANDLE, vert + 8]);
        copy3(e, pov + POV_EDGE1, l.at(0x44));
        copy3(e, pov + POV_EDGE2, l.at(0x38));
        copy3(e, pov + POV_CENTER, l.at(0x18));
        set_cost_factor_one(e, pov);
        let radius = request_radius(e, s);
        e.mem
            .set_f32(pov + POV_RADIUS, (radius * f64_at(e, D_1_2)) as f32);
        let vert = edge_vert_at(e, Ptr::new(verts.addr()), index).addr();
        let vertex = e.mem.u16(vert + 4);
        e.mem.set_u16(pov + POV_VERTEX, vertex);
        e.mem.set_u32(pov + POV_OTHER_SIDE, 0xffff_ffff);
        let count = if left != 0 {
            array_size(e, s + LEFT_POVS)
        } else {
            array_size(e, s + RIGHT_POVS)
        };
        e.mem.set_u32(pov + POV_THIS_SIDE, count);
        let vert = edge_vert_at(e, Ptr::new(verts.addr()), index).addr();
        e.mem.set_u32(vert + 0x1c, count);
        append_pov(e, s, ALL_POVS, l.at(0x48));
        if left != 0 {
            append_pov(e, s, LEFT_POVS, l.at(0x48));
        } else {
            append_pov(e, s, RIGHT_POVS, l.at(0x48));
        }
    });
}

/// `006aefc0`'s POV for one obstacle: `kind`, the obstacle's position (`006815c0` on it),
/// cost factor `cost`, radius = the obstacle's radius (`004a7bd0`, times `scale` when given,
/// plus the walker radius x 1.2), `iOtherSideIndex` -1, `iAvoidNodeIndex` = `index`; added
/// to `allPOVs` and `AvoidNodePOVs`.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the sums in floats.
#[allow(clippy::too_many_arguments)]
fn obstacle_pov(
    e: &mut Engine,
    s: u32,
    slot: u32,
    obstacle: u32,
    kind: u32,
    cost: f32,
    scale: Option<u32>,
    index: u32,
) {
    let pov = new_pov(e);
    e.mem.set_u32(slot, pov);
    e.mem.set_u32(pov, kind);
    zero_edges(e, pov);
    let position = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, obstacle));
    copy3(e, pov + POV_CENTER, position);
    e.mem.set_f32(pov + POV_COST, cost);
    let mut radius = e.call(FLOAT_18, &args![obstacle]).f64();
    if let Some(factor) = scale {
        radius *= f64_at(e, factor);
    }
    let walker = request_radius(e, s);
    e.mem.set_f32(
        pov + POV_RADIUS,
        (walker * f64_at(e, D_1_2) + radius) as f32,
    );
    e.mem.set_u32(pov + POV_OTHER_SIDE, 0xffff_ffff);
    e.mem.set_u32(pov + POV_AVOID, index);
    append_pov(e, s, ALL_POVS, slot);
    append_pov(e, s, AVOID_NODE_POVS, slot);
}

// Typed from 006aefc0
/// POVs for the request's obstacles (`0069e390`, held through `006b37b0` / `006b37e0`): for
/// each obstacle a type-4 POV (cost 1, radius = its radius + walker radius x 1.2); an
/// obstacle whose word at +0x20 is 2 also gets a type-5 POV (cost 10, radius = 0.25 x its
/// radius + walker radius x 1.2).
pub fn obstacle_povs(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    with_frame(e, 0x4c, |e, l| {
        let request = e.mem.u32(s + REQUEST);
        let obstacles = e.call(REQUEST_OBSTACLES, &args![request]).u32();
        e.call(HOLDER_NEW, &args![l.at(0x10), obstacles]);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, l.at(0x10))) != 0 {
            let mut i = 0u32;
            loop {
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, l.at(0x10)));
                if i >= array_size(e, list) {
                    break;
                }
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, l.at(0x10)));
                let obstacle = e.call(OBSTACLE_AT, &args![list, i]).u32();
                obstacle_pov(e, s, l.at(0x18), obstacle, 4, 1.0, None, i);
                if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, obstacle)) == 2 {
                    let cost = x87_quiet(f32::from_bits(e.mem.u32(TEN)));
                    obstacle_pov(e, s, l.at(0x20), obstacle, 5, cost, Some(D_0_25), i);
                }
                i += 1;
            }
        }
        e.call(HOLDER_DROP, &args![l.at(0x10)]);
    });
}

// Typed from 006af2b0
/// POVs for the static avoid nodes of every navmesh the corridor crosses. The distinct
/// navmeshes of `Triangles` are collected in a local `BSSimpleArray<NavMesh*>` (`00719b20`
/// with compare `009a3830`, then `007cb2e0`); every avoid node of each gets a type-4 POV at
/// its position (cost 1, radius = its radius + walker radius x 1.2, `iAvoidNodeIndex` =
/// mesh index x 1000 + node index).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the sums in floats.
pub fn avoid_node_povs(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    with_frame(e, 0x48, |e, l| {
        let meshes = l.at(0x1c);
        let _: u32 = e.call(NAVMESH_ARRAY_NEW, &args![meshes]).u32();
        let mut i = 0u32;
        loop {
            let triangles = e.mem.u32(s + TRIANGLES);
            if i >= array_size(e, triangles) {
                break;
            }
            let element = e.call(TRIANGLE_ARRAY_AT, &args![triangles, i]).u32();
            let found = e
                .call(ARRAY_FIND, &args![meshes, element, 0u32, FIND_COMPARE])
                .u32();
            if found == 0xffff_ffff {
                let element = e.call(TRIANGLE_ARRAY_AT, &args![triangles, i]).u32();
                e.call(ARRAY_APPEND_WORD, &args![meshes, element]);
            }
            i += 1;
        }
        let mut i = 0u32;
        while i < array_size(e, meshes) {
            let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, meshes, i));
            let navmesh = e.mem.u32(slot);
            let mut j = 0u32;
            while j < e.call(NAVMESH_AVOID_NODE_COUNT, &args![navmesh]).u32() {
                let pov = new_pov(e);
                e.mem.set_u32(l.at(0x30), pov);
                e.mem.set_u32(pov, 4);
                zero_edges(e, pov);
                let node = e.call(NAVMESH_AVOID_NODE, &args![navmesh, j]).u32();
                let position = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                copy3(e, pov + POV_CENTER, position);
                set_cost_factor_one(e, pov);
                let node = e.call(NAVMESH_AVOID_NODE, &args![navmesh, j]).u32();
                let radius = e.call(FLOAT_18, &args![node]).f64();
                let walker = request_radius(e, s);
                e.mem.set_f32(
                    pov + POV_RADIUS,
                    (walker * f64_at(e, D_1_2) + radius) as f32,
                );
                e.mem.set_u32(pov + POV_OTHER_SIDE, 0xffff_ffff);
                e.mem
                    .set_u32(pov + POV_AVOID, i.wrapping_mul(1000).wrapping_add(j));
                append_pov(e, s, ALL_POVS, l.at(0x30));
                append_pov(e, s, AVOID_NODE_POVS, l.at(0x30));
                j += 1;
            }
            i += 1;
        }
        e.call(NAVMESH_ARRAY_DROP, &args![meshes]);
    });
}

/// `006af500`'s POV beside an end point: type 4 at `point` +/- (`add`) `side` x walker
/// radius x 1.01, cost 1, radius = walker radius, `iOtherSideIndex` -1; added to `allPOVs`
/// and `AvoidNodePOVs`.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the scales in floats.
#[allow(clippy::too_many_arguments)]
fn side_pov(
    e: &mut Engine,
    s: u32,
    l: Frame,
    slot: u32,
    point: u32,
    side: u32,
    temps: [u32; 3],
    add: bool,
) {
    let pov = new_pov(e);
    e.mem.set_u32(l.at(slot), pov);
    e.mem.set_u32(pov, 4);
    zero_edges(e, pov);
    let factor = pushed_float(e, OFFSET_FACTOR);
    let walker = request_radius(e, s) as f32;
    let scaled = e
        .call(POINT_SCALE, &args![side, l.at(temps[0]), walker])
        .u32();
    let scaled = e
        .call(POINT_SCALE, &args![scaled, l.at(temps[1]), factor])
        .u32();
    let op = if add { POINT_ADD } else { POINT_SUB };
    let center = e.call(op, &args![point, l.at(temps[2]), scaled]).u32();
    copy3(e, pov + POV_CENTER, center);
    set_cost_factor_one(e, pov);
    let walker = request_radius(e, s);
    e.mem.set_f32(pov + POV_RADIUS, walker as f32);
    e.mem.set_u32(pov + POV_OTHER_SIDE, 0xffff_ffff);
    append_pov(e, s, ALL_POVS, l.at(slot));
    append_pov(e, s, AVOID_NODE_POVS, l.at(slot));
}

// Typed from 006af500
/// POVs beside the start and the goal. For each end a `PathingLocation` is built on its
/// first (last) triangle's navmesh info (`006dd010`) and `006d4570` looks for a point within
/// the walker radius; when it finds one, two type-4 POVs are placed at the end point +/-
/// `unit(up x (end - found point))` x walker radius x 1.01.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the scales in floats.
pub fn side_povs(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    with_frame(e, 0x184, |e, l| {
        // Start.
        e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x3c)]);
        let triangles = e.mem.u32(s + TRIANGLES);
        let first = triangle_first(e, Ptr::new(triangles)).addr();
        let triangle = u32::from(e.mem.u16(first + 4));
        let first = triangle_first(e, Ptr::new(triangles)).addr();
        let navmesh = e.mem.u32(first);
        let info = e.call(NAVMESH_INFO, &args![navmesh]).u32();
        e.call(
            PATHING_LOCATION_CONSTRUCT,
            &args![l.at(0x8c), s + START, info, triangle],
        );
        let walker = request_radius(e, s) as f32;
        if e.call(FIND_POINT_NEAR, &args![l.at(0x8c), walker, l.at(0x3c)])
            .bool()
        {
            e.call(POINT_SUB, &args![s + START, l.at(0x98), l.at(0x30)]);
            e.call(POINT_UNIT_CROSS, &args![UP_AXIS, l.at(0xa4), l.at(0x98)]);
            side_pov(
                e,
                s,
                l,
                0xa8,
                s + START,
                l.at(0xa4),
                [0xe0, 0xec, 0xf8],
                true,
            );
            side_pov(
                e,
                s,
                l,
                0xac,
                s + START,
                l.at(0xa4),
                [0x10c, 0x118, 0x124],
                false,
            );
        }
        // Goal.
        e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x24)]);
        let triangles = e.mem.u32(s + TRIANGLES);
        let last = triangle_last(e, Ptr::new(triangles)).addr();
        let triangle = u32::from(e.mem.u16(last + 4));
        let last = triangle_last(e, Ptr::new(triangles)).addr();
        let navmesh = e.mem.u32(last);
        let info = e.call(NAVMESH_INFO, &args![navmesh]).u32();
        e.call(
            PATHING_LOCATION_CONSTRUCT,
            &args![l.at(0x64), s + GOAL, info, triangle],
        );
        let walker = request_radius(e, s) as f32;
        if e.call(FIND_POINT_NEAR, &args![l.at(0x64), walker, l.at(0x24)])
            .bool()
        {
            e.call(POINT_SUB, &args![s + GOAL, l.at(0xb8), l.at(0x18)]);
            e.call(POINT_UNIT_CROSS, &args![UP_AXIS, l.at(0xc4), l.at(0xb8)]);
            side_pov(
                e,
                s,
                l,
                0xc8,
                s + GOAL,
                l.at(0xc4),
                [0x138, 0x144, 0x150],
                true,
            );
            side_pov(
                e,
                s,
                l,
                0xcc,
                s + GOAL,
                l.at(0xc4),
                [0x164, 0x170, 0x17c],
                false,
            );
        }
        e.call(PATHING_LOCATION_DESTRUCT, &args![l.at(0x64)]);
        e.call(PATHING_LOCATION_DESTRUCT, &args![l.at(0x8c)]);
    });
}

/// The `PathSmootherPOV` set-up repeated in `006adcb0` after the center is written: radius =
/// distance(start, goal) x `factor` (a `double`), `iVertexIndex` = 0xffff, cost factor 100;
/// added to `allPOVs` and `AvoidNodePOVs`.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the product in a float.
fn finish_goal_pov(e: &mut Engine, s: u32, slot: u32, distance_slot: u32, factor: u32) {
    e.call(POINT_SUB, &args![s + START, distance_slot, s + GOAL]);
    let length = e.call(POINT_LENGTH, &args![distance_slot]).f64();
    let pov = e.mem.u32(slot);
    e.mem
        .set_f32(pov + POV_RADIUS, (length * f64_at(e, factor)) as f32);
    e.mem.set_u16(pov + POV_VERTEX, 0xffff);
    let cost = x87_quiet(f32::from_bits(e.mem.u32(HUNDRED)));
    e.mem.set_f32(pov + POV_COST, cost);
    append_pov(e, s, ALL_POVS, slot);
    append_pov(e, s, AVOID_NODE_POVS, slot);
}

// Typed from 006adcb0
/// Builds the points of view: the start POV (`006ae190`), the corridor's edge vertices and
/// corner POVs (`006ae370`), the goal POV (`006ae280`), avoid-node POVs (`006aefc0`,
/// `006af2b0`) and the end-point POVs (`006af500`). When the request's byte at +0xa2 is set,
/// three type-4 POVs (cost factor 100) are added to `allPOVs` and `AvoidNodePOVs`: one at
/// the middle of start and goal (radius 0.4 x their distance) and two beside the goal
/// (goal + 0.2 x (start - goal) +/- 0.2 x the perpendicular `up x (start - goal)`,
/// radius 0.25 x the distance).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the products in floats.
pub fn build_povs(e: &mut Engine, this: Ptr) {
    let s = this.addr();
    e.call(0x006a_e190, &args![this]);
    e.call(EDGE_VERTS, &args![this]);
    e.call(0x006a_e280, &args![this]);
    e.call(OBSTACLE_POVS, &args![this]);
    e.call(AVOID_POVS, &args![this]);
    e.call(SIDE_POVS, &args![this]);
    let request = e.mem.u32(s + REQUEST);
    if !e.call(REQUEST_BYTE_A2, &args![request]).bool() {
        return;
    }
    with_frame(e, 0xe8, |e, l| {
        // The middle POV.
        let pov = new_pov(e);
        e.mem.set_u32(l.at(0x24), pov);
        e.mem.set_u32(pov, 4);
        let half = pushed_float(e, HALF);
        e.call(POINT_ADD, &args![s + START, l.at(0x44), s + GOAL]);
        e.call(POINT_SCALE, &args![l.at(0x44), l.at(0x50), half]);
        copy3(e, pov + POV_CENTER, l.at(0x50));
        finish_goal_pov(e, s, l.at(0x24), l.at(0x5c), D_0_4);

        // Direction and its perpendicular.
        e.call(POINT_SUB, &args![s + START, l.at(0x30), s + GOAL]);
        e.call(POINT_CROSS, &args![UP_AXIS, l.at(0x20), l.at(0x30)]);

        // goal + 0.2 x direction + 0.2 x perpendicular.
        let pov = new_pov(e);
        e.mem.set_u32(l.at(0x10), pov);
        e.mem.set_u32(pov, 4);
        let fifth = pushed_float(e, FIFTH);
        e.call(POINT_SCALE, &args![l.at(0x20), l.at(0x88), fifth]);
        let fifth = pushed_float(e, FIFTH);
        e.call(POINT_SCALE, &args![l.at(0x30), l.at(0x70), fifth]);
        e.call(POINT_ADD, &args![s + GOAL, l.at(0x7c), l.at(0x70)]);
        e.call(POINT_ADD, &args![l.at(0x7c), l.at(0x94), l.at(0x88)]);
        copy3(e, pov + POV_CENTER, l.at(0x94));
        finish_goal_pov(e, s, l.at(0x10), l.at(0xa0), D_0_25);

        // goal + 0.2 x direction - 0.2 x perpendicular.
        let pov = new_pov(e);
        e.mem.set_u32(l.at(0x14), pov);
        e.mem.set_u32(pov, 4);
        let fifth = pushed_float(e, FIFTH);
        e.call(POINT_SCALE, &args![l.at(0x20), l.at(0xcc), fifth]);
        let fifth = pushed_float(e, FIFTH);
        e.call(POINT_SCALE, &args![l.at(0x30), l.at(0xb4), fifth]);
        e.call(POINT_ADD, &args![s + GOAL, l.at(0xc0), l.at(0xb4)]);
        e.call(POINT_SUB, &args![l.at(0xc0), l.at(0xd8), l.at(0xcc)]);
        copy3(e, pov + POV_CENTER, l.at(0xd8));
        finish_goal_pov(e, s, l.at(0x14), l.at(0xe4), D_0_25);
    });
}

/// `00697980` on the first (`006b3180`) or last (`006b31a0`) triangle of `triangles` for the
/// point at `s + point`: the point's z is replaced by the triangle height found within 180
/// above / 64 below.
fn snap_point_z(
    e: &mut Engine,
    s: u32,
    triangles: u32,
    element: fn(&mut Engine, Ptr) -> Ptr,
    point: u32,
    z_slot: u32,
) {
    let z = x87_quiet(e.mem.f32(s + point + 8));
    e.mem.set_f32(z_slot, z);
    let below = pushed_float(e, SEARCH_BELOW);
    let above = pushed_float(e, SEARCH_ABOVE);
    let first = element(e, Ptr::new(triangles)).addr();
    let triangle = u32::from(e.mem.u16(first + 4));
    let first = element(e, Ptr::new(triangles)).addr();
    let navmesh = e.mem.u32(first);
    e.call(
        NAVMESH_COMPUTE_TRIANGLE_Z,
        &args![navmesh, triangle, s + point, above, below, z_slot],
    );
    let z = x87_quiet(e.mem.f32(z_slot));
    e.mem.set_f32(s + point + 8, z);
}

/// The water test of `006ad770` for a point whose triangle element's cell is known to be
/// non-null: the element point's height (`006a6eb0`, +8) under the water height (`0045cbc0`)
/// + 50.
fn under_water(
    e: &mut Engine,
    triangles: u32,
    element: fn(&mut Engine, Ptr) -> Ptr,
    point: u32,
    out: u32,
) -> bool {
    let first = element(e, Ptr::new(triangles)).addr();
    let p = e.call(TRIANGLE_ELEMENT_POINT, &args![first, out]).u32();
    let first = element(e, Ptr::new(triangles)).addr();
    let navmesh = e.mem.u32(first);
    let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
    let tes = e.mem.u32(TES_SINGLETON);
    let water = f64::from(typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(e, Ptr::new(tes), Ptr::new(point), Ptr::new(cell))
    ));
    let limit = water + f64_at(e, D_50);
    f64::from(e.mem.f32(p + 8)) < limit
}

// Typed from 006ad770
/// The search's entry. Stores the request, corridor (`triangles`, `edges`), start and goal
/// points, solution and detailed path infos; decides whether both ends are under water (then
/// sets `bUnderWaterPath`) and otherwise snaps each end's z to its triangle; reserves the
/// arrays, builds the points of view (`006adcb0`), adds the start node (`006b32f0`, estimate
/// 0.75 x the distance) and runs the A* search (`006b3380`). When it fails, `006b1970` runs
/// and, with a `retry_target`, `006b2fc0` and (for a last node whose POV type is 0 or 1) its
/// edge record goes to `retry_target` (`006cf4c0`). Then the solution is written
/// (`006afcc0`), closed-door infos of the corridor's triangles with flag 0x1000 are added to
/// the solution (+0x30), and every POV is freed. Returns whether the search succeeded.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the products in floats.
#[allow(clippy::too_many_arguments)]
pub fn run(
    e: &mut Engine,
    this: Ptr,
    request: Ptr,
    triangles: Ptr,
    edges: Ptr,
    start: Ptr,
    goal: Ptr,
    solution: Ptr,
    retry_target: Ptr,
    detailed_infos: Ptr,
) -> bool {
    let s = this.addr();
    with_frame(e, 0x78, |e, l| {
        e.mem.set_u32(s + REQUEST, request.addr());
        copy3(e, s + START, start.addr());
        copy3(e, s + GOAL, goal.addr());
        e.mem.set_u32(s + TRIANGLES, triangles.addr());
        e.mem.set_u32(s + EDGES, edges.addr());
        e.mem.set_u32(s + SOLUTION, solution.addr());
        e.mem.set_u32(s + 0x210c, detailed_infos.addr());

        let first = triangle_first(e, Ptr::new(triangles.addr())).addr();
        let navmesh = e.mem.u32(first);
        let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
        let start_under = if cell != 0 {
            under_water(
                e,
                triangles.addr(),
                triangle_first,
                start.addr(),
                l.at(0x48),
            )
        } else {
            true
        };
        if !start_under {
            snap_point_z(e, s, triangles.addr(), triangle_first, START, l.at(0x14));
        }

        let mut goal_under = false;
        let field = e.call(REQUEST_FIELD_34, &args![request]).u32();
        if !e.call(BYTE_26_BIT_1, &args![field]).bool() {
            let last = triangle_last(e, Ptr::new(triangles.addr())).addr();
            let navmesh = e.mem.u32(last);
            let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
            if cell != 0 && under_water(e, triangles.addr(), triangle_last, goal.addr(), l.at(0x54))
            {
                goal_under = true;
            }
        }
        if !goal_under {
            snap_point_z(e, s, triangles.addr(), triangle_last, GOAL, l.at(0x18));
        }
        if start_under && goal_under {
            e.mem.set_u8(s + UNDER_WATER, 1);
        }

        let n = array_size(e, edges.addr());
        e.call(ARRAY_SET_RESERVED, &args![s + LEFT_POVS, n]);
        let n = array_size(e, edges.addr());
        e.call(ARRAY_SET_RESERVED, &args![s + RIGHT_POVS, n]);
        let n = array_size(e, edges.addr());
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_9790,
            crate::distant_terrain::tree_block::set_instance_capacity(
                e,
                Ptr::new(s + LEFT_VERTS),
                n
            )
        );
        let n = array_size(e, edges.addr());
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_9790,
            crate::distant_terrain::tree_block::set_instance_capacity(
                e,
                Ptr::new(s + RIGHT_VERTS),
                n
            )
        );
        let request_word = e.mem.u32(s + REQUEST);
        let reserve = if e.call(REQUEST_OBSTACLES, &args![request_word]).u32() != 0 {
            let request_word = e.mem.u32(s + REQUEST);
            let obstacles = e.call(REQUEST_OBSTACLES, &args![request_word]).u32();
            array_size(e, obstacles) << 1
        } else {
            0
        };
        e.call(ARRAY_SET_RESERVED, &args![s + AVOID_NODE_POVS, reserve]);
        let edge_count = array_size(e, edges.addr());
        let avoid = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, s + AVOID_NODE_POVS)
        );
        let all = avoid
            .wrapping_add(edge_count.wrapping_mul(2))
            .wrapping_add(2);
        e.call(ARRAY_SET_RESERVED, &args![s + ALL_POVS, all]);

        e.call(BUILD_POVS, &args![this]);

        // The start node's data: the start POV, direction 0 (the third word is left as the
        // stack had it).
        let start_pov = e.mem.u32(s + START_POV);
        e.mem.set_u32(l.at(0xc), start_pov);
        e.mem.set_u32(l.at(0x8), 0);
        e.call(POINT_SUB, &args![s + GOAL, l.at(0x60), s + START]);
        let length = e.call(POINT_LENGTH, &args![l.at(0x60)]).f64();
        let estimate = (length * f64_at(e, D_0_75)) as f32;
        let start_pov = e.mem.u32(s + START_POV);
        let key = e.call(SUM_OF_TWO, &args![s, start_pov, 0u32]).u32();
        e.call(ADD_START_NODE, &args![this, key, l.at(0xc), estimate]);
        e.call(ARRAY_CLEAR, &args![s + NODES, 0u32]);
        e.call(ARRAY_CLEAR, &args![s + LINKS, 0u32]);
        let found = e
            .call(RUN_ASTAR, &args![this, s + NODES, s + LINKS, 1u32])
            .bool();
        if !found {
            e.call(LINK_TO_GOAL, &args![this]);
            if !retry_target.is_null() {
                e.call(NARROW_EDGES, &args![this, retry_target]);
                let last = e.call(NODE_ARRAY_LAST, &args![s + NODES]).u32();
                let pov = e.mem.u32(last);
                let mut matches = e.mem.u32(pov) == 0;
                if !matches {
                    let last = e.call(NODE_ARRAY_LAST, &args![s + NODES]).u32();
                    let pov = e.mem.u32(last);
                    matches = e.mem.u32(pov) == 1;
                }
                if matches {
                    let last = e.call(NODE_ARRAY_LAST, &args![s + NODES]).u32();
                    let pov = e.mem.u32(last);
                    e.call(
                        RECORD_FROM_HANDLE,
                        &args![l.at(0x24), pov + POV_EDGE_HANDLE],
                    );
                    let w = e.mem.u32(l.at(0x24));
                    e.mem.set_u32(l.at(0x30), w);
                    let h = e.mem.u16(l.at(0x20));
                    e.mem.set_u16(l.at(0x2c), h);
                    let w = e.mem.u32(l.at(0x1c));
                    e.mem.set_u32(l.at(0x28), w);
                    e.call(ADD_RECORD, &args![retry_target, l.at(0x30)]);
                }
            }
        }
        e.call(WRITE_SOLUTION, &args![this, u8::from(!found)]);

        let mut i = 0u32;
        while i < array_size(e, triangles.addr()) {
            let element = typed_call!(
                FAMILY,
                0x006b_3160,
                super::search::entry_14(e, Ptr::new(triangles.addr()), i)
            );
            let triangle = e.call(TRIANGLE_ELEMENT_TRIANGLE, &args![element]).u32();
            if e.call(TRIANGLE_HAS_FLAG, &args![triangle, 0x1000u32])
                .bool()
            {
                let element = typed_call!(
                    FAMILY,
                    0x006b_3160,
                    super::search::entry_14(e, Ptr::new(triangles.addr()), i)
                );
                let index = u32::from(e.mem.u16(element + 4));
                let element = typed_call!(
                    FAMILY,
                    0x006b_3160,
                    super::search::entry_14(e, Ptr::new(triangles.addr()), i)
                );
                let navmesh = e.mem.u32(element);
                let info = e
                    .call(NAVMESH_CLOSED_DOOR_INFO, &args![navmesh, index])
                    .u32();
                let w = e.mem.u32(info);
                e.mem.set_u32(l.at(0x38), w);
                let solution = e.mem.u32(s + SOLUTION);
                e.call(ARRAY_APPEND_WORD, &args![solution + 0x30, l.at(0x38)]);
            }
            i += 1;
        }
        let mut i = 0u32;
        while i < array_size(e, s + ALL_POVS) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, s + ALL_POVS, i)
            );
            let pov = e.mem.u32(slot);
            e.call(DEALLOCATE, &args![pov]);
            i += 1;
        }
        found
    })
}

// ---- Batch 29a (continued): the solution writer and the segment walkers ----

/// Callees.
const WALK_SEGMENT: u32 = 0x006b_05f0;
const SEGMENT_POINT: u32 = 0x006b_a550;
const SEGMENT_INTERSECT: u32 = 0x006b_a100;
const LAST_NODE_FIELD: u32 = 0x0071_7e50;
const NODE_POINT: u32 = 0x005c_3420;
const PATHING_LOCATION_GET_CELL: u32 = 0x006d_d4f0;
const LOCATION_NEW_IN: u32 = 0x006d_cf20;
const FLOAT_ABS: u32 = 0x0040_8840;
const ANGLE_SUB: u32 = 0x0069_8620;
const ANGLE_FLOAT: u32 = 0x006a_0840;
const ANGLE_COS: u32 = 0x006a_04e0;
const ARC_RANGE: u32 = 0x006a_05e0;
const ARC_CONTAINS: u32 = 0x006a_0660;
const ANGLE_ADD: u32 = 0x006a_0e90;
const ANGLE_FROM_LOCATION: u32 = 0x006a_0e50;
const CIRCLE_OFFSET: u32 = 0x0069_e0c0;
const CIRCLE_NEW: u32 = 0x006a_04b0;
const ARC_CTOR: u32 = 0x006a_0870;
const TANGENTS: u32 = 0x006b_b570;
const PARENT: u32 = 0x006a_1b60;
const LINK_OF_NODE: u32 = 0x007d_6bb0;
const XY_LENGTH: u32 = 0x0059_5c80;

/// `AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>` (Xbox PDB), 0x68 bytes: `fCost` (+0),
/// `fHeuristic` (+4), `NodeData` (+8, 12 bytes), `ParentLink` (+0x14, 0x40 bytes),
/// `pParentAStarNode` (+0x54), `ppPrevNode` (+0x58), `pNextNode` (+0x5c), `iKey` (+0x60) and
/// `pNextNodeInBucket` (+0x64).
const NODE_COST: u32 = 0x00;
/// The node's cost word as a call: `006a7f50` (`thiscall(node)`, ST0).
const NODE_COST_AT: u32 = 0x006a_7f50;
const ARC_LENGTH: u32 = 0x006a_07a0;
const LOCATION_FROM_RECORD: u32 = 0x006a_0c10;
const LOCATION_COPY: u32 = 0x006c_f900;
const ARC_COPY: u32 = 0x006a_0620;
const NODE_AT: u32 = 0x006a_1440;
const ANGLE_COPY: u32 = 0x0069_85f0;
const TRIANGLE_AT: u32 = 0x0055_82f0;
const TRIANGLE_FLAG_40: u32 = 0x0069_3b70;
const TRIANGLE_FLAG_10: u32 = 0x0069_3b90;
const EDGE_INFO: u32 = 0x0068_f230;
const INI_SETTING: u32 = 0x0040_3e20;
const CROSSING: u32 = 0x006b_a240;
const SEGMENT_TOUCHES_CIRCLE: u32 = 0x006b_ab00;
const SEGMENT_CIRCLE: u32 = 0x006b_ac20;
const SEGMENT_DIRECTION: u32 = 0x0069_8580;
const SEGMENT_ANGLE: u32 = 0x0069_85c0;
const POINT_DISTANCE: u32 = 0x006b_9b10;
const ALLOW_INCOMPLETE: u32 = 0x006a_9560;
const REQUEST_BYTE_99: u32 = 0x0050_5c00;
const NODE_FIELD: u32 = 0x005d_8a70;
const ANGLE_OF: u32 = 0x004b_13c0;
const REQUEST_HEADING: u32 = 0x0050_7e10;
const WRAP_ANGLE: u32 = 0x004e_44f0;
const COS: u32 = 0x004e_4470;
const SIN: u32 = 0x004e_44b0;
const LENGTH_2D: u32 = 0x0058_9850;
const CLAMP: u32 = 0x0053_30e0;
const LENGTH_3D: u32 = 0x0045_7910;
const ROOT: u32 = 0x0040_19b0;
const NEGATE: u32 = 0x004a_0bd0;
const POINT_SUB_INTO: u32 = 0x0045_78c0;
const LINK_ARRAY_APPEND: u32 = 0x006b_3660;
/// The A* node scrap array's base destructor (`006b42a0`), called by address by `006b42c0` and
/// `006b42f0`.
const ASTAR_NODE_ARRAY_DTOR: u32 = 0x006b_42a0;
const TRY_CONNECTION: u32 = 0x006b_0f40;
const CHECK_SEGMENT: u32 = 0x006b_2060;
const TRIPLE_CHECK: u32 = 0x006b_25f0;
const WALK_ARC: u32 = 0x006b_1e50;
const AVOID_COST: u32 = 0x006b_2c00;
const SET_NODE_DATA: u32 = 0x006b_1df0;
const LAST_NODE: u32 = 0x006b_05a0;
const SET_NODE_POINT: u32 = 0x006b_0570;
const SIDE_DIRECTION: u32 = 0x006b_0a60;
const BYTE_AT_40: u32 = 0x006b_05d0;
const STEP_FACTOR: u32 = 0x0101_3ea4;

/// Constants read from the exe.
const THREE: u32 = 0x0101_7718;
const HALF_PI: u32 = 0x0101_ff38;
const MINUS_HALF_PI: u32 = 0x0101_6b78;
const MINUS_PI: u32 = 0x0106_b648;
const PI: u32 = 0x0102_b3c8;
const HALF_PI_D: u32 = 0x0106_4f50;
const TWO_PI: u32 = 0x0101_ff48;
const MAX_TURN: u32 = 0x0106_ba00;
const MIN_TURN: u32 = 0x0106_b9f8;
const HALF_RADIUS: u32 = 0x0101_1588;
const RISE_LIMIT: u32 = 0x0104_ed58;
const ABOVE_WATER: u32 = 0x0106_b9f0;
const D_0_001: u32 = 0x0101_6978;
const D_10: u32 = 0x0102_0758;
const D_4: u32 = 0x0101_db80;
const D_100: u32 = 0x0101_7a40;
const D_0_1: u32 = 0x0101_ffa0;
const D_0_9: u32 = 0x0106_b9e8;
const D_1024: u32 = 0x0101_ecb8;
const FLT_MAX: u32 = 0x0101_6970;
const NINE_TENTHS: u32 = 0x0101_77e8;
const PI_OVER_12: u32 = 0x0106_4f64;
const MINUS_PI_OVER_12: u32 = 0x0106_b3a8;
const SETTING_WALKER: u32 = 0x011d_6ef0;
const SETTING_AVOID: u32 = 0x011d_7084;

/// `00439180` with a float pushed through `FLD`/`FSTP`.
fn scale_assign(e: &mut Engine, point: u32, factor: f32) {
    e.call(POINT_SCALE_ASSIGN, &args![point, x87_quiet(factor)]);
}

/// `00408840(float)` (cdecl, ST0).
fn float_abs(e: &mut Engine, value: f32) -> f64 {
    e.call(FLOAT_ABS, &args![x87_quiet(value)]).f64()
}

/// The angle between two link angles (`00698620(this, out, other)`, then `006a0840` on
/// `out`, ST0 stored as a `double`).
fn angle_between(e: &mut Engine, this: u32, out: u32, other: u32) -> f64 {
    e.call(ANGLE_SUB, &args![this, out, other]);
    e.call(ANGLE_FLOAT, &args![out]).f64()
}

/// The POV radius of node `index` of `Nodes` (`006a1440`, `pPOV->fRadius`).
fn node_radius(e: &mut Engine, s: u32, index: u32) -> f32 {
    let node = e.call(NODE_AT, &args![s + NODES, index]).u32();
    let pov = e.mem.u32(node);
    e.mem.f32(pov + POV_RADIUS)
}

/// The water clamp of `006afcc0` for a link location: the water height at `link + point` in
/// the cell of the navmesh at `link + mesh`; a point not above it is raised to it.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the water height in a float.
fn clamp_to_water(e: &mut Engine, s: u32, index: u32, mesh: u32, point: u32) {
    let link = link_at(e, Ptr::new(s + LINKS), index).addr();
    let navmesh = e.mem.u32(link + mesh);
    let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
    let link = link_at(e, Ptr::new(s + LINKS), index).addr();
    let tes = e.mem.u32(TES_SINGLETON);
    let water = typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(
            e,
            Ptr::new(tes),
            Ptr::new(link + point),
            Ptr::new(cell)
        )
    );
    let link = link_at(e, Ptr::new(s + LINKS), index).addr();
    let z = f64::from(e.mem.f32(link + point + 8));
    if z <= f64::from(water) {
        let link = link_at(e, Ptr::new(s + LINKS), index).addr();
        e.mem.set_f32(link + point + 8, x87_quiet(water));
    }
}

/// The offset of a solution point in `006afcc0`: `offset` (from `006b0a60`) is scaled by
/// `radius_scale` (or, with `angle`, by `00408840(radius x angle)`), then by 3, and is cut
/// to `length` when it is longer.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the products in floats.
fn scale_offset(e: &mut Engine, offset: u32, radius: f32, angle: Option<f64>, length: f32) {
    match angle {
        Some(angle) => {
            let product = (f64::from(radius) * angle) as f32;
            let factor = float_abs(e, product) as f32;
            scale_assign(e, offset, factor);
        }
        None => scale_assign(e, offset, radius),
    }
    let three = e.mem.f32(THREE);
    scale_assign(e, offset, three);
    let squared = e.call(POINT_LENGTH_SQUARED, &args![offset]).f64();
    if f64::from(length) * f64::from(length) < squared {
        e.call(POINT_NORMALIZE, &args![offset]);
        scale_assign(e, offset, length);
    }
}

// Typed from 006afcc0
/// Writes the smoothed path into the solution. For every link of `Links` (exit location
/// +0x10, entry location +0x28): unless the turn into it is a small arc (radius x angle
/// under 50 and `006a0660` true on the angle range -pi/2..pi/2), the exit point is added
/// with an offset along the exit direction (`006b0a60`); on an under-water path the exit
/// (for later links) and entry points are raised to the water (the last entry only when the
/// solution's byte at +0x40 or `retry_failed` is set). The segment between the two is walked
/// across navmesh boundaries (`006b05f0`) and the entry point is added the same way. Offsets
/// are radius (x `00408840(radius x angle)` between links) x 3, cut to the segment's length.
/// At the end, when the request's byte at +0x99 is set and there are links, the solution's
/// last node gets a facing offset (`006b0570`) of the walker's xy length (`00589850` of the
/// last node's +0x2c point) in the request's heading (+0x8c), when that heading is within
/// pi/2 of the direction to the point.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the lengths in floats.
pub fn write_solution(e: &mut Engine, this: Ptr, retry_failed: u8) {
    let s = this.addr();
    with_frame(e, 0x124, |e, l| {
        let links = s + LINKS;
        let mut i = 0u32;
        while i < array_size(e, s + LINKS) {
            let exit = link_at(e, Ptr::new(links), i).addr() + 0x1c;
            let entry = link_at(e, Ptr::new(links), i).addr() + 0x34;
            e.call(POINT_SUB, &args![entry, l.at(0x58), exit]);
            let length = e.call(POINT_LENGTH, &args![l.at(0x58)]).f64() as f32;
            let mut add_exit = true;
            if i > 0 {
                let previous = link_at(e, Ptr::new(links), i - 1).addr() + 8;
                let link = link_at(e, Ptr::new(links), i).addr();
                e.call(ANGLE_SUB, &args![link, l.at(0x60), previous]);
                let half_pi = pushed_float(e, HALF_PI);
                let upper = e.call(ANGLE_COS, &args![l.at(0xf8), half_pi]).u32();
                let minus_half_pi = pushed_float(e, MINUS_HALF_PI);
                let lower = e.call(ANGLE_COS, &args![l.at(0x100), minus_half_pi]).u32();
                e.call(ARC_RANGE, &args![l.at(0x74), lower, upper, 0u32]);
                let angle = e.call(ANGLE_FLOAT, &args![l.at(0x60)]).f64();
                let radius = node_radius(e, s, i);
                if f64::from(radius) * angle < f64_at(e, D_50)
                    && e.call(ARC_CONTAINS, &args![l.at(0x74), l.at(0x60)]).bool()
                {
                    add_exit = false;
                }
                if e.mem.u8(s + UNDER_WATER) != 0 {
                    clamp_to_water(e, s, i, 0x10, 0x1c);
                }
            }
            if add_exit {
                let link = link_at(e, Ptr::new(links), i).addr();
                let navmesh = e.mem.u32(link + 0x10);
                let info = e.call(NAVMESH_INFO, &args![navmesh]).u32();
                let link = link_at(e, Ptr::new(links), i).addr();
                e.call(LOCATION_NEW_IN, &args![l.at(0xac), link + 0x1c, info]);
                let node = e.call(NODE_AT, &args![s + NODES, i]).u32();
                let direction = e.mem.u32(node + 4);
                let link = link_at(e, Ptr::new(links), i).addr();
                e.call(SIDE_DIRECTION, &args![this, l.at(0x84), link, direction]);
                if i > 0 {
                    let previous = link_at(e, Ptr::new(links), i - 1).addr() + 8;
                    let link = link_at(e, Ptr::new(links), i).addr();
                    let angle = angle_between(e, link, l.at(0xb4), previous);
                    let radius = node_radius(e, s, i);
                    scale_offset(e, l.at(0x84), radius, Some(angle), length);
                } else {
                    let radius = node_radius(e, s, i);
                    scale_offset(e, l.at(0x84), radius, None, length);
                }
                let solution = e.mem.u32(s + SOLUTION);
                e.call(SOLUTION_ADD, &args![solution, l.at(0xac), l.at(0x84)]);
                e.call(PATHING_LOCATION_DESTRUCT, &args![l.at(0xac)]);
            }
            if e.mem.u8(s + UNDER_WATER) != 0 {
                let mut clamp = i < array_size(e, s + LINKS).wrapping_sub(1);
                if !clamp {
                    let solution = e.mem.u32(s + SOLUTION);
                    clamp = e.call(BYTE_AT_40, &args![solution]).u32() != 0 || retry_failed != 0;
                }
                if clamp {
                    clamp_to_water(e, s, i, 0x28, 0x34);
                }
            }
            let link = link_at(e, Ptr::new(links), i).addr();
            let navmesh = e.mem.u32(link + 0x28);
            let info = e.call(NAVMESH_INFO, &args![navmesh]).u32();
            let link = link_at(e, Ptr::new(links), i).addr();
            e.call(LOCATION_NEW_IN, &args![l.at(0x48), link + 0x34, info]);
            let node = e.call(NODE_AT, &args![s + NODES, i + 1]).u32();
            let direction = e.mem.u32(node + 4);
            let link = link_at(e, Ptr::new(links), i).addr();
            e.call(
                SIDE_DIRECTION,
                &args![this, l.at(0x1c), link + 8, direction],
            );
            let to = link_at(e, Ptr::new(links), i).addr() + 0x34;
            let from = link_at(e, Ptr::new(links), i).addr() + 0x1c;
            let link = link_at(e, Ptr::new(links), i).addr();
            let triangle = e.mem.u16(link + 0x14);
            let link = link_at(e, Ptr::new(links), i).addr();
            let navmesh = e.mem.u32(link + 0x10);
            e.call(WALK_SEGMENT, &args![this, navmesh, triangle, from, to]);
            if i < array_size(e, s + LINKS).wrapping_sub(1) {
                let this_entry = link_at(e, Ptr::new(links), i).addr() + 8;
                let next = link_at(e, Ptr::new(links), i + 1).addr();
                let angle = angle_between(e, next, l.at(0xc4), this_entry);
                let radius = node_radius(e, s, i + 1);
                scale_offset(e, l.at(0x1c), radius, Some(angle), length);
            } else {
                let radius = node_radius(e, s, i + 1);
                scale_offset(e, l.at(0x1c), radius, None, length);
            }
            let solution = e.mem.u32(s + SOLUTION);
            e.call(SOLUTION_ADD, &args![solution, l.at(0x48), l.at(0x1c)]);
            e.call(PATHING_LOCATION_DESTRUCT, &args![l.at(0x48)]);
            i += 1;
        }

        let request = e.mem.u32(s + REQUEST);
        if !e.call(REQUEST_BYTE_99, &args![request]).bool() {
            return;
        }
        if e.call(ARRAY_IS_EMPTY, &args![s + LINKS]).bool() {
            return;
        }
        let solution = e.mem.u32(s + SOLUTION);
        let node = e.call(LAST_NODE, &args![solution]).u32();
        let point = e.call(NODE_FIELD, &args![node]).u32();
        copy3(e, l.at(0xd8), point);
        let heading_to = e.call(ANGLE_OF, &args![l.at(0xd8)]).f64() as f32;
        let request = e.mem.u32(s + REQUEST);
        let heading = e.call(REQUEST_HEADING, &args![request]).f64() as f32;
        let difference = (f64::from(heading) - f64::from(heading_to)) as f32;
        e.mem.set_f32(l.at(0xdc), difference);
        let minus_pi = pushed_float(e, MINUS_PI);
        let pi = pushed_float(e, PI);
        e.call(WRAP_ANGLE, &args![l.at(0xdc), minus_pi, pi]);
        let difference = e.mem.f32(l.at(0xdc));
        let size_of_difference = float_abs(e, difference);
        if !less(size_of_difference, f64_at(e, HALF_PI_D)) {
            return;
        }
        let reach = e.call(LENGTH_2D, &args![l.at(0xd8)]).f64() as f32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0xec)));
        let cos = e.call(COS, &args![x87_quiet(heading)]).f64();
        e.mem.set_f32(l.at(0xec), (cos * f64::from(reach)) as f32);
        let sin = e.call(SIN, &args![x87_quiet(heading)]).f64();
        e.mem.set_f32(l.at(0xe8), (sin * f64::from(reach)) as f32);
        e.mem.set_f32(l.at(0xe4), 0.0);
        let solution = e.mem.u32(s + SOLUTION);
        let node = e.call(LAST_NODE, &args![solution]).u32();
        e.call(SET_NODE_POINT, &args![node, l.at(0xec)]);
    });
}

/// The crossing point step of `006b05f0` (frame of `006b05f0`).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the water height in a float.
fn add_crossing(e: &mut Engine, s: u32, l: Frame) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0xbc)));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0xb0)));
    let edge_word = e.mem.u32(l.at(0x54));
    let tri = u32::from(e.mem.u16(l.at(0x58)));
    let mesh = e.mem.u32(l.at(0x5c));
    e.call(
        NAVMESH_EDGE_ENDS,
        &args![mesh, tri, edge_word, l.at(0xbc), l.at(0xb0)],
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0xa4)));
    let crossing = l.at(0xa4);
    if !e
        .call(
            SEGMENT_INTERSECT,
            &args![l.at(0xbc), l.at(0xb0), l.at(0x3c), l.at(0x30), crossing],
        )
        .bool()
    {
        return;
    }
    let limit = f64_at(e, D_1024);
    let d = e
        .call(POINT_SUB, &args![crossing, l.at(0x130), l.at(0x3c)])
        .u32();
    if !less(limit, e.call(POINT_LENGTH_SQUARED, &args![d]).f64()) {
        return;
    }
    let d = e
        .call(POINT_SUB, &args![crossing, l.at(0x13c), l.at(0x30)])
        .u32();
    if !less(limit, e.call(POINT_LENGTH_SQUARED, &args![d]).f64()) {
        return;
    }
    let solution = e.mem.u32(s + SOLUTION);
    if e.call(LAST_NODE, &args![solution]).u32() == 0 {
        return;
    }
    let node = e.call(LAST_NODE, &args![solution]).u32();
    let field = e.call(LAST_NODE_FIELD, &args![node]).u32();
    let point = e.call(NODE_POINT, &args![field, l.at(0x148)]).u32();
    let d = e
        .call(POINT_SUB, &args![crossing, l.at(0x154), point])
        .u32();
    if !less(limit, e.call(POINT_LENGTH_SQUARED, &args![d]).f64()) {
        return;
    }
    if e.mem.u8(s + UNDER_WATER) != 0 {
        let node = e.call(LAST_NODE, &args![solution]).u32();
        let field = e.call(LAST_NODE_FIELD, &args![node]).u32();
        let cell = e.call(PATHING_LOCATION_GET_CELL, &args![field]).u32();
        let tes = e.mem.u32(TES_SINGLETON);
        let water = typed_call!(
            game_update::FAMILY,
            0x0045_cbc0,
            game_update::tes_settings::water_height(
                e,
                Ptr::new(tes),
                Ptr::new(crossing),
                Ptr::new(cell)
            )
        );
        let z = f64::from(e.mem.f32(crossing + 8));
        if z <= f64::from(water) {
            e.mem.set_f32(crossing + 8, x87_quiet(water));
        }
    }
    let tri = u32::from(e.mem.u16(l.at(0x58)));
    let mesh = e.mem.u32(l.at(0x5c));
    let info = e.call(NAVMESH_INFO, &args![mesh]).u32();
    e.call(
        PATHING_LOCATION_CONSTRUCT,
        &args![l.at(0xf0), crossing, info, tri],
    );
    let walker = request_radius(e, s) as f32;
    e.call(POINT_SCALE, &args![l.at(0x48), l.at(0xc8), walker]);
    let solution = e.mem.u32(s + SOLUTION);
    e.call(SOLUTION_ADD, &args![solution, l.at(0xf0), l.at(0xc8)]);
    e.call(PATHING_LOCATION_DESTRUCT, &args![l.at(0xf0)]);
}

// Typed from 006b05f0
/// Walks the segment `from`-`to` from triangle `triangle` of `navmesh` across triangle
/// edges (at most 1000 steps, `00698320` gives the exit edge, `NavMesh::GetMatchingEdge` the
/// next triangle). Crossing into another navmesh, the walk point moves to the shared edge
/// (`006ba550`) plus 0.01 x (edge middle - point). Where the two triangles' vectors
/// (`006971e0`) have a dot product under 0.9, the crossing point of the segment and the edge
/// (`006ba100`) - when it is more than 32 units (squared length 1024) from `from`, `to` and
/// the solution's last node point - is added to the solution (`0069f920`) with the walker
/// radius x the unit direction, raised to the water on an under-water path.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the scales in floats.
pub fn walk_segment(e: &mut Engine, this: Ptr, navmesh: u32, triangle: u16, from: Ptr, to: Ptr) {
    let s = this.addr();
    with_frame(e, 0x158, |e, l| {
        copy3(e, l.at(0x3c), from.addr());
        copy3(e, l.at(0x30), to.addr());
        e.call(POINT_SUB, &args![l.at(0x30), l.at(0x48), l.at(0x3c)]);
        e.call(POINT_NORMALIZE, &args![l.at(0x48)]);
        copy3(e, l.at(0x24), l.at(0x3c));
        e.call(
            EDGE_HANDLE_SET,
            &args![l.at(0x18), navmesh, u32::from(triangle), 0xffff_ffffu32],
        );
        let current = l.at(0x18);
        let mut steps = 0i32;
        while steps < 1000 {
            steps += 1;
            let mesh = e.mem.u32(current);
            let tri = u32::from(e.mem.u16(current + 4));
            let edge_word = e.mem.u32(current + 8);
            let exit = e
                .call(
                    NAVMESH_EXIT_EDGE,
                    &args![mesh, tri, edge_word, l.at(0x24), l.at(0x30)],
                )
                .u32();
            if exit == 0xffff_ffff {
                break;
            }
            let tri = u32::from(e.mem.u16(current + 4));
            let mesh = e.mem.u32(current);
            e.call(EDGE_HANDLE_SET, &args![l.at(0x5c), mesh, tri, exit]);
            e.call(EDGE_HANDLE_CONSTRUCT, &args![l.at(0x6c)]);
            let mesh = e.mem.u32(l.at(0x5c));
            let matched = e
                .call(
                    NAVMESH_GET_MATCHING_EDGE_HANDLE,
                    &args![mesh, l.at(0x5c), l.at(0x6c)],
                )
                .bool();
            if !matched {
                break;
            }
            if e.mem.u32(current) != e.mem.u32(l.at(0x6c)) {
                // Into another navmesh: move the walk point onto the edge.
                let edge_word = e.mem.u32(l.at(0x64));
                let tri = u32::from(e.mem.u16(l.at(0x68)));
                let mesh = e.mem.u32(l.at(0x6c));
                e.call(
                    NAVMESH_GET_EDGE_VERTICES,
                    &args![mesh, l.at(0x98), tri, edge_word],
                );
                let half = pushed_float(e, HALF);
                let a = e.mem.u32(l.at(0x98));
                let b = e.mem.u32(l.at(0x94));
                let sum = e.call(POINT_ADD, &args![a, l.at(0x100), b]).u32();
                e.call(POINT_SCALE, &args![sum, l.at(0x90), half]);
                let a = e.mem.u32(l.at(0x98));
                let b = e.mem.u32(l.at(0x94));
                let on_edge = e
                    .call(
                        SEGMENT_POINT,
                        &args![l.at(0x10c), a, b, l.at(0x3c), l.at(0x30)],
                    )
                    .u32();
                copy3(e, l.at(0x24), on_edge);
                let step = pushed_float(e, STEP_FACTOR);
                let towards = e
                    .call(POINT_SUB, &args![l.at(0x90), l.at(0x118), l.at(0x24)])
                    .u32();
                let towards = e
                    .call(POINT_SCALE, &args![towards, l.at(0x124), step])
                    .u32();
                e.call(POINT_ADD_ASSIGN, &args![l.at(0x24), towards]);
            }
            let tri = u32::from(e.mem.u16(l.at(0x58)));
            let mesh = e.mem.u32(l.at(0x5c));
            e.call(NAVMESH_TRIANGLE_VECTOR, &args![mesh, l.at(0x78), tri]);
            let tri = u32::from(e.mem.u16(l.at(0x68)));
            let mesh = e.mem.u32(l.at(0x6c));
            e.call(NAVMESH_TRIANGLE_VECTOR, &args![mesh, l.at(0x84), tri]);
            let dot = f64::from(typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, l.at(0x78), l.at(0x84))
            ));
            if dot < f64_at(e, D_0_9) {
                add_crossing(e, s, l);
            }
            e.call(EDGE_HANDLE_COPY, &args![current, l.at(0x6c)]);
        }
    });
}

// ---- Batch 29a (continued): the connection search ----

/// One connection loop of `GetNodeConnections`: `006b0f40` for the POVs of the array at
/// `s + array` from `start` up to its size (read once); with `limit`, the loop stops at the
/// fourth failure.
fn connect_range(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    connections: Ptr,
    array: u32,
    start: u32,
    limit: bool,
) {
    let s = this.addr();
    let count = array_size(e, s + array);
    let mut failures = 0;
    let mut i = start;
    while i < count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, s + array, i)
        );
        let pov = e.mem.u32(slot);
        let ok = e
            .call(TRY_CONNECTION, &args![this, node, pov, connections])
            .bool();
        if limit && !ok {
            failures += 1;
            if failures == 4 {
                break;
            }
        }
        i += 1;
    }
}

// Typed from 006b0ad0
/// `PathSmootherPOVSearch::GetNodeConnections` (Xbox PDB): the A* node's successors, added to
/// `connections` by `006b0f40`. The goal POV is tried first. From a left corner (type 0) the
/// later left corners (`iThisSideIndex + 1` on) and the right ones from `iOtherSideIndex`
/// on are tried, each run stopping at its fourth failure; from a right corner (type 1) the
/// same with the sides swapped; from the start (type 2) all right then all left corners, with
/// the same limit; from any other POV all right and left corners. Every avoid-node POV is
/// tried last. Returns true.
pub fn get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, connections: Ptr) -> bool {
    let s = this.addr();
    let data = e.call(NODE_DATA, &args![node]).u32();
    let goal = e.mem.u32(s + GOAL_POV);
    e.call(TRY_CONNECTION, &args![this, node, goal, connections]);
    let pov = e.mem.u32(data);
    match e.mem.u32(pov) {
        0 => {
            let from = e.mem.u32(pov + POV_THIS_SIDE).wrapping_add(1);
            connect_range(e, this, node, connections, LEFT_POVS, from, true);
            let pov = e.mem.u32(data);
            let from = e.mem.u32(pov + POV_OTHER_SIDE);
            connect_range(e, this, node, connections, RIGHT_POVS, from, true);
        }
        1 => {
            let from = e.mem.u32(pov + POV_THIS_SIDE).wrapping_add(1);
            connect_range(e, this, node, connections, RIGHT_POVS, from, true);
            let pov = e.mem.u32(data);
            let from = e.mem.u32(pov + POV_OTHER_SIDE);
            connect_range(e, this, node, connections, LEFT_POVS, from, true);
        }
        2 => {
            connect_range(e, this, node, connections, RIGHT_POVS, 0, true);
            connect_range(e, this, node, connections, LEFT_POVS, 0, true);
        }
        _ => {
            connect_range(e, this, node, connections, RIGHT_POVS, 0, false);
            connect_range(e, this, node, connections, LEFT_POVS, 0, false);
        }
    }
    connect_range(e, this, node, connections, AVOID_NODE_POVS, 0, false);
    true
}

/// A copy of the 0x14-byte arc record at `arc` made with its copy constructor `006a0620` (the
/// game builds it in the argument area of a by-value parameter); `f` gets the copy's address.
fn with_arc_copy<R>(e: &mut Engine, arc: u32, f: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(0x14, |e, copy| {
        e.call(ARC_COPY, &args![copy, arc]);
        f(e, copy)
    })
}

/// Calls `addr`, a function that takes the arc record by value, with the five words at
/// `arc` in its argument area.
fn call_with_arc(e: &mut Engine, addr: u32, words: &[u32]) -> Ret {
    let arc = words[3];
    let w = [
        e.mem.u32(arc),
        e.mem.u32(arc + 4),
        e.mem.u32(arc + 8),
        e.mem.u32(arc + 0xc),
        e.mem.u32(arc + 0x10),
    ];
    let mut args = vec![words[0], words[1], words[2], w[0], w[1], w[2], w[3], w[4]];
    args.extend_from_slice(&words[4..]);
    e.call(addr, &args)
}

/// The tangent table entry `k` of `006b0f40`'s frame: its direction word
/// (`[EBP - 0x54 + k * 0x14]`) and angles.
fn tangent(l: Frame, k: u32) -> (u32, u32, u32) {
    let base = l.at(0x54) + k * 0x14;
    (base, base + 4, base + 0xc)
}

/// `006b0f40` from the start node inside the target circle: the two ways are the tangent
/// points of the start's position on the target circle (both the flattened direction when
/// the start is within half the radius).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the root in a float.
fn start_inside_target(e: &mut Engine, l: Frame, target: u32) {
    // JIP’s AI Z fix skips the store that flattens the direction.
    let keep_height = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x006b_10a3, &[l.at(0x80)]).is_some();
    if !keep_height {
        e.mem.set_f32(l.at(0x78), 0.0);
    }
    let length = e.call(LENGTH_3D, &args![l.at(0x80)]).f64() as f32;
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x8c)));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x98)));
    let r = e.mem.f32(target + POV_RADIUS);
    if f64::from(length) < f64::from(r) * e.mem.f64(HALF_RADIUS) {
        copy3(e, l.at(0x8c), l.at(0x80));
        copy3(e, l.at(0x98), l.at(0x80));
    } else {
        let r = f64::from(e.mem.f32(target + POV_RADIUS));
        let rest = (r * r - f64::from(length) * f64::from(length)) as f32;
        let root = e.call(ROOT, &args![x87_quiet(rest)]).f64() as f32;
        let x = x87_quiet_bits(e.mem.u32(l.at(0x80)));
        let minus_y = x87_quiet_bits(e.mem.u32(l.at(0x7c))) ^ 0x8000_0000;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, l.at(0xac), minus_y, x, 0.0f32)
        );
        scale_assign(e, l.at(0xac), root);
        let along = e
            .call(
                POINT_SCALE,
                &args![l.at(0x80), l.at(0x154), x87_quiet(length)],
            )
            .u32();
        let p = e
            .call(POINT_ADD, &args![along, l.at(0x160), l.at(0xac)])
            .u32();
        copy3(e, l.at(0x8c), p);
        e.call(POINT_NORMALIZE, &args![l.at(0x8c)]);
        let along = e
            .call(
                POINT_SCALE,
                &args![l.at(0x80), l.at(0x16c), x87_quiet(length)],
            )
            .u32();
        let p = e
            .call(POINT_SUB, &args![along, l.at(0x178), l.at(0xac)])
            .u32();
        copy3(e, l.at(0x98), p);
        e.call(POINT_NORMALIZE, &args![l.at(0x98)]);
    }
    e.mem.set_u32(l.at(0x58), 2);
    e.mem.set_u32(l.at(0x54), 0);
    let quiet = |e: &Engine, a: u32| x87_quiet_bits(e.mem.u32(a));
    let (x, y) = (quiet(e, l.at(0x8c)), quiet(e, l.at(0x88)));
    e.mem.set_u32(l.at(0x50), x);
    e.mem.set_u32(l.at(0x4c), y);
    let (x, y) = (quiet(e, l.at(0x8c)), quiet(e, l.at(0x88)));
    e.mem.set_u32(l.at(0x48), x);
    e.mem.set_u32(l.at(0x44), y);
    e.mem.set_u32(l.at(0x40), 1);
    let (x, y) = (quiet(e, l.at(0x98)), quiet(e, l.at(0x94)));
    e.mem.set_u32(l.at(0x3c), x);
    e.mem.set_u32(l.at(0x38), y);
    let (x, y) = (quiet(e, l.at(0x98)), quiet(e, l.at(0x94)));
    e.mem.set_u32(l.at(0x34), x);
    e.mem.set_u32(l.at(0x30), y);
}

/// The result of one way of `006b0f40`.
enum Way {
    /// A check failed: counted against the ways tried.
    Failed,
    /// Left without counting (an avoid-node block, or a worse cost).
    Skipped,
    /// The node was opened or improved.
    Done,
}

/// One way `k` of `006b0f40` (its frame `l`), from the arc check on.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the costs in floats.
#[allow(clippy::too_many_arguments)]
fn try_way(
    e: &mut Engine,
    this: Ptr,
    l: Frame,
    node: Ptr,
    data: u32,
    link: u32,
    target: u32,
    k: u32,
    connections: Ptr,
    added: &mut i32,
) -> Way {
    let s = this.addr();
    let (dir_slot, exit_angle, entry_angle) = tangent(l, k);
    let direction = e.mem.u32(data + 4);
    e.call(
        ARC_RANGE,
        &args![l.at(0x138), link + 8, exit_angle, direction],
    );
    e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x120)]);
    if e.call(PARENT, &args![node]).u32() == 0 {
        let triangles = e.mem.u32(s + TRIANGLES);
        let first = triangle_first(e, Ptr::new(triangles)).addr();
        let navmesh = e.mem.u32(first);
        e.mem.set_u32(l.at(0x120), navmesh);
        let triangles = e.mem.u32(s + TRIANGLES);
        let first = triangle_first(e, Ptr::new(triangles)).addr();
        let triangle = e.mem.u16(first + 4);
        e.mem.set_u16(l.at(0x11c), triangle);
        e.mem.set_u32(l.at(0x118), 0xffff_ffff);
        copy3(e, l.at(0x114), s + START);
    } else {
        e.call(LOCATION_COPY, &args![l.at(0x120), link + 0x28]);
    }
    *added += 1;
    e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0xfc)]);
    if e.call(PARENT, &args![node]).u32() == 0 {
        e.call(LOCATION_COPY, &args![l.at(0xfc), l.at(0x120)]);
    } else {
        e.mem.set_u32(l.at(0x118), 0xffff_ffff);
        let ok = with_arc_copy(e, l.at(0x138), |e, arc| {
            call_with_arc(
                e,
                WALK_ARC,
                &[this.addr(), l.at(0x120), l.at(0x24), arc.addr(), l.at(0xfc)],
            )
            .bool()
        });
        if !ok {
            return Way::Failed;
        }
        let d = e
            .call(POINT_SUB, &args![l.at(0xf0), l.at(0x188), l.at(0x24)])
            .u32();
        let dz = e.mem.f32(d + 8);
        if float_abs(e, dz) >= e.mem.f64(RISE_LIMIT) {
            return Way::Failed;
        }
    }
    // The point on the target circle and the straight segment to it.
    e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0xd8)]);
    let r = x87_quiet(e.mem.f32(l.at(0x5c)));
    let offset = e
        .call(CIRCLE_OFFSET, &args![entry_angle, l.at(0x194), r])
        .u32();
    e.call(POINT_ADD, &args![l.at(0x68), l.at(0x108), offset]);
    e.mem.set_u32(l.at(0xf4), 0xffff_ffff);
    e.mem.set_f32(l.at(0xb8), 0.0);
    let to_goal = u8::from(e.mem.u32(target) == 3);
    let pov = e.mem.u32(data);
    let from_start = u8::from(e.mem.u32(pov) == 2);
    if !e
        .call(
            TRIPLE_CHECK,
            &args![
                this,
                l.at(0xfc),
                l.at(0x108),
                l.at(0xd8),
                from_start,
                to_goal,
                l.at(0xb8)
            ],
        )
        .bool()
    {
        return Way::Failed;
    }
    if e.call(PARENT, &args![node]).u32() != 0 {
        e.mem.set_u32(l.at(0x118), 0xffff_ffff);
        if e.mem.u8(s + UNDER_WATER) == 0 {
            let ok = with_arc_copy(e, l.at(0x138), |e, arc| {
                call_with_arc(
                    e,
                    WALK_ARC_FITS,
                    &[this.addr(), l.at(0x120), l.at(0x24), arc.addr()],
                )
                .bool()
            });
            if !ok {
                return Way::Failed;
            }
        }
    }
    // The reached triangle's height against the target's center.
    copy3(e, l.at(0xe4), l.at(0xcc));
    let flt_max = pushed_float(e, FLT_MAX);
    let triangle = u32::from(e.mem.u16(l.at(0xd4)));
    let navmesh = e.mem.u32(l.at(0xd8));
    e.call(
        NAVMESH_COMPUTE_TRIANGLE_Z,
        &args![navmesh, triangle, l.at(0xcc), flt_max, flt_max, l.at(0xdc)],
    );
    let rise = (f64::from(e.mem.f32(l.at(0xdc))) - f64::from(e.mem.f32(l.at(0x60)))) as f32;
    let navmesh = e.mem.u32(l.at(0xd8));
    let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
    let tes = e.mem.u32(TES_SINGLETON);
    let water = f64::from(typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(
            e,
            Ptr::new(tes),
            Ptr::new(l.at(0xcc)),
            Ptr::new(cell)
        )
    ));
    let z = f64::from(e.mem.f32(l.at(0xc4)));
    let rise = f64::from(rise);
    if !less(z, water) && !less(e.mem.f64(ABOVE_WATER), rise) {
        return Way::Failed;
    }
    if !less(rise, e.mem.f64(RISE_LIMIT)) {
        return Way::Failed;
    }
    e.mem.set_f32(l.at(0xb4), 0.0);
    if e.mem.u8(s + UNDER_WATER) == 0 {
        let pov = e.mem.u32(data);
        if !e
            .call(
                AVOID_COST,
                &args![this, pov, target, l.at(0xf0), l.at(0xcc), l.at(0xb4)],
            )
            .bool()
        {
            return Way::Skipped;
        }
    }
    let share = (f64::from(e.mem.f32(l.at(0xb8))) * f64_at(e, D_0_9)) as f32;
    e.mem.set_f32(l.at(0xb8), share);
    e.call(CLAMP, &args![l.at(0xb8), 0.0f32, 1.0f32]);
    let mut cost = e.call(NODE_COST_AT, &args![node]).f64() as f32;
    let share = f64::from(e.mem.f32(l.at(0xb8)));
    let factor = f64::from(e.mem.f32(target + POV_COST));
    if e.call(PARENT, &args![node]).u32() != 0 {
        let pov = e.mem.u32(data);
        let radius = x87_quiet(e.mem.f32(pov + POV_RADIUS));
        let arc = e.call(ARC_LENGTH, &args![l.at(0x138), radius]).f64();
        cost = (arc * factor * (1.0 - share) + f64::from(cost)) as f32;
    }
    let segment = f64::from(e.mem.f32(l.at(0xb4)));
    cost = (segment * factor * (1.0 - share) + f64::from(cost)) as f32;
    let way = e.mem.u32(dir_slot);
    let key = e.call(SUM_OF_TWO, &args![s, target, way]).u32();
    // The translation plain-calls `fn_006b3420` here, so a plain Rust call too.
    let opened = find_or_add_node(e, this, key, cost, Ptr::new(l.at(0xbc)));
    match opened {
        0 => {
            let reached = e.mem.u32(l.at(0xbc));
            let way = e.mem.u32(dir_slot);
            e.call(SET_NODE_DATA, &args![this, reached, target, way]);
        }
        1 => {}
        _ => return Way::Skipped,
    }
    let reached = e.mem.u32(l.at(0xbc));
    e.call(LOCATION_COPY, &args![reached + 0x24, l.at(0xfc)]);
    e.call(LOCATION_COPY, &args![reached + 0x3c, l.at(0xd8)]);
    e.call(ANGLE_COPY, &args![reached + 0x14, exit_angle]);
    e.call(ANGLE_COPY, &args![reached + 0x1c, entry_angle]);
    e.call(ARRAY_APPEND_WORD, &args![connections, l.at(0xbc)]);
    Way::Done
}

/// `006b23d0`, called by address.
const WALK_ARC_FITS: u32 = 0x006b_23d0;

// Typed from 006b0f40
/// Tries the connection from A* node `node` to POV `target` and adds the reached nodes to
/// `connections`. Nothing is tried (true) for the node's own POV or its parent's, or, off an
/// under-water path, a step steeper than 1.2 (z^2 over 1.44 x the xy length^2). The common
/// tangents of the two circles (`006bb570`, the node's direction) give up to two ways; from
/// the start node inside the target circle the two ways are the tangent points of the
/// start's position instead. Each way that leaves on the target's side (a corner is passed
/// on its own side) and, from a corner node, turns at most 200 degrees on the arc, is
/// checked: the arc on the node's circle (`006b1e50`, its end within 180 in z, `006b23d0`
/// off water paths), the straight segment (`TripleCheckSegmentAgainstNavMesh`), the reached
/// triangle height (within -64..180 of the target's center unless above water) and the avoid
/// nodes (`006b2c00`). The cost is the node's (`006a7f50`) + (1 - 0.9 x preferred share) x
/// target cost factor x (arc length + segment cost); the node is opened or improved
/// (`006b3420`, `006b1df0`) and its parent link written. Returns false when every way tried
/// failed.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the angles and costs in floats.
pub fn try_connection(e: &mut Engine, this: Ptr, node: Ptr, target: Ptr, connections: Ptr) -> bool {
    let s = this.addr();
    let target = target.addr();
    with_frame(e, 0x1a8, |e, l| {
        let data = e.call(NODE_DATA, &args![node]).u32();
        let link = e.call(LINK_OF_NODE, &args![node]).u32();
        if target == e.mem.u32(data) {
            return true;
        }
        if e.call(PARENT, &args![node]).u32() != 0 {
            let parent = e.call(PARENT, &args![node]).u32();
            let parent_data = e.call(NODE_DATA, &args![parent]).u32();
            if target == e.mem.u32(parent_data) {
                return true;
            }
        }
        let pov = e.mem.u32(data);
        e.call(
            POINT_SUB,
            &args![target + POV_CENTER, l.at(0x14), pov + POV_CENTER],
        );
        let xy = e.call(XY_LENGTH, &args![l.at(0x14)]).f64() as f32;
        let z = f64::from(e.mem.f32(l.at(0xc)));
        let zz = (z * z) as f32;
        if e.mem.u8(s + UNDER_WATER) == 0 {
            let limit = f64::from(xy) * f64_at(e, D_1_2) * f64_at(e, D_1_2);
            if f64::from(zz) > limit {
                return true;
            }
        }
        let pov = e.mem.u32(data);
        let radius = x87_quiet(e.mem.f32(pov + POV_RADIUS));
        e.call(CIRCLE_NEW, &args![l.at(0x24), pov + POV_CENTER, radius]);
        let target_radius = x87_quiet(e.mem.f32(target + POV_RADIUS));
        e.call(
            CIRCLE_NEW,
            &args![l.at(0x68), target + POV_CENTER, target_radius],
        );
        e.call(ARC_CTOR, &args![l.at(0x58)]);
        let direction = e.mem.u32(data + 4);
        let mut count = e
            .call(
                TANGENTS,
                &args![l.at(0x24), l.at(0x68), direction, l.at(0x58)],
            )
            .u32();
        if e.call(PARENT, &args![node]).u32() == 0 {
            let pov = e.mem.u32(data);
            e.call(
                POINT_SUB,
                &args![pov + POV_CENTER, l.at(0x80), target + POV_CENTER],
            );
            let squared = e.call(POINT_LENGTH_SQUARED, &args![l.at(0x80)]).f64();
            let r = f64::from(e.mem.f32(target + POV_RADIUS));
            if r * r > squared {
                start_inside_target(e, l, target);
                count = 2;
            }
        }
        if count == 0 {
            return true;
        }
        let mut added = 0i32;
        let mut failed = 0i32;
        let mut k = 0i32;
        while k < count as i32 {
            let ku = k as u32;
            k += 1;
            let (dir_slot, exit_angle, _) = tangent(l, ku);
            let way = e.mem.u32(dir_slot);
            let target_type = e.mem.u32(target);
            if (target_type == 0 && way == 1) || (target_type == 1 && way == 0) {
                continue;
            }
            let parent = e.call(PARENT, &args![node]).u32();
            let mut from_corner = false;
            if parent != 0 {
                let parent = e.call(PARENT, &args![node]).u32();
                let parent_pov = e.mem.u32(parent + 8);
                from_corner = e.mem.u32(parent_pov) == 0;
                if !from_corner {
                    let parent = e.call(PARENT, &args![node]).u32();
                    let parent_pov = e.mem.u32(parent + 8);
                    from_corner = e.mem.u32(parent_pov) == 1;
                }
            }
            if from_corner {
                let angle = angle_between(e, exit_angle, l.at(0x140), link + 8) as f32;
                if e.mem.u32(data + 4) == 0 {
                    let mut a = angle;
                    if f64::from(a) < f64_at(e, D_ZERO) {
                        a = (f64::from(a) + e.mem.f64(TWO_PI)) as f32;
                    }
                    if f64::from(a) > e.mem.f64(MAX_TURN) {
                        continue;
                    }
                } else {
                    let mut a = angle;
                    if f64::from(a) > f64_at(e, D_ZERO) {
                        a = (f64::from(a) - e.mem.f64(TWO_PI)) as f32;
                    }
                    if f64::from(a) < e.mem.f64(MIN_TURN) {
                        continue;
                    }
                }
            }
            match try_way(
                e,
                this,
                l,
                node,
                data,
                link,
                target,
                ku,
                connections,
                &mut added,
            ) {
                Way::Failed => failed += 1,
                Way::Skipped | Way::Done => {}
            }
        }
        !(added != 0 && added <= failed)
    })
}

/// The water clamp used by `006b1970`: a location's point not above the water height of its
/// navmesh's cell is raised to it.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the water height in a float.
fn raise_location_to_water(e: &mut Engine, location: u32, slot: u32) {
    let navmesh = e.mem.u32(location);
    let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
    let tes = e.mem.u32(TES_SINGLETON);
    let water = typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(
            e,
            Ptr::new(tes),
            Ptr::new(location + 0xc),
            Ptr::new(cell)
        )
    );
    e.mem.set_f32(slot, x87_quiet(water));
    let z = f64::from(e.mem.f32(location + 0x14));
    if z <= f64::from(water) {
        e.mem.set_f32(location + 0x14, x87_quiet(water));
    }
}

// Typed from 006b1970
/// After a failed search, links the last node straight to the goal POV when it can. With
/// links, the first common tangent from the last node's circle to the goal circle is taken;
/// the arc from the last link's entry must pass `006b1e50` and `006b23d0`; the segment to the
/// goal circle is checked with `TripleCheckSegmentAgainstNavMesh` (from the start, to the
/// goal) or, for a walker radius under 100, `CheckSegmentAgainstNavMesh` - a passing segment
/// must also pass the avoid nodes (`006b2c00`), a failing one is kept as it ends. The end is
/// raised to the water on an under-water path and pulled back by twice the walker radius;
/// the link (`006b3660`) and the goal node (cost 0, the tangent's direction, `006cf4c0`)
/// are added. Returns whether they were.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the scales in floats.
pub fn link_to_goal(e: &mut Engine, this: Ptr) -> bool {
    let s = this.addr();
    if e.call(ARRAY_IS_EMPTY, &args![s + LINKS]).bool() {
        return false;
    }
    with_frame(e, 0x12c, |e, l| {
        let last_node = e.call(NODE_ARRAY_LAST, &args![s + NODES]).u32();
        let last_link = link_last(e, Ptr::new(s + LINKS)).addr();
        let pov = e.mem.u32(last_node);
        let radius = x87_quiet(e.mem.f32(pov + POV_RADIUS));
        let pov = e.mem.u32(last_node);
        e.call(CIRCLE_NEW, &args![l.at(0x7c), pov + POV_CENTER, radius]);
        let goal = e.mem.u32(s + GOAL_POV);
        let radius = x87_quiet(e.mem.f32(goal + POV_RADIUS));
        let goal = e.mem.u32(s + GOAL_POV);
        e.call(CIRCLE_NEW, &args![l.at(0xe4), goal + POV_CENTER, radius]);
        e.call(ARC_CTOR, &args![l.at(0xc8)]);
        let direction = e.mem.u32(last_node + 4);
        let count = e
            .call(
                TANGENTS,
                &args![l.at(0x7c), l.at(0xe4), direction, l.at(0xc8)],
            )
            .u32();
        if count == 0 {
            return false;
        }
        let direction = e.mem.u32(last_node + 4);
        e.call(
            ARC_RANGE,
            &args![l.at(0x104), last_link + 8, l.at(0xc0), direction],
        );
        e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x98)]);
        let entry = last_link + 0x28;
        let circle = l.at(0x7c);
        if !with_arc_copy(e, l.at(0x104), |e, arc| {
            call_with_arc(
                e,
                WALK_ARC,
                &[this.addr(), entry, circle, arc.addr(), l.at(0x98)],
            )
            .bool()
        }) {
            return false;
        }
        if !with_arc_copy(e, l.at(0x104), |e, arc| {
            call_with_arc(e, WALK_ARC_FITS, &[this.addr(), entry, circle, arc.addr()]).bool()
        }) {
            return false;
        }
        e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x6c)]);
        let r = x87_quiet(e.mem.f32(l.at(0xd8)));
        let offset = e
            .call(CIRCLE_OFFSET, &args![l.at(0xb8), l.at(0x124), r])
            .u32();
        e.call(POINT_ADD, &args![l.at(0xe4), l.at(0xd4), offset]);
        e.mem.set_u32(l.at(0x90), 0xffff_ffff);
        e.mem.set_f32(l.at(0x4), 0.0);
        let walker = request_radius(e, s);
        if walker < e.mem.f64(D_100) || walker.is_nan() {
            if e.call(
                CHECK_SEGMENT,
                &args![this, l.at(0x98), l.at(0xd4), l.at(0x6c), l.at(0x4)],
            )
            .bool()
            {
                e.mem.set_f32(l.at(0x10c), 0.0);
                let pov = e.mem.u32(last_node);
                let goal = e.mem.u32(s + GOAL_POV);
                if !e
                    .call(
                        AVOID_COST,
                        &args![this, pov, goal, l.at(0x8c), l.at(0xd4), l.at(0x10c)],
                    )
                    .bool()
                {
                    return false;
                }
            }
        } else if e
            .call(
                TRIPLE_CHECK,
                &args![
                    this,
                    l.at(0x98),
                    l.at(0xd4),
                    l.at(0x6c),
                    0u32,
                    1u32,
                    l.at(0x4)
                ],
            )
            .bool()
        {
            e.mem.set_f32(l.at(0x108), 0.0);
            let pov = e.mem.u32(last_node);
            let goal = e.mem.u32(s + GOAL_POV);
            if !e
                .call(
                    AVOID_COST,
                    &args![this, pov, goal, l.at(0x8c), l.at(0xd4), l.at(0x108)],
                )
                .bool()
            {
                return false;
            }
        }
        if e.mem.u8(s + UNDER_WATER) != 0 {
            raise_location_to_water(e, l.at(0x6c), l.at(0x110));
        }
        e.call(POINT_SUB, &args![l.at(0xd4), l.at(0xf0), l.at(0x8c)]);
        e.call(POINT_NORMALIZE, &args![l.at(0xf0)]);
        let walker = request_radius(e, s);
        let twice = (walker + walker) as f32;
        scale_assign(e, l.at(0xf0), twice);
        e.call(POINT_SUB_INTO, &args![l.at(0x60), l.at(0xf0)]);
        e.call(0x006b_1d80, &args![l.at(0x48)]);
        e.call(LOCATION_COPY, &args![l.at(0x38), l.at(0x98)]);
        e.call(LOCATION_COPY, &args![l.at(0x20), l.at(0x6c)]);
        e.call(ANGLE_COPY, &args![l.at(0x48), l.at(0xc0)]);
        e.call(ANGLE_COPY, &args![l.at(0x40), l.at(0xb8)]);
        let _: u32 = e
            .call(LINK_ARRAY_APPEND, &args![s + LINKS, l.at(0x48)])
            .u32();
        let goal = e.mem.u32(s + GOAL_POV);
        e.mem.set_u32(l.at(0x54), goal);
        e.mem.set_f32(l.at(0x4c), 0.0);
        let way = e.mem.u32(l.at(0xc4));
        e.mem.set_u32(l.at(0x50), way);
        e.call(ADD_RECORD, &args![s + NODES, l.at(0x54)]);
        true
    })
}

// Typed from 006b1df0
/// Sets a new node's data (`pov`, `direction`) and its estimate: 0.1 x the distance from the
/// POV's center to the goal POV's.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the product in a float.
pub fn set_node_data(e: &mut Engine, this: Ptr, node: Ptr, pov: Ptr, direction: u32) {
    let s = this.addr();
    with_frame(e, 0x10, |e, l| {
        let data = e.call(NODE_DATA, &args![node]).u32();
        e.mem.set_u32(data, pov.addr());
        let data = e.call(NODE_DATA, &args![node]).u32();
        e.mem.set_u32(data + 4, direction);
        let goal = e.mem.u32(s + GOAL_POV);
        let d = e
            .call(
                POINT_SUB,
                &args![pov.addr() + POV_CENTER, l.at(0xc), goal + POV_CENTER],
            )
            .u32();
        let length = e.call(POINT_LENGTH, &args![d]).f64();
        e.mem
            .set_f32(node.addr() + 4, (length * f64_at(e, D_0_1)) as f32);
    });
}

/// Walks the arc `arc` (exit angle, entry angle, direction; passed by value, here its
/// address) around `circle` from `location` in steps of pi/12 (direction 0) or -pi/12, at
/// most 24, while the step angle is still within the arc (`006a0660`): each chord must pass
/// `CheckSegmentAgainstNavMesh`; then the last chord to the entry angle's point. `out` gets
/// the location reached. Returns whether every chord passed.
pub fn walk_arc(e: &mut Engine, this: Ptr, location: Ptr, circle: Ptr, arc: Ptr, out: Ptr) -> bool {
    let arc = arc.addr();
    let circle = circle.addr();
    with_frame(e, 0xac, |e, l| {
        let step = if e.mem.u32(arc + 0x10) == 0 {
            e.mem.f32(PI_OVER_12)
        } else {
            e.mem.f32(MINUS_PI_OVER_12)
        };
        e.call(ANGLE_COS, &args![l.at(0x6c), x87_quiet(step)]);
        e.call(ANGLE_COPY, &args![l.at(0x3c), arc]);
        e.call(ANGLE_ADD, &args![l.at(0x3c), l.at(0x60), l.at(0x6c)]);
        let r = x87_quiet(e.mem.f32(circle + 0xc));
        let offset = e
            .call(CIRCLE_OFFSET, &args![l.at(0x60), l.at(0x78), r])
            .u32();
        e.call(POINT_ADD, &args![circle, l.at(0x24), offset]);
        e.call(ANGLE_FROM_LOCATION, &args![l.at(0x58), location]);
        e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(0x18)]);
        let mut steps = 0u32;
        e.mem.set_u32(l.at(0x40), 0xffff_ffff);
        e.mem.set_f32(l.at(0x28), 0.0);
        while e.call(ARC_CONTAINS, &args![arc, l.at(0x60)]).bool() && steps < 0x18 {
            e.mem.set_u32(l.at(0x50), 0xffff_ffff);
            if !e
                .call(
                    CHECK_SEGMENT,
                    &args![this, l.at(0x58), l.at(0x24), l.at(0x18), l.at(0x28)],
                )
                .bool()
            {
                e.call(LOCATION_COPY, &args![out, l.at(0x18)]);
                return false;
            }
            e.call(LOCATION_COPY, &args![l.at(0x58), l.at(0x18)]);
            e.call(ANGLE_COPY, &args![l.at(0x3c), l.at(0x60)]);
            let next = e
                .call(ANGLE_ADD, &args![l.at(0x3c), l.at(0x80), l.at(0x6c)])
                .u32();
            e.call(ANGLE_COPY, &args![l.at(0x60), next]);
            let r = x87_quiet(e.mem.f32(circle + 0xc));
            let offset = e
                .call(CIRCLE_OFFSET, &args![l.at(0x60), l.at(0x8c), r])
                .u32();
            let p = e.call(POINT_ADD, &args![circle, l.at(0x98), offset]).u32();
            copy3(e, l.at(0x24), p);
            let edge = e.mem.u32(l.at(0x10));
            e.mem.set_u32(l.at(0x40), edge);
            steps += 1;
        }
        if steps == 0x18 {
            e.call(LOCATION_COPY, &args![out, l.at(0x18)]);
            return false;
        }
        let r = x87_quiet(e.mem.f32(circle + 0xc));
        let offset = e.call(CIRCLE_OFFSET, &args![arc + 8, l.at(0xa4), r]).u32();
        e.call(POINT_ADD, &args![circle, l.at(0x34), offset]);
        e.mem.set_u32(l.at(0x50), 0xffff_ffff);
        let ok = e
            .call(
                CHECK_SEGMENT,
                &args![this, l.at(0x58), l.at(0x34), l.at(0x18), l.at(0x28)],
            )
            .bool();
        e.call(LOCATION_COPY, &args![out, l.at(0x18)]);
        ok
    })
}

// Typed from 006b1e50
/// The registered form of [`walk_arc`]: the arc (its five words) arrives by value, copied to
/// a stack block whose address the function takes.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn walk_arc_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let words = &a[3..8];
    let ok = e.with_stack(0x14, |e, arc| {
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(arc.addr() + 4 * k as u32, *w);
        }
        walk_arc(
            e,
            Ptr::new(a[0]),
            Ptr::new(a[1]),
            Ptr::new(a[2]),
            arc,
            Ptr::new(a[8]),
        )
    });
    ok.into_ret()
}

// Typed from 006b2060
/// `PathSmootherPOVSearch::CheckSegmentAgainstNavMesh` (Xbox PDB): walks the segment from
/// `location`'s point to `to` across the navmesh (at most 1000 triangles), counting
/// triangles with flag 0x40 (`00693b70`). It fails at an edge without a neighbour, a
/// neighbour whose edge info (`0068f230`) is 1, or - when the setting at `011d6ef0` is under
/// the walker radius - a neighbour triangle with flag 0x10 (`00693b90`): `out` gets the
/// crossing with that edge (`006ba240`). Reaching `to`'s triangle, `to`'s z is set to the
/// triangle's height and `out` gets that location. `share` gets the counted share of the
/// triangles walked (0 when none).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the share in a float.
pub fn check_segment(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    to: Ptr,
    out: Ptr,
    share: Ptr,
) -> bool {
    let s = this.addr();
    with_frame(e, 0x118, |e, l| {
        copy3(e, l.at(0x34), location.addr() + 0xc);
        copy3(e, l.at(0x28), to.addr());
        e.call(POINT_SUB, &args![l.at(0x28), l.at(0x40), l.at(0x34)]);
        e.call(POINT_NORMALIZE, &args![l.at(0x40)]);
        copy3(e, l.at(0x1c), l.at(0x34));
        e.call(RECORD_FROM_HANDLE, &args![l.at(0xc), location]);
        let mut preferred = 0i32;
        let mut steps = 0i32;
        let set_share = |e: &mut Engine, preferred: i32, steps: i32| {
            let value = (f64::from(preferred) / f64::from(steps)) as f32;
            e.mem.set_f32(share.addr(), value);
        };
        while steps < 1000 {
            steps += 1;
            let navmesh = e.mem.u32(l.at(0xc));
            let tri = u32::from(e.mem.u16(l.at(0x8)));
            let triangle = e.call(TRIANGLE_AT, &args![navmesh, tri]).u32();
            if e.call(TRIANGLE_FLAG_40, &args![triangle]).bool() {
                preferred += 1;
            }
            let edge_word = e.mem.u32(l.at(0x4));
            let exit = e
                .call(
                    NAVMESH_EXIT_EDGE,
                    &args![navmesh, tri, edge_word, l.at(0x1c), l.at(0x28)],
                )
                .u32();
            if exit == 0xffff_ffff {
                let z = x87_quiet(e.mem.f32(l.at(0x20)));
                e.mem.set_f32(l.at(0x4c), z);
                let flt_max = pushed_float(e, FLT_MAX);
                let tri = u32::from(e.mem.u16(l.at(0x8)));
                let navmesh = e.mem.u32(l.at(0xc));
                e.call(
                    NAVMESH_COMPUTE_TRIANGLE_Z,
                    &args![navmesh, tri, l.at(0x28), flt_max, flt_max, l.at(0x4c)],
                );
                let z = x87_quiet(e.mem.f32(l.at(0x4c)));
                e.mem.set_f32(l.at(0x20), z);
                let reached = e
                    .call(
                        LOCATION_FROM_RECORD,
                        &args![l.at(0xac), l.at(0xc), l.at(0x28)],
                    )
                    .u32();
                e.call(LOCATION_COPY, &args![out, reached]);
                set_share(e, preferred, steps);
                return true;
            }
            let tri = u32::from(e.mem.u16(l.at(0x8)));
            let navmesh = e.mem.u32(l.at(0xc));
            e.call(EDGE_HANDLE_SET, &args![l.at(0x58), navmesh, tri, exit]);
            e.call(EDGE_HANDLE_CONSTRUCT, &args![l.at(0x68)]);
            let mesh = e.mem.u32(l.at(0x58));
            let mut passable = e
                .call(
                    NAVMESH_GET_MATCHING_EDGE_HANDLE,
                    &args![mesh, l.at(0x58), l.at(0x68)],
                )
                .bool();
            if passable {
                let edge_word = e.mem.u32(l.at(0x50));
                let tri = u32::from(e.mem.u16(l.at(0x54)));
                let mesh = e.mem.u32(l.at(0x58));
                let info = e.call(EDGE_INFO, &args![mesh, tri, edge_word]).u32();
                if info != 0 && e.mem.u32(info) == 1 {
                    passable = false;
                }
                let walker = request_radius(e, s);
                let setting = e.call(INI_SETTING, &args![SETTING_WALKER]).u32();
                if f64::from(e.mem.f32(setting)) < walker {
                    let tri = u32::from(e.mem.u16(l.at(0x64)));
                    let mesh = e.mem.u32(l.at(0x68));
                    let triangle = e.call(TRIANGLE_AT, &args![mesh, tri]).u32();
                    if e.call(TRIANGLE_FLAG_10, &args![triangle]).bool() {
                        passable = false;
                    }
                }
            }
            if !passable {
                let tri = u32::from(e.mem.u16(l.at(0x54)));
                let mesh = e.mem.u32(l.at(0x58));
                e.call(
                    NAVMESH_GET_EDGE_VERTICES,
                    &args![mesh, l.at(0x94), tri, exit],
                );
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x8c)));
                let a = e.mem.u32(l.at(0x94));
                let b = e.mem.u32(l.at(0x90));
                e.call(CROSSING, &args![l.at(0x34), l.at(0x28), a, b, l.at(0x8c)]);
                let blocked = e
                    .call(
                        LOCATION_FROM_RECORD,
                        &args![l.at(0xf4), l.at(0x58), l.at(0x8c)],
                    )
                    .u32();
                e.call(LOCATION_COPY, &args![out, blocked]);
                set_share(e, preferred, steps);
                return false;
            }
            if e.mem.u32(l.at(0xc)) != e.mem.u32(l.at(0x68)) {
                let edge_word = e.mem.u32(l.at(0x60));
                let tri = u32::from(e.mem.u16(l.at(0x64)));
                let mesh = e.mem.u32(l.at(0x68));
                e.call(
                    NAVMESH_GET_EDGE_VERTICES,
                    &args![mesh, l.at(0x80), tri, edge_word],
                );
                let half = pushed_float(e, HALF);
                let a = e.mem.u32(l.at(0x80));
                let b = e.mem.u32(l.at(0x7c));
                let sum = e.call(POINT_ADD, &args![a, l.at(0xb8), b]).u32();
                e.call(POINT_SCALE, &args![sum, l.at(0x78), half]);
                let a = e.mem.u32(l.at(0x80));
                let b = e.mem.u32(l.at(0x7c));
                let on_edge = e
                    .call(
                        SEGMENT_POINT,
                        &args![l.at(0xc4), a, b, l.at(0x34), l.at(0x28)],
                    )
                    .u32();
                copy3(e, l.at(0x1c), on_edge);
                let step = pushed_float(e, STEP_FACTOR);
                let towards = e
                    .call(POINT_SUB, &args![l.at(0x78), l.at(0xd0), l.at(0x1c)])
                    .u32();
                let towards = e.call(POINT_SCALE, &args![towards, l.at(0xdc), step]).u32();
                e.call(POINT_ADD_ASSIGN, &args![l.at(0x1c), towards]);
            }
            e.call(EDGE_HANDLE_COPY, &args![l.at(0xc), l.at(0x68)]);
        }
        let reached = e
            .call(
                LOCATION_FROM_RECORD,
                &args![l.at(0x10c), l.at(0xc), l.at(0x28)],
            )
            .u32();
        e.call(LOCATION_COPY, &args![out, reached]);
        if steps > 0 {
            set_share(e, preferred, steps);
        } else {
            e.mem.set_f32(share.addr(), 0.0);
        }
        false
    })
}

/// `006b23d0`'s check on one side: the arc's exit point on a circle of `radius` around
/// `circle`'s center, the segment to it from `location` (`CheckSegmentAgainstNavMesh`), then
/// the arc on that circle from the reached location (`006b1e50`).
#[allow(clippy::too_many_arguments)]
fn offset_arc_passes(
    e: &mut Engine,
    this: Ptr,
    l: Frame,
    location: Ptr,
    circle: u32,
    arc: u32,
    radius: f32,
    slots: [u32; 5],
) -> bool {
    let [offset, reached, ring, sum, end] = slots;
    let offset = e
        .call(CIRCLE_OFFSET, &args![arc, l.at(offset), x87_quiet(radius)])
        .u32();
    e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(reached)]);
    e.call(CIRCLE_NEW, &args![l.at(ring), circle, x87_quiet(radius)]);
    let p = e.call(POINT_ADD, &args![circle, l.at(sum), offset]).u32();
    if !e
        .call(
            CHECK_SEGMENT,
            &args![this, location, p, l.at(reached), l.at(0x2c)],
        )
        .bool()
    {
        return false;
    }
    e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(end)]);
    with_arc_copy(e, arc, |e, copy| {
        call_with_arc(
            e,
            WALK_ARC,
            &[
                this.addr(),
                l.at(reached),
                l.at(ring),
                copy.addr(),
                l.at(end),
            ],
        )
        .bool()
    })
}

/// Checks that the walker fits along the arc `arc` (by value; here its address) around
/// `circle`: the arc is walked (`006b1e50`) on the circles of radius `r - 0.9 x walker` and
/// `r + 0.9 x walker` (inner first for direction 0, outer first otherwise), each reached
/// from `location` by a checked segment. Returns whether all passed.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the margins in floats.
pub fn walk_arc_fits(e: &mut Engine, this: Ptr, location: Ptr, circle: Ptr, arc: Ptr) -> bool {
    let s = this.addr();
    let circle = circle.addr();
    let arc = arc.addr();
    with_frame(e, 0xd8, |e, l| {
        let r = f64::from(e.mem.f32(circle + 0xc));
        let direction = e.mem.u32(arc + 0x10);
        let margin = request_radius(e, s) * f64_at(e, D_0_9);
        let first = (if direction == 0 {
            r - margin
        } else {
            margin + r
        }) as f32;
        e.mem.set_f32(l.at(0x74), first);
        e.mem.set_f32(l.at(0x2c), 0.0);
        if !offset_arc_passes(
            e,
            this,
            l,
            location,
            circle,
            arc,
            first,
            [0x38, 0xa4, 0x70, 0xb0, 0x8c],
        ) {
            return false;
        }
        let r = f64::from(e.mem.f32(circle + 0xc));
        let margin = request_radius(e, s) * f64_at(e, D_0_9);
        let second = (if direction == 0 {
            margin + r
        } else {
            r - margin
        }) as f32;
        e.mem.set_f32(l.at(0x3c), second);
        offset_arc_passes(
            e,
            this,
            l,
            location,
            circle,
            arc,
            second,
            [0x48, 0x60, 0x28, 0xc0, 0x18],
        )
    })
}

// Typed from 006b23d0
/// The registered form of [`walk_arc_fits`]: the arc (its five words) arrives by value,
/// copied to a stack block whose address the function takes.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn walk_arc_fits_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let words = &a[3..8];
    let ok = e.with_stack(0x14, |e, arc| {
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(arc.addr() + 4 * k as u32, *w);
        }
        walk_arc_fits(e, Ptr::new(a[0]), Ptr::new(a[1]), Ptr::new(a[2]), arc)
    });
    ok.into_ret()
}

/// `scale(scale(point, a), b)` through `0045bb20`, the two outputs in the frame slots
/// `first` and `second`; returns the second's address.
fn scale_twice(e: &mut Engine, l: Frame, point: u32, a: u32, b: u32, slots: [u32; 2]) -> u32 {
    let once = e.call(POINT_SCALE, &args![point, l.at(slots[0]), a]).u32();
    e.call(POINT_SCALE, &args![once, l.at(slots[1]), b]).u32()
}

/// `-point` through `004a0bd0(this, out)`.
fn negate(e: &mut Engine, point: u32, out: u32) -> u32 {
    e.call(NEGATE, &args![point, out]).u32()
}

/// One side offset of `TripleCheckSegmentAgainstNavMesh` at a flagged end: `(side or -side) x
/// half x 0.5 +/- along x 0.5`, copied to the frame slot `dst`. `slots`: the along half, the
/// negation (when `negative`), the two scales and the sum.
#[allow(clippy::too_many_arguments)]
fn flagged_offset(
    e: &mut Engine,
    l: Frame,
    half: u32,
    negative: bool,
    add: bool,
    slots: [u32; 5],
    dst: u32,
) {
    let [along, neg, first, second, sum] = slots;
    let point_five = pushed_float(e, HALF);
    let along = e
        .call(POINT_SCALE, &args![l.at(0x50), l.at(along), point_five])
        .u32();
    let side = if negative {
        negate(e, l.at(0x44), l.at(neg))
    } else {
        l.at(0x44)
    };
    let point_five = pushed_float(e, HALF);
    let scaled = scale_twice(e, l, side, half, point_five, [first, second]);
    let op = if add { POINT_ADD } else { POINT_SUB };
    let p = e.call(op, &args![scaled, l.at(sum), along]).u32();
    copy3(e, l.at(dst), p);
}

/// One side offset at an end that is not flagged: `(side or -side) x walker radius x 0.9`,
/// copied to the frame slot `dst`.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the scales in floats.
fn plain_offset(
    e: &mut Engine,
    s: u32,
    l: Frame,
    negative: Option<u32>,
    slots: [u32; 2],
    dst: u32,
) {
    let factor = pushed_float(e, NINE_TENTHS);
    let walker = request_radius(e, s) as f32;
    let side = match negative {
        Some(out) => negate(e, l.at(0x44), l.at(out)),
        None => l.at(0x44),
    };
    let p = scale_twice(e, l, side, walker.to_bits(), factor, slots);
    copy3(e, l.at(dst), p);
}

// Typed from 006b25f0
/// `PathSmootherPOVSearch::TripleCheckSegmentAgainstNavMesh` (Xbox PDB):
/// `CheckSegmentAgainstNavMesh` on the segment itself, then (off an under-water path) on
/// the two side lines a walker width apart: side = `up x direction`, offset by 0.9 x the
/// walker radius; at a flagged end (`from_start` / `to_goal`) the side lines meet the end,
/// offset by half of that and half of 0.9 x the length (or the radius when shorter) along
/// the segment. On an under-water path `out`'s z is `to`'s; otherwise, unless `to_goal`, it
/// is the reached triangle's height. Returns whether all passed.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the halves in floats.
#[allow(clippy::too_many_arguments)]
pub fn triple_check_segment(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    to: Ptr,
    out: Ptr,
    from_start: u8,
    to_goal: u8,
    share: Ptr,
) -> bool {
    let s = this.addr();
    if !e
        .call(CHECK_SEGMENT, &args![this, location, to, out, share])
        .bool()
    {
        return false;
    }
    if e.mem.u8(s + UNDER_WATER) != 0 {
        let z = x87_quiet(e.mem.f32(to.addr() + 8));
        e.mem.set_f32(out.addr() + 0x14, z);
        return true;
    }
    with_frame(e, 0x260, |e, l| {
        e.call(POINT_SUB, &args![to, l.at(0xb0), location.addr() + 0xc]);
        copy3(e, l.at(0x8c), l.at(0xb0));
        e.call(POINT_NORMALIZE, &args![l.at(0x8c)]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x5c)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x34)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x80)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x28)));
        let walker = request_radius(e, s);
        let walker_squared = request_radius(e, s) * walker;
        let squared = e.call(POINT_LENGTH_SQUARED, &args![l.at(0xb0)]).f64();
        let half = if squared < walker_squared {
            let length = e.call(POINT_LENGTH, &args![l.at(0xb0)]).f64();
            (length * f64_at(e, D_0_9)) as f32
        } else {
            (request_radius(e, s) * f64_at(e, D_0_9)) as f32
        };
        e.mem.set_f32(l.at(0x4), half);
        let half = x87_quiet(half).to_bits();
        e.call(POINT_SCALE, &args![l.at(0x8c), l.at(0x50), half]);
        e.call(POINT_CROSS, &args![UP_AXIS, l.at(0x44), l.at(0x8c)]);
        if from_start != 0 {
            flagged_offset(e, l, half, false, true, [0xf0, 0, 0xd8, 0xe4, 0xfc], 0x5c);
            flagged_offset(
                e,
                l,
                half,
                true,
                true,
                [0x12c, 0x108, 0x114, 0x120, 0x138],
                0x34,
            );
        } else {
            plain_offset(e, s, l, None, [0x144, 0x150], 0x5c);
            plain_offset(e, s, l, Some(0x15c), [0x168, 0x174], 0x34);
        }
        if to_goal != 0 {
            flagged_offset(
                e,
                l,
                half,
                false,
                false,
                [0x198, 0, 0x180, 0x18c, 0x1a4],
                0x80,
            );
            flagged_offset(
                e,
                l,
                half,
                true,
                false,
                [0x1d4, 0x1b0, 0x1bc, 0x1c8, 0x1e0],
                0x28,
            );
        } else {
            plain_offset(e, s, l, None, [0x1ec, 0x1f8], 0x80);
            plain_offset(e, s, l, Some(0x204), [0x210, 0x21c], 0x28);
        }
        let from = location.addr() + 0xc;
        let lines = [
            (location.addr(), from, 0x5c, 0x228, 0xc8),
            (l.at(0xc8), to.addr(), 0x80, 0x234, 0xa4),
            (location.addr(), from, 0x34, 0x240, 0x74),
            (l.at(0x74), to.addr(), 0x28, 0x24c, 0x1c),
        ];
        for (start, base, offset, sum, reached) in lines {
            e.call(LOCATION_RECORD_CONSTRUCT, &args![l.at(reached)]);
            let p = e
                .call(POINT_ADD, &args![base, l.at(sum), l.at(offset)])
                .u32();
            if !e
                .call(
                    CHECK_SEGMENT,
                    &args![this, start, p, l.at(reached), l.at(0x38)],
                )
                .bool()
            {
                return false;
            }
        }
        if to_goal == 0 {
            let o = out.addr();
            let z = x87_quiet(e.mem.f32(o + 0x14));
            e.mem.set_f32(l.at(0xcc), z);
            let flt_max = pushed_float(e, FLT_MAX);
            let triangle = u32::from(e.mem.u16(o + 4));
            let navmesh = e.mem.u32(o);
            e.call(
                NAVMESH_COMPUTE_TRIANGLE_Z,
                &args![navmesh, triangle, o + 0xc, flt_max, flt_max, l.at(0xcc)],
            );
            let z = x87_quiet(e.mem.f32(l.at(0xcc)));
            e.mem.set_f32(o + 0x14, z);
        }
        true
    })
}

/// `006b2c00`'s section of the segment inside an avoid circle, by the kind in
/// `[EBP-0x68]` (`006bac20`): 5 the whole segment, 4 between the two fractions, 1 from the
/// start to the first fraction, 2 from the first fraction to the end. Kinds 0 and 3 return
/// `None` (no section).
fn avoid_section(e: &mut Engine, l: Frame, from: u32, to: u32) -> Option<()> {
    let along = |e: &mut Engine, fraction: u32, temps: [u32; 3], dst: u32| {
        let t = x87_quiet(e.mem.f32(l.at(fraction)));
        let d = e.call(POINT_SUB, &args![to, l.at(temps[0]), from]).u32();
        let d = e.call(POINT_SCALE, &args![d, l.at(temps[1]), t]).u32();
        let p = e.call(POINT_ADD, &args![from, l.at(temps[2]), d]).u32();
        copy3(e, l.at(dst), p);
    };
    match e.mem.u32(l.at(0x68)) {
        0 | 3 => return None,
        5 => {
            copy3(e, l.at(0x14), from);
            copy3(e, l.at(0x44), to);
        }
        4 => {
            along(e, 0x58, [0x9c, 0xa8, 0xb4], 0x14);
            along(e, 0x48, [0xc0, 0xcc, 0xd8], 0x44);
        }
        1 => {
            copy3(e, l.at(0x14), from);
            along(e, 0x58, [0xe4, 0xf0, 0xfc], 0x44);
        }
        2 => {
            along(e, 0x58, [0x108, 0x114, 0x120], 0x14);
            copy3(e, l.at(0x44), to);
        }
        _ => {}
    }
    Some(())
}

// Typed from 006b2c00
/// The cost of the segment `from`-`to` from `pov` to `target` against the avoid-node POVs.
/// `cost` starts as the segment's length; a segment shorter than 0.001 in xy passes at once.
/// For each avoid POV the segment touches (`006bab00`), the section inside its circle
/// (`006bac20`) adds its length x (1 + depth x the setting at `011d7084`), depth = (radius -
/// distance of the section from the center (`006b9b10`)) / radius, at least 0. Crossing a
/// type-5 POV other than the target multiplies the cost by 10, or fails when the request's
/// byte at +0x9b is set and `pov` is not the start. Returns whether it passed.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the costs in floats.
pub fn avoid_cost(
    e: &mut Engine,
    this: Ptr,
    pov: Ptr,
    target: Ptr,
    from: Ptr,
    to: Ptr,
    cost: Ptr,
) -> bool {
    let s = this.addr();
    let (from, to) = (from.addr(), to.addr());
    with_frame(e, 0x134, |e, l| {
        let d = e.call(POINT_SUB, &args![to, l.at(0x84), from]).u32();
        let length = e.call(POINT_LENGTH, &args![d]).f64() as f32;
        e.mem.set_f32(cost.addr(), length);
        let d = e.call(POINT_SUB, &args![to, l.at(0x90), from]).u32();
        let xy = e.call(XY_LENGTH, &args![d]).f64();
        if xy < e.mem.f64(D_0_001) {
            return true;
        }
        let mut i = 0u32;
        while i < array_size(e, s + AVOID_NODE_POVS) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, s + AVOID_NODE_POVS, i)
            );
            let avoid = e.mem.u32(slot);
            i += 1;
            e.mem.set_u32(l.at(0x8), avoid);
            let radius = x87_quiet(e.mem.f32(avoid + POV_RADIUS));
            if !e
                .call(
                    SEGMENT_TOUCHES_CIRCLE,
                    &args![avoid + POV_CENTER, radius, from, to],
                )
                .bool()
            {
                continue;
            }
            let radius = x87_quiet(e.mem.f32(avoid + POV_RADIUS));
            e.call(CIRCLE_NEW, &args![l.at(0x78), avoid + POV_CENTER, radius]);
            e.call(SEGMENT_DIRECTION, &args![l.at(0x30), from, to]);
            e.call(SEGMENT_ANGLE, &args![l.at(0x68)]);
            e.call(SEGMENT_CIRCLE, &args![l.at(0x78), l.at(0x30), l.at(0x68)]);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x14)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x44)));
            if avoid_section(e, l, from, to).is_none() {
                continue;
            }
            if e.mem.u32(avoid) == 5 && avoid != target.addr() {
                let request = e.mem.u32(s + REQUEST);
                if e.call(ALLOW_INCOMPLETE, &args![request]).bool() && e.mem.u32(pov.addr()) != 2 {
                    return false;
                }
                let scaled = f64::from(e.mem.f32(cost.addr())) * e.mem.f64(D_10);
                e.mem.set_f32(cost.addr(), scaled as f32);
            }
            let d = e
                .call(POINT_SUB, &args![l.at(0x44), l.at(0x12c), l.at(0x14)])
                .u32();
            let section = e.call(POINT_LENGTH, &args![d]).f64() as f32;
            let distance = e
                .call(
                    POINT_DISTANCE,
                    &args![avoid + POV_CENTER, l.at(0x14), l.at(0x44), 0u32],
                )
                .f64() as f32;
            let radius = f64::from(e.mem.f32(avoid + POV_RADIUS));
            let mut depth = ((radius - f64::from(distance)) / radius) as f32;
            if f64::from(depth) < f64_at(e, D_ZERO) {
                depth = 0.0;
            }
            let setting = e.call(INI_SETTING, &args![SETTING_AVOID]).u32();
            let weight = f64::from(e.mem.f32(setting));
            let total = (f64::from(depth) * weight + 1.0) * f64::from(section)
                + f64::from(e.mem.f32(cost.addr()));
            e.mem.set_f32(cost.addr(), total as f32);
        }
        true
    })
}

// Typed from 006b2fc0
/// After a failed search, adds to `target` (`006cf4c0`) every corridor edge whose length
/// squared is under 4 x the walker radius squared (too narrow for the walker). Returns
/// whether any was added (false for a null `target`).
#[allow(clippy::cast_possible_truncation)] // The exe reads the radii as floats.
pub fn narrow_edges(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    if target.is_null() {
        return false;
    }
    let s = this.addr();
    with_frame(e, 0x40, |e, l| {
        let mut added = false;
        let mut i = 0u32;
        loop {
            let edges = e.mem.u32(s + EDGES);
            if i >= array_size(e, edges) {
                break;
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x14)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.at(0x20)));
            let edge = edge_edge(e, edges, i);
            let triangle = edge_triangle(e, edges, i);
            let navmesh = edge_navmesh(e, edges, i);
            e.call(
                NAVMESH_EDGE_ENDS,
                &args![navmesh, triangle, edge, l.at(0x14), l.at(0x20)],
            );
            let d = e
                .call(POINT_SUB, &args![l.at(0x14), l.at(0x2c), l.at(0x20)])
                .u32();
            let squared = e.call(POINT_LENGTH_SQUARED, &args![d]).f64();
            let first = request_radius(e, s);
            let second = request_radius(e, s);
            if second * first * f64_at(e, D_4) > squared {
                let element = e.call(EDGE_ARRAY_AT, &args![edges, i]).u32();
                e.call(ADD_RECORD, &args![target, element]);
                added = true;
            }
            i += 1;
        }
        added
    })
}

// ---- The A* search, its arrays and the path build ----

/// The vtable of `AStarSearch<PathSmootherPOVNode,PathSmootherPOVLink>` (`0106ba0c`).
const ASTAR_SEARCH_VTABLE: u32 = 0x0106_ba0c;
/// The vtable of `BSSimpleArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>`
/// (`0106ba94`).
const ASTAR_NODE_ARRAY_VTABLE: u32 = 0x0106_ba94;
/// The vtable of `BSScrapArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>`
/// (`0106ba80`).
const ASTAR_NODE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_ba80;
const EDGE_VERT_AT: u32 = 0x006b_3120;
const EDGE_VERT_LAST: u32 = 0x006b_3140;
const FIND_OR_ADD: u32 = 0x006b_3420;
const LINK_COPY: u32 = 0x006b_3910;
const SEARCH_LOOP: u32 = 0x006b_3a30;
const BUILD_PATH: u32 = 0x006b_3cb0;
const HEAP_NEW_NODE: u32 = 0x006b_3d90;
const QUEUE_PUSH: u32 = 0x006b_3e10;
const SCRAP_ARRAY_CTOR: u32 = 0x006b_4220;
const SCRAP_ARRAY_DTOR: u32 = 0x006b_42f0;
const QUEUE_POP: u32 = 0x006b_4350;
const NODE_CTOR: u32 = 0x006b_43f0;
const LINK_SET_SIZE: u32 = 0x006b_4450;
const LINK_GROW: u32 = 0x006b_4590;
const NODE_ARRAY_CTOR: u32 = 0x006b_4670;
const NODE_HEAP_INIT: u32 = 0x006a_1f70;
const NODE_MAP_CTOR: u32 = 0x006b_3de0;
const QUEUE_CTOR: u32 = 0x006b_9470;
const MAP_DTOR: u32 = 0x0048_3710;
const NODE_HEAP_DTOR: u32 = 0x0098_2610;
const QUEUE_REMOVE: u32 = 0x006a_1fb0;
const BUCKET_INDEX: u32 = 0x0099_6840;
const NODE_HEAP_ALLOC: u32 = 0x006a_1f90;
const PARENT_LINK_CTOR: u32 = 0x006b_1d80;
const ARRAY_INIT: u32 = 0x006b_3eb0;
const CONSTRUCT_EDGE_VERTS: u32 = 0x006b_40f0;
const IS_FULL: u32 = 0x0043_8b90;
const GROWN_SIZE: u32 = 0x009a_3910;
const LINK_PREPARE: u32 = 0x006a_2630;
const DROP_ELEMENTS: u32 = 0x0072_ba80;
const RELEASE_BUFFER: u32 = 0x006a_8500;
const SET_SIZE_NODES: u32 = 0x006a_8890;
const NODE_DATA_SLOT: u32 = 0x006a_1440;
const LINK_PART_COPY: u32 = 0x0069_85f0;
const EDGE_VERT_ARRAY_DTOR_BODY: u32 = 0x006b_3710;
const NAVMESH_ARRAY_DTOR_BODY: u32 = 0x006b_3830;
const THREAD_VALUE: u32 = 0x0040_fc90;
const SLEEP: u32 = 0x0040_fca0;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const ARRAY_WORD_AT: u32 = 0x0087_7a30;
const NODE_VALUE: u32 = 0x006b_9130;
const QUEUE_VALUE: u32 = 0x006b_9710;
const QUEUE_BUCKET: u32 = 0x006f_4790;

/// `AStarSearch`'s node heap (+0x04), node map (+0x14) and search queue (+0x1ff4).
const NODE_HEAP: u32 = 0x04;
const NODE_MAP: u32 = 0x14;
const SEARCH_QUEUE: u32 = 0x1ff4;
/// `AStarSearch`'s `BestNodeSoFar` (+0x2048), `pLastSearchedNode` (+0x204c),
/// `pStartAStarNode` (+0x2050) and `bIsRunningInTasklet` (+0x2054).
const BEST_NODE_SO_FAR: u32 = 0x2048;
const LAST_SEARCHED_NODE: u32 = 0x204c;
const START_NODE: u32 = 0x2050;
const IN_TASKLET: u32 = 0x2054;
const NODE_HEURISTIC: u32 = 0x04;
const NODE_PARENT: u32 = 0x54;
const NODE_PREV_SLOT: u32 = 0x58;
const NODE_NEXT: u32 = 0x5c;
const NODE_KEY: u32 = 0x60;
const NODE_NEXT_IN_BUCKET: u32 = 0x64;

/// The scalar deleting destructors' tail: frees `this` (`00401030`) when bit 0 of `flags` is set.
fn free_if_flagged(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

/// The array initialiser shape `006b3eb0`, `006b3f40` and `006b4190` share: buffer, size and
/// reserved size 0; the reserved size is the larger of `reserved_hint` and `size` (unsigned); when
/// nonzero the buffer comes from virtual slot +4 and +0xc is set; when `size` is nonzero
/// `prepare(buffer)` runs on the buffer and +8 is set.
fn init_array(
    e: &mut Engine,
    this: Ptr,
    reserved_hint: u32,
    size: u32,
    fill_buffer: impl FnOnce(&mut Engine, u32),
) {
    let p = this.addr();
    e.mem.set_u32(p + 4, 0);
    e.mem.set_u32(p + 8, 0);
    e.mem.set_u32(p + 0xc, 0);
    let mut reserved = reserved_hint;
    if size > reserved {
        reserved = size;
    }
    if reserved > 0 {
        let buffer = e.vcall(p, 4, &args![reserved]).u32();
        e.mem.set_u32(p + 4, buffer);
        e.mem.set_u32(p + 0xc, reserved);
    }
    if size > 0 {
        let buffer = e.mem.u32(p + 4);
        fill_buffer(e, buffer);
        e.mem.set_u32(p + 8, size);
    }
}

/// `006b3fd0` / `006b4060`: the index of a new last element. When the array is full (`00438b90`):
/// without a reserve the buffer comes from virtual slot +4 with 4 and the reserve is 4; otherwise
/// the new reserve from `009a3910` goes to `grow(capacity, size)` and to +0xc. Then the size grows
/// by one; returns the old size.
fn index_of_new(e: &mut Engine, this: Ptr, grow: u32) -> u32 {
    let p = this.addr();
    if e.call(IS_FULL, &args![this]).u8() != 0 {
        if e.mem.u32(p + 0xc) == 0 {
            let buffer = e.vcall(p, 4, &args![4u32]).u32();
            e.mem.set_u32(p + 4, buffer);
            e.mem.set_u32(p + 0xc, 4);
        } else {
            let capacity = e.call(GROWN_SIZE, &args![this]).u32();
            let size = e.mem.u32(p + 8);
            e.call(grow, &args![this, capacity, size]);
            e.mem.set_u32(p + 0xc, capacity);
        }
    }
    let size = e.mem.u32(p + 8).wrapping_add(1);
    e.mem.set_u32(p + 8, size);
    size.wrapping_sub(1)
}

// Typed from 006b30e0
/// The address of element `index` of a `BSSimpleArray` of 0x40-byte elements
/// (`PathSmootherPOVLink`): the buffer at +4 plus `index << 6`.
pub fn link_at(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let buffer = e.mem.u32(this.addr() + 4);
    Ptr::new((index << 6).wrapping_add(buffer))
}

// Typed from 006b3100
/// The last element of that array (`006b30e0(size - 1)`).
pub fn link_last(e: &mut Engine, this: Ptr) -> Ptr {
    let last = e.mem.u32(this.addr() + 8).wrapping_sub(1);
    e.call(LINK_AT, &args![this, last]).ptr()
}

// Typed from 006b3120
/// The address of element `index` of a `BSSimpleArray` of 0x20-byte elements (`PathEdgeVert`):
/// the buffer at +4 plus `index << 5`.
pub fn edge_vert_at(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let buffer = e.mem.u32(this.addr() + 4);
    Ptr::new((index << 5).wrapping_add(buffer))
}

// Typed from 006b3140
/// The last element of that array (`006b3120(size - 1)`).
pub fn edge_vert_last(e: &mut Engine, this: Ptr) -> Ptr {
    let last = e.mem.u32(this.addr() + 8).wrapping_sub(1);
    e.call(EDGE_VERT_AT, &args![this, last]).ptr()
}

// Typed from 006b3180
/// Element 0 of the `BSSimpleArray` of 0x14-byte elements (the corridor's triangles,
/// `006b3160(this, 0)`).
pub fn triangle_first(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(TRI_AT, &args![this, 0u32]).ptr()
}

// Typed from 006b31a0
/// The last element of that array (`006b3160(size - 1)`).
pub fn triangle_last(e: &mut Engine, this: Ptr) -> Ptr {
    let last = e.mem.u32(this.addr() + 8).wrapping_sub(1);
    e.call(TRI_AT, &args![this, last]).ptr()
}

// Typed from 006b31c0
/// The `AStarSearch<PathSmootherPOVNode,PathSmootherPOVLink>` constructor: the vtable, the node
/// heap (`006a1f70`), the node map (`006b3de0`), the queue (`006b9470`); `BestNodeSoFar`,
/// `pLastSearchedNode`, `pStartAStarNode` null and `bIsRunningInTasklet` false. Returns `this`.
pub fn astar_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.mem.set_u32(p, ASTAR_SEARCH_VTABLE);
    e.call(NODE_HEAP_INIT, &args![p + NODE_HEAP]);
    e.call(NODE_MAP_CTOR, &args![p + NODE_MAP]);
    e.call(QUEUE_CTOR, &args![p + SEARCH_QUEUE]);
    e.mem.set_u32(p + BEST_NODE_SO_FAR, 0);
    e.mem.set_u32(p + LAST_SEARCHED_NODE, 0);
    e.mem.set_u32(p + START_NODE, 0);
    e.mem.set_u8(p + IN_TASKLET, 0);
    this
}

// Typed from 006b3270
/// The `AStarSearch` destructor body: the vtable, then the queue and the node map (`00483710` on
/// each) and the node heap (`00982610`).
pub fn astar_dtor(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    e.mem.set_u32(p, ASTAR_SEARCH_VTABLE);
    e.call(MAP_DTOR, &args![p + SEARCH_QUEUE]);
    e.call(MAP_DTOR, &args![p + NODE_MAP]);
    e.call(NODE_HEAP_DTOR, &args![p + NODE_HEAP]);
}

// Typed from 006b32f0
/// Adds the start node: `006b3420` with cost 0; a new node gets `estimate`, the 12-byte node data
/// at `data`, is queued (`006b3e10`) and becomes `pStartAStarNode`; returns the node (also an
/// existing one with a higher cost), null when an equal or cheaper one exists.
pub fn add_start_node(e: &mut Engine, this: Ptr, key: u32, data: Ptr, estimate: f32) -> u32 {
    let p = this.addr();
    e.with_stack(0xc, |e, frame| {
        let out = frame.addr() + 0xc - 0x4;
        match e.call(FIND_OR_ADD, &args![this, key, 0.0f32, out]).u32() {
            0 => {
                let node = e.mem.u32(out);
                e.mem.set_f32(node + NODE_HEURISTIC, x87_quiet(estimate));
                copy3(e, node + 8, data.addr());
                e.call(QUEUE_PUSH, &args![p + SEARCH_QUEUE, node]);
                e.mem.set_u32(p + START_NODE, node);
                node
            }
            1 => e.mem.u32(out),
            _ => 0,
        }
    })
}

// Typed from 006b3380
/// Runs the search. Stores whether this runs in a tasklet (`BSTaskletManager` instance
/// `00b00a00`, virtual slot +0xc on `0040fc90`'s value), searches (`006b3a30`) and builds the
/// path from the goal node it returns into `nodes` and `links` (`006b3cb0`); without one and with
/// `use_best`, from `BestNodeSoFar`. Returns whether the goal was reached.
pub fn run_search(e: &mut Engine, this: Ptr, nodes: Ptr, links: Ptr, use_best: u8) -> bool {
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    let value = e.call(THREAD_VALUE, &[]).u32();
    let in_tasklet = e.vcall(manager, 0xc, &args![value]).u8();
    e.mem.set_u8(this.addr() + IN_TASKLET, in_tasklet);
    let goal = e.call(SEARCH_LOOP, &args![this]).u32();
    let (found, node) = if goal != 0 {
        (true, goal)
    } else if use_best != 0 {
        (false, e.mem.u32(this.addr() + BEST_NODE_SO_FAR))
    } else {
        (false, 0)
    };
    if node != 0 {
        e.call(BUILD_PATH, &args![this, node, nodes, links]);
    }
    found
}

/// `006b3420`'s improve step: a node with the key and a higher cost is taken out of the queue
/// (`006a1fb0`), gets `cost` and is returned in `out` (1); an equal or lower one gives 2.
fn improve(e: &mut Engine, p: u32, out: Ptr, node: u32, cost: f32) -> u32 {
    if f64::from(cost) < f64::from(e.mem.f32(node + NODE_COST)) {
        e.mem.set_u32(out.addr(), node);
        e.call(QUEUE_REMOVE, &args![p + SEARCH_QUEUE, node]);
        e.mem.set_f32(node + NODE_COST, x87_quiet(cost));
        1
    } else {
        2
    }
}

// Typed from 006b3420
/// Looks `key` up in the node map's bucket (`00996840` gives the bucket index). A node with that
/// key and a higher cost is taken out of the queue (`006a1fb0`), gets `cost` and is returned in
/// `out` (1); one with an equal or lower cost, or an unordered one, gives 2; otherwise a new node
/// from the heap (`006b3d90`) with the key and cost is put at the bucket's head and returned in
/// `out` (0).
pub fn find_or_add_node(e: &mut Engine, this: Ptr, key: u32, cost: f32, out: Ptr) -> u32 {
    let p = this.addr();
    let index = e.call(BUCKET_INDEX, &args![p + NODE_MAP, key]).u32();
    let bucket = p + NODE_MAP + index.wrapping_mul(4);
    let head = e.mem.u32(bucket);
    if head != 0 {
        if e.mem.u32(head + NODE_KEY) == key {
            return improve(e, p, out, head, cost);
        }
        let mut node = e.mem.u32(head + NODE_NEXT_IN_BUCKET);
        while node != 0 {
            if e.mem.u32(node + NODE_KEY) == key {
                return improve(e, p, out, node, cost);
            }
            node = e.mem.u32(node + NODE_NEXT_IN_BUCKET);
        }
    }
    let node = e.call(HEAP_NEW_NODE, &args![p + NODE_HEAP]).u32();
    e.mem.set_u32(out.addr(), node);
    e.mem.set_u32(node + NODE_KEY, key);
    e.mem.set_f32(node + NODE_COST, x87_quiet(cost));
    let head = e.mem.u32(bucket);
    e.mem.set_u32(node + NODE_NEXT_IN_BUCKET, head);
    e.mem.set_u32(bucket, node);
    0
}

// Typed from 006b3850
/// `AStarSearch<PathSmootherPOVNode,PathSmootherPOVLink>::`scalar deleting destructor'` (Xbox
/// PDB): the destructor `006b3270`, then frees the object when bit 0 of `flags` is set; returns
/// `this`.
pub fn astar_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ASTAR_DTOR, &args![this]);
    free_if_flagged(e, this, flags)
}

// Typed from 006b3910
/// The `PathSmootherPOVLink` copy: `006985f0` on the two 8-byte parts (+0, +8) and `006cf900` on
/// the two locations (+0x10, +0x28), each from the same part of `other`. Returns `this`.
pub fn link_copy(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (p, o) = (this.addr(), other.addr());
    e.call(LINK_PART_COPY, &args![p, o]);
    e.call(LINK_PART_COPY, &args![p + 8, o + 8]);
    e.call(LOCATION_COPY, &args![p + 0x10, o + 0x10]);
    e.call(LOCATION_COPY, &args![p + 0x28, o + 0x28]);
    this
}

// Typed from 006b3970
/// `BSSimpleArray<PathSmootherPOVSearch::PathEdgeVert,1024>::`scalar deleting destructor'` (Xbox
/// PDB): the destructor `006b3710`, then frees the object when bit 0 of `flags` is set; returns
/// `this`.
pub fn edge_vert_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(EDGE_VERT_ARRAY_DTOR_BODY, &args![this]);
    free_if_flagged(e, this, flags)
}

// Typed from 006b3a00
/// `BSSimpleArray<NavMesh*,1024>::`scalar deleting destructor'` (Xbox PDB): the destructor
/// `006b3830`, then frees the object when bit 0 of `flags` is set; returns `this`.
pub fn navmesh_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(NAVMESH_ARRAY_DTOR_BODY, &args![this]);
    free_if_flagged(e, this, flags)
}

// Typed from 006b3a30
/// The A* search loop. With a scrap array of node pointers on the stack (`006b4220`, destroyed
/// with `006b42f0` on every way out), it takes the best node from the queue (`006b4350`) into
/// `pLastSearchedNode` (none: returns null) and makes it `BestNodeSoFar`. Then, while there is a
/// node: when virtual slot +8 (`IsGoalNode`, Xbox PDB) says it is the goal, it becomes
/// `BestNodeSoFar` and is returned; otherwise the array is cleared (`008454f0(0)`), filled by
/// virtual slot +4 (`GetNodeConnections`) and each child is taken out of the queue (`006a1fb0`),
/// returns null when it is the node's own parent, else gets the node as parent, is queued
/// (`006b3e10`) and becomes `BestNodeSoFar` when its value (`006b9130`) is below the best one's
/// (NaN: not below). In a tasklet it sleeps (`0040fca0(0)`) every 50 nodes. When the queue runs
/// out, `pLastSearchedNode` gets back the last node searched and the result is null.
pub fn search_loop_entry(e: &mut Engine, this: Ptr) -> u32 {
    let queue = Ptr::new(this.addr() + SEARCH_QUEUE);
    e.with_stack(0x14, |e, scrap| {
        e.call(SCRAP_ARRAY_CTOR, &args![scrap]);
        let result = search_loop(e, this, queue, scrap);
        e.call(SCRAP_ARRAY_DTOR, &args![scrap]);
        result
    })
}

/// The body of `006b3a30` between the scrap array's constructor and destructor.
fn search_loop(e: &mut Engine, this: Ptr, queue: Ptr, scrap: Ptr) -> u32 {
    let p = this.addr();
    let mut last = e.mem.u32(p + LAST_SEARCHED_NODE);
    let first = e.call(QUEUE_POP, &args![queue]).u32();
    e.mem.set_u32(p + LAST_SEARCHED_NODE, first);
    if first == 0 {
        return 0;
    }
    e.mem.set_u32(p + BEST_NODE_SO_FAR, first);
    let mut steps = 0u32;
    loop {
        let node = e.mem.u32(p + LAST_SEARCHED_NODE);
        if node == 0 {
            break;
        }
        if e.vcall(p, 8, &args![node]).u8() != 0 {
            e.mem.set_u32(p + BEST_NODE_SO_FAR, node);
            return node;
        }
        e.call(ARRAY_CLEAR, &args![scrap, 0u32]);
        e.vcall(p, 4, &args![node, scrap]);
        let mut index = 0u32;
        while index < e.call(ARRAY_SIZE, &args![scrap.addr()]).u32() {
            let slot = e.call(ARRAY_WORD_AT, &args![scrap, index]).u32();
            let child = e.mem.u32(slot);
            e.call(QUEUE_REMOVE, &args![queue, child]);
            let node = e.mem.u32(p + LAST_SEARCHED_NODE);
            let parent = e.mem.u32(node + NODE_PARENT);
            if parent == child {
                return 0;
            }
            e.mem.set_u32(child + NODE_PARENT, node);
            e.call(QUEUE_PUSH, &args![queue, child]);
            let child_value = e.call(NODE_VALUE, &args![child]).f64();
            let best = e.mem.u32(p + BEST_NODE_SO_FAR);
            let best_value = e.call(NODE_VALUE, &args![best]).f64();
            if child_value < best_value {
                e.mem.set_u32(p + BEST_NODE_SO_FAR, child);
            }
            index += 1;
        }
        if e.mem.u8(p + IN_TASKLET) != 0 {
            steps += 1;
            if steps == 0x32 {
                steps = 0;
                e.call(SLEEP, &args![0u32]);
            }
        }
        last = e.mem.u32(p + LAST_SEARCHED_NODE);
        let next = e.call(QUEUE_POP, &args![queue]).u32();
        e.mem.set_u32(p + LAST_SEARCHED_NODE, next);
    }
    e.mem.set_u32(p + LAST_SEARCHED_NODE, last);
    0
}

// Typed from 006b3cb0
/// Builds the path ending at `node`: counts the nodes up the parent chain, sizes `nodes` to that
/// count (`006a8890(count, 1)`) and `links` to one less (`006b4450(count - 1, 1)`), then walks
/// the chain again from the last index down: each node's 12-byte `NodeData` is copied into `nodes`
/// (`006a1440`) and, above index 0, its `ParentLink` into `links[index - 1]` (`006b3910`). False
/// for a null `node`, true otherwise.
pub fn build_path(e: &mut Engine, _this: Ptr, node: Ptr, nodes: Ptr, links: Ptr) -> bool {
    if node.addr() == 0 {
        return false;
    }
    let mut count = 0u32;
    let mut at = node;
    while at.addr() != 0 {
        count = count.wrapping_add(1);
        at = Ptr::new(e.mem.u32(at.addr() + NODE_PARENT));
    }
    e.call(SET_SIZE_NODES, &args![nodes, count, 1u32]);
    e.call(LINK_SET_SIZE, &args![links, count.wrapping_sub(1), 1u32]);
    let mut at = node;
    let mut index = count.wrapping_sub(1);
    while at.addr() != 0 {
        let data = at.addr() + 8;
        let slot = e.call(NODE_DATA_SLOT, &args![nodes, index]).u32();
        copy3(e, slot, data);
        if (index as i32) > 0 {
            // By address like the translation: `006b30e0` is a registered member another file
            // also calls, and the differential needs the call in the log.
            let link = e.call(LINK_AT, &args![links, index.wrapping_sub(1)]).u32();
            e.call(LINK_COPY, &args![link, at.addr() + 0x14]);
        }
        at = Ptr::new(e.mem.u32(at.addr() + NODE_PARENT));
        index = index.wrapping_sub(1);
    }
    true
}

// Typed from 006b3d90
/// A new A* node from the node heap: 0x68 bytes from `006a1f90(0x68, heap)` (cdecl) and, when not
/// null, the node constructor `006b43f0`; null otherwise.
pub fn heap_new_node(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(NODE_HEAP_ALLOC, &args![0x68u32, this]).u32();
    if block != 0 {
        e.call(NODE_CTOR, &args![block]).u32()
    } else {
        0
    }
}

// Typed from 006b3e10
/// Queues `node` in the `AStarQueue` (Xbox PDB): the bucket index comes from `006f4790(node)`; the
/// node goes before the first node of the bucket's list whose value (`006b9710`) is not below its
/// own (NaN included), linked through `pNextNode` / `ppPrevNode`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub fn queue_push(e: &mut Engine, this: Ptr, node: Ptr) {
    let index = e.call(QUEUE_BUCKET, &args![this, node]).u32();
    let mut slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(4);
    loop {
        let current = e.mem.u32(slot);
        if current == 0 {
            break;
        }
        let current_value = e.call(QUEUE_VALUE, &args![current]).f64();
        let node_value = e.call(QUEUE_VALUE, &args![node]).f64();
        // FCOMP; TEST AH,0x41: on only while the node's value is above.
        if !(current_value < node_value) {
            break;
        }
        slot = current + NODE_NEXT;
    }
    let current = e.mem.u32(slot);
    if current != 0 {
        e.mem
            .set_u32(current + NODE_PREV_SLOT, node.addr() + NODE_NEXT);
    }
    e.mem.set_u32(node.addr() + NODE_NEXT, current);
    e.mem.set_u32(node.addr() + NODE_PREV_SLOT, slot);
    e.mem.set_u32(slot, node.addr());
}

// Typed from 006b3fd0
/// The link array's new-element index (see [`index_of_new`]; grows with `006b4590`).
pub fn link_index_of_new(e: &mut Engine, this: Ptr) -> u32 {
    index_of_new(e, this, LINK_GROW)
}

// Typed from 006b4190
/// The `PathEdgeVert` array initialiser: the `006b3eb0` shape, with `006b40f0(buffer, size)`
/// constructing the elements.
pub fn edge_vert_init(e: &mut Engine, this: Ptr, reserved_hint: u32, size: u32) {
    init_array(e, this, reserved_hint, size, |e, buffer| {
        e.call(CONSTRUCT_EDGE_VERTS, &args![this, buffer, size]);
    });
}

// Typed from 006b4220
/// The `BSScrapArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>` constructor: the
/// base constructor `006b4670`, the class's vtable, the thread's scrap heap
/// (`MemoryManager::GetThreadScrapHeap` `00aa42e0` on `00401020`'s manager) in `pScrapHeap`
/// (+0x10, Xbox PDB), then `006b3eb0(0, 0)`. Returns `this`.
pub fn scrap_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NODE_ARRAY_CTOR, &args![this]);
    e.mem.set_u32(this.addr(), ASTAR_NODE_SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &[]).u32();
    let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    e.call(ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006b42a0
/// The `BSSimpleArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>` destructor body
/// (vtable, `008454f0(1)`).
pub fn astar_node_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ASTAR_NODE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006b42c0
/// `BSSimpleArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>::`scalar deleting
/// destructor'` (Xbox PDB): the destructor `006b42a0`, then frees the object when bit 0 of `flags`
/// is set; returns `this`.
pub fn node_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ASTAR_NODE_ARRAY_DTOR, &args![this]);
    free_if_flagged(e, this, flags)
}

// Typed from 006b42f0
/// The `BSScrapArray` destructor body: its vtable, `008454f0(1)`, then the base destructor
/// `006b42a0`.
pub fn scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ASTAR_NODE_SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
    e.call(ASTAR_NODE_ARRAY_DTOR, &args![this]);
}

// Typed from 006b4350
/// Takes the head node of the first non-empty bucket of the `AStarQueue` (20 buckets from +4) out
/// of the queue: its next node (with `ppPrevNode` set to the bucket) becomes the head, and the
/// node's `ppPrevNode` / `pNextNode` are cleared. Null when every bucket is empty.
pub fn queue_pop(e: &mut Engine, this: Ptr) -> u32 {
    for index in 0..0x14u32 {
        let slot = this.addr() + 4 + index * 4;
        let head = e.mem.u32(slot);
        if head == 0 {
            continue;
        }
        let next = e.mem.u32(head + NODE_NEXT);
        if next != 0 {
            e.mem.set_u32(next + NODE_PREV_SLOT, slot);
            e.mem.set_u32(slot, next);
        } else {
            e.mem.set_u32(slot, 0);
        }
        e.mem.set_u32(head + NODE_PREV_SLOT, 0);
        e.mem.set_u32(head + NODE_NEXT, 0);
        return head;
    }
    0
}

// Typed from 006b43f0
/// The `AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>` constructor: costs 0.0, the parent
/// link constructed (`006b1d80`), parent, queue links, key and bucket link 0 (`NodeData` is left
/// as it is). Returns `this`.
pub fn node_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.mem.set_f32(p + NODE_COST, 0.0);
    e.mem.set_f32(p + NODE_HEURISTIC, 0.0);
    e.call(PARENT_LINK_CTOR, &args![p + 0x14]);
    e.mem.set_u32(p + NODE_PARENT, 0);
    e.mem.set_u32(p + NODE_PREV_SLOT, 0);
    e.mem.set_u32(p + NODE_NEXT, 0);
    e.mem.set_u32(p + NODE_KEY, 0);
    e.mem.set_u32(p + NODE_NEXT_IN_BUCKET, 0);
    this
}

// Typed from 006b4450
/// `SetSize` shape of the link array (0x40-byte elements). 0: `008454f0(shrink)`. Above the
/// reserve: the buffer from virtual slot +4 (no reserve yet) or `006b4590(count, size)`, the
/// reserve becomes `count`, the new elements are prepared (`006a2630`). Below the size: the
/// dropped elements go through `0072ba80`, and with `shrink` and `count` at most a quarter of the
/// reserve, `006b4590(count, count)` makes `count` the reserve. Otherwise the new elements are
/// prepared (`006a2630`). The size becomes `count`.
pub fn link_set_size(e: &mut Engine, this: Ptr, count: u32, shrink: u8) {
    let p = this.addr();
    let link_slot = |e: &mut Engine, index: u32| (index << 6).wrapping_add(e.mem.u32(p + 4));
    if count == 0 {
        e.call(ARRAY_CLEAR, &args![this, u32::from(shrink)]);
        return;
    }
    if count > e.mem.u32(p + 0xc) {
        if e.mem.u32(p + 0xc) == 0 {
            let buffer = e.vcall(p, 4, &args![count]).u32();
            e.mem.set_u32(p + 4, buffer);
        } else {
            let size = e.mem.u32(p + 8);
            e.call(LINK_GROW, &args![this, count, size]);
        }
        e.mem.set_u32(p + 0xc, count);
        let size = e.mem.u32(p + 8);
        let first = link_slot(e, size);
        e.call(LINK_PREPARE, &args![this, first, count.wrapping_sub(size)]);
    } else if count < e.mem.u32(p + 8) {
        let size = e.mem.u32(p + 8);
        let first = link_slot(e, count);
        e.call(DROP_ELEMENTS, &args![this, first, size.wrapping_sub(count)]);
        e.mem.set_u32(p + 8, count);
        if shrink != 0 && count <= e.mem.u32(p + 0xc) >> 2 {
            e.call(LINK_GROW, &args![this, count, count]);
            e.mem.set_u32(p + 0xc, count);
        }
        return;
    } else {
        let size = e.mem.u32(p + 8);
        let first = link_slot(e, size);
        e.call(LINK_PREPARE, &args![this, first, count.wrapping_sub(size)]);
    }
    e.mem.set_u32(p + 8, count);
}

// Typed from 006b4590
/// The link array's buffer change to `capacity` elements. Without a buffer: virtual slot +4
/// (`_Allocate`, Xbox PDB) and the reserve becomes `capacity`. When `size` equals the reserve:
/// virtual slot +0xc (`_Reallocate`) with the buffer and `capacity`. Otherwise a new buffer from
/// slot +4, the `size` elements moved into it (`004a9b50(new, old, size)`), the old buffer
/// released (`006a8500`), and the new one stored. The reserve is set by the callers in the last two
/// cases.
pub fn link_grow(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    let p = this.addr();
    let buffer = e.mem.u32(p + 4);
    if buffer == 0 {
        let buffer = e.vcall(p, 4, &args![capacity]).u32();
        e.mem.set_u32(p + 4, buffer);
        e.mem.set_u32(p + 0xc, capacity);
    } else if size == e.mem.u32(p + 0xc) {
        let buffer = e.vcall(p, 0xc, &args![buffer, capacity]).u32();
        e.mem.set_u32(p + 4, buffer);
    } else {
        let fresh = e.vcall(p, 4, &args![capacity]).u32();
        let old = e.mem.u32(p + 4);
        typed_call!(
            forms::FAMILY,
            0x004a_9b50,
            forms::scene_info::move_entries(e, p, fresh, old, size)
        );
        e.call(RELEASE_BUFFER, &args![this]);
        e.mem.set_u32(p + 4, fresh);
    }
}

// Typed from 006b4640
/// `BSScrapArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>::`scalar deleting
/// destructor'` (Xbox PDB): the destructor `006b42f0`, then frees the object when bit 0 of `flags`
/// is set; returns `this`.
pub fn scrap_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SCRAP_ARRAY_DTOR, &args![this]);
    free_if_flagged(e, this, flags)
}

// Typed from 006b4670
/// The `BSSimpleArray<AStarNode<PathSmootherPOVNode,PathSmootherPOVLink>*,1024>` constructor
/// (vtable, `006b3eb0(0, 0)`). Returns `this`.
pub fn astar_node_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ASTAR_NODE_ARRAY_VTABLE);
    e.call(ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}
