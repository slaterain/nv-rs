//! The request solvers of `Pathfind` (the `fallout shared/pathfinding` unit of
//! `engine-fallout-pathfinding`): `fn_006d0be0` (flee, type 3), `fn_006d12a0` (flee without a
//! search), `fn_006d1520` (a solution's virtual-node append), `fn_006d1660` (line of sight,
//! type 5), `fn_006d1c60` (close point, type 4), `fn_006d1f80` (hide, type 6), `fn_006d23d0`
//! (optimal location, type 7) and `fn_006d2c80` (covered move, type 8).
//!
//! Each solver keeps its locals on the game's stack the way the translation reads them: the
//! frame is a `with_stack` block of the function's `SUB ESP` size plus slack, `EBP` sits at
//! `block + size + 0x40`, and the local at the game's `EBP + off` is `at(off)`.
//!
//! **Floats.** The two multi-step chains are written at the running thread's precision: the
//! circle point's scales in `fn_006d12a0` (a `float` distance times the `double` the angle
//! function returned, stored to a `float`: on the 53-bit threads each step is the f64 operation,
//! on main (24 bits) the product is not exact in an f64, so it goes through the x87 model's exact
//! rounding there, as [`super::pathfind::random_angle_on`] does) and `fn_006d23d0`'s halfway
//! (`FADD`, `FDIV` of the `double` `2.0`, `FSTP dword`) and slack square (`FMUL`, compared with
//! `FCOM m64` before any store) over [`Real`]. Single operations (the slack's difference and
//! absolute value, the lengths the exe returns in `ST0`) are plain `f32`.

use super::layout::{
    AStarSearch, CombatCoverLocation, CombatCoverSearchInfo, MaxCostSearch, NavMesh, NavMeshInfo,
    PathingLocation, PathingRequest, PathingRequestCoveredMove, PathingSolution, SearchLocation,
    SimpleArray, VirtualPathingNode,
};
use super::{double_global, float, real, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_mul;
use engine_core::{args, typed_call, Engine};

/// The scope timer every solver opens (`ECX` = the timer, stack: kind, 1, source file name,
/// line); closed by [`TIMER_SCOPE_DESTROY`].
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
/// The timer kind every solver passes.
const TIMER_SCOPE_KIND: u32 = 0x2d;
/// `006d4570`, a point near a location (its native, `pathfind_points::fn_006d4570`, is not
/// registered yet).
const FIND_POINT_NEAR: u32 = 0x006d_4570;
const PATHFIND_SOURCE_FILE_NAME: u32 = 0x0106_cb70;

/// `cdecl (size)`: the allocator, returns the block.
const MEMORY_ALLOCATE: u32 = 0x0040_1000;
/// `ECX` = request: the address of its `Origin` location (+0x0C).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `ECX` = optimal-location request: the `float` at +0xBC (`fAbsoluteMaxDistance`), in `ST0`.
const REQUEST_ABSOLUTE_MAXIMUM_DISTANCE: u32 = 0x0099_e040;
/// `ECX` = optimal-location request: the `float` at +0xB8 (`fAbsoluteMinDistance`), in `ST0`.
const REQUEST_ABSOLUTE_MINIMUM_DISTANCE: u32 = 0x0048_ee50;
/// `ECX` = request, stack (flag): stores the byte at +0xE1 (`bFinished` of the covered-move
/// request).
const REQUEST_SET_FINISHED: u32 = 0x0061_3fb0;
/// `ECX` = request (to construct), stack (source request):
/// `PathingRequest::PathingRequest_ov2` (Xbox PDB).
const REQUEST_COPY_CONSTRUCT: u32 = 0x006e_26a0;
/// `ECX` = request copy: its destructor.
const REQUEST_COPY_DESTRUCT: u32 = 0x006e_2620;
/// `ECX` = location, stack (out): copies the position (+4) to `out`, returns `out`.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
/// `ECX` = location: `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB), returns
/// whether it found one.
const LOCATION_RESOLVE_CLOSEST: u32 = 0x006d_dc00;
/// `ECX` = location, stack (flag): `PathingLocation::ResolveNavMeshInfo` (Xbox PDB), returns
/// whether the location has navmesh info.
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
/// `ECX` = location, stack (position, navmesh info, triangle `u16`): constructs a location on
/// a navmesh triangle.
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
/// `ECX` = location, stack (position, other location): constructs a location at a point, taking
/// the rest from the other location.
const LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION: u32 = 0x006d_d0d0;
/// `ECX` = location: its destructor.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `ECX` = cell, stack (position, out height): `TESObjectCELL::GetLandHeight` (Xbox PDB);
/// returns whether the cell has land.
const CELL_GET_LAND_HEIGHT: u32 = 0x0055_47c0;
/// `ECX` = the holder (a `NiPointer` to a navmesh): the navmesh pointer it holds (same body as
/// `00559450`).
const NAV_HOLDER_GET: u32 = 0x0045_8b50;
/// `ECX` = array: whether its element count (+8) is zero.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// `ECX` = array: destructor of the second kind of scrap node array.
const NODE_ARRAY_B_DESTRUCT: u32 = 0x006a_bde0;
/// `ECX` = array, stack (0x20, 0, 0): constructs the third kind of scrap node array.
const NODE_ARRAY_C_CONSTRUCT: u32 = 0x006d_b290;
/// `ECX` = array: destructor of the third kind.
const NODE_ARRAY_C_DESTRUCT: u32 = 0x006d_b350;
/// `ECX` = virtual node array: reserves a slot, returns its index.
const VIRTUAL_NODE_ARRAY_ADD_SLOT: u32 = 0x006c_ef10;
/// `ECX` = virtual node array, stack (index): the address of the 0x30-byte element.
const VIRTUAL_NODE_ARRAY_ELEMENT: u32 = 0x006e_8f40;
/// `cdecl (size, block)`: placement `new`, returns the block.
const PLACEMENT_NEW: u32 = 0x006e_6da0;
/// `ECX` = virtual node, stack (location): `VirtualPathingNode::SetLocation` (Xbox PDB).
const VIRTUAL_NODE_SET_LOCATION: u32 = 0x006f_5060;
/// `ECX` = solution: the number of current pathing nodes (the count of the array at +0x20).
const SOLUTION_NODE_COUNT: u32 = 0x008b_6800;
/// `ECX` = solution: the number of virtual nodes (the count of the array at +8).
const SOLUTION_VIRTUAL_NODE_COUNT: u32 = 0x005a_4320;
/// `ECX` = solution, stack (index): the address of the current pathing node `index`.
const SOLUTION_NODE_AT: u32 = 0x006e_7970;
/// `ECX` = solution: clears it (virtual node indices to -1, incomplete flag to 0, arrays
/// emptied).
const SOLUTION_CLEAR: u32 = 0x006e_77b0;
/// `ECX` = solution, stack (other solution): copies the indices, the incomplete flag and the
/// node arrays to the other solution.
const SOLUTION_COPY_TO: u32 = 0x006e_8ab0;
/// `ECX` = solution: its destructor.
const SOLUTION_DESTRUCT: u32 = 0x006e_7720;
/// `ECX` = pathing node: the address of its location (+4).
const NODE_LOCATION: u32 = 0x0071_7e50;
/// `ECX` = pathing node, stack (position): stores the position at +0x2C.
const NODE_SET_POSITION: u32 = 0x006b_0570;
/// `ECX` = avoid-node array, stack (position, out): the sum of the pushes the avoid nodes give
/// at the position, in `out`; a weight in `ST0`.
const AVOID_ARRAY_COMPUTE_PUSH: u32 = 0x006d_c9f0;
/// `cdecl (out, heading, location a, location b, radius)`: builds the tangent point of the
/// path's first node.
const BUILD_FIRST_TANGENT: u32 = 0x006d_99a0;
/// `ECX` = flee search, stack (request, start, path nodes, goal nodes):
/// `NavMeshSearchFlee::BuildNodePath` (Xbox PDB).
const FLEE_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_92e0;
/// `ECX` = path builder, stack (request, path nodes, goal nodes, start position, end position,
/// solution, 0, 0): builds the solution, returns whether it succeeded.
const PATH_BUILDER_BUILD: u32 = 0x006a_d770;
/// `ECX` = path builder: destructor.
const PATH_BUILDER_DESTRUCT: u32 = 0x006a_d690;
/// `ECX` = close-point search, stack (request, start, path nodes, goal nodes): builds the node
/// path.
const CLOSE_POINT_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_9d80;
/// `ECX` = path smoother: constructor.
const PATH_SMOOTHER_CONSTRUCT: u32 = 0x006e_d100;
/// `ECX` = path smoother, stack (request, path nodes, goal nodes, start position, end position,
/// solution, 0, 1): smooths the node path into the solution.
const PATH_SMOOTHER_SMOOTH: u32 = 0x006e_d530;
/// `ECX` = LOS search, stack (request, start, path nodes, goal nodes):
/// `NavMeshSearchLOS::BuildNodePath` (Xbox PDB).
const LOS_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_a780;
/// `ECX` = LOS search, stack (node, path nodes, goal nodes): fills the node arrays from a node
/// the search recorded, returns whether it found a path.
const LOS_SEARCH_PATH_FROM_NODE: u32 = 0x006a_8290;
/// `ECX` = LOS map, stack (holder, triangle `u16` pointer): finds the triangle the map points
/// at, returns whether it found one.
const LOS_MAP_FIND_TRIANGLE: u32 = 0x006e_1770;
/// `ECX` = max-cost search, stack (request, start, goal location, path nodes, goal nodes):
/// `NavMeshSearchMaxCost::BuildNodePath` (Xbox PDB).
const MAX_COST_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_b4a0;
/// `cdecl (navmesh list)`: fills the list.
const NAVMESH_LIST_FILL: u32 = 0x006d_91d0;
/// `ECX` = covered-move request: the address of its `CoverLocation` (this + 0xC8).
const COVERED_MOVE_COVER_POINT: u32 = 0x0063_77e0;
/// `cdecl (request, distance, flag)`: whether a covered move for the request's destination is
/// possible.
const COVERED_MOVE_CHECK: u32 = 0x0099_d480;
/// `cdecl (angle)`, `float` in `ST0`: one of the two trigonometric functions of an angle in
/// radians; `004e44d0` applies the same one.
const ANGLE_SINF: u32 = 0x004e_44b0;
/// `cdecl (angle)`, `float` in `ST0`: the other one; `004e4490` applies it.
const ANGLE_COSF: u32 = 0x004e_4470;
/// `ECX` = point: `NiPoint3::UnitizeGetLength` (Xbox PDB), the length in `ST0`.
const POINT3_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;

/// `double` `2.0`.
const TWO: u32 = 0x0101_1590;
/// Global unit vectors `fn_006d12a0` scales to get a point on a circle.
const CIRCLE_AXIS_A: u32 = 0x011a_9478;
const CIRCLE_AXIS_B: u32 = 0x011a_946c;
/// `float` `512.0`: the distance `fn_006d2c80` asks the covered-move check about.
const COVERED_MOVE_DISTANCE: u32 = 0x0102_31a0;

/// Opens the scope timer at `timer` for source line `line`.
fn scope_enter(e: &mut Engine, timer: u32, line: u32) {
    e.call(
        TIMER_SCOPE_CONSTRUCT,
        &args![
            timer,
            TIMER_SCOPE_KIND,
            1u32,
            PATHFIND_SOURCE_FILE_NAME,
            line
        ],
    );
}

/// Closes the scope timer at `timer`.
fn scope_leave(e: &mut Engine, timer: u32) {
    e.call(TIMER_SCOPE_DESTROY, &args![timer]);
}

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Copies the five-word search node at `source` (a path node: navmesh pointer, triangle in the
/// low half of the second word, and three more words) to `destination`.
fn copy_search_node(e: &mut Engine, destination: u32, source: u32) {
    copy_words(e, destination, source, 5);
}

/// The last element of a node array (`array[count - 1]`).
fn last_node(e: &mut Engine, array: u32) -> u32 {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
    typed_call!(
        FAMILY,
        0x006b_3160,
        super::search::entry_14(e, Ptr::<SimpleArray>::new(array), count.wrapping_sub(1))
    )
}

/// `distance * scale` (`FMUL`), stored as a `float` (`FSTP dword`): on the 53-bit threads each
/// step is the f64 operation; on main (24 bits) the product is not exact in an f64, so the step
/// goes through the x87 model's exact rounding there.
fn scaled_to_float(distance: f64, scale: f64) -> f32 {
    if float_precision() {
        to_float(x87_mul(distance, scale))
    } else {
        to_float(distance * scale)
    }
}

/// `(minimum + maximum) / 2.0` (`FADD`, `FDIV` of the `double` at `01011590`, `FSTP dword`), at
/// the running thread's precision.
fn halfway<R: Real>(e: &Engine, minimum: f32, maximum: f32) -> f32 {
    float((real::<R>(minimum) + real::<R>(maximum)) / R::narrow(double_global(e, TWO)))
}

/// Twice the slack, stored as a `float` (`FADD ST0,ST0`, `FSTP dword`); doubling a float is
/// exact, so it is the same in `f32` on every thread.
fn slack_times_two(slack: f32) -> f32 {
    slack + slack
}

/// The common exit of `fn_006d23d0`: destroys the locals it still holds, in the game's order.
#[allow(clippy::too_many_arguments)]
fn release_optimal_locals(
    e: &mut Engine,
    cover_holder: u32,
    goal_nodes: u32,
    path_nodes: u32,
    search: u32,
    goal_location: u32,
    holder: u32,
) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, cover_holder)
    );
    e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
    typed_call!(
        FAMILY,
        0x006a_bc50,
        super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
    );
    typed_call!(
        FAMILY,
        0x006a_b480,
        super::max_cost::dtor_body(e, Ptr::new(search))
    );
    e.call(LOCATION_DESTRUCT, &args![goal_location]);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
    );
}

// Typed from 006d0be0
/// Solver for a type-3 request (flee): resolves the origin to a navmesh and triangle
/// (`fn_006d12a0` is the fallback whenever that fails: it picks a point to run to without a
/// search), runs `NavMeshSearchFlee::BuildNodePath`, takes the center of the last triangle as
/// the goal (when `006d4570` finds a point for it and the goal is closer to that point than the
/// request's radius, the goal is pushed out to exactly that radius from it) and builds the
/// solution with the path builder.
///
/// When the destination was not resolved (flag 2 of its flags) the destination is resolved and
/// its navmesh fetched first. When the final path has more than two nodes and the request asks
/// for it (`bFirstTangentUsesHeading`), the first tangent of the first node is set from the
/// request's heading.
pub fn fn_006d0be0(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x4310 + 0x40`.
    e.with_stack(0x4310 + 0x80, |e, block| {
        let ebp = block.addr() + 0x4310 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x20ec);
        let origin_holder = at(-0x20a0);
        let origin_triangle = at(-0x20f4);
        scope_enter(e, timer, 0xb3);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            let found = typed_call!(FAMILY, 0x006d_12a0, fn_006d12a0(e, request, solution));
            scope_leave(e, timer);
            return found;
        }
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, origin_holder)
        );
        e.mem.set_u16(origin_triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(origin_holder),
                Ptr::new(origin_triangle)
            )
        ) {
            let found = typed_call!(FAMILY, 0x006d_12a0, fn_006d12a0(e, request, solution));
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return found;
        }

        // The destination, unless it already carries navmesh info.
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        if !typed_call!(
            FAMILY,
            0x006a_9520,
            super::location::is_valid(e, Ptr::<PathingLocation>::new(destination))
        ) {
            let destination =
                typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
            if !e
                .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![destination, 0u32])
                .bool()
            {
                let found = typed_call!(FAMILY, 0x006d_12a0, fn_006d12a0(e, request, solution));
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
                );
                scope_leave(e, timer);
                return found;
            }
            let destination_holder = at(-0x4280);
            let destination_triangle = at(-0x4284);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fb00,
                crate::extra_data::arrays::navmesh_ptr_null(e, destination_holder)
            );
            e.mem.set_u16(destination_triangle, 0xffff);
            let destination =
                typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
            if !typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(
                    e,
                    Ptr::<PathingLocation>::new(destination),
                    Ptr::new(destination_holder),
                    Ptr::new(destination_triangle)
                )
            ) {
                let found = typed_call!(FAMILY, 0x006d_12a0, fn_006d12a0(e, request, solution));
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, destination_holder)
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
                );
                scope_leave(e, timer);
                return found;
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, destination_holder)
            );
        }

        // The start: the origin's navmesh and triangle.
        let start = at(-0x20e8);
        let navmesh_ptr = e.call(NAV_HOLDER_GET, &args![origin_holder]).u32();
        e.mem.set_u32(start, navmesh_ptr);
        let triangle = e.mem.u16(origin_triangle);
        e.mem.set_u16(start + 4, triangle);
        let start_position = at(-0x20ac);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, start_position]);

        let search = at(-0x209c);
        typed_call!(
            FAMILY,
            0x006a_9200,
            super::search::flee_search_new(e, Ptr::new(search))
        );
        let path_nodes = at(-0x2130);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x20d4);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let built = e
            .call(
                FLEE_SEARCH_BUILD_NODE_PATH,
                &args![search, request, start, path_nodes, goal_nodes],
            )
            .bool();
        if !built {
            e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
            typed_call!(
                FAMILY,
                0x006a_bc50,
                super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
            );
            typed_call!(
                FAMILY,
                0x006a_92c0,
                super::search::flee_dtor(e, Ptr::new(search))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return false;
        }

        // The goal: the center of the last triangle of the path.
        let last = at(-0x20c0);
        let element = last_node(e, path_nodes);
        copy_search_node(e, last, element);
        let goal = at(-0x427c);
        let last_navmesh = e.mem.u32(last);
        let last_triangle = e.mem.u16(last + 4);
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::<NavMesh>::new(last_navmesh),
                Ptr::<NiPoint3>::new(goal),
                last_triangle
            )
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(last_navmesh))
        );
        let goal_location = at(-0x211c);
        typed_call!(
            FAMILY,
            0x006d_cf20,
            super::location::new_in(
                e,
                Ptr::<PathingLocation>::new(goal_location),
                Ptr::<NiPoint3>::new(goal),
                Ptr::<NavMeshInfo>::new(info)
            )
        );
        let found_point = at(-0x2148);
        typed_call!(
            FAMILY,
            0x006a_0480,
            super::pov::vertex_new(e, Ptr::new(found_point))
        );
        let radius = to_float(typed_call!(
            FAMILY,
            0x0069_ef80,
            super::search::request_radius(e, request.cast())
        ));
        // By address: the native `fn_006d4570` stays unregistered until a test drives its flood,
        // near-edge marking and border pick.
        if e.call(FIND_POINT_NEAR, &args![goal_location, radius, found_point])
            .bool()
        {
            // Pull the goal to the request's radius from the found point.
            let offset = at(-0x4294);
            let found_position = found_point + 0xc;
            typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(goal),
                    Ptr::<NiPoint3>::new(offset),
                    Ptr::<NiPoint3>::new(found_position)
                )
            );
            let length = e.call(POINT3_UNITIZE_GET_LENGTH, &args![offset]).f32();
            let radius = to_float(typed_call!(
                FAMILY,
                0x0069_ef80,
                super::search::request_radius(e, request.cast())
            ));
            if length < radius {
                let radius = to_float(typed_call!(
                    FAMILY,
                    0x0069_ef80,
                    super::search::request_radius(e, request.cast())
                ));
                let scaled_result = at(-0x430c);
                let scaled = e
                    .call(0x0045_bb20, &args![offset, scaled_result, radius])
                    .u32();
                let sum_result = at(-0x4318);
                let sum = typed_call!(
                    FAMILY,
                    0x0043_9e90,
                    super::point::add(
                        e,
                        Ptr::<NiPoint3>::new(found_position),
                        Ptr::<NiPoint3>::new(sum_result),
                        Ptr::<NiPoint3>::new(scaled)
                    )
                )
                .addr();
                copy_words(e, goal, sum, 3);
            }
        }

        let start_navmesh = e.mem.u32(start);
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(start_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(
                e,
                solution.addr(),
                start_position,
                info
            )
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(last_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), goal, info)
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        e.set(solution, PathingSolution::last_loaded_node, 1);

        let builder = at(-0x425c);
        typed_call!(
            FAMILY,
            0x006a_d4c0,
            super::navsearch::pov_search_new(e, Ptr::new(builder))
        );
        let extra_nodes = at(-0x4270);
        e.call(
            NODE_ARRAY_C_CONSTRUCT,
            &args![extra_nodes, 0x20u32, 0u32, 0u32],
        );
        let found = e
            .call(
                PATH_BUILDER_BUILD,
                &args![
                    builder,
                    request,
                    path_nodes,
                    goal_nodes,
                    start_position,
                    goal,
                    solution,
                    0u32,
                    0u32
                ],
            )
            .bool();
        if !found {
            typed_call!(
                FAMILY,
                0x006c_9fa0,
                super::builder_accessors::set_incomplete(e, solution.addr(), 1)
            );
        } else if typed_call!(
            FAMILY,
            0x006c_a4c0,
            super::builder_accessors::first_tangent_uses_heading(e, request.addr())
        ) && e.call(SOLUTION_NODE_COUNT, &args![solution]).u32() > 2
        {
            let first_node = e.call(SOLUTION_NODE_AT, &args![solution, 0u32]).u32();
            let second_node = e.call(SOLUTION_NODE_AT, &args![solution, 1u32]).u32();
            if first_node != 0 && second_node != 0 {
                let first_location = e.call(NODE_LOCATION, &args![first_node]).u32();
                let first_copy = at(-0x42f8);
                typed_call!(
                    FAMILY,
                    0x006d_cc40,
                    super::location::copy(
                        e,
                        Ptr::<PathingLocation>::new(first_copy),
                        Ptr::<PathingLocation>::new(first_location)
                    )
                );
                let second_location = e.call(NODE_LOCATION, &args![second_node]).u32();
                let second_copy = at(-0x42c4);
                typed_call!(
                    FAMILY,
                    0x006d_cc40,
                    super::location::copy(
                        e,
                        Ptr::<PathingLocation>::new(second_copy),
                        Ptr::<PathingLocation>::new(second_location)
                    )
                );
                // The radius is read for the tangent builder's last word.
                let radius = to_float(typed_call!(
                    FAMILY,
                    0x0069_ef80,
                    super::search::request_radius(e, request.cast())
                ));
                let heading = typed_call!(
                    FAMILY,
                    0x006c_a4e0,
                    super::builder_accessors::initial_heading(e, request.addr())
                );
                let tangent = at(-0x42d0);
                e.call(
                    BUILD_FIRST_TANGENT,
                    &args![tangent, heading, first_copy, second_copy, radius],
                );
                e.call(NODE_SET_POSITION, &args![first_node, tangent]);
                e.call(LOCATION_DESTRUCT, &args![second_copy]);
                e.call(LOCATION_DESTRUCT, &args![first_copy]);
            }
        }

        e.call(NODE_ARRAY_C_DESTRUCT, &args![extra_nodes]);
        e.call(PATH_BUILDER_DESTRUCT, &args![builder]);
        e.call(LOCATION_DESTRUCT, &args![goal_location]);
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        typed_call!(
            FAMILY,
            0x006a_92c0,
            super::search::flee_dtor(e, Ptr::new(search))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
        );
        scope_leave(e, timer);
        found
    })
}

// Typed from 006d12a0
/// Flee without a search: picks a point `fMinFleeDistance` (the float at +0xB0 of the request)
/// away from the origin and adds the origin and that point as the solution's two virtual nodes.
/// Always returns true.
///
/// When the request has a non-empty avoid-node array the point lies in the direction away from
/// the avoid nodes (`origin - push`, normalized); else it is a random point on the circle
/// around the origin spanned by the two global axes. If the origin has a cell, the point's
/// height is replaced by the land height there. Both points are appended with `fn_006d1520`
/// and the solution's loaded node range is set to 0..1.
pub fn fn_006d12a0(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x94 + 0x40`.
    e.with_stack(0x94 + 0x80, |e, block| {
        let ebp = block.addr() + 0x94 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x3c);
        scope_enter(e, timer, 0x12f);
        let position = at(-0x2c);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, position]);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let cell = typed_call!(
            FAMILY,
            0x006d_d4f0,
            super::location::cell(e, Ptr::<PathingLocation>::new(origin))
        );
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let worldspace = typed_call!(
            FAMILY,
            0x0044_1110,
            super::location::world_space(e, Ptr::<PathingLocation>::new(origin))
        );
        let push = at(-0x38);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, push));
        let target = at(-0x1c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));

        let avoid = typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, request.cast())
        );
        let has_avoid_nodes = avoid != 0 && {
            let avoid = typed_call!(
                FAMILY,
                0x0069_e390,
                super::search::first_word_at_94(e, request.cast())
            );
            !e.call(ARRAY_IS_EMPTY, &args![avoid]).bool()
        };
        if has_avoid_nodes {
            // Away from the avoid nodes: normalized (origin - push) times the minimum
            // distance, from the origin.
            let avoid = typed_call!(
                FAMILY,
                0x0069_e390,
                super::search::first_word_at_94(e, request.cast())
            );
            e.call(AVOID_ARRAY_COMPUTE_PUSH, &args![avoid, position, push]);
            let away = at(-0x54);
            let result = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(position),
                    Ptr::<NiPoint3>::new(away),
                    Ptr::<NiPoint3>::new(push)
                )
            )
            .addr();
            copy_words(e, target, result, 3);
            e.call(0x004a_0c10, &args![target]);
            let distance = typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, request.cast())
            );
            typed_call!(
                FAMILY,
                0x0043_9180,
                super::point::scale_by(e, Ptr::<NiPoint3>::new(target), distance)
            );
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                super::point::add_to(
                    e,
                    Ptr::<NiPoint3>::new(target),
                    Ptr::<NiPoint3>::new(position)
                )
            );
        } else {
            copy_words(e, push, position, 3);
            let angle = typed_call!(FAMILY, 0x006d_1600, super::pathfind::random_angle(e));
            let first_scale = e.call(ANGLE_SINF, &args![angle]).f64();
            let distance = f64::from(typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, request.cast())
            ));
            let first_scale = scaled_to_float(distance, first_scale);
            let first = at(-0x78);
            let first_axis = typed_call!(
                FAMILY,
                0x004a_3760,
                super::point::scaled(
                    e,
                    Ptr::<NiPoint3>::new(first),
                    first_scale,
                    Ptr::<NiPoint3>::new(CIRCLE_AXIS_A)
                )
            )
            .addr();
            let second_scale = e.call(ANGLE_COSF, &args![angle]).f64();
            let distance = f64::from(typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, request.cast())
            ));
            let second_scale = scaled_to_float(distance, second_scale);
            let second = at(-0x60);
            let second_axis = typed_call!(
                FAMILY,
                0x004a_3760,
                super::point::scaled(
                    e,
                    Ptr::<NiPoint3>::new(second),
                    second_scale,
                    Ptr::<NiPoint3>::new(CIRCLE_AXIS_B)
                )
            )
            .addr();
            let partial = at(-0x6c);
            let partial_result = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::<NiPoint3>::new(push),
                    Ptr::<NiPoint3>::new(partial),
                    Ptr::<NiPoint3>::new(second_axis)
                )
            )
            .addr();
            let total = at(-0x84);
            let result = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::<NiPoint3>::new(partial_result),
                    Ptr::<NiPoint3>::new(total),
                    Ptr::<NiPoint3>::new(first_axis)
                )
            )
            .addr();
            copy_words(e, target, result, 3);
        }

        if cell != 0 {
            let height = at(-0x48);
            if e.call(CELL_GET_LAND_HEIGHT, &args![cell, target, height])
                .bool()
            {
                let height = e.mem.f32(height);
                e.mem.set_f32(target + 8, height);
            }
        }
        typed_call!(
            FAMILY,
            0x006d_1520,
            super::pathfind_solvers_c::append_virtual_node(
                e,
                solution.cast(),
                Ptr::new(position),
                cell,
                worldspace
            )
        );
        typed_call!(
            FAMILY,
            0x006d_1520,
            super::pathfind_solvers_c::append_virtual_node(
                e,
                solution.cast(),
                Ptr::new(target),
                cell,
                worldspace
            )
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        e.set(solution, PathingSolution::last_loaded_node, 1);
        scope_leave(e, timer);
        true
    })
}

// Superseded at 006d1520 by pathfind_solvers_c::append_virtual_node (kept for its callers).
/// Appends a virtual node for a point to the solution: builds a `PathingLocation` from the
/// position, cell and worldspace (`PathingLocation_ov7`), resolves its navmesh info, reserves a
/// slot in the solution's virtual node array (+8), constructs the 0x30-byte node there from the
/// location and returns the slot's index.
pub fn fn_006d1520(
    e: &mut Engine,
    this: Ptr<PathingSolution>,
    position: Ptr,
    cell: u32,
    worldspace: u32,
) -> u32 {
    // The frame the game keeps on its stack: `EBP` at `block + 0x44 + 0x40`.
    e.with_stack(0x44 + 0x80, |e, block| {
        let ebp = block.addr() + 0x44 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let location = at(-0x3c);
        typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(
                e,
                Ptr::<PathingLocation>::new(location),
                position.addr(),
                cell,
                worldspace
            )
        );
        e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32]);
        let array = this.addr() + 8;
        let index = e.call(VIRTUAL_NODE_ARRAY_ADD_SLOT, &args![array]).u32();
        let element = e
            .call(VIRTUAL_NODE_ARRAY_ELEMENT, &args![array, index])
            .u32();
        let block = e.call(PLACEMENT_NEW, &args![0x30u32, element]).u32();
        if block != 0 {
            typed_call!(
                FAMILY,
                0x006f_4d00,
                super::location::virtual_node_from_location(
                    e,
                    Ptr::<VirtualPathingNode>::new(block),
                    Ptr::<PathingLocation>::new(location)
                )
            );
        }
        e.call(LOCATION_DESTRUCT, &args![location]);
        index
    })
}

// Typed from 006d1660
/// Solver for a type-5 request (line of sight): resolves the origin to a navmesh and triangle
/// (failing if it cannot), runs `NavMeshSearchLOS::BuildNodePath`, and when that finds no path
/// tries the search's three fallback nodes in turn (the first ignored goal, the last valid node
/// and the closest node, each through `006a8290`), falling back to a failed result when none
/// gives a path.
///
/// On success the center of the path's last triangle becomes a copy of the request's
/// destination and the copy is solved again through `fn_006d0900`. When that does not succeed
/// but a fallback node was found, the last virtual node of the solution is replaced by the point
/// on the LOS map's triangle.
pub fn fn_006d1660(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x2244 + 0x40`.
    e.with_stack(0x2244 + 0x80, |e, block| {
        let ebp = block.addr() + 0x2244 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x20f0);
        let holder = at(-0x20b0);
        let triangle = at(-0x20f8);
        scope_enter(e, timer, 0x17a);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            scope_leave(e, timer);
            return false;
        }
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u16(triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let start = at(-0x20ec);
        let navmesh_ptr = e.call(NAV_HOLDER_GET, &args![holder]).u32();
        e.mem.set_u32(start, navmesh_ptr);
        let start_triangle = e.mem.u16(triangle);
        e.mem.set_u16(start + 4, start_triangle);
        let position = at(-0x20c0);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, position]);
        let found_first = at(-0x20b1);
        let found_other = at(-0x20d5);
        e.mem.set_u8(found_first, 0);
        e.mem.set_u8(found_other, 0);
        let search = at(-0x20ac);
        typed_call!(
            FAMILY,
            0x006a_a620,
            super::search::los_search_new(e, Ptr::<AStarSearch>::new(search))
        );
        let path_nodes = at(-0x210c);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x20d4);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let succeeded = at(-0x20f1);
        e.mem.set_u8(succeeded, 1);
        let built = e
            .call(
                LOS_SEARCH_BUILD_NODE_PATH,
                &args![search, request, start, path_nodes, goal_nodes],
            )
            .bool();
        if !built {
            // The search's recorded nodes, one after the other.
            let node = typed_call!(
                FAMILY,
                0x006d_1be0,
                super::pathfind_accessors::first_ignored_goal(e, Ptr::new(search))
            );
            if node != 0 {
                let node = typed_call!(
                    FAMILY,
                    0x006d_1be0,
                    super::pathfind_accessors::first_ignored_goal(e, Ptr::new(search))
                );
                let found = e
                    .call(
                        LOS_SEARCH_PATH_FROM_NODE,
                        &args![search, node, path_nodes, goal_nodes],
                    )
                    .u8();
                e.mem.set_u8(found_first, found);
            }
            if e.mem.u8(found_first) == 0 {
                let node = typed_call!(
                    FAMILY,
                    0x006d_1c00,
                    super::pathfind_accessors::last_valid_node(e, Ptr::new(search))
                );
                if node != 0 {
                    let node = typed_call!(
                        FAMILY,
                        0x006d_1c00,
                        super::pathfind_accessors::last_valid_node(e, Ptr::new(search))
                    );
                    let found = e
                        .call(
                            LOS_SEARCH_PATH_FROM_NODE,
                            &args![search, node, path_nodes, goal_nodes],
                        )
                        .u8();
                    e.mem.set_u8(found_other, found);
                }
            }
            if e.mem.u8(found_first) == 0 && e.mem.u8(found_other) == 0 {
                let node = typed_call!(
                    FAMILY,
                    0x006d_1c20,
                    super::pathfind_accessors::closest_node(e, Ptr::new(search))
                );
                if node != 0 {
                    let node = typed_call!(
                        FAMILY,
                        0x006d_1c20,
                        super::pathfind_accessors::closest_node(e, Ptr::new(search))
                    );
                    let found = e
                        .call(
                            LOS_SEARCH_PATH_FROM_NODE,
                            &args![search, node, path_nodes, goal_nodes],
                        )
                        .u8();
                    e.mem.set_u8(found_other, found);
                }
            }
            if e.mem.u8(found_first) == 0 && e.mem.u8(found_other) == 0 {
                e.mem.set_u8(succeeded, 0);
                e.mem.set_u8(found_other, 1);
            }
        }

        if e.mem.u8(succeeded) != 0 {
            // Solve again from the path's last triangle.
            let last = at(-0x2120);
            let element = last_node(e, path_nodes);
            copy_search_node(e, last, element);
            let center = at(-0x2208);
            let last_navmesh = e.mem.u32(last);
            let last_triangle = e.mem.u16(last + 4);
            typed_call!(
                FAMILY,
                0x0055_8220,
                super::navmesh::center(
                    e,
                    Ptr::<NavMesh>::new(last_navmesh),
                    Ptr::<NiPoint3>::new(center),
                    last_triangle
                )
            );
            e.call(SOLUTION_CLEAR, &args![solution]);
            let copy = at(-0x21fc);
            e.call(REQUEST_COPY_CONSTRUCT, &args![copy, request]);
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::<NavMesh>::new(last_navmesh))
            );
            let location_addr = at(-0x2148);
            e.call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &args![location_addr, center, info, last_triangle as u32],
            );
            typed_call!(
                FAMILY,
                0x006d_1bc0,
                super::pathfind_accessors::set_embedded_location(
                    e,
                    Ptr::new(copy),
                    Ptr::new(location_addr)
                )
            );
            let solved = typed_call!(
                FAMILY,
                0x006d_0900,
                super::pathfind_solvers_a::solve_request(
                    e,
                    Ptr::<PathingRequest>::new(copy),
                    solution.cast()
                )
            );
            e.mem.set_u8(succeeded, solved as u8);
            e.call(LOCATION_DESTRUCT, &args![location_addr]);
            e.call(REQUEST_COPY_DESTRUCT, &args![copy]);
        }

        if e.mem.u8(succeeded) == 0 && (e.mem.u8(found_first) != 0 || e.mem.u8(found_other) != 0) {
            // Move the last virtual node to the LOS map's triangle.
            let map_holder = at(-0x2210);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fb00,
                crate::extra_data::arrays::navmesh_ptr_null(e, map_holder)
            );
            let map_triangle = at(-0x220c);
            e.mem.set_u16(map_triangle, 0);
            let map = typed_call!(
                FAMILY,
                0x006d_1c40,
                super::pathfind_accessors::los_map(e, Ptr::new(search))
            );
            if e.call(LOS_MAP_FIND_TRIANGLE, &args![map, map_holder, map_triangle])
                .bool()
            {
                // The word at +0x1C of the solution (the last loaded virtual node index; the
                // body is shared with `PathingLocation::GetWorldspace`).
                let last_index = typed_call!(
                    FAMILY,
                    0x0044_1110,
                    super::location::world_space(e, solution.cast())
                );
                let use_index = last_index;
                let usable = last_index != u32::MAX
                    && e.call(SOLUTION_VIRTUAL_NODE_COUNT, &args![solution]).u32() != 0;
                if !usable {
                    let start_navmesh = e.mem.u32(start);
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::<NavMesh>::new(start_navmesh))
                    );
                    typed_call!(
                        FAMILY,
                        0x006c_99c0,
                        super::builder_nodes::add_virtual_node_point_info(
                            e,
                            solution.addr(),
                            position,
                            info
                        )
                    );
                    e.set(solution, PathingSolution::last_loaded_node, 0);
                }
                let node = typed_call!(
                    FAMILY,
                    0x006e_78b0,
                    super::search::solution_node(e, solution.cast(), use_index)
                );
                if node != 0 {
                    let map_triangle_index = e.mem.u16(map_triangle);
                    let map_navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, map_holder));
                    let triangle_center = at(-0x2224);
                    typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(
                            e,
                            Ptr::<NavMesh>::new(map_navmesh),
                            Ptr::<NiPoint3>::new(triangle_center),
                            map_triangle_index
                        )
                    );
                    let map_navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, map_holder));
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::<NavMesh>::new(map_navmesh))
                    );
                    let new_location = at(-0x224c);
                    e.call(
                        LOCATION_CONSTRUCT_FROM_MESH_POINT,
                        &args![
                            new_location,
                            triangle_center,
                            info,
                            map_triangle_index as u32
                        ],
                    );
                    e.call(VIRTUAL_NODE_SET_LOCATION, &args![node, new_location]);
                    e.call(LOCATION_DESTRUCT, &args![new_location]);
                }
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, map_holder)
            );
        }

        let result = e.mem.u8(succeeded) != 0;
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        typed_call!(
            FAMILY,
            0x006a_a710,
            super::search_variants::los_dtor_body(e, Ptr::new(search))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        scope_leave(e, timer);
        result
    })
}

// Typed from 006d1c60
/// Solver for a type-4 request (close point): requires the origin to have navmesh info and a
/// navmesh and triangle, runs the close-point search's `BuildNodePath`, adds the origin and the
/// center of the last triangle as the solution's first two virtual nodes and smooths the node
/// path into the solution with a `PathSmoother`. Afterwards the loaded node range is
/// 0..(virtual node count - 1).
pub fn fn_006d1c60(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x221c + 0x40`.
    e.with_stack(0x221c + 0x80, |e, block| {
        let ebp = block.addr() + 0x221c + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x5c);
        scope_enter(e, timer, 0x1f5);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![origin, 0u32])
            .bool()
        {
            scope_leave(e, timer);
            return false;
        }
        let holder = at(-0x10);
        let triangle = at(-0x60);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u16(triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let start = at(-0x58);
        let navmesh_ptr = e.call(NAV_HOLDER_GET, &args![holder]).u32();
        e.mem.set_u32(start, navmesh_ptr);
        let start_triangle = e.mem.u16(triangle);
        e.mem.set_u16(start + 4, start_triangle);
        let position = at(-0x1c);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, position]);
        let search = at(-0x2204);
        typed_call!(
            FAMILY,
            0x006a_9cb0,
            super::search::hide_search_new(e, Ptr::new(search))
        );
        let path_nodes = at(-0x74);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x44);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let built = e
            .call(
                CLOSE_POINT_SEARCH_BUILD_NODE_PATH,
                &args![search, request, start, path_nodes, goal_nodes],
            )
            .bool();
        if !built {
            e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
            typed_call!(
                FAMILY,
                0x006a_bc50,
                super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
            );
            typed_call!(
                FAMILY,
                0x006a_9d60,
                super::search_variants::hide_ctor_body(e, Ptr::new(search))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let last = at(-0x30);
        let element = last_node(e, path_nodes);
        copy_search_node(e, last, element);
        let center = at(-0x2224);
        let last_navmesh = e.mem.u32(last);
        let last_triangle = e.mem.u16(last + 4);
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::<NavMesh>::new(last_navmesh),
                Ptr::<NiPoint3>::new(center),
                last_triangle
            )
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(navmesh_ptr))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), position, info)
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(last_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), center, info)
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        e.set(solution, PathingSolution::last_loaded_node, 1);
        let smoother = at(-0x12c);
        e.call(PATH_SMOOTHER_CONSTRUCT, &args![smoother]);
        let extra_nodes = at(-0x2218);
        e.call(
            NODE_ARRAY_C_CONSTRUCT,
            &args![extra_nodes, 0x20u32, 0u32, 0u32],
        );
        e.call(
            PATH_SMOOTHER_SMOOTH,
            &args![
                smoother, request, path_nodes, goal_nodes, position, center, solution, 0u32, 1u32
            ],
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        let count = e.call(SOLUTION_VIRTUAL_NODE_COUNT, &args![solution]).u32();
        e.set(
            solution,
            PathingSolution::last_loaded_node,
            count.wrapping_sub(1) as i32,
        );
        e.call(NODE_ARRAY_C_DESTRUCT, &args![extra_nodes]);
        typed_call!(
            FAMILY,
            0x006e_d220,
            super::smoother::smoother_dtor_d220(e, Ptr::new(smoother))
        );
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        typed_call!(
            FAMILY,
            0x006a_9d60,
            super::search_variants::hide_ctor_body(e, Ptr::new(search))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        scope_leave(e, timer);
        true
    })
}

// Typed from 006d1f80
/// Solver for a type-6 request (hide): like the close-point solver but the search takes two
/// starting navmeshes, the origin's and the destination's (the destination must resolve to a
/// navmesh and triangle too), and builds the node path with the hide search's `BuildNodePath`.
pub fn fn_006d1f80(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x2270 + 0x40`.
    e.with_stack(0x2270 + 0x80, |e, block| {
        let ebp = block.addr() + 0x2270 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x2168);
        scope_enter(e, timer, 0x23f);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            scope_leave(e, timer);
            return false;
        }
        let origin_holder = at(-0x5c);
        let origin_triangle = at(-0x2198);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, origin_holder)
        );
        e.mem.set_u16(origin_triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(origin_holder),
                Ptr::new(origin_triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let origin_start = at(-0x58);
        let origin_navmesh = e.call(NAV_HOLDER_GET, &args![origin_holder]).u32();
        e.mem.set_u32(origin_start, origin_navmesh);
        let triangle = e.mem.u16(origin_triangle);
        e.mem.set_u16(origin_start + 4, triangle);
        let position = at(-0x18);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, position]);

        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![destination]).bool() {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let destination_holder = at(-0x2194);
        let destination_triangle = at(-0x30);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, destination_holder)
        );
        e.mem.set_u16(destination_triangle, 0xffff);
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(destination),
                Ptr::new(destination_holder),
                Ptr::new(destination_triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, destination_holder)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let destination_start = at(-0x2190);
        let navmesh_ptr = e.call(NAV_HOLDER_GET, &args![destination_holder]).u32();
        e.mem.set_u32(destination_start, navmesh_ptr);
        let triangle = e.mem.u16(destination_triangle);
        e.mem.set_u16(destination_start + 4, triangle);

        let search = at(-0x2164);
        typed_call!(
            FAMILY,
            0x006a_c0e0,
            super::search::sl_point_search_new(e, Ptr::new(search))
        );
        let path_nodes = at(-0x217c);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x44);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let built = typed_call!(
            FAMILY,
            0x006a_c340,
            super::slpoint::sl_point_run_word(
                e,
                Ptr::new(search),
                request.addr(),
                origin_start,
                destination_start,
                path_nodes,
                goal_nodes
            )
        ) != 0;
        if !built {
            e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
            typed_call!(
                FAMILY,
                0x006a_bc50,
                super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
            );
            typed_call!(
                FAMILY,
                0x006a_c1b0,
                super::slpoint::sl_point_dtor(e, Ptr::new(search))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, destination_holder)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let last = at(-0x2c);
        let element = last_node(e, path_nodes);
        copy_search_node(e, last, element);
        let center = at(-0x2274);
        let last_navmesh = e.mem.u32(last);
        let last_triangle = e.mem.u16(last + 4);
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::<NavMesh>::new(last_navmesh),
                Ptr::<NiPoint3>::new(center),
                last_triangle
            )
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(origin_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), position, info)
        );
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(last_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), center, info)
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        e.set(solution, PathingSolution::last_loaded_node, 1);
        let smoother = at(-0x2254);
        e.call(PATH_SMOOTHER_CONSTRUCT, &args![smoother]);
        let extra_nodes = at(-0x2268);
        e.call(
            NODE_ARRAY_C_CONSTRUCT,
            &args![extra_nodes, 0x20u32, 0u32, 0u32],
        );
        e.call(
            PATH_SMOOTHER_SMOOTH,
            &args![
                smoother, request, path_nodes, goal_nodes, position, center, solution, 0u32, 1u32
            ],
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        let count = e.call(SOLUTION_VIRTUAL_NODE_COUNT, &args![solution]).u32();
        e.set(
            solution,
            PathingSolution::last_loaded_node,
            count.wrapping_sub(1) as i32,
        );
        e.call(NODE_ARRAY_C_DESTRUCT, &args![extra_nodes]);
        typed_call!(
            FAMILY,
            0x006e_d220,
            super::smoother::smoother_dtor_d220(e, Ptr::new(smoother))
        );
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        typed_call!(
            FAMILY,
            0x006a_c1b0,
            super::slpoint::sl_point_dtor(e, Ptr::new(search))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, destination_holder)
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, origin_holder)
        );
        scope_leave(e, timer);
        true
    })
}

// Typed from 006d23d0
/// Solver for a type-7 request (optimal location): aims at the point on the line from the
/// destination to the origin that lies halfway between the request's two distances
/// (`fn_006d2c20`, `fn_006d2c40`) from the destination, finds the closest navmesh point to it
/// (`006d6f80`), fails when that point is farther than `|halfway - distance|` away, searches
/// with `NavMeshSearchMaxCost`, and builds the solution with the path builder from the origin
/// to the chosen point.
///
/// When the search finds no path it falls back to the search's best node, or, when no node
/// array was filled, either to the base solver (`fn_006d0b10`, when the direct distance exceeds
/// the request's bound from `0099e040`) or to a failed result. The chosen point must lie
/// between the squared distances of the request's two bounds.
pub fn fn_006d23d0(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x4348 + 0x40`.
    e.with_stack(0x4348 + 0x80, |e, block| {
        let ebp = block.addr() + 0x4348 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x2194);
        scope_enter(e, timer, 0x29c);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            scope_leave(e, timer);
            return false;
        }
        let holder = at(-0x20);
        let triangle = at(-0x21a8);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u16(triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }

        // The point halfway between the two distances, on the line from the destination to
        // the origin.
        let minimum = typed_call!(
            FAMILY,
            0x006d_2c20,
            super::pathfind_accessors::min_distance(e, request.cast())
        );
        let maximum = typed_call!(
            FAMILY,
            0x006d_2c40,
            super::pathfind_accessors::max_distance(e, request.cast())
        );
        let halfway = if float_precision() {
            halfway::<f32>(e, minimum, maximum)
        } else {
            halfway::<f64>(e, minimum, maximum)
        };
        let origin_position = at(-0x2190);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, origin_position]);
        let destination_position = at(-0x216c);
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        e.call(
            LOCATION_COPY_POSITION,
            &args![destination, destination_position],
        );
        let direction = at(-0x21b4);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(destination_position),
                Ptr::<NiPoint3>::new(direction),
                Ptr::<NiPoint3>::new(origin_position)
            )
        );
        let length = e.call(POINT3_UNITIZE_GET_LENGTH, &args![direction]).f32();
        let scaled_result = at(-0x431c);
        let scaled = e
            .call(0x0045_bb20, &args![direction, scaled_result, halfway])
            .u32();
        let aim = at(-0x21a4);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(destination_position),
                Ptr::<NiPoint3>::new(aim),
                Ptr::<NiPoint3>::new(scaled)
            )
        );
        let slack = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, halfway - length));
        let slack_slot = at(-0x2160);
        e.mem.set_f32(slack_slot, slack);

        let closest = at(-0x48);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, closest));
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let cell = typed_call!(
            FAMILY,
            0x006d_d4f0,
            super::location::cell(e, Ptr::<PathingLocation>::new(origin))
        );
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let worldspace = typed_call!(
            FAMILY,
            0x0044_1110,
            super::location::world_space(e, Ptr::<PathingLocation>::new(origin))
        );
        if !typed_call!(
            FAMILY,
            0x006d_6f80,
            super::pathfind_solvers_c::find_closest_point_on_navmesh(
                e,
                worldspace,
                cell,
                Ptr::new(aim),
                Ptr::new(closest)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }
        let gap = at(-0x3c);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(closest),
                Ptr::<NiPoint3>::new(gap),
                Ptr::<NiPoint3>::new(aim)
            )
        );
        let gap_squared = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(gap))
        ));
        let slack = e.mem.f32(slack_slot);
        // The slack squared (`FMUL`) compared with the gap's square (`FCOM m64`) before any
        // store: at the thread's precision, an unordered comparison continues, as the x87 test
        // does.
        let slack_squared = if float_precision() {
            (real::<f32>(slack) * real::<f32>(slack)).wide()
        } else {
            (real::<f64>(slack) * real::<f64>(slack)).wide()
        };
        if slack_squared < gap_squared {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            scope_leave(e, timer);
            return false;
        }

        // The goal location and the max-cost search from the origin.
        let goal_location = at(-0x215c);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![goal_location, closest, origin],
        );
        let start = at(-0x2180);
        let navmesh_ptr = e.call(NAV_HOLDER_GET, &args![holder]).u32();
        e.mem.set_u32(start, navmesh_ptr);
        let start_triangle = e.mem.u16(triangle);
        e.mem.set_u16(start + 4, start_triangle);
        let center = at(-0x18);
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::<NavMesh>::new(navmesh_ptr),
                Ptr::<NiPoint3>::new(center),
                start_triangle
            )
        );
        let center_copy = at(-0x2178);
        copy_words(e, center_copy, center, 3);
        let origin_position_copy = at(-0x30);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, origin_position_copy]);
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![goal_location, 0u32])
            .bool()
        {
            typed_call!(
                FAMILY,
                0x006d_2c00,
                super::pathfind_accessors::location_set_flag_2(
                    e,
                    Ptr::<PathingLocation>::new(goal_location)
                )
            );
        }
        let search = at(-0x2134);
        typed_call!(
            FAMILY,
            0x006a_b410,
            super::search::max_cost_search_new(e, Ptr::<MaxCostSearch>::new(search))
        );
        let path_nodes = at(-0x21d8);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x80);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        typed_call!(
            FAMILY,
            0x006d_2c60,
            super::pathfind_accessors::set_cost_limit(e, Ptr::new(search), slack_times_two(slack))
        );
        let cover_holder = at(-0x21c4);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, cover_holder)
        );
        e.call(NAVMESH_LIST_FILL, &args![cover_holder]);
        let chosen = at(-0x430c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, chosen));
        let found_path = e
            .call(
                MAX_COST_SEARCH_BUILD_NODE_PATH,
                &args![
                    search,
                    request,
                    start,
                    goal_location,
                    path_nodes,
                    goal_nodes
                ],
            )
            .bool();
        let end_node = at(-0x64);
        let mut fallback_result = None;
        if found_path {
            let element = last_node(e, path_nodes);
            copy_search_node(e, end_node, element);
            if !typed_call!(
                FAMILY,
                0x006a_9520,
                super::location::is_valid(e, Ptr::<PathingLocation>::new(goal_location))
            ) {
                copy_words(e, chosen, closest, 3);
            } else {
                let point_slot = at(-0x432c);
                let point = typed_call!(
                    FAMILY,
                    0x006a_6eb0,
                    super::search::location_center(
                        e,
                        Ptr::<SearchLocation>::new(end_node),
                        Ptr::<NiPoint3>::new(point_slot)
                    )
                )
                .addr();
                copy_words(e, chosen, point, 3);
            }
        } else if !e.call(ARRAY_IS_EMPTY, &args![path_nodes]).bool() {
            // No complete path: use the search's best node.
            let best = typed_call!(
                FAMILY,
                0x006a_bb90,
                super::max_cost::best_node_so_far(e, Ptr::new(search))
            );
            copy_search_node(e, end_node, best + 8);
            let point_slot = at(-0x4338);
            let point = typed_call!(
                FAMILY,
                0x006a_6eb0,
                super::search::location_center(
                    e,
                    Ptr::<SearchLocation>::new(end_node),
                    Ptr::<NiPoint3>::new(point_slot)
                )
            )
            .addr();
            copy_words(e, chosen, point, 3);
        } else {
            // No nodes at all: hand over to the base solver when the direct distance exceeds
            // the request's bound.
            let bound = e
                .call(REQUEST_ABSOLUTE_MAXIMUM_DISTANCE, &args![request])
                .f64();
            fallback_result = Some(if f64::from(length) > bound {
                typed_call!(
                    FAMILY,
                    0x006d_0b10,
                    super::pathfind_solvers_a::solve_base(e, request, solution.cast())
                )
            } else {
                false
            });
        }
        if let Some(result) = fallback_result {
            release_optimal_locals(
                e,
                cover_holder,
                goal_nodes,
                path_nodes,
                search,
                goal_location,
                holder,
            );
            scope_leave(e, timer);
            return result;
        }

        // The chosen point must lie between the request's two bounds (squared); an unordered
        // comparison passes both tests.
        let near_bound = e
            .call(REQUEST_ABSOLUTE_MAXIMUM_DISTANCE, &args![request])
            .f32();
        let far_bound = e
            .call(REQUEST_ABSOLUTE_MINIMUM_DISTANCE, &args![request])
            .f32();
        let chosen_offset = at(-0x4348);
        let offset = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(chosen),
                Ptr::<NiPoint3>::new(chosen_offset),
                Ptr::<NiPoint3>::new(destination_position)
            )
        )
        .addr();
        copy_words(e, direction, offset, 3);
        let offset_squared = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(direction))
        ));
        let far_squared = f64::from(far_bound) * f64::from(far_bound);
        let near_squared = f64::from(near_bound) * f64::from(near_bound);
        let too_close = offset_squared < far_squared;
        let too_far = offset_squared > near_squared;
        if too_close || too_far {
            release_optimal_locals(
                e,
                cover_holder,
                goal_nodes,
                path_nodes,
                search,
                goal_location,
                holder,
            );
            scope_leave(e, timer);
            return false;
        }

        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(navmesh_ptr))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(
                e,
                solution.addr(),
                origin_position_copy,
                info
            )
        );
        let end_navmesh = e.mem.u32(end_node);
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(end_navmesh))
        );
        typed_call!(
            FAMILY,
            0x006c_99c0,
            super::builder_nodes::add_virtual_node_point_info(e, solution.addr(), chosen, info)
        );
        e.set(solution, PathingSolution::first_loaded_node, 0);
        e.set(solution, PathingSolution::last_loaded_node, 1);
        let builder = at(-0x42ec);
        typed_call!(
            FAMILY,
            0x006a_d4c0,
            super::navsearch::pov_search_new(e, Ptr::new(builder))
        );
        let extra_nodes = at(-0x4300);
        e.call(
            NODE_ARRAY_C_CONSTRUCT,
            &args![extra_nodes, 0x20u32, 0u32, 0u32],
        );
        let built = e
            .call(
                PATH_BUILDER_BUILD,
                &args![
                    builder,
                    request,
                    path_nodes,
                    goal_nodes,
                    origin_position_copy,
                    chosen,
                    solution,
                    0u32,
                    0u32
                ],
            )
            .bool();
        e.call(NODE_ARRAY_C_DESTRUCT, &args![extra_nodes]);
        e.call(PATH_BUILDER_DESTRUCT, &args![builder]);
        release_optimal_locals(
            e,
            cover_holder,
            goal_nodes,
            path_nodes,
            search,
            goal_location,
            holder,
        );
        scope_leave(e, timer);
        built
    })
}

// Typed from 006d2c80
/// Solver for a type-8 request (covered move): first solves the request as a plain request
/// (`fn_006d0b10`), then tries each later node of the solution as the destination of a
/// covered-move copy of the request (`PathingRequestCoveredMove` with a fresh
/// `CombatCoverLocation` and `CombatCoverSearchInfo` shared with the request) until one passes
/// `0099d480` and also solves; that copy's cover location and destination then replace the
/// request's and the new solution is copied over. Without a hit the request's cover location
/// pointer is cleared (and the cover location object deleted). The request is marked finished
/// (+0xE1 = 1) either way.
pub fn fn_006d2c80(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x240 + 0x40`.
    e.with_stack(0x240 + 0x80, |e, block| {
        let ebp = block.addr() + 0x240 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x1c);
        scope_enter(e, timer, 0x322);
        if !typed_call!(
            FAMILY,
            0x006d_0b10,
            super::pathfind_solvers_a::solve_base(e, request, solution.cast())
        ) {
            scope_leave(e, timer);
            return false;
        }
        let distance = super::float_global(e, COVERED_MOVE_DISTANCE);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let previous = at(-0x15c);
        typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(
                e,
                Ptr::<PathingLocation>::new(previous),
                Ptr::<PathingLocation>::new(origin)
            )
        );

        let cover_block = e.call(MEMORY_ALLOCATE, &args![0x78u32]).u32();
        let cover_location = if cover_block != 0 {
            typed_call!(
                FAMILY,
                0x006d_3150,
                super::pathfind_cover::combat_cover_location_new(
                    e,
                    Ptr::<CombatCoverLocation>::new(cover_block)
                )
            )
            .addr()
        } else {
            0
        };
        let search_block = e.call(MEMORY_ALLOCATE, &args![0x3cu32]).u32();
        let search_info = if search_block != 0 {
            typed_call!(
                FAMILY,
                0x006d_32e0,
                super::pathfind_cover_objects::combat_cover_search_info_new(
                    e,
                    Ptr::<CombatCoverSearchInfo>::new(search_block).cast()
                )
            )
            .addr()
        } else {
            0
        };
        let copy = at(-0x134);
        typed_call!(
            FAMILY,
            0x006e_4d20,
            super::covered_move::covered_move_copy_new(
                e,
                Ptr::<PathingRequestCoveredMove>::new(copy),
                request.cast()
            )
        );
        typed_call!(
            FAMILY,
            0x006d_3100,
            super::pathfind_cover::set_cover_location(
                e,
                Ptr::<PathingRequestCoveredMove>::new(copy),
                cover_location
            )
        );
        typed_call!(
            FAMILY,
            0x006d_30e0,
            super::pathfind_cover::set_cover_search_info(
                e,
                Ptr::<PathingRequestCoveredMove>::new(copy),
                search_info
            )
        );
        typed_call!(
            FAMILY,
            0x006d_3100,
            super::pathfind_cover::set_cover_location(e, request.cast(), cover_location)
        );
        typed_call!(
            FAMILY,
            0x006d_30e0,
            super::pathfind_cover::set_cover_search_info(e, request.cast(), search_info)
        );

        let mut index = 1u32;
        while e.call(SOLUTION_NODE_COUNT, &args![solution]).u32() > index {
            let node = e.call(SOLUTION_NODE_AT, &args![solution, index]).u32();
            let node_location = e.call(NODE_LOCATION, &args![node]).u32();
            let next = at(-0x188);
            typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(
                    e,
                    Ptr::<PathingLocation>::new(next),
                    Ptr::<PathingLocation>::new(node_location)
                )
            );
            typed_call!(
                FAMILY,
                0x006d_1bc0,
                super::pathfind_accessors::set_embedded_location(e, Ptr::new(copy), Ptr::new(next))
            );
            if e.call(COVERED_MOVE_CHECK, &args![copy, distance, 1u32])
                .bool()
            {
                let cover_point = e.call(COVERED_MOVE_COVER_POINT, &args![copy]).u32();
                let cover_target = at(-0x1fc);
                e.call(
                    LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
                    &args![cover_target, cover_point, next],
                );
                typed_call!(
                    FAMILY,
                    0x006d_1bc0,
                    super::pathfind_accessors::set_embedded_location(
                        e,
                        Ptr::new(copy),
                        Ptr::new(cover_target)
                    )
                );
                let result = at(-0x1d4);
                typed_call!(
                    FAMILY,
                    0x006e_7650,
                    super::search::cache_new(e, Ptr::new(result))
                );
                let solved = typed_call!(
                    FAMILY,
                    0x006d_0b10,
                    super::pathfind_solvers_a::solve_base(
                        e,
                        Ptr::<PathingRequest>::new(copy),
                        Ptr::<PathingSolution>::new(result).cast()
                    )
                );
                if solved {
                    let cover_point = e.call(COVERED_MOVE_COVER_POINT, &args![copy]).u32();
                    typed_call!(
                        FAMILY,
                        0x006d_30b0,
                        super::pathfind_cover::set_cover_location_point(
                            e,
                            request.cast(),
                            Ptr::new(cover_point)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_1bc0,
                        super::pathfind_accessors::set_embedded_location(
                            e,
                            request.cast(),
                            Ptr::new(cover_target)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_3120,
                        super::pathfind_cover::clear_cover(
                            e,
                            Ptr::<PathingRequestCoveredMove>::new(copy)
                        )
                    );
                    e.call(SOLUTION_COPY_TO, &args![result, solution]);
                    e.call(REQUEST_SET_FINISHED, &args![request, 1u32]);
                    e.call(SOLUTION_DESTRUCT, &args![result]);
                    e.call(LOCATION_DESTRUCT, &args![cover_target]);
                    e.call(LOCATION_DESTRUCT, &args![next]);
                    typed_call!(
                        FAMILY,
                        0x006e_4bf0,
                        super::covered_move::covered_move_dtor(
                            e,
                            Ptr::<PathingRequestCoveredMove>::new(copy)
                        )
                    );
                    e.call(LOCATION_DESTRUCT, &args![previous]);
                    scope_leave(e, timer);
                    return true;
                }
                e.call(SOLUTION_DESTRUCT, &args![result]);
                e.call(LOCATION_DESTRUCT, &args![cover_target]);
            }
            index += 1;
            typed_call!(
                FAMILY,
                0x006d_cce0,
                super::location::assign(
                    e,
                    Ptr::<PathingLocation>::new(previous),
                    Ptr::<PathingLocation>::new(next)
                )
            );
            e.call(LOCATION_DESTRUCT, &args![next]);
        }

        typed_call!(
            FAMILY,
            0x006d_3120,
            super::pathfind_cover::clear_cover(e, Ptr::<PathingRequestCoveredMove>::new(copy))
        );
        if cover_location != 0 {
            typed_call!(
                FAMILY,
                0x006d_3370,
                super::pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(
                    e,
                    Ptr::<CombatCoverLocation>::new(cover_location),
                    1
                )
            );
        }
        typed_call!(
            FAMILY,
            0x006d_3100,
            super::pathfind_cover::set_cover_location(e, request.cast(), 0)
        );
        e.call(REQUEST_SET_FINISHED, &args![request, 1u32]);
        typed_call!(
            FAMILY,
            0x006e_4bf0,
            super::covered_move::covered_move_dtor(e, Ptr::<PathingRequestCoveredMove>::new(copy))
        );
        e.call(LOCATION_DESTRUCT, &args![previous]);
        scope_leave(e, timer);
        true
    })
}
