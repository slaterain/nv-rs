//! The `PathBuilder` (the `run_006c8d00` unit of `fallout shared/pathfinding`): the scalar deleting
//! destructor and the constructor, the two location-filter constructors, `Prepare`, the path build
//! between two navmesh infos, the virtual-node add, the solution update and reset, and the
//! current-node array helpers.

use super::obstacle;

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

// ---------------------------------------------------------------------------
// The array template instances of the pathbuilder unit (batch 26b): the
// pathing-node array's remove and clear, the location, edge, search-link,
// search-node and scrap-array constructors and destructors, the bool array's
// push, the scrap-heap allocate and reallocate, the edge array's sized init
// and the scalar deleting destructors. Every callee goes by address (`e.call`),
// so the differential runs log the same calls as the translations.
// ---------------------------------------------------------------------------

/// Size of a `PathingNode` (Xbox PDB).
const PATHING_NODE_SIZE: u32 = 0x3c;
/// Size of a `NavMeshEdgeLocation` (Xbox PDB).
const EDGE_LOCATION_SIZE: u32 = 0x18;
/// Offset of a scrap array's `ScrapHeap*`, after the `BSSimpleArray` part.
const SCRAP_ARRAY_HEAP: u32 = 0x10;
/// The alignment word the scrap arrays pass to `ScrapHeap::Allocate` (4 in 1.4.0.525).
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// An array vtable's allocate slot (byte offset 4).
const SLOT_ALLOCATE: u32 = 0x4;

/// Vtable of `BSSimpleArray<PathingLocation,1024>` (RTTI
/// `.?AV?$BSSimpleArray@VPathingLocation@@$0EAA@@@`).
const LOCATION_ARRAY_VTABLE: u32 = 0x0106_b91c;
/// `.?AV?$BSSimpleArray@UNavMeshEdgeLocation@@$0EAA@@@`.
const EDGE_ARRAY_VTABLE: u32 = 0x0106_c954;
/// `.?AV?$BSScrapArray@PBVNavMeshInfo@@$0EAA@@@`.
const INFO_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c968;
/// `.?AV?$BSScrapArray@PAVTESObjectREFR@@$0EAA@@@`.
const REFERENCE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c97c;
/// `.?AV?$BSScrapArray@_N$0EAA@@@`.
const BOOL_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c990;
/// `.?AV?$BSScrapArray@UVirtualNodeSegment@PathBuilder@@$0EAA@@@`.
const SEGMENT_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c9a4;
/// `.?AV?$BSSimpleArray@UNavMeshSearchLink@@$0EAA@@@`.
const SEARCH_LINK_ARRAY_VTABLE: u32 = 0x0106_b8c8;
/// `.?AV?$BSSimpleArray@UNavMeshSearchNode@@$0EAA@@@`.
const SEARCH_NODE_ARRAY_VTABLE: u32 = 0x0106_b8a0;
/// `.?AV?$BSScrapArray@UFastNavMeshTriHandle@@$0EAA@@@`.
const TRIANGLE_HANDLE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c9cc;
/// `.?AV?$BSScrapArray@H$0EAA@@@`.
const INTEGER_SCRAP_ARRAY_VTABLE: u32 = 0x0106_c9f4;

/// The array helpers the remove and clear run.
const ARRAY_SHOULD_SHRINK: u32 = 0x006f_3170;
const ARRAY_SHRUNK_CAPACITY: u32 = 0x0086_9600;
const PATHING_NODE_RANGE_MOVE: u32 = 0x006a_2270;
const PATHING_NODE_RANGE_DESTRUCT: u32 = 0x006c_ff20;
const ARRAY_FREE_BUFFER: u32 = 0x006a_8500;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
/// The `PathingLocation` array's helpers.
const LOCATION_ARRAY_INIT: u32 = 0x006d_0140;
const LOCATION_ARRAY_ADD_SLOT: u32 = 0x0069_25b0;
const LOCATION_ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x006d_00a0;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
/// The `BSSimpleArray<bool>`'s helpers.
const BOOL_ARRAY_ADD_SLOT: u32 = 0x006d_0450;
const BOOL_ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x006e_1280;
/// The `BSSimpleArray<NavMeshEdgeLocation>`'s element constructor.
const EDGE_ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x006d_05e0;
/// The memory manager wrappers, cdecl: allocate (bytes), reallocate (block, bytes).
const MEMORY_ALLOCATE: u32 = 0x0040_1000;
const MEMORY_REALLOCATE: u32 = 0x0042_f5d0;
/// cdecl (destination, source, bytes): `memcpy`.
const MEMORY_COPY: u32 = 0x0040_1460;
/// `ScrapHeap::Allocate` (bytes, alignment) and `ScrapHeap::Deallocate` (block), thiscall.
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
/// The base `BSSimpleArray` constructors the scrap array constructors run first, and the
/// destructors their destructors end with.
const REFERENCE_ARRAY_BASE_CONSTRUCT: u32 = 0x005e_04c0;
const REFERENCE_ARRAY_BASE_DESTRUCT: u32 = 0x005e_04f0;
const BOOL_ARRAY_BASE_CONSTRUCT: u32 = 0x006d_0420;
const SEGMENT_ARRAY_BASE_CONSTRUCT: u32 = 0x006d_03a0;
const SEGMENT_ARRAY_BASE_DESTRUCT: u32 = 0x006c_f820;
const TRIANGLE_HANDLE_ARRAY_BASE_CONSTRUCT: u32 = 0x006d_04e0;
const TRIANGLE_HANDLE_ARRAY_BASE_DESTRUCT: u32 = 0x006c_faa0;
const INTEGER_ARRAY_BASE_CONSTRUCT: u32 = 0x0069_4de0;
const INTEGER_ARRAY_BASE_DESTRUCT: u32 = 0x0069_4e10;
/// The other scrap arrays' destructor bodies.
const INFO_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f340;
const BOOL_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f610;
/// The array initialisers (thiscall: capacity, size).
const WORD_ARRAY_INIT: u32 = 0x006b_3eb0;
const NODES_INIT: u32 = 0x006b_3f40;
const BYTES_INIT: u32 = 0x0069_b940;
const SEARCH_NODES_INIT: u32 = 0x009a_3d00;
const TRI_HANDLES_INIT: u32 = 0x006d_c440;
/// The array functions of this batch the constructors and deleting destructors run.
const EDGE_ARRAY_DESTRUCT_ADDR: u32 = 0x006c_f230;
const REFERENCE_SCRAP_ARRAY_DESTRUCT_ADDR: u32 = 0x006c_f440;
const SEGMENT_SCRAP_ARRAY_DESTRUCT_ADDR: u32 = 0x006c_f840;
const TRIANGLE_HANDLE_SCRAP_ARRAY_DESTRUCT_ADDR: u32 = 0x006c_fac0;
const INTEGER_SCRAP_ARRAY_DESTRUCT_ADDR: u32 = 0x006c_fbc0;
const EDGE_ARRAY_INIT_ADDR: u32 = 0x006d_0310;

/// The clear shared by `006cefa0` and `006cf120`: destroys the elements, frees the buffer when
/// `free` (`006a8500`), size 0.
fn clear_array(e: &mut Engine, this: Ptr<SimpleArray>, free: bool, destruct: u32) {
    if e.get(this, SimpleArray::data) == 0 {
        return;
    }
    let buffer = e.get(this, SimpleArray::data);
    let size = e.get(this, SimpleArray::size);
    e.call(destruct, &args![this, buffer, size]);
    if free {
        e.call(ARRAY_FREE_BUFFER, &args![this]);
        e.set(this, SimpleArray::data, 0);
        e.set(this, SimpleArray::capacity, 0);
    }
    e.set(this, SimpleArray::size, 0);
}

// Typed from 006cf000
/// Removes element `index` of a `BSSimpleArray<PathingNode>` (0x3C-byte elements): with `shrink`
/// and when the array should shrink (`006f3170`), into a new buffer of `00869600`'s capacity
/// (virtual slot 4): the elements before `index`, then `size - 1` elements from after it, the old
/// buffer freed. Otherwise in place: the element destroyed and the rest moved down. The size
/// drops by one (`thiscall(array, index, shrink)`).
pub fn remove_pathing_node(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, shrink: bool) {
    let offset = index.wrapping_mul(PATHING_NODE_SIZE);
    if shrink && e.call(ARRAY_SHOULD_SHRINK, &args![this]).bool() {
        let capacity = e.call(ARRAY_SHRUNK_CAPACITY, &args![this]).u32();
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        e.call(PATHING_NODE_RANGE_MOVE, &args![this, buffer, old, index]);
        let old = e.get(this, SimpleArray::data);
        e.call(
            PATHING_NODE_RANGE_DESTRUCT,
            &args![this, offset.wrapping_add(old), 1u32],
        );
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        e.call(
            PATHING_NODE_RANGE_MOVE,
            &args![
                this,
                offset.wrapping_add(buffer),
                old.wrapping_add(offset).wrapping_add(PATHING_NODE_SIZE),
                size.wrapping_sub(1),
            ],
        );
        e.call(ARRAY_FREE_BUFFER, &args![this]);
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else {
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            PATHING_NODE_RANGE_DESTRUCT,
            &args![this, offset.wrapping_add(buffer), 1u32],
        );
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            PATHING_NODE_RANGE_MOVE,
            &args![
                this,
                offset.wrapping_add(buffer),
                buffer.wrapping_add(offset).wrapping_add(PATHING_NODE_SIZE),
                size.wrapping_sub(index).wrapping_sub(1),
            ],
        );
    }
    let size = e.get(this, SimpleArray::size).wrapping_sub(1);
    e.set(this, SimpleArray::size, size);
}

// Typed from 006cf120
/// Clears a `BSSimpleArray<PathingNode>` (`006cff20` destroys the elements), freeing the buffer
/// when `free` (`thiscall(array, free)`).
pub fn clear_pathing_nodes(e: &mut Engine, this: Ptr<SimpleArray>, free: bool) {
    clear_array(e, this, free, PATHING_NODE_RANGE_DESTRUCT);
}

// Typed from 006cf180
/// The `BSSimpleArray<PathingLocation,1024>` constructor (vtable `0106b91c`, RTTI): stores the
/// vtable and initialises the array (`006d0140` with 0, 0); returns `this`
/// (`thiscall(this) -> this`).
pub fn location_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, LOCATION_ARRAY_VTABLE);
    e.call(LOCATION_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006cf1b0
/// `BSSimpleArray<PathingLocation>`: appends a copy of `location` (a slot from `006925b0`,
/// constructed by `006d00a0`, then assigned); returns its index (`thiscall(array, location) ->
/// index`).
pub fn location_array_add(e: &mut Engine, this: Ptr<SimpleArray>, location: Ptr) -> u32 {
    let index = e.call(LOCATION_ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let slot = index.wrapping_mul(LOCATION_SIZE).wrapping_add(buffer);
    e.call(LOCATION_ARRAY_CONSTRUCT_ELEMENTS, &args![this, slot, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let slot = index.wrapping_mul(LOCATION_SIZE).wrapping_add(buffer);
    e.call(LOCATION_ASSIGN, &args![slot, location]);
    index
}

// Typed from 006cf200
/// The `BSSimpleArray<NavMeshEdgeLocation,1024>` constructor (vtable `0106c954`, RTTI): stores
/// the vtable and initialises the array (`006d0310` with 0, 0); returns `this`
/// (`thiscall(this) -> this`).
pub fn edge_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, EDGE_ARRAY_VTABLE);
    e.call(EDGE_ARRAY_INIT_ADDR, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006cf230
/// The `BSSimpleArray<NavMeshEdgeLocation,1024>` destructor: stores the vtable and clears the
/// array, freeing the buffer (`008454f0` with 1) (`thiscall(this)`).
pub fn edge_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, EDGE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006cf250
/// `BSSimpleArray<NavMeshEdgeLocation,1024>::_Allocate` (Xbox PDB): a block of `count` 0x18-byte
/// elements from the memory manager (`00401000`) (`thiscall(this, count) -> block`).
pub fn edge_array_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(
        MEMORY_ALLOCATE,
        &args![count.wrapping_mul(EDGE_LOCATION_SIZE)],
    )
    .u32()
}

// Typed from 006cf280
/// `BSSimpleArray<NavMeshEdgeLocation,1024>::_Reallocate` (Xbox PDB): resizes `block` to `count`
/// elements through the memory manager (`0042f5d0`) and returns what it returns (`thiscall(this,
/// block, count) -> block`).
pub fn edge_array_reallocate(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(
        MEMORY_REALLOCATE,
        &args![block, count.wrapping_mul(EDGE_LOCATION_SIZE)],
    )
    .u32()
}

/// The functions a scrap array constructor of this unit runs: its base `BSSimpleArray`
/// constructor, its vtable and its array initialiser.
struct ScrapArrayKind {
    base: u32,
    vtable: u32,
    init: u32,
}

/// The constructor shape shared by the scrap arrays of this unit: the base constructor, the
/// scrap array's vtable, the scrap heap (`heap`, or the thread's scrap heap from
/// `MemoryManager::GetThreadScrapHeap` when it is 0) at +0x10, then the array initialiser with
/// `capacity` and `size`. Returns `this`.
fn construct_scrap_array(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    kind: ScrapArrayKind,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    e.call(kind.base, &args![this]);
    e.set(this, SimpleArray::vtable, kind.vtable);
    let heap = if heap == 0 {
        let manager = e.call(MEMORY_MANAGER, &args![]).u32();
        e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32()
    } else {
        heap
    };
    e.mem.set_u32(this.addr() + SCRAP_ARRAY_HEAP, heap);
    e.call(kind.init, &args![this, capacity, size]);
    this
}

/// The destructor shape shared by the scrap arrays of this unit: the scrap array's vtable, the
/// clear that frees the buffer (`008454f0` with 1), then the base `BSSimpleArray` destructor.
fn destruct_scrap_array(e: &mut Engine, this: Ptr<SimpleArray>, vtable: u32, base: u32) {
    e.set(this, SimpleArray::vtable, vtable);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
    e.call(base, &args![this]);
}

// Typed from 006cf2a0
/// The `BSScrapArray<NavMeshInfo const *,1024>` constructor (vtable `0106c968`, RTTI): base
/// `005e0510`, the scrap heap (`heap` or the thread's), then `006b3eb0` (capacity, size).
/// Returns `this` (`thiscall(this, capacity, size, heap) -> this`).
pub fn info_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: INFOS_CONSTRUCT,
            vtable: INFO_SCRAP_ARRAY_VTABLE,
            init: WORD_ARRAY_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cf3a0
/// The `BSScrapArray<TESObjectREFR *,1024>` constructor (vtable `0106c97c`, RTTI): base
/// `005e04c0`, the scrap heap (`heap` or the thread's), then `006b3eb0` (capacity, size).
/// Returns `this` (`thiscall(this, capacity, size, heap) -> this`).
pub fn reference_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: REFERENCE_ARRAY_BASE_CONSTRUCT,
            vtable: REFERENCE_SCRAP_ARRAY_VTABLE,
            init: WORD_ARRAY_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cf440
/// The `BSScrapArray<TESObjectREFR *,1024>` destructor: vtable `0106c97c`, clear with free
/// (`008454f0`), then the base destructor `005e04f0` (`thiscall(this)`).
pub fn reference_scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    destruct_scrap_array(
        e,
        this,
        REFERENCE_SCRAP_ARRAY_VTABLE,
        REFERENCE_ARRAY_BASE_DESTRUCT,
    );
}

// Typed from 006cf520
/// `BSSimpleArray<bool>`: appends the byte `*value` (a slot from `006d0450`, constructed by
/// `006e1280`, then written); returns its index (`thiscall(array, value) -> index`).
pub fn bool_array_add(e: &mut Engine, this: Ptr<SimpleArray>, value: Ptr) -> u32 {
    let index = e.call(BOOL_ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    e.call(
        BOOL_ARRAY_CONSTRUCT_ELEMENTS,
        &args![this, buffer.wrapping_add(index), 1u32],
    );
    let buffer = e.get(this, SimpleArray::data);
    let byte = e.mem.u8(value.addr());
    e.mem.set_u8(buffer.wrapping_add(index), byte);
    index
}

// Typed from 006cf570
/// The `BSScrapArray<bool,1024>` constructor (vtable `0106c990`, RTTI): base `006d0420`, the
/// scrap heap (`heap` or the thread's), then `0069b940` (capacity, size). Returns `this`
/// (`thiscall(this, capacity, size, heap) -> this`).
pub fn bool_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: BOOL_ARRAY_BASE_CONSTRUCT,
            vtable: BOOL_SCRAP_ARRAY_VTABLE,
            init: BYTES_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cf670
/// `BSScrapArray<bool,1024>::_Allocate` (Xbox PDB): `count` bytes from the array's scrap heap
/// (`ScrapHeap::Allocate` with the alignment word at `010a2720`) (`thiscall(this, count) ->
/// block`).
pub fn bool_scrap_array_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + SCRAP_ARRAY_HEAP);
    e.call(SCRAP_HEAP_ALLOCATE, &args![heap, count, alignment])
        .u32()
}

// Typed from 006cf6a0
/// `BSScrapArray<bool,1024>::_Reallocate` (Xbox PDB): a new block of `count` bytes from the scrap
/// heap, the array's size (`0044ddc0`) in bytes copied from `block` (`memcpy`), `block` given
/// back to the heap; returns the new block (`thiscall(this, block, count) -> block`).
pub fn bool_scrap_array_reallocate(e: &mut Engine, this: Ptr, block: u32, count: u32) -> u32 {
    let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + SCRAP_ARRAY_HEAP);
    let fresh = e
        .call(SCRAP_HEAP_ALLOCATE, &args![heap, count, alignment])
        .u32();
    let size = e.call(ARRAY_SIZE, &args![this]).u32();
    e.call(MEMORY_COPY, &args![fresh, block, size]);
    let heap = e.mem.u32(this.addr() + SCRAP_ARRAY_HEAP);
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, block]);
    fresh
}

// Typed from 006cf780
/// The `BSScrapArray<PathBuilder::VirtualNodeSegment,1024>` constructor (vtable `0106c9a4`,
/// RTTI): base `006d03a0`, the scrap heap (`heap` or the thread's), then `006b3f40` (capacity,
/// size). Returns `this` (`thiscall(this, capacity, size, heap) -> this`).
pub fn segment_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: SEGMENT_ARRAY_BASE_CONSTRUCT,
            vtable: SEGMENT_SCRAP_ARRAY_VTABLE,
            init: NODES_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cf840
/// The `BSScrapArray<PathBuilder::VirtualNodeSegment,1024>` destructor: vtable `0106c9a4`, clear
/// with free (`008454f0`), then the base destructor `006cf820` (`thiscall(this)`).
pub fn segment_scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    destruct_scrap_array(
        e,
        this,
        SEGMENT_SCRAP_ARRAY_VTABLE,
        SEGMENT_ARRAY_BASE_DESTRUCT,
    );
}

// Typed from 006cf9a0
/// The `BSSimpleArray<NavMeshSearchLink,1024>` constructor (vtable `0106b8c8`, RTTI): stores the
/// vtable and runs `006b3f40` (capacity, size); returns `this`
/// (`thiscall(this, capacity, size) -> this`).
pub fn search_link_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, SEARCH_LINK_ARRAY_VTABLE);
    e.call(NODES_INIT, &args![this, capacity, size]);
    this
}

// Typed from 006cf9d0
/// The `BSSimpleArray<NavMeshSearchNode,1024>` constructor (vtable `0106b8a0`, RTTI): stores the
/// vtable and runs `009a3d00` (capacity, size); returns `this`
/// (`thiscall(this, capacity, size) -> this`).
pub fn search_node_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, SEARCH_NODE_ARRAY_VTABLE);
    e.call(SEARCH_NODES_INIT, &args![this, capacity, size]);
    this
}

// Typed from 006cfa00
/// The `BSScrapArray<FastNavMeshTriHandle,1024>` constructor (vtable `0106c9cc`, RTTI): base
/// `006d04e0`, the scrap heap (`heap` or the thread's), then `006dc440` (capacity, size).
/// Returns `this` (`thiscall(this, capacity, size, heap) -> this`).
pub fn tri_handle_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: TRIANGLE_HANDLE_ARRAY_BASE_CONSTRUCT,
            vtable: TRIANGLE_HANDLE_SCRAP_ARRAY_VTABLE,
            init: TRI_HANDLES_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cfac0
/// The `BSScrapArray<FastNavMeshTriHandle,1024>` destructor: vtable `0106c9cc`, clear with free
/// (`008454f0`), then the base destructor `006cfaa0` (`thiscall(this)`).
pub fn tri_handle_scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    destruct_scrap_array(
        e,
        this,
        TRIANGLE_HANDLE_SCRAP_ARRAY_VTABLE,
        TRIANGLE_HANDLE_ARRAY_BASE_DESTRUCT,
    );
}

// Typed from 006cfb20
/// The `BSScrapArray<int,1024>` constructor (vtable `0106c9f4`, RTTI): base `00694de0`, the scrap
/// heap (`heap` or the thread's), then `006b3eb0` (capacity, size). Returns `this`
/// (`thiscall(this, capacity, size, heap) -> this`).
pub fn int_scrap_array_new(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    capacity: u32,
    size: u32,
    heap: u32,
) -> Ptr<SimpleArray> {
    construct_scrap_array(
        e,
        this,
        ScrapArrayKind {
            base: INTEGER_ARRAY_BASE_CONSTRUCT,
            vtable: INTEGER_SCRAP_ARRAY_VTABLE,
            init: WORD_ARRAY_INIT,
        },
        capacity,
        size,
        heap,
    )
}

// Typed from 006cfbc0
/// The `BSScrapArray<int,1024>` destructor: vtable `0106c9f4`, clear with free (`008454f0`),
/// then the base destructor `00694e10` (`thiscall(this)`).
pub fn int_scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    destruct_scrap_array(
        e,
        this,
        INTEGER_SCRAP_ARRAY_VTABLE,
        INTEGER_ARRAY_BASE_DESTRUCT,
    );
}

/// The tail of the scalar deleting destructors: when bit 0 of `flags` is set the object goes
/// back to the memory manager (`00401030`). Returns `this`.
fn free_when_flagged(e: &mut Engine, this: Ptr<SimpleArray>, flags: u32) -> Ptr<SimpleArray> {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006cfc80
/// `BSSimpleArray<NavMeshEdgeLocation,1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// `006cf230`, then frees `this` when bit 0 of `flags` is set. Returns `this`
/// (`thiscall(this, flags) -> this`).
pub fn edge_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(EDGE_ARRAY_DESTRUCT_ADDR, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfcb0
/// `BSScrapArray<NavMeshInfo const *,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor `006cf340` (vtable `0106c968`), then frees `this` when bit 0 of `flags` is set.
/// Returns `this` (`thiscall(this, flags) -> this`).
pub fn info_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(INFO_SCRAP_ARRAY_DESTRUCT, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfce0
/// `BSScrapArray<TESObjectREFR *,1024>::_scalar_deleting_destructor_` (Xbox PDB): `006cf440`,
/// then frees `this` when bit 0 of `flags` is set. Returns `this`
/// (`thiscall(this, flags) -> this`).
pub fn reference_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(REFERENCE_SCRAP_ARRAY_DESTRUCT_ADDR, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfd10
/// `BSSimpleArray<PathBuilder::VirtualNodeSegment,1024>::_scalar_deleting_destructor_` (Xbox
/// PDB): the destructor `006cf820` (vtable `0106c9b8`), then frees `this` when bit 0 of `flags`
/// is set. Returns `this` (`thiscall(this, flags) -> this`).
pub fn segment_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(SEGMENT_ARRAY_BASE_DESTRUCT, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfd40
/// `BSScrapArray<bool,1024>::_scalar_deleting_destructor_` (Xbox PDB): the destructor `006cf610`
/// (vtable `0106c990`), then frees `this` when bit 0 of `flags` is set. Returns `this`
/// (`thiscall(this, flags) -> this`).
pub fn bool_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(BOOL_SCRAP_ARRAY_DESTRUCT, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfd70
/// `BSScrapArray<PathBuilder::VirtualNodeSegment,1024>::_scalar_deleting_destructor_` (Xbox
/// PDB): `006cf840`, then frees `this` when bit 0 of `flags` is set. Returns `this`
/// (`thiscall(this, flags) -> this`).
pub fn segment_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(SEGMENT_SCRAP_ARRAY_DESTRUCT_ADDR, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfda0
/// `BSSimpleArray<FastNavMeshTriHandle,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor `006cfaa0` (vtable `0106c9e0`), then frees `this` when bit 0 of `flags` is set.
/// Returns `this` (`thiscall(this, flags) -> this`).
pub fn tri_handle_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(TRIANGLE_HANDLE_ARRAY_BASE_DESTRUCT, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfdd0
/// `BSScrapArray<FastNavMeshTriHandle,1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// `006cfac0`, then frees `this` when bit 0 of `flags` is set. Returns `this`
/// (`thiscall(this, flags) -> this`).
pub fn tri_handle_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(TRIANGLE_HANDLE_SCRAP_ARRAY_DESTRUCT_ADDR, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006cfe00
/// `BSScrapArray<int,1024>::_scalar_deleting_destructor_` (Xbox PDB): `006cfbc0`, then frees
/// `this` when bit 0 of `flags` is set. Returns `this` (`thiscall(this, flags) -> this`).
pub fn int_scrap_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    e.call(INTEGER_SCRAP_ARRAY_DESTRUCT_ADDR, &args![this]);
    free_when_flagged(e, this, flags)
}

// Typed from 006d0310
/// `BSSimpleArray<NavMeshEdgeLocation>` initialiser: clears buffer, size and capacity; allocates
/// `max(capacity, size)` elements through virtual slot 4 when that is not 0; constructs `size`
/// elements (`006d05e0`) when `size` is not 0 (`thiscall(this, capacity, size)`).
pub fn edge_array_init(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let capacity = capacity.max(size);
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    }
    if size != 0 {
        let buffer = e.get(this, SimpleArray::data);
        e.call(EDGE_ARRAY_CONSTRUCT_ELEMENTS, &args![this, buffer, size]);
        e.set(this, SimpleArray::size, size);
    }
}
