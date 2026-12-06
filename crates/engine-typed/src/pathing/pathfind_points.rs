//! The point side of `Pathfind` (the `fallout shared/pathfinding` unit of
//! `engine-fallout-pathfinding`): `Pathing::FindSafeStraightLinePathPoint` (`006d3780`) with the
//! safe-straight-line request's origin, radii and target-radius setters and destructor
//! (`006d3ac0`, `006d3ae0`, `006d3b00`, `006d3b20`), its solver `fn_006d3b40` and the search point it
//! copies out (`006d3ff0`), the height-band comparator `fn_006d4020` of the nearby-point collector
//! `fn_006d4120` (whose candidates `fn_006d4550` constructs), and the point finder `fn_006d4570`
//! that floods a navmesh's triangles from a location.
//!
//! **Floats:** the chains longer than one operation (the minimum distance `0.9 * distance + radius`
//! in `006d3780`, the reference footprint's scale product and half in its helper) are written as
//! the exe's x87 steps on the main thread (24 bits, through [`x87_mul`]/[`x87_add`]) and as plain
//! `f64` operations on the 53-bit threads, rounded to a float only at the store, as
//! [`super::pathfind::random_angle_on`] does; a single operation on two floats (the maximum
//! distance, the squared radius, the corner differences) is plain `f32` on every thread. The
//! comparisons keep the branch the exe's `FCOM` and flag test take, so a NaN takes the exe's
//! branch; the height-band test compares against the exe's doubles as doubles.

use super::layout::{
    MeshEdge, NavMesh, NavMeshTriangle, PathingLocation, PathingRequest,
    PathingRequestSafeStraightLine, PathingSolution, SimpleArray,
};
use super::{double_global, float_global, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_mul, x87_quiet};
use engine_core::{args, typed_call, Engine};

// Callees (cdecl unless noted; `ECX` is the first word otherwise).

/// `ECX` = location, stack (reference): `PathingLocation::PathingLocation_ov3` (Xbox PDB),
/// returns `ECX`.
const LOCATION_CONSTRUCT_AT_REFERENCE: u32 = 0x006d_cd70;
/// `006d3b40`, the safe straight line search (its native, `fn_006d3b40`, is not registered yet).
const SAFE_STRAIGHT_LINE_FIND: u32 = 0x006d_3b40;
/// `006d4120`, the edges near a location (its native, `fn_006d4120`, is not registered yet).
const FIND_EDGES: u32 = 0x006d_4120;
/// `ECX` = location: its destructor.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `ECX` = reference: `TESObjectREFR::GetScale` (Xbox PDB), in `ST0`.
const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
/// `ECX` = request, stack (value): stores the `float` at +0xB0.
const REQUEST_SET_MINIMUM_DISTANCE: u32 = 0x0050_7610;
/// `ECX` = request: the address of its `Origin` location (+0x0C).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `ECX` = location: `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB), returns
/// whether it found one.
const LOCATION_RESOLVE_CLOSEST: u32 = 0x006d_dc00;
/// `ECX` = location, stack (flag): `PathingLocation::ResolveNavMeshInfo` (Xbox PDB), returns
/// whether the location has navmesh info.
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
/// `ECX` = the holder (a `NiPointer` to a navmesh): the navmesh pointer it holds.
const NAV_HOLDER_GET: u32 = 0x0045_8b50;
/// `cdecl (navmesh list)`: fills the list.
const NAVMESH_LIST_FILL: u32 = 0x006d_91d0;
/// `ECX` = request (to construct): `PathingRequest::PathingRequest` (Xbox PDB).
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
/// `ECX` = request, stack (target): `PathingRequest::CopyTo` (Xbox PDB).
const REQUEST_COPY_TO: u32 = 0x006e_2750;
/// `ECX` = request copy: its destructor.
const REQUEST_COPY_DESTRUCT: u32 = 0x006e_2620;
/// `ECX` = close-point request (to construct): `PathingRequestClosePoint::
/// PathingRequestClosePoint` (Xbox PDB).
const CLOSE_POINT_REQUEST_CONSTRUCT: u32 = 0x006e_3f30;
/// `ECX` = safe-straight-line request: the base destructor `fn_006d3b20` runs.
const REQUEST_BASE_DESTRUCT: u32 = 0x006d_ad70;
/// `ECX` = solution: the number of current pathing nodes (the count of the array at +0x20).
const SOLUTION_NODE_COUNT: u32 = 0x008b_6800;
/// `ECX` = solution, stack (last node index as `float`, minimum distance, 0, address of a
/// scratch word, out): looks a point up along the solution's path and stores it in `out`; returns
/// whether it found one.
const WALK_ALONG_PATH: u32 = 0x006e_7e70;
/// `ECX` = solution: its destructor.
const SOLUTION_DESTRUCT: u32 = 0x006e_7720;
/// `ECX` = setting object: the address of its `float` value.
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// `cdecl (location, radius, navmesh list)`: fills the list for the location and radius.
const NEARBY_NAVMESHES_FILL: u32 = 0x006d_8a00;
/// `ECX` = array of 0x20-byte edge candidates: constructor.
const CANDIDATE_ARRAY_CONSTRUCT: u32 = 0x006d_b3b0;
/// `ECX` = candidate array: destructor.
const CANDIDATE_ARRAY_DESTRUCT: u32 = 0x006d_b3e0;
/// `ECX` = candidate array, stack (candidate): appends a copy.
const CANDIDATE_ARRAY_ADD: u32 = 0x006d_b400;
/// `ECX` = candidate array, stack (index): the address of the element.
const CANDIDATE_ARRAY_ELEMENT: u32 = 0x006b_3120;
/// `ECX` = location, stack (out): copies the position (+4) to `out`, returns `out`.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
/// `ECX` = array: whether its element count (+8) is zero.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// The C runtime's `qsort`: `cdecl (base, count, element size, compare)`.
const QSORT: u32 = 0x00ec_6f20;
/// `ECX` = scratch object, stack (candidate): converts a candidate to a path point, returns it.
const CANDIDATE_TO_PATH_POINT: u32 = 0x0069_df60;
/// `ECX` = path point array, stack (path point): appends a copy.
const PATH_POINT_ARRAY_ADD: u32 = 0x006d_b450;
/// `ECX` = path point array (`PathBuilder`): constructor.
const PATH_POINT_ARRAY_CONSTRUCT: u32 = 0x006c_f200;
/// `ECX` = path point array, stack (index): the address of the element.
const PATH_POINT_ARRAY_ELEMENT: u32 = 0x006c_ee10;
/// `ECX` = path point, stack (other path point): assigns it.
const PATH_POINT_ASSIGN: u32 = 0x006c_f900;
/// `ECX` = path point array: destructor.
const PATH_POINT_ARRAY_DESTRUCT: u32 = 0x006c_f230;
/// `ECX` = edge reference array, stack (edge reference): appends a copy.
const EDGE_ARRAY_ADD: u32 = 0x0069_b310;
/// `ECX` = array of triangle records: constructor.
const TRIANGLE_ARRAY_CONSTRUCT: u32 = 0x006d_b4a0;
/// `ECX` = triangle record array: destructor.
const TRIANGLE_ARRAY_DESTRUCT: u32 = 0x006d_b4d0;
/// `ECX` = triangle record: constructor (constructs the reference in its first 8 bytes, a
/// `NiPoint3`-style default constructor).
const TRIANGLE_RECORD_CONSTRUCT: u32 = 0x0062_40d0;

// Data.

/// `double` `0.9`.
const NINE_TENTHS: u32 = 0x0106_b9e8;
/// `double` `0.5`.
const HALF: u32 = 0x0101_1588;
/// `float` `32.0`: the least reference size of the safe-straight-line request.
const MINIMUM_RADIUS: u32 = 0x0101_e340;
/// `ECX` = setting object (the radius `fn_006d4120` searches around a location).
const NEARBY_RADIUS_SETTING: u32 = 0x011d_74dc;
/// `float` 0.1: how far from an edge point towards the triangle's center `fn_006d4120` puts its
/// candidate.
const CENTER_FRACTION: u32 = 0x0101_e2bc;
/// `double` -64.0 and 180.0: the open height band `fn_006d4020` sorts into first.
const HEIGHT_BAND_MINIMUM: u32 = 0x0106_b9f0;
const HEIGHT_BAND_MAXIMUM: u32 = 0x0104_ed58;
/// `float` `FLT_MAX`.
const FLOAT_LARGEST: u32 = 0x0101_6970;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 006d3780
/// `Pathing::FindSafeStraightLinePathPoint` (Xbox PDB): builds a
/// `PathingRequestSafeStraightLine` from reference `from` to reference `to` and asks `006d3b40`
/// for a safe point, stored in `out`. Each reference's size is the larger of its two bound
/// extents in x and y (the vtable slots +0x1dc and +0x1d8 write the maximum and minimum corners)
/// times its scale, at least 32, halved; these are the origin's (`fActorRadius`) and the
/// destination's (`fTargetRadius`, +0x74) radii. The request's `fMinDistance` is
/// `0.9 * distance + origin radius` and its `fMaxDistance` `distance + origin radius`.
pub fn pathing_find_safe_straight_line_path_point(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    distance: f32,
    out: Ptr,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x170 + 0x40`, the locals by their
    // `EBP`-relative offsets.
    e.with_stack(0x170 + 0x80, |e, block| {
        let ebp = block.addr() + 0x170 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let request = at(-0xd4);
        typed_call!(
            FAMILY,
            0x006e_5fa0,
            super::request::new(e, Ptr::<PathingRequestSafeStraightLine>::new(request))
        );
        let origin_location = at(-0x120);
        let result = e
            .call(
                LOCATION_CONSTRUCT_AT_REFERENCE,
                &args![origin_location, from],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x006d_3ac0,
            super::pathfind_array_entries::set_origin(e, Ptr::new(request), Ptr::new(result))
        );
        e.call(LOCATION_DESTRUCT, &args![origin_location]);
        let destination_location = at(-0x148);
        let result = e
            .call(
                LOCATION_CONSTRUCT_AT_REFERENCE,
                &args![destination_location, to],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x006d_1bc0,
            super::pathfind_accessors::set_embedded_location(
                e,
                Ptr::new(request),
                Ptr::new(result)
            )
        );
        e.call(LOCATION_DESTRUCT, &args![destination_location]);

        // The origin's extent, from the first reference's own bounds.
        let maximum_corner = at(-0xf0);
        let minimum_corner = at(-0xe0);
        e.vcall(from.addr(), 0x1dc, &args![maximum_corner]);
        e.vcall(from.addr(), 0x1d8, &args![minimum_corner]);
        let origin_radius = reference_radius(e, from.addr(), ebp);
        typed_call!(
            FAMILY,
            0x006d_3ae0,
            super::pathfind_request_fields::set_actor_radius(
                e,
                Ptr::<PathingRequest>::new(request),
                origin_radius
            )
        );

        // The destination's extent.
        let bounds_a = at(-0x154);
        let corner = e.vcall(to.addr(), 0x1dc, &args![bounds_a]).u32();
        copy_words(e, maximum_corner, corner, 3);
        let bounds_b = at(-0x160);
        let corner = e.vcall(to.addr(), 0x1d8, &args![bounds_b]).u32();
        copy_words(e, minimum_corner, corner, 3);
        let destination_radius = reference_radius(e, to.addr(), ebp);
        typed_call!(
            FAMILY,
            0x006d_3b00,
            super::pathfind_request_fields::set_target_radius(
                e,
                Ptr::<PathingRequest>::new(request),
                destination_radius
            )
        );

        // `0.9 * distance + origin radius`: the translation computes it in plain `f64` and
        // rounds once at the float store, so no per-step x87 rounding here.
        let nine_tenths = double_global(e, NINE_TENTHS);
        let minimum = to_float(f64::from(distance) * nine_tenths + f64::from(origin_radius));
        e.call(REQUEST_SET_MINIMUM_DISTANCE, &args![request, minimum]);
        // One operation on two floats: plain `f32`.
        let maximum = distance + origin_radius;
        typed_call!(
            FAMILY,
            0x006e_5ee0,
            super::requests::opt_set_max(e, Ptr::new(request), maximum)
        );
        // By address: the native `fn_006d3b40` stays unregistered until a test drives its search,
        // solve, walk and close-point paths.
        let found = e
            .call(SAFE_STRAIGHT_LINE_FIND, &args![request, out, 0u32])
            .bool();
        typed_call!(
            FAMILY,
            0x006d_3b20,
            super::pathfind_solvers_a::safe_straight_line_destruct(
                e,
                Ptr::<PathingRequest>::new(request)
            )
        );
        found
    })
}

/// Half the reference's footprint: the larger of the x and y differences of the corners at
/// `EBP - 0xf0` and `EBP - 0xe0` (maximum minus minimum), times the reference's scale
/// (`TESObjectREFR::GetScale`), at least 32, times 0.5.
fn reference_radius(e: &mut Engine, reference: u32, ebp: u32) -> f32 {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    // One operation on two floats each: plain `f32`.
    let width = e.mem.f32(at(-0xf0)) - e.mem.f32(at(-0xe0));
    let depth = e.mem.f32(at(-0xec)) - e.mem.f32(at(-0xdc));
    let larger = e.call(0x0040_4010, &args![width, depth]).f32();
    let scale = e.call(REFERENCE_GET_SCALE, &args![reference]).f64();
    // A double times a float, stored to a float: not exact in an `f32` on main (24 bits), so the
    // product goes through the x87 model there.
    let size = if float_precision() {
        to_float(x87_mul(scale, f64::from(larger)))
    } else {
        to_float(scale * f64::from(larger))
    };
    let least = float_global(e, MINIMUM_RADIUS);
    let size = e.call(0x0040_4010, &args![size, least]).f32();
    if float_precision() {
        to_float(x87_mul(f64::from(size), double_global(e, HALF)))
    } else {
        to_float(f64::from(size) * double_global(e, HALF))
    }
}

// Superseded at 006d3ac0 by pathfind_array_entries::set_origin (kept for its callers).
/// Assigns `location` to the request's `Origin` (+0x0C).
pub fn fn_006d3ac0(e: &mut Engine, this: Ptr, location: Ptr) {
    let _: Ptr<PathingLocation> = typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
            e,
            Ptr::<PathingLocation>::new(this.addr() + 0xc),
            location.cast()
        )
    );
}

// Superseded at 006d3ae0 by pathfind_request_fields::set_actor_radius (kept for its callers).
/// Stores the request's `fActorRadius` (+0x68), a signalling NaN quieted as the x87 stack does.
pub fn fn_006d3ae0(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    e.set(this, PathingRequest::radius, x87_quiet(radius));
}

// Superseded at 006d3b00 by pathfind_request_fields::set_target_radius (kept for its callers).
/// Stores the request's `fTargetRadius` (+0x74), a signalling NaN quieted as the x87 stack does.
pub fn fn_006d3b00(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    // `fTargetRadius` (+0x74) is past the native `PathingRequest` layout's end (0x6c).
    e.mem.set_f32(this.addr() + 0x74, x87_quiet(radius));
}

// Superseded at 006d3b20 by pathfind_solvers_a::safe_straight_line_destruct (kept for its callers).
/// Destructor of a `PathingRequestSafeStraightLine` (Xbox PDB): runs the base destructor
/// `006dad70`.
pub fn fn_006d3b20(e: &mut Engine, this: Ptr<PathingRequest>) {
    e.call(REQUEST_BASE_DESTRUCT, &args![this]);
}

// Native for 006d3b40, not registered until a test reaches its main paths.
/// Finds a point for a safe-straight-line request and stores it in `out`. Both the origin and the
/// destination must resolve to a navmesh and triangle. The point search (`006ac220`, whose point
/// `fn_006d3ff0` copies out) goes first; when it finds nothing the request is copied and solved
/// as a type-0 request (`fn_006d0b10`) and the solution is asked for a point (`006e7e70`, with the
/// last node index and the request's minimum distance); when that fails too, a close-point
/// request with the same distances and the destination as its origin gets a random point from
/// `fn_006d34d0`. The third argument callers pass (0) is not read.
#[allow(clippy::too_many_lines)]
pub fn fn_006d3b40(e: &mut Engine, request: Ptr<PathingRequest>, out: Ptr, _unused: u32) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x2330 + 0x40`.
    e.with_stack(0x2330 + 0x80, |e, block| {
        let ebp = block.addr() + 0x2330 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            return false;
        }
        let start_holder = at(-0x28);
        let start_triangle = at(-0x2160);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, start_holder)
        );
        e.mem.set_u16(start_triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(origin),
                Ptr::new(start_holder),
                Ptr::new(start_triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, start_holder)
            );
            return false;
        }
        let start = at(-0x24);
        let navmesh = e.call(NAV_HOLDER_GET, &args![start_holder]).u32();
        e.mem.set_u32(start, navmesh);
        let triangle = e.mem.u16(start_triangle);
        e.mem.set_u16(start + 4, triangle);

        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![destination]).bool() {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, start_holder)
            );
            return false;
        }
        let goal_holder = at(-0x215c);
        let goal_triangle = at(-0x10);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, goal_holder)
        );
        e.mem.set_u16(goal_triangle, 0xffff);
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(destination),
                Ptr::new(goal_holder),
                Ptr::new(goal_triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, goal_holder)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, start_holder)
            );
            return false;
        }
        let goal = at(-0x2158);
        let navmesh = e.call(NAV_HOLDER_GET, &args![goal_holder]).u32();
        e.mem.set_u32(goal, navmesh);
        let triangle = e.mem.u16(goal_triangle);
        e.mem.set_u16(goal + 4, triangle);

        let search = at(-0x2134);
        typed_call!(
            FAMILY,
            0x006a_c0e0,
            super::search::sl_point_search_new(e, Ptr::new(search))
        );
        let list = at(-0x2144);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, list)
        );
        e.call(NAVMESH_LIST_FILL, &args![list]);
        let found = typed_call!(
            FAMILY,
            0x006a_c220,
            super::slpoint::sl_point_run(e, Ptr::new(search), request.addr(), start, goal)
        );
        if found {
            typed_call!(
                FAMILY,
                0x006d_3ff0,
                super::pathfind_request_fields::copy_search_point(e, Ptr::new(search), out)
            );
            safe_line_release(e, list, search, goal_holder, start_holder);
            return true;
        }

        let copy = at(-0x225c);
        e.call(REQUEST_CONSTRUCT, &args![copy]);
        e.call(REQUEST_COPY_TO, &args![request, copy]);
        let solution = at(-0x21ac);
        typed_call!(
            FAMILY,
            0x006e_7650,
            super::search::cache_new(e, Ptr::new(solution))
        );
        let mut result = false;
        if typed_call!(
            FAMILY,
            0x006d_0b10,
            super::pathfind_solvers_a::solve_base(
                e,
                Ptr::<PathingRequest>::new(copy),
                Ptr::<PathingSolution>::new(solution).cast()
            )
        ) {
            let minimum = typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, request.cast())
            );
            let node_count = e.call(SOLUTION_NODE_COUNT, &args![solution]).u32();
            let last_index = node_count.wrapping_sub(1) as f32;
            let scratch = at(-0x2260);
            if e.call(
                WALK_ALONG_PATH,
                &args![solution, last_index, minimum, 0u32, scratch, out],
            )
            .bool()
            {
                e.call(SOLUTION_DESTRUCT, &args![solution]);
                e.call(REQUEST_COPY_DESTRUCT, &args![copy]);
                safe_line_release(e, list, search, goal_holder, start_holder);
                return true;
            }
            let close = at(-0x231c);
            e.call(CLOSE_POINT_REQUEST_CONSTRUCT, &args![close]);
            e.call(REQUEST_COPY_TO, &args![request, close]);
            let destination =
                typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, request.cast()));
            typed_call!(
                FAMILY,
                0x006d_3ac0,
                super::pathfind_array_entries::set_origin(
                    e,
                    Ptr::new(close),
                    Ptr::new(destination)
                )
            );
            let minimum = typed_call!(
                FAMILY,
                0x006d_2c20,
                super::pathfind_accessors::min_distance(e, request.cast())
            );
            e.call(REQUEST_SET_MINIMUM_DISTANCE, &args![close, minimum]);
            let maximum = typed_call!(
                FAMILY,
                0x006d_2c40,
                super::pathfind_accessors::max_distance(e, request.cast())
            );
            typed_call!(
                FAMILY,
                0x006e_5ee0,
                super::requests::opt_set_max(e, Ptr::new(close), maximum)
            );
            result = typed_call!(
                FAMILY,
                0x006d_34d0,
                super::pathfind_cover::fn_006d34d0(e, Ptr::<PathingRequest>::new(close), out)
            );
            e.call(REQUEST_BASE_DESTRUCT, &args![close]);
        }
        e.call(SOLUTION_DESTRUCT, &args![solution]);
        e.call(REQUEST_COPY_DESTRUCT, &args![copy]);
        safe_line_release(e, list, search, goal_holder, start_holder);
        result
    })
}

/// The common exit of `fn_006d3b40`: destroys the navmesh list, the point search and the two
/// navmesh holders, in that order.
fn safe_line_release(e: &mut Engine, list: u32, search: u32, goal_holder: u32, start_holder: u32) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, list)
    );
    typed_call!(
        FAMILY,
        0x006a_c1b0,
        super::slpoint::sl_point_dtor(e, Ptr::new(search))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, goal_holder)
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, start_holder)
    );
}

// Superseded at 006d3ff0 by pathfind_request_fields::copy_search_point (kept for its callers).
/// Copies the point the point search found (this + 0x20cc) to `out`.
pub fn fn_006d3ff0(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_words(e, out.addr(), this.addr() + 0x20cc, 3);
}

// Superseded at 006d4020 by pathfind_array_entries::compare_path_points (kept for its callers).
/// Comparison function `fn_006d4120` gives `qsort` for its 0x20-byte candidates (cdecl, two
/// element pointers). A candidate is in the height band when its float at +0x1c is above -64.0
/// and below 180.0 (exclusive; NaN is outside). Candidates in the band come first (-1 when only
/// `first` is in it, 1 when only `second` is); otherwise the smaller float at +0x18 comes first.
pub fn fn_006d4020(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    // `FCOM m64`: the heights compare as doubles against the exe's doubles.
    let minimum = double_global(e, HEIGHT_BAND_MINIMUM);
    let maximum = double_global(e, HEIGHT_BAND_MAXIMUM);
    let first_height = f64::from(e.mem.f32(first.addr() + 0x1c));
    let second_height = f64::from(e.mem.f32(second.addr() + 0x1c));
    let first_in_band = first_height > minimum && first_height < maximum;
    let second_in_band = second_height > minimum && second_height < maximum;
    if first_in_band && !second_in_band {
        return -1;
    }
    if !first_in_band && second_in_band {
        return 1;
    }
    let first_distance = e.mem.f32(first.addr() + 0x18);
    let second_distance = e.mem.f32(second.addr() + 0x18);
    if second_distance > first_distance {
        -1
    } else if second_distance < first_distance {
        1
    } else {
        0
    }
}

// Native for 006d4120, not registered until a test reaches its main paths.
/// Collects up to `limit` points near a location that has no navmesh info. Returns 1 at once
/// when the location has navmesh info (after resolving it). Otherwise it lists the navmeshes
/// within the search radius setting (`011d74dc`) of the location (`006d8a00`) and, for every
/// triangle edge without a neighbour (`0xffff`), finds the closest point of the edge to the
/// location; when its planar squared distance is below the radius squared a 0x20-byte candidate
/// is recorded: navmesh, triangle (`u16`), edge, the point moved 0.1 of the way to the triangle's
/// center, the distance and the height difference. The candidates are sorted with `fn_006d4020`,
/// the first `limit` are converted to path points and added to `out`. Returns 2 when there is at
/// least one, 0 when none.
#[allow(clippy::too_many_lines)]
pub fn fn_006d4120(e: &mut Engine, location: Ptr, limit: u32, out: Ptr) -> u32 {
    // The frame the game keeps on its stack: `EBP` at `block + 0x110 + 0x40`.
    e.with_stack(0x110 + 0x80, |e, block| {
        let ebp = block.addr() + 0x110 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32]);
        if typed_call!(
            FAMILY,
            0x006d_d6a0,
            super::location::has_triangle(e, location.cast())
        ) {
            return 1;
        }
        let setting = e
            .call(SETTING_FLOAT_ADDRESS, &args![NEARBY_RADIUS_SETTING])
            .u32();
        let radius = e.mem.f32(setting);
        // One operation on two floats: plain `f32`.
        let radius_squared = radius * radius;
        let list = at(-0x34);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, list)
        );
        e.call(NEARBY_NAVMESHES_FILL, &args![location, radius, list]);
        let candidates = at(-0x1c);
        e.call(CANDIDATE_ARRAY_CONSTRUCT, &args![candidates]);
        let holder = at(-0x40);
        let mut navmesh_index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            if navmesh_index >= count {
                break;
            }
            let entry = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, list, navmesh_index)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(e, holder, entry)
            );
            let mut triangle = 0u32;
            loop {
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let triangle_count = typed_call!(
                    FAMILY,
                    0x0055_8200,
                    super::navmesh::triangle_count(e, Ptr::<NavMesh>::new(navmesh))
                );
                if triangle >= triangle_count {
                    break;
                }
                #[allow(clippy::cast_possible_truncation)]
                // The triangle index, a `u16` in the game.
                let tri = triangle as u16;
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let record = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    super::navmesh::triangle(e, Ptr::<NavMesh>::new(navmesh), tri)
                )
                .addr();
                for edge in 0..3u32 {
                    let neighbour = typed_call!(
                        FAMILY,
                        0x0068_f2c0,
                        super::navmesh::link(e, Ptr::<NavMeshTriangle>::new(record), edge as i32)
                    );
                    if neighbour != 0xffff {
                        continue;
                    }
                    let corner = typed_call!(
                        FAMILY,
                        0x0055_82d0,
                        super::navmesh::vertex(e, Ptr::<NavMeshTriangle>::new(record), edge)
                    );
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let start = typed_call!(
                        FAMILY,
                        0x0068_f0a0,
                        super::navmesh::vertex_point(e, Ptr::<NavMesh>::new(navmesh), corner)
                    )
                    .addr();
                    let next_edge = if edge + 1 == 3 { 0 } else { edge + 1 };
                    let corner = typed_call!(
                        FAMILY,
                        0x0055_82d0,
                        super::navmesh::vertex(e, Ptr::<NavMeshTriangle>::new(record), next_edge)
                    );
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let end = typed_call!(
                        FAMILY,
                        0x0068_f0a0,
                        super::navmesh::vertex_point(e, Ptr::<NavMesh>::new(navmesh), corner)
                    )
                    .addr();
                    let position = e
                        .call(LOCATION_COPY_POSITION, &args![location, at(-0xa4)])
                        .u32();
                    let closest = at(-0x5c);
                    typed_call!(
                        FAMILY,
                        0x006b_9c20,
                        super::geometry::closest_on_segment(
                            e,
                            Ptr::<NiPoint3>::new(closest),
                            Ptr::<NiPoint3>::new(position),
                            Ptr::<NiPoint3>::new(start),
                            Ptr::<NiPoint3>::new(end)
                        )
                    );
                    let position = e
                        .call(LOCATION_COPY_POSITION, &args![location, at(-0xb0)])
                        .u32();
                    let difference = at(-0x74);
                    typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(position),
                            Ptr::<NiPoint3>::new(difference),
                            Ptr::<NiPoint3>::new(closest)
                        )
                    );
                    let distance = typed_call!(
                        FAMILY,
                        0x0059_5c80,
                        super::point::length_xy_squared(e, Ptr::<NiPoint3>::new(difference))
                    );
                    let within_radius = distance < radius_squared;
                    if !within_radius {
                        continue;
                    }
                    let candidate = at(-0x94);
                    typed_call!(
                        FAMILY,
                        0x006d_4550,
                        super::pathfind_solvers_a::path_point_construct(e, Ptr::new(candidate))
                    );
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    e.mem.set_u32(candidate, navmesh);
                    e.mem.set_u16(candidate + 4, tri);
                    e.mem.set_u32(candidate + 8, edge);
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let center = typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(
                            e,
                            Ptr::<NavMesh>::new(navmesh),
                            Ptr::<NiPoint3>::new(at(-0xbc)),
                            tri
                        )
                    )
                    .addr();
                    let from_closest = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(center),
                            Ptr::<NiPoint3>::new(at(-0xc8)),
                            Ptr::<NiPoint3>::new(closest)
                        )
                    )
                    .addr();
                    let fraction = float_global(e, CENTER_FRACTION);
                    let step = e
                        .call(0x0045_bb20, &args![from_closest, at(-0xd4), fraction])
                        .u32();
                    let moved = typed_call!(
                        FAMILY,
                        0x0043_9e90,
                        super::point::add(
                            e,
                            Ptr::<NiPoint3>::new(closest),
                            Ptr::<NiPoint3>::new(at(-0xe0)),
                            Ptr::<NiPoint3>::new(step)
                        )
                    )
                    .addr();
                    copy_words(e, candidate + 0xc, moved, 3);
                    e.mem.set_f32(candidate + 0x18, distance);
                    let height = e.mem.f32(difference + 8);
                    e.mem.set_f32(candidate + 0x1c, height);
                    e.call(CANDIDATE_ARRAY_ADD, &args![candidates, candidate]);
                }
                triangle += 1;
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            navmesh_index += 1;
        }
        if e.call(ARRAY_IS_EMPTY, &args![candidates]).bool() {
            e.call(CANDIDATE_ARRAY_DESTRUCT, &args![candidates]);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f830,
                crate::extra_data::arrays::navmesh_array_drop(e, list)
            );
            return 0;
        }
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, candidates));
        let base = e
            .call(CANDIDATE_ARRAY_ELEMENT, &args![candidates, 0u32])
            .u32();
        e.call(QSORT, &args![base, count, 0x20u32, 0x006d_4020u32]);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, candidates));
        let taken = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f5a0,
            crate::extra_data::arrays::min_word(e, limit, count)
        );
        for index in 0..taken {
            let candidate = e
                .call(CANDIDATE_ARRAY_ELEMENT, &args![candidates, index])
                .u32();
            let path_point = e
                .call(CANDIDATE_TO_PATH_POINT, &args![at(-0xfc), candidate])
                .u32();
            e.call(PATH_POINT_ARRAY_ADD, &args![out, path_point]);
        }
        e.call(CANDIDATE_ARRAY_DESTRUCT, &args![candidates]);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f830,
            crate::extra_data::arrays::navmesh_array_drop(e, list)
        );
        if taken == 0 {
            0
        } else {
            2
        }
    })
}

// Superseded at 006d4550 by pathfind_solvers_a::path_point_construct (kept for its callers).
/// Constructor of the path point `fn_006d4120` builds its candidates on: runs `006a0480`,
/// returns `this`.
pub fn fn_006d4550(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006a_0480, super::pov::vertex_new(e, this));
    this
}

// Native for 006d4570, not registered until a test reaches its main paths.
/// Finds a point for `location` within `radius` and stores it in `out` (navmesh info, triangle
/// `u16` at +4, edge at +8, position at +0xC).
///
/// A location without navmesh info asks `fn_006d4120` for one point and copies it. Otherwise it
/// floods the triangles within `radius` of the location: starting from the location's own
/// triangle it marks, per triangle, which of the three edges lie closer than `radius` to the
/// location (`mark_near_edges`), and follows the marked edges that have a neighbour to triangles
/// not yet in the visited list. The marked edges without a neighbour go to a list; the one whose
/// closest point is nearest to the location (squared length) is the result. Fails when the
/// location has no triangle or no such edge exists.
#[allow(clippy::too_many_lines)]
pub fn fn_006d4570(e: &mut Engine, location: Ptr, radius: f32, out: Ptr) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x180 + 0x40`.
    e.with_stack(0x180 + 0x80, |e, block| {
        let ebp = block.addr() + 0x180 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32]);
        if !typed_call!(
            FAMILY,
            0x006d_d6a0,
            super::location::has_triangle(e, location.cast())
        ) {
            let found = at(-0x1c);
            e.call(PATH_POINT_ARRAY_CONSTRUCT, &args![found]);
            // By address: the native `fn_006d4120` stays unregistered until a test drives its
            // candidate recording.
            e.call(FIND_EDGES, &args![location, 1u32, found]);
            let result = if e.call(ARRAY_IS_EMPTY, &args![found]).bool() {
                false
            } else {
                let first = e.call(PATH_POINT_ARRAY_ELEMENT, &args![found, 0u32]).u32();
                e.call(PATH_POINT_ASSIGN, &args![out, first]);
                true
            };
            e.call(PATH_POINT_ARRAY_DESTRUCT, &args![found]);
            return result;
        }
        let border_edges = at(-0x4c);
        typed_call!(
            FAMILY,
            0x0069_b2c0,
            super::search::edge_array_new(e, Ptr::<SimpleArray>::new(border_edges))
        );
        let visited = at(-0x2c);
        e.call(TRIANGLE_ARRAY_CONSTRUCT, &args![visited]);
        let holder = at(-0x50);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        let triangle = at(-0x58);
        let release = |e: &mut Engine| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            e.call(TRIANGLE_ARRAY_DESTRUCT, &args![visited]);
            typed_call!(
                FAMILY,
                0x0069_b2f0,
                super::search::edge_array_drop(e, Ptr::<SimpleArray>::new(border_edges))
            );
        };
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                location.cast(),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            release(e);
            return false;
        }
        let start = at(-0x3c);
        e.call(TRIANGLE_RECORD_CONSTRUCT, &args![start]);
        let start_triangle = e.mem.u16(triangle);
        let navmesh = e.call(NAV_HOLDER_GET, &args![holder]).u32();
        let reference = typed_call!(
            FAMILY,
            0x0069_a660,
            super::pov::triangle_ref_set(
                e,
                Ptr::<MeshEdge>::new(at(-0x128)),
                navmesh,
                start_triangle
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x0069_a690,
            super::pov::triangle_ref_copy(
                e,
                Ptr::<MeshEdge>::new(start),
                Ptr::<MeshEdge>::new(reference)
            )
        );
        let marks = EdgeMarks {
            location,
            radius,
            first_scratch: -0x68,
            second_scratch: -0x74,
            position_scratch: -0x134,
        };
        mark_near_edges(
            e,
            ebp,
            &marks,
            MarkSource::Holder(holder),
            start_triangle,
            start,
        );
        typed_call!(
            FAMILY,
            0x006d_b4f0,
            super::search::append_edge(e, Ptr::<SimpleArray>::new(visited), start)
        );

        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, visited));
            if index >= count {
                break;
            }
            let current = at(-0x84);
            let element = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(visited), index)
            );
            typed_call!(
                FAMILY,
                0x006d_4ce0,
                super::pathfind_cover_objects::assign_triangle_record(
                    e,
                    Ptr::new(current),
                    Ptr::new(element)
                )
            );
            for edge in 0..3u32 {
                if e.mem.u8(current + 8 + edge) == 0 {
                    continue;
                }
                let current_navmesh = e.mem.u32(current);
                let current_triangle = e.mem.u16(current + 4);
                let record = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    super::navmesh::triangle(
                        e,
                        Ptr::<NavMesh>::new(current_navmesh),
                        current_triangle
                    )
                )
                .addr();
                let edge_reference = at(-0x94);
                typed_call!(
                    FAMILY,
                    0x0069_a6c0,
                    super::pov::mesh_edge_set(
                        e,
                        Ptr::<MeshEdge>::new(edge_reference),
                        current_navmesh,
                        current_triangle,
                        edge
                    )
                );
                let neighbour = typed_call!(
                    FAMILY,
                    0x0068_f2c0,
                    super::navmesh::link(e, Ptr::<NavMeshTriangle>::new(record), edge as i32)
                );
                if neighbour == 0xffff {
                    e.call(EDGE_ARRAY_ADD, &args![border_edges, edge_reference]);
                    continue;
                }
                let other = at(-0xa4);
                e.call(TRIANGLE_RECORD_CONSTRUCT, &args![other]);
                let current_navmesh = e.mem.u32(current);
                if !typed_call!(
                    FAMILY,
                    0x0068_f670,
                    super::navmesh::matching_edge_of(
                        e,
                        Ptr::<NavMesh>::new(current_navmesh),
                        Ptr::<MeshEdge>::new(edge_reference),
                        Ptr::new(other)
                    )
                ) {
                    continue;
                }
                let mut seen = false;
                let mut probe = 0u32;
                loop {
                    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, visited));
                    if probe >= count {
                        break;
                    }
                    let element = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(visited), probe)
                    );
                    if typed_call!(
                        FAMILY,
                        0x006d_4ca0,
                        super::search::edges_equal(
                            e,
                            Ptr::<MeshEdge>::new(element),
                            Ptr::<MeshEdge>::new(other)
                        )
                    ) {
                        seen = true;
                        break;
                    }
                    probe += 1;
                }
                if seen {
                    continue;
                }
                let next = at(-0xb8);
                e.call(TRIANGLE_RECORD_CONSTRUCT, &args![next]);
                typed_call!(
                    FAMILY,
                    0x0069_a690,
                    super::pov::triangle_ref_copy(
                        e,
                        Ptr::<MeshEdge>::new(next),
                        Ptr::<MeshEdge>::new(other)
                    )
                );
                let other_triangle = e.mem.u16(other + 4);
                let marks = EdgeMarks {
                    location,
                    radius,
                    first_scratch: -0xc8,
                    second_scratch: -0xd4,
                    position_scratch: -0x140,
                };
                mark_near_edges(
                    e,
                    ebp,
                    &marks,
                    MarkSource::Reference(other),
                    other_triangle,
                    next,
                );
                typed_call!(
                    FAMILY,
                    0x006d_b4f0,
                    super::search::append_edge(e, Ptr::<SimpleArray>::new(visited), next)
                );
            }
            index += 1;
        }

        if e.call(ARRAY_IS_EMPTY, &args![border_edges]).bool() {
            release(e);
            return false;
        }
        let best = at(-0xf0);
        e.call(TRIANGLE_RECORD_CONSTRUCT, &args![best]);
        let best_point = at(-0xe4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, best_point));
        let mut best_distance = float_global(e, FLOAT_LARGEST);
        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, border_edges));
            if index >= count {
                break;
            }
            let end_a = at(-0x100);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_a));
            let end_b = at(-0x11c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_b));
            let element = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(border_edges), index)
            );
            let edge = e.mem.u32(element + 8);
            let edge_triangle = e.mem.u16(element + 4);
            let edge_navmesh = e.mem.u32(element);
            typed_call!(
                FAMILY,
                0x0068_f0c0,
                super::navmesh::edge_points(
                    e,
                    Ptr::<NavMesh>::new(edge_navmesh),
                    edge_triangle,
                    edge as i32,
                    Ptr::<NiPoint3>::new(end_a),
                    Ptr::<NiPoint3>::new(end_b)
                )
            );
            let closest = at(-0x110);
            let position = e
                .call(LOCATION_COPY_POSITION, &args![location, at(-0x14c)])
                .u32();
            typed_call!(
                FAMILY,
                0x006b_9c20,
                super::geometry::closest_on_segment(
                    e,
                    Ptr::<NiPoint3>::new(closest),
                    Ptr::<NiPoint3>::new(position),
                    Ptr::<NiPoint3>::new(end_a),
                    Ptr::<NiPoint3>::new(end_b)
                )
            );
            let position = e
                .call(LOCATION_COPY_POSITION, &args![location, at(-0x158)])
                .u32();
            let difference = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(closest),
                    Ptr::<NiPoint3>::new(at(-0x164)),
                    Ptr::<NiPoint3>::new(position)
                )
            )
            .addr();
            let distance = typed_call!(
                FAMILY,
                0x004a_7290,
                super::point::length_squared(e, Ptr::<NiPoint3>::new(difference))
            );
            if distance < best_distance {
                best_distance = distance;
                copy_words(e, best_point, closest, 3);
                let element = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(border_edges), index)
                );
                typed_call!(
                    FAMILY,
                    0x006b_c870,
                    super::pov::mesh_edge_copy(
                        e,
                        Ptr::<MeshEdge>::new(best),
                        Ptr::<MeshEdge>::new(element)
                    )
                );
            }
            index += 1;
        }
        let best_navmesh = e.mem.u32(best);
        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            super::navmesh::info(e, Ptr::<NavMesh>::new(best_navmesh))
        );
        e.mem.set_u32(out.addr(), info);
        let best_triangle = e.mem.u16(best + 4);
        e.mem.set_u16(out.addr() + 4, best_triangle);
        let best_edge = e.mem.u32(best + 8);
        e.mem.set_u32(out.addr() + 8, best_edge);
        copy_words(e, out.addr() + 0xc, best_point, 3);
        release(e);
        true
    })
}

/// Where `mark_near_edges` takes the navmesh from.
enum MarkSource {
    /// A navmesh holder (read through `NiPointer::Get`).
    Holder(u32),
    /// A triangle reference whose first word is the navmesh.
    Reference(u32),
}

/// What `mark_near_edges` needs besides the engine and the frame: the location, the radius and
/// the `EBP`-relative offsets of the scratch locals the two call sites use.
struct EdgeMarks {
    location: Ptr,
    radius: f32,
    first_scratch: i32,
    second_scratch: i32,
    position_scratch: i32,
}

/// The part of `fn_006d4570` that marks the edges of a triangle that lie closer than the radius
/// to the location: for each of the three edges it gets the edge's end points (`0068f0c0`, into
/// two scratch points) and sets the byte `record + 8 + edge` when the radius is greater than the
/// distance from the location to the segment (`006b9b10`). The game has this code twice in the
/// function (for the first triangle and for each new neighbour); only the scratch locals differ.
fn mark_near_edges(
    e: &mut Engine,
    ebp: u32,
    marks: &EdgeMarks,
    source: MarkSource,
    triangle: u16,
    record: u32,
) {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    for edge in 0..3u32 {
        let end_a = at(marks.first_scratch);
        let end_b = at(marks.second_scratch);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_a));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_b));
        let navmesh = match source {
            MarkSource::Holder(holder) => {
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
            }
            MarkSource::Reference(reference) => e.mem.u32(reference),
        };
        typed_call!(
            FAMILY,
            0x0068_f0c0,
            super::navmesh::edge_points(
                e,
                Ptr::<NavMesh>::new(navmesh),
                triangle,
                edge as i32,
                Ptr::<NiPoint3>::new(end_a),
                Ptr::<NiPoint3>::new(end_b)
            )
        );
        let position = e
            .call(
                LOCATION_COPY_POSITION,
                &args![marks.location, at(marks.position_scratch)],
            )
            .u32();
        let distance = typed_call!(
            FAMILY,
            0x006b_9b10,
            super::pov::distance_to_segment(
                e,
                Ptr::<NiPoint3>::new(position),
                Ptr::<NiPoint3>::new(end_a),
                Ptr::<NiPoint3>::new(end_b),
                Ptr::NULL
            )
        );
        // The exe compares the unrounded `ST0` against the radius as doubles; the typed callee
        // returns the stored float.
        e.mem.set_u8(
            record + 8 + edge,
            (f64::from(marks.radius) > f64::from(distance)) as u8,
        );
    }
}
