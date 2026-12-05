//! The `PathBuilder`'s detailed-path builders: the loaded run's build (`006ca0e0`), the
//! segment split (`006ca500`), the segment loop (`006ca850`), the segment start and end
//! locations (`006caa40`, `006cac90` with the flag test `006cac70`), the ray-cast path builders
//! (`006cb050`, `006cb3a0`, `006cb4c0`), the pulled segment end (`006cb6a0`) and the edge
//! location's copy constructor (`006cb900`).

use super::builder_build::{
    array_size, copy_point, location_point, node_location, request, scrap_heap, solution,
    virtual_node, with_frame,
};
use super::layout::{MeshEdge, PathingLocation, SimpleArray};
use super::pathbuilder::{PathBuilder, PathingSolution};
use super::raycast::{RayCastPath, RayCastPathRequest};
use super::{builder_detail, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// Callees.
const EDGE_TRIANGLE: u32 = 0x4;
const HEIGHT_LOW: u32 = 0x0106_b9f0;
const PATHING_LOCATION_SIZE: u32 = 0x28;
const REQUEST_TARGET_RADIUS: u32 = 0x009b_0bd0;
const REQUEST_BYTE_99: u32 = 0x0050_5c00;
const REQUEST_FLOAT_8C: u32 = 0x0050_7e10;
const SOLUTION_CURRENT_NODE: u32 = 0x006e_7970;
const SOLUTION_CURRENT_NODE_COUNT: u32 = 0x008b_6800;
const SOLUTION_FIRST_LOADED: u32 = 0x0096_11e0;
const NODE_SET_POSITION: u32 = 0x006b_0570;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
const LOCATION_RESOLVE: u32 = 0x006d_e250;
const LOCATION_GET_BEST_NAVMESH_INFO: u32 = 0x006d_d540;
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
const FIND_EDGES: u32 = 0x006d_4120;
const BUILD_FIRST_TANGENT: u32 = 0x006d_99a0;
const BUILD_LAST_TANGENT: u32 = 0x006d_a420;
const POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
const ARRAY_FIND: u32 = 0x0071_9b20;
const BOOL_ARRAY_FIND: u32 = 0x006c_f700;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const BOOL_EQUALS: u32 = 0x006c_f760;
const POINTER_EQUALS: u32 = 0x009a_3830;
const BOOL_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f570;
const BOOL_SCRAP_ARRAY_ADD: u32 = 0x006c_f520;
const BOOL_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f610;
const SEGMENT_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f780;
const SEGMENT_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f840;
const SEGMENT_ARRAY_ADD: u32 = 0x006c_f4c0;
const EDGE_ARRAY_CONSTRUCT: u32 = 0x006c_f200;
const EDGE_ARRAY_COPY_TO: u32 = 0x006c_f8a0;
const LOCATION_ARRAY_COPY_TO: u32 = 0x006c_f940;
const APPEND_LOCATION: u32 = 0x006c_f1b0;
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
const SETTING_RAY_CAST: u32 = 0x011d_7404;
const TASKLET_MANAGER_INSTANCE: u32 = 0x00b0_0a00;
const TASKLET_MANAGER_SLOT_0C: u32 = 0x0c;
const CURRENT_THREAD_QUERY: u32 = 0x0040_fc90;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;

/// The point the game passes with every node it appends (`0069f920`).
/// `double`: the squared distance between the first (or last) two current nodes must exceed it
/// before a tangent is built.
const TANGENT_DISTANCE: u32 = 0x0101_7a10;
/// `double`: lowest and highest height difference accepted for a ray-cast edge point.
const HEIGHT_HIGH: u32 = 0x0104_ed58;
/// `float`: the weight of the triangle centre when a point is pulled into a triangle.
const CENTER_WEIGHT: u32 = 0x0101_e2bc;
/// Size of a `PathingLocation`.
/// The `NavMeshEdgeLocation`'s point offset (+0x0C).
const EDGE_POINT: u32 = 0xc;
/// The `NavMeshEdgeLocation`'s triangle offset (+4).
/// The `NavMeshEdgeLocation`'s edge index offset (+8).
const EDGE_INDEX: u32 = 0x8;

/// A `float` constant as `FLD`/`FSTP` pushes it.
fn float_constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

/// `00408d60` on a bool setting, then the byte at the returned address.
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    let value = e.call(SETTING_BOOL_ADDRESS, &args![setting]).u32();
    e.mem.u8(value) != 0
}

/// Whether the tasklet manager reports the current thread.
fn on_tasklet_thread(e: &mut Engine) -> bool {
    let manager = e.call(TASKLET_MANAGER_INSTANCE, &args![]).u32();
    let thread = e.call(CURRENT_THREAD_QUERY, &args![]).u32();
    e.vcall(manager, TASKLET_MANAGER_SLOT_0C, &[thread]).bool()
}

/// Whether bit 1 (`2`) of the node's `iFlags` (Xbox PDB, +0) is set.
// Typed from 006cac70
pub fn node_has_flag_2(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this) & 2 == 2
}

/// Copies the locations of the current nodes `near` and `far` into the stack locations
/// `near_copy` and `far_copy`.
fn copy_node_locations(e: &mut Engine, near: u32, far: u32, near_copy: u32, far_copy: u32) {
    let location = node_location(e, near);
    typed_call!(
        FAMILY,
        0x006d_cc40,
        super::location::copy(e, Ptr::new(near_copy), Ptr::new(location))
    );
    let location = node_location(e, far);
    typed_call!(
        FAMILY,
        0x006d_cc40,
        super::location::copy(e, Ptr::new(far_copy), Ptr::new(location))
    );
}

// Typed from 006ca0e0
/// Builds the detailed path of the loaded run of virtual nodes from `index`: resets the
/// solution (`006c93a0`), finds the run (`006c9fc0`; none: returns true), stores it as the
/// first and last loaded virtual node, builds the nodes (`006ca850`). With the request's first
/// tangent flag (`006ca4c0`) on a run that starts at 0 the first current node gets the start
/// tangent (`006d99a0`); when the build succeeded, the request's byte +0x99 is set and the run
/// ends at the last virtual node, the last current node gets the end tangent (`006da420`).
/// `segment_word` is passed on to `006ca850`, which does not read it. Returns whether the nodes
/// were built (false also when nothing was and there are no current nodes).
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn build_detailed_path(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    segment_word: u32,
    index: i32,
) -> bool {
    with_frame(e, 0x160, |e, f| {
        let sol = solution(e, this);
        typed_call!(
            FAMILY,
            0x006c_93a0,
            super::pathbuilder::clear_loaded_range(e, Ptr::<PathingSolution>::new(sol))
        );
        e.mem.set_i32(f.at(-0x10), -1);
        e.mem.set_i32(f.at(-0x14), -1);
        if !typed_call!(
            FAMILY,
            0x006c_9fc0,
            super::builder_run::find_virtual_node_run(
                e,
                this.cast(),
                index,
                f.at(-0x10),
                f.at(-0x14)
            )
        ) {
            return true;
        }
        let solution_ptr = Ptr::<PathingSolution>::new(sol);
        let first = e.mem.i32(f.at(-0x10));
        e.set(solution_ptr, PathingSolution::first_loaded, first);
        let last = e.mem.i32(f.at(-0x14));
        e.set(solution_ptr, PathingSolution::last_loaded, last);
        let built = typed_call!(FAMILY, 0x006c_a850, build_segments(e, this, segment_word));
        if !built && e.call(SOLUTION_CURRENT_NODE_COUNT, &args![sol]).u32() == 0 {
            return false;
        }
        let req = request(e, this);
        if typed_call!(
            FAMILY,
            0x006c_a4c0,
            super::builder_accessors::first_tangent_uses_heading(e, req)
        ) && e.call(SOLUTION_FIRST_LOADED, &args![sol]).u32() == 0
            && e.call(SOLUTION_CURRENT_NODE_COUNT, &args![sol]).u32() >= 2
        {
            let near = e.call(SOLUTION_CURRENT_NODE, &args![sol, 0]).u32();
            let far = e.call(SOLUTION_CURRENT_NODE, &args![sol, 1]).u32();
            if near != 0 && far != 0 {
                let (near_copy, far_copy) = (f.at(-0x70), f.at(-0x48));
                copy_node_locations(e, near, far, near_copy, far_copy);
                let near_point = location_point(e, near_copy, f.at(-0x120));
                let far_point = location_point(e, far_copy, f.at(-0x114));
                let offset = typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::new(far_point),
                        Ptr::new(f.at(-0x12c)),
                        Ptr::new(near_point)
                    )
                )
                .addr();
                let distance = f64::from(typed_call!(
                    FAMILY,
                    0x004a_7290,
                    super::point::length_squared(e, Ptr::new(offset))
                ));
                if distance > e.global::<f64>(TANGENT_DISTANCE) {
                    let radius = typed_call!(
                        FAMILY,
                        0x0069_ef80,
                        super::search::request_radius(e, Ptr::new(req))
                    ) as f32;
                    let heading = typed_call!(
                        FAMILY,
                        0x006c_a4e0,
                        super::builder_accessors::initial_heading(e, req)
                    );
                    e.call(
                        BUILD_FIRST_TANGENT,
                        &[
                            f.at(-0x7c),
                            heading.to_bits(),
                            near_copy,
                            far_copy,
                            radius.to_bits(),
                        ],
                    );
                    e.call(NODE_SET_POSITION, &args![near, f.at(-0x7c)]);
                }
                e.call(LOCATION_DESTRUCT, &args![far_copy]);
                e.call(LOCATION_DESTRUCT, &args![near_copy]);
            }
        }
        if built && e.call(REQUEST_BYTE_99, &args![req]).bool() {
            let last_loaded = typed_call!(
                FAMILY,
                0x0044_1110,
                super::location::world_space(e, Ptr::<PathingLocation>::new(sol))
            );
            let count = e.call(0x005a_4320, &args![sol]).u32();
            if last_loaded == count.wrapping_sub(1) {
                let count = e.call(SOLUTION_CURRENT_NODE_COUNT, &args![sol]).u32();
                let near = e
                    .call(SOLUTION_CURRENT_NODE, &args![sol, count.wrapping_sub(1)])
                    .u32();
                let count = e.call(SOLUTION_CURRENT_NODE_COUNT, &args![sol]).u32();
                let far = e
                    .call(SOLUTION_CURRENT_NODE, &args![sol, count.wrapping_sub(2)])
                    .u32();
                if near != 0 && far != 0 {
                    let (near_copy, far_copy) = (f.at(-0xac), f.at(-0xd4));
                    copy_node_locations(e, near, far, near_copy, far_copy);
                    let far_point = location_point(e, far_copy, f.at(-0x144));
                    let near_point = location_point(e, near_copy, f.at(-0x138));
                    let offset = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(near_point),
                            Ptr::new(f.at(-0x150)),
                            Ptr::new(far_point)
                        )
                    )
                    .addr();
                    let distance = f64::from(typed_call!(
                        FAMILY,
                        0x004a_7290,
                        super::point::length_squared(e, Ptr::new(offset))
                    ));
                    if distance > e.global::<f64>(TANGENT_DISTANCE) {
                        let end_copy = f.at(-0x108);
                        let location = node_location(e, near);
                        typed_call!(
                            FAMILY,
                            0x006d_cc40,
                            super::location::copy(e, Ptr::new(end_copy), Ptr::new(location))
                        );
                        let radius = typed_call!(
                            FAMILY,
                            0x0069_ef80,
                            super::search::request_radius(e, Ptr::new(req))
                        ) as f32;
                        let value = e.call(REQUEST_FLOAT_8C, &args![req]).f32();
                        e.call(
                            BUILD_LAST_TANGENT,
                            &[f.at(-0xe0), value.to_bits(), end_copy, radius.to_bits()],
                        );
                        e.call(NODE_SET_POSITION, &args![near, f.at(-0xe0)]);
                        e.call(LOCATION_DESTRUCT, &args![end_copy]);
                    }
                    e.call(LOCATION_DESTRUCT, &args![far_copy]);
                    e.call(LOCATION_DESTRUCT, &args![near_copy]);
                }
            }
        }
        built
    })
}

/// Writes a `PathBuilder::VirtualNodeSegment` (first and last virtual node, `bHasNavMeshes`)
/// at `segment` and appends it.
fn add_segment(
    e: &mut Engine,
    segments: u32,
    segment: u32,
    first: i32,
    last: i32,
    navmeshes: bool,
) {
    e.mem.set_i32(segment, first);
    e.mem.set_i32(segment + 4, last);
    e.mem.set_u8(segment + 8, u8::from(navmeshes));
    e.call(SEGMENT_ARRAY_ADD, &args![segments, segment]);
}

// Typed from 006ca500
/// Splits the loaded virtual nodes (first to last loaded index) into
/// `PathBuilder::VirtualNodeSegment`s appended to `segments` (cleared first): runs of nodes
/// without bit 0 (`006ca830`) are segments without navmeshes; a run with it is cut wherever two
/// neighbouring nodes have different navmesh infos that do not list each other (the arrays at
/// +0x24 and +0x34 of the info, `00719b20`). False when a node of such a run has no navmesh
/// info.
pub fn split_segments(e: &mut Engine, this: Ptr<PathBuilder>, segments: u32) -> bool {
    with_frame(e, 0x98, |e, f| {
        e.call(ARRAY_CLEAR, &args![segments, 0]);
        let sol = solution(e, this);
        let solution_ptr = Ptr::<PathingSolution>::new(sol);
        let first = e.get(solution_ptr, PathingSolution::first_loaded);
        let last = e.get(solution_ptr, PathingSolution::last_loaded);
        let flags = f.at(-0x28);
        let heap = scrap_heap(e, this);
        let count = last.wrapping_sub(first).wrapping_add(1) as u32;
        e.call(BOOL_SCRAP_ARRAY_CONSTRUCT, &args![flags, count, 0, heap]);
        let mut index = first;
        while index <= last {
            let node = virtual_node(e, sol, index as u32);
            let value = typed_call!(
                FAMILY,
                0x006c_a830,
                super::builder_accessors::node_has_flag_1(e, node)
            );
            e.mem.set_u8(f.at(-0x85), u8::from(value));
            e.call(BOOL_SCRAP_ARRAY_ADD, &args![flags, f.at(-0x85)]);
            index = index.wrapping_add(1);
        }
        let mut start = first;
        while start <= last {
            e.mem.set_u8(f.at(-0x86), 1);
            let found = e
                .call(
                    BOOL_ARRAY_FIND,
                    &[
                        flags,
                        f.at(-0x86),
                        start.wrapping_sub(first) as u32,
                        BOOL_EQUALS,
                    ],
                )
                .i32();
            if found == -1 {
                add_segment(e, segments, f.at(-0x84), start, last, false);
                start = last.wrapping_add(1);
                continue;
            }
            e.mem.set_u8(f.at(-0x87), 0);
            let mut end = e
                .call(
                    BOOL_ARRAY_FIND,
                    &[flags, f.at(-0x87), found as u32, BOOL_EQUALS],
                )
                .i32()
                .wrapping_sub(1);
            if end == -2 {
                end = (array_size(e, flags) as i32).wrapping_sub(1);
            }
            let found = found.wrapping_add(first);
            let end = end.wrapping_add(first);
            if found > start {
                add_segment(
                    e,
                    segments,
                    f.at(-0x5c),
                    start,
                    found.wrapping_sub(1),
                    false,
                );
            }
            let mut current = found;
            let mut node_index = found;
            while node_index.wrapping_add(1) <= end {
                let node = virtual_node(e, sol, node_index as u32);
                let next = virtual_node(e, sol, node_index.wrapping_add(1) as u32);
                let location = node_location(e, node);
                e.call(LOCATION_RESOLVE, &args![location]);
                let location = node_location(e, next);
                e.call(LOCATION_RESOLVE, &args![location]);
                let location = node_location(e, node);
                let info = e
                    .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
                    .u32();
                let location = node_location(e, next);
                let next_info = e
                    .call(LOCATION_GET_BEST_NAVMESH_INFO, &args![location])
                    .u32();
                e.mem.set_u32(f.at(-0x6c), next_info);
                if info == 0 || next_info == 0 {
                    e.call(BOOL_SCRAP_ARRAY_DESTRUCT, &args![flags]);
                    return false;
                }
                if info != next_info
                    && e.call(ARRAY_FIND, &[info + 0x24, f.at(-0x6c), 0, POINTER_EQUALS])
                        .i32()
                        == -1
                    && e.call(ARRAY_FIND, &[info + 0x34, f.at(-0x6c), 0, POINTER_EQUALS])
                        .i32()
                        == -1
                {
                    add_segment(e, segments, f.at(-0x78), current, node_index, true);
                    current = node_index.wrapping_add(1);
                }
                node_index = node_index.wrapping_add(1);
            }
            add_segment(e, segments, f.at(-0x48), current, end, true);
            start = end.wrapping_add(1);
        }
        e.call(BOOL_SCRAP_ARRAY_DESTRUCT, &args![flags]);
        true
    })
}

// Typed from 006ca850
/// Builds the current nodes of the loaded virtual nodes segment by segment (`006ca500`): a
/// segment with navmeshes through `006cb950`, one without (or one whose build failed) through
/// `006cec40`. Unless the request's byte +0xA1 is set (`006caa20`), two navmesh segments in a
/// row mark the solution incomplete and fail, and so does a failed navmesh segment. The word
/// argument is not read.
pub fn build_segments(e: &mut Engine, this: Ptr<PathBuilder>, _unused_1: u32) -> bool {
    with_frame(e, 0x48, |e, f| {
        let segments = f.at(-0x24);
        let heap = scrap_heap(e, this);
        e.call(SEGMENT_SCRAP_ARRAY_CONSTRUCT, &args![segments, 0, 0, heap]);
        if !typed_call!(FAMILY, 0x006c_a500, split_segments(e, this, segments)) {
            e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT, &args![segments]);
            return false;
        }
        let req = request(e, this);
        let lenient = typed_call!(
            FAMILY,
            0x006c_aa20,
            super::builder_accessors::request_byte_a1(e, req)
        );
        array_size(e, segments);
        let sol = solution(e, this);
        let mut index = 0u32;
        while index < array_size(e, segments) {
            let mut built = false;
            let segment = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(segments), index)
            );
            if e.mem.u8(segment + 8) != 0 {
                if index > 0 {
                    let previous = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(segments), index - 1)
                    );
                    if e.mem.u8(previous + 8) != 0 && !lenient {
                        typed_call!(
                            FAMILY,
                            0x006c_9fa0,
                            super::builder_accessors::set_incomplete(e, sol, 1u8)
                        );
                        e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT, &args![segments]);
                        return false;
                    }
                }
                let (first, last) = (e.mem.u32(segment), e.mem.u32(segment + 4));
                built = typed_call!(
                    FAMILY,
                    0x006c_b950,
                    super::builder_path::build_segment(e, this, first, last)
                );
                if !built && !lenient {
                    e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT, &args![segments]);
                    return false;
                }
            }
            if !built {
                let (first, last) = (e.mem.u32(segment), e.mem.u32(segment + 4));
                if !typed_call!(
                    FAMILY,
                    0x006c_ec40,
                    super::builder_path::build_plain_segment(e, this, first, last)
                ) {
                    e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT, &args![segments]);
                    return false;
                }
            }
            index += 1;
        }
        e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT, &args![segments]);
        true
    })
}

/// The common end of `segment_start_location`: the node's location itself when its navmesh
/// info resolves and is valid, otherwise what the edge search (`006d4120`) gives (1: the
/// location, 2: the path to a valid triangle).
fn add_resolved_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    location: u32,
    out: u32,
    edges: u32,
    flag: bool,
) -> i32 {
    if !e
        .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0])
        .bool()
    {
        return 2;
    }
    if typed_call!(
        FAMILY,
        0x006d_d6a0,
        super::location::has_triangle(e, Ptr::new(location))
    ) {
        e.call(APPEND_LOCATION, &args![out, location]);
        return 1;
    }
    match e.call(FIND_EDGES, &args![location, 10, edges]).i32() {
        1 => {
            e.call(APPEND_LOCATION, &args![out, location]);
            1
        }
        2 => typed_call!(
            FAMILY,
            0x006c_b050,
            build_path_to_valid_nav_mesh_triangle(e, this, location, out, flag, edges)
        ),
        _ => 2,
    }
}

// Typed from 006caa40
/// Finds the start location of the segment that begins at virtual node `index` and appends it
/// to `out`: when the path is not an update and the node is not the first, a location on the
/// edge between the previous node and this one (`006cde50`; for the first loaded node only
/// when the previous one has bit 1, otherwise when this one lacks it); otherwise the node's
/// own location (`add_resolved_location`), with `edges` for the edge search. Returns 1 on
/// success, 2 on failure, or what `BuildPathToValidNavMeshTriangle` returns.
pub fn segment_start_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: i32,
    out: u32,
    edges: u32,
) -> i32 {
    with_frame(e, 0x80, |e, f| {
        let sol = solution(e, this);
        let node = virtual_node(e, sol, index as u32);
        if index != 0 && e.get(this, PathBuilder::path_update) == 0 {
            let previous = virtual_node(e, sol, index.wrapping_sub(1) as u32);
            let first_loaded = e.call(SOLUTION_FIRST_LOADED, &args![sol]).u32() as i32;
            let local = if index > first_loaded {
                if typed_call!(FAMILY, 0x006c_ac70, node_has_flag_2(e, previous)) {
                    Some(f.at(-0x3c))
                } else {
                    None
                }
            } else if !typed_call!(FAMILY, 0x006c_ac70, node_has_flag_2(e, node)) {
                Some(f.at(-0x64))
            } else {
                None
            };
            if let Some(location) = local {
                typed_call!(
                    FAMILY,
                    0x006d_cbb0,
                    super::location::new(e, Ptr::new(location))
                );
                if typed_call!(
                    FAMILY,
                    0x006c_de50,
                    super::builder_detail::entry_location(e, this, previous, node, location)
                ) {
                    e.call(APPEND_LOCATION, &args![out, location]);
                    e.call(LOCATION_DESTRUCT, &args![location]);
                    return 1;
                }
                e.call(LOCATION_DESTRUCT, &args![location]);
            }
        }
        if !typed_call!(FAMILY, 0x006c_ac70, node_has_flag_2(e, node)) {
            return 2;
        }
        let location = node_location(e, node);
        add_resolved_location(e, this, location, out, edges, true)
    })
}

// Typed from 006cac90
/// Finds the end location of the segment that ends at virtual node `index` and appends it to
/// `out`: unless the node is the last virtual node, a location on the edge to the next node
/// (`006ce2d0`, also stored in the node; before the last loaded node only when the next one
/// has bit 1, otherwise when this one is not a door node). Otherwise the node's own location;
/// when the edge search (`006d4120`) returns 2, the first edge point within the target radius
/// (planar) and the height limits becomes the location, and without one the path to a valid
/// triangle is built. Returns 1 on success, 2 on failure.
pub fn segment_end_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: i32,
    out: u32,
    edges: u32,
) -> i32 {
    with_frame(e, 0xd0, |e, f| {
        let sol = solution(e, this);
        let node = virtual_node(e, sol, index as u32);
        let count = e.call(0x005a_4320, &args![sol]).u32();
        if index != count.wrapping_sub(1) as i32 {
            let next = virtual_node(e, sol, index.wrapping_add(1) as u32);
            let last_loaded = typed_call!(
                FAMILY,
                0x0044_1110,
                super::location::world_space(e, Ptr::<PathingLocation>::new(sol))
            ) as i32;
            let local = if index < last_loaded {
                if typed_call!(FAMILY, 0x006c_ac70, node_has_flag_2(e, next)) {
                    Some(f.at(-0x3c))
                } else {
                    None
                }
            } else if !typed_call!(
                FAMILY,
                0x006c_a0c0,
                super::builder_nodes::virtual_node_is_door(e, node)
            ) {
                Some(f.at(-0x64))
            } else {
                None
            };
            if let Some(location) = local {
                typed_call!(
                    FAMILY,
                    0x006d_cbb0,
                    super::location::new(e, Ptr::new(location))
                );
                if typed_call!(
                    FAMILY,
                    0x006c_e2d0,
                    super::builder_detail::exit_location(e, this, node, next, location)
                ) {
                    let node_loc = node_location(e, node);
                    typed_call!(
                        FAMILY,
                        0x006d_cce0,
                        super::location::assign(e, Ptr::new(node_loc), Ptr::new(location))
                    );
                    e.call(APPEND_LOCATION, &args![out, location]);
                    e.call(LOCATION_DESTRUCT, &args![location]);
                    return 1;
                }
                e.call(LOCATION_DESTRUCT, &args![location]);
            }
        }
        if !typed_call!(FAMILY, 0x006c_ac70, node_has_flag_2(e, node)) {
            return 2;
        }
        let location = node_location(e, node);
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0])
            .bool()
        {
            return 2;
        }
        if typed_call!(
            FAMILY,
            0x006d_d6a0,
            super::location::has_triangle(e, Ptr::new(location))
        ) {
            e.call(APPEND_LOCATION, &args![out, location]);
            return 1;
        }
        match e.call(FIND_EDGES, &args![location, 10, edges]).i32() {
            1 => {
                e.call(APPEND_LOCATION, &args![out, location]);
                1
            }
            2 => {
                let req = request(e, this);
                let mut edge_index = 0u32;
                while edge_index < array_size(e, edges) {
                    let edge = typed_call!(
                        FAMILY,
                        0x006c_ee10,
                        super::builder_arrays::edge_element(
                            e,
                            Ptr::<SimpleArray>::new(edges),
                            edge_index
                        )
                    );
                    let point = location_point(e, location, f.at(-0xb4));
                    typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(point),
                            Ptr::new(f.at(-0x78)),
                            Ptr::new(edge + EDGE_POINT)
                        )
                    );
                    let planar = f64::from(typed_call!(
                        FAMILY,
                        0x0059_5c80,
                        super::point::length_xy_squared(e, Ptr::new(f.at(-0x78)))
                    ));
                    let first = e.call(REQUEST_TARGET_RADIUS, &args![req]).f64();
                    let second = e.call(REQUEST_TARGET_RADIUS, &args![req]).f64();
                    let height = f64::from(e.mem.f32(f.at(-0x70)));
                    if second * first > planar
                        && height > e.global::<f64>(HEIGHT_LOW)
                        && height < e.global::<f64>(HEIGHT_HIGH)
                    {
                        let edge = typed_call!(
                            FAMILY,
                            0x006c_ee10,
                            super::builder_arrays::edge_element(
                                e,
                                Ptr::<SimpleArray>::new(edges),
                                edge_index
                            )
                        );
                        let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
                        let edge = typed_call!(
                            FAMILY,
                            0x006c_ee10,
                            super::builder_arrays::edge_element(
                                e,
                                Ptr::<SimpleArray>::new(edges),
                                edge_index
                            )
                        );
                        let info = e.mem.u32(edge);
                        let edge = typed_call!(
                            FAMILY,
                            0x006c_ee10,
                            super::builder_arrays::edge_element(
                                e,
                                Ptr::<SimpleArray>::new(edges),
                                edge_index
                            )
                        );
                        let local = f.at(-0xa0);
                        e.call(
                            LOCATION_CONSTRUCT_FROM_MESH_POINT,
                            &[local, edge + EDGE_POINT, info, triangle],
                        );
                        e.call(APPEND_LOCATION, &args![out, local]);
                        e.call(LOCATION_DESTRUCT, &args![local]);
                        return 1;
                    }
                    edge_index += 1;
                }
                typed_call!(
                    FAMILY,
                    0x006c_b050,
                    build_path_to_valid_nav_mesh_triangle(e, this, location, out, false, edges)
                )
            }
            _ => 2,
        }
    })
}

// Typed from 006cb3a0
/// `RayCastPathRequest::RayCastPathRequest` (Xbox PDB): constructs `StartLocation`,
/// `GoalLocation` and `Edges`; returns `this`.
pub fn ray_cast_request_new(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, Ptr::new(this + 0x08))
    );
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, Ptr::new(this + 0x30))
    );
    e.call(EDGE_ARRAY_CONSTRUCT, &args![this + 0x58]);
    this
}

// Typed from 006cb050
/// `PathBuilder::BuildPathToValidNavMeshTriangle` (Xbox PDB): with the ray-cast setting
/// (`011d7404`) on, runs the edge search (`006d4120`): 0 fails (2), 1 appends `location` (1), 2
/// ray-casts from the edges to the location, queued on the path manager when on the tasklet
/// thread, otherwise with a local `RayCastPathRequest` (type `!flag`) run until the search stops
/// returning 0; 1 copies the path's nodes into `out`. With the setting off, the closest point
/// on a navmesh triangle (`006cdb40`) is appended after `location`. Returns 1 or 2 (or the path
/// manager's result).
pub fn build_path_to_valid_nav_mesh_triangle(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    location: u32,
    out: u32,
    flag: bool,
    edges: u32,
) -> i32 {
    with_frame(e, 0x180, |e, f| {
        if setting_bool(e, SETTING_RAY_CAST) {
            match e.call(FIND_EDGES, &args![location, 10, edges]).i32() {
                0 => 2,
                1 => {
                    e.call(APPEND_LOCATION, &args![out, location]);
                    1
                }
                2 => {
                    if on_tasklet_thread(e) {
                        let manager = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
                        let req = request(e, this);
                        return typed_call!(
                            FAMILY,
                            0x006e_bbf0,
                            super::ray_query::get_ray_path_to_navmesh(
                                e,
                                Ptr::new(manager),
                                req,
                                Ptr::new(edges),
                                Ptr::new(location),
                                out,
                                u8::from(flag)
                            )
                        );
                    }
                    let ray_request = f.at(-0x7c);
                    typed_call!(FAMILY, 0x006c_b3a0, ray_cast_request_new(e, ray_request));
                    typed_call!(
                        FAMILY,
                        0x006d_cce0,
                        super::location::assign(
                            e,
                            Ptr::new(ray_request + 0x30),
                            Ptr::new(location)
                        )
                    );
                    let ray_request_ptr = Ptr::<RayCastPathRequest>::new(ray_request);
                    e.set(
                        ray_request_ptr,
                        RayCastPathRequest::e_type,
                        u32::from(!flag),
                    );
                    let req = request(e, this);
                    e.set(
                        ray_request_ptr,
                        RayCastPathRequest::initial_request,
                        Ptr::new(req),
                    );
                    e.call(EDGE_ARRAY_COPY_TO, &args![edges, ray_request + 0x58]);
                    let path = f.at(-0x12c);
                    let _: u32 = typed_call!(
                        FAMILY,
                        0x006c_b480,
                        super::builder_accessors::ray_cast_path_new(e, path)
                    );
                    let search = f.at(-0x114);
                    typed_call!(
                        FAMILY,
                        0x006e_61a0,
                        super::raycast::construct(e, Ptr::new(search))
                    );
                    let mut result = typed_call!(
                        FAMILY,
                        0x006e_6320,
                        super::raycast::build_path(
                            e,
                            Ptr::new(search),
                            Ptr::new(ray_request),
                            Ptr::<RayCastPath>::new(path)
                        )
                    ) as i32;
                    while result == 0 {
                        result = typed_call!(
                            FAMILY,
                            0x006e_6320,
                            super::raycast::build_path(
                                e,
                                Ptr::new(search),
                                Ptr::new(ray_request),
                                Ptr::<RayCastPath>::new(path)
                            )
                        ) as i32;
                    }
                    let built = if result == 1 {
                        e.call(LOCATION_ARRAY_COPY_TO, &args![path + 8, out]);
                        1
                    } else {
                        2
                    };
                    typed_call!(
                        FAMILY,
                        0x006e_62b0,
                        super::raycast::destruct(e, Ptr::new(search))
                    );
                    typed_call!(
                        FAMILY,
                        0x006c_b4a0,
                        super::builder_accessors::ray_cast_path_drop(e, path)
                    );
                    typed_call!(
                        FAMILY,
                        0x006c_b410,
                        super::builder_accessors::ray_cast_request_drop(e, ray_request)
                    );
                    built
                }
                _ => 2,
            }
        } else {
            let closest = f.at(-0x154);
            typed_call!(
                FAMILY,
                0x006d_cbb0,
                super::location::new(e, Ptr::new(closest))
            );
            let found = e.with_stack(PATHING_LOCATION_SIZE, |e, argument| {
                typed_call!(
                    FAMILY,
                    0x006d_cc40,
                    super::location::copy(
                        e,
                        argument.cast(),
                        Ptr::<PathingLocation>::new(location)
                    )
                );
                builder_detail::closest_triangle_point(e, this, argument.addr(), closest, flag)
            });
            let result = if found {
                e.call(APPEND_LOCATION, &args![out, location]);
                e.call(APPEND_LOCATION, &args![out, closest]);
                1
            } else {
                2
            };
            e.call(LOCATION_DESTRUCT, &args![closest]);
            result
        }
    })
}

// Typed from 006cb4c0
/// `PathBuilder::BuildStraightPathUsingRayCasts` (Xbox PDB): with the ray-cast setting
/// (`011d7404`) on, ray-casts from `start` to `goal` (queued on the path manager when on the
/// tasklet thread, otherwise one run of a type-2 `RayCastPathRequest`); on result 1 the path's
/// nodes are copied to `out`. Returns 1 on success, 2 otherwise (also with the setting off).
pub fn build_straight_path_using_ray_casts(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    out: u32,
) -> i32 {
    with_frame(e, 0x138, |e, f| {
        if !setting_bool(e, SETTING_RAY_CAST) {
            return 2;
        }
        if on_tasklet_thread(e) {
            let manager = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
            let req = request(e, this);
            return typed_call!(
                FAMILY,
                0x006e_bc20,
                super::ray_query::get_ray_path(
                    e,
                    Ptr::new(manager),
                    req,
                    Ptr::new(start),
                    Ptr::new(goal),
                    out
                )
            );
        }
        let ray_request = f.at(-0x74);
        typed_call!(FAMILY, 0x006c_b3a0, ray_cast_request_new(e, ray_request));
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(ray_request + 0x08), Ptr::new(start))
        );
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(e, Ptr::new(ray_request + 0x30), Ptr::new(goal))
        );
        let ray_request_ptr = Ptr::<RayCastPathRequest>::new(ray_request);
        e.set(ray_request_ptr, RayCastPathRequest::e_type, 2);
        let req = request(e, this);
        e.set(
            ray_request_ptr,
            RayCastPathRequest::initial_request,
            Ptr::new(req),
        );
        let path = f.at(-0x124);
        let _: u32 = typed_call!(
            FAMILY,
            0x006c_b480,
            super::builder_accessors::ray_cast_path_new(e, path)
        );
        let search = f.at(-0x10c);
        typed_call!(
            FAMILY,
            0x006e_61a0,
            super::raycast::construct(e, Ptr::new(search))
        );
        let result = typed_call!(
            FAMILY,
            0x006e_6320,
            super::raycast::build_path(
                e,
                Ptr::new(search),
                Ptr::new(ray_request),
                Ptr::<RayCastPath>::new(path)
            )
        ) as i32;
        let built = if result == 1 {
            e.call(LOCATION_ARRAY_COPY_TO, &args![path + 8, out]);
            1
        } else {
            2
        };
        typed_call!(
            FAMILY,
            0x006e_62b0,
            super::raycast::destruct(e, Ptr::new(search))
        );
        typed_call!(
            FAMILY,
            0x006c_b4a0,
            super::builder_accessors::ray_cast_path_drop(e, path)
        );
        typed_call!(
            FAMILY,
            0x006c_b410,
            super::builder_accessors::ray_cast_request_drop(e, ray_request)
        );
        built
    })
}

// Typed from 006cb6a0
/// Pulls the end of a segment onto the first edge of `edges`: the point of the edge closest to
/// virtual node `index` (`006b9c20`), accepted when it is within the target radius (planar) and
/// the height limits, is moved towards its triangle's centre and becomes the only location of
/// `out`.
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
pub fn pull_end_onto_edge(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: u32,
    edges: u32,
    out: u32,
) -> bool {
    with_frame(e, 0xe0, |e, f| {
        let first = typed_call!(
            FAMILY,
            0x006c_edf0,
            super::builder_arrays::first_edge(e, Ptr::<SimpleArray>::new(edges))
        );
        let edge = f.at(-0x40);
        typed_call!(FAMILY, 0x006c_b900, edge_copy(e, edge, first));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x18)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x28)));
        let holder = f.at(-0x1c);
        e.call(0x0042_fb00, &args![holder]);
        let info = e.mem.u32(edge);
        if typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::new(info), Ptr::new(holder))
        ) {
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
            let edge_index = e.mem.u32(edge + EDGE_INDEX);
            typed_call!(
                FAMILY,
                0x0068_f0c0,
                super::navmesh::edge_points(
                    e,
                    Ptr::new(navmesh),
                    triangle as u16,
                    edge_index as i32,
                    Ptr::new(f.at(-0x18)),
                    Ptr::new(f.at(-0x28))
                )
            );
            let sol = solution(e, this);
            let node = virtual_node(e, sol, index);
            let location = node_location(e, node);
            location_point(e, location, f.at(-0x58));
            typed_call!(
                FAMILY,
                0x006b_9c20,
                super::geometry::closest_on_segment(
                    e,
                    Ptr::new(f.at(-0x4c)),
                    Ptr::new(f.at(-0x58)),
                    Ptr::new(f.at(-0x18)),
                    Ptr::new(f.at(-0x28))
                )
            );
            let offset = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::new(f.at(-0x4c)),
                    Ptr::new(f.at(-0x98)),
                    Ptr::new(f.at(-0x58))
                )
            )
            .addr();
            let planar = f64::from(typed_call!(
                FAMILY,
                0x0059_5c80,
                super::point::length_xy_squared(e, Ptr::new(offset))
            ));
            let req = request(e, this);
            let first_radius = e.call(REQUEST_TARGET_RADIUS, &args![req]).f64();
            let second_radius = e.call(REQUEST_TARGET_RADIUS, &args![req]).f64();
            if second_radius * first_radius > planar {
                let offset = typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::new(f.at(-0x4c)),
                        Ptr::new(f.at(-0xa4)),
                        Ptr::new(f.at(-0x58))
                    )
                )
                .addr();
                let height = f64::from(e.mem.f32(offset + 8));
                if height > e.global::<f64>(HEIGHT_LOW) {
                    let offset = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::new(f.at(-0x4c)),
                            Ptr::new(f.at(-0xb0)),
                            Ptr::new(f.at(-0x58))
                        )
                    )
                    .addr();
                    let height = f64::from(e.mem.f32(offset + 8));
                    if height < e.global::<f64>(HEIGHT_HIGH) {
                        let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
                        let navmesh =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                        typed_call!(
                            FAMILY,
                            0x0055_8220,
                            super::navmesh::center(
                                e,
                                Ptr::new(navmesh),
                                Ptr::new(f.at(-0x64)),
                                triangle as u16
                            )
                        );
                        let weight = float_constant_bits(e, CENTER_WEIGHT);
                        let toward = typed_call!(
                            FAMILY,
                            0x0043_9ef0,
                            super::point::subtract(
                                e,
                                Ptr::new(f.at(-0x64)),
                                Ptr::new(f.at(-0xbc)),
                                Ptr::new(f.at(-0x4c))
                            )
                        )
                        .addr();
                        let scaled = e
                            .call(POINT3_TIMES_SCALAR, &[toward, f.at(-0xc8), weight])
                            .u32();
                        typed_call!(
                            FAMILY,
                            0x0063_c8a0,
                            super::point::add_to(e, Ptr::new(f.at(-0x4c)), Ptr::new(scaled))
                        );
                        typed_call!(
                            FAMILY,
                            0x006a_c010,
                            super::search::array_clear_sized(e, Ptr::<SimpleArray>::new(out), 0)
                        );
                        let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
                        let info = e.mem.u32(edge);
                        let local = f.at(-0x8c);
                        e.call(
                            LOCATION_CONSTRUCT_FROM_MESH_POINT,
                            &[local, f.at(-0x4c), info, triangle],
                        );
                        e.call(APPEND_LOCATION, &args![out, local]);
                        e.call(LOCATION_DESTRUCT, &args![local]);
                        e.call(0x0042_fa40, &args![holder]);
                        return true;
                    }
                }
            }
        }
        e.call(0x0042_fa40, &args![holder]);
        false
    })
}

// Typed from 006cb900
/// `NavMeshEdgeLocation` copy constructor: the edge handle (`006c4350`), then `Location`
/// (+0x0C); returns `this`.
pub fn edge_copy(e: &mut Engine, this: u32, source: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006c_4350,
        super::pov::mesh_edge_new(e, Ptr::<MeshEdge>::new(this), Ptr::<MeshEdge>::new(source))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this + 0xc));
    copy_point(e, this + 0xc, source + 0xc);
    this
}
