//! The crash fixes of pathing ([`super`]).
//!
//! Written from the exe's own code (FalloutNV.exe 1.4.0.525, `006dd6f0`, `006d6f80`, `006ddc00`)
//! and the game's stop leaving the Vault 21 gift shop for the Strip.

use super::Part;
use engine::prelude::*;
use engine::units::fallout_shared_pathfinding::{
    pathfind::PathingLocation, pathinglocation::path_location_resolve_nav_mesh_info_or_unresolved,
};

/// `PathingLocation::ResolveNavMeshInfo` (Xbox PDB).
pub const RESOLVE_NAV_MESH_INFO: u32 = 0x006d_d6f0;

/// A location with no navmesh near and none without bounds.
///
/// `ResolveNavMeshInfo` falls back, when no candidate navmesh's bounds hold the position and none
/// are within 128 units, to the candidate without bounds; when every candidate that is not
/// disabled has bounds there is none, and the game takes the word before the candidate list as
/// the navmesh (the list's capacity), which `006dd6a0` then reads through. Seen leaving the Vault
/// 21 gift shop for the Strip: an actor moved to the high process during the cell load, its
/// closest point on the navmesh looked up (`006d6f80`) in a cell whose one navmesh at the actor
/// is disabled. With the part such a location stays unresolved, and the lookup goes on to the
/// closest navmesh and triangle as it does for any unresolved location
/// ([`path_location_resolve_nav_mesh_info_or_unresolved`]).
pub const NAVMESH_FALLBACK: Part = Part {
    name: "navmesh fallback with no candidate",
    env: "NV_CRASH_FIX_NAVMESH_FALLBACK",
    addresses: &[RESOLVE_NAV_MESH_INFO],
    summary: "a character placed where no navmesh of its cell is near and every one has bounds (seen leaving the Vault 21 gift shop for the Strip) is left to the game's closest-navmesh search instead of being given a navmesh read from outside the cell's list, which stopped the game",
    install: install_navmesh_fallback,
};

fn install_navmesh_fallback(e: &mut Engine) {
    let (at, f) = entry!(
        0x006d_d6f0,
        path_location_resolve_nav_mesh_info_or_unresolved(Ptr<PathingLocation>, u32) -> bool
    );
    debug_assert_eq!(at, RESOLVE_NAV_MESH_INFO);
    e.register(at, f);
}
