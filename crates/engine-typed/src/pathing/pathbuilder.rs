//! The `PathBuilder` (the `run_006c8d00` unit of `fallout shared/pathfinding`): the scalar deleting
//! destructor and the constructor, the two location-filter constructors, `Prepare`, the path build
//! between two navmesh infos, the virtual-node add, the solution update and reset, and the
//! current-node array helpers.

use super::layout::{PathingLocation, SimpleArray, SimpleArrayImage};
use super::{builder_run, location, search, FAMILY};
use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathBuilder::FindTriangleForLocationFilter` (Xbox PDB): one vtable word.
    pub struct LocationFilter / LocationFilterImage: 0x4 {
        0x0 vtable: u32,
    }

    /// `PathBuilder` (Xbox PDB), 0x34 bytes: the request, the solution, the scrap heap, the water
    /// filter, the path-update flag and the two detailed-path arrays.
    pub struct PathBuilder / PathBuilderImage: 0x34 {
        0x00 request: Ptr,
        0x04 solution: Ptr<PathingSolution>,
        0x08 scrap_heap: u32,
        0x0c water_filter: Inline<LocationFilter> = LocationFilterImage,
        0x10 path_update: u8,
        0x11 pad: [u8; 3],
        0x14 detailed_infos: Inline<SimpleArray> = SimpleArrayImage,
        0x24 detailed_meshes: Inline<SimpleArray> = SimpleArrayImage,
    }

    /// `PathingSolution` (Xbox PDB); the PC build has only the node data, laid out right after the
    /// `NiRefObject` base, so the offsets differ from the PDB's.
    pub struct PathingSolution / PathingSolutionImage: 0x44 {
        0x00 head: [u32; 2],
        0x08 virtual_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x18 first_loaded: i32,
        0x1c last_loaded: i32,
        0x20 current_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x30 middle: [u32; 4],
        0x40 incomplete: u8,
        0x41 pad: [u8; 3],
    }
}

/// The filter vtables the constructors store (RTTI read from the exe).
const WATER_FILTER_VTABLE: u32 = 0x0106_c92c;
const FILTER_VTABLE: u32 = 0x0106_c934;

/// Callees.
const BUILDER_DESTRUCTOR: u32 = 0x006c_7e00;

/// Callees.
const OPERATOR_DELETE: u32 = 0x0040_1030;
const INFOS_CONSTRUCT: u32 = 0x005e_0510;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const REQUEST_ORIGIN: u32 = 0x0048_d150;
const CLEAR_TRIANGLE_DATA: u32 = 0x006d_dbe0;
const VIRTUAL_NODE_COUNT: u32 = 0x005a_4320;
const SOLUTION_NODE_COUNT: u32 = 0x008b_6800;
const RESOLVE_INFO: u32 = 0x006d_d6f0;
const BEST_INFO: u32 = 0x006d_d540;
const BUILDER_STEP: u32 = 0x006c_a0e0;
const BUILD_INFO_PATH: u32 = 0x006c_94c0;
const BUILD_TELEPORT_PATH: u32 = 0x006c_9b20;
const SIDE_NOTE: u32 = 0x0040_8d60;
const VIRTUAL_NODES_RESIZE: u32 = 0x006c_efa0;
const VIRTUAL_NODES_ADD_SLOT: u32 = 0x006c_ef10;
const VIRTUAL_NODES_AT: u32 = 0x006e_8f40;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const NODE_LOCATION: u32 = 0x0071_7e50;
const LOCATION_CONSTRUCT: u32 = 0x006d_d0d0;
const VIRTUAL_NODE_SET_LOCATION: u32 = 0x006f_5060;
const BUILDER_CHECK: u32 = 0x006c_a850;
const LOCATION_DESTROY: u32 = 0x004f_f7e0;
const VIRTUAL_NODE_REFRESH: u32 = 0x006f_5020;
const CURRENT_NODES_REMOVE: u32 = 0x006c_f000;
const CURRENT_NODES_CLEAR: u32 = 0x006c_f120;

/// The `this` [`SIDE_NOTE`] is called with.
const SIDE_OBJECT: u32 = 0x011d_7450;
/// The size of a `PathingLocation` (the local [`update_from_node`] builds).
const LOCATION_SIZE: u32 = 0x28;

/// The request's origin `PathingLocation` (`PathingRequest::Origin`, at +0x0C).
fn origin(e: &mut Engine, this: Ptr<PathBuilder>) -> Ptr<PathingLocation> {
    let request = e.get(this, PathBuilder::request);
    Ptr::new(e.call(REQUEST_ORIGIN, &args![request]).u32())
}

/// The request's destination `PathingLocation` (`PathingRequest::Destination`, at +0x34).
fn destination(e: &mut Engine, this: Ptr<PathBuilder>) -> Ptr<PathingLocation> {
    let request = e.get(this, PathBuilder::request);
    Ptr::new(typed_call!(FAMILY, 0x006a_9540, search::at_34(e, request)))
}

/// Both ends have a best navmesh info.
fn both_have_nav_mesh_info(e: &mut Engine, this: Ptr<PathBuilder>) -> bool {
    let from = origin(e, this);
    if typed_call!(FAMILY, 0x006d_d540, location::best_info(e, from)) == 0 {
        return false;
    }
    let to = destination(e, this);
    typed_call!(FAMILY, 0x006d_d540, location::best_info(e, to)) != 0
}

// Typed from 006c8d00
/// A scalar deleting destructor: runs `006c7e00` on `this` and frees it with `operator delete`
/// when bit 0 of `flags` is set. Returns `this` (`thiscall(this, flags) -> this`).
pub fn builder_delete(e: &mut Engine, this: Ptr<PathBuilder>, flags: u32) -> Ptr<PathBuilder> {
    typed_call!(
        FAMILY,
        0x006c_7e00,
        obstacle::operation_dtor(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006c8d30
/// The `PathBuilder` constructor: builds the water filter ([`water_filter_new`]) and the two
/// detailed-path arrays (`005e0510`, `0042f800`), takes the thread's scrap heap
/// (`MemoryManager::GetThreadScrapHeap` on `00401020()`), stores the request and solution and
/// clears `bPathUpdate`. Returns `this` (`thiscall(this, request, solution) -> this`).
pub fn builder_new(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    request: Ptr,
    solution: Ptr<PathingSolution>,
) -> Ptr<PathBuilder> {
    typed_call!(
        FAMILY,
        0x006c_8dd0,
        water_filter_new(e, this.at(PathBuilder::water_filter).cast())
    );
    e.call(
        INFOS_CONSTRUCT,
        &args![this.at(PathBuilder::detailed_infos)],
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f800,
        crate::extra_data::arrays::navmesh_array_new(
            e,
            this.at(PathBuilder::detailed_meshes).addr()
        )
    );
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.set(this, PathBuilder::scrap_heap, heap);
    e.set(this, PathBuilder::request, request);
    e.set(this, PathBuilder::solution, solution);
    e.set(this, PathBuilder::path_update, 0u8);
    this
}

// Typed from 006c8dd0
/// The `PathBuilder::FindTriangleForLocationWaterFilter` constructor: the base constructor
/// ([`filter_new`]), then its own vtable. Returns `this` (`thiscall(this) -> this`).
pub fn water_filter_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006c_8df0, filter_new(e, this));
    e.mem.set_u32(this.addr(), WATER_FILTER_VTABLE);
    this
}

// Typed from 006c8df0
/// The `FindTriangleForLocationFilter` constructor: stores its vtable (a pure virtual slot).
/// Returns `this` (`thiscall(this) -> this`).
pub fn filter_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), FILTER_VTABLE);
    this
}

// Typed from 006c8e10
/// Clears the triangle data of the request's origin and destination. When the solution has no
/// virtual nodes yet, it resolves both locations' navmesh info through the water filter, takes
/// each one's best navmesh info when that succeeded (else 0) and builds the path between them
/// ([`build_between_infos`]); it fails when that fails and the solution is still empty. With
/// virtual nodes it only resolves both locations again. Then the result is
/// `006ca0e0(this, 0, 0)` (`thiscall(this) -> bool`).
pub fn prepare(e: &mut Engine, this: Ptr<PathBuilder>) -> bool {
    let from = origin(e, this);
    typed_call!(FAMILY, 0x006d_dbe0, location::clear_triangle(e, from));
    let to = destination(e, this);
    typed_call!(FAMILY, 0x006d_dbe0, location::clear_triangle(e, to));
    let filter = this.at(PathBuilder::water_filter);
    let solution = e.get(this, PathBuilder::solution);
    if e.call(VIRTUAL_NODE_COUNT, &args![solution]).u32() == 0 {
        let mut from_info = 0u32;
        let mut to_info = 0u32;
        let from = origin(e, this);
        if typed_call!(
            FAMILY,
            0x006d_d6f0,
            location::resolve_info(e, from, filter.addr())
        ) {
            let from = origin(e, this);
            from_info = typed_call!(FAMILY, 0x006d_d540, location::best_info(e, from));
        }
        let to = destination(e, this);
        if typed_call!(
            FAMILY,
            0x006d_d6f0,
            location::resolve_info(e, to, filter.addr())
        ) {
            let to = destination(e, this);
            to_info = typed_call!(FAMILY, 0x006d_d540, location::best_info(e, to));
        }
        if !typed_call!(
            FAMILY,
            0x006c_8f50,
            build_between_infos(e, this, from_info, to_info)
        ) {
            let solution = e.get(this, PathBuilder::solution);
            if e.call(VIRTUAL_NODE_COUNT, &args![solution]).u32() == 0 {
                return false;
            }
        }
    } else {
        let from = origin(e, this);
        typed_call!(
            FAMILY,
            0x006d_d6f0,
            location::resolve_info(e, from, filter.addr())
        );
        let to = destination(e, this);
        typed_call!(
            FAMILY,
            0x006d_d6f0,
            location::resolve_info(e, to, filter.addr())
        );
    }
    e.call(BUILDER_STEP, &args![this, 0u32, 0u32]).bool()
}

// Typed from 006c8f50
/// Builds the path between two navmesh infos. With a null one it only calls `00408d60(011d7450)`;
/// with the same one it adds the request's origin and destination as virtual nodes
/// ([`add_virtual_node`]); otherwise `PathBuilder::BuildNavMeshInfoPath`. When that did not build a
/// path, it fails if both ends are in the same worldspace (or, outside worldspaces, the same cell)
/// and both have a navmesh info; otherwise it runs `006cefa0(VirtualPathingNodes, 0)` and returns
/// `PathBuilder::BuildTeleportDoorPath` (`thiscall(this, from, to) -> bool`).
pub fn build_between_infos(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    from_info: u32,
    to_info: u32,
) -> bool {
    let mut built = false;
    if from_info == 0 || to_info == 0 {
        e.call(SIDE_NOTE, &args![SIDE_OBJECT]);
    } else if from_info == to_info {
        let solution = e.get(this, PathBuilder::solution);
        let from = origin(e, this);
        typed_call!(
            FAMILY,
            0x006c_90d0,
            add_virtual_node(e, solution, from.cast())
        );
        let solution = e.get(this, PathBuilder::solution);
        let to = destination(e, this);
        typed_call!(
            FAMILY,
            0x006c_90d0,
            add_virtual_node(e, solution, to.cast())
        );
        built = true;
    } else if e
        .call(BUILD_INFO_PATH, &args![this, from_info, to_info])
        .bool()
    {
        built = true;
    }
    if built {
        return true;
    }

    let from = origin(e, this);
    if typed_call!(FAMILY, 0x0044_1110, location::world_space(e, from)) != 0 {
        let from = origin(e, this);
        let from_space = typed_call!(FAMILY, 0x0044_1110, location::world_space(e, from));
        let to = destination(e, this);
        let to_space = typed_call!(FAMILY, 0x0044_1110, location::world_space(e, to));
        if from_space == to_space && both_have_nav_mesh_info(e, this) {
            return false;
        }
    } else {
        let from = origin(e, this);
        let from_cell = typed_call!(FAMILY, 0x006d_d4f0, location::cell(e, from));
        let to = destination(e, this);
        let to_cell = typed_call!(FAMILY, 0x006d_d4f0, location::cell(e, to));
        if from_cell == to_cell && both_have_nav_mesh_info(e, this) {
            return false;
        }
    }
    let solution = e.get(this, PathBuilder::solution);
    let virtual_nodes = solution.at(PathingSolution::virtual_nodes);
    e.call(VIRTUAL_NODES_RESIZE, &args![virtual_nodes, 0u32]);
    e.call(BUILD_TELEPORT_PATH, &args![this]).bool()
}

// Typed from 006c90d0
/// Adds a virtual node for `location` to the solution: reserves a slot (`006cef10`), takes its
/// address (`006e8f40`) and, unless placement returns 0, constructs the 0x30-byte node there
/// (`006f4d00(node, location)`). Returns the new node's index
/// (`thiscall(solution, location) -> index`).
pub fn add_virtual_node(e: &mut Engine, this: Ptr<PathingSolution>, location: Ptr) -> u32 {
    let nodes = this.at(PathingSolution::virtual_nodes);
    let index = e.call(VIRTUAL_NODES_ADD_SLOT, &args![nodes]).u32();
    let slot = e.call(VIRTUAL_NODES_AT, &args![nodes, index]).u32();
    // The 0x30-byte virtual node.
    let node = e.call(PLACEMENT_NEW, &args![0x30u32, slot]).u32();
    if node != 0 {
        typed_call!(
            FAMILY,
            0x006f_4d00,
            location::virtual_node_from_location(e, Ptr::new(node), location.cast())
        );
    }
    index
}

// Typed from 006c9170
/// Updates the solution from virtual node `index`. `006c9fc0(this, index, &first, &last)` (both -1
/// first) finds the range; when it fails the result is 0 for a solution without virtual nodes,
/// else the solution's loaded range is cleared ([`clear_loaded_range`]) and the result is 1.
/// Without virtual nodes the result is 2 when `006ca0e0(this, 0, index)` succeeds, else -1.
/// Otherwise, when the solution's `iLastLoadedVirtualNodeIndex` is already at or past `last` the
/// result is 0; else node `index` gets a location built from `point` and the node's navmesh info
/// (+4), the loaded range becomes `index..=last`, `bPathUpdate` is set, and the result is -1 when
/// `006ca850(this, 0)` fails or `006b05d0(solution)` succeeds, else 2 after
/// `006c9380(solution, old count - 1)` (`thiscall(this, index, point) -> i32`).
pub fn update_from_node(e: &mut Engine, this: Ptr<PathBuilder>, index: u32, point: Ptr) -> i32 {
    e.with_stack(8, |e, range| {
        let first = range.addr();
        let last = range.addr() + 4;
        e.mem.set_u32(first, u32::MAX);
        e.mem.set_u32(last, u32::MAX);
        let found = typed_call!(
            FAMILY,
            0x006c_9fc0,
            builder_run::find_virtual_node_run(e, this.cast(), index as i32, first, last)
        );
        let solution = e.get(this, PathBuilder::solution);
        if !found {
            if e.call(SOLUTION_NODE_COUNT, &args![solution]).u32() == 0 {
                return 0;
            }
            typed_call!(FAMILY, 0x006c_93a0, clear_loaded_range(e, solution));
            return 1;
        }
        if e.call(SOLUTION_NODE_COUNT, &args![solution]).u32() == 0 {
            return if e.call(BUILDER_STEP, &args![this, 0u32, index]).bool() {
                2
            } else {
                -1
            };
        }
        let last_index = e.mem.u32(last) as i32;
        let solution = e.get(this, PathBuilder::solution);
        // On a solution the word at +0x1C is `iLastLoadedVirtualNodeIndex`.
        if typed_call!(
            FAMILY,
            0x0044_1110,
            location::world_space(e, solution.cast())
        ) as i32
            >= last_index
        {
            return 0;
        }
        let solution = e.get(this, PathBuilder::solution);
        e.set(solution, PathingSolution::first_loaded, index as i32);
        e.with_stack(LOCATION_SIZE, |e, location| {
            let node = typed_call!(
                FAMILY,
                0x006e_78b0,
                search::solution_node(e, solution.cast(), index)
            );
            let info = e.call(NODE_LOCATION, &args![node]).u32();
            typed_call!(
                FAMILY,
                0x006d_d0d0,
                location::new_from_location(
                    e,
                    location.cast(),
                    point.addr(),
                    Ptr::<PathingLocation>::new(info)
                )
            );
            let node = typed_call!(
                FAMILY,
                0x006e_78b0,
                search::solution_node(e, solution.cast(), index)
            );
            e.call(VIRTUAL_NODE_SET_LOCATION, &args![node, location]);
            let count = e.call(SOLUTION_NODE_COUNT, &args![solution]).u32();
            let last_old = count.wrapping_sub(1);
            typed_call!(FAMILY, 0x006c_9350, remove_last_current_node(e, solution));
            e.set(solution, PathingSolution::last_loaded, last_index);
            e.set(this, PathBuilder::path_update, 1u8);
            if !e.call(BUILDER_CHECK, &args![this, 0u32]).bool() {
                e.call(LOCATION_DESTROY, &args![location]);
                return -1;
            }
            if typed_call!(FAMILY, 0x006b_05d0, search::byte_at_40(e, solution.cast())) != 0 {
                e.call(LOCATION_DESTROY, &args![location]);
                return -1;
            }
            typed_call!(
                FAMILY,
                0x006c_9380,
                remove_current_node_at(e, solution, last_old)
            );
            e.call(LOCATION_DESTROY, &args![location]);
            2
        })
    })
}

// Typed from 006c9350
/// On a `PathingSolution`: `006cf000(CurrentPathingNodes, size - 1, 1)` with the size from
/// `0044ddc0` (`thiscall(solution)`).
pub fn remove_last_current_node(e: &mut Engine, this: Ptr<PathingSolution>) {
    let nodes = this.at(PathingSolution::current_nodes);
    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nodes));
    e.call(
        CURRENT_NODES_REMOVE,
        &args![nodes, size.wrapping_sub(1), 1u32],
    );
}

// Typed from 006c9380
/// On a `PathingSolution`: `006cf000(CurrentPathingNodes, index, 1)` (`thiscall(solution, index)`).
pub fn remove_current_node_at(e: &mut Engine, this: Ptr<PathingSolution>, index: u32) {
    let nodes = this.at(PathingSolution::current_nodes);
    e.call(CURRENT_NODES_REMOVE, &args![nodes, index, 1u32]);
}

// Typed from 006c93a0
/// On a `PathingSolution`: `006cf120(CurrentPathingNodes, 1)`, then both loaded virtual node
/// indices become -1 (`thiscall(solution)`).
pub fn clear_loaded_range(e: &mut Engine, this: Ptr<PathingSolution>) {
    let nodes = this.at(PathingSolution::current_nodes);
    e.call(CURRENT_NODES_CLEAR, &args![nodes, 1u32]);
    e.set(this, PathingSolution::first_loaded, -1);
    e.set(this, PathingSolution::last_loaded, -1);
}

// Typed from 006c93d0
/// Clears the builder's solution's loaded range ([`clear_loaded_range`]) and returns 1
/// (`thiscall(this) -> u32`).
pub fn reset_loaded_range(e: &mut Engine, this: Ptr<PathBuilder>) -> u32 {
    let solution = e.get(this, PathBuilder::solution);
    typed_call!(FAMILY, 0x006c_93a0, clear_loaded_range(e, solution));
    1
}

// Typed from 006c93f0
/// `006c9fc0(this, index, &first, &last)` (both -1 first); 0 when it fails. Otherwise clears the
/// triangle data of every virtual node's location (`PathingLocation::ClearTriangleData` on node
/// +4, for each node below the solution's count), runs `006f5020` on the nodes `first..=last`, and
/// returns 2 when `006ca0e0(this, 0, index)` succeeds, else -1
/// (`thiscall(this, index) -> i32`).
pub fn reset_nodes(e: &mut Engine, this: Ptr<PathBuilder>, index: u32) -> i32 {
    e.with_stack(8, |e, range| {
        let first = range.addr();
        let last = range.addr() + 4;
        e.mem.set_u32(first, u32::MAX);
        e.mem.set_u32(last, u32::MAX);
        if !typed_call!(
            FAMILY,
            0x006c_9fc0,
            builder_run::find_virtual_node_run(e, this.cast(), index as i32, first, last)
        ) {
            return 0;
        }
        let mut i = 0u32;
        loop {
            let solution = e.get(this, PathBuilder::solution);
            if i >= e.call(VIRTUAL_NODE_COUNT, &args![solution]).u32() {
                break;
            }
            let node = typed_call!(
                FAMILY,
                0x006e_78b0,
                search::solution_node(e, solution.cast(), i)
            );
            let location = e.call(NODE_LOCATION, &args![node]).u32();
            typed_call!(
                FAMILY,
                0x006d_dbe0,
                location::clear_triangle(e, Ptr::<PathingLocation>::new(location))
            );
            i = i.wrapping_add(1);
        }
        let mut j = e.mem.u32(first) as i32;
        while j <= e.mem.u32(last) as i32 {
            let solution = e.get(this, PathBuilder::solution);
            let node = typed_call!(
                FAMILY,
                0x006e_78b0,
                search::solution_node(e, solution.cast(), j as u32)
            );
            e.call(VIRTUAL_NODE_REFRESH, &args![node]);
            j = j.wrapping_add(1);
        }
        if e.call(BUILDER_STEP, &args![this, 0u32, index]).bool() {
            2
        } else {
            -1
        }
    })
}

use super::obstacle;
