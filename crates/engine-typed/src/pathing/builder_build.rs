//! The `PathBuilder`'s coarse builds: `BuildNavMeshInfoPath` (`006c94c0`),
//! `BuildTeleportDoorPath` (`006c9b20`), the solution's `AddVirtualPathingNode` (`006ce7e0`) and
//! `BuildNavMeshInfoPathInSpace` (`006ce8b0`), with the shared frame and accessor helpers the
//! segment and detail modules of the unit use as well.

use super::layout::SimpleArray;
use super::pathbuilder::{PathBuilder, PathingSolution};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Callees.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const REQUEST_ORIGIN: u32 = 0x0048_d150;
const REQUEST_BYTE_98: u32 = 0x0073_cb80;
const REQUEST_BYTE_9B: u32 = 0x006a_9560;
const REQUEST_BYTE_A4: u32 = 0x006a_79a0;
const INFO_SEARCH_RUN: u32 = 0x006b_8c50;
const INFO_SEARCH_DESTRUCT: u32 = 0x006b_8420;
const INFO_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f2a0;
const INFO_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f340;
const DOOR_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f3a0;
const DOOR_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f440;
const TELEPORT_DOOR_SEARCH_CONSTRUCT: u32 = 0x006f_33b0;
const TELEPORT_DOOR_SEARCH_BUILD_NODE_PATH: u32 = 0x006f_34e0;
const TELEPORT_DOOR_SEARCH_DESTRUCT: u32 = 0x006f_3460;
const WORD_ELEMENT: u32 = 0x0087_7a30;
const LAST_WORD_ELEMENT: u32 = 0x006f_2270;
const FIRST_LINK_ELEMENT: u32 = 0x006a_1420;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_RESOLVE: u32 = 0x006d_e250;
const LOCATION_GET_BEST_NAVMESH_INFO: u32 = 0x006d_d540;
const NODE_LOCATION: u32 = 0x0071_7e50;
const REFERENCE_LINKED_DOOR_POSITION: u32 = 0x0056_8fa0;
const REFERENCE_GET_POSITION_OWNER: u32 = 0x0056_8e50;
const ARRAY_PUSH_WORD: u32 = 0x007c_b2e0;
const VIRTUAL_NODE_SLOT: u32 = 0x006e_8f40;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const VIRTUAL_NODE_CONSTRUCT_LOCATION_DOOR: u32 = 0x006f_4da0;

/// The `PathingSolution`'s `VirtualPathingNodes` array offset.
const VIRTUAL_NODES: u32 = 0x08;
/// The `PathingSolution`'s `DoorIDs` array offset.
const DOOR_IDS: u32 = 0x30;
/// Size of a `VirtualPathingNode`.
const VIRTUAL_NODE_SIZE: u32 = 0x30;

/// The stack frame of a function of the unit: a zeroed block standing in for the game's stack,
/// addressed by the `EBP`-relative offsets the code uses.
#[derive(Clone, Copy)]
pub(crate) struct Frame(u32);

impl Frame {
    /// The address of the local at `EBP + offset`.
    pub(crate) fn at(self, offset: i32) -> u32 {
        self.0.wrapping_add(offset as u32)
    }
}

/// Runs `body` with a zeroed frame of `locals` bytes (the `SUB ESP` size) plus slack.
pub(crate) fn with_frame<R>(
    e: &mut Engine,
    locals: u32,
    body: impl FnOnce(&mut Engine, Frame) -> R,
) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, Frame(block.addr() + locals + 0x40))
    })
}

/// The builder's request.
pub(crate) fn request(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::request).addr()
}

/// The builder's solution.
pub(crate) fn solution(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::solution).addr()
}

/// The builder's scrap heap.
pub(crate) fn scrap_heap(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::scrap_heap)
}

/// Copies a point's three words.
pub(crate) fn copy_point(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The array's size (the word at +8).
pub(crate) fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The word stored in element `index` of a 4-byte array.
pub(crate) fn word_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = e.call(WORD_ELEMENT, &args![array, index]).u32();
    e.mem.u32(slot)
}

/// The virtual node at `index` of the solution.
pub(crate) fn virtual_node(e: &mut Engine, solution: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006e_78b0,
        super::search::solution_node(e, Ptr::new(solution), index)
    )
}

/// The node's `Location` (+4).
pub(crate) fn node_location(e: &mut Engine, node: u32) -> u32 {
    e.call(NODE_LOCATION, &args![node]).u32()
}

/// `005c3420`: copies the location's point into `out` and returns `out`.
pub(crate) fn location_point(e: &mut Engine, location: u32, out: u32) -> u32 {
    e.call(LOCATION_COPY_POSITION, &args![location, out]).u32()
}

/// Appends a `VirtualPathingNode` to the solution's `VirtualPathingNodes` and constructs it in
/// place with `construct` and `words`. Returns the new index.
fn add_virtual_node(e: &mut Engine, solution: u32, construct: u32, words: &[u32]) -> u32 {
    let nodes = solution + VIRTUAL_NODES;
    let index = typed_call!(
        FAMILY,
        0x006c_ef10,
        super::builder_arrays::virtual_node_add_slot(e, Ptr::<SimpleArray>::new(nodes))
    );
    let slot = e.call(VIRTUAL_NODE_SLOT, &args![nodes, index]).u32();
    let place = e.call(PLACEMENT_NEW, &args![VIRTUAL_NODE_SIZE, slot]).u32();
    if place != 0 {
        let mut arguments = vec![place];
        arguments.extend_from_slice(words);
        e.call(construct, &arguments);
    }
    index
}

/// The door pair of `build_nav_mesh_info_path`: a virtual node at the door's linked position for
/// navmesh info `index`, then one at the point the door's owner gives for info `index + 1`.
fn add_door_nodes(
    e: &mut Engine,
    solution: u32,
    infos: u32,
    door: u32,
    index: u32,
    position: u32,
    point: u32,
) {
    let linked = e.call(REFERENCE_LINKED_DOOR_POSITION, &args![door]).u32();
    copy_point(e, position, linked);
    let info = word_element(e, infos, index);
    typed_call!(
        FAMILY,
        0x006c_9a70,
        super::builder_nodes::add_virtual_node_info_point_door(e, solution, info, position, door)
    );
    let owner = e.call(REFERENCE_GET_POSITION_OWNER, &args![door]).u32();
    let owner_point = node_location(e, owner);
    copy_point(e, point, owner_point);
    let next = word_element(e, infos, index + 1);
    typed_call!(
        FAMILY,
        0x006c_99c0,
        super::builder_nodes::add_virtual_node_point_info(e, solution, point, next)
    );
}

/// Appends the request's `location` as a virtual node of the solution (`006c90d0`).
fn add_location_node(e: &mut Engine, solution: u32, location: u32) {
    typed_call!(
        FAMILY,
        0x006c_90d0,
        super::pathbuilder::add_virtual_node(
            e,
            Ptr::<PathingSolution>::new(solution),
            Ptr::new(location)
        )
    );
}

/// The exits of `build_teleport_door_path`: the path, then the search, are destroyed.
fn finish_teleport_path(e: &mut Engine, search: u32, path: u32, result: bool) -> bool {
    typed_call!(
        FAMILY,
        0x006f_4930,
        super::teleport::teleport_path_dtor(e, Ptr::new(path))
    );
    e.call(TELEPORT_DOOR_SEARCH_DESTRUCT, &args![search]);
    result
}

// Typed from 006c94c0
/// `PathBuilder::BuildNavMeshInfoPath` (Xbox PDB): runs the navmesh info search (`006b8c50`)
/// from the request's origin (`start_info`) to its destination (`goal_info`) into two scrap
/// arrays (navmesh infos and the doors between them), then appends the virtual nodes: the
/// origin, for each door the door and its far side, every info in between, and the destination.
/// Returns what the search returned.
pub fn build_nav_mesh_info_path(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start_info: u32,
    goal_info: u32,
) -> bool {
    with_frame(e, 0x2140, |e, f| {
        let search = f.at(-0x20ac);
        let infos = f.at(-0x20e0);
        let doors = f.at(-0x20c8);
        typed_call!(
            FAMILY,
            0x006b_8340,
            super::search::info_search_new(e, Ptr::new(search))
        );
        let heap = scrap_heap(e, this);
        e.call(INFO_SCRAP_ARRAY_CONSTRUCT, &args![infos, 0x14, 0, heap]);
        let heap = scrap_heap(e, this);
        e.call(DOOR_SCRAP_ARRAY_CONSTRUCT, &args![doors, 0x14, 0, heap]);
        let req = request(e, this);
        let mut request_5c = 0;
        if !e.call(REQUEST_BYTE_98, &args![req]).bool() {
            request_5c = typed_call!(FAMILY, 0x006c_9900, super::search::at_5c(e, req));
        }
        let flag = u32::from(e.call(REQUEST_BYTE_A4, &args![req]).bool());
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
        let goal_point = location_point(e, destination, f.at(-0x2128));
        let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
        let start_point = location_point(e, origin, f.at(-0x2134));
        let found = e
            .call(
                INFO_SEARCH_RUN,
                &[
                    search,
                    request_5c,
                    start_point,
                    start_info,
                    goal_point,
                    goal_info,
                    infos,
                    doors,
                    flag,
                ],
            )
            .bool();
        let sol = solution(e, this);
        if array_size(e, infos) <= 1 {
            let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
            add_location_node(e, sol, origin);
            let destination =
                typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
            add_location_node(e, sol, destination);
        } else {
            let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
            add_location_node(e, sol, origin);
            if word_element(e, doors, 0) != 0 {
                let door = word_element(e, doors, 0);
                add_door_nodes(e, sol, infos, door, 0, f.at(-0x20f0), f.at(-0x20fc));
            }
            let mut index = 1u32;
            while index < array_size(e, infos).wrapping_sub(1) {
                if word_element(e, doors, index) == 0 {
                    let info = word_element(e, infos, index);
                    typed_call!(
                        FAMILY,
                        0x006c_9920,
                        super::builder_nodes::add_virtual_node_info(e, sol, info)
                    );
                } else {
                    let door = word_element(e, doors, index);
                    if door != 0 {
                        add_door_nodes(e, sol, infos, door, index, f.at(-0x2110), f.at(-0x211c));
                    }
                }
                index += 1;
            }
            let destination =
                typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
            add_location_node(e, sol, destination);
        }
        e.call(DOOR_SCRAP_ARRAY_DESTRUCT, &args![doors]);
        e.call(INFO_SCRAP_ARRAY_DESTRUCT, &args![infos]);
        e.call(INFO_SEARCH_DESTRUCT, &args![search]);
        found
    })
}

// Typed from 006c9b20
/// `PathBuilder::BuildTeleportDoorPath` (Xbox PDB): runs the teleport door search
/// (`TeleportDoorSearch::BuildNodePath`) from the request's origin to its destination into a
/// `TeleportPath` (its `Spaces` and `Doors` arrays reserved to 10 first), then builds the
/// navmesh info path of every space with `BuildNavMeshInfoPathInSpace`: origin to the first
/// door, door to door, last door to the destination. A space that fails marks the solution
/// incomplete (`006c9fa0`) and returns false; otherwise the door search's result is returned.
pub fn build_teleport_door_path(e: &mut Engine, this: Ptr<PathBuilder>) -> bool {
    with_frame(e, 0x2170, |e, f| {
        let search = f.at(-0x20cc);
        let path = f.at(-0x2104);
        let doors = f.at(-0x20f4);
        e.call(TELEPORT_DOOR_SEARCH_CONSTRUCT, &args![search]);
        typed_call!(
            FAMILY,
            0x006f_48b0,
            super::teleport::teleport_path_new(e, Ptr::new(path))
        );
        typed_call!(
            FAMILY,
            0x006c_ee30,
            super::builder_arrays::reserve_spaces(e, Ptr::<SimpleArray>::new(path), 10)
        );
        typed_call!(
            FAMILY,
            0x006c_eea0,
            super::builder_arrays::reserve_links(e, Ptr::<SimpleArray>::new(doors), 10)
        );
        let req = request(e, this);
        let mut request_5c = 0;
        if !e.call(REQUEST_BYTE_98, &args![req]).bool() {
            request_5c = typed_call!(FAMILY, 0x006c_9900, super::search::at_5c(e, req));
        }
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
        let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
        let found = e
            .call(
                TELEPORT_DOOR_SEARCH_BUILD_NODE_PATH,
                &[
                    search,
                    origin,
                    destination,
                    path,
                    0,
                    0.0f32.to_bits(),
                    request_5c,
                    0,
                ],
            )
            .bool();
        let sol = solution(e, this);
        if array_size(e, path) <= 1 {
            if found {
                let space = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(path), 0)
                );
                let destination =
                    typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
                let goal_point = location_point(e, destination, f.at(-0x2148));
                let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
                let start_point = location_point(e, origin, f.at(-0x2154));
                if !typed_call!(
                    FAMILY,
                    0x006c_e8b0,
                    build_nav_mesh_info_path_in_space(e, this, start_point, goal_point, space, 0)
                ) {
                    return finish_teleport_path(e, search, path, false);
                }
            }
            return finish_teleport_path(e, search, path, found);
        }
        let origin = e.call(REQUEST_ORIGIN, &args![req]).u32();
        location_point(e, origin, f.at(-0x2120));
        let link = e.call(FIRST_LINK_ELEMENT, &args![doors]).u32();
        let door = e.mem.u32(link);
        let position = e.call(REFERENCE_LINKED_DOOR_POSITION, &args![door]).u32();
        copy_point(e, f.at(-0x2114), position);
        let link = e.call(FIRST_LINK_ELEMENT, &args![doors]).u32();
        let door = e.mem.u32(link);
        let space = typed_call!(
            FAMILY,
            0x006c_ed70,
            super::builder_arrays::first_space(e, Ptr::<SimpleArray>::new(path))
        );
        if !typed_call!(
            FAMILY,
            0x006c_e8b0,
            build_nav_mesh_info_path_in_space(e, this, f.at(-0x2120), f.at(-0x2114), space, door)
        ) {
            return finish_teleport_path(e, search, path, false);
        }
        let mut index = 0u32;
        while index < array_size(e, doors).wrapping_sub(1) {
            let link = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(doors), index)
            )
            .addr();
            copy_point(e, f.at(-0x213c), link + 4);
            let next = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(doors), index + 1)
            )
            .addr();
            let next_door = e.mem.u32(next);
            let position = e
                .call(REFERENCE_LINKED_DOOR_POSITION, &args![next_door])
                .u32();
            copy_point(e, f.at(-0x2130), position);
            let next = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(doors), index + 1)
            )
            .addr();
            let next_door = e.mem.u32(next);
            let space = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(path), index + 1)
            );
            if !build_nav_mesh_info_path_in_space(
                e,
                this,
                f.at(-0x213c),
                f.at(-0x2130),
                space,
                next_door,
            ) {
                typed_call!(
                    FAMILY,
                    0x006c_9fa0,
                    super::builder_accessors::set_incomplete(e, sol, 1u8)
                );
                return finish_teleport_path(e, search, path, false);
            }
            index += 1;
        }
        let last = typed_call!(
            FAMILY,
            0x006c_edb0,
            super::builder_arrays::last_link(e, Ptr::<SimpleArray>::new(doors))
        );
        copy_point(e, f.at(-0x2120), last + 4);
        let destination = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, Ptr::new(req)));
        let goal_point = location_point(e, destination, f.at(-0x2164));
        copy_point(e, f.at(-0x2114), goal_point);
        let space = typed_call!(
            FAMILY,
            0x006c_ed90,
            super::builder_arrays::last_space(e, Ptr::<SimpleArray>::new(path))
        );
        if !typed_call!(
            FAMILY,
            0x006c_e8b0,
            build_nav_mesh_info_path_in_space(e, this, f.at(-0x2120), f.at(-0x2114), space, 0)
        ) {
            typed_call!(
                FAMILY,
                0x006c_9fa0,
                super::builder_accessors::set_incomplete(e, sol, 1u8)
            );
            return finish_teleport_path(e, search, path, false);
        }
        finish_teleport_path(e, search, path, found)
    })
}

// Typed from 006ce7e0
/// `PathingSolution::AddVirtualPathingNode` (Xbox PDB): appends a virtual node for `location`
/// and `door` (`VirtualPathingNode::VirtualPathingNode`) and, with a door, the door's form id to
/// `DoorIDs` (+0x30). Returns the node's index.
pub fn add_virtual_pathing_node(e: &mut Engine, this: u32, location: u32, door: u32) -> u32 {
    let index = add_virtual_node(
        e,
        this,
        VIRTUAL_NODE_CONSTRUCT_LOCATION_DOOR,
        &[location, door],
    );
    if door != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, door));
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), id);
            e.call(ARRAY_PUSH_WORD, &args![this + DOOR_IDS, slot.addr()]);
        });
    }
    index
}

// Typed from 006ce8b0
/// `PathBuilder::BuildNavMeshInfoPathInSpace` (Xbox PDB): locations for `start_point` and
/// `goal_point` in the space `space` (a `ParentSpaceNode`: its interior cell +8 and worldspace
/// +4), resolved; the navmesh info search between them. Appends the start, every info in
/// between and the goal (as a door node when `door` is set); when the search failed but found
/// infos and the request's byte +0x9B is set, the solution is marked incomplete and the path
/// ends at the last info's point instead. Returns whether the search succeeded (false when a
/// location does not resolve).
pub fn build_nav_mesh_info_path_in_space(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start_point: u32,
    goal_point: u32,
    space: u32,
    door: u32,
) -> bool {
    with_frame(e, 0x2160, |e, f| {
        let start = f.at(-0x2130);
        let goal = f.at(-0x20f4);
        let (worldspace, cell) = (e.mem.u32(space + 4), e.mem.u32(space + 8));
        typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(e, Ptr::new(start), start_point, cell, worldspace)
        );
        let (worldspace, cell) = (e.mem.u32(space + 4), e.mem.u32(space + 8));
        typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(e, Ptr::new(goal), goal_point, cell, worldspace)
        );
        if !e.call(LOCATION_RESOLVE, &args![start]).bool()
            || !e.call(LOCATION_RESOLVE, &args![goal]).bool()
        {
            e.call(LOCATION_DESTRUCT, &args![goal]);
            e.call(LOCATION_DESTRUCT, &args![start]);
            return false;
        }
        let search = f.at(-0x20cc);
        let infos = f.at(-0x2108);
        let doors = f.at(-0x28);
        typed_call!(
            FAMILY,
            0x006b_8340,
            super::search::info_search_new(e, Ptr::new(search))
        );
        let heap = scrap_heap(e, this);
        e.call(INFO_SCRAP_ARRAY_CONSTRUCT, &args![infos, 0x14, 0, heap]);
        let heap = scrap_heap(e, this);
        e.call(DOOR_SCRAP_ARRAY_CONSTRUCT, &args![doors, 0x14, 0, heap]);
        let goal_info = e.call(LOCATION_GET_BEST_NAVMESH_INFO, &args![goal]).u32();
        let goal_at = location_point(e, goal, f.at(-0x2144));
        let start_info = e.call(LOCATION_GET_BEST_NAVMESH_INFO, &args![start]).u32();
        let start_at = location_point(e, start, f.at(-0x2150));
        let found = e
            .call(
                INFO_SEARCH_RUN,
                &[
                    search, 0, start_at, start_info, goal_at, goal_info, infos, doors, 0,
                ],
            )
            .bool();
        let sol = solution(e, this);
        let mut failed = false;
        if !found {
            if e.call(ARRAY_IS_EMPTY, &args![infos]).bool() {
                failed = true;
            } else {
                let req = request(e, this);
                if !e.call(REQUEST_BYTE_9B, &args![req]).bool() {
                    failed = true;
                } else {
                    typed_call!(
                        FAMILY,
                        0x006c_9fa0,
                        super::builder_accessors::set_incomplete(e, sol, 1u8)
                    );
                }
            }
        }
        let finish = |e: &mut Engine, result: bool| {
            e.call(DOOR_SCRAP_ARRAY_DESTRUCT, &args![doors]);
            e.call(INFO_SCRAP_ARRAY_DESTRUCT, &args![infos]);
            e.call(INFO_SEARCH_DESTRUCT, &args![search]);
            e.call(LOCATION_DESTRUCT, &args![goal]);
            e.call(LOCATION_DESTRUCT, &args![start]);
            result
        };
        if failed {
            return finish(e, false);
        }
        add_location_node(e, sol, start);
        let mut index = 1u32;
        while index < array_size(e, infos).wrapping_sub(1) {
            let info = word_element(e, infos, index);
            typed_call!(
                FAMILY,
                0x006c_9920,
                super::builder_nodes::add_virtual_node_info(e, sol, info)
            );
            index += 1;
        }
        if found {
            if door != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_e7e0,
                    add_virtual_pathing_node(e, sol, goal, door)
                );
            } else {
                add_location_node(e, sol, goal);
            }
        } else {
            let last = e.call(LAST_WORD_ELEMENT, &args![infos]).u32();
            let info = e.mem.u32(last);
            let last = e.call(LAST_WORD_ELEMENT, &args![infos]).u32();
            let point = e.mem.u32(last) + 0x10;
            typed_call!(
                FAMILY,
                0x006c_99c0,
                super::builder_nodes::add_virtual_node_point_info(e, sol, point, info)
            );
        }
        finish(e, found)
    })
}
