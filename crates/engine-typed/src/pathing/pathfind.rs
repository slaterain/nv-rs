//! The pathfind solvers' random-angle helpers (`006d1600`, `006d1620`), the LOS-map scoring and
//! nearby-navmesh collection (`006d7a20` on), the first-tangent builders (`006d99a0`,
//! `006da420`), the profiler (`006da7c0`) and the unit's concrete arrays (`006dae00` on).

use crate::game_update;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_mul, x87_sub};
use engine_core::{args, typed_call, Engine};

use crate::native::{float_precision, to_float};

use super::layout::{NavMesh, PathingLocation, SimpleArray};
use super::FAMILY;
use crate::culling::layout::NiPoint3;
const RANDOM_OBJECT: u32 = 0x0047_6c00;
const RANDOM_UNSIGNED: u32 = 0x0047_6be0;
const RANDOM_ANGLE_SCALE: u32 = 0x0101_e5a0;
const PI_AS_FLOAT: u32 = 0x0101_ff40;
/// Callees of the LOS-map scoring and the nearby-navmesh collection.
const HOLDER_DIFFERS: u32 = 0x0063_1820;
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
const NAV_HOLDER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_HOLDER_RELEASE: u32 = 0x0042_fa40;
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
const MAX_COST_SEARCH_FIND_POINT: u32 = 0x006a_b670;
const LOCATION_SET_POSITION: u32 = 0x006d_d460;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const MEMORY_ALLOCATE: u32 = 0x0040_1000;
const LOS_GRID_MAP_RADIUS: u32 = 0x0050_8050;
const LOS_GRID_MAP_FILL_LOS_MAP: u32 = 0x006e_07a0;
const LOS_GRID_MAP_MERGE_LOS_MAP: u32 = 0x006e_0920;
const LOS_MAP_RESET_SCORES: u32 = 0x006e_2000;
const LOS_MAP_FIND_OFFSET: u32 = 0x006e_1650;
const LOS_MAP_MAX_SCORE: u32 = 0x007a_9280;
const LOS_MAP_SET_SEEN_COUNT: u32 = 0x005f_4bb0;
const LOS_MAP_SET_UNSEEN_COUNT: u32 = 0x008d_7dc0;
const FLOAT_AT_OFFSET_0X48: u32 = 0x0063_9aa0;
const NI_POINTER_CONSTRUCT_FROM: u32 = 0x0063_3c90;
const LOCATION_ARRAY_ELEMENT: u32 = 0x0069_1750;
const SCORE_ENTRY_ARRAY_ADD: u32 = 0x006d_b840;
const ZERO_VECTOR: u32 = 0x011f_426c;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const LOS_HEIGHT_WEIGHT: u32 = 0x0102_1928;
const NO_HEADING: u32 = 0x0101_2054;
/// Callees of the nearby-navmesh collection and the cell queries.
const CELL_LIST_DESTRUCT: u32 = 0x006c_6de0;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const WORLDSPACE_GET_CELL_FROM_COORD: u32 = 0x0058_75a0;
const FLOAT_MAXIMUM_NEGATIVE: u32 = 0x0101_5f5c;
const CELL_WIDTH: u32 = 0x0101_7a10;
const NAVMESH_ARRAY_GET: u32 = 0x0046_4f60;
const NAVMESH_GET_CELL: u32 = 0x0059_bb30;
const HOLDER_COMPARE_FUNCTION: u32 = 0x0042_ff10;
const INFO_ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const TES_GLOBAL: u32 = 0x011d_ea10;
const WORD_AT_OFFSET_0X34: u32 = 0x005f_36f0;
const TES_EXTERIOR_CELL_AT: u32 = 0x0045_9470;
const ARRAY_SET_RESERVED_SIZE: u32 = 0x0084_b5c0;
const U16_ARRAY_ELEMENT: u32 = 0x005e_eda0;
const SCRATCH_OBJECT_CONSTRUCT: u32 = 0x0069_af30;
const SCRATCH_OBJECT_DESTRUCT: u32 = 0x0069_af60;
const TRIANGLE_REFERENCE_ARRAY_ADD: u32 = 0x006d_ba30;
const TRIANGLE_Z_LIMIT: u32 = 0x0106_b158;
/// Callees of the tangent builders and the profiler.
const MATRIX_FROM_HEADING: u32 = 0x004a_0c90;
const POINT3_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT3_SUBTRACT_ASSIGN: u32 = 0x0045_78c0;
const POINT3_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const TANGENT_CROSS_AXIS: u32 = 0x011a_9484;
const CIRCLE_AXIS_A: u32 = 0x011a_9478;
const TANGENT_PROBE_DISTANCE: u32 = 0x0103_2adc;
const TANGENT_PULL_BACK: u32 = 0x0101_8204;
const TANGENT_MINIMUM_DOT: u32 = 0x0106_cbc8;
const TANGENT_MINIMUM_LENGTH: u32 = 0x0102_40c0;
const LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION: u32 = 0x006d_d0d0;
const LOCATION_CONSTRUCT_FROM_POSITION_AND_CELL: u32 = 0x006d_ce60;
const LOCATION_CONSTRUCT_FROM_POSITION_AND_WORLDSPACE: u32 = 0x006d_cea0;
const COVER_REQUEST_CONSTRUCT: u32 = 0x006e_4080;
const PROFILE_INTERIOR_HALF_WIDTH: u32 = 0x0101_3d84;
const PROFILE_POINT_SEARCH_RADIUS: u32 = 0x0101_3970;
const POINT_ARRAY_CONSTRUCT: u32 = 0x006a_65e0;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const PROFILE_MISMATCH_MESSAGE: u32 = 0x0106_cbd0;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const PATHING_CHECK_LINE_OF_SIGHT: u32 = 0x006d_7350;
const PATHING_CHECK_LINE_OF_SIGHT_OV2: u32 = 0x006d_7490;
const PATHING_FIND_POINT_ON_NAV_MESH: u32 = 0x006d_7110;
const REQUEST_SET_ORIGIN: u32 = 0x006d_3ac0;
const COVER_SEARCH_RUN: u32 = 0x006d_62e0;
const BASE_SOLVE: u32 = 0x006d_0b10;
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_COPY_DESTRUCT: u32 = 0x006e_2620;
const SOLUTION_DESTRUCT: u32 = 0x006e_7720;
/// Callees and data of the unit's concrete arrays.
const ARRAY_IS_FULL: u32 = 0x0043_8b90;
const ARRAY_GROWN_CAPACITY: u32 = 0x009a_3910;
const ARRAY_SHRUNK_CAPACITY: u32 = 0x0086_9600;
const PATH_ELEMENTS_DESTROY_RANGE: u32 = 0x0072_ba80;
const PATH_ELEMENTS_COPY: u32 = 0x009a_3b20;
const PATH_ELEMENTS_REALLOCATE: u32 = 0x009a_3c50;
const PATH_POINT_ASSIGN: u32 = 0x006c_f900;
const CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b930;
const FLOAT_SIMPLE_ARRAY_DESTRUCT: u32 = 0x006d_b720;
const KEY_ARRAY_DESTRUCT: u32 = 0x006d_b740;
const COVER_LOCATION_ASSIGN: u32 = 0x006e_4430;
const MEMORY_MANAGER_OBJECT: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b330;
const TRI_FAN_ARRAY_INIT: u32 = 0x0069_ba70;
const MEMORY_FREE: u32 = 0x0040_1030;
const COVER_LOCATION_ARRAY_VTABLE: u32 = 0x0106_cbec;
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_cc00;
const CANDIDATE_ARRAY_VTABLE: u32 = 0x0106_cc28;
const TRI_FAN_ARRAY_VTABLE: u32 = 0x0106_cc3c;
const FLOAT_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c6e0;
const CROSSED_TRIANGLE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_cc78;
const TRI_HANDLE_ARRAY_VTABLE: u32 = 0x0106_cca0;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Runs `body` with a stack block of the size the exe's function reserves; `f` addresses it where
/// the exe's frame put its locals (`f - 0xNN` names the local at `ebp-0xNN`).
fn with_frame<R>(e: &mut Engine, locals: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, block.addr() + locals + 0x40)
    })
}

/// The object an `NiPointer` slot holds (`00559450`).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, p(slot)))
}

/// An untyped pointer to `addr`.
#[inline(always)]
fn p(addr: u32) -> Ptr {
    Ptr::new(addr)
}

// Superseded at 006d7a20 by pathfind_cover_objects::holder_differs (kept for its callers).
/// Whether the first words of two `NiPointer` holders differ: `00631820` with `other`.
pub fn holder_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(HOLDER_DIFFERS, &args![this, other]).bool()
}

// Typed from 006d7a40
/// `Pathing::FindClosestReachableLocation` (Xbox PDB): resolves the navmesh triangles of `from`
/// and `to` (a null triangle reference for `to` without navmesh info), asks a max-cost search for
/// the point reachable from `from` that comes closest to `to` (`limit` bounds the cost) and
/// stores a copy of `from` moved to that point in `out`.
///
/// Without navmesh info for `from`, or without its triangle, `out` is a copy of `from`. Returns
/// `out`.
pub fn find_closest_reachable_location(
    e: &mut Engine,
    out: Ptr,
    from: Ptr,
    to: Ptr,
    limit: f32,
) -> Ptr {
    with_frame(e, 0x2150, |e, f| {
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![from, 0u32])
            .bool()
        {
            let _: Ptr<PathingLocation> = typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, out.cast(), from.cast())
            );
            return out;
        }
        let from_holder = f.wrapping_sub(0x2124);
        e.call(NAV_HOLDER_CONSTRUCT, &args![from_holder]);
        let from_triangle = f.wrapping_sub(0x2120);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(e, from.cast(), p(from_holder), p(from_triangle))
        ) {
            let _: Ptr<PathingLocation> = typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, out.cast(), from.cast())
            );
            e.call(NAV_HOLDER_RELEASE, &args![from_holder]);
            return out;
        }
        // The start reference: the navmesh pointer and the triangle.
        let start = f.wrapping_sub(0x20e0);
        let navmesh = held(e, from_holder);
        e.mem.set_u32(start, navmesh);
        let triangle = e.mem.u16(from_triangle);
        e.mem.set_u16(start + 4, triangle);
        e.call(NAV_HOLDER_RELEASE, &args![from_holder]);
        // The goal reference: empty unless `to` resolves.
        let goal = f.wrapping_sub(0x20f4);
        e.mem.set_u32(goal, 0);
        e.mem.set_u16(goal + 4, 0xffff);
        if e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![to, 0u32])
            .bool()
        {
            let to_holder = f.wrapping_sub(0x212c);
            e.call(NAV_HOLDER_CONSTRUCT, &args![to_holder]);
            let to_triangle = f.wrapping_sub(0x2128);
            if typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(e, to.cast(), p(to_holder), p(to_triangle))
            ) {
                let navmesh = held(e, to_holder);
                e.mem.set_u32(goal, navmesh);
                let triangle = e.mem.u16(to_triangle);
                e.mem.set_u16(goal + 4, triangle);
            }
            e.call(NAV_HOLDER_RELEASE, &args![to_holder]);
        }
        let search = f.wrapping_sub(0x20cc);
        let _: Ptr<super::layout::MaxCostSearch> = typed_call!(
            FAMILY,
            0x006a_b410,
            super::search::max_cost_search_new(e, p(search).cast())
        );
        let to_position = e
            .call(LOCATION_COPY_POSITION, &args![to, f.wrapping_sub(0x2138)])
            .u32();
        let from_position = e
            .call(LOCATION_COPY_POSITION, &args![from, f.wrapping_sub(0x2144)])
            .u32();
        let found = f.wrapping_sub(0x18);
        e.call(
            MAX_COST_SEARCH_FIND_POINT,
            &args![
                search,
                found,
                from_position,
                start,
                to_position,
                goal,
                limit
            ],
        );
        let moved = f.wrapping_sub(0x211c);
        let _: Ptr<PathingLocation> = typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(e, p(moved).cast(), from.cast())
        );
        e.call(LOCATION_SET_POSITION, &args![moved, found]);
        let _: Ptr<PathingLocation> = typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(e, out.cast(), p(moved).cast())
        );
        e.call(LOCATION_DESTRUCT, &args![moved]);
        typed_call!(
            FAMILY,
            0x006a_b480,
            super::max_cost::dtor_body(e, p(search))
        );
        out
    })
}

// Typed from 006d7ca0
/// Refreshes a `PathingLOSGridMap` (`grid_map_slot` is the address of the `NiPointer` that holds
/// it) for a set of locations: builds a `PathingLOSMap` around the grid map's center and radius,
/// lets the grid map fill it, scores every location of `locations` (a `BSSimpleArray` of 0x28-byte
/// `PathingLocation`s, each with the matching `float` of `headings` when that array is given, else
/// -1.0) through `score_los_map` (`006d7f40`) with the grid map's sight radius, counts the scored
/// triangles that are seen (positive score) and unseen (not 0x7f, not positive) into the LOS map
/// and merges it back into the grid map.
///
/// Returns false, doing nothing, when the grid map has no radius (`los_grid_radius_positive`).
pub fn refresh_los_grid_map(
    e: &mut Engine,
    grid_map_slot: Ptr,
    locations: Ptr,
    headings: Ptr,
) -> bool {
    with_frame(e, 0x140, |e, f| {
        let slot = grid_map_slot.addr();
        let grid_map = held(e, slot);
        if !typed_call!(
            FAMILY,
            0x006d_7f00,
            super::pathfind_los_fields::radius_above_zero(e, p(grid_map).cast())
        ) {
            return false;
        }
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x50u32)
        );
        let los_map = if memory != 0 {
            let grid_map = held(e, slot);
            let radius = e.call(LOS_GRID_MAP_RADIUS, &args![grid_map]).f32();
            let grid_map = held(e, slot);
            let center = typed_call!(
                FAMILY,
                0x006a_abd0,
                super::los::location_position(
                    e,
                    p(grid_map).cast(),
                    p(f.wrapping_sub(0x44)).cast()
                )
            )
            .addr();
            let (x, y, z) = (
                e.mem.u32(center),
                e.mem.u32(center + 4),
                e.mem.u32(center + 8),
            );
            typed_call!(
                FAMILY,
                0x006e_1370,
                super::search::los_map_new(e, p(memory), x, y, z, radius)
            )
            .addr()
        } else {
            0
        };
        let holder = f.wrapping_sub(0x1c);
        e.call(NI_POINTER_CONSTRUCT_FROM, &args![holder, los_map]);
        let grid_map = held(e, slot);
        e.call(LOS_GRID_MAP_FILL_LOS_MAP, &args![grid_map, holder]);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, locations)) as i32;
        for index in 0..count {
            let location = e
                .call(LOCATION_ARRAY_ELEMENT, &args![locations, index as u32])
                .u32();
            let heading = if headings.addr() != 0 {
                let element = typed_call!(
                    FAMILY,
                    0x006a_7ad0,
                    super::search::element(e, headings, index as u32)
                );
                e.mem.f32(element)
            } else {
                super::float_global(e, NO_HEADING)
            };
            let grid_map = held(e, slot);
            let sight_radius = e.call(FLOAT_AT_OFFSET_0X48, &args![grid_map]).f32();
            typed_call!(
                FAMILY,
                0x006d_7f40,
                score_los_map(e, p(location), p(holder), true, sight_radius, heading)
            );
        }
        let (mut seen, mut unseen) = (0u32, 0u32);
        let mut triangle = 0u32;
        loop {
            let los_map = held(e, holder);
            if triangle
                >= typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0055_b980,
                    crate::ai_queries::queries::word_at_2c(e, los_map)
                )
            {
                break;
            }
            let los_map = held(e, holder);
            let score = typed_call!(
                FAMILY,
                0x006d_7ee0,
                super::pathfind_los_fields::triangle_score(e, p(los_map).cast(), triangle)
            ) as i8;
            if score != 0x7f {
                if score > 0 {
                    seen += 1;
                } else {
                    unseen += 1;
                }
            }
            triangle += 1;
        }
        let los_map = held(e, holder);
        e.call(LOS_MAP_SET_SEEN_COUNT, &args![los_map, seen]);
        let los_map = held(e, holder);
        e.call(LOS_MAP_SET_UNSEEN_COUNT, &args![los_map, unseen]);
        let grid_map = held(e, slot);
        e.call(LOS_GRID_MAP_MERGE_LOS_MAP, &args![grid_map, holder]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, p(holder))
        );
        true
    })
}

// Superseded at 006d7ee0 by pathfind_los_fields::triangle_score (kept for its callers).
/// The score of triangle `index` of a `PathingLOSMap`: the byte `pTriangleScores[index]` (+0x18).
/// 0x7f marks an unscored triangle.
pub fn los_triangle_score(e: &mut Engine, this: Ptr, index: u32) -> u8 {
    let scores = e.mem.u32(this.addr() + 0x18);
    e.mem.u8(scores.wrapping_add(index))
}

// Superseded at 006d7f00 by pathfind_los_fields::radius_above_zero (kept for its callers).
/// Whether the `fRadius` (+0x44) of a `PathingLOSGridMap` is above zero.
pub fn los_grid_radius_positive(e: &mut Engine, this: Ptr) -> bool {
    let radius = e.mem.f32(this.addr() + 0x44) as f64;
    radius > super::double_global(e, ZERO_DOUBLE)
}

// Typed from 006d7f40
/// Scores the triangles of a `PathingLOSMap` (`los_map_slot` is the address of the `NiPointer`
/// that holds it) as seen from `location`.
///
/// For each navmesh of the LOS map the function visits the triangles whose score is still 0x7f
/// and that do not carry flag 0x20. A triangle is skipped (kept unscored) when the map has a
/// radius and the triangle center is farther than that radius from the map's center (the height
/// difference counted three times), and is scored as unseen when it is farther than
/// `sight_distance` (if positive) from the location, or lies behind the `heading` (if not
/// negative; the dot product of the heading direction `(sin, cos, 0)` with the vector to the
/// triangle center is negative). Otherwise it walks the navmesh triangles along the segment from
/// the triangle center to the location (`00698060`, `0068f460`, crossing into other navmeshes of
/// the map), collecting the visited triangles with their open-edge counts (`edge_neighbour_count`).
/// When the walk reaches the location's own triangle the visited triangles get those counts as
/// (positive) scores and widen the map's `iMaxScore`; when it is blocked (no matching edge, an edge
/// whose extra info is 1, or a navmesh outside the map) they get the counts negated as scores of
/// unseen triangles and widen `iMinScore`. Triangles that already have a score keep it. `reset`
/// first sets every non-positive score back to 0x7f.
///
/// Returns false when the map has no navmesh or the location has no triangle. The two step
/// counters the game keeps in `ebp-0x20` and `ebp-0x2c` are written but never read, and are left
/// out.
#[allow(clippy::cast_possible_truncation)] // The exe rounds each step to a float.
pub fn score_los_map(
    e: &mut Engine,
    location: Ptr,
    los_map_slot: Ptr,
    reset: bool,
    sight_distance: f32,
    heading: f32,
) -> bool {
    with_frame(e, 0x140, |e, f| {
        let slot = los_map_slot.addr();
        let los_map = held(e, slot);
        if typed_call!(
            FAMILY,
            0x006d_8990,
            super::pathfind_los_fields::navmesh_count(e, p(los_map).cast())
        ) == 0
        {
            return false;
        }
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
        {
            return false;
        }
        let start_holder = f.wrapping_sub(0x1c);
        e.call(NAV_HOLDER_CONSTRUCT, &args![start_holder]);
        let start_triangle = f.wrapping_sub(0x3c);
        e.mem.set_u16(start_triangle, 0xffff);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                location.cast(),
                p(start_holder),
                p(start_triangle)
            )
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![start_holder]);
            return false;
        }
        if reset {
            let los_map = held(e, slot);
            e.call(LOS_MAP_RESET_SCORES, &args![los_map]);
        }
        let location_position = f.wrapping_sub(0x18);
        e.call(LOCATION_COPY_POSITION, &args![location, location_position]);
        let los_map = held(e, slot);
        let center = f.wrapping_sub(0x38);
        let _: Ptr<NiPoint3> = typed_call!(
            FAMILY,
            0x006a_b380,
            super::point::copy_member_point(e, p(los_map).cast(), p(center).cast())
        );
        let los_map = held(e, slot);
        let radius = e.call(FLOAT_AT_OFFSET_0X48, &args![los_map]).f32();
        let radius_squared = (radius as f64 * radius as f64) as f32;
        let direction = f.wrapping_sub(0x48);
        copy_words(e, direction, ZERO_VECTOR, 3);
        if heading >= 0.0 {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_69a0,
                crate::extra_data::records::sincos(e, heading, direction, direction + 4)
            );
        }

        let mut navmesh_index = 0u32;
        loop {
            let los_map = held(e, slot);
            if navmesh_index
                >= typed_call!(
                    FAMILY,
                    0x006d_8990,
                    super::pathfind_los_fields::navmesh_count(e, p(los_map).cast())
                )
            {
                break;
            }
            let los_map = held(e, slot);
            let element = typed_call!(
                FAMILY,
                0x006d_89b0,
                super::pathfind_misc::navmesh_slot(e, p(los_map).cast(), navmesh_index)
            );
            let holder = f.wrapping_sub(0x54);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(e, holder, element.addr())
            );
            let offset = f.wrapping_sub(0x50);
            e.mem.set_u32(offset, 0);
            let navmesh = held(e, holder);
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, p(navmesh)));
            let los_map = held(e, slot);
            if !e
                .call(LOS_MAP_FIND_OFFSET, &args![los_map, form_id, offset])
                .bool()
            {
                e.call(NAV_HOLDER_RELEASE, &args![holder]);
                navmesh_index += 1;
                continue;
            }
            let mut triangle = 0u32;
            'triangles: loop {
                let navmesh = held(e, holder);
                if triangle
                    >= typed_call!(
                        FAMILY,
                        0x0055_8200,
                        super::navmesh::triangle_count(e, Ptr::new(navmesh))
                    )
                {
                    break;
                }
                // The next triangle that is unscored and not flagged 0x20.
                loop {
                    let index = triangle.wrapping_add(e.mem.u32(offset));
                    let los_map = held(e, slot);
                    let score = typed_call!(
                        FAMILY,
                        0x006d_7ee0,
                        super::pathfind_los_fields::triangle_score(e, p(los_map).cast(), index)
                    ) as i8;
                    if score == 0x7f {
                        let navmesh = held(e, holder);
                        let record = typed_call!(
                            FAMILY,
                            0x0055_82f0,
                            super::navmesh::triangle(
                                e,
                                Ptr::new(navmesh),
                                (triangle & 0xffff) as u16
                            )
                        );
                        if !typed_call!(
                            FAMILY,
                            0x0069_1140,
                            super::navmesh::has_flags(e, record, 0x20u32)
                        ) {
                            break;
                        }
                    }
                    triangle += 1;
                    let navmesh = held(e, holder);
                    if triangle
                        >= typed_call!(
                            FAMILY,
                            0x0055_8200,
                            super::navmesh::triangle_count(e, Ptr::new(navmesh))
                        )
                    {
                        break;
                    }
                }
                let navmesh = held(e, holder);
                if triangle
                    >= typed_call!(
                        FAMILY,
                        0x0055_8200,
                        super::navmesh::triangle_count(e, Ptr::new(navmesh))
                    )
                {
                    break;
                }
                let triangle_center = f.wrapping_sub(0x64);
                let navmesh = held(e, holder);
                let _: Ptr<NiPoint3> = typed_call!(
                    FAMILY,
                    0x0055_8220,
                    super::navmesh::center(
                        e,
                        Ptr::new(navmesh),
                        p(triangle_center).cast(),
                        (triangle & 0xffff) as u16
                    )
                );
                if radius != 0.0 {
                    let difference = f.wrapping_sub(0xac);
                    let _: Ptr<NiPoint3> = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            p(triangle_center).cast(),
                            p(difference).cast(),
                            p(center).cast()
                        )
                    );
                    let height = e.mem.f32(difference + 8);
                    let weight = super::double_global(e, LOS_HEIGHT_WEIGHT);
                    e.mem
                        .set_f32(difference + 8, (height as f64 * weight) as f32);
                    let distance_squared = f64::from(typed_call!(
                        FAMILY,
                        0x004a_7290,
                        super::point::length_squared(e, p(difference).cast())
                    ));
                    if (radius_squared as f64) < distance_squared {
                        triangle += 1;
                        continue 'triangles;
                    }
                }
                if sight_distance > 0.0 || heading >= 0.0 {
                    let mut blocked = false;
                    let own = e
                        .call(
                            LOCATION_COPY_POSITION,
                            &args![location, f.wrapping_sub(0x110)],
                        )
                        .u32();
                    let to_location = f.wrapping_sub(0xb8);
                    let _: Ptr<NiPoint3> = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            p(triangle_center).cast(),
                            p(to_location).cast(),
                            p(own).cast()
                        )
                    );
                    if sight_distance > 0.0 {
                        let distance_squared = f64::from(typed_call!(
                            FAMILY,
                            0x004a_7290,
                            super::point::length_squared(e, p(to_location).cast())
                        ));
                        if (sight_distance as f64 * sight_distance as f64) < distance_squared {
                            blocked = true;
                        }
                    }
                    if !blocked && heading >= 0.0 {
                        let dot = f64::from(typed_call!(
                            leaf::FAMILY,
                            0x004b_6190,
                            leaf::point3_dot(e, p(direction), to_location)
                        ));
                        if dot < 0.0 {
                            blocked = true;
                        }
                    }
                    if blocked {
                        let index = triangle.wrapping_add(e.mem.u32(offset));
                        let los_map = held(e, slot);
                        if typed_call!(
                            FAMILY,
                            0x006d_7ee0,
                            super::pathfind_los_fields::triangle_score(e, p(los_map).cast(), index)
                        ) as i8
                            == 0x7f
                        {
                            let navmesh = held(e, holder);
                            let edges = typed_call!(
                                FAMILY,
                                0x006d_8910,
                                super::pathfind_cover_objects::open_edge_count(
                                    e,
                                    Ptr::new(navmesh),
                                    triangle as u16
                                )
                            ) as i8;
                            let value = (-(edges as i32)) as u32;
                            let index = triangle.wrapping_add(e.mem.u32(offset));
                            let los_map = held(e, slot);
                            typed_call!(
                                FAMILY,
                                0x006d_8970,
                                super::pathfind_los_fields::set_triangle_score(
                                    e,
                                    p(los_map).cast(),
                                    index,
                                    value as u8
                                )
                            );
                        }
                        triangle += 1;
                        continue 'triangles;
                    }
                }

                // Walk from the triangle center to the location.
                let center_2d = f.wrapping_sub(0x9c);
                let (center_x, center_y) =
                    (e.mem.f32(triangle_center), e.mem.f32(triangle_center + 4));
                let _: Ptr = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(e, p(center_2d), center_x, center_y)
                );
                let location_2d = f.wrapping_sub(0x94);
                let (location_x, location_y) = (
                    e.mem.f32(location_position),
                    e.mem.f32(location_position + 4),
                );
                let _: Ptr = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(e, p(location_2d), location_x, location_y)
                );
                let hit = f.wrapping_sub(0x88);
                let _: u32 = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p(hit)));
                let mut current_triangle = triangle as u16;
                let mut current_navmesh = held(e, holder);
                let current_offset = f.wrapping_sub(0xa0);
                let first_offset = e.mem.u32(offset);
                e.mem.set_u32(current_offset, first_offset);
                let mut found = false;
                let entries = f.wrapping_sub(0x7c);
                typed_call!(
                    FAMILY,
                    0x006d_b890,
                    super::pathfind_solvers_b::crossed_triangle_scrap_array_ctor(
                        e,
                        p(entries).cast(),
                        0x40u32,
                        0u32,
                        0u32
                    )
                );
                let edges = typed_call!(
                    FAMILY,
                    0x006d_8910,
                    super::pathfind_cover_objects::open_edge_count(
                        e,
                        Ptr::new(current_navmesh),
                        current_triangle
                    )
                );
                let index = (current_triangle as u32).wrapping_add(e.mem.u32(current_offset));
                let entry = typed_call!(
                    FAMILY,
                    0x006d_89d0,
                    super::pathfind_misc::fill_score_entry(
                        e,
                        p(f.wrapping_sub(0x118)),
                        index,
                        edges
                    )
                );
                e.call(SCORE_ENTRY_ARRAY_ADD, &args![entries, entry.addr()]);
                if current_triangle == e.mem.u16(start_triangle)
                    && current_navmesh == held(e, start_holder)
                {
                    found = true;
                } else {
                    let mut edge = typed_call!(
                        FAMILY,
                        0x0069_8060,
                        super::navmesh::triangle_edge(
                            e,
                            Ptr::new(current_navmesh),
                            current_triangle,
                            -1i32,
                            p(center_2d).cast(),
                            p(location_2d).cast(),
                            p(hit).cast()
                        )
                    );
                    let next_navmesh_slot = f.wrapping_sub(0xcc);
                    let next_triangle_slot = f.wrapping_sub(0xc4);
                    let next_edge_slot = f.wrapping_sub(0xc8);
                    while edge != -1i32 {
                        if !typed_call!(
                            FAMILY,
                            0x0068_f460,
                            super::navmesh::matching_edge(
                                e,
                                Ptr::new(current_navmesh),
                                current_triangle,
                                edge,
                                p(next_navmesh_slot),
                                p(next_triangle_slot),
                                p(next_edge_slot)
                            )
                        ) {
                            break;
                        }
                        let info = typed_call!(
                            FAMILY,
                            0x0068_f230,
                            super::navmesh::edge_info(
                                e,
                                Ptr::new(current_navmesh),
                                current_triangle,
                                edge
                            )
                        );
                        if info != 0 && e.mem.u32(info) == 1 {
                            break;
                        }
                        let next_navmesh = e.mem.u32(next_navmesh_slot);
                        if next_navmesh != current_navmesh {
                            let form_id = typed_call!(
                                leaf::FAMILY,
                                0x0084_e3a0,
                                leaf::word_at_c(e, p(next_navmesh))
                            );
                            let los_map = held(e, slot);
                            if !e
                                .call(
                                    LOS_MAP_FIND_OFFSET,
                                    &args![los_map, form_id, current_offset],
                                )
                                .bool()
                            {
                                break;
                            }
                            let vertices = f.wrapping_sub(0xf0);
                            let next_triangle = e.mem.u16(next_triangle_slot) as u32;
                            let next_edge = e.mem.u32(next_edge_slot);
                            let _: Ptr = typed_call!(
                                FAMILY,
                                0x0068_f040,
                                super::navmesh::edge_vertices(
                                    e,
                                    Ptr::<NavMesh>::new(next_navmesh),
                                    p(vertices),
                                    next_triangle as u16,
                                    next_edge as i32
                                )
                            );
                            let (first, second) = (e.mem.u32(vertices), e.mem.u32(vertices + 4));
                            let (x, y) = (e.mem.f32(first), e.mem.f32(first + 4));
                            let edge_start = f.wrapping_sub(0xe8);
                            let _: Ptr = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0045_2dc0,
                                crate::dispatch::math::point2_new(e, p(edge_start), x, y)
                            );
                            let (x, y) = (e.mem.f32(second), e.mem.f32(second + 4));
                            let edge_end = f.wrapping_sub(0xe0);
                            let _: Ptr = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0045_2dc0,
                                crate::dispatch::math::point2_new(e, p(edge_end), x, y)
                            );
                            let closest = typed_call!(
                                FAMILY,
                                0x006b_a3d0,
                                super::navmeshmath::segment_line_2d(
                                    e,
                                    p(f.wrapping_sub(0x120)).cast(),
                                    p(edge_start).cast(),
                                    p(edge_end).cast(),
                                    p(hit).cast(),
                                    p(location_2d).cast()
                                )
                            );
                            let (x, y) = (e.mem.u32(closest.addr()), e.mem.u32(closest.addr() + 4));
                            e.mem.set_u32(hit, x);
                            e.mem.set_u32(hit + 4, y);
                        }
                        current_navmesh = next_navmesh;
                        current_triangle = e.mem.u16(next_triangle_slot);
                        let edges = typed_call!(
                            FAMILY,
                            0x006d_8910,
                            super::pathfind_cover_objects::open_edge_count(
                                e,
                                Ptr::new(current_navmesh),
                                current_triangle
                            )
                        );
                        let index =
                            (current_triangle as u32).wrapping_add(e.mem.u32(current_offset));
                        let entry = typed_call!(
                            FAMILY,
                            0x006d_89d0,
                            super::pathfind_misc::fill_score_entry(
                                e,
                                p(f.wrapping_sub(0x128)),
                                index,
                                edges
                            )
                        );
                        e.call(SCORE_ENTRY_ARRAY_ADD, &args![entries, entry.addr()]);
                        let new_hit = f.wrapping_sub(0xd4);
                        let _: u32 =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p(new_hit)));
                        let entered_edge = e.mem.u32(next_edge_slot);
                        edge = typed_call!(
                            FAMILY,
                            0x0069_8060,
                            super::navmesh::triangle_edge(
                                e,
                                Ptr::new(current_navmesh),
                                current_triangle,
                                entered_edge as i32,
                                p(hit).cast(),
                                p(location_2d).cast(),
                                p(new_hit).cast()
                            )
                        );
                        let (x, y) = (e.mem.u32(new_hit), e.mem.u32(new_hit + 4));
                        e.mem.set_u32(hit, x);
                        e.mem.set_u32(hit + 4, y);
                        if current_triangle == e.mem.u16(start_triangle)
                            && current_navmesh == held(e, start_holder)
                        {
                            found = true;
                            break;
                        }
                    }
                }

                if found {
                    let mut k = 0u32;
                    while k < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(entries)))
                    {
                        let element = typed_call!(
                            FAMILY,
                            0x0069_50d0,
                            super::search::entry_8(e, p(entries).cast(), k)
                        );
                        let score = e.mem.u8(element + 4);
                        let element = typed_call!(
                            FAMILY,
                            0x0069_50d0,
                            super::search::entry_8(e, p(entries).cast(), k)
                        );
                        let index = e.mem.u32(element);
                        let los_map = held(e, slot);
                        typed_call!(
                            FAMILY,
                            0x006d_8970,
                            super::pathfind_los_fields::set_triangle_score(
                                e,
                                p(los_map).cast(),
                                index,
                                score
                            )
                        );
                        k += 1;
                    }
                    let mut k = 0u32;
                    while k < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(entries)))
                    {
                        let los_map = held(e, slot);
                        if e.call(LOS_MAP_MAX_SCORE, &args![los_map]).u8() as i8 == 3 {
                            break;
                        }
                        let element = typed_call!(
                            FAMILY,
                            0x0069_50d0,
                            super::search::entry_8(e, p(entries).cast(), k)
                        );
                        let score = e.mem.i8(element + 4) as i32;
                        let los_map = held(e, slot);
                        let maximum = e.call(LOS_MAP_MAX_SCORE, &args![los_map]).u8() as i8 as i32;
                        if score > maximum {
                            let element = typed_call!(
                                FAMILY,
                                0x0069_50d0,
                                super::search::entry_8(e, p(entries).cast(), k)
                            );
                            let score = e.mem.u8(element + 4) as u32;
                            let los_map = held(e, slot);
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0044_10d0,
                                crate::cell_refs::queue::set_byte_38(
                                    e,
                                    los_map,
                                    score.to_le_bytes()[0]
                                )
                            );
                        }
                        k += 1;
                    }
                } else {
                    let mut k = 0u32;
                    while k < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(entries)))
                    {
                        let element = typed_call!(
                            FAMILY,
                            0x0069_50d0,
                            super::search::entry_8(e, p(entries).cast(), k)
                        );
                        let index = e.mem.u32(element);
                        let los_map = held(e, slot);
                        if typed_call!(
                            FAMILY,
                            0x006d_7ee0,
                            super::pathfind_los_fields::triangle_score(e, p(los_map).cast(), index)
                        ) as i8
                            == 0x7f
                        {
                            let element = typed_call!(
                                FAMILY,
                                0x0069_50d0,
                                super::search::entry_8(e, p(entries).cast(), k)
                            );
                            let value = (-(e.mem.i8(element + 4) as i32)) as u32;
                            let element = typed_call!(
                                FAMILY,
                                0x0069_50d0,
                                super::search::entry_8(e, p(entries).cast(), k)
                            );
                            let index = e.mem.u32(element);
                            let los_map = held(e, slot);
                            typed_call!(
                                FAMILY,
                                0x006d_8970,
                                super::pathfind_los_fields::set_triangle_score(
                                    e,
                                    p(los_map).cast(),
                                    index,
                                    value as u8
                                )
                            );
                        }
                        k += 1;
                    }
                    let mut k = 0u32;
                    while k < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(entries)))
                    {
                        let los_map = held(e, slot);
                        if typed_call!(
                            FAMILY,
                            0x006a_abf0,
                            super::los::flag_byte(e, p(los_map).cast())
                        ) as i8
                            == -3
                        {
                            break;
                        }
                        let element = typed_call!(
                            FAMILY,
                            0x0069_50d0,
                            super::search::entry_8(e, p(entries).cast(), k)
                        );
                        let score = -(e.mem.i8(element + 4) as i32);
                        let los_map = held(e, slot);
                        let minimum = typed_call!(
                            FAMILY,
                            0x006a_abf0,
                            super::los::flag_byte(e, p(los_map).cast())
                        ) as i8 as i32;
                        if score < minimum {
                            let element = typed_call!(
                                FAMILY,
                                0x0069_50d0,
                                super::search::entry_8(e, p(entries).cast(), k)
                            );
                            let value = (-(e.mem.i8(element + 4) as i32)) as u32;
                            let los_map = held(e, slot);
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0044_10f0,
                                crate::cell_refs::queue::set_byte_39(
                                    e,
                                    los_map,
                                    value.to_le_bytes()[0]
                                );
                                words los_map, value
                            );
                        }
                        k += 1;
                    }
                }
                triangle += 1;
                typed_call!(
                    FAMILY,
                    0x006d_b950,
                    super::pathfind_array_deleters::crossed_triangle_scrap_array_dtor(
                        e,
                        p(entries).cast()
                    )
                );
            }
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            navmesh_index += 1;
        }
        e.call(NAV_HOLDER_RELEASE, &args![start_holder]);
        true
    })
}

// Superseded at 006d8910 by pathfind_cover_objects::open_edge_count (kept for its callers).
/// How many of the three edges of triangle `triangle` of a navmesh have a neighbouring triangle
/// (`u16` neighbour other than 0xffff).
pub fn edge_neighbour_count(e: &mut Engine, this: Ptr<NavMesh>, triangle: u16) -> u8 {
    let mut count = 0u8;
    for edge in 0..3i32 {
        let record = typed_call!(
            FAMILY,
            0x0055_8dd0,
            super::navmesh::triangle_at(e, this.at(NavMesh::triangles), u32::from(triangle))
        );
        if typed_call!(
            FAMILY,
            0x0068_f200,
            super::navmesh::has_link(e, record, edge)
        ) {
            count += 1;
        }
    }
    count
}

// Superseded at 006d8970 by pathfind_los_fields::set_triangle_score (kept for its callers).
/// Stores `score` as the score of triangle `index` of a `PathingLOSMap` (`pTriangleScores[index]`,
/// +0x18).
pub fn set_los_triangle_score(e: &mut Engine, this: Ptr, index: u32, score: u8) {
    let scores = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u8(scores.wrapping_add(index), score);
}

// Superseded at 006d8990 by pathfind_los_fields::navmesh_count (kept for its callers).
/// The number of navmeshes of a `PathingLOSMap`: the size of `NavMeshes` (+0x1c).
pub fn los_navmesh_count(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, p(this.addr() + 0x1c))
    )
}

// Superseded at 006d89b0 by pathfind_misc::navmesh_slot (kept for its callers).
/// The address of navmesh slot `index` of a `PathingLOSMap`'s `NavMeshes` (+0x1c).
pub fn los_navmesh_slot(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, p(this.addr() + 0x1c), index)
    )
}

// Superseded at 006d89d0 by pathfind_misc::fill_score_entry (kept for its callers).
/// Fills an 8-byte score entry: the triangle score index and the score byte. Returns `this`.
pub fn score_entry(e: &mut Engine, this: Ptr, index: u32, score: u8) -> Ptr {
    e.mem.set_u32(this.addr(), index);
    e.mem.set_u8(this.addr() + 4, score);
    this
}

// Superseded at 006d8a00 by pathfind_misc::collect_navmeshes (kept for its callers).
/// `collect_navmeshes` (`006d8a40`) with `single_navmesh` false: collects the navmeshes within
/// `radius` of `location` in `list`.
pub fn nearby_navmeshes(e: &mut Engine, location: Ptr, radius: f32, list: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x006d_8a40,
        collect_navmeshes(e, location, radius, list, false)
    )
}

// Superseded at 006d8a20 by pathfind_misc::collect_own_navmesh (kept for its callers).
/// `collect_navmeshes` (`006d8a40`) with `single_navmesh` true: collects only the navmesh of
/// `location` in `list`.
pub fn single_navmesh(e: &mut Engine, location: Ptr, radius: f32, list: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x006d_8a40,
        collect_navmeshes(e, location, radius, list, true)
    )
}

// Typed from 006d8a40
/// Collects navmesh holders into `list` (a list of `NiPointer<NavMesh>`): the navmeshes whose
/// bounds overlap the square of side `2 * radius` around `location`.
///
/// With `single_navmesh` the list gets the location's own navmesh (false without navmesh info).
/// Otherwise it starts from the cells: the location's cell when it is an interior cell, else the
/// exterior cells around the location's cell (3 by 3) that overlap the square. Every cell's
/// navmeshes are added; then, for each navmesh in the list (the list grows while it is walked),
/// the neighbouring navmeshes its info lists (`NavMeshInfo` arrays at +0x24 and +0x34) are added
/// when they are not in the list yet, lie in the same cell (interior) or worldspace (exterior) as
/// the location and have bounds that overlap the square.
///
/// Returns false when the location has no cell or the list ends up empty.
#[allow(clippy::cast_possible_truncation)]
pub fn collect_navmeshes(
    e: &mut Engine,
    location: Ptr,
    radius: f32,
    list: Ptr,
    single_navmesh: bool,
) -> bool {
    with_frame(e, 0x140, |e, f| {
        let position = f.wrapping_sub(0x24);
        e.call(LOCATION_COPY_POSITION, &args![location, position]);
        let cell = typed_call!(
            FAMILY,
            0x006d_d4f0,
            super::location::cell(e, location.cast())
        );
        if cell == 0 {
            return false;
        }
        let (x, y) = (e.mem.f32(position), e.mem.f32(position + 4));
        let search_minimum = f.wrapping_sub(0x18);
        let lowest = super::float_global(e, FLOAT_MAXIMUM_NEGATIVE);
        let _: u32 = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, p(search_minimum), x - radius, y - radius, lowest)
        );
        let search_maximum = f.wrapping_sub(0x30);
        let highest = super::float_global(e, super::FLOAT_MAX);
        let _: u32 = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, p(search_maximum), x + radius, y + radius, highest)
        );
        if !single_navmesh {
            let cells = f.wrapping_sub(0x44);
            let _: Ptr<SimpleArray> = typed_call!(
                FAMILY,
                0x006c_7530,
                super::search::cell_array_base_new(e, p(cells).cast())
            );
            if !e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
                let mut cell_x = e.call(CELL_GET_DATA_X, &args![cell]).i32().wrapping_sub(1);
                while cell_x < e.call(CELL_GET_DATA_X, &args![cell]).i32().wrapping_add(2) {
                    let mut cell_y = e.call(CELL_GET_DATA_Y, &args![cell]).i32().wrapping_sub(1);
                    while cell_y < e.call(CELL_GET_DATA_Y, &args![cell]).i32().wrapping_add(2) {
                        let cell_low = f.wrapping_sub(0x64);
                        let lowest = super::float_global(e, FLOAT_MAXIMUM_NEGATIVE);
                        let _: u32 = typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(
                                e,
                                p(cell_low).cast::<NiPoint3>(),
                                cell_x.wrapping_shl(12) as f32,
                                cell_y.wrapping_shl(12) as f32,
                                lowest
                            )
                        );
                        let cell_high = f.wrapping_sub(0x58);
                        let highest = super::float_global(e, super::FLOAT_MAX);
                        let width = super::double_global(e, CELL_WIDTH);
                        let high_x = (cell_x.wrapping_shl(12) as f64 + width) as f32;
                        let high_y = (cell_y.wrapping_shl(12) as f64 + width) as f32;
                        let _: u32 = typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(
                                e,
                                p(cell_high).cast::<NiPoint3>(),
                                high_x,
                                high_y,
                                highest
                            )
                        );
                        if typed_call!(
                            FAMILY,
                            0x006d_93d0,
                            super::pathfind_misc::boxes_overlap(
                                e,
                                p(cell_low).cast::<NiPoint3>(),
                                p(cell_high).cast::<NiPoint3>(),
                                p(search_minimum).cast::<NiPoint3>(),
                                p(search_maximum).cast::<NiPoint3>()
                            )
                        ) {
                            let worldspace = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0054_ddd0,
                                crate::cell_refs::cell_members::world_space(e, cell)
                            );
                            let neighbour = e
                                .call(
                                    WORLDSPACE_GET_CELL_FROM_COORD,
                                    &args![worldspace, cell_x as u32, cell_y as u32],
                                )
                                .u32();
                            e.mem.set_u32(f.wrapping_sub(0x68), neighbour);
                            e.call(INFO_ARRAY_ADD, &args![cells, f.wrapping_sub(0x68)]);
                        }
                        cell_y = cell_y.wrapping_add(1);
                    }
                    cell_x = cell_x.wrapping_add(1);
                }
            } else {
                let own_cell = typed_call!(
                    FAMILY,
                    0x006d_d4f0,
                    super::location::cell(e, location.cast())
                );
                e.mem.set_u32(f.wrapping_sub(0xb4), own_cell);
                e.call(INFO_ARRAY_ADD, &args![cells, f.wrapping_sub(0xb4)]);
            }
            if e.call(ARRAY_IS_EMPTY, &args![cells]).bool() {
                e.call(CELL_LIST_DESTRUCT, &args![cells]);
                return false;
            }
            let mut cell_index = 0u32;
            while cell_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(cells)))
            {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, p(cells), cell_index)
                );
                let listed_cell = e.mem.u32(slot);
                if listed_cell != 0
                    && typed_call!(
                        crate::multibound::FAMILY,
                        0x0070_ec90,
                        crate::multibound::getters::word_at_64(e, p(listed_cell))
                    ) != 0
                {
                    let mut navmesh_index = 0u32;
                    loop {
                        let navmeshes = typed_call!(
                            crate::multibound::FAMILY,
                            0x0070_ec90,
                            crate::multibound::getters::word_at_64(e, p(listed_cell))
                        );
                        if navmesh_index
                            >= typed_call!(
                                crate::dispatch::FAMILY,
                                0x0062_0b80,
                                crate::dispatch::scene::word_8(e, navmeshes)
                            )
                        {
                            break;
                        }
                        let out = f.wrapping_sub(0xbc);
                        let navmeshes = typed_call!(
                            crate::multibound::FAMILY,
                            0x0070_ec90,
                            crate::multibound::getters::word_at_64(e, p(listed_cell))
                        );
                        let holder = e
                            .call(NAVMESH_ARRAY_GET, &args![navmeshes, out, navmesh_index])
                            .u32();
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_f850,
                            crate::extra_data::arrays::navmesh_array_add(e, list.addr(), holder)
                        );
                        e.call(NAV_HOLDER_RELEASE, &args![out]);
                        navmesh_index += 1;
                    }
                }
                cell_index += 1;
            }
            e.call(CELL_LIST_DESTRUCT, &args![cells]);
        } else {
            if !e
                .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
                .bool()
            {
                return false;
            }
            let holder = f.wrapping_sub(0x78);
            e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
            if !typed_call!(
                FAMILY,
                0x006d_d610,
                super::location::mesh(e, location.cast(), p(holder))
            ) {
                e.call(NAV_HOLDER_RELEASE, &args![holder]);
                return false;
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f850,
                crate::extra_data::arrays::navmesh_array_add(e, list.addr(), holder)
            );
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
        }
        if e.call(ARRAY_IS_EMPTY, &args![list]).bool() {
            return false;
        }
        let mut list_index = 0u32;
        while list_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) {
            let element = typed_call!(
                FAMILY,
                0x006a_7ad0,
                super::search::element(e, list, list_index)
            );
            let holder = f.wrapping_sub(0x88);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(e, holder, element)
            );
            let navmesh = held(e, holder);
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            let first_count = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, p(info + 0x24))
            );
            let navmesh = held(e, holder);
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            let second_count = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, p(info + 0x34))
            );
            let mut neighbour_index = 0u32;
            while neighbour_index < first_count.wrapping_add(second_count) {
                let candidate = if neighbour_index < first_count {
                    let navmesh = held(e, holder);
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::new(navmesh))
                    );
                    let slot = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, p(info + 0x24), neighbour_index)
                    );
                    e.mem.u32(slot)
                } else {
                    let navmesh = held(e, holder);
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::new(navmesh))
                    );
                    let slot = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, p(info + 0x34), neighbour_index - first_count)
                    );
                    e.mem.u32(slot)
                };
                if candidate != 0 {
                    let found = f.wrapping_sub(0x94);
                    e.call(NAV_HOLDER_CONSTRUCT, &args![found]);
                    if typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        super::navmesh::resolve(
                            e,
                            Ptr::<super::layout::NavMeshInfo>::new(candidate),
                            p(found)
                        )
                    ) {
                        let listed = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0071_9b20,
                            crate::dispatch::refs::array_find(
                                e,
                                list,
                                p(found).addr(),
                                0u32,
                                HOLDER_COMPARE_FUNCTION
                            )
                        );
                        if listed == -1 {
                            let navmesh = held(e, found);
                            let navmesh_cell = e.call(NAVMESH_GET_CELL, &args![navmesh]).u32();
                            if navmesh_cell != 0 {
                                let same_place = if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
                                    navmesh_cell == cell
                                } else {
                                    let own = typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0054_ddd0,
                                        crate::cell_refs::cell_members::world_space(e, cell)
                                    );
                                    let other = typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0054_ddd0,
                                        crate::cell_refs::cell_members::world_space(
                                            e,
                                            navmesh_cell
                                        )
                                    );
                                    own == other
                                };
                                if same_place {
                                    let minimum = f.wrapping_sub(0xb0);
                                    let _: u32 = typed_call!(
                                        leaf::FAMILY,
                                        0x0068_15c0,
                                        leaf::same_word(e, p(minimum))
                                    );
                                    let maximum = f.wrapping_sub(0xa0);
                                    let _: u32 = typed_call!(
                                        leaf::FAMILY,
                                        0x0068_15c0,
                                        leaf::same_word(e, p(maximum))
                                    );
                                    let navmesh = held(e, found);
                                    if typed_call!(
                                        FAMILY,
                                        0x0069_69e0,
                                        super::navmesh::grid_range(
                                            e,
                                            Ptr::new(navmesh),
                                            p(minimum),
                                            p(maximum)
                                        )
                                    ) && typed_call!(
                                        FAMILY,
                                        0x006d_93d0,
                                        super::pathfind_misc::boxes_overlap(
                                            e,
                                            p(minimum).cast::<NiPoint3>(),
                                            p(maximum).cast::<NiPoint3>(),
                                            p(search_minimum).cast::<NiPoint3>(),
                                            p(search_maximum).cast::<NiPoint3>()
                                        )
                                    ) {
                                        typed_call!(
                                            crate::extra_data::FAMILY,
                                            0x0042_f850,
                                            crate::extra_data::arrays::navmesh_array_add(
                                                e,
                                                list.addr(),
                                                found
                                            )
                                        );
                                    }
                                }
                            }
                        }
                    }
                    e.call(NAV_HOLDER_RELEASE, &args![found]);
                }
                neighbour_index += 1;
            }
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            list_index += 1;
        }
        true
    })
}

// Superseded at 006d9100 by pathfind_solvers_b::get_navmesh_normal_for_location (kept for its callers).
/// `Pathing::GetNavmeshNormalForLocation` (Xbox PDB): stores the normal of the navmesh triangle
/// the location lies on in `out` (three words). Returns false without navmesh info or without a
/// triangle.
pub fn navmesh_normal_for_location(e: &mut Engine, location: Ptr, out: Ptr) -> bool {
    with_frame(e, 0x80, |e, f| {
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
        {
            return false;
        }
        let holder = f.wrapping_sub(0x10);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        let triangle = f.wrapping_sub(0x14);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(e, location.cast(), p(holder), p(triangle))
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        let navmesh = held(e, holder);
        let normal = typed_call!(
            FAMILY,
            0x0069_71e0,
            super::navmesh::plane_normal(
                e,
                Ptr::new(navmesh),
                p(f.wrapping_sub(0x24)).cast(),
                e.mem.u16(triangle)
            )
        );
        copy_words(e, out.addr(), normal.addr(), 3);
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        true
    })
}

/// Adds every navmesh of a cell's navmesh array to `list`, using the holder at `scratch` for each
/// in turn.
fn add_cell_navmeshes(e: &mut Engine, list: Ptr, navmeshes: u32, scratch: u32) {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, navmeshes)
        )
    {
        let holder = e
            .call(NAVMESH_ARRAY_GET, &args![navmeshes, scratch, index])
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f850,
            crate::extra_data::arrays::navmesh_array_add(e, list.addr(), holder)
        );
        e.call(NAV_HOLDER_RELEASE, &args![scratch]);
        index += 1;
    }
}

// Superseded at 006d91d0 by pathfind_solvers_c::fill_navmesh_list (kept for its callers).
/// Adds every navmesh of the loaded cells to `list` (a list of `NiPointer<NavMesh>`): those of
/// the `TES` interior cell when there is one (the word at +0x34 of the `TES` object), else those
/// of all exterior cells. Always returns true.
pub fn loaded_cells_navmeshes(e: &mut Engine, list: Ptr) -> bool {
    with_frame(e, 0x80, |e, f| {
        let tes = e.global::<u32>(TES_GLOBAL);
        if e.call(WORD_AT_OFFSET_0X34, &args![tes]).u32() != 0 {
            let interior = e.call(WORD_AT_OFFSET_0X34, &args![tes]).u32();
            let navmeshes = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, p(interior))
            );
            if navmeshes != 0 {
                add_cell_navmeshes(e, list, navmeshes, f.wrapping_sub(0x2c));
            }
        } else {
            let count = typed_call!(
                game_update::FAMILY,
                0x0045_3980,
                game_update::tes_helpers::loaded_cells_count(e, Ptr::new(tes))
            );
            let mut index = 0u32;
            while index < count {
                let cell = e.call(TES_EXTERIOR_CELL_AT, &args![tes, index]).u32();
                if cell != 0 {
                    let navmeshes = typed_call!(
                        crate::multibound::FAMILY,
                        0x0070_ec90,
                        crate::multibound::getters::word_at_64(e, p(cell))
                    );
                    if navmeshes != 0 {
                        add_cell_navmeshes(e, list, navmeshes, f.wrapping_sub(0x30));
                    }
                }
                index += 1;
            }
        }
        true
    })
}

// Superseded at 006d9350 by pathfind_solvers_b::query_cell_form (kept for its callers).
/// Forwards to `0054dc00` on the cell a form designates: `form` itself, or for form type 0x41
/// the word at +0x34 of the form; `results` is an array that gets room for at least 32 entries
/// first. Returns 0 for a null form, results array or cell.
pub fn form_cell_query(
    e: &mut Engine,
    form: Ptr,
    argument: u32,
    distance: f32,
    results: Ptr,
) -> u32 {
    if form.addr() == 0 || results.addr() == 0 {
        return 0;
    }
    if (typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, results)) as i32) < 0x20 {
        e.call(ARRAY_SET_RESERVED_SIZE, &args![results, 0x20u32]);
    }
    let cell = if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, form)
    )) == 0x41
    {
        e.call(WORD_AT_OFFSET_0X34, &args![form]).u32()
    } else {
        form.addr()
    };
    if cell == 0 {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_dc00,
        crate::cell_refs::cell_walks::door_references_near(
            e,
            cell,
            argument,
            distance,
            results.addr()
        )
    )
}

// Superseded at 006d93d0 by pathfind_misc::boxes_overlap (kept for its callers).
/// Whether the box `a .. b` overlaps the box `c .. d` (corner points of three `float`s): `b > c`
/// and `a < d` on every axis. A comparison with a NaN counts as passing.
pub fn boxes_overlap(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, d: Ptr) -> bool {
    for axis in 0..3u32 {
        let (a, b, c, d) = (
            e.mem.f32(a.addr() + 4 * axis),
            e.mem.f32(b.addr() + 4 * axis),
            e.mem.f32(c.addr() + 4 * axis),
            e.mem.f32(d.addr() + 4 * axis),
        );
        if b <= c || a >= d {
            return false;
        }
    }
    true
}

// Typed from 006d9480
/// Whether no open edge (an edge without neighbouring triangle) of the navmesh triangles in the
/// box of half-width `radius` around `location` comes within `radius` of the location.
///
/// The navmeshes come from `single_navmesh` (`006d8a20`); for each, `00696c00` lists the triangles
/// inside the box `location -/+ (radius, radius, 0)`, which are collected as (navmesh info,
/// triangle) references. Each edge of each referenced triangle without a neighbour is then tested
/// with `006ba9e0`; the first one within the radius makes the answer false.
#[allow(clippy::cast_possible_truncation)]
pub fn no_open_edge_near(e: &mut Engine, location: Ptr, radius: f32) -> bool {
    with_frame(e, 0x140, |e, f| {
        let triangles = f.wrapping_sub(0x1c);
        let _: Ptr = typed_call!(
            FAMILY,
            0x006d_b9e0,
            super::pathfind_array_deleters::tri_handle_array_ctor(e, p(triangles))
        );
        let navmeshes = f.wrapping_sub(0x3c);
        let _: u32 = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, navmeshes)
        );
        typed_call!(
            FAMILY,
            0x006d_8a20,
            super::pathfind_misc::collect_own_navmesh(e, location, radius, p(navmeshes))
        );
        let mut navmesh_index = 0u32;
        while navmesh_index
            < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(navmeshes)))
        {
            let found = f.wrapping_sub(0x50);
            let _: Ptr<SimpleArray> = typed_call!(
                FAMILY,
                0x0069_17d0,
                super::search::index_array_new(e, p(found).cast())
            );
            let _: u32 = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, p(f.wrapping_sub(0x80)), radius, radius, 0.0f32)
            );
            let position = e
                .call(
                    LOCATION_COPY_POSITION,
                    &args![location, f.wrapping_sub(0x74)],
                )
                .u32();
            let maximum = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    p(position).cast(),
                    p(f.wrapping_sub(0x8c)).cast(),
                    p(f.wrapping_sub(0x80)).cast()
                )
            )
            .addr();
            let _: u32 = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, p(f.wrapping_sub(0xa4)), radius, radius, 0.0f32)
            );
            let position = e
                .call(
                    LOCATION_COPY_POSITION,
                    &args![location, f.wrapping_sub(0x98)],
                )
                .u32();
            let minimum = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    p(position).cast(),
                    p(f.wrapping_sub(0xb0)).cast(),
                    p(f.wrapping_sub(0xa4)).cast()
                )
            )
            .addr();
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, p(navmeshes), navmesh_index)
            );
            let navmesh = held(e, slot);
            typed_call!(
                FAMILY,
                0x0069_6c00,
                super::navmesh_misc::grid_forward(e, Ptr::new(navmesh), minimum, maximum, found)
            );
            let mut found_index = 0u32;
            while found_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(found)))
            {
                let element = e.call(U16_ARRAY_ELEMENT, &args![found, found_index]).u32();
                let triangle = e.mem.u16(element) as u32;
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, p(navmeshes), navmesh_index)
                );
                let navmesh = held(e, slot);
                let info = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::new(navmesh))
                );
                let reference = typed_call!(
                    FAMILY,
                    0x0069_a660,
                    super::pov::triangle_ref_set(
                        e,
                        p(f.wrapping_sub(0xb8)).cast(),
                        info,
                        triangle as u16
                    )
                );
                e.call(
                    TRIANGLE_REFERENCE_ARRAY_ADD,
                    &args![triangles, reference.addr()],
                );
                found_index += 1;
            }
            typed_call!(
                FAMILY,
                0x0069_1800,
                super::search::index_array_drop(e, p(found).cast())
            );
            navmesh_index += 1;
        }
        let scratch = f.wrapping_sub(0x2c);
        e.call(SCRATCH_OBJECT_CONSTRUCT, &args![scratch]);
        let mut reference_index = 0u32;
        while reference_index
            < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, p(triangles)))
        {
            let holder = f.wrapping_sub(0x5c);
            e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
            let reference = typed_call!(
                FAMILY,
                0x0069_50d0,
                super::search::entry_8(e, p(triangles).cast(), reference_index)
            );
            let info = e.mem.u32(reference);
            if typed_call!(
                FAMILY,
                0x0069_ad00,
                super::navmesh::resolve(e, Ptr::<super::layout::NavMeshInfo>::new(info), p(holder))
            ) {
                for edge in 0..3i32 {
                    let reference = typed_call!(
                        FAMILY,
                        0x0069_50d0,
                        super::search::entry_8(e, p(triangles).cast(), reference_index)
                    );
                    let triangle = e.mem.u16(reference + 4) as u32;
                    let navmesh = held(e, holder);
                    let record = typed_call!(
                        FAMILY,
                        0x0055_82f0,
                        super::navmesh::triangle(e, Ptr::new(navmesh), triangle as u16)
                    );
                    if typed_call!(
                        FAMILY,
                        0x0068_f200,
                        super::navmesh::has_link(e, record, edge)
                    ) {
                        continue;
                    }
                    let reference = typed_call!(
                        FAMILY,
                        0x0069_50d0,
                        super::search::entry_8(e, p(triangles).cast(), reference_index)
                    );
                    let triangle = e.mem.u16(reference + 4) as u32;
                    let vertices = f.wrapping_sub(0x68);
                    let navmesh = held(e, holder);
                    let _: Ptr = typed_call!(
                        FAMILY,
                        0x0068_f040,
                        super::navmesh::edge_vertices(
                            e,
                            Ptr::new(navmesh),
                            p(vertices),
                            triangle as u16,
                            edge
                        )
                    );
                    let position = e
                        .call(
                            LOCATION_COPY_POSITION,
                            &args![location, f.wrapping_sub(0xc4)],
                        )
                        .u32();
                    let (first, second) = (e.mem.u32(vertices), e.mem.u32(vertices + 4));
                    if typed_call!(
                        FAMILY,
                        0x006b_a9e0,
                        super::navmeshmath::segment_circle_intersection(
                            e,
                            p(first).cast(),
                            p(second).cast(),
                            p(position).cast(),
                            radius
                        )
                    ) {
                        e.call(NAV_HOLDER_RELEASE, &args![holder]);
                        e.call(SCRATCH_OBJECT_DESTRUCT, &args![scratch]);
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_f830,
                            crate::extra_data::arrays::navmesh_array_drop(e, navmeshes)
                        );
                        typed_call!(
                            FAMILY,
                            0x006d_ba10,
                            super::pathfind_array_deleters::tri_handle_array_dtor(
                                e,
                                p(triangles).cast()
                            )
                        );
                        return false;
                    }
                }
            }
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            reference_index += 1;
        }
        e.call(SCRATCH_OBJECT_DESTRUCT, &args![scratch]);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f830,
            crate::extra_data::arrays::navmesh_array_drop(e, navmeshes)
        );
        typed_call!(
            FAMILY,
            0x006d_ba10,
            super::pathfind_array_deleters::tri_handle_array_dtor(e, p(triangles).cast())
        );
        true
    })
}

// Superseded at 006d97b0 by pathfind_solvers_b::get_nav_mesh_z_for_location (kept for its callers).
/// `Pathing::GetNavMeshZForLocation` (Xbox PDB): builds a location from `position`, `cell` and
/// `worldspace` and asks `navmesh_z_for_location_ov2` (`006d9830`) for its navmesh height, stored
/// in `out`.
pub fn navmesh_z_for_location(
    e: &mut Engine,
    position: Ptr,
    cell: Ptr,
    worldspace: Ptr,
    out: Ptr,
) -> bool {
    with_frame(e, 0x80, |e, f| {
        let location = f.wrapping_sub(0x34);
        let _: Ptr<PathingLocation> = typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(
                e,
                p(location).cast(),
                position.addr(),
                cell.addr(),
                worldspace.addr()
            )
        );
        let found = typed_call!(
            FAMILY,
            0x006d_9830,
            super::pathfind_solvers_c::nav_mesh_z_for_location(e, p(location), out)
        );
        e.call(LOCATION_DESTRUCT, &args![location]);
        found
    })
}

// Superseded at 006d9830 by pathfind_solvers_c::nav_mesh_z_for_location (kept for its callers).
/// `Pathing::GetNavMeshZForLocation_ov2` (Xbox PDB): stores in `out` the height of the navmesh
/// triangle under the location (computed by `NavMesh::ComputeTriangleZForLocation` with limits of
/// 180.0), or the location's own height when it has no navmesh info, no triangle, or the position
/// is outside the triangle. Returns whether the navmesh height was found.
pub fn navmesh_z_for_location_ov2(e: &mut Engine, location: Ptr, out: Ptr) -> bool {
    with_frame(e, 0xa0, |e, f| {
        let own_height = |e: &mut Engine, scratch: u32| {
            let position = e
                .call(LOCATION_COPY_POSITION, &args![location, scratch])
                .u32();
            let height = e.mem.f32(position + 8);
            e.mem.set_f32(out.addr(), height);
        };
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
        {
            own_height(e, f.wrapping_sub(0x20));
            return false;
        }
        if !typed_call!(
            FAMILY,
            0x006d_d6a0,
            super::location::has_triangle(e, location.cast())
        ) {
            own_height(e, f.wrapping_sub(0x2c));
            return false;
        }
        let holder = f.wrapping_sub(0x14);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        let triangle = f.wrapping_sub(0x10);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(e, location.cast(), p(holder), p(triangle))
        ) {
            own_height(e, f.wrapping_sub(0x38));
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        let limit = super::float_global(e, TRIANGLE_Z_LIMIT);
        let position = e
            .call(
                LOCATION_COPY_POSITION,
                &args![location, f.wrapping_sub(0x48)],
            )
            .u32();
        let navmesh = held(e, holder);
        let inside = typed_call!(
            FAMILY,
            0x0069_7980,
            super::navmesh::triangle_z(
                e,
                Ptr::new(navmesh),
                e.mem.u16(triangle),
                p(position).cast(),
                limit,
                limit,
                out
            )
        );
        if !inside {
            own_height(e, f.wrapping_sub(0x54));
        }
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        inside
    })
}

/// Destroys the locations a tangent function built, the last one first.
fn destroy_locations(e: &mut Engine, locations: &[u32]) {
    for location in locations.iter().rev() {
        e.call(LOCATION_DESTRUCT, &args![*location]);
    }
}

/// The exit of the tangent functions that answer with the zero vector: stores it in `out`,
/// destroys the built locations and returns `out`.
fn finish_with_zero(e: &mut Engine, locations: &[u32], out: Ptr) -> Ptr {
    copy_words(e, out.addr(), ZERO_VECTOR, 3);
    destroy_locations(e, locations);
    out
}

/// After a sideways line of sight from `places[0]` stopped at `places[1]` (the location the line
/// of sight wrote its stopping place to): when the vector `ahead` is longer (squared) than the one
/// from the line's start to the stopping place, the end point becomes the stopping place. The
/// four `offsets` are the frame's scratch points: the position of the line's start, of the
/// stopping place, their difference and the position copied to the end point.
fn pull_end_to_hit(
    e: &mut Engine,
    places: [u32; 2],
    offsets: [u32; 4],
    f: u32,
    ahead: u32,
    end: u32,
) {
    let line_start = e
        .call(
            LOCATION_COPY_POSITION,
            &args![places[0], f.wrapping_sub(offsets[0])],
        )
        .u32();
    let stop = e
        .call(
            LOCATION_COPY_POSITION,
            &args![places[1], f.wrapping_sub(offsets[1])],
        )
        .u32();
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            p(stop).cast(),
            p(f.wrapping_sub(offsets[2])).cast(),
            p(line_start).cast()
        )
    )
    .addr();
    let to_stop = f64::from(typed_call!(
        FAMILY,
        0x004a_7290,
        super::point::length_squared(e, p(difference).cast())
    ));
    let straight = f64::from(typed_call!(
        FAMILY,
        0x004a_7290,
        super::point::length_squared(e, p(ahead).cast())
    ));
    if straight > to_stop {
        let position = e
            .call(
                LOCATION_COPY_POSITION,
                &args![places[1], f.wrapping_sub(offsets[3])],
            )
            .u32();
        copy_words(e, end, position, 3);
    }
}

// Typed from 006d99a0
/// Builds the first tangent (the direction a path starts in) from the `heading`, the `from` and
/// `to` locations and the sideways `distance`; stores the vector from `from` to the end point in
/// `out` (or the zero vector when a check fails) and returns `out`.
pub fn build_first_tangent(
    e: &mut Engine,
    out: Ptr,
    heading: f32,
    from: Ptr,
    to: Ptr,
    distance: f32,
) -> Ptr {
    with_frame(e, 0x3a0, |e, f| {
        // The locations in the order they are built; every exit destroys the built ones in reverse.
        let mut locations: Vec<u32> = Vec::new();
        let matrix = f.wrapping_sub(0x130);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p(matrix)));
        e.call(MATRIX_FROM_HEADING, &args![matrix, heading]);
        let forward = f.wrapping_sub(0x7c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                p(matrix).cast(),
                p(forward).cast(),
                p(CIRCLE_AXIS_A).cast()
            )
        );
        let from_copy = f.wrapping_sub(0x284);
        typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(e, p(from_copy).cast(), from.cast())
        );
        locations.push(from_copy);
        let start = f.wrapping_sub(0x154);
        e.call(LOCATION_COPY_POSITION, &args![from_copy, start]);
        let probe = e.global::<f32>(TANGENT_PROBE_DISTANCE);
        let probe_vector = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                p(forward).cast(),
                p(f.wrapping_sub(0x290)).cast(),
                probe
            )
        )
        .addr();
        let end = f.wrapping_sub(0x148);
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, p(start).cast(), p(end).cast(), p(probe_vector).cast())
        )
        .addr();
        let hit = f.wrapping_sub(0x234);
        typed_call!(FAMILY, 0x006d_cbb0, super::location::new(e, p(hit).cast()));
        locations.push(hit);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT_OV2,
                &args![from_copy, end, hit, 0u32],
            )
            .bool()
        {
            let position = e
                .call(LOCATION_COPY_POSITION, &args![hit, f.wrapping_sub(0x29c)])
                .u32();
            copy_words(e, end, position, 3);
        }
        let ahead = f.wrapping_sub(0x1e4);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(end).cast(), p(ahead).cast(), p(start).cast())
        )
        .addr();
        let cross = e
            .call(
                POINT3_UNIT_CROSS,
                &args![ahead, f.wrapping_sub(0x2a8), TANGENT_CROSS_AXIS],
            )
            .u32();
        let side = f.wrapping_sub(0x10c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, p(cross).cast(), p(side).cast(), distance)
        );
        // The line `distance` to one side.
        let start_side = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(start).cast(),
                p(f.wrapping_sub(0x2b4)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let first_start = f.wrapping_sub(0x25c);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![first_start, start_side, from_copy],
        );
        locations.push(first_start);
        let end_side = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x2c0)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let first_end = f.wrapping_sub(0xf4);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![first_end, end_side, from_copy],
        );
        locations.push(first_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![first_start, first_end, hit, 0u32],
            )
            .bool()
        {
            pull_end_to_hit(
                e,
                [first_start, hit],
                [0x2d8, 0x2cc, 0x2e4, 0x2f0],
                f,
                ahead,
                end,
            );
        }
        // The line `distance` to the other side.
        let start_side = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(start).cast(),
                p(f.wrapping_sub(0x2fc)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let second_start = f.wrapping_sub(0x1d8);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![second_start, start_side, from_copy],
        );
        locations.push(second_start);
        let end_side = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x308)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let second_end = f.wrapping_sub(0x20c);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![second_end, end_side, from_copy],
        );
        locations.push(second_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![second_start, second_end, hit, 0u32],
            )
            .bool()
        {
            pull_end_to_hit(
                e,
                [second_start, hit],
                [0x320, 0x314, 0x32c, 0x338],
                f,
                ahead,
                end,
            );
        }
        // Pull the end point back by the side distance times 1.2.
        let along = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                p(forward).cast(),
                p(f.wrapping_sub(0x344)).cast(),
                distance
            )
        )
        .addr();
        let pull_back = e.global::<f32>(TANGENT_PULL_BACK);
        let pulled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                p(along).cast(),
                p(f.wrapping_sub(0x350)).cast(),
                pull_back
            )
        )
        .addr();
        e.call(POINT3_SUBTRACT_ASSIGN, &args![end, pulled]);
        let to_copy = f.wrapping_sub(0xa4);
        typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(e, p(to_copy).cast(), to.cast())
        );
        locations.push(to_copy);
        let target = f.wrapping_sub(0x13c);
        e.call(LOCATION_COPY_POSITION, &args![to_copy, target]);
        let target_hit = f.wrapping_sub(0x188);
        typed_call!(
            FAMILY,
            0x006d_cbb0,
            super::location::new(e, p(target_hit).cast())
        );
        locations.push(target_hit);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT_OV2,
                &args![to_copy, end, target_hit, 0u32],
            )
            .bool()
        {
            return finish_with_zero(e, &locations, out);
        }
        // The same two side lines, now around the target.
        let across = f.wrapping_sub(0x100);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(end).cast(), p(across).cast(), p(target).cast())
        )
        .addr();
        let cross = e
            .call(
                POINT3_UNIT_CROSS,
                &args![across, f.wrapping_sub(0x35c), TANGENT_CROSS_AXIS],
            )
            .u32();
        // (the game computes this second sideways vector and never uses it)
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                p(cross).cast(),
                p(f.wrapping_sub(0x160)).cast(),
                distance
            )
        );
        let target_low = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(target).cast(),
                p(f.wrapping_sub(0x368)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let low_start = f.wrapping_sub(0x1b0);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![low_start, target_low, to_copy],
        );
        locations.push(low_start);
        let end_low = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x374)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let low_end = f.wrapping_sub(0x34);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![low_end, end_low, to_copy],
        );
        locations.push(low_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![low_start, low_end, target_hit, 0u32],
            )
            .bool()
        {
            return finish_with_zero(e, &locations, out);
        }
        let target_high = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(target).cast(),
                p(f.wrapping_sub(0x380)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let high_start = f.wrapping_sub(0x5c);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![high_start, target_high, to_copy],
        );
        locations.push(high_start);
        let end_high = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x38c)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let high_end = f.wrapping_sub(0xcc);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![high_end, end_high, to_copy],
        );
        locations.push(high_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![high_start, high_end, target_hit, 0u32],
            )
            .bool()
        {
            return finish_with_zero(e, &locations, out);
        }
        // The target must not lie behind the heading.
        let to_target = f.wrapping_sub(0x6c);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(target).cast(), p(to_target).cast(), p(start).cast())
        )
        .addr();
        let length = e.call(POINT3_UNITIZE_GET_LENGTH, &args![to_target]).f32();
        let cosine = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, p(to_target), p(forward))
        );
        if (cosine as f64) < e.global::<f64>(TANGENT_MINIMUM_DOT) {
            return finish_with_zero(e, &locations, out);
        }
        if cosine < 0.0 && (length as f64) < e.global::<f64>(TANGENT_MINIMUM_LENGTH) {
            return finish_with_zero(e, &locations, out);
        }
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(end).cast(), p(out.addr()).cast(), p(start).cast())
        )
        .addr();
        destroy_locations(e, &locations);
        out
    })
}

// Typed from 006da420
/// The first tangent backwards: like [`build_first_tangent`] but the end point is 256 units back
/// from `location` against the heading, and `out` gets the vector from the end point to the
/// location's position.
pub fn first_tangent_back(
    e: &mut Engine,
    out: Ptr,
    heading: f32,
    location: Ptr,
    distance: f32,
) -> Ptr {
    with_frame(e, 0x230, |e, f| {
        let mut locations: Vec<u32> = Vec::new();
        let matrix = f.wrapping_sub(0x70);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p(matrix)));
        e.call(MATRIX_FROM_HEADING, &args![matrix, heading]);
        let forward = f.wrapping_sub(0x18);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                p(matrix).cast(),
                p(forward).cast(),
                p(CIRCLE_AXIS_A).cast()
            )
        );
        let copy = f.wrapping_sub(0x15c);
        typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(e, p(copy).cast(), location.cast())
        );
        locations.push(copy);
        let start = f.wrapping_sub(0x88);
        e.call(LOCATION_COPY_POSITION, &args![copy, start]);
        let probe = e.global::<f32>(TANGENT_PROBE_DISTANCE);
        let probe_vector = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                p(forward).cast(),
                p(f.wrapping_sub(0x168)).cast(),
                probe
            )
        )
        .addr();
        let end = f.wrapping_sub(0x7c);
        // Back along the heading.
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(start).cast(), p(end).cast(), p(probe_vector).cast())
        )
        .addr();
        let hit = f.wrapping_sub(0x10c);
        typed_call!(FAMILY, 0x006d_cbb0, super::location::new(e, p(hit).cast()));
        locations.push(hit);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT_OV2,
                &args![copy, end, hit, 0u32],
            )
            .bool()
        {
            let position = e
                .call(LOCATION_COPY_POSITION, &args![hit, f.wrapping_sub(0x174)])
                .u32();
            copy_words(e, end, position, 3);
        }
        let ahead = f.wrapping_sub(0xbc);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(end).cast(), p(ahead).cast(), p(start).cast())
        )
        .addr();
        let cross = e
            .call(
                POINT3_UNIT_CROSS,
                &args![ahead, f.wrapping_sub(0x180), TANGENT_CROSS_AXIS],
            )
            .u32();
        let side = f.wrapping_sub(0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, p(cross).cast(), p(side).cast(), distance)
        );
        let start_side = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(start).cast(),
                p(f.wrapping_sub(0x18c)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let first_start = f.wrapping_sub(0x134);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![first_start, start_side, copy],
        );
        locations.push(first_start);
        let end_side = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x198)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let first_end = f.wrapping_sub(0x40);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![first_end, end_side, copy],
        );
        locations.push(first_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![first_start, first_end, hit, 0u32],
            )
            .bool()
        {
            pull_end_to_hit(
                e,
                [first_start, hit],
                [0x1b0, 0x1a4, 0x1bc, 0x1c8],
                f,
                ahead,
                end,
            );
        }
        let start_side = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(start).cast(),
                p(f.wrapping_sub(0x1d4)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let second_start = f.wrapping_sub(0xb0);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![second_start, start_side, copy],
        );
        locations.push(second_start);
        let end_side = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                p(end).cast(),
                p(f.wrapping_sub(0x1e0)).cast(),
                p(side).cast()
            )
        )
        .addr();
        let second_end = f.wrapping_sub(0xe4);
        e.call(
            LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
            &args![second_end, end_side, copy],
        );
        locations.push(second_end);
        if !e
            .call(
                PATHING_CHECK_LINE_OF_SIGHT,
                &args![second_start, second_end, hit, 0u32],
            )
            .bool()
        {
            pull_end_to_hit(
                e,
                [second_start, hit],
                [0x1f8, 0x1ec, 0x204, 0x210],
                f,
                ahead,
                end,
            );
        }
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p(start).cast(), p(out.addr()).cast(), p(end).cast())
        )
        .addr();
        destroy_locations(e, &locations);
        out
    })
}

// Typed from 006da7c0
/// `Pathing::ProfilePathing` (Xbox PDB): a profiling routine that makes `count` random points in
/// the cell (or in a 1000 by 1000 square for an interior cell, around the origin) and runs one
/// kind of pathing over them. `mode` 0 compares the two implementations of the polygon test over
/// four consecutive points (`006b9e90` and `006ba010`) and prints a message when they differ;
/// mode 1 runs a cover search (`006d62e0`) from every point; mode 2 (whose points come from
/// `Pathing::FindPointOnNavMesh` (`006d7110`) around the position, retried until it succeeds)
/// solves a base path request from the position to every point.
///
/// Always returns 0.0 (also when the position has no navmesh info).
#[allow(clippy::cast_possible_truncation)]
pub fn profile_pathing(e: &mut Engine, cell: Ptr, position: Ptr, mode: u32, count: u32) -> f32 {
    with_frame(e, 0x300, |e, f| {
        let holder = f.wrapping_sub(0x20);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        copy_words(e, f.wrapping_sub(0x2c), ZERO_VECTOR, 3);
        let half_width = super::float_global(e, PROFILE_INTERIOR_HALF_WIDTH);
        let (min_x, min_y, max_x, max_y);
        if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
            min_x = -half_width;
            min_y = -half_width;
            max_x = half_width;
            max_y = half_width;
        } else {
            let cell_x = e.call(CELL_GET_DATA_X, &args![cell]).i32();
            min_x = cell_x.wrapping_shl(12) as f32;
            let cell_y = e.call(CELL_GET_DATA_Y, &args![cell]).i32();
            min_y = cell_y.wrapping_shl(12) as f32;
            let width = super::double_global(e, CELL_WIDTH);
            max_x = (min_x as f64 + width) as f32;
            max_y = (min_y as f64 + width) as f32;
        }
        let location = f.wrapping_sub(0x70);
        e.call(
            LOCATION_CONSTRUCT_FROM_POSITION_AND_CELL,
            &args![location, position, cell],
        );
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
        {
            e.call(LOCATION_DESTRUCT, &args![location]);
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return 0.0;
        }
        typed_call!(
            FAMILY,
            0x006d_d610,
            super::location::mesh(e, p(location).cast(), p(holder))
        );
        let points = f.wrapping_sub(0x40);
        e.call(POINT_ARRAY_CONSTRUCT, &args![points, count]);
        if mode == 2 {
            let mut index = 0u32;
            while index < count {
                let out = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, p(points).cast(), index)
                );
                let search_radius = super::float_global(e, PROFILE_POINT_SEARCH_RADIUS);
                let worldspace = typed_call!(
                    FAMILY,
                    0x0044_1110,
                    super::location::world_space(e, p(location).cast())
                );
                if !e
                    .call(
                        PATHING_FIND_POINT_ON_NAV_MESH,
                        &args![worldspace, 0u32, position, search_radius, out],
                    )
                    .bool()
                {
                    index = index.wrapping_sub(1);
                }
                index = index.wrapping_add(1);
            }
        } else {
            let mut index = 0u32;
            while index < count {
                let x = e.call(RANDOM_FLOAT, &args![min_x, max_x]).f32();
                let element = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, p(points).cast(), index)
                );
                e.mem.set_f32(element, x);
                let y = e.call(RANDOM_FLOAT, &args![min_y, max_y]).f32();
                let element = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, p(points).cast(), index)
                );
                e.mem.set_f32(element + 4, y);
                let element = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, p(points).cast(), index)
                );
                let height = e.mem.u32(position.addr() + 8);
                e.mem.set_u32(element + 8, height);
                index += 1;
            }
        }
        let mut index = 0u32;
        while index < count {
            match mode {
                0 => {
                    let planar = f.wrapping_sub(0x98);
                    let _: u32 =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p(planar)));
                    let corners = [
                        f.wrapping_sub(0x88),
                        f.wrapping_sub(0xa4),
                        f.wrapping_sub(0xac),
                        f.wrapping_sub(0x90),
                    ];
                    for (offset, corner) in corners.iter().enumerate() {
                        let which = (index + offset as u32) % count;
                        let element = typed_call!(
                            FAMILY,
                            0x006a_1440,
                            super::navmesh::entry_12(e, p(points).cast(), which)
                        );
                        let y = e.mem.f32(element + 4);
                        let element = typed_call!(
                            FAMILY,
                            0x006a_1440,
                            super::navmesh::entry_12(e, p(points).cast(), which)
                        );
                        let x = e.mem.f32(element);
                        let _: Ptr = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0045_2dc0,
                            crate::dispatch::math::point2_new(e, p(*corner), x, y)
                        );
                    }
                    let first = typed_call!(
                        FAMILY,
                        0x006b_9e90,
                        super::pov::crossing(
                            e,
                            p(corners[0]).cast(),
                            p(corners[1]).cast(),
                            p(corners[2]).cast(),
                            p(corners[3]).cast(),
                            p(planar).cast()
                        )
                    );
                    let second = typed_call!(
                        FAMILY,
                        0x006b_a010,
                        super::geometry::segments_cross(
                            e,
                            p(corners[0]).cast(),
                            p(corners[1]).cast(),
                            p(corners[2]).cast(),
                            p(corners[3]).cast()
                        )
                    );
                    if first != second {
                        e.call(DEBUG_PRINT, &args![PROFILE_MISMATCH_MESSAGE]);
                    }
                }
                1 => {
                    let request = f.wrapping_sub(0x1ac);
                    e.call(COVER_REQUEST_CONSTRUCT, &args![request]);
                    e.call(REQUEST_SET_ORIGIN, &args![request, location]);
                    let element = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, p(points).cast(), index)
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_ad40,
                        super::pathfind_misc::copy_point_to_b0(e, p(request), p(element).cast())
                    );
                    let results = f.wrapping_sub(0xbc);
                    typed_call!(
                        FAMILY,
                        0x006d_ae60,
                        super::pathfind_cover_arrays::cover_location_array_ctor(
                            e,
                            p(results).cast()
                        )
                    );
                    e.call(COVER_SEARCH_RUN, &args![request, results]);
                    typed_call!(
                        FAMILY,
                        0x006d_ae90,
                        super::pathfind_cover_arrays::cover_location_array_dtor(
                            e,
                            p(results).cast()
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_ad70,
                        super::pathfind_solvers_a::request_base_destruct(e, p(request))
                    );
                }
                2 => {
                    let worldspace = typed_call!(
                        FAMILY,
                        0x0044_1110,
                        super::location::world_space(e, p(location).cast())
                    );
                    let element = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, p(points).cast(), index)
                    );
                    let target = f.wrapping_sub(0x1d4);
                    e.call(
                        LOCATION_CONSTRUCT_FROM_POSITION_AND_WORLDSPACE,
                        &args![target, element, worldspace],
                    );
                    let request = f.wrapping_sub(0x2cc);
                    e.call(REQUEST_CONSTRUCT, &args![request]);
                    e.call(REQUEST_SET_ORIGIN, &args![request, location]);
                    typed_call!(
                        FAMILY,
                        0x006d_1bc0,
                        super::pathfind_accessors::set_embedded_location(e, p(request), p(target))
                    );
                    let solution = f.wrapping_sub(0x21c);
                    let _: Ptr = typed_call!(
                        FAMILY,
                        0x006e_7650,
                        super::search::cache_new(e, p(solution))
                    );
                    e.call(BASE_SOLVE, &args![request, solution]);
                    e.call(SOLUTION_DESTRUCT, &args![solution]);
                    e.call(REQUEST_COPY_DESTRUCT, &args![request]);
                    e.call(LOCATION_DESTRUCT, &args![target]);
                }
                _ => {}
            }
            index += 1;
        }
        typed_call!(
            scene::FAMILY,
            0x0049_f1f0,
            scene::containers::point_array_destruct(e, Ptr::new(points))
        );
        e.call(LOCATION_DESTRUCT, &args![location]);
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        0.0
    })
}

// Superseded at 006dad40 by pathfind_misc::copy_point_to_b0 (kept for its callers).
/// Copies the three `float`s at `point` into the vector at +0xB0 of the request (the cover
/// request's `profile_pathing` (`006da7c0`) use of it sets the point the cover search is about).
pub fn set_request_point(e: &mut Engine, this: Ptr, point: Ptr) {
    copy_words(e, this.addr() + 0xb0, point.addr(), 3);
}

// Superseded at 006dad70 by pathfind_solvers_a::request_base_destruct (kept for its callers).
/// The destructor that runs the request's base destructor (`006e2620`... the request copy's
/// destructor `006e2750`).
pub fn request_base_dtor(e: &mut Engine, this: Ptr) {
    e.call(REQUEST_COPY_DESTRUCT, &args![this]);
}

// Superseded at 006dadb0 by pathfind_cover_objects::avoid_node_array_assign (kept for its callers).
/// `NiPointer::operator=` for the `PathingAvoidNodeArray` slot: when `array` differs from the
/// pointer held, releases the old object (the reference counter word at +0x10 of the pointee) and
/// takes a reference on the new one. Returns `this`.
pub fn avoid_array_assign(e: &mut Engine, this: Ptr, array: u32) -> Ptr {
    let old = e.mem.u32(this.addr());
    if old != array {
        if old != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, p(old + 0x10).cast())
            );
        }
        e.mem.set_u32(this.addr(), array);
        if array != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_f6e0,
                crate::dispatch::refs::add_reference(e, p(array + 0x10).cast())
            );
        }
    }
    this
}

/// The allocator a scrap-heap array's constructor uses when none is given: the thread's scrap heap
/// (`00401020` then `00aa42e0`).
fn thread_scrap_heap(e: &mut Engine) -> u32 {
    let manager = e.call(MEMORY_MANAGER_OBJECT, &args![]).u32();
    e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32()
}

// Superseded at 006dae00 by pathfind_cover_arrays::add_entry_16 (kept for its callers).
/// `BSSimpleArray::Add` for 0x10-byte entries: reserves a slot (`006f31f0`), constructs the entry
/// (`006dbcf0`), copies the four words of `item` into it and returns its index.
pub fn door_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006f_31f0,
        super::search::array_push(e, this.cast())
    );
    let buffer = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x006d_bcf0,
        super::search::construct_16s(e, this, (index << 4).wrapping_add(buffer), 1u32)
    );
    let buffer = e.mem.u32(this.addr() + 4);
    copy_words(e, buffer.wrapping_add(index << 4), item.addr(), 4);
    index
}

// Superseded at 006dae60 by pathfind_cover_arrays::cover_location_array_ctor (kept for its callers).
/// The constructor of `BSSimpleArray<PathingCoverLocation,1024>`: stores the vtable and
/// initializes the empty array (`006dc070`). Returns `this`.
pub fn cover_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), COVER_LOCATION_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006d_c070, cover_array_init(e, this, 0u32, 0u32));
    this
}

// Superseded at 006dae90 by pathfind_cover_arrays::cover_location_array_dtor (kept for its callers).
/// The destructor of `BSSimpleArray<PathingCoverLocation,1024>`: stores the vtable and clears the
/// array with its buffer (`006dbde0` with 1). The Xbox PDB name of this address is
/// `BSSimpleArray<PathingCoverLocation,1024>::Clear`, a name the linker folded onto this body.
pub fn cover_array_clear(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), COVER_LOCATION_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_bde0,
        super::arrays::clear_54(e, this.cast(), 1u8)
    );
}

// Superseded at 006daeb0 by pathfind_cover_arrays::cover_location_array_set_reserved_size (kept for its callers).
/// The `SetReservedSize` of `BSSimpleArray<PathingCoverLocation,1024>` (same body as
/// `BSSimpleArray<Actor *,1024>::SetReservedSize`, Xbox PDB): moves the array to a buffer of
/// `capacity` entries (0x54 bytes each), after destroying the entries that no longer fit and
/// cutting the size down.
pub fn cover_array_reserve(e: &mut Engine, this: Ptr, capacity: u32) {
    let this = this.addr();
    if capacity == e.mem.u32(this + 0xc) {
        return;
    }
    let size = e.mem.u32(this + 8);
    if capacity < size {
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_bee0,
            super::arrays::destruct_bde0(
                e,
                p(this),
                capacity.wrapping_mul(0x54).wrapping_add(buffer),
                size - capacity
            )
        );
        e.mem.set_u32(this + 8, capacity);
    }
    let size = e.mem.u32(this + 8);
    typed_call!(
        FAMILY,
        0x006d_bfc0,
        super::arrays::grow_bfc0(e, p(this).cast(), capacity, size)
    );
    e.mem.set_u32(this + 0xc, capacity);
}

// Typed from 006daf20
/// The insertion method of `BSSimpleArray<PathingCoverLocation,1024>`: puts a copy of `item` at
/// `index`, shifting the later entries up by one. At the end of the array it appends (`006dbd90`).
/// When the array is full it moves to a bigger buffer (the capacity from `009a3910`, allocated
/// through virtual slot 4) while doing so.
pub fn cover_array_insert(e: &mut Engine, this: Ptr, index: u32, item: Ptr) {
    let this = this.addr();
    if index == e.mem.u32(this + 8) {
        typed_call!(
            FAMILY,
            0x006d_bd90,
            super::pathfind_solvers_b::cover_location_array_add(e, p(this), item)
        );
        return;
    }
    if e.call(ARRAY_IS_FULL, &args![this]).bool() {
        let new_capacity = e.call(ARRAY_GROWN_CAPACITY, &args![this]).u32();
        let new_buffer = e.vcall(this, 4, &args![new_capacity]).u32();
        let old_buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_bf20,
            super::arrays::move_bf20(e, p(this), new_buffer, old_buffer, index)
        );
        let slot = index.wrapping_mul(0x54).wrapping_add(new_buffer);
        typed_call!(
            FAMILY,
            0x006d_be40,
            super::arrays::construct_bde0(e, p(this), slot, 1u32)
        );
        let size = e.mem.u32(this + 8);
        let old_buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_bf20,
            super::arrays::move_bf20(
                e,
                p(this),
                index
                    .wrapping_mul(0x54)
                    .wrapping_add(new_buffer)
                    .wrapping_add(0x54),
                index.wrapping_mul(0x54).wrapping_add(old_buffer),
                size - index
            )
        );
        typed_call!(
            FAMILY,
            0x006a_8500,
            super::search::free_data(e, p(this).cast())
        );
        e.mem.set_u32(this + 4, new_buffer);
        e.mem.set_u32(this + 0xc, new_capacity);
    } else {
        let size = e.mem.u32(this + 8);
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_bf20,
            super::arrays::move_bf20(
                e,
                p(this),
                index
                    .wrapping_mul(0x54)
                    .wrapping_add(buffer)
                    .wrapping_add(0x54),
                index.wrapping_mul(0x54).wrapping_add(buffer),
                size - index
            )
        );
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_be40,
            super::arrays::construct_bde0(
                e,
                p(this),
                index.wrapping_mul(0x54).wrapping_add(buffer),
                1u32
            )
        );
    }
    let size = e.mem.u32(this + 8);
    e.mem.set_u32(this + 8, size + 1);
    let buffer = e.mem.u32(this + 4);
    e.call(
        COVER_LOCATION_ASSIGN,
        &args![index.wrapping_mul(0x54).wrapping_add(buffer), item],
    );
}

// Superseded at 006db060 by pathfind_cover_arrays::cover_location_array_allocate (kept for its callers).
/// `BSSimpleArray<PathingCoverLocation,1024>::_Allocate` (Xbox PDB): the memory for `count`
/// entries of 0x54 bytes.
pub fn cover_array_allocate(e: &mut Engine, _this: Ptr, count: u32) -> Ptr {
    e.call(MEMORY_ALLOCATE, &args![count.wrapping_mul(0x54)])
        .ptr()
}

// Superseded at 006db0b0 by pathfind_cover_arrays::cover_location_array_reallocate (kept for its callers).
/// `BSSimpleArray<PathingCoverLocation,1024>::_Reallocate` (Xbox PDB): the resize of `block` to
/// `count` entries of 0x54 bytes (`0042f5d0`).
pub fn cover_array_reallocate(e: &mut Engine, _this: Ptr, block: Ptr, count: u32) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(e, block.addr(), count.wrapping_mul(0x54))
    )
}

// Superseded at 006db0d0 by pathfind_cover_arrays::path_array_set_reserved_size (kept for its callers).
/// `SetReservedSize` of the array of 0x14-byte entries (the path array): like
/// `cover_array_reserve` (`006daeb0`), with `0072ba80` destroying the cut entries and `009a3c50`
/// moving to the new buffer.
pub fn path_array_reserve(e: &mut Engine, this: Ptr, capacity: u32) {
    let this = this.addr();
    if capacity == e.mem.u32(this + 0xc) {
        return;
    }
    let size = e.mem.u32(this + 8);
    if capacity < size {
        let buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_DESTROY_RANGE,
            &args![
                this,
                capacity.wrapping_mul(0x14).wrapping_add(buffer),
                size - capacity
            ],
        );
        e.mem.set_u32(this + 8, capacity);
    }
    let size = e.mem.u32(this + 8);
    e.call(PATH_ELEMENTS_REALLOCATE, &args![this, capacity, size]);
    e.mem.set_u32(this + 0xc, capacity);
}

// Typed from 006db140
/// Removes `count` entries (0x14 bytes each) from `index` on from the path array. Removing at
/// least as many as there are empties the array (`008454f0`, freeing the buffer when `shrink` is
/// set). With `shrink` and an array that has become nearly empty (`006f3170`) the remaining
/// entries move to a smaller buffer (`00869600` gives its capacity); otherwise they move down in
/// place. The size drops by `count`.
///
/// The shrinking branch moves `size - count` entries from behind the removed range, which is the
/// count the game computes (it is more than remain when `index` is not 0).
pub fn path_array_remove(e: &mut Engine, this: Ptr, index: u32, count: u32, shrink: bool) {
    let this = this.addr();
    let size = e.mem.u32(this + 8);
    if count >= size {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, p(this), u8::from(shrink))
        );
        return;
    }
    if shrink
        && typed_call!(
            FAMILY,
            0x006f_3170,
            super::search::smoother_array_should_shrink(e, p(this).cast())
        )
    {
        let new_capacity = e.call(ARRAY_SHRUNK_CAPACITY, &args![this]).u32();
        let new_buffer = e.vcall(this, 4, &args![new_capacity]).u32();
        let old_buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_COPY,
            &args![this, new_buffer, old_buffer, index],
        );
        let buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_DESTROY_RANGE,
            &args![this, index.wrapping_mul(0x14).wrapping_add(buffer), count],
        );
        let size = e.mem.u32(this + 8);
        let buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_COPY,
            &args![
                this,
                index.wrapping_mul(0x14).wrapping_add(new_buffer),
                buffer
                    .wrapping_add(index.wrapping_mul(0x14))
                    .wrapping_add(count.wrapping_mul(0x14)),
                size - count
            ],
        );
        typed_call!(
            FAMILY,
            0x006a_8500,
            super::search::free_data(e, p(this).cast())
        );
        e.mem.set_u32(this + 4, new_buffer);
        e.mem.set_u32(this + 0xc, new_capacity);
    } else {
        let buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_DESTROY_RANGE,
            &args![this, index.wrapping_mul(0x14).wrapping_add(buffer), count],
        );
        let size = e.mem.u32(this + 8);
        let buffer = e.mem.u32(this + 4);
        e.call(
            PATH_ELEMENTS_COPY,
            &args![
                this,
                index.wrapping_mul(0x14).wrapping_add(buffer),
                buffer
                    .wrapping_add(index.wrapping_mul(0x14))
                    .wrapping_add(count.wrapping_mul(0x14)),
                size - index - count
            ],
        );
    }
    let size = e.mem.u32(this + 8);
    e.mem.set_u32(this + 8, size - count);
}

// Superseded at 006db290 by pathfind_solvers_b::scrap_array_ctor (kept for its callers).
/// The constructor of the scrap-heap array: the base constructor (`006dc100`), the vtable, the
/// allocator (`allocator`, else the thread's scrap heap) at +0x10, and the array initialization
/// with `capacity` and `size`. Returns `this`.
pub fn node_array_c_new(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    let _: Ptr<SimpleArray> = typed_call!(
        FAMILY,
        0x006d_c100,
        super::arrays::node_array_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let allocator = if allocator != 0 {
        allocator
    } else {
        thread_scrap_heap(e)
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), capacity, size)
    );
    this
}

// Superseded at 006db350 by pathfind_solvers_a::scrap_array_destruct (kept for its callers).
/// The destructor of the scrap-heap array: the vtable, the clearing of the array with its buffer
/// (`008454f0` with 1) and the base destructor (`006db330`).
pub fn node_array_c_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1u8)
    );
    e.call(SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
}

// Superseded at 006db3b0 by pathfind_cover_arrays::candidate_array_ctor (kept for its callers).
/// The constructor of the candidate array: the vtable and the base initialization (`006dc1d0`
/// with 0, 0). Returns `this`.
pub fn candidate_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), CANDIDATE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_c1d0,
        super::arrays::init_dc1d0(e, this.cast(), 0u32, 0u32)
    );
    this
}

// Superseded at 006db3e0 by pathfind_cover_arrays::candidate_array_dtor (kept for its callers).
/// The destructor of the candidate array (`BSSimpleArray<
/// FastNavMeshEdgeLocationProxy_1024>` by the name of `006dbb10`): the vtable, then the clearing
/// of the array with its buffer (`008454f0` with 1).
pub fn candidate_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CANDIDATE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1u8)
    );
}

// Superseded at 006db400 by pathfind_solvers_b::candidate_array_add (kept for its callers).
/// Appends a copy of `item` to the candidate array (entries of 0x20 bytes): reserves a slot
/// (`006b4060`), constructs the entry (`006dc130`), assigns `item` to it (`006dbb40`) and returns
/// the entry's index.
pub fn candidate_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006b_4060,
        super::search::next_slot(e, this.cast())
    );
    let buffer = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x006d_c130,
        super::arrays::construct_dc130(
            e,
            this,
            p(index.wrapping_mul(0x20).wrapping_add(buffer)),
            1u32
        )
    );
    let buffer = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x006d_bb40,
        super::pathfind_array_deleters::candidate_entry_assign(
            e,
            p(index.wrapping_mul(0x20).wrapping_add(buffer)),
            item
        )
    );
    index
}

// Superseded at 006db450 by pathfind_solvers_a::path_point_array_add (kept for its callers).
/// Appends a copy of `item` to the array of 0x18-byte path points: reserves a slot (`006dc260`),
/// constructs the entry (`006d05e0`), assigns `item` to it (`006cf900`) and returns the entry's
/// index.
pub fn path_point_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006d_c260,
        super::arrays::add_slot_dc260(e, this.cast())
    );
    let buffer = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x006d_05e0,
        super::arrays::construct_05e0(e, this, index.wrapping_mul(0x18).wrapping_add(buffer), 1u32)
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        PATH_POINT_ASSIGN,
        &args![index.wrapping_mul(0x18).wrapping_add(buffer), item],
    );
    index
}

// Superseded at 006db4a0 by pathfind_cover_arrays::tri_fan_array_ctor (kept for its callers).
/// The constructor of the array of 0xC-byte entries (`BSSimpleArray<NavmeshTriFan_1024>` by the
/// name of `006dbb80`): the vtable and the base initialization (`0069ba70` with 0, 0). Returns
/// `this`.
pub fn tri_fan_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), TRI_FAN_ARRAY_VTABLE);
    e.call(TRI_FAN_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Superseded at 006db4d0 by pathfind_array_deleters::tri_fan_array_dtor (kept for its callers).
/// The destructor of the array of 0xC-byte entries: the vtable, then the clearing of the array
/// with its buffer (`008454f0` with 1).
pub fn tri_fan_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_FAN_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1u8)
    );
}

// Superseded at 006db540 by pathfind_solvers_c::float_array_insert (kept for its callers).
/// Inserts the float at `item` into the float array at `index`. At the end of the array it is
/// appended (`006dc320`). Otherwise, when the array is full (`00438b90`) the entries move to a
/// buffer of the grown capacity (`009a3910`, allocated through virtual slot 4): the ones before
/// `index`, then the ones from `index` on, one place up; the old buffer is freed (`006a8500`).
/// When it is not full the entries from `index` on move up one place in place. The size grows by
/// one and the value is stored.
pub fn key_array_insert(e: &mut Engine, this: Ptr, index: u32, item: Ptr) {
    let this = this.addr();
    if index == e.mem.u32(this + 8) {
        typed_call!(
            FAMILY,
            0x006d_c320,
            super::arrays::push_float(e, p(this).cast(), item)
        );
        return;
    }
    if e.call(ARRAY_IS_FULL, &args![this]).bool() {
        let capacity = e.call(ARRAY_GROWN_CAPACITY, &args![this]).u32();
        let new_buffer = e.vcall(this, 4, &args![capacity]).u32();
        let old_buffer = e.mem.u32(this + 4);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(e, this, new_buffer, old_buffer, index)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0072_6bf0,
            crate::interface::small_units::fn_00726bf0(
                e,
                p(this),
                new_buffer.wrapping_add(index.wrapping_mul(4)),
                1u32
            )
        );
        let size = e.mem.u32(this + 8);
        let old_buffer = e.mem.u32(this + 4);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                this,
                new_buffer
                    .wrapping_add(index.wrapping_mul(4))
                    .wrapping_add(4),
                old_buffer.wrapping_add(index.wrapping_mul(4)),
                size.wrapping_sub(index)
            )
        );
        typed_call!(
            FAMILY,
            0x006a_8500,
            super::search::free_data(e, p(this).cast())
        );
        e.mem.set_u32(this + 4, new_buffer);
        e.mem.set_u32(this + 0xc, capacity);
    } else {
        let size = e.mem.u32(this + 8);
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                this,
                buffer.wrapping_add(index.wrapping_mul(4)).wrapping_add(4),
                buffer.wrapping_add(index.wrapping_mul(4)),
                size.wrapping_sub(index)
            )
        );
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            crate::interface::FAMILY,
            0x0072_6bf0,
            crate::interface::small_units::fn_00726bf0(
                e,
                p(this),
                buffer.wrapping_add(index.wrapping_mul(4)),
                1u32
            )
        );
    }
    let size = e.mem.u32(this + 8);
    e.mem.set_u32(this + 8, size.wrapping_add(1));
    let buffer = e.mem.u32(this + 4);
    // The game moves the float through the x87 stack; the bits are copied.
    let value = e.mem.u32(item.addr());
    e.mem
        .set_u32(buffer.wrapping_add(index.wrapping_mul(4)), value);
}

// Superseded at 006db7a0 by pathfind_solvers_b::float_scrap_array_ctor (kept for its callers).
/// The constructor of the float scrap-heap array: the base constructor (`0042f800`), the vtable,
/// the allocator (`allocator`, else the thread's scrap heap) at +0x10, and the array
/// initialization (`0042fcb0`) with `capacity` and `size`. Returns `this`.
pub fn float_scrap_array_new(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    let _: u32 = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f800,
        crate::extra_data::arrays::navmesh_array_new(e, this.addr())
    );
    e.mem.set_u32(this.addr(), FLOAT_SCRAP_ARRAY_VTABLE);
    let allocator = if allocator != 0 {
        allocator
    } else {
        thread_scrap_heap(e)
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fcb0,
        crate::extra_data::arrays::navmesh_array_init(e, this.addr(), capacity, size)
    );
    this
}

// Superseded at 006db890 by pathfind_solvers_b::crossed_triangle_scrap_array_ctor (kept for its callers).
/// The constructor of the crossed-triangle scrap-heap array: like `float_scrap_array_new`
/// (`006db7a0`) with the base constructor `006dc370`, its own vtable and the initialization
/// `006dc440`. Returns `this`.
pub fn crossed_triangle_scrap_array_new(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    let _: Ptr<SimpleArray> = typed_call!(
        FAMILY,
        0x006d_c370,
        super::arrays::crossed_triangle_array_new(e, this.cast())
    );
    e.mem
        .set_u32(this.addr(), CROSSED_TRIANGLE_SCRAP_ARRAY_VTABLE);
    let allocator = if allocator != 0 {
        allocator
    } else {
        thread_scrap_heap(e)
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    typed_call!(
        FAMILY,
        0x006d_c440,
        super::arrays::init_dc440(e, this.cast(), capacity, size)
    );
    this
}

// Superseded at 006db950 by pathfind_array_deleters::crossed_triangle_scrap_array_dtor (kept for its callers).
/// The destructor of the crossed-triangle scrap-heap array: the vtable, the clearing of the array
/// with its buffer (`008454f0` with 1) and the base destructor (`006db930`).
pub fn crossed_triangle_scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr(), CROSSED_TRIANGLE_SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1u8)
    );
    e.call(CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
}

// Superseded at 006db9e0 by pathfind_array_deleters::tri_handle_array_ctor (kept for its callers).
/// The constructor of the triangle handle array (`BSSimpleArray<NavMeshTriHandle_1024>` by the
/// name of `006dbcc0`): the vtable and the array initialization (`006dc440` with 0, 0). Returns
/// `this`.
pub fn tri_handle_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), TRI_HANDLE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_c440,
        super::arrays::init_dc440(e, this.cast(), 0u32, 0u32)
    );
    this
}

// Superseded at 006dba10 by pathfind_array_deleters::tri_handle_array_dtor (kept for its callers).
/// The destructor of the triangle handle array: the vtable, then the clearing of the array with
/// its buffer (`008454f0` with 1).
pub fn tri_handle_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_HANDLE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1u8)
    );
}

// Superseded at 006dba80 by pathfind_array_deleters::pathing_cover_location_array_delete (kept for its callers).
/// `BSSimpleArray<PathingCoverLocation_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006dae90` and, when bit 0 of `flags` is set, frees the object (`00401030`).
/// Returns `this`.
pub fn cover_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_ae90,
        super::pathfind_cover_arrays::cover_location_array_dtor(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbab0 by pathfind_array_deleters::pathing_node_array_delete (kept for its callers).
/// `BSSimpleArray<PathingNode_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db330` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn node_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbae0 by pathfind_array_deleters::pathing_node_scrap_array_delete (kept for its callers).
/// `BSScrapArray<PathingNode_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db350` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn node_scrap_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_b350,
        super::pathfind_solvers_a::scrap_array_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbb10 by pathfind_array_deleters::fast_navmesh_edge_proxy_array_delete (kept for its callers).
/// `BSSimpleArray<FastNavMeshEdgeLocationProxy_1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// runs the destructor `006db3e0` and, when bit 0 of `flags` is set, frees the object. Returns
/// `this`.
pub fn candidate_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_b3e0,
        super::pathfind_cover_arrays::candidate_array_dtor(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbb40 by pathfind_array_deleters::candidate_entry_assign (kept for its callers).
/// Assignment of the 0x20-byte candidate entry: the base copy (`006cf900`, a path point) and the
/// words at +0x18 and +0x1C. Returns `this`.
pub fn candidate_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(PATH_POINT_ASSIGN, &args![this, other]);
    // The game moves both words through the x87 stack; the bits are copied.
    let first = e.mem.u32(other.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x18, first);
    let second = e.mem.u32(other.addr() + 0x1c);
    e.mem.set_u32(this.addr() + 0x1c, second);
    this
}

// Superseded at 006dbb80 by pathfind_array_entries::tri_fan_array_scalar_deleting_dtor (kept for its callers).
/// `BSSimpleArray<NavmeshTriFan_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db4d0` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn tri_fan_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_b4d0,
        super::pathfind_array_deleters::tri_fan_array_dtor(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbbb0 by pathfind_array_entries::assign_tri_fan (kept for its callers).
/// Assignment of the 0xC-byte triangle fan entry: the navmesh and triangle copy (`0069a690`, a
/// triangle reference) and the three bytes at +8. Returns `this`.
pub fn tri_fan_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let _: Ptr<super::layout::MeshEdge> = typed_call!(
        FAMILY,
        0x0069_a690,
        super::pov::triangle_ref_copy(e, this.cast(), other.cast())
    );
    for i in 0..3 {
        let byte = e.mem.u8(other.addr() + 8 + i);
        e.mem.set_u8(this.addr() + 8 + i, byte);
    }
    this
}

// Superseded at 006dbc00 by pathfind_array_entries::float_simple_array_scalar_deleting_dtor (kept for its callers).
/// `BSSimpleArray<float_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `006db720` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn float_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(FLOAT_SIMPLE_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbc30 by pathfind_array_entries::float_scrap_array_scalar_deleting_dtor (kept for its callers).
/// `BSScrapArray<float_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `006db740` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn float_scrap_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(KEY_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbc60 by pathfind_array_entries::crossed_triangle_array_scalar_deleting_dtor (kept for its callers).
/// `BSSimpleArray<CrossedTriangle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db930` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn crossed_triangle_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbc90 by pathfind_array_entries::crossed_triangle_scrap_array_scalar_deleting_dtor (kept for its callers).
/// `BSScrapArray<CrossedTriangle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db950` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn crossed_triangle_scrap_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_b950,
        super::pathfind_array_deleters::crossed_triangle_scrap_array_dtor(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbcc0 by pathfind_array_deleters::navmesh_tri_handle_array_delete (kept for its callers).
/// `BSSimpleArray<NavMeshTriHandle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006dba10` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn tri_handle_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_ba10,
        super::pathfind_array_deleters::tri_handle_array_dtor(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006dbd90 by pathfind_solvers_b::cover_location_array_add (kept for its callers).
/// Appends a copy of `item` to the cover location array (entries of 0x54 bytes): reserves a slot
/// (`006dc500`), constructs the entry (`006dbe40`), assigns `item` to it (`006e4430`) and returns
/// the entry's index.
pub fn cover_locations_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006d_c500,
        super::arrays::add_slot_dc500(e, this.cast())
    );
    let buffer = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x006d_be40,
        super::arrays::construct_bde0(
            e,
            p(this.addr()),
            index.wrapping_mul(0x54).wrapping_add(buffer),
            1u32
        )
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        COVER_LOCATION_ASSIGN,
        &args![index.wrapping_mul(0x54).wrapping_add(buffer), item],
    );
    index
}

// Typed from 006dc070
/// The initialization of the cover location array: empty buffer, size and capacity; the capacity
/// is at least `size`. A buffer is allocated through virtual slot 4 when the capacity is not 0,
/// and `size` entries are constructed in it (`006dbe40`).
pub fn cover_array_init(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    let this = this.addr();
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    let capacity = capacity.max(size);
    if capacity != 0 {
        let buffer = e.vcall(this, 4, &args![capacity]).u32();
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 0xc, capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(this + 4);
        typed_call!(
            FAMILY,
            0x006d_be40,
            super::arrays::construct_bde0(e, p(this), buffer, size)
        );
        e.mem.set_u32(this + 8, size);
    }
}

// Callees and data.
// Typed from 006d1600
/// A random angle: [`random_angle_on`] on the global random generator.
pub fn random_angle(e: &mut Engine) -> f32 {
    let random = e.call(RANDOM_OBJECT, &args![]).u32();
    typed_call!(FAMILY, 0x006d_1620, random_angle_on(e, p(random)))
}

// Typed from 006d1620
/// A random angle in `[-pi, pi)`: a random unsigned number (`FILD`, exact) times the scale at
/// `0101e5a0` (`FMUL`), minus `pi` (`0101ff40`, `FSUB`), stored as a `float`. Both doubles hold
/// float values (`(float)2pi / 2^32`, `(float)pi`). On the 53-bit threads each step is the f64
/// operation; on main (24 bits) each step rounds to 24 bits from its exact result, and a 32-bit
/// integer times a double is not exact in an f64, so the two steps go through the x87 model's
/// exact rounding there.
pub fn random_angle_on(e: &mut Engine, this: Ptr) -> f32 {
    let random = f64::from(e.call(RANDOM_UNSIGNED, &args![this]).u32());
    let scale = e.global::<f64>(RANDOM_ANGLE_SCALE);
    let pi = e.global::<f64>(PI_AS_FLOAT);
    if float_precision() {
        to_float(x87_sub(x87_mul(random, scale), pi))
    } else {
        to_float(random * scale - pi)
    }
}
