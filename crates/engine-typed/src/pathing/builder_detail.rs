//! The `PathBuilder`'s detail helpers: the direct line (`006cd1f0`), the two line-of-sight
//! filter constructors (`006cd5a0`, `006cd650`), the navmesh search run (`006cd670`) with its
//! word setter (`006cd880`), the smoother dispatch (`006cd8a0`), the closest point on a navmesh
//! triangle (`006cdb40`, whose location arrives by value), and the segment entry and exit
//! locations (`006cde50`, `006ce2d0`).

use super::builder_build::{
    array_size, copy_point, location_point, node_location, request, scrap_heap, solution,
    with_frame, word_element, Frame,
};
use super::layout::{MeshEdge, SimpleArray};
use super::pathbuilder::PathBuilder;
use super::FAMILY;
use crate::game_update;
use engine_core::abi::{Ret, RetVal};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// Callees.
const INFO_HANDLE_ARRAY_ADD: u32 = 0x006d_ba30;
const INFO_HANDLE_ARRAY_CONSTRUCT: u32 = 0x006c_fa00;
const INFO_HANDLE_ARRAY_DESTRUCT: u32 = 0x006c_fac0;
const LARGE_RADIUS: u32 = 0x0106_c948;
const PATHING_LOCATION_SIZE: u32 = 0x28;
const PATH_SMOOTHER_CONSTRUCT: u32 = 0x006e_d100;
const PATH_SMOOTHER_RUN: u32 = 0x006e_d530;
const POINT: u32 = 0x011f_426c;
const POV_SEARCH_DESTRUCT: u32 = 0x0069_e200;
const POV_SEARCH_RUN: u32 = 0x0069_f010;
const POV_SMOOTHER_DESTRUCT: u32 = 0x006a_d690;
const POV_SMOOTHER_RUN: u32 = 0x006a_d770;
const REQUEST_TARGET_RADIUS: u32 = 0x009b_0bd0;
const SETTING_POV_SEARCH: u32 = 0x011d_7444;
const SETTING_SMOOTHER: u32 = 0x011d_7434;
const REQUEST_ORIGIN: u32 = 0x0048_d150;
const LOCATION_RESOLVE: u32 = 0x006d_e250;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
const LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION: u32 = 0x006d_d0d0;
const LOCATION_GET_BEST_NAVMESH_INFO: u32 = 0x006d_d540;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINT3_ADD: u32 = 0x0043_9e90;
const LOCATION_GET_NAVMESH_INFOS: u32 = 0x006d_d5c0;
const POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
const POINT3_UNIT_CROSS: u32 = 0x0053_d1a0;
const WORD_ELEMENT: u32 = 0x0087_7a30;
const NAVMESH_FIND_EDGE: u32 = 0x0069_7010;
const NAVMESH_FIND_PORTAL_TRIANGLES: u32 = 0x0069_7590;
const NAVMESH_CELL: u32 = 0x0059_bb30;
const PORTAL_ARRAY_CONSTRUCT: u32 = 0x006c_fb20;
const PORTAL_ARRAY_DESTRUCT: u32 = 0x006c_fbc0;
const INFO_LIST_CONSTRUCT: u32 = 0x005e_0510;
const INFO_LIST_DESTRUCT: u32 = 0x005e_0540;
const NAVMESH_SEARCH_RUN: u32 = 0x006a_6b70;
const NAVMESH_SEARCH_DESTRUCT: u32 = 0x006a_6b00;
const CHECK_LINE_OF_SIGHT: u32 = 0x006d_7350;
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SETTING_RADIUS: u32 = 0x011d_6ef0;
const NAV_HOLDER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_HOLDER_RELEASE: u32 = 0x0042_fa40;

/// The point the game passes with every node it appends (`0069f920`); `00568fa0` also returns
/// it when a door has no linked position.
/// Up axis (`NiPoint3`) for the cross product in `direct_line`.
const AXIS: u32 = 0x011a_9484;
/// The `TES` pointer (`ECX` of `0045cbc0`).
const TES_POINTER: u32 = 0x011d_ea10;
/// `double`: lowest and highest height difference accepted for a ray-cast edge point.
const HEIGHT_HIGH: u32 = 0x0104_ed58;
/// `double`: added to the ground height before comparing a point with it.
const GROUND_OFFSET: u32 = 0x0104_f2f0;
/// `double`: actor radius above which large-creature rules apply.
/// `float`: the weight of the triangle centre when a point is pulled into a triangle.
const CENTER_WEIGHT: u32 = 0x0101_e2bc;
/// `float`: the weight of the two edge vertices in `entry_location` and `exit_location`.
const EDGE_WEIGHT: u32 = 0x0104_e2b8;
/// `float`: the starting "best distance" of the triangle searches.
const START_DISTANCE: u32 = 0x0101_6970;
/// `float`: the reach used for a door node instead of the target radius.
const DOOR_REACH: u32 = 0x0101_e33c;
/// Offset of `CheckLineOfSightFilterWater::bIsLargeCreature`.
const FILTER_LARGE_CREATURE: u32 = 0x04;
/// Vtable of `CheckLineOfSightFilterWater` (RTTI), slot 0 `006cd5c0`.
const CHECK_LINE_OF_SIGHT_FILTER_WATER_VTABLE: u32 = 0x0106_c93c;
/// Vtable of `Pathing::CheckLineOfSightFilter` (RTTI), slot 0 the pure-call stub.
const CHECK_LINE_OF_SIGHT_FILTER_VTABLE: u32 = 0x0106_c944;
/// The word `set_search_word` sets in the navmesh search it is given.
const SEARCH_WORD_2084: u32 = 0x2084;
/// Size of a `PathingLocation`.
/// The `NavMeshEdgeLocation`'s triangle offset (+4).
/// The info's point offset (+0x10).
const INFO_POINT: u32 = 0x10;
/// The `FastNavMeshTriHandle`'s triangle offset (+4).
const HANDLE_TRIANGLE: u32 = 0x4;
/// The solution's `VirtualPathingNodes` count getter.
/// The builder's `DetailedPathInfos` offset (+0x14).
const DETAILED_INFOS: u32 = 0x14;

/// A `float` constant as `FLD`/`FSTP` pushes it.
fn float_constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

/// `00408d60` on a bool setting, then the byte at the returned address.
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    let value = e.call(SETTING_BOOL_ADDRESS, &args![setting]).u32();
    e.mem.u8(value) != 0
}

/// The `fTargetRadius` or door reach comparison: `reach * reach > |offset.xy|^2` and
/// `|offset.z| <` the high height limit.
pub fn within_reach(e: &mut Engine, reach: f32, offset: u32) -> bool {
    let planar = f64::from(typed_call!(
        FAMILY,
        0x0059_5c80,
        super::point::length_xy_squared(e, Ptr::new(offset))
    ));
    let inside = f64::from(reach) * f64::from(reach) > planar;
    if !inside {
        return false;
    }
    let height = x87_quiet_bits(e.mem.u32(offset + 8));
    let absolute = f64::from(typed_call!(
        FAMILY,
        0x0040_8840,
        super::point::abs(e, f32::from_bits(height))
    ));
    absolute < e.global::<f64>(HEIGHT_HIGH)
}

/// The reach the goal test uses for the node `node`: the door reach for a door node
/// (`006ca0c0`), the request's target radius otherwise.
pub fn node_reach(e: &mut Engine, request: u32, node: u32) -> f32 {
    if typed_call!(
        FAMILY,
        0x006c_a0c0,
        super::builder_nodes::virtual_node_is_door(e, node)
    ) {
        f32::from_bits(float_constant_bits(e, DOOR_REACH))
    } else {
        e.call(REQUEST_TARGET_RADIUS, &args![request]).f32()
    }
}

/// Whether the point of `location` is below the ground height (`TES`, `0045cbc0`) of its cell
/// plus the ground offset.
fn below_ground(e: &mut Engine, location: u32, point_out: u32, height_out: u32) -> bool {
    let cell = typed_call!(
        FAMILY,
        0x006d_d4f0,
        super::location::cell(e, Ptr::new(location))
    );
    let point = location_point(e, location, point_out);
    let tes = e.global::<u32>(TES_POINTER);
    let ground = f64::from(typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(e, Ptr::new(tes), Ptr::new(point), Ptr::new(cell))
    )) + e.global::<f64>(GROUND_OFFSET);
    let point = location_point(e, location, height_out);
    f64::from(e.mem.f32(point + 8)) < ground
}

// Typed from 006cd1f0
/// The direct line of `build_navmesh_part`: false when the line of sight from `start` to
/// `goal` (water filter, `bIsLargeCreature` = radius setting `011d6ef0` below the actor
/// radius) is blocked. When either end is below the ground height, the start is appended as a
/// current node; otherwise both lines offset sideways by the actor radius (unit cross product
/// with the up axis) must be clear too.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn direct_line(e: &mut Engine, this: Ptr<PathBuilder>, start: u32, goal: u32) -> bool {
    with_frame(e, 0x1a8, |e, f| {
        let filter = f.at(-0x14);
        typed_call!(FAMILY, 0x006c_d5a0, water_filter_new(e, filter));
        let req = request(e, this);
        let radius = typed_call!(
            FAMILY,
            0x0069_ef80,
            super::search::request_radius(e, Ptr::new(req))
        );
        let setting = e.call(SETTING_FLOAT_ADDRESS, &args![SETTING_RADIUS]).u32();
        let large = f64::from(e.mem.f32(setting)) < radius;
        e.mem
            .set_u8(filter + FILTER_LARGE_CREATURE, u8::from(large));
        if !e
            .call(CHECK_LINE_OF_SIGHT, &args![start, goal, 0, filter])
            .bool()
        {
            return false;
        }
        let sol = solution(e, this);
        if below_ground(e, start, f.at(-0xd8), f.at(-0xe4))
            || below_ground(e, goal, f.at(-0xf0), f.at(-0xfc))
        {
            typed_call!(
                FAMILY,
                0x0069_f920,
                super::pov_search_misc::append_node(e, Ptr::new(sol), start, POINT)
            );
            return true;
        }
        let start_point = location_point(e, start, f.at(-0x114));
        let goal_point = location_point(e, goal, f.at(-0x108));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(goal_point),
                Ptr::new(f.at(-0x7c)),
                Ptr::new(start_point)
            )
        );
        let radius = typed_call!(
            FAMILY,
            0x0069_ef80,
            super::search::request_radius(e, Ptr::new(req))
        ) as f32;
        let cross = e
            .call(POINT3_UNIT_CROSS, &[f.at(-0x7c), f.at(-0x120), AXIS])
            .u32();
        e.call(POINT3_TIMES_SCALAR, &[cross, f.at(-0x48), radius.to_bits()]);
        let side = f.at(-0x48);
        let sides = [
            (
                POINT3_SUBTRACT,
                f.at(-0xcc),
                f.at(-0x3c),
                [-0x12c, -0x138, -0x144, -0x150],
            ),
            (
                POINT3_ADD,
                f.at(-0x70),
                f.at(-0xa4),
                [-0x160, -0x16c, -0x178, -0x184],
            ),
        ];
        let mut built: Vec<u32> = Vec::new();
        for (operation, start_side, goal_side, slots) in sides {
            let point = location_point(e, start, f.at(slots[0]));
            let shifted = e.call(operation, &[point, f.at(slots[1]), side]).u32();
            e.call(
                LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
                &[start_side, shifted, start],
            );
            built.push(start_side);
            let point = location_point(e, goal, f.at(slots[2]));
            let shifted = e.call(operation, &[point, f.at(slots[3]), side]).u32();
            e.call(
                LOCATION_CONSTRUCT_FROM_POINT_AND_LOCATION,
                &[goal_side, shifted, goal],
            );
            built.push(goal_side);
            if !e
                .call(CHECK_LINE_OF_SIGHT, &args![start_side, goal_side, 0, 0])
                .bool()
            {
                for location in built.iter().rev() {
                    e.call(LOCATION_DESTRUCT, &args![*location]);
                }
                return false;
            }
        }
        typed_call!(
            FAMILY,
            0x0069_f920,
            super::pov_search_misc::append_node(e, Ptr::new(sol), start, POINT)
        );
        for location in built.iter().rev() {
            e.call(LOCATION_DESTRUCT, &args![*location]);
        }
        true
    })
}

// Typed from 006cd5a0
/// The `CheckLineOfSightFilterWater` constructor (vtable `0106c93c`, RTTI): the base
/// constructor (`006cd650`), then its own vtable; returns `this`. `bIsLargeCreature` is left
/// as it is.
pub fn water_filter_new(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x006c_d650, los_filter_new(e, this));
    e.mem.set_u32(this, CHECK_LINE_OF_SIGHT_FILTER_WATER_VTABLE);
    this
}

// Typed from 006cd650
/// The `Pathing::CheckLineOfSightFilter` constructor (vtable `0106c944`, RTTI): stores the
/// vtable; returns `this`.
pub fn los_filter_new(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, CHECK_LINE_OF_SIGHT_FILTER_VTABLE);
    this
}

// Typed from 006cd670
/// Runs the navmesh search (`006a6b70`) from the navmesh triangle of `start` to that of `goal`
/// (`PathingLocation::GetNavMeshAndTriangle`), with `search_triangles` stored in the search
/// (`006cd880`) and `path_triangles`, `extra_triangles` and `DetailedPathInfos` passed on.
/// False when either location has no navmesh. The last two words (the caller's virtual node
/// indices) are not read.
#[allow(clippy::too_many_arguments)]
pub fn run_navmesh_search(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    search_triangles: u32,
    path_triangles: u32,
    extra_triangles: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> bool {
    with_frame(e, 0x20f8, |e, f| {
        let start_holder = f.at(-0x20f0);
        e.call(NAV_HOLDER_CONSTRUCT, &args![start_holder]);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::new(start),
                Ptr::new(start_holder),
                Ptr::new(f.at(-0x10))
            )
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![start_holder]);
            return false;
        }
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, start_holder));
        e.mem.set_u32(f.at(-0x20d0), navmesh);
        let triangle = e.mem.u16(f.at(-0x10));
        e.mem.set_u16(f.at(-0x20cc), triangle);
        let goal_holder = f.at(-0x20ec);
        e.call(NAV_HOLDER_CONSTRUCT, &args![goal_holder]);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::new(goal),
                Ptr::new(goal_holder),
                Ptr::new(f.at(-0x20d4))
            )
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![goal_holder]);
            e.call(NAV_HOLDER_RELEASE, &args![start_holder]);
            return false;
        }
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, goal_holder));
        e.mem.set_u32(f.at(-0x20e8), navmesh);
        let triangle = e.mem.u16(f.at(-0x20d4));
        e.mem.set_u16(f.at(-0x20e4), triangle);
        let search = f.at(-0x20bc);
        typed_call!(
            FAMILY,
            0x006a_6a40,
            super::search::nav_search_new(e, Ptr::new(search))
        );
        typed_call!(
            FAMILY,
            0x006c_d880,
            set_search_word(e, search, search_triangles)
        );
        let req = request(e, this);
        let found = e
            .call(
                NAVMESH_SEARCH_RUN,
                &[
                    search,
                    req,
                    f.at(-0x20d0),
                    f.at(-0x20e8),
                    path_triangles,
                    extra_triangles,
                    this.addr() + DETAILED_INFOS,
                ],
            )
            .bool();
        e.call(NAVMESH_SEARCH_DESTRUCT, &args![search]);
        e.call(NAV_HOLDER_RELEASE, &args![goal_holder]);
        e.call(NAV_HOLDER_RELEASE, &args![start_holder]);
        found
    })
}

// Typed from 006cd880
/// Stores `value` in the word at +0x2084 of a navmesh search.
pub fn set_search_word(e: &mut Engine, this: u32, value: u32) {
    e.mem.set_u32(this + SEARCH_WORD_2084, value);
}

// Typed from 006cd8a0
/// Turns the triangles of the navmesh search into current nodes: with the POV-search setting
/// (`011d7444`) on and an actor radius above the large radius, a POV search (`0069f010`) over
/// the triangles' navmesh info handles; else with the smoother setting (`011d7434`) on, the
/// path smoother (`006ed530`); else the POV smoother (`006ad770`). Returns what it returned.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn smooth(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    search_triangles: u32,
    path_triangles: u32,
    extra_triangles: u32,
) -> bool {
    with_frame(e, 0x4330, |e, f| {
        let req = request(e, this);
        if setting_bool(e, SETTING_POV_SEARCH)
            && typed_call!(
                FAMILY,
                0x0069_ef80,
                super::search::request_radius(e, Ptr::new(req))
            ) > e.global::<f64>(LARGE_RADIUS)
        {
            let handles = f.at(-0x2118);
            let heap = scrap_heap(e, this);
            let count = array_size(e, path_triangles);
            e.call(INFO_HANDLE_ARRAY_CONSTRUCT, &args![handles, count, 0, heap]);
            let mut index = 0u32;
            while index < array_size(e, path_triangles) {
                let handle = typed_call!(
                    FAMILY,
                    0x006b_3160,
                    super::search::entry_14(e, Ptr::<SimpleArray>::new(path_triangles), index)
                );
                let triangle = u32::from(e.mem.u16(handle + HANDLE_TRIANGLE));
                let handle = typed_call!(
                    FAMILY,
                    0x006b_3160,
                    super::search::entry_14(e, Ptr::<SimpleArray>::new(path_triangles), index)
                );
                let navmesh = e.mem.u32(handle);
                let made = typed_call!(
                    FAMILY,
                    0x0069_a660,
                    super::pov::triangle_ref_set(
                        e,
                        Ptr::<MeshEdge>::new(f.at(-0x42ec)),
                        navmesh,
                        triangle as u16
                    )
                )
                .addr();
                e.call(INFO_HANDLE_ARRAY_ADD, &args![handles, made]);
                index += 1;
            }
            let search = f.at(-0x2104);
            typed_call!(
                FAMILY,
                0x0069_e110,
                super::pov::pov_search_new(e, Ptr::new(search))
            );
            let sol = solution(e, this);
            let found = e
                .call(POV_SEARCH_RUN, &[search, start, goal, handles, req, sol])
                .bool();
            e.call(POV_SEARCH_DESTRUCT, &args![search]);
            e.call(INFO_HANDLE_ARRAY_DESTRUCT, &args![handles]);
            return found;
        }
        if setting_bool(e, SETTING_SMOOTHER) {
            let smoother = f.at(-0x21d4);
            e.call(PATH_SMOOTHER_CONSTRUCT, &args![smoother]);
            let goal_point = location_point(e, goal, f.at(-0x42fc));
            let start_point = location_point(e, start, f.at(-0x4308));
            let sol = solution(e, this);
            let smoothed = e
                .call(
                    PATH_SMOOTHER_RUN,
                    &[
                        smoother,
                        req,
                        path_triangles,
                        extra_triangles,
                        start_point,
                        goal_point,
                        sol,
                        search_triangles,
                        1,
                    ],
                )
                .bool();
            typed_call!(
                FAMILY,
                0x006e_d220,
                super::smoother::smoother_dtor_d220(e, Ptr::new(smoother))
            );
            return smoothed;
        }
        let smoother = f.at(-0x42e4);
        typed_call!(
            FAMILY,
            0x006a_d4c0,
            super::navsearch::pov_search_new(e, Ptr::new(smoother))
        );
        let goal_point = location_point(e, goal, f.at(-0x4318));
        let start_point = location_point(e, start, f.at(-0x4324));
        let sol = solution(e, this);
        let smoothed = e
            .call(
                POV_SMOOTHER_RUN,
                &[
                    smoother,
                    req,
                    path_triangles,
                    extra_triangles,
                    start_point,
                    goal_point,
                    sol,
                    search_triangles,
                    this.addr() + DETAILED_INFOS,
                ],
            )
            .bool();
        e.call(POV_SMOOTHER_DESTRUCT, &args![smoother]);
        smoothed
    })
}

// Typed from 006cdb40
/// The registered form of [`closest_triangle_point`]: the location comes as ten words (the
/// `PathingLocation` passed by value), copied to a stack block whose address the function
/// takes.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn closest_triangle_point_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let this = Ptr::<PathBuilder>::new(words[0]);
    let out = words[11];
    let flag = words[12] as u8 != 0;
    let found = e.with_stack(PATHING_LOCATION_SIZE, |e, copy| {
        for (i, word) in words[1..11].iter().enumerate() {
            e.mem.set_u32(copy.addr() + 4 * i as u32, *word);
        }
        closest_triangle_point(e, this, copy.addr(), out, flag)
    });
    RetVal::into_ret(found)
}

/// Finds the closest point on a navmesh triangle for `location` (the address of the by-value
/// copy, which this function destroys): for every navmesh info of the location, the edge the
/// navmesh finds (`00697010`, target radius, `flag`), its triangle centre, the edge point
/// (`006ba100`, pulled towards the centre), the one closest to the location wins. Stores it in
/// `out` and returns true, or false when none was found.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn closest_triangle_point(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    location: u32,
    out: u32,
    flag: bool,
) -> bool {
    with_frame(e, 0xf8, |e, f| {
        let best_distance = f.at(-0x18);
        let start = float_constant_bits(e, START_DISTANCE);
        e.mem.set_u32(best_distance, start);
        let mut best = -1i32;
        let mut best_triangle = 0xffffu16;
        copy_point(e, f.at(-0x38), POINT);
        let list = f.at(-0x2c);
        e.call(INFO_LIST_CONSTRUCT, &args![list]);
        e.call(LOCATION_GET_NAVMESH_INFOS, &args![location, list]);
        let count = array_size(e, list);
        let req = request(e, this);
        let mut index = 0u32;
        while index < count {
            let holder = f.at(-0x40);
            e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
            let info = word_element(e, list, index);
            if typed_call!(
                FAMILY,
                0x0069_ad00,
                super::navmesh::resolve(e, Ptr::new(info), Ptr::new(holder))
            ) {
                let radius = e.call(REQUEST_TARGET_RADIUS, &args![req]).f32();
                let point = location_point(e, location, f.at(-0x78));
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                if e.call(
                    NAVMESH_FIND_EDGE,
                    &[
                        navmesh,
                        point,
                        radius.to_bits(),
                        f.at(-0x44),
                        f.at(-0x48),
                        u32::from(flag),
                    ],
                )
                .bool()
                {
                    let triangle = u32::from(e.mem.u16(f.at(-0x44)));
                    let edge = e.mem.u32(f.at(-0x48));
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    typed_call!(
                        FAMILY,
                        0x0068_f040,
                        super::navmesh::edge_vertices(
                            e,
                            Ptr::new(navmesh),
                            Ptr::new(f.at(-0x5c)),
                            triangle as u16,
                            edge as i32
                        )
                    );
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(
                            e,
                            Ptr::new(navmesh),
                            Ptr::new(f.at(-0x54)),
                            triangle as u16
                        )
                    );
                    copy_point(e, f.at(-0x68), f.at(-0x54));
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let center = typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(
                            e,
                            Ptr::new(navmesh),
                            Ptr::new(f.at(-0x84)),
                            triangle as u16
                        )
                    )
                    .addr();
                    let point = location_point(e, location, f.at(-0x90));
                    let (first_vertex, second_vertex) =
                        (e.mem.u32(f.at(-0x5c)), e.mem.u32(f.at(-0x58)));
                    if typed_call!(
                        FAMILY,
                        0x006b_a100,
                        super::geometry::crossing_at(
                            e,
                            Ptr::new(point),
                            Ptr::new(center),
                            Ptr::new(first_vertex),
                            Ptr::new(second_vertex),
                            Ptr::new(f.at(-0x68))
                        )
                    ) {
                        let weight = float_constant_bits(e, CENTER_WEIGHT);
                        let toward = typed_call!(
                            FAMILY,
                            0x0043_9ef0,
                            super::point::subtract(
                                e,
                                Ptr::new(f.at(-0x54)),
                                Ptr::new(f.at(-0x9c)),
                                Ptr::new(f.at(-0x68))
                            )
                        )
                        .addr();
                        let scaled = e
                            .call(POINT3_TIMES_SCALAR, &[toward, f.at(-0xa8), weight])
                            .u32();
                        typed_call!(
                            FAMILY,
                            0x0063_c8a0,
                            super::point::add_to(e, Ptr::new(f.at(-0x68)), Ptr::new(scaled))
                        );
                    }
                    let point = location_point(e, location, f.at(-0xb4));
                    let offset = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(f.at(-0x68)),
                            Ptr::new(f.at(-0xc0)),
                            Ptr::new(point)
                        )
                    )
                    .addr();
                    let distance = typed_call!(
                        FAMILY,
                        0x004a_7290,
                        super::point::length_squared(e, Ptr::new(offset))
                    );
                    e.mem.set_f32(f.at(-0x6c), distance);
                    if e.mem.f32(best_distance) > e.mem.f32(f.at(-0x6c)) {
                        let bits = x87_quiet_bits(e.mem.u32(f.at(-0x6c)));
                        e.mem.set_u32(best_distance, bits);
                        best = index as i32;
                        best_triangle = e.mem.u16(f.at(-0x44));
                        copy_point(e, f.at(-0x38), f.at(-0x68));
                    }
                }
            }
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            index += 1;
        }
        if best == -1 {
            e.call(INFO_LIST_DESTRUCT, &args![list]);
            e.call(LOCATION_DESTRUCT, &args![location]);
            return false;
        }
        let info = word_element(e, list, best as u32);
        let local = f.at(-0xec);
        let made = e
            .call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, f.at(-0x38), info, u32::from(best_triangle)],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(out), Ptr::new(made))
        );
        e.call(LOCATION_DESTRUCT, &args![local]);
        e.call(INFO_LIST_DESTRUCT, &args![list]);
        e.call(LOCATION_DESTRUCT, &args![location]);
        true
    })
}

/// The edge point of `entry_location` and `exit_location`: both edge vertices times the edge
/// weight plus the triangle centre times the centre weight, written to `result`. Returns
/// `result`.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
fn edge_point(
    e: &mut Engine,
    navmesh_holder: u32,
    triangle: u32,
    edge: u32,
    f: Frame,
    vertices: [i32; 2],
    center: i32,
    temporaries: [i32; 3],
    result: u32,
) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, f.at(vertices[0]))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, f.at(vertices[1]))
    );
    let navmesh = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, navmesh_holder)
    );
    typed_call!(
        FAMILY,
        0x0068_f0c0,
        super::navmesh::edge_points(
            e,
            Ptr::new(navmesh),
            triangle as u16,
            edge as i32,
            Ptr::new(f.at(vertices[0])),
            Ptr::new(f.at(vertices[1]))
        )
    );
    let navmesh = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, navmesh_holder)
    );
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::new(navmesh),
            Ptr::new(f.at(center)),
            triangle as u16
        )
    );
    let center_weight = float_constant_bits(e, CENTER_WEIGHT);
    let scaled_center = e
        .call(
            POINT3_TIMES_SCALAR,
            &[f.at(center), f.at(temporaries[0]), center_weight],
        )
        .u32();
    let edge_weight = float_constant_bits(e, EDGE_WEIGHT);
    let sum = typed_call!(
        FAMILY,
        0x0043_9e90,
        super::point::add(
            e,
            Ptr::new(f.at(vertices[0])),
            Ptr::new(f.at(temporaries[1])),
            Ptr::new(f.at(vertices[1]))
        )
    )
    .addr();
    let scaled_sum = e
        .call(
            POINT3_TIMES_SCALAR,
            &[sum, f.at(temporaries[2]), edge_weight],
        )
        .u32();
    typed_call!(
        FAMILY,
        0x0043_9e90,
        super::point::add(
            e,
            Ptr::new(scaled_sum),
            Ptr::new(result),
            Ptr::new(scaled_center)
        )
    )
    .addr()
}

/// Finds the edge of the navmesh in `holder` within twice the distance from the point of the
/// node `reference` to the info's point (`info + 0x10`), as `entry_location` and
/// `exit_location` start.
#[allow(clippy::too_many_arguments)]
fn find_near_edge(
    e: &mut Engine,
    holder: u32,
    info: u32,
    reference: u32,
    f: Frame,
    slots: [i32; 4],
    flag: u32,
) -> bool {
    let location = node_location(e, reference);
    let point = location_point(e, location, f.at(slots[0]));
    let offset = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::new(point),
            Ptr::new(f.at(slots[1])),
            Ptr::new(info + INFO_POINT)
        )
    )
    .addr();
    let distance = typed_call!(
        FAMILY,
        0x0045_7990,
        super::point::length(e, Ptr::new(offset))
    );
    e.mem.set_f32(f.at(-0x1c), distance);
    e.mem.set_u16(f.at(-0x14), 0xffff);
    e.mem.set_i32(f.at(-0x18), -1);
    let doubled = e.mem.f32(f.at(-0x1c)) + e.mem.f32(f.at(-0x1c));
    e.mem.set_f32(f.at(slots[3]), doubled);
    let doubled_bits = x87_quiet_bits(e.mem.u32(f.at(slots[3])));
    let location = node_location(e, reference);
    let point = location_point(e, location, f.at(slots[2]));
    let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    e.call(
        NAVMESH_FIND_EDGE,
        &[navmesh, point, doubled_bits, f.at(-0x14), f.at(-0x18), flag],
    )
    .bool()
}

/// The portal-triangle search of `entry_location` and `exit_location`: among the portal
/// triangles of the navmesh in `holder` towards `info` (skipping flag-0x10 triangles for large
/// actors), the one whose centre is closer to `reference` (`REQUEST_ORIGIN` or
/// `REQUEST_DESTINATION`) than the starting distance. As in the game, the starting distance
/// is never lowered (the code stores it into the candidate instead), so the last such triangle
/// wins. Returns the chosen element word, or 0xFFFF.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
fn closest_portal_triangle(
    e: &mut Engine,
    request: u32,
    holder: u32,
    portals: u32,
    reference: u32,
    f: Frame,
    slots: [i32; 4],
) -> u32 {
    let mut best = 0xffffu32;
    let start = float_constant_bits(e, START_DISTANCE);
    e.mem.set_u32(f.at(slots[3]), start);
    let mut index = 0u32;
    while index < array_size(e, portals) {
        let slot = e.call(WORD_ELEMENT, &args![portals, index]).u32();
        let triangle = u32::from(e.mem.u16(slot));
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let shape = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(navmesh), triangle as u16)
        )
        .addr();
        if typed_call!(
            FAMILY,
            0x0069_ef80,
            super::search::request_radius(e, Ptr::new(request))
        ) > e.global::<f64>(LARGE_RADIUS)
            && typed_call!(
                FAMILY,
                0x0069_3b90,
                super::navmesh::flag_10(e, Ptr::new(shape))
            )
        {
            index += 1;
            continue;
        }
        let slot = e.call(WORD_ELEMENT, &args![portals, index]).u32();
        let triangle = u32::from(e.mem.u16(slot));
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::new(navmesh),
                Ptr::new(f.at(slots[0])),
                triangle as u16
            )
        );
        let location = e.call(reference, &args![request]).u32();
        let point = location_point(e, location, f.at(slots[1]));
        let offset = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(f.at(slots[0])),
                Ptr::new(f.at(slots[2])),
                Ptr::new(point)
            )
        )
        .addr();
        let distance = typed_call!(
            FAMILY,
            0x0045_7990,
            super::point::length(e, Ptr::new(offset))
        );
        if e.mem.f32(f.at(slots[3])) > distance {
            best = word_element(e, portals, index);
        }
        index += 1;
    }
    best
}

// Native for 006cde50, not registered until a test reaches its main paths.
/// Finds the location where the path enters the navmesh of virtual node `node` coming from
/// `previous` and stores it in `out`: for a node with bit 1, the edge point of the edge near
/// `previous` (`00697010` with flag 1); otherwise the centre of the portal triangle towards
/// `previous`'s navmesh info that `closest_portal_triangle` picks (measured from the request's
/// origin). False when the node's navmesh does not load or nothing is found.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn entry_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    previous: u32,
    node: u32,
    out: u32,
) -> bool {
    with_frame(e, 0x160, |e, f| {
        let location = node_location(e, node);
        e.call(LOCATION_RESOLVE, &args![location]);
        let holder = f.at(-0x10);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        let location = node_location(e, node);
        let info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
            .u32();
        if !typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::new(info), Ptr::new(holder))
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        if typed_call!(
            FAMILY,
            0x006c_ac70,
            super::builder_segments::node_has_flag_2(e, node)
        ) {
            let location = node_location(e, node);
            let info = e
                .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
                .u32();
            let found = find_near_edge(
                e,
                holder,
                info,
                previous,
                f,
                [-0x84, -0x90, -0x9c, -0x150],
                1,
            );
            if !found {
                e.call(NAV_HOLDER_RELEASE, &args![holder]);
                return false;
            }
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let edge = e.mem.u32(f.at(-0x18));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x40)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x34)));
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                FAMILY,
                0x0068_f0c0,
                super::navmesh::edge_points(
                    e,
                    Ptr::new(navmesh),
                    triangle as u16,
                    edge as i32,
                    Ptr::new(f.at(-0x40)),
                    Ptr::new(f.at(-0x34))
                )
            );
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                FAMILY,
                0x0055_8220,
                super::navmesh::center(
                    e,
                    Ptr::new(navmesh),
                    Ptr::new(f.at(-0x28)),
                    triangle as u16
                )
            );
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            let center_weight = float_constant_bits(e, CENTER_WEIGHT);
            let scaled_center = e
                .call(
                    POINT3_TIMES_SCALAR,
                    &[f.at(-0x28), f.at(-0xe8), center_weight],
                )
                .u32();
            let edge_weight = float_constant_bits(e, EDGE_WEIGHT);
            let sum = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::new(f.at(-0x40)),
                    Ptr::new(f.at(-0xd0)),
                    Ptr::new(f.at(-0x34))
                )
            )
            .addr();
            let scaled_sum = e
                .call(POINT3_TIMES_SCALAR, &[sum, f.at(-0xdc), edge_weight])
                .u32();
            let point = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::new(scaled_sum),
                    Ptr::new(f.at(-0xf4)),
                    Ptr::new(scaled_center)
                )
            )
            .addr();
            let local = f.at(-0xc4);
            let made = e
                .call(
                    LOCATION_CONSTRUCT_FROM_MESH_POINT,
                    &[local, point, info, triangle],
                )
                .u32();
            typed_call!(
                FAMILY,
                0x006d_cce0,
                super::location::assign(e, Ptr::new(out), Ptr::new(made))
            );
            e.call(LOCATION_DESTRUCT, &args![local]);
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return true;
        }
        let portals = f.at(-0x58);
        let heap = scrap_heap(e, this);
        e.call(PORTAL_ARRAY_CONSTRUCT, &args![portals, 0, 0, heap]);
        let previous_location = node_location(e, previous);
        let previous_info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![previous_location])
            .u32();
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.call(
            NAVMESH_FIND_PORTAL_TRIANGLES,
            &[navmesh, previous_info, portals],
        );
        let req = request(e, this);
        let best = closest_portal_triangle(
            e,
            req,
            holder,
            portals,
            REQUEST_ORIGIN,
            f,
            [-0x74, -0x104, -0x110, -0x44],
        );
        if best == 0xffff {
            e.call(PORTAL_ARRAY_DESTRUCT, &args![portals]);
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        let triangle = best & 0xffff;
        let location = node_location(e, node);
        let info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
            .u32();
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let center = typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::new(navmesh),
                Ptr::new(f.at(-0x144)),
                triangle as u16
            )
        )
        .addr();
        let local = f.at(-0x138);
        let made = e
            .call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, center, info, triangle],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(out), Ptr::new(made))
        );
        e.call(LOCATION_DESTRUCT, &args![local]);
        e.call(PORTAL_ARRAY_DESTRUCT, &args![portals]);
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        true
    })
}

/// Lifts the height of `point` to the ground height (`0045cbc0` on the navmesh's cell,
/// `0059bb30`) when it is below ground plus the offset.
fn lift_to_ground(e: &mut Engine, holder: u32, point: u32, height_slot: u32) {
    let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    let cell = e.call(NAVMESH_CELL, &args![navmesh]).u32();
    let tes = e.global::<u32>(TES_POINTER);
    let ground = typed_call!(
        game_update::FAMILY,
        0x0045_cbc0,
        game_update::tes_settings::water_height(e, Ptr::new(tes), Ptr::new(point), Ptr::new(cell))
    );
    e.mem.set_f32(height_slot, ground);
    let limit = f64::from(e.mem.f32(height_slot)) + e.global::<f64>(GROUND_OFFSET);
    if f64::from(e.mem.f32(point + 8)) < limit {
        let bits = x87_quiet_bits(e.mem.u32(height_slot));
        e.mem.set_u32(point + 8, bits);
    }
}

// Native for 006ce2d0, not registered until a test reaches its main paths.
/// Finds the location where the path leaves the navmesh of virtual node `node` towards `next`
/// and stores it in `out`: for a node with bit 1, the edge point of the edge near `next`
/// (`00697010` with flag 0); otherwise the centre of the portal triangle towards `next`'s
/// navmesh info picked by `closest_portal_triangle` (measured from the request's destination).
/// Either point is lifted to the ground height when below it. False when the node's navmesh
/// does not load or nothing is found.
pub fn exit_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    node: u32,
    next: u32,
    out: u32,
) -> bool {
    with_frame(e, 0x168, |e, f| {
        let location = node_location(e, node);
        e.call(LOCATION_RESOLVE, &args![location]);
        let holder = f.at(-0x10);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        let location = node_location(e, node);
        let info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
            .u32();
        if !typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::new(info), Ptr::new(holder))
        ) {
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        if typed_call!(
            FAMILY,
            0x006c_ac70,
            super::builder_segments::node_has_flag_2(e, node)
        ) {
            let location = node_location(e, node);
            let info = e
                .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
                .u32();
            let found = find_near_edge(e, holder, info, next, f, [-0xa4, -0xb0, -0xbc, -0x158], 0);
            if !found {
                e.call(NAV_HOLDER_RELEASE, &args![holder]);
                return false;
            }
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let edge = e.mem.u32(f.at(-0x18));
            let point = edge_point(
                e,
                holder,
                triangle,
                edge,
                f,
                [-0x4c, -0x34],
                -0x28,
                [-0xe0, -0xc8, -0xd4],
                f.at(-0x40),
            );
            lift_to_ground(e, holder, point, f.at(-0x50));
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            let local = f.at(-0x108);
            let made = e
                .call(
                    LOCATION_CONSTRUCT_FROM_MESH_POINT,
                    &[local, f.at(-0x40), info, triangle],
                )
                .u32();
            typed_call!(
                FAMILY,
                0x006d_cce0,
                super::location::assign(e, Ptr::new(out), Ptr::new(made))
            );
            e.call(LOCATION_DESTRUCT, &args![local]);
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return true;
        }
        let portals = f.at(-0x68);
        let heap = scrap_heap(e, this);
        e.call(PORTAL_ARRAY_CONSTRUCT, &args![portals, 0, 0, heap]);
        let next_location = node_location(e, next);
        let next_info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![next_location])
            .u32();
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.call(
            NAVMESH_FIND_PORTAL_TRIANGLES,
            &[navmesh, next_info, portals],
        );
        let req = request(e, this);
        let best = closest_portal_triangle(
            e,
            req,
            holder,
            portals,
            0x006a_9540,
            f,
            [-0x84, -0x118, -0x124, -0x54],
        );
        if best == 0xffff {
            e.call(PORTAL_ARRAY_DESTRUCT, &args![portals]);
            e.call(NAV_HOLDER_RELEASE, &args![holder]);
            return false;
        }
        let triangle = best & 0xffff;
        let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(e, Ptr::new(navmesh), Ptr::new(f.at(-0x90)), triangle as u16)
        );
        lift_to_ground(e, holder, f.at(-0x90), f.at(-0x94));
        let location = node_location(e, node);
        let info = e
            .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
            .u32();
        let local = f.at(-0x14c);
        let made = e
            .call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, f.at(-0x90), info, triangle],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(out), Ptr::new(made))
        );
        e.call(LOCATION_DESTRUCT, &args![local]);
        e.call(PORTAL_ARRAY_DESTRUCT, &args![portals]);
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        true
    })
}
