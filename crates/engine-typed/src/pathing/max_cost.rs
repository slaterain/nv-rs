//! The max-cost navmesh search (`NavMeshSearchMaxCost`): its destructor body, the destructors of
//! its node arrays, its scalar deleting destructor, its goal test and best-node getter, the scrap
//! node/link array constructors, allocate and reallocate with their scalar deleting destructors,
//! `BuildNodePath`, the point search (`006ab670`) and `GetNodeConnections`.

use super::layout::{NavMesh, Point2, SearchLocation};
use super::FAMILY;
use crate::culling::layout::NiPoint3;
use crate::native::to_float;
use crate::{extra_data, forms};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The vtable `NavMeshSearchMaxCost` stores at `+0` (RTTI `.?AVNavMeshSearchMaxCost@@`).
const MAX_COST_VTABLE: u32 = 0x0106_b87c;
/// The vtable of `BSSimpleArray<NavMeshSearchNode,1024>` (RTTI
/// `.?AV?$BSSimpleArray@UNavMeshSearchNode@@$0EAA@@@`).
const SIMPLE_ARRAY_VTABLE: u32 = 0x0106_b8a0;
/// The vtable of `BSScrapArray<NavMeshSearchNode,1024>` (RTTI
/// `.?AV?$BSScrapArray@UNavMeshSearchNode@@$0EAA@@@`).
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_b88c;

/// Callees.
const BASE_DTOR: u32 = 0x006a_6b00;
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// `bHasGoalNode` of `NavMeshSearchMaxCost` (+0x20A8, past the `AStarSearch` base).
const HAS_GOAL_NODE: u32 = 0x20a8;
/// `BestNodeSoFar` (+0x2048).
const BEST_NODE_SO_FAR: u32 = 0x2048;

/// `NavMeshSearch`/`NavMeshSearchMaxCost` fields (Xbox PDB names, PC offsets).
const CURRENT_REQUEST: u32 = 0x2058;
const START_NODE: u32 = 0x205c;
const GOAL_NODE: u32 = 0x2070;
const MAX_DIST: u32 = 0x20a4;

/// The vtable of `BSScrapArray<NavMeshSearchLink,1024>` (RTTI
/// `.?AV?$BSScrapArray@UNavMeshSearchLink@@$0EAA@@@`).
const SCRAP_ARRAY_SEARCH_LINK_VTABLE: u32 = 0x0106_b8b4;
/// The scrap-array allocation alignment the code reads (`010a2720`).
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// `BSScrapArray`'s scrap heap pointer (+0x10).
const SCRAP_HEAP: u32 = 0x10;
/// Size of a `NavMeshSearchNode` (the code's `IMUL ECX,ECX,0x14`).
const SEARCH_NODE_SIZE: u32 = 0x14;

/// Callees by address (not typed).
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
const LINK_ARRAY_DTOR: u32 = 0x006a_bdc0;
const LINK_SCRAP_ARRAY_DTOR: u32 = 0x006a_bde0;
const COPY: u32 = 0x0040_1460;
const SEARCH_RESET: u32 = 0x006a_7c40;
const ADD_START_NODE: u32 = 0x006a_7c90;
const SEARCH: u32 = 0x006a_7d60;
const NODE_FOR_KEY: u32 = 0x006a_7e00;
const SET_NODE_DATA: u32 = 0x006a_6ef0;
const RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
const REQUEST_FLAG: u32 = 0x0073_cb80;
const CLOSED_DOOR_INFO: u32 = 0x0069_9af0;
const DOOR_LOCK_CTOR: u32 = 0x0050_1d20;
const DOOR_LOCK_DTOR: u32 = 0x0050_1e50;
const CAN_UNLOCK: u32 = 0x0050_2450;
const IS_MINIMAL_USE: u32 = 0x0051_8000;
const ARRAY_PUSH: u32 = 0x007c_b2e0;
/// `00401020` (unnamed in the engine map): the scrap-heap holder; `00aa42e0`: the heap of the holder.
const CURRENT_THREAD_HEAP_HOLDER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;

// Typed from 006ab480
/// `NavMeshSearchMaxCost`'s destructor body: the class's vtable at `+0` of `this`, then the
/// `NavMeshSearch` destructor (`006a6b00`, which stores that class's vtable `0106b63c`).
pub fn dtor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAX_COST_VTABLE);
    e.call(BASE_DTOR, &args![this]);
}

// Typed from 006abc30
/// `BSSimpleArray<NavMeshSearchNode,1024>`'s destructor body (by the vtable it stores): the class's
/// vtable at `+0`, then the array's release (`008454f0(this, 1)`).
pub fn simple_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006abc50
/// `BSScrapArray<NavMeshSearchNode,1024>`'s destructor body (by the vtable it stores): the scrap
/// array's vtable at `+0`, the array's release (`008454f0(this, 1)`), then the base `BSSimpleArray`
/// destructor body (`006abc30`).
pub fn scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    typed_call!(FAMILY, 0x006a_bc30, simple_array_dtor(e, this));
}

// Typed from 006ab450
/// `NavMeshSearchMaxCost::scalar deleting destructor` (Xbox PDB): the destructor body (`006ab480`),
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_b480, dtor_body(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006abb60
/// `NavMeshSearchMaxCost::IsGoalNode` (Xbox PDB): false without a goal node (`bHasGoalNode`
/// +0x20A8), else `NavMeshSearch::IsGoalNode` (`006a79c0`).
pub fn is_goal_node(e: &mut Engine, this: Ptr, node: Ptr) -> bool {
    if e.mem.u8(this.addr() + HAS_GOAL_NODE) == 0 {
        return false;
    }
    let goal: bool = typed_call!(
        FAMILY,
        0x006a_79c0,
        super::search::is_goal(e, this.cast(), node)
    );
    goal
}

// Typed from 006abb90
/// `BestNodeSoFar` (+0x2048).
pub fn best_node_so_far(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + BEST_NODE_SO_FAR)
}

/// `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// `operator delete` when bit 0 of `flags` is set; answers `this`.
fn delete_if(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// `NavMesh::GetCenter` into `temp`, copied through the FPU to `to`.
fn center_into(e: &mut Engine, navmesh: u32, triangle: u16, temp: u32, to: u32) {
    let center = typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::<NavMesh>::new(navmesh),
            Ptr::<NiPoint3>::new(temp),
            triangle
        )
    );
    for i in 0..3 {
        let word = x87_quiet_bits(e.mem.u32(center.addr() + 4 * i));
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The distance from the start node's center to the goal node's (`006a6eb0` into `goal_temp` and
/// `start_temp`, `00439ef0` into `difference`, `00457990`), stored as a float.
fn start_to_goal(
    e: &mut Engine,
    this: u32,
    goal_temp: u32,
    difference: u32,
    start_temp: u32,
) -> u32 {
    let goal = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            Ptr::<SearchLocation>::new(this + GOAL_NODE),
            Ptr::<NiPoint3>::new(goal_temp)
        )
    )
    .addr();
    let start = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            Ptr::<SearchLocation>::new(this + START_NODE),
            Ptr::<NiPoint3>::new(start_temp)
        )
    )
    .addr();
    let delta = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(start),
            Ptr::<NiPoint3>::new(difference),
            Ptr::<NiPoint3>::new(goal)
        )
    )
    .addr();
    to_float(f64::from(typed_call!(
        FAMILY,
        0x0045_7990,
        super::point::length(e, Ptr::<NiPoint3>::new(delta))
    )))
    .to_bits()
}

// Typed from 006abbb0
/// The constructor of `BSScrapArray<NavMeshSearchNode,1024>`: the `BSSimpleArray` base (`006abf60`,
/// whose `009a3d00(this, 0, 0)` the typed base clears inline), its own vtable, the scrap heap at
/// +0x10 (`00aa42e0` on the holder `00401020` returns). Returns `this`.
pub fn scrap_node_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x006a_bf60,
        super::search::search_node_array_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let holder = e.call(CURRENT_THREAD_HEAP_HOLDER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![holder]).u32();
    e.mem.set_u32(this.addr() + SCRAP_HEAP, heap);
    this
}

// Typed from 006abd40
/// The constructor of `BSScrapArray<NavMeshSearchLink,1024>`: the `BSSimpleArray` base (`006abf90`),
/// its own vtable, the scrap heap at +0x10, then `006b3f40(this, 0, 0)`. Returns `this`.
pub fn scrap_link_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x006a_bf90,
        super::search::search_link_array_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_SEARCH_LINK_VTABLE);
    let holder = e.call(CURRENT_THREAD_HEAP_HOLDER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![holder]).u32();
    e.mem.set_u32(this.addr() + SCRAP_HEAP, heap);
    typed_call!(
        FAMILY,
        0x006b_3f40,
        super::search::init_nodes(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006abcb0
/// `BSScrapArray<NavMeshSearchNode,1024>::_Allocate`: `count` nodes of 0x14 bytes from the array's
/// scrap heap (+0x10) through `ScrapHeap::Allocate`, aligned as the global at `010a2720` says.
pub fn scrap_node_array_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let alignment: u32 = e.global(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + SCRAP_HEAP);
    e.call(
        SCRAP_HEAP_ALLOCATE,
        &args![heap, count.wrapping_mul(SEARCH_NODE_SIZE), alignment],
    )
    .u32()
}

// Typed from 006abce0
/// `BSScrapArray<NavMeshSearchNode,1024>::_Reallocate` (`RET 8`): a new buffer of `count` 0x14-byte
/// nodes from the scrap heap, the current size's nodes copied from `old` (`00401460`), `old` freed
/// (`ScrapHeap::Deallocate`). Returns the new buffer.
pub fn scrap_node_array_reallocate(e: &mut Engine, this: Ptr, old: u32, count: u32) -> u32 {
    let alignment: u32 = e.global(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + SCRAP_HEAP);
    let buffer = e
        .call(
            SCRAP_HEAP_ALLOCATE,
            &args![heap, count.wrapping_mul(SEARCH_NODE_SIZE), alignment],
        )
        .u32();
    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    e.call(
        COPY,
        &args![buffer, old, size.wrapping_mul(SEARCH_NODE_SIZE)],
    );
    let heap = e.mem.u32(this.addr() + SCRAP_HEAP);
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, old]);
    buffer
}

// Typed from 006abea0
/// `BSSimpleArray<NavMeshSearchNode,1024>::scalar deleting destructor`: `006abc30`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn simple_node_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_bc30, simple_array_dtor(e, this));
    delete_if(e, this, flags)
}

// Typed from 006abed0
/// `BSSimpleArray<NavMeshSearchLink,1024>::scalar deleting destructor`: `006abdc0`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn simple_link_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(LINK_ARRAY_DTOR, &args![this]);
    delete_if(e, this, flags)
}

// Typed from 006abf00
/// `BSScrapArray<NavMeshSearchNode,1024>::scalar deleting destructor`: `006abc50`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn scrap_node_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_bc50, scrap_array_dtor(e, this));
    delete_if(e, this, flags)
}

// Typed from 006abf30
/// `BSScrapArray<NavMeshSearchLink,1024>::scalar deleting destructor`: `006abde0`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn scrap_link_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(LINK_SCRAP_ARRAY_DTOR, &args![this]);
    delete_if(e, this, flags)
}

// Typed from 006ab4a0
/// `NavMeshSearchMaxCost::BuildNodePath` (Xbox PDB; `RET 0x14`: the request, the start node data, the
/// goal location, the node and link arrays): keeps the start node and request, empties both arrays
/// (`008454f0` with 0), resets the search (`006a7c40`); a goal location without the flag `006a9520`
/// that resolves (`006dd6f0`) and gives a navmesh and triangle (`006dd640`) becomes the goal node
/// (with its center; `bHasGoalNode` set). Adds the start node (`006a7c90`, heuristic the distance
/// between the start and goal nodes' centers) and returns the search's result (`006a7d60(nodes,
/// links, 0)`).
#[allow(clippy::too_many_arguments)]
pub fn build_node_path(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    start: Ptr,
    goal: u32,
    nodes: u32,
    links: u32,
) -> bool {
    let base = this.addr();
    e.with_stack(0x4c, |e, locals| {
        let ebp = locals.addr() + 0x4c;
        copy_words(e, base + START_NODE, start.addr(), 5);
        e.mem.set_u32(base + CURRENT_REQUEST, request);
        e.call(ARRAY_RELEASE, &args![nodes, 0u32]);
        e.call(ARRAY_RELEASE, &args![links, 0u32]);
        e.call(SEARCH_RESET, &args![this]);
        if !typed_call!(
            FAMILY,
            0x006a_9520,
            super::location::is_valid(e, Ptr::<super::layout::PathingLocation>::new(goal))
        ) && e.call(RESOLVE_NAVMESH_INFO, &args![goal, 0u32]).u8() != 0
        {
            let holder = ebp - 0x18;
            typed_call!(
                extra_data::FAMILY,
                0x0042_fb00,
                extra_data::arrays::navmesh_ptr_null(e, holder)
            );
            if typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(
                    e,
                    Ptr::<super::layout::PathingLocation>::new(goal),
                    Ptr::new(holder),
                    Ptr::new(ebp - 0x14)
                )
            ) {
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                e.mem.set_u32(base + GOAL_NODE, navmesh);
                let triangle = e.mem.u16(ebp - 0x14);
                e.mem.set_u16(base + GOAL_NODE + 4, triangle);
                let navmesh = e.mem.u32(base + GOAL_NODE);
                let triangle = e.mem.u16(base + GOAL_NODE + 4);
                center_into(e, navmesh, triangle, ebp - 0x24, base + GOAL_NODE + 8);
                e.mem.set_u8(base + HAS_GOAL_NODE, 1);
            }
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
        }
        let heuristic = start_to_goal(e, base, ebp - 0x3c, ebp - 0x48, ebp - 0x30);
        let navmesh = e.mem.u32(start.addr());
        let triangle = e.mem.u16(start.addr() + 4);
        let key = typed_call!(
            FAMILY,
            0x006a_94f0,
            super::search::node_key(e, this, Ptr::new(navmesh), triangle)
        );
        e.call(ADD_START_NODE, &args![this, key, start, heuristic]);
        e.call(SEARCH, &args![this, nodes, links, 0u32]).u8() != 0
    })
}

// Typed from 006ab670
/// `RET 0x18` (out, an unread word, the start node data, a point, the goal node data, the maximum
/// distance): sets the start node (with its center), adds it (`006a7c90`, heuristic the distance to
/// the goal node's center), takes the goal node unless it is null with triangle 0xFFFF
/// (`bHasGoalNode`, with its center) and `fMaxDist`, and searches (`006a7d60` with local scrap
/// arrays, `006abbb0` and `006abd40`). Found: `point` is copied to `out`; not found: the center of
/// `BestNodeSoFar` (`006abb90`, `006a6eb0`). Returns `out`.
#[allow(clippy::too_many_arguments)]
pub fn search_point(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_0c: u32,
    start: Ptr,
    point: Ptr,
    goal: Ptr,
    max_dist: f32,
) -> Ptr {
    let base = this.addr();
    e.with_stack(0x74, |e, locals| {
        let ebp = locals.addr() + 0x74;
        let navmesh = e.mem.u32(start.addr());
        e.mem.set_u32(base + START_NODE, navmesh);
        let triangle = e.mem.u16(start.addr() + 4);
        e.mem.set_u16(base + START_NODE + 4, triangle);
        let navmesh = e.mem.u32(base + START_NODE);
        let triangle = e.mem.u16(base + START_NODE + 4);
        center_into(e, navmesh, triangle, ebp - 0x18, base + START_NODE + 8);
        let heuristic = start_to_goal(e, base, ebp - 0x58, ebp - 0x64, ebp - 0x4c);
        let navmesh = e.mem.u32(base + START_NODE);
        let triangle = e.mem.u16(base + START_NODE + 4);
        let key = typed_call!(
            FAMILY,
            0x006a_94f0,
            super::search::node_key(e, this, Ptr::new(navmesh), triangle)
        );
        e.call(
            ADD_START_NODE,
            &args![this, key, base + START_NODE, heuristic],
        );
        let goal = goal.addr();
        if e.mem.u32(goal) != 0 || e.mem.u16(goal + 4) != 0xffff {
            e.mem.set_u8(base + HAS_GOAL_NODE, 1);
            let navmesh = e.mem.u32(goal);
            e.mem.set_u32(base + GOAL_NODE, navmesh);
            let triangle = e.mem.u16(goal + 4);
            e.mem.set_u16(base + GOAL_NODE + 4, triangle);
            let navmesh = e.mem.u32(base + GOAL_NODE);
            let triangle = e.mem.u16(base + GOAL_NODE + 4);
            let center = typed_call!(
                FAMILY,
                0x0055_8220,
                super::navmesh::center(
                    e,
                    Ptr::<NavMesh>::new(navmesh),
                    Ptr::<NiPoint3>::new(ebp - 0x70),
                    triangle
                )
            )
            .addr();
            copy_words(e, ebp - 0x18, center, 3);
            for i in 0..3 {
                let word = x87_quiet_bits(e.mem.u32(ebp - 0x18 + 4 * i));
                e.mem.set_u32(base + GOAL_NODE + 8 + 4 * i, word);
            }
        } else {
            e.mem.set_u8(base + HAS_GOAL_NODE, 0);
        }
        e.mem
            .set_u32(base + MAX_DIST, x87_quiet_bits(max_dist.to_bits()));
        let node_array = ebp - 0x40;
        let link_array = ebp - 0x2c;
        typed_call!(
            FAMILY,
            0x006a_bbb0,
            scrap_node_array_ctor(e, Ptr::new(node_array))
        );
        typed_call!(
            FAMILY,
            0x006a_bd40,
            scrap_link_array_ctor(e, Ptr::new(link_array))
        );
        let found = e
            .call(SEARCH, &args![this, node_array, link_array, 0u32])
            .u8();
        if found != 0 {
            copy_words(e, out.addr(), point.addr(), 3);
        } else {
            let best = typed_call!(FAMILY, 0x006a_bb90, best_node_so_far(e, this));
            typed_call!(
                FAMILY,
                0x006a_6eb0,
                super::search::location_center(e, Ptr::<SearchLocation>::new(best + 8), out.cast())
            );
        }
        e.call(LINK_SCRAP_ARRAY_DTOR, &args![link_array]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            scrap_array_dtor(e, Ptr::new(node_array))
        );
        out
    })
}

/// One edge `edge` of [`get_node_connections`]; adds a connection unless the edge is skipped.
fn max_cost_connection(
    e: &mut Engine,
    this: u32,
    ebp: u32,
    node: u32,
    connections: u32,
    edge: u32,
) {
    let navmesh = e.mem.u32(node + 8);
    let triangle = e.mem.u16(node + 0xc);
    let next_navmesh = ebp - 0x1c;
    let next_triangle = ebp - 0x14;
    let matched = typed_call!(
        FAMILY,
        0x0068_f460,
        super::navmesh::matching_edge(
            e,
            Ptr::<NavMesh>::new(navmesh),
            triangle,
            edge as i32,
            Ptr::new(next_navmesh),
            Ptr::new(next_triangle),
            Ptr::new(ebp - 0x18)
        )
    );
    if !matched {
        return;
    }
    let navmesh = e.mem.u32(node + 8);
    let triangle = e.mem.u16(node + 0xc);
    let info = typed_call!(
        FAMILY,
        0x0068_f230,
        super::navmesh::edge_info(e, Ptr::<NavMesh>::new(navmesh), triangle, edge as i32)
    );
    if info != 0 && e.mem.u32(info) == 1 {
        return;
    }
    let center = ebp - 0x28;
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::new(e.mem.u32(next_navmesh)),
            Ptr::<NiPoint3>::new(center),
            e.mem.u16(next_triangle)
        )
    );
    let here = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            Ptr::<SearchLocation>::new(node + 8),
            Ptr::<NiPoint3>::new(ebp - 0x68)
        )
    )
    .addr();
    let step = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(center),
            Ptr::<NiPoint3>::new(ebp - 0x74),
            Ptr::<NiPoint3>::new(here)
        )
    )
    .addr();
    let length = f64::from(typed_call!(
        FAMILY,
        0x0058_9850,
        super::point::length_2d(e, Ptr::<Point2>::new(step))
    ));
    // FADD m32; FSTP dword: one operation with the node's cost float, stored.
    let cost = to_float(length + f64::from(e.mem.f32(node)));
    e.mem.set_u32(ebp - 0x30, cost.to_bits());
    // FCOM; the cost must not exceed `fMaxDist` (unordered passes).
    if f64::from(e.mem.f32(this + MAX_DIST)) < f64::from(cost) {
        return;
    }
    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(
            e,
            Ptr::<NavMesh>::new(e.mem.u32(next_navmesh)),
            e.mem.u16(next_triangle)
        )
    );
    if typed_call!(
        FAMILY,
        0x0069_1140,
        super::navmesh::has_flags(e, record, 0x1000)
    ) {
        let request = e.mem.u32(this + CURRENT_REQUEST);
        if e.call(REQUEST_FLAG, &args![request]).u8() != 0 {
            return;
        }
        let info = e
            .call(
                CLOSED_DOOR_INFO,
                &args![e.mem.u32(next_navmesh), u32::from(e.mem.u16(next_triangle))],
            )
            .u32();
        let door = e.mem.u32(info);
        e.mem.set_u32(ebp - 0x3c, door);
        let lock = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, door)
        );
        e.mem.set_u32(ebp - 0x38, lock);
        if lock != 0 {
            let temp_lock = ebp - 0x5c;
            e.call(DOOR_LOCK_CTOR, &args![temp_lock, lock]);
            let request = e.mem.u32(this + CURRENT_REQUEST);
            let actor = typed_call!(FAMILY, 0x006c_9900, super::search::at_5c(e, request));
            e.mem.set_u32(ebp - 0x40, actor);
            let can = e
                .call(CAN_UNLOCK, &args![temp_lock, actor, lock, ebp - 0x41])
                .u8();
            if can == 0 {
                e.call(DOOR_LOCK_DTOR, &args![temp_lock]);
                return;
            }
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, lock));
            if e.call(IS_MINIMAL_USE, &args![form]).u8() != 0 {
                e.call(DOOR_LOCK_DTOR, &args![temp_lock]);
                return;
            }
            e.call(DOOR_LOCK_DTOR, &args![temp_lock]);
        }
    }
    let cost = x87_quiet_bits(e.mem.u32(ebp - 0x30));
    let next = ebp - 0x2c;
    let key = typed_call!(
        FAMILY,
        0x006a_94f0,
        super::search::node_key(
            e,
            Ptr::new(this),
            Ptr::new(e.mem.u32(next_navmesh)),
            e.mem.u16(next_triangle)
        )
    );
    match e.call(NODE_FOR_KEY, &args![this, key, cost, next]).u32() {
        0 => {
            let new_node = e.mem.u32(next);
            e.call(
                SET_NODE_DATA,
                &args![
                    this,
                    new_node,
                    e.mem.u32(next_navmesh),
                    u32::from(e.mem.u16(next_triangle))
                ],
            );
        }
        1 => {}
        _ => return,
    }
    let new_node = e.mem.u32(next);
    let navmesh = e.mem.u32(node + 8);
    e.mem.set_u32(new_node + 0x1c, navmesh);
    let triangle = e.mem.u16(node + 0xc);
    e.mem.set_u16(new_node + 0x20, triangle);
    e.mem.set_u32(new_node + 0x24, edge);
    e.call(ARRAY_PUSH, &args![connections, next]);
}

// Typed from 006ab8e0
/// `NavMeshSearchMaxCost::GetNodeConnections` (Xbox PDB; `RET 8`: node, connections): for each of the
/// triangle's three edges with a matching edge (`GetMatchingEdge_ov3`) whose extra info is not of
/// type 1, the cost (the node's cost plus the distance between the centers) must not exceed `fMaxDist`
/// (unordered passes); door triangles (flag 0x1000) are skipped when the request's flag (`0073cb80`)
/// is set, the actor cannot unlock the lock (`DoorLock`) or the door is minimal-use. The node for the
/// key (`006a7e00`; a new one through `006a6ef0`) gets the link and is appended. Returns true.
pub fn get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, connections: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(0x7c, |e, locals| {
        let ebp = locals.addr() + 0x7c;
        let mut edge = 0i32;
        while edge < 3 {
            max_cost_connection(e, base, ebp, node.addr(), connections.addr(), edge as u32);
            edge = edge.wrapping_add(1);
        }
        true
    })
}
