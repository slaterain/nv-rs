//! The `NavMeshSearchFlee` search (`navmeshsearchflee` unit) behind `PathingRequestFlee`: its
//! `BuildNodePath`, `SetNodeData`, `GetNodeConnections` and `IsGoalNode`.
//!
//! `NavMeshSearchFlee` is an `AStarSearch<NavMeshSearchNode, NavMeshSearchLink>` (vtable slot `+4`
//! `GetNodeConnections`, slot `+8` `IsGoalNode`) plus the request, the start node, the centre of
//! the avoid nodes, the distance bound and an optional goal it prefers to run towards; the members
//! after the base sit 4 bytes lower on PC than in the Xbox PDB (`pCurrentRequest` is at `+0x2058`).
//!
//! The floats keep the exe's x87 chains exactly as the translation models them (each step an
//! [`engine_core::x87`] helper, the narrowings the exe stores to a float as `as f32` there), as
//! the LOS search's [`super::los`] does: both threads' control words are answered the same way,
//! and the tests run under both.

use super::layout::{NavMesh, PathingLocation, SearchLocation};
use super::FAMILY;
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::extra_data;
use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

image! {
    /// `NavMeshSearchFlee` (Xbox PDB), 0x2090 bytes on PC; only the members this unit touches, at
    /// their PC offsets.
    pub struct NavMeshSearchFlee / NavMeshSearchFleeImage: 0x2090 {
        0x0000 head: [u32; 0x816],
        0x2058 pCurrentRequest: Ptr,
        0x205c start_node: [u32; 5],
        0x2070 avoid_node_center: Inline<NiPoint3> = NiPoint3Image,
        0x207c fDistanceUpperBound: f32,
        0x2080 bFavorGoingTowardsGoal: u8,
        0x2081 pad: [u8; 3],
        0x2084 goal_location: Inline<NiPoint3> = NiPoint3Image,
    }

    /// `AStarNode<NavMeshSearchNode, NavMeshSearchLink>` (Xbox PDB), 0x3C bytes; only the members
    /// this unit touches: the cost (`fCost`, +0), the heuristic (+4), the node data (navmesh +8,
    /// triangle +0xC, center +0x10) and the parent link (+0x1C).
    pub struct AStarNode / AStarNodeImage: 0x3c {
        0x00 fCost: f32,
        0x04 fHeuristic: f32,
        0x08 pNavMesh: Ptr,
        0x0c sTriangle: u16,
        0x0e pad: u16,
        0x10 center_x: f32,
        0x14 center_y: f32,
        0x18 center_z: f32,
        0x1c parent_pNavMesh: Ptr,
        0x20 parent_sTriangle: u16,
        0x22 pad2: u16,
        0x24 parent_iEdgeIndex: u32,
        0x28 tail: [u32; 5],
    }
}

/// `StartNode` (Xbox PDB): a `NavMeshSearchNode` (navmesh, triangle, centre; 0x14 bytes).
const START_NODE: u32 = 0x205c;
/// `AvoidNodeCenter` (Xbox PDB): an `NiPoint3`.
const AVOID_NODE_CENTER: u32 = 0x2070;
/// `GoalLocation` (Xbox PDB): an `NiPoint3`.
const GOAL_LOCATION: u32 = 0x2084;

/// `005330e0` (cdecl, `&value, minimum, maximum`): clamps a float in place.
const CLAMP: u32 = 0x0053_30e0;
/// `0048d150(request)`: the address of the request's origin (`+0xC`).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `005c3420(location, out)`: copies the location's position, returns `out`.
const LOCATION_POSITION: u32 = 0x005c_3420;
/// The global three-word vector the avoid centre and the direction start from (copied as words).
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `006dc9f0(array, &point, &out)`: computes the avoid nodes' centre around the point into `out`.
const AVOID_NODES_CENTER: u32 = 0x006d_c9f0;
/// `AStarSearch<..>::AddStartNode` (`006a7c90`, `RET 0xC`).
const ADD_START_NODE: u32 = 0x006a_7c90;
/// `AStarSearch<..>::Search` (`006a7d60`).
const SEARCH: u32 = 0x006a_7d60;
/// `0076b610(array)`: whether the array's `iSize` is 0.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// `006b31a0(path)`: the path's last element.
const PATH_LAST: u32 = 0x006b_31a0;
/// The double `0.5` (`01011588`).
const HALF: u32 = 0x0101_1588;
/// The `float` `256.0` (`01032adc`) the half distance is limited to.
const MAX_HALF_DISTANCE: u32 = 0x0103_2adc;
/// `0040ebd0(a, b)` (cdecl, two floats): the smaller, in ST0.
const MIN: u32 = 0x0040_ebd0;
/// `00404010(a, b)` (cdecl, two floats): the larger, in ST0.
const MAX: u32 = 0x0040_4010;
/// `_finite` (`00ec7595`, cdecl `double`).
const FINITE: u32 = 0x00ec_7595;
/// `004a0c10(vector)`: normalizes the vector in place (zero when its length is at most `1e-6`).
const NORMALIZE: u32 = 0x004a_0c10;
/// The triangle flag of a door, and the one the radius test checks.
const TRIANGLE_DOOR_FLAG: u32 = 0x1000;
const TRIANGLE_BLOCKED_FLAG: u32 = 0x10;
/// `0073cb80(request)`: `bCantOpenDoors` (`+0x98`).
const REQUEST_CANT_OPEN_DOORS: u32 = 0x0073_cb80;
/// `NavMesh::GetClosedDoorInfoForTriangle` (`00699af0`).
const GET_DOOR_INFO: u32 = 0x0069_9af0;
/// `004839c0(form id)` (cdecl): the form, or 0.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `DoorLock::DoorLock` (`00501d20`), `~DoorLock` (`00501e50`) and
/// `CanActorUnlockDoorLock` (`00502450`, `(lock, lock data, door, &flag)`).
const DOOR_LOCK_CONSTRUCT: u32 = 0x0050_1d20;
const DOOR_LOCK_DESTRUCT: u32 = 0x0050_1e50;
const DOOR_LOCK_CAN_UNLOCK: u32 = 0x0050_2450;
/// `006c9900(request)`: the address of the request's lock data.
const REQUEST_LOCK_DATA: u32 = 0x006c_9900;
/// `TESObjectDOOR::IsMinimalUse` (`00518000`).
const IS_MINIMAL_USE: u32 = 0x0051_8000;
/// The cost of a minimal-use door (`float` `100.0`, `01016410`).
const MINIMAL_USE_DOOR_COST: u32 = 0x0101_6410;
/// `00403e20(setting)`: the address of a setting's float; the setting `011d6ef0`.
const SETTING_VALUE: u32 = 0x0040_3e20;
const RADIUS_SETTING: u32 = 0x011d_6ef0;
/// `PathingAvoidNodeArray::GetCostForPoint` (`006dc990`, `(array, &point)`), in ST0.
const AVOID_COST_FOR_POINT: u32 = 0x006d_c990;
/// The double `1000000.0` (`0106b798`) weighting the direction penalty.
const DIRECTION_WEIGHT: u32 = 0x0106_b798;
/// The double `10.0` (`01020758`) weighting the distance to the goal.
const GOAL_WEIGHT: u32 = 0x0102_0758;
/// `AStarSearch<..>::GetOrCreateAStarNode` (`006a7e00`, `(this, key, cost, &node)`).
const GET_OR_CREATE_NODE: u32 = 0x006a_7e00;
/// `007cb2e0(list, &item)`: appends a word.
const LIST_ADD: u32 = 0x007c_b2e0;
/// `00413f40(node)`: the address of the node's data (`+8`).
const NODE_DATA: u32 = 0x0041_3f40;
/// `009962d0(search)`: the word at `+0x2050` of the search.
const SEARCH_WORD_2050: u32 = 0x0099_62d0;
/// The double `0.0` (`01012060`).
const ZERO: u32 = 0x0101_2060;
/// `006a9520(location)`: whether bit 1 of the `PathingLocation`'s flag byte (`+0x26`) is set.
const LOCATION_FLAG_BIT1: u32 = 0x006a_9520;

/// Copies `words` words from `source` to `dest`.
#[inline(always)]
fn copy_words(e: &mut Engine, dest: u32, source: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

/// `this - other` into `out` (`00439ef0`).
#[inline(always)]
fn point_minus(e: &mut Engine, this: u32, out: u32, other: u32) {
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(this),
            Ptr::<NiPoint3>::new(out),
            Ptr::<NiPoint3>::new(other)
        )
    );
}

/// A node's center into `out` (`006a6eb0`).
#[inline(always)]
fn node_center(e: &mut Engine, node_data: u32, out: u32) {
    typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            Ptr::<SearchLocation>::new(node_data),
            Ptr::<NiPoint3>::new(out)
        )
    );
}

// Typed from 006a92e0
/// `NavMeshSearchFlee::BuildNodePath` (Xbox PDB; `RET 0x10`): runs the flee search for `request`
/// from `start_node` into `path`. Keeps the request and the start node; takes the request origin's
/// position; resets the avoid centre to the vector at `011f426c` and, when the request has avoid
/// nodes, lets `006dc9f0` compute it around the origin; sets the distance bound to the request's
/// minimum flee distance. Adds the start node (cost 0.0) and fills it (`006a9580`). When the
/// request's destination location lacks flag bit 1 (`006a9520`) the search favours its position
/// as a goal. Then `Search(path, limit, bAllowIncompletePath)` (`006a9560`); when that fails but
/// left a path, it still succeeds if the path's last node is farther (squared distance) from the
/// origin than `min(half the minimum flee distance, 256.0)`.
#[allow(clippy::too_many_lines, clippy::cast_possible_truncation)] // the exe stores the half distance to a float.
pub fn flee_build_node_path(
    e: &mut Engine,
    this: Ptr<NavMeshSearchFlee>,
    request: Ptr,
    start_node: Ptr,
    path: Ptr,
    limit: u32,
) -> bool {
    let t = this.addr();
    e.set(this, NavMeshSearchFlee::pCurrentRequest, request);
    copy_words(e, t.wrapping_add(START_NODE), start_node.addr(), 5);
    e.with_stack(0x30, |e, stack| {
        let s = stack.addr();
        let origin_position = s;
        let goal = s + 0xc;
        let last_center = s + 0x18;
        let difference = s + 0x24;
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_POSITION, &args![origin, origin_position]);
        copy_words(e, t.wrapping_add(AVOID_NODE_CENTER), DEFAULT_POINT, 3);
        let bound = typed_call!(
            FAMILY,
            0x006d_2c20,
            super::pathfind_accessors::min_distance(e, request)
        );
        e.set(this, NavMeshSearchFlee::fDistanceUpperBound, bound);
        let current = e.get(this, NavMeshSearchFlee::pCurrentRequest);
        if typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, current)
        ) != 0
        {
            let avoid_nodes = typed_call!(
                FAMILY,
                0x0069_e390,
                super::search::first_word_at_94(e, current)
            );
            e.call(
                AVOID_NODES_CENTER,
                &args![
                    avoid_nodes,
                    origin_position,
                    t.wrapping_add(AVOID_NODE_CENTER)
                ],
            );
        }
        let start = start_node.addr();
        let mesh = Ptr::new(e.mem.u32(start));
        let triangle = e.mem.u16(start.wrapping_add(4));
        let key = typed_call!(
            FAMILY,
            0x006a_94f0,
            super::search::node_key(e, this.cast(), mesh, triangle)
        );
        let node = e
            .call(ADD_START_NODE, &args![this, key, start_node, 0.0f32])
            .u32();
        typed_call!(
            FAMILY,
            0x006a_9580,
            flee_set_node_data(e, this, Ptr::new(node), mesh, triangle)
        );
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request));
        if !e.call(LOCATION_FLAG_BIT1, &args![destination]).bool() {
            e.set(this, NavMeshSearchFlee::bFavorGoingTowardsGoal, 1);
            let current = e.get(this, NavMeshSearchFlee::pCurrentRequest);
            let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, current));
            let position = e.call(LOCATION_POSITION, &args![destination, goal]).u32();
            copy_words(e, t.wrapping_add(GOAL_LOCATION), position, 3);
        }
        let current = e.get(this, NavMeshSearchFlee::pCurrentRequest);
        let allow_incomplete = u32::from(typed_call!(
            FAMILY,
            0x006a_9560,
            super::search_variants::allow_incomplete_path(e, current)
        ));
        let mut found = e
            .call(SEARCH, &args![this, path, limit, allow_incomplete])
            .u8();
        if found == 0 && !e.call(ARRAY_IS_EMPTY, &args![path]).bool() {
            let last = e.call(PATH_LAST, &args![path]).u32();
            node_center(e, last, last_center);
            let current = e.get(this, NavMeshSearchFlee::pCurrentRequest);
            let distance = f64::from(typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, current)
            ));
            let half = (distance * e.global::<f64>(HALF)) as f32;
            let cap = x87_quiet(e.global::<f32>(MAX_HALF_DISTANCE));
            let reach = e.call(MIN, &args![half, cap]).f32();
            point_minus(e, origin_position, difference, last_center);
            let squared = f64::from(typed_call!(
                FAMILY,
                0x004a_7290,
                super::point::length_squared(e, Ptr::<NiPoint3>::new(difference))
            ));
            if f64::from(reach) * f64::from(reach) < squared {
                found = 1;
            }
        }
        found != 0
    })
}

// Typed from 006a9580
/// `NavMeshSearchFlee::SetNodeData` (Xbox PDB; `RET 0xC`): fills a search node for `triangle` of
/// `mesh`: the mesh, the triangle, its centre (`00558220`, copied through the x87) and the
/// heuristic: the distance bound minus the length (`00457990`) of the centre minus the avoid
/// centre, clamped to 0.0..bound (`005330e0`).
#[allow(clippy::cast_possible_truncation)] // the exe stores the heuristic to a float.
pub fn flee_set_node_data(
    e: &mut Engine,
    this: Ptr<NavMeshSearchFlee>,
    node: Ptr<AStarNode>,
    mesh: Ptr,
    triangle: u16,
) {
    e.set(node, AStarNode::pNavMesh, mesh);
    e.set(node, AStarNode::sTriangle, triangle);
    e.with_stack(0x1c, |e, stack| {
        let center = stack.addr();
        let offset = center + 0xc;
        let heuristic = center + 0x18;
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(e, mesh.cast(), Ptr::<NiPoint3>::new(center), triangle)
        );
        for (field, delta) in [
            (AStarNode::center_x, 0u32),
            (AStarNode::center_y, 4),
            (AStarNode::center_z, 8),
        ] {
            let value = x87_quiet(e.mem.f32(center + delta));
            e.set(node, field, value);
        }
        point_minus(
            e,
            center,
            offset,
            this.addr().wrapping_add(AVOID_NODE_CENTER),
        );
        let length = f64::from(typed_call!(
            FAMILY,
            0x0045_7990,
            super::point::length(e, Ptr::<NiPoint3>::new(offset))
        ));
        let bound = e.get(this, NavMeshSearchFlee::fDistanceUpperBound);
        e.mem.set_f32(heuristic, (f64::from(bound) - length) as f32);
        e.call(CLAMP, &args![heuristic, 0.0f32, x87_quiet(bound)]);
        let value = x87_quiet(e.mem.f32(heuristic));
        e.set(node, AStarNode::fHeuristic, value);
    });
}

/// The stack locals of `GetNodeConnections` the callees get addresses of.
struct Locals {
    position: u32,
    direction: u32,
    mesh: u32,
    triangle: u32,
    other: u32,
    lock: u32,
    flag: u32,
    center: u32,
    offset: u32,
    unit: u32,
    to_goal: u32,
    new_node: u32,
}

impl Locals {
    const SIZE: u32 = 0x8c;

    fn new(base: u32) -> Self {
        Locals {
            position: base,
            direction: base + 0xc,
            mesh: base + 0x18,
            triangle: base + 0x1c,
            other: base + 0x20,
            lock: base + 0x24,
            flag: base + 0x44,
            center: base + 0x48,
            offset: base + 0x54,
            unit: base + 0x60,
            to_goal: base + 0x6c,
            new_node: base + 0x78,
        }
    }
}

/// The edge's door check: `None` when the edge is skipped, else the cost (1.0, or the
/// minimal-use door cost).
#[allow(clippy::cast_possible_truncation)] // the exe passes the triangle as a word.
fn door_cost(e: &mut Engine, request: Ptr, mesh: u32, triangle: u32, l: &Locals) -> Option<f32> {
    let mut cost = 1.0f32;
    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, Ptr::<NavMesh>::new(mesh), triangle as u16)
    );
    if !typed_call!(
        FAMILY,
        0x0069_1140,
        super::navmesh::has_flags(e, record, TRIANGLE_DOOR_FLAG)
    ) {
        return Some(cost);
    }
    if e.call(REQUEST_CANT_OPEN_DOORS, &args![request]).bool() {
        return None;
    }
    let info = e.call(GET_DOOR_INFO, &args![mesh, triangle]).u32();
    let door_id = e.mem.u32(info);
    let door = e.call(LOOKUP_FORM, &args![door_id]).u32();
    if door == 0 {
        return Some(cost);
    }
    e.call(DOOR_LOCK_CONSTRUCT, &args![l.lock, door]);
    let lock_data = e.call(REQUEST_LOCK_DATA, &args![request]).u32();
    let unlocks = e
        .call(
            DOOR_LOCK_CAN_UNLOCK,
            &args![l.lock, lock_data, door, l.flag],
        )
        .bool();
    if !unlocks {
        e.call(DOOR_LOCK_DESTRUCT, &args![l.lock]);
        return None;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
    if e.call(IS_MINIMAL_USE, &args![base]).bool() {
        cost = x87_quiet(e.global::<f32>(MINIMAL_USE_DOOR_COST));
    }
    e.call(DOOR_LOCK_DESTRUCT, &args![l.lock]);
    Some(cost)
}

/// One edge of `GetNodeConnections`.
#[allow(clippy::too_many_lines, clippy::cast_possible_truncation)]
fn expand_edge(
    e: &mut Engine,
    this: Ptr<NavMeshSearchFlee>,
    node: Ptr<AStarNode>,
    list: Ptr,
    edge: u32,
    has_avoid_nodes: bool,
    l: &Locals,
) {
    let node_mesh = e.get(node, AStarNode::pNavMesh);
    let node_triangle = u32::from(e.get(node, AStarNode::sTriangle));
    let found = typed_call!(
        FAMILY,
        0x0068_f460,
        super::navmesh::matching_edge(
            e,
            node_mesh.cast(),
            node_triangle as u16,
            edge as i32,
            Ptr::new(l.mesh),
            Ptr::new(l.triangle),
            Ptr::new(l.other)
        )
    );
    if !found {
        return;
    }
    let extra = typed_call!(
        FAMILY,
        0x0068_f230,
        super::navmesh::edge_info(e, node_mesh.cast(), node_triangle as u16, edge as i32)
    );
    if extra != 0 && e.mem.u32(extra) == 1 {
        return;
    }
    let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
    let mesh = e.mem.u32(l.mesh);
    let triangle = u32::from(e.mem.u16(l.triangle));
    let Some(cost) = door_cost(e, request, mesh, triangle, l) else {
        return;
    };
    let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
    let radius = typed_call!(
        FAMILY,
        0x0069_ef80,
        super::search::request_radius(e, request)
    );
    let setting = e.call(SETTING_VALUE, &args![RADIUS_SETTING]).u32();
    if f64::from(e.mem.f32(setting)) < radius {
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::<NavMesh>::new(mesh), triangle as u16)
        );
        if typed_call!(
            FAMILY,
            0x0069_1140,
            super::navmesh::has_flags(e, record, TRIANGLE_BLOCKED_FLAG)
        ) {
            return;
        }
    }
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::<NavMesh>::new(mesh),
            Ptr::<NiPoint3>::new(l.center),
            triangle as u16
        )
    );
    point_minus(e, l.center, l.offset, l.position);
    let flat = f64::from(typed_call!(
        FAMILY,
        0x0058_9850,
        super::point::length_2d(e, Ptr::<NiPoint3>::new(l.offset).cast())
    ));
    let node_cost = e.mem.f32(node.addr()); // AStarNode::fCost (Xbox PDB) +0x00
    let mut total = (flat * f64::from(cost) + f64::from(node_cost)) as f32;
    if has_avoid_nodes {
        let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
        let avoid_nodes = typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, request)
        );
        let avoid_cost = e
            .call(AVOID_COST_FOR_POINT, &args![avoid_nodes, l.center])
            .f64();
        total = (avoid_cost + f64::from(total)) as f32;
        copy_words(e, l.unit, l.offset, 3);
        e.call(NORMALIZE, &args![l.unit]);
        let along = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, l.unit, l.direction)
        );
        let penalty = e.call(MAX, &args![0.0f32, along]).f32();
        let weight = e.global::<f64>(DIRECTION_WEIGHT);
        total = (f64::from(penalty) * weight + f64::from(total)) as f32;
    }
    if e.get(this, NavMeshSearchFlee::bFavorGoingTowardsGoal) != 0 {
        point_minus(
            e,
            l.center,
            l.to_goal,
            this.addr().wrapping_add(GOAL_LOCATION),
        );
        let distance = typed_call!(
            FAMILY,
            0x0058_9850,
            super::point::length_2d(e, Ptr::<NiPoint3>::new(l.to_goal).cast())
        );
        let weight = e.global::<f64>(GOAL_WEIGHT);
        total = (f64::from(distance) * weight + f64::from(total)) as f32;
    }
    let key = typed_call!(
        FAMILY,
        0x006a_94f0,
        super::search::node_key(e, this.cast(), Ptr::new(mesh), triangle as u16)
    );
    let status = e
        .call(
            GET_OR_CREATE_NODE,
            &args![this, key, x87_quiet(total), l.new_node],
        )
        .i32();
    if status == 0 {
        let new_node = Ptr::<AStarNode>::new(e.mem.u32(l.new_node));
        typed_call!(
            FAMILY,
            0x006a_9580,
            flee_set_node_data(e, this, new_node, Ptr::new(mesh), triangle as u16)
        );
    } else if status != 1 {
        return;
    }
    let new_node = Ptr::<AStarNode>::new(e.mem.u32(l.new_node));
    let parent_mesh = e.get(node, AStarNode::pNavMesh);
    e.set(new_node, AStarNode::parent_pNavMesh, parent_mesh);
    let parent_triangle = e.get(node, AStarNode::sTriangle);
    e.set(new_node, AStarNode::parent_sTriangle, parent_triangle);
    e.set(new_node, AStarNode::parent_iEdgeIndex, edge);
    e.call(LIST_ADD, &args![list, l.new_node]);
}

// Typed from 006a9620
/// `NavMeshSearchFlee::GetNodeConnections` (Xbox PDB; `RET 8`): appends to `list` the search nodes
/// reached over edges 0, 1 and 2 of `node`'s triangle. The direction away from danger is the
/// vector at `011f426c`, or, with avoid nodes, the normalized avoid centre minus the node's
/// centre. A node cost that is not finite (`_finite`) is reset to 0.0 first. Each edge with a
/// neighbour (`0068f460`) and no extra info of type 1 has cost 1.0; a door triangle (flag 0x1000)
/// is skipped when the request cannot open doors or the actor cannot unlock the door's `DoorLock`,
/// and costs the `float` at `01016410` when the door is minimal-use; the edge is also skipped when
/// the setting float at `011d6ef0` is below the actor radius and the triangle has flag 0x10. The
/// neighbour's cost is the node's cost plus the flat distance to its centre times the edge cost,
/// plus (with avoid nodes) the avoid cost at the centre and `1e6 * max(0, dir . unit offset)`,
/// plus (favouring the goal) `10 *` the flat distance from the goal. The node is created or found
/// (`006a7e00`), filled when new, given the parent link and appended (`007cb2e0`) unless the
/// existing node is not better. Returns true (`thiscall(this, node, list)`).
pub fn flee_get_node_connections(
    e: &mut Engine,
    this: Ptr<NavMeshSearchFlee>,
    node: Ptr<AStarNode>,
    list: Ptr,
) -> bool {
    e.with_stack(Locals::SIZE, |e, stack| {
        let l = Locals::new(stack.addr());
        let avoid_offset = stack.addr() + 0x7c;
        node_center(e, node.addr().wrapping_add(8), l.position);
        let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
        let avoid_nodes = typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, request)
        );
        copy_words(e, l.direction, DEFAULT_POINT, 3);
        if avoid_nodes != 0 {
            point_minus(
                e,
                this.addr().wrapping_add(AVOID_NODE_CENTER),
                avoid_offset,
                l.position,
            );
            copy_words(e, l.direction, avoid_offset, 3);
            e.call(NORMALIZE, &args![l.direction]);
        }
        let node_cost = x87_quiet(e.mem.f32(node.addr())); // AStarNode::fCost (Xbox PDB) +0x00
        if e.call(FINITE, &args![f64::from(node_cost)]).u32() == 0 {
            e.mem.set_f32(node.addr(), 0.0);
        }
        for edge in 0..3u32 {
            expand_edge(e, this, node, list, edge, avoid_nodes != 0, &l);
        }
        true
    })
}

// Typed from 006a9a70
/// `NavMeshSearchFlee::IsGoalNode` (Xbox PDB; `RET 4`): whether `node` ends the flight. Favouring
/// the goal, the node is a goal when it is the navmesh and triangle of the request's destination
/// (`006dd640`). Otherwise: not the node at `+0x2050` (`009962d0`); its flat squared distance from
/// the request origin (`00595c80`) at least the minimum flee distance squared; favouring the goal,
/// the node no farther (squared, `004a7290`) from the goal than the origin is; and the avoid
/// nodes' cost at its centre (`006dc990`, 0.0 without avoid nodes) at most 0.0
/// (`thiscall(this, node)`).
pub fn flee_is_goal_node(
    e: &mut Engine,
    this: Ptr<NavMeshSearchFlee>,
    node: Ptr<AStarNode>,
) -> bool {
    let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
    let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request));
    e.with_stack(0x48, |e, stack| {
        let s = stack.addr();
        let holder = s;
        let triangle = s + 4;
        let center = s + 8;
        let origin_position = s + 0x14;
        let difference = s + 0x20;
        let to_goal = s + 0x2c;
        let origin_to_goal = s + 0x38;
        if e.get(this, NavMeshSearchFlee::bFavorGoingTowardsGoal) != 0 {
            typed_call!(
                extra_data::FAMILY,
                0x0042_fb00,
                extra_data::arrays::navmesh_ptr_null(e, holder)
            );
            let located = typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(
                    e,
                    Ptr::<PathingLocation>::new(destination),
                    Ptr::new(holder),
                    Ptr::new(triangle)
                )
            );
            if located {
                let data = e.call(NODE_DATA, &args![node]).u32();
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                if e.mem.u32(data) == mesh && e.mem.u16(data + 4) == e.mem.u16(triangle) {
                    typed_call!(
                        extra_data::FAMILY,
                        0x0042_fa40,
                        extra_data::arrays::navmesh_ptr_drop(e, holder)
                    );
                    return true;
                }
            }
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
        }
        if node.addr() == e.call(SEARCH_WORD_2050, &args![this]).u32() {
            return false;
        }
        node_center(e, node.addr().wrapping_add(8), center);
        let request = e.get(this, NavMeshSearchFlee::pCurrentRequest);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_POSITION, &args![origin, origin_position]);
        point_minus(e, origin_position, difference, center);
        let squared = typed_call!(
            FAMILY,
            0x0059_5c80,
            super::point::length_xy_squared(e, Ptr::<NiPoint3>::new(difference))
        );
        let first = f64::from(typed_call!(
            FAMILY,
            0x006d_2c20,
            super::pathfind_accessors::min_distance(e, request)
        ));
        let second = f64::from(typed_call!(
            FAMILY,
            0x006d_2c20,
            super::pathfind_accessors::min_distance(e, request)
        ));
        if f64::from(squared) < second * first {
            return false;
        }
        if e.get(this, NavMeshSearchFlee::bFavorGoingTowardsGoal) != 0 {
            let goal = this.addr().wrapping_add(GOAL_LOCATION);
            point_minus(e, goal, to_goal, center);
            let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
            e.call(LOCATION_POSITION, &args![origin, origin_position]);
            point_minus(e, origin_position, origin_to_goal, goal);
            let origin_distance = f64::from(typed_call!(
                FAMILY,
                0x004a_7290,
                super::point::length_squared(e, Ptr::<NiPoint3>::new(origin_to_goal))
            ));
            let node_distance = f64::from(typed_call!(
                FAMILY,
                0x004a_7290,
                super::point::length_squared(e, Ptr::<NiPoint3>::new(to_goal))
            ));
            if node_distance > origin_distance {
                return false;
            }
        }
        let mut cost = 0.0f32;
        if typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, request)
        ) != 0
        {
            let avoid_nodes = typed_call!(
                FAMILY,
                0x0069_e390,
                super::search::first_word_at_94(e, request)
            );
            cost = e
                .call(AVOID_COST_FOR_POINT, &args![avoid_nodes, center])
                .f32();
        }
        f64::from(cost) <= e.global::<f64>(ZERO)
    })
}
