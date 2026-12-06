//! The destructors of the navmesh search link and obstacle `BSSimpleArray` and `BSScrapArray`
//! instances: the vtable, then the array's release.

use super::layout::SimpleArray;
use super::smoother_arrays::destroy_array;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// The vtable of `BSSimpleArray<NavMeshSearchLink,1024>` (`0106b8c8`).
const SEARCH_LINK_ARRAY_VTABLE: u32 = 0x0106_b8c8;
/// The vtable of `BSScrapArray<NavMeshSearchLink,1024>` (`0106b8b4`).
const SEARCH_LINK_SCRAP_ARRAY_VTABLE: u32 = 0x0106_b8b4;
/// The vtable of `BSSimpleArray<NavMeshObstacleVertex*,1024>` (`0106c324`).
const OBSTACLE_VERTEX_ARRAY_VTABLE: u32 = 0x0106_c324;
/// The vtable of `BSSimpleArray<NavMeshObstacleEdge*,1024>` (`0106c34c`).
const OBSTACLE_EDGE_ARRAY_VTABLE: u32 = 0x0106_c34c;

// Typed from 006abdc0
/// Destructor of `BSSimpleArray<NavMeshSearchLink,1024>` (`thiscall`): the vtable, then
/// `008454f0(this, 1)`.
pub fn search_link_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, SEARCH_LINK_ARRAY_VTABLE);
}

// Typed from 006abde0
/// Destructor of `BSScrapArray<NavMeshSearchLink,1024>` (`thiscall`): its vtable and
/// `008454f0(this, 1)`, then the base destructor `006abdc0`.
pub fn search_link_scrap_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, SEARCH_LINK_SCRAP_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006a_bdc0, search_link_array_drop(e, this));
}

// Typed from 006bf870
/// Destructor of `BSSimpleArray<NavMeshObstacleVertex*,1024>` (`thiscall`): the vtable, then
/// `008454f0(this, 1)`.
pub fn obstacle_vertex_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, OBSTACLE_VERTEX_ARRAY_VTABLE);
}

// Typed from 006bfab0
/// Destructor of `BSSimpleArray<NavMeshObstacleEdge*,1024>` (`thiscall`): the vtable, then
/// `008454f0(this, 1)`.
pub fn obstacle_edge_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    destroy_array(e, this, OBSTACLE_EDGE_ARRAY_VTABLE);
}
