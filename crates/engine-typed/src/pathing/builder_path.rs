//! The `PathBuilder`'s segment builds: the navmesh segment between two virtual nodes
//! (`006cb950`), the navmesh part of it (`006cc5e0`), the plain segment (`006cec40`), and the
//! current node's teleport-door and door-flag setters (`006cc560`, `006cc5a0`).

use super::builder_build::{
    array_size, copy_point, location_point, node_location, request, solution, virtual_node,
    with_frame, Frame,
};
use super::layout::{PathingLocation, Point2, SimpleArray};
use super::pathbuilder::{PathBuilder, PathingSolution};
use super::{builder_detail, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Callees.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const EDGE_ARRAY_DESTRUCT: u32 = 0x006c_f230;
const EDGE_TRIANGLE: u32 = 0x4;
const LOCATION_ARRAY_CTOR: u32 = 0x006c_f180;
const LOCATION_ELEMENT: u32 = 0x0069_1750;
const POINT: u32 = 0x011f_426c;
const REQUEST_BYTE_A2: u32 = 0x006a_7980;
const SOLUTION_LAST_CURRENT_NODE: u32 = 0x006b_05a0;
const VIRTUAL_NODE_DOOR: u32 = 0x0055_b980;
const REQUEST_BYTE_99: u32 = 0x0050_5c00;
const REQUEST_BYTE_9B: u32 = 0x006a_9560;
const REQUEST_WORD_A8: u32 = 0x008c_dd90;
const SOLUTION_CURRENT_NODE_COUNT: u32 = 0x008b_6800;
const REFERENCE_LINKED_DOOR_POSITION: u32 = 0x0056_8fa0;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_SET_POSITION: u32 = 0x006d_d460;
const LOCATION_GET_BEST_NAVMESH_INFO: u32 = 0x006d_d540;
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
const EDGE_ARRAY_CONSTRUCT: u32 = 0x006c_f200;
const APPEND_LOCATION: u32 = 0x006c_f1b0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_FIND: u32 = 0x0071_9b20;
const WORD_ELEMENT: u32 = 0x0087_7a30;
const CLAMP_INTEGER: u32 = 0x0064_7ba0;
const CHECK_LINE_OF_SIGHT: u32 = 0x006d_7350;
const TRIANGLE_ARRAY_A_CONSTRUCT: u32 = 0x006c_f9a0;
const TRIANGLE_ARRAY_A_DESTRUCT: u32 = 0x006a_bdc0;
const TRIANGLE_ARRAY_C_CONSTRUCT: u32 = 0x006c_f9d0;
const TRIANGLE_ARRAY_C_DESTRUCT: u32 = 0x006a_bc30;
const LAST_TRIANGLE_HANDLE: u32 = 0x006b_31a0;
const NAVMESH_LIST_CONSTRUCT: u32 = 0x0042_f800;
const NAVMESH_LIST_DESTRUCT: u32 = 0x0042_f830;
const NEARBY_NAVMESHES_FILL: u32 = 0x006d_91d0;
const NAV_HOLDER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_HOLDER_RELEASE: u32 = 0x0042_fa40;
const NAVMESH_HOLDER_ARRAY_ADD: u32 = 0x0042_f850;
const NAVMESH_HOLDER_ARRAY_CLEAR: u32 = 0x0042_f9c0;
const HOLDER_EQUALS: u32 = 0x0042_ff10;
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SETTING_DIRECT_LINE: u32 = 0x011d_73d8;
const SETTING_RADIUS: u32 = 0x011d_6ef0;

/// The point the game passes with every node it appends (`0069f920`).
/// `double`: factor on the two end gaps.
const GAP_FACTOR: u32 = 0x0101_1590;
/// `double`: span below which a straight path is tried.
const SHORT_SPAN: u32 = 0x0102_8338;
/// `double`: actor radius above which large-creature rules apply.
/// The `NavMeshEdgeLocation`'s point offset (+0x0C), triangle (+4).
const EDGE_POINT: u32 = 0xc;
/// The builder's `DetailedPathInfos` (+0x14) and `DetailedPathMeshes` (+0x24) offsets.
const DETAILED_INFOS: u32 = 0x14;
const DETAILED_MESHES: u32 = 0x24;

/// `00408d60` on a bool setting, then the byte at the returned address.
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    let value = e.call(SETTING_BOOL_ADDRESS, &args![setting]).u32();
    e.mem.u8(value) != 0
}

/// The address of element `index` of a 4-byte array (`00877a30`): the navmesh holder itself, which
/// the finds, the add and `00559450` take by address.
fn element_slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    e.call(WORD_ELEMENT, &args![array, index]).u32()
}

/// The door step after a segment's nodes: a door virtual node `last` passes its door to the
/// last current node (`PathingNode::SetTeleportDoor`); otherwise when the next virtual node is
/// in the same worldspace (non-null), its location is appended and the last current node gets
/// the door flag (`006cc5a0`).
fn link_segment_end(e: &mut Engine, solution: u32, last: u32) {
    let node = virtual_node(e, solution, last);
    if typed_call!(
        FAMILY,
        0x006c_a0c0,
        super::builder_nodes::virtual_node_is_door(e, node)
    ) {
        let door = e.call(VIRTUAL_NODE_DOOR, &args![node]).u32();
        let current = e.call(SOLUTION_LAST_CURRENT_NODE, &args![solution]).u32();
        typed_call!(FAMILY, 0x006c_c560, set_teleport_door(e, current, door));
        return;
    }
    let location = node_location(e, node);
    if typed_call!(
        FAMILY,
        0x0044_1110,
        super::location::world_space(e, Ptr::<PathingLocation>::new(location))
    ) == 0
    {
        return;
    }
    if e.call(0x005a_4320, &args![solution]).u32() <= last.wrapping_add(1) {
        return;
    }
    let next = virtual_node(e, solution, last.wrapping_add(1));
    let next_location = node_location(e, next);
    let next_space = typed_call!(
        FAMILY,
        0x0044_1110,
        super::location::world_space(e, Ptr::<PathingLocation>::new(next_location))
    );
    let location = node_location(e, node);
    if next_space
        != typed_call!(
            FAMILY,
            0x0044_1110,
            super::location::world_space(e, Ptr::<PathingLocation>::new(location))
        )
    {
        return;
    }
    let next = virtual_node(e, solution, last.wrapping_add(1));
    let next_location = node_location(e, next);
    typed_call!(
        FAMILY,
        0x0069_f920,
        super::pov_search_misc::append_node(e, Ptr::new(solution), next_location, POINT)
    );
    let current = e.call(SOLUTION_LAST_CURRENT_NODE, &args![solution]).u32();
    typed_call!(FAMILY, 0x006c_c5a0, set_door_flag(e, current, true));
}

/// Appends every location of `locations`, in order, as a current node.
fn add_location_nodes(e: &mut Engine, solution: u32, locations: u32) {
    let mut index = 0u32;
    while index < array_size(e, locations) {
        let location = e.call(LOCATION_ELEMENT, &args![locations, index]).u32();
        typed_call!(
            FAMILY,
            0x0069_f920,
            super::pov_search_misc::append_node(e, Ptr::new(solution), location, POINT)
        );
        index += 1;
    }
}

/// The four arrays of `build_segment`, destroyed in the game's order.
#[derive(Clone, Copy)]
struct SegmentArrays {
    start_edges: u32,
    start_locations: u32,
    end_edges: u32,
    end_locations: u32,
}

impl SegmentArrays {
    fn destroy(self, e: &mut Engine) {
        typed_call!(
            FAMILY,
            0x006a_bfc0,
            super::search::location_array_drop(e, Ptr::<SimpleArray>::new(self.end_locations))
        );
        e.call(EDGE_ARRAY_DESTRUCT, &args![self.end_edges]);
        typed_call!(
            FAMILY,
            0x006a_bfc0,
            super::search::location_array_drop(e, Ptr::<SimpleArray>::new(self.start_locations))
        );
        e.call(EDGE_ARRAY_DESTRUCT, &args![self.start_edges]);
    }
}

/// The planar distance from edge 0 of `edges` to virtual node `index` (`00589850`), or 0 when
/// `edges` is empty.
fn edge_gap(
    e: &mut Engine,
    solution: u32,
    edges: u32,
    index: u32,
    f: Frame,
    slots: [i32; 3],
) -> f32 {
    if e.call(ARRAY_IS_EMPTY, &args![edges]).bool() {
        return 0.0;
    }
    let edge = typed_call!(
        FAMILY,
        0x006c_ee10,
        super::builder_arrays::edge_element(e, Ptr::<SimpleArray>::new(edges), 0)
    );
    copy_point(e, f.at(slots[0]), edge + EDGE_POINT);
    let node = virtual_node(e, solution, index);
    let location = node_location(e, node);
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
    typed_call!(
        FAMILY,
        0x0058_9850,
        super::point::length_2d(e, Ptr::<Point2>::new(offset))
    )
}

// Native for 006cb950, not registered until a test reaches its main paths.
/// Builds the current nodes of a navmesh segment from virtual node `first` to `last`: the
/// start locations (`006caa40`) and end locations (`006cac90`); with a short span (shorter than
/// the end gaps times a factor, or a failed end that is closer than the short-span limit) a
/// straight ray-cast path is tried first. Otherwise the start locations, the navmesh path
/// (`006cc5e0`) and the end locations (reversed) are appended, with a pulled end point
/// (`006cb6a0`) when the end failed; a navmesh path that fails with 2 retries the straight path
/// when the span is short and the radius setting (`011d6ef0`) is above the actor radius and the
/// line of sight is blocked. Returns whether the solution is complete.
pub fn build_segment(e: &mut Engine, this: Ptr<PathBuilder>, first: u32, last: u32) -> bool {
    with_frame(e, 0x160, |e, f| {
        let arrays = SegmentArrays {
            start_edges: f.at(-0x44),
            start_locations: f.at(-0x54),
            end_edges: f.at(-0x64),
            end_locations: f.at(-0x2c),
        };
        e.call(EDGE_ARRAY_CONSTRUCT, &args![arrays.start_edges]);
        e.call(LOCATION_ARRAY_CTOR, &args![arrays.start_locations]);
        let start_result = e
            .call(
                0x006c_aa40,
                &args![
                    this,
                    first as i32,
                    arrays.start_locations,
                    arrays.start_edges
                ],
            )
            .i32();
        e.call(EDGE_ARRAY_CONSTRUCT, &args![arrays.end_edges]);
        e.call(LOCATION_ARRAY_CTOR, &args![arrays.end_locations]);
        let end_result = e
            .call(
                0x006c_ac90,
                &args![this, last as i32, arrays.end_locations, arrays.end_edges],
            )
            .i32();
        if start_result == 0 || end_result == 0 {
            arrays.destroy(e);
            return false;
        }
        let sol = solution(e, this);
        let req = request(e, this);
        let start_gap = edge_gap(e, sol, arrays.start_edges, first, f, [-0x74, -0xf8, -0x104]);
        let end_gap = edge_gap(e, sol, arrays.end_edges, last, f, [-0x80, -0x110, -0x11c]);
        let node = virtual_node(e, sol, last);
        let location = node_location(e, node);
        let end_point = location_point(e, location, f.at(-0x134));
        let node = virtual_node(e, sol, first);
        let location = node_location(e, node);
        let start_point = location_point(e, location, f.at(-0x128));
        let offset = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(start_point),
                Ptr::new(f.at(-0x140)),
                Ptr::new(end_point)
            )
        )
        .addr();
        let span = f64::from(typed_call!(
            FAMILY,
            0x0058_9850,
            super::point::length_2d(e, Ptr::<Point2>::new(offset))
        ));
        let mut straight = false;
        let limit = (f64::from(start_gap) + f64::from(end_gap)) * e.global::<f64>(GAP_FACTOR);
        if span < limit {
            straight = true;
        }
        if (start_result == 2 || end_result == 2) && span < e.global::<f64>(SHORT_SPAN) {
            straight = true;
        }
        if straight {
            let path = f.at(-0x94);
            e.call(LOCATION_ARRAY_CTOR, &args![path]);
            let node = virtual_node(e, sol, last);
            let goal = node_location(e, node);
            let node = virtual_node(e, sol, first);
            let start = node_location(e, node);
            match typed_call!(
                FAMILY,
                0x006c_b4c0,
                super::builder_segments::build_straight_path_using_ray_casts(
                    e, this, start, goal, path
                )
            ) {
                0 => {
                    typed_call!(
                        FAMILY,
                        0x006a_bfc0,
                        super::search::location_array_drop(e, Ptr::<SimpleArray>::new(path))
                    );
                    arrays.destroy(e);
                    return false;
                }
                1 => {
                    add_location_nodes(e, sol, path);
                    link_segment_end(e, sol, last);
                    typed_call!(
                        FAMILY,
                        0x006a_bfc0,
                        super::search::location_array_drop(e, Ptr::<SimpleArray>::new(path))
                    );
                    arrays.destroy(e);
                    return true;
                }
                _ => {
                    typed_call!(
                        FAMILY,
                        0x006a_bfc0,
                        super::search::location_array_drop(e, Ptr::<SimpleArray>::new(path))
                    );
                }
            }
        }
        if start_result == 2 {
            arrays.destroy(e);
            return false;
        }
        if end_result == 2 {
            if e.call(ARRAY_IS_EMPTY, &args![arrays.end_edges]).bool() {
                arrays.destroy(e);
                return false;
            }
            if !typed_call!(
                FAMILY,
                0x006c_b6a0,
                super::builder_segments::pull_end_onto_edge(
                    e,
                    this,
                    last,
                    arrays.end_edges,
                    arrays.end_locations
                )
            ) {
                typed_call!(
                    FAMILY,
                    0x006c_9fa0,
                    super::builder_accessors::set_incomplete(e, sol, 1u8)
                );
            }
            let edge = typed_call!(
                FAMILY,
                0x006c_edf0,
                super::builder_arrays::first_edge(e, Ptr::<SimpleArray>::new(arrays.end_edges))
            );
            let triangle = u32::from(e.mem.u16(edge + EDGE_TRIANGLE));
            let edge = typed_call!(
                FAMILY,
                0x006c_edf0,
                super::builder_arrays::first_edge(e, Ptr::<SimpleArray>::new(arrays.end_edges))
            );
            let info = e.mem.u32(edge);
            let edge = typed_call!(
                FAMILY,
                0x006c_edf0,
                super::builder_arrays::first_edge(e, Ptr::<SimpleArray>::new(arrays.end_edges))
            );
            let local = f.at(-0xc4);
            e.call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, edge + EDGE_POINT, info, triangle],
            );
            e.call(APPEND_LOCATION, &args![arrays.end_locations, local]);
            e.call(LOCATION_DESTRUCT, &args![local]);
        }
        let mut index = 0u32;
        while index < array_size(e, arrays.start_locations).wrapping_sub(1) {
            let location = e
                .call(LOCATION_ELEMENT, &args![arrays.start_locations, index])
                .u32();
            typed_call!(
                FAMILY,
                0x0069_f920,
                super::pov_search_misc::append_node(e, Ptr::new(sol), location, POINT)
            );
            index += 1;
        }
        let end_location = typed_call!(
            FAMILY,
            0x006c_edd0,
            super::builder_arrays::last_location(e, arrays.end_locations)
        );
        let start_location = typed_call!(
            FAMILY,
            0x006c_edd0,
            super::builder_arrays::last_location(e, arrays.start_locations)
        );
        match e
            .call(
                0x006c_c5e0,
                &args![this, start_location, end_location, first, last],
            )
            .i32()
        {
            0 => {
                if !e.call(ARRAY_IS_EMPTY, &args![arrays.end_locations]).bool() {
                    let mut index = (array_size(e, arrays.end_locations) as i32).wrapping_sub(1);
                    while index >= 0 {
                        let location = e
                            .call(LOCATION_ELEMENT, &args![arrays.end_locations, index as u32])
                            .u32();
                        typed_call!(
                            FAMILY,
                            0x0069_f920,
                            super::pov_search_misc::append_node(e, Ptr::new(sol), location, POINT)
                        );
                        index -= 1;
                    }
                }
                link_segment_end(e, sol, last);
                let complete = typed_call!(
                    FAMILY,
                    0x006b_05d0,
                    super::search::byte_at_40(e, Ptr::new(sol))
                ) == 0;
                arrays.destroy(e);
                complete
            }
            1 => {
                typed_call!(
                    FAMILY,
                    0x006c_9fa0,
                    super::builder_accessors::set_incomplete(e, sol, 1u8)
                );
                arrays.destroy(e);
                false
            }
            2 => {
                if span < e.global::<f64>(SHORT_SPAN) {
                    let radius = typed_call!(
                        FAMILY,
                        0x0069_ef80,
                        super::search::request_radius(e, Ptr::new(req))
                    );
                    let setting = e.call(SETTING_FLOAT_ADDRESS, &args![SETTING_RADIUS]).u32();
                    if f64::from(e.mem.f32(setting)) > radius {
                        let node = virtual_node(e, sol, last);
                        let goal = node_location(e, node);
                        let node = virtual_node(e, sol, first);
                        let start = node_location(e, node);
                        if e.call(CHECK_LINE_OF_SIGHT, &args![start, goal, 0, 0])
                            .bool()
                        {
                            arrays.destroy(e);
                            return false;
                        }
                        let path = f.at(-0xdc);
                        e.call(LOCATION_ARRAY_CTOR, &args![path]);
                        let node = virtual_node(e, sol, last);
                        let goal = node_location(e, node);
                        let node = virtual_node(e, sol, first);
                        let start = node_location(e, node);
                        if typed_call!(
                            FAMILY,
                            0x006c_b4c0,
                            super::builder_segments::build_straight_path_using_ray_casts(
                                e, this, start, goal, path
                            )
                        ) != 1
                        {
                            typed_call!(
                                FAMILY,
                                0x006a_bfc0,
                                super::search::location_array_drop(
                                    e,
                                    Ptr::<SimpleArray>::new(path)
                                )
                            );
                            arrays.destroy(e);
                            return false;
                        }
                        typed_call!(
                            FAMILY,
                            0x006c_9fa0,
                            super::builder_accessors::set_incomplete(e, sol, 0u8)
                        );
                        add_location_nodes(e, sol, path);
                        let complete = typed_call!(
                            FAMILY,
                            0x006b_05d0,
                            super::search::byte_at_40(e, Ptr::new(sol))
                        ) == 0;
                        typed_call!(
                            FAMILY,
                            0x006a_bfc0,
                            super::search::location_array_drop(e, Ptr::<SimpleArray>::new(path))
                        );
                        arrays.destroy(e);
                        return complete;
                    }
                }
                arrays.destroy(e);
                false
            }
            _ => {
                arrays.destroy(e);
                false
            }
        }
    })
}

// Typed from 006cc560
/// `PathingNode::SetTeleportDoor` (Xbox PDB): stores the door in `pDoorRef` (+0x38), moves
/// `Location` to the door's linked position and sets flag bits 0 and 1.
pub fn set_teleport_door(e: &mut Engine, this: u32, door: u32) {
    e.mem.set_u32(this + 0x38, door);
    let door = e.mem.u32(this + 0x38);
    let position = e.call(REFERENCE_LINKED_DOOR_POSITION, &args![door]).u32();
    e.call(LOCATION_SET_POSITION, &args![this + 4, position]);
    let flags = e.mem.u32(this);
    e.mem.set_u32(this, flags | 3);
}

// Typed from 006cc5a0
/// Sets (`value`) or clears bit 2 (`4`) of the node's `iFlags`.
pub fn set_door_flag(e: &mut Engine, this: u32, value: bool) {
    let flags = e.mem.u32(this);
    let flags = if value {
        flags | 4
    } else {
        flags & 0xffff_fffb
    };
    e.mem.set_u32(this, flags);
}

/// The per-attempt locals of `build_navmesh_part`, destroyed in the game's order.
#[derive(Clone, Copy)]
struct AttemptLocals {
    path_triangles: u32,
    extra_triangles: u32,
    start_copy: u32,
    goal_copy: u32,
}

impl AttemptLocals {
    fn destroy(self, e: &mut Engine) {
        e.call(LOCATION_DESTRUCT, &args![self.goal_copy]);
        e.call(LOCATION_DESTRUCT, &args![self.start_copy]);
        e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![self.extra_triangles]);
        e.call(TRIANGLE_ARRAY_C_DESTRUCT, &args![self.path_triangles]);
    }
}

/// Removes current nodes until there are `count` again (`006c9350`).
fn trim_current_nodes(e: &mut Engine, solution: u32, count: u32) {
    while e.call(SOLUTION_CURRENT_NODE_COUNT, &args![solution]).u32() != count {
        typed_call!(
            FAMILY,
            0x006c_9350,
            super::pathbuilder::remove_last_current_node(e, Ptr::<PathingSolution>::new(solution))
        );
    }
}

/// Collects the navmeshes of the virtual nodes into `DetailedPathMeshes` and their infos into
/// `DetailedPathInfos` (the start of `build_navmesh_part`).
fn collect_path_meshes(e: &mut Engine, this: Ptr<PathBuilder>, solution: u32, f: Frame) {
    let infos = this.addr() + DETAILED_INFOS;
    let meshes = this.addr() + DETAILED_MESHES;
    let mut index = 0u32;
    while index < e.call(0x005a_4320, &args![solution]).u32() {
        let holder = f.at(-0x2c);
        e.call(NAV_HOLDER_CONSTRUCT, &args![holder]);
        let node = virtual_node(e, solution, index);
        let location = node_location(e, node);
        if typed_call!(
            FAMILY,
            0x006d_d610,
            super::location::mesh(e, Ptr::new(location), Ptr::new(holder))
        ) {
            e.call(NAVMESH_HOLDER_ARRAY_ADD, &args![meshes, holder]);
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            e.mem.set_u32(f.at(-0x140), info);
            e.call(0x007c_b2e0, &args![infos, f.at(-0x140)]);
        }
        e.call(NAV_HOLDER_RELEASE, &args![holder]);
        index += 1;
    }
}

/// The second attempt of `build_navmesh_part` first adds the nearby navmeshes (`006d91d0`)
/// that are not in `DetailedPathMeshes` yet.
fn add_nearby_meshes(e: &mut Engine, this: Ptr<PathBuilder>, f: Frame) {
    let infos = this.addr() + DETAILED_INFOS;
    let meshes = this.addr() + DETAILED_MESHES;
    let list = f.at(-0xb4);
    e.call(NAVMESH_LIST_CONSTRUCT, &args![list]);
    e.call(NEARBY_NAVMESHES_FILL, &args![list]);
    let mut index = 0u32;
    while index < array_size(e, list) {
        let item = element_slot(e, list, index);
        if e.call(ARRAY_FIND, &args![meshes, item, 0, HOLDER_EQUALS])
            .i32()
            == -1
        {
            let item = element_slot(e, list, index);
            e.call(NAVMESH_HOLDER_ARRAY_ADD, &args![meshes, item]);
            let item = element_slot(e, list, index);
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            let info = typed_call!(
                FAMILY,
                0x0068_efb0,
                super::navmesh::info(e, Ptr::new(navmesh))
            );
            e.mem.set_u32(f.at(-0x144), info);
            e.call(0x007c_b2e0, &args![infos, f.at(-0x144)]);
        }
        index += 1;
    }
    e.call(NAVMESH_LIST_DESTRUCT, &args![list]);
}

/// Where `reaches_goal_node` takes its point from: a location, or a node whose location it
/// fetches after the goal's.
#[derive(Clone, Copy)]
enum PointSource {
    Location(u32),
    Node(u32),
}

/// Whether the point of `source` is within reach of the virtual node `goal_node`.
fn reaches_goal_node(
    e: &mut Engine,
    request: u32,
    goal_node: u32,
    source: PointSource,
    goal_out: u32,
    point_out: u32,
    offset: u32,
) -> bool {
    let location = node_location(e, goal_node);
    let goal_point = location_point(e, location, goal_out);
    let point_location = match source {
        PointSource::Location(location) => location,
        PointSource::Node(node) => node_location(e, node),
    };
    let point = location_point(e, point_location, point_out);
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(e, Ptr::new(point), Ptr::new(offset), Ptr::new(goal_point))
    );
    let reach = builder_detail::node_reach(e, request, goal_node);
    builder_detail::within_reach(e, reach, offset)
}

// Native for 006cc5e0, not registered until a test reaches its main paths.
/// Builds the navmesh part of a segment between the locations `start` and `goal` (virtual
/// nodes `first` to `last`). With the direct-line setting (`011d73d8`) on, no avoid nodes and
/// the request bytes +0x99 and +0xA2 clear, a free straight line (`006cd1f0`) ends it (0).
/// Otherwise the navmeshes of the path are collected and up to the request's word +0xA8
/// (clamped to 1..10) attempts are made: the navmesh search (`006cd670`; on failure the end of
/// the triangles found becomes the goal, when it reaches the goal node or later attempts
/// allow it), then the smoothing (`006cd8a0`). Returns 1 when the solution was marked
/// incomplete, 0 when not, 2 on failure.
pub fn build_navmesh_part(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    first: u32,
    last: u32,
) -> i32 {
    with_frame(e, 0x1b0, |e, f| {
        let req = request(e, this);
        let sol = solution(e, this);
        if setting_bool(e, SETTING_DIRECT_LINE)
            && typed_call!(
                FAMILY,
                0x0069_e390,
                super::search::first_word_at_94(e, Ptr::new(req))
            ) == 0
            && !e.call(REQUEST_BYTE_99, &args![req]).bool()
            && !e.call(REQUEST_BYTE_A2, &args![req]).bool()
            && typed_call!(
                FAMILY,
                0x006c_d1f0,
                super::builder_detail::direct_line(e, this, start, goal)
            )
        {
            return 0;
        }
        let search_triangles = f.at(-0x20);
        e.call(
            TRIANGLE_ARRAY_A_CONSTRUCT,
            &args![search_triangles, 0x20, 0],
        );
        let mut incomplete = false;
        let tries = f.at(-0x24);
        let value = e.call(REQUEST_WORD_A8, &args![req]).u32();
        e.mem.set_u32(tries, value);
        e.call(CLAMP_INTEGER, &args![tries, 1, 10]);
        e.call(ARRAY_CLEAR, &args![this.addr() + DETAILED_INFOS, 0]);
        e.call(
            NAVMESH_HOLDER_ARRAY_CLEAR,
            &args![this.addr() + DETAILED_MESHES, 0],
        );
        collect_path_meshes(e, this, sol, f);
        let locals = AttemptLocals {
            path_triangles: f.at(-0xa0),
            extra_triangles: f.at(-0x68),
            start_copy: f.at(-0x58),
            goal_copy: f.at(-0x90),
        };
        let mut attempt = 0i32;
        while attempt < e.mem.i32(tries) {
            if attempt == 1 {
                add_nearby_meshes(e, this, f);
            }
            e.call(
                TRIANGLE_ARRAY_C_CONSTRUCT,
                &args![locals.path_triangles, 0x20, 0],
            );
            e.call(
                TRIANGLE_ARRAY_A_CONSTRUCT,
                &args![locals.extra_triangles, 0x20, 0],
            );
            typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, Ptr::new(locals.start_copy), Ptr::new(start))
            );
            typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, Ptr::new(locals.goal_copy), Ptr::new(goal))
            );
            if !typed_call!(
                FAMILY,
                0x006c_d670,
                super::builder_detail::run_navmesh_search(
                    e,
                    this,
                    start,
                    goal,
                    search_triangles,
                    locals.path_triangles,
                    locals.extra_triangles,
                    first,
                    last,
                )
            ) {
                if e.call(ARRAY_IS_EMPTY, &args![locals.path_triangles]).bool() && attempt >= 1 {
                    locals.destroy(e);
                    e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
                    return 2;
                }
                if e.call(ARRAY_IS_EMPTY, &args![locals.path_triangles]).bool() {
                    locals.destroy(e);
                    attempt += 1;
                    continue;
                }
                let handle = e
                    .call(LAST_TRIANGLE_HANDLE, &args![locals.path_triangles])
                    .u32();
                let triangle = u32::from(e.mem.u16(handle + 4));
                let navmesh = e.mem.u32(handle);
                let info = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::new(navmesh))
                );
                let center = typed_call!(
                    FAMILY,
                    0x006a_6eb0,
                    super::search::location_center(e, Ptr::new(handle), Ptr::new(f.at(-0x154)))
                )
                .addr();
                let reached_end = f.at(-0xe4);
                e.call(
                    LOCATION_CONSTRUCT_FROM_MESH_POINT,
                    &[reached_end, center, info, triangle],
                );
                if typed_call!(
                    FAMILY,
                    0x0044_1110,
                    super::location::world_space(e, Ptr::<PathingLocation>::new(sol))
                ) == last
                {
                    let goal_node = virtual_node(e, sol, last);
                    if reaches_goal_node(
                        e,
                        req,
                        goal_node,
                        PointSource::Location(reached_end),
                        f.at(-0x16c),
                        f.at(-0x160),
                        f.at(-0xf8),
                    ) {
                        if !e.call(REQUEST_BYTE_9B, &args![req]).bool() {
                            e.call(LOCATION_DESTRUCT, &args![reached_end]);
                            locals.destroy(e);
                            e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
                            return 2;
                        }
                        if !typed_call!(
                            FAMILY,
                            0x006c_a0c0,
                            super::builder_nodes::virtual_node_is_door(e, goal_node)
                        ) {
                            incomplete = true;
                            typed_call!(
                                FAMILY,
                                0x006c_9fa0,
                                super::builder_accessors::set_incomplete(e, sol, 1u8)
                            );
                        }
                    } else if attempt == 0 {
                        e.call(LOCATION_DESTRUCT, &args![reached_end]);
                        locals.destroy(e);
                        attempt += 1;
                        continue;
                    } else {
                        incomplete = true;
                        typed_call!(
                            FAMILY,
                            0x006c_9fa0,
                            super::builder_accessors::set_incomplete(e, sol, 1u8)
                        );
                    }
                } else {
                    incomplete = true;
                    typed_call!(
                        FAMILY,
                        0x006c_9fa0,
                        super::builder_accessors::set_incomplete(e, sol, 1u8)
                    );
                }
                if !e.call(REQUEST_BYTE_9B, &args![req]).bool() {
                    e.call(LOCATION_DESTRUCT, &args![reached_end]);
                    locals.destroy(e);
                    e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
                    return 2;
                }
                typed_call!(
                    FAMILY,
                    0x006d_cce0,
                    super::location::assign(e, Ptr::new(locals.goal_copy), Ptr::new(reached_end))
                );
                e.call(LOCATION_DESTRUCT, &args![reached_end]);
            }
            let node_count = e.call(SOLUTION_CURRENT_NODE_COUNT, &args![sol]).u32();
            if typed_call!(
                FAMILY,
                0x006c_d8a0,
                super::builder_detail::smooth(
                    e,
                    this,
                    locals.start_copy,
                    locals.goal_copy,
                    search_triangles,
                    locals.path_triangles,
                    locals.extra_triangles,
                )
            ) {
                locals.destroy(e);
                break;
            }
            let tries_now = e.mem.i32(tries);
            if attempt == tries_now.wrapping_sub(1)
                && typed_call!(
                    FAMILY,
                    0x006c_d1d0,
                    super::builder_run::request_byte_0xa3(e, req)
                )
            {
                incomplete = true;
                typed_call!(
                    FAMILY,
                    0x006c_9fa0,
                    super::builder_accessors::set_incomplete(e, sol, 1u8)
                );
                let mut index = 0u32;
                while index < array_size(e, locals.path_triangles) {
                    let handle = typed_call!(
                        FAMILY,
                        0x006b_3160,
                        super::search::entry_14(
                            e,
                            Ptr::<SimpleArray>::new(locals.path_triangles),
                            index
                        )
                    );
                    let navmesh = e.mem.u32(handle);
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::new(navmesh))
                    );
                    let handle = typed_call!(
                        FAMILY,
                        0x006b_3160,
                        super::search::entry_14(
                            e,
                            Ptr::<SimpleArray>::new(locals.path_triangles),
                            index
                        )
                    );
                    let center = typed_call!(
                        FAMILY,
                        0x006a_6eb0,
                        super::search::location_center(e, Ptr::new(handle), Ptr::new(f.at(-0x180)))
                    )
                    .addr();
                    let local = f.at(-0x124);
                    typed_call!(
                        FAMILY,
                        0x006d_cf20,
                        super::location::new_in(
                            e,
                            Ptr::new(local),
                            Ptr::new(center),
                            Ptr::new(info)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x0069_f920,
                        super::pov_search_misc::append_node(e, Ptr::new(sol), local, POINT)
                    );
                    e.call(LOCATION_DESTRUCT, &args![local]);
                    index += 1;
                }
                locals.destroy(e);
                break;
            }
            let current = e.call(SOLUTION_LAST_CURRENT_NODE, &args![sol]).u32();
            if current != 0
                && typed_call!(
                    FAMILY,
                    0x0044_1110,
                    super::location::world_space(e, Ptr::<PathingLocation>::new(sol))
                ) == last
            {
                let goal_node = virtual_node(e, sol, last);
                if reaches_goal_node(
                    e,
                    req,
                    goal_node,
                    PointSource::Node(current),
                    f.at(-0x198),
                    f.at(-0x18c),
                    f.at(-0x13c),
                ) {
                    locals.destroy(e);
                    break;
                }
            }
            if !e.call(ARRAY_IS_EMPTY, &args![search_triangles]).bool()
                && attempt != e.mem.i32(tries).wrapping_sub(1)
            {
                if attempt < e.mem.i32(tries).wrapping_sub(1) {
                    trim_current_nodes(e, sol, node_count);
                }
                locals.destroy(e);
                attempt += 1;
                continue;
            }
            if current != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_9fa0,
                    super::builder_accessors::set_incomplete(e, sol, 1u8)
                );
                if e.call(REQUEST_BYTE_9B, &args![req]).bool() {
                    locals.destroy(e);
                    e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
                    return 1;
                }
                trim_current_nodes(e, sol, node_count);
            }
            locals.destroy(e);
            e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
            return 2;
        }
        e.call(TRIANGLE_ARRAY_A_DESTRUCT, &args![search_triangles]);
        i32::from(incomplete)
    })
}

// Typed from 006cec40
/// Appends a current node for every virtual node from `first` to `last` (a segment without
/// navmeshes): the node's location, moved to its best navmesh info's point (+0x10) unless the
/// node has bit 1. A door node at `last` passes its door to the last current node. Returns true.
pub fn build_plain_segment(e: &mut Engine, this: Ptr<PathBuilder>, first: u32, last: u32) -> bool {
    with_frame(e, 0x40, |e, f| {
        let sol = solution(e, this);
        let copy = f.at(-0x38);
        let mut index = first;
        while index <= last {
            let node = virtual_node(e, sol, index);
            let location = node_location(e, node);
            typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, Ptr::new(copy), Ptr::new(location))
            );
            let node = virtual_node(e, sol, index);
            if !typed_call!(
                FAMILY,
                0x006c_ac70,
                super::builder_segments::node_has_flag_2(e, node)
            ) {
                let info = e.call(LOCATION_GET_BEST_NAVMESH_INFO, &args![copy]).u32();
                e.call(LOCATION_SET_POSITION, &args![copy, info + 0x10]);
            }
            typed_call!(
                FAMILY,
                0x0069_f920,
                super::pov_search_misc::append_node(e, Ptr::new(sol), copy, POINT)
            );
            e.call(LOCATION_DESTRUCT, &args![copy]);
            index = index.wrapping_add(1);
        }
        let node = virtual_node(e, sol, last);
        if typed_call!(
            FAMILY,
            0x006c_a0c0,
            super::builder_nodes::virtual_node_is_door(e, node)
        ) {
            let node = virtual_node(e, sol, last);
            let door = e.call(VIRTUAL_NODE_DOOR, &args![node]).u32();
            let current = e.call(SOLUTION_LAST_CURRENT_NODE, &args![sol]).u32();
            typed_call!(FAMILY, 0x006c_c560, set_teleport_door(e, current, door));
        }
        true
    })
}
