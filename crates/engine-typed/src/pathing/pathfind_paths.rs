//! The path-building half of `pathfind.cpp` (the batch-24 slice of
//! `fallout shared/pathfinding`): `Pathing::BuildTeleportDoorPath` and
//! `ComputeTeleportDoorPathLength`, `Pathing::BuildLowPath` and
//! `ComputeLowPathDistance`, the navmesh path with its straightening (`fn_006d5490` and its
//! smoothing), the cover-location search `fn_006d62e0`, and the small helpers they use
//! (`fn_006d4ce0`, `fn_006d5340`/`53b0`/`5420`, `fn_006d61b0`, `fn_006d61e0`, `fn_006d62c0`).
//!
//! The stack frames sit where the translation puts them: each function reserves its locals plus
//! slack with `e.with_stack` (`locals + 0x80`) and addresses the locals by their `EBP`-relative
//! offsets (`EBP` is `block.addr() + locals + 0x40`, so `at(off)` is `EBP + off`).
//!
//! Floats follow the family's rule ([`super`]'s header): a step that is one operation on two
//! floats is plain `f32`; the longer chains (the summed path length, the cover sort key's
//! `2 * dot * dot / key + key`, the threat-line side test) are written once over [`Real`] and run
//! as `f32` on the main thread or `f64` on the other threads, chosen once per call from
//! [`float_precision`]. A `float` the exe only moves through the x87 stack is copied plain.

use super::layout::{
    AStarSearch, NavMesh, NavMeshInfo, NavMeshTriangle, PathingCoverLocation, PathingRequest,
    PathingSolution, SearchLocation, SimpleArray, TeleportPath,
};
use super::{
    float, geometry, location, max_cost, navmesh, navmeshmath, navsearch, pathbuilder, point, pov,
    real, search, teleport, triangle, FAMILY, FLOAT_MAX,
};
use crate::culling::layout::NiPoint3;
use crate::extra_data;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---------------------------------------------------------------------------
// Callees and data (the unit-local constants of `pathfind.cpp`)
// ---------------------------------------------------------------------------

/// Opens the scope timer (`ECX` = the timer, stack: kind, 1, source file name, line).
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
/// Closes the scope timer (`ECX` = the timer).
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
/// The timer kind every solver passes.
const TIMER_SCOPE_KIND: u32 = 0x2d;
/// `D:\_Fallout3\Platforms\Common\Code\Fallout Shared\Pathfinding\Pathfind.cpp`.
const PATHFIND_SOURCE_FILE_NAME: u32 = 0x0106_cb70;

/// `ECX` = reference, stack (other): copies the navmesh and triangle (`0069a690`).
const TRIANGLE_REFERENCE_ASSIGN: u32 = 0x0069_a690;
/// `ECX` = teleport path: `TeleportPath::TeleportPath` (Xbox PDB).
const TELEPORT_PATH_CONSTRUCT: u32 = 0x006f_48b0;
/// `ECX` = teleport path: `TeleportPath::~TeleportPath` (Xbox PDB, `006f4930`).
const TELEPORT_PATH_DESTRUCT: u32 = 0x006f_4930;
/// `ECX` = teleport path: `TeleportPath::Clear` (Xbox PDB, `006f4990`).
const TELEPORT_PATH_CLEAR: u32 = 0x006f_4990;
/// `ECX` = teleport path: `TeleportPath::ComputeLength` (Xbox PDB), in `ST0`.
const TELEPORT_PATH_COMPUTE_LENGTH: u32 = 0x006f_49c0;
/// `ECX` = teleport path, stack (count): reserves room for the path's first array.
const TELEPORT_PATH_RESERVE_STEPS: u32 = 0x006c_ee30;
/// `ECX` = teleport path + 0x10, stack (count): reserves room for the path's second array.
const TELEPORT_PATH_RESERVE_DOORS: u32 = 0x006c_eea0;
/// `ECX` = `TeleportDoorSearch`: `TeleportDoorSearch::TeleportDoorSearch` (Xbox PDB).
const TELEPORT_SEARCH_CONSTRUCT: u32 = 0x006f_33b0;
/// `ECX` = teleport search, stack (from, to, path, argument 4, `float`, argument 6, argument
/// 7): `TeleportDoorSearch::BuildNodePath` (Xbox PDB), returns whether it found a path.
const TELEPORT_SEARCH_BUILD_NODE_PATH: u32 = 0x006f_34e0;
/// `ECX` = teleport search: `TeleportDoorSearch::~TeleportDoorSearch` (Xbox PDB).
const TELEPORT_SEARCH_DESTRUCT: u32 = 0x006f_3460;
/// `ECX` = location, stack (out): copies the position (+4) to `out`, returns `out`.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
/// `ECX` = location, stack (flag): `PathingLocation::ResolveNavMeshInfo` (Xbox PDB), returns
/// whether the location has navmesh info.
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
/// `ECX` = low-path search (`navmeshinfosearch.cpp`): constructor (`006b8340`).
const LOW_PATH_SEARCH_CONSTRUCT: u32 = 0x006b_8340;
/// `ECX` = low-path search, stack (argument 4, from position, from info, to position, to info,
/// info array, reference array, argument 5): runs it, returns whether it found a path.
const LOW_PATH_SEARCH_RUN: u32 = 0x006b_8c50;
/// `ECX` = low-path search: destructor.
const LOW_PATH_SEARCH_DESTRUCT: u32 = 0x006b_8420;
/// `ECX` = array of navmesh info pointers: constructor.
const INFO_ARRAY_CONSTRUCT: u32 = 0x005e_0510;
/// `ECX` = info array: destructor.
const INFO_ARRAY_DESTRUCT: u32 = 0x005e_0540;
/// `ECX` = info array, stack (address of the pointer): appends it.
const INFO_ARRAY_ADD: u32 = 0x007c_b2e0;
/// `ECX` = array of reference pointers: constructor.
const REFERENCE_ARRAY_CONSTRUCT: u32 = 0x005e_04c0;
/// `ECX` = reference array: destructor.
const REFERENCE_ARRAY_DESTRUCT: u32 = 0x005e_04f0;
/// `ECX` = location: the word at +0x10 (its navmesh info, `0044edb0`).
const LOCATION_NAVMESH_INFO_FIELD: u32 = 0x0044_edb0;
/// `ECX` = navmesh info: a value the low path records for each step (`00690800`).
const INFO_VALUE_A: u32 = 0x0069_0800;
/// `ECX` = navmesh info: the second value the low path records.
const INFO_VALUE_B: u32 = 0x006b_77b0;
/// `ECX` = reference: the object whose position `0071_7e50` returns (`tesobjectrefr.cpp`).
const REFERENCE_GET_POSITION_OWNER: u32 = 0x0056_8e50;
/// `ECX` = pathing node: the address of its location (+4).
const NODE_LOCATION: u32 = 0x0071_7e50;
/// `ECX` = path's first array, stack (step): appends a 12-byte step (`flag`, value A, value B).
const PATH_STEP_ADD: u32 = 0x006c_f4c0;
/// `ECX` = path + 0x10, stack (door entry): appends a 0x10-byte entry.
const PATH_DOOR_ADD: u32 = 0x006d_ae00;
/// `ECX` = solver, stack (request, solution): constructs the base solver (`006c8d30`).
const BASE_SOLVER_CONSTRUCT: u32 = 0x006c_8d30;
/// `ECX` = base solver, stack (two words): a method of the base solver (`006c9170`).
const BASE_SOLVER_METHOD_006C9170: u32 = 0x006c_9170;
/// `ECX` = base solver: the method `fn_006d53b0` wraps (`006c93d0`).
const BASE_SOLVER_METHOD_006C93D0: u32 = 0x006c_93d0;
/// `ECX` = base solver, stack (one word): the method `fn_006d5420` wraps (`006c93f0`).
const BASE_SOLVER_METHOD_006C93F0: u32 = 0x006c_93f0;
/// `ECX` = point, stack (result, other): `*result = this - other` (`00439ef0`).
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
/// `ECX` = point: its length, in `ST0` (`00457990`).
const POINT3_LENGTH: u32 = 0x0045_7990;
/// `ECX` = point: the squared length, in `ST0` (`004a7290`).
const POINT3_LENGTH_SQUARED: u32 = 0x004a_7290;
/// `ECX` = point, stack (result, other): `*result = this + other` (`00439e90`).
const POINT3_ADD: u32 = 0x0043_9e90;
/// `ECX` = point, stack (result, scalar): `*result = this * scalar` (`0045bb20`).
const POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
/// `ECX` = point, stack (result, other): the cross product (`004b3800`).
const POINT3_CROSS: u32 = 0x004b_3800;
/// `ECX` = point: normalizes it in place (`004a0c10`).
const POINT3_NORMALIZE: u32 = 0x004a_0c10;
/// `ECX` = point, stack (other): `NiPoint3::operator==` (exact `float` comparison, `0043_90c0`).
const POINT3_EQUALS: u32 = 0x0043_90c0;
/// `ECX` = point, stack (other): `NiPoint3::operator!=` (`00439090`).
const POINT3_NOT_EQUALS: u32 = 0x0043_9090;
/// `cdecl (value)`, `float` in `ST0`: the absolute value (`00408840`).
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8840;
/// `ECX` = request: the `float` at +0x68 (`fActorRadius`), in `ST0` (`0069ef80`).
const REQUEST_ACTOR_RADIUS: u32 = 0x0069_ef80;
/// `ECX` = request: the address of its `Origin` location (+0x0C).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `ECX` = navmesh list: constructor (`0042f800`).
const NAVMESH_LIST_CONSTRUCT: u32 = 0x0042_f800;
/// `cdecl (navmesh list)`: fills the list.
const NAVMESH_LIST_FILL: u32 = 0x006d_91d0;
/// `ECX` = navmesh list: destructor (`0042f830`).
const NAVMESH_LIST_DESTRUCT: u32 = 0x0042_f830;
/// `ECX` = navmesh: its `NavMeshInfo` (the word at +0x104, `0068efb0`).
const NAVMESH_GET_INFO: u32 = 0x0068_efb0;
/// `ECX` = location: `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB).
const LOCATION_RESOLVE_CLOSEST: u32 = 0x006d_dc00;
/// `ECX` = location, stack (holder, triangle `u16`): `PathingLocation::GetNavMeshAndTriangle`
/// (Xbox PDB, `006dd640`).
const LOCATION_GET_NAVMESH_AND_TRIANGLE: u32 = 0x006d_d640;
/// `ECX` = the holder (a `NiPointer` to a navmesh): constructs it empty (`0042fb00`).
const NAV_HOLDER_CONSTRUCT: u32 = 0x0042_fb00;
/// `ECX` = the holder: releases the navmesh it holds (`0042fa40`).
const NAV_HOLDER_RELEASE: u32 = 0x0042_fa40;
/// `ECX` = the holder: the navmesh pointer it holds.
const NAV_HOLDER_GET: u32 = 0x0045_8b50;
/// `ECX` = the search `fn_006d5490` runs: constructor (`006a6a40`).
const NAVMESH_SEARCH_CONSTRUCT: u32 = 0x006a_6a40;
/// `ECX` = that search, stack (request copy, start node, goal node, path array, node array,
/// info array): runs it, returns whether it found a path.
const NAVMESH_SEARCH_RUN: u32 = 0x006a_6b70;
/// `ECX` = that search: destructor.
const NAVMESH_SEARCH_DESTRUCT: u32 = 0x006a_6b00;
/// `ECX` = array: default constructor of the first kind of node array.
const NODE_ARRAY_A_DEFAULT_CONSTRUCT: u32 = 0x006a_bbb0;
/// `ECX` = array: destructor of the first kind (`006abc50`).
const NODE_ARRAY_A_DESTRUCT: u32 = 0x006a_bc50;
/// `ECX` = array, stack (0x20, 0, 0): constructs the second kind.
const NODE_ARRAY_B_CONSTRUCT: u32 = 0x006a_d250;
/// `ECX` = array: destructor of the second kind.
const NODE_ARRAY_B_DESTRUCT: u32 = 0x006a_bde0;
/// `ECX` = node array, stack (index): the address of the entry (navmesh, triangle `u16` at
/// +4, edge at +8) (`006a7af0`).
const NODE_ARRAY_B_ELEMENT: u32 = 0x006a_7af0;
/// `ECX` = node array, stack (first, count, 0): removes entries.
const NODE_ARRAY_REMOVE: u32 = 0x0049_f3c0;
/// `ECX` = path array, stack (0): called before the capacity check (`0084_54f0`).
const PATH_ARRAY_PREPARE: u32 = 0x0084_54f0;
/// `ECX` = path array: its capacity (`0084e3a0`).
const PATH_ARRAY_CAPACITY: u32 = 0x0084_e3a0;
/// `ECX` = path array, stack (capacity): reserves room.
const PATH_ARRAY_RESERVE: u32 = 0x006d_b0d0;
/// `ECX` = path array, stack (index): the address of the path node (`006dad90`).
const PATH_ARRAY_ELEMENT: u32 = 0x006d_ad90;
/// `ECX` = path array, stack (first, count, 0): removes entries.
const PATH_ARRAY_REMOVE: u32 = 0x006d_b140;
/// `ECX` = request (to construct): `PathingRequest::PathingRequest` (Xbox PDB).
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
/// `ECX` = request copy: its destructor.
const REQUEST_COPY_DESTRUCT: u32 = 0x006e_2620;
/// `ECX` = search node (copied onto the stack), stack (out): constructs the point (words 2 to
/// 4 of the node) in `out` (`006a6eb0`).
const NODE_TO_POSITION: u32 = 0x006a_6eb0;
/// `cdecl (portal end a, portal end b, from, current, out)`: narrows a portal point; returns
/// whether it wrote one to `out` (`006ba7e0`).
const PORTAL_CLIP: u32 = 0x006b_a7e0;
/// `cdecl (from, to, left, right)`: whether the line still passes the portal.
const LINE_REACHES: u32 = 0x0069_6540;
/// `ECX` = navmesh, stack (triangle `u16`, edge, out a, out b): the two end points of the
/// triangle's edge (`0068f0c0`).
const NAVMESH_EDGE_POINTS: u32 = 0x0068_f0c0;
/// Byte: the debug flag `fn_006d5490` tests and clears.
const PATH_DEBUG_FLAG: u32 = 0x011d_74ec;
/// `float` 20.0 and 40.0: values `fn_006d5490` passes the debug hook.
const DEBUG_VALUE_ODD: u32 = 0x0101_7868;
const DEBUG_VALUE_FINAL: u32 = 0x0104_ef80;
/// `ECX` = the request's `spAvoidNodeArray` slot, stack (array): assigns it.
const AVOID_NODE_ARRAY_ASSIGN: u32 = 0x006d_adb0;
/// `ECX` = cover request: `iMaxResults` (+0xC8).
const COVER_MAX_RESULTS: u32 = 0x009a_cce0;
/// `ECX` = results array (of `PathingCoverLocation`), stack (capacity): reserves room.
const COVER_RESULTS_RESERVE: u32 = 0x006d_aeb0;
/// `ECX` = results array, stack (index, location): inserts a copy of the location at the index.
const COVER_RESULTS_INSERT: u32 = 0x006d_af20;
/// `ECX` = array of `float` sort keys, stack (0x20, 0, 0): constructor.
const KEY_ARRAY_CONSTRUCT: u32 = 0x006d_b680;
/// `ECX` = key array, stack (index, address of the key): inserts it.
const KEY_ARRAY_INSERT: u32 = 0x006d_b540;
/// `ECX` = key array: destructor.
const KEY_ARRAY_DESTRUCT: u32 = 0x006d_b740;
/// `ECX` = cover request: the address of `ActorLocation` (+0xE0, `009d9f40`).
const COVER_ACTOR_LOCATION: u32 = 0x009d_9f40;
/// `ECX` = cover request: its `fActorHeight` (+0x6C), in `ST0`.
const COVER_ACTOR_HEIGHT: u32 = 0x009a_7c40;
/// `ECX` = cover request: `fMaxCoverDistance` (+0xBC), in `ST0`.
const COVER_MAX_DISTANCE: u32 = 0x0099_e040;
/// `ECX` = cover request: `fMaxHeightChange` (+0xC4), in `ST0`.
const COVER_MAX_HEIGHT_CHANGE: u32 = 0x0064_4a50;
/// `ECX` = cover request: the address of `DistanceProjectionVector` (+0xD4).
const COVER_PROJECTION_VECTOR: u32 = 0x0092_3000;
/// `ECX` = cover request: `bSortDistanceFromTarget` (+0xD0).
const COVER_SORT_FROM_TARGET: u32 = 0x0055_7d30;
/// `ECX` = `NiPoint2`, stack (x, y): constructor (`00452dc0`).
const POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
/// `cdecl (height, 0, 1)`, returns a `u16`: the class of a height (`006ad3b0`).
const HEIGHT_CLASS: u32 = 0x006a_d3b0;
/// `ECX` = array of navmesh pointers, stack (8, 0, 0): constructor.
const NAVMESH_LIST_B_CONSTRUCT: u32 = 0x006d_b7a0;
/// `ECX` = that array: destructor.
const NAVMESH_LIST_B_DESTRUCT: u32 = 0x006c_6ce0;
/// `cdecl (location, radius, navmesh list)`: fills the list.
const NEARBY_NAVMESHES_FILL_B: u32 = 0x006d_8a20;
/// `ECX` = holder, stack (other holder): assigns the `NiPointer` (`0042f4c0`).
const NAV_HOLDER_ASSIGN: u32 = 0x0042_f4c0;
/// `ECX` = navmesh: the address of its cover triangle array (+0x78).
const NAVMESH_COVER_ARRAY: u32 = 0x0046_1110;
/// `ECX` = cover triangle array, stack (index): the address of the `u16` triangle (`0069dec0`).
const COVER_ARRAY_ELEMENT: u32 = 0x0069_dec0;
/// `ECX` = navmesh, stack (triangle index): the address of the triangle record (`0055_82f0`).
const NAVMESH_GET_TRIANGLE: u32 = 0x0055_82f0;
/// `ECX` = triangle record: whether it carries cover edge flags (`00690770`).
const TRIANGLE_IS_COVER: u32 = 0x0069_0770;
/// `ECX` = navmesh, stack (out, triangle): the triangle's normal (`0069_71e0`).
const TRIANGLE_NORMAL: u32 = 0x0069_71e0;
/// `ECX` = navmesh, stack (out, triangle): `NavMesh::GetCenter` (`0055_8220`).
const NAVMESH_GET_CENTER: u32 = 0x0055_8220;
/// `ECX` = triangle record, stack (edge, out class `u16`, out flag byte, out flag byte): the
/// cover information of an edge.
const TRIANGLE_EDGE_INFO: u32 = 0x0069_1040;
/// `ECX` = navmesh, stack (out two vertex pointers, triangle, edge): `NavMesh::GetEdgeVertices`
/// (Xbox PDB, `0068f040`).
const NAVMESH_EDGE_VERTICES: u32 = 0x0068_f040;
/// `cdecl (cover position, threat, edge end a, edge end b)`, all planar points: whether the
/// cover position works against the threat (`006ba010`).
const COVER_EDGE_TEST: u32 = 0x006b_a010;
/// `ECX` = `PathingCoverLocation`, stack (class, standing class, crouching class, flag, flag,
/// edge): sets its cover data.
const COVER_LOCATION_SET_COVER: u32 = 0x006e_4500;
/// The zero vector the game copies into fresh `NiPoint3`s.
const ZERO_VECTOR: u32 = 0x011f_426c;
/// `double` 0.0.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `float` 0.5: how far along an edge `fn_006d62e0` puts the cover.
const EDGE_MIDPOINT_FRACTION: u32 = 0x0101_6248;

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Opens the scope timer at `timer` for source line `line`.
fn scope_enter(e: &mut Engine, timer: u32, line: u32) {
    e.call(
        TIMER_SCOPE_CONSTRUCT,
        &args![
            timer,
            TIMER_SCOPE_KIND,
            1u32,
            PATHFIND_SOURCE_FILE_NAME,
            line
        ],
    );
}

/// Closes the scope timer at `timer`.
fn scope_leave(e: &mut Engine, timer: u32) {
    e.call(TIMER_SCOPE_DESTROY, &args![timer]);
}

/// The element count of a `BSSimpleArray` (`0044ddc0`), as `fn_006d5490` and its smoothing read
/// the path's count.
fn path_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

// Typed from 006d4ce0
/// Assigns a triangle record: the reference (`0069a690`), then the `u16` at +8 and the byte at
/// +10 (the three edge marks). Returns `this`.
pub fn fn_006d4ce0(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        TRIANGLE_REFERENCE_ASSIGN,
        pov::triangle_ref_copy(e, this.cast(), other.cast())
    );
    let marks = e.mem.u16(other.addr() + 8);
    e.mem.set_u16(this.addr() + 8, marks);
    let mark = e.mem.u8(other.addr() + 10);
    e.mem.set_u8(this.addr() + 10, mark);
    this
}

// Typed from 006d4d20
/// `Pathing::BuildTeleportDoorPath` (Xbox PDB): builds a path between two locations through
/// teleport doors into `path` (a `TeleportPath`, cleared first, both arrays given room for 10
/// entries). On success the path's start (+0x20) and end (+0x2C) are the two locations'
/// positions. The scope timer of line 0x582 covers the call. `argument_4`, `argument_5`,
/// `argument_6` and `argument_7` go to `TeleportDoorSearch::BuildNodePath` unchanged.
#[allow(clippy::too_many_arguments)]
pub fn pathing_build_teleport_door_path(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    path: Ptr,
    argument_4: u32,
    argument_5: f32,
    argument_6: u32,
    argument_7: u32,
) -> bool {
    e.with_stack(0x20f0 + 0x80, |e, block| {
        let ebp = block.addr() + 0x20f0 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x20c8);
        scope_enter(e, timer, 0x582);
        let search = at(-0x20c4);
        e.call(TELEPORT_SEARCH_CONSTRUCT, &args![search]);
        typed_call!(
            FAMILY,
            TELEPORT_PATH_CLEAR,
            teleport::teleport_path_clear(e, path.cast())
        );
        e.call(TELEPORT_PATH_RESERVE_STEPS, &args![path, 10u32]);
        e.call(
            TELEPORT_PATH_RESERVE_DOORS,
            &args![path.addr() + 0x10, 10u32],
        );
        let found = e
            .call(
                TELEPORT_SEARCH_BUILD_NODE_PATH,
                &args![search, from, to, path, argument_4, argument_5, argument_6, argument_7],
            )
            .bool();
        if found {
            let position = e
                .call(LOCATION_COPY_POSITION, &args![from, at(-0x20d4)])
                .u32();
            copy_words(e, path.addr() + 0x20, position, 3);
            let position = e
                .call(LOCATION_COPY_POSITION, &args![to, at(-0x20e0)])
                .u32();
            copy_words(e, path.addr() + 0x2c, position, 3);
        }
        e.call(TELEPORT_SEARCH_DESTRUCT, &args![search]);
        scope_leave(e, timer);
        found
    })
}

// Typed from 006d4eb0
/// `Pathing::ComputeTeleportDoorPathLength` (Xbox PDB): builds the teleport-door path between
/// the locations in a local `TeleportPath` (`pathing_build_teleport_door_path` with 0 for its
/// fourth argument) and returns its length (`TeleportPath::ComputeLength`), or `FLT_MAX` when
/// there is no path.
pub fn pathing_compute_teleport_door_path_length(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    distance: f32,
    argument_a: u32,
    argument_b: u32,
) -> f32 {
    e.with_stack(0x50 + 0x80, |e, block| {
        let ebp = block.addr() + 0x50 + 0x40;
        let path = ebp.wrapping_add((-0x44i32) as u32);
        e.call(TELEPORT_PATH_CONSTRUCT, &args![path]);
        let result = if typed_call!(
            FAMILY,
            0x006d_4d20,
            pathing_build_teleport_door_path(
                e,
                from,
                to,
                Ptr::new(path),
                0,
                distance,
                argument_a,
                argument_b
            )
        ) {
            e.call(TELEPORT_PATH_COMPUTE_LENGTH, &args![path]).f32()
        } else {
            e.global::<f32>(FLOAT_MAX)
        };
        typed_call!(
            FAMILY,
            TELEPORT_PATH_DESTRUCT,
            teleport::teleport_path_dtor(e, Ptr::<TeleportPath>::new(path))
        );
        result
    })
}

// Typed from 006d4f70
/// `Pathing::BuildLowPath` (Xbox PDB): when both locations have navmesh info, runs the low-path
/// search (`006b8c50`) between them; on success it fills `path`: the first array gets a 12-byte
/// step (flag, two values the info gives) for the first info and then, for every reference the
/// search found, a step for the next info; the second array (+0x10) gets an entry per reference
/// (the reference word and its position); the path's start (+0x20) and end (+0x2C) are the
/// locations' positions. Otherwise (a location without info, or the search failed) it falls
/// back to the teleport-door search with the fourth argument 0, the `float` 0.0 and the two
/// arguments given here.
pub fn pathing_build_low_path(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    path: Ptr,
    argument_4: u32,
    argument_5: u32,
) -> bool {
    e.with_stack(0x41f0 + 0x80, |e, block| {
        let ebp = block.addr() + 0x41f0 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        if e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![from, 0u32])
            .bool()
            && e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![to, 0u32])
                .bool()
        {
            let search = at(-0x4164);
            typed_call!(
                FAMILY,
                LOW_PATH_SEARCH_CONSTRUCT,
                search::info_search_new(e, Ptr::<AStarSearch>::new(search))
            );
            let infos = at(-0x4184);
            e.call(INFO_ARRAY_CONSTRUCT, &args![infos]);
            let references = at(-0x4174);
            e.call(REFERENCE_ARRAY_CONSTRUCT, &args![references]);
            let to_info = e.call(LOCATION_NAVMESH_INFO_FIELD, &args![to]).u32();
            let to_position = e
                .call(LOCATION_COPY_POSITION, &args![to, at(-0x41bc)])
                .u32();
            let from_info = e.call(LOCATION_NAVMESH_INFO_FIELD, &args![from]).u32();
            let from_position = e
                .call(LOCATION_COPY_POSITION, &args![from, at(-0x41c8)])
                .u32();
            let found = e
                .call(
                    LOW_PATH_SEARCH_RUN,
                    &args![
                        search,
                        argument_4,
                        from_position,
                        from_info,
                        to_position,
                        to_info,
                        infos,
                        references,
                        argument_5
                    ],
                )
                .bool();
            if found {
                // The first step, then one step and one door entry per reference.
                low_path_step(e, path, infos, 0, at(-0x4190));
                let mut index = 0u32;
                loop {
                    let count =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, references));
                    if index >= count {
                        break;
                    }
                    let slot = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, references, index)
                    );
                    if e.mem.u32(slot) != 0 {
                        let entry = at(-0x41b0);
                        typed_call!(
                            FAMILY,
                            0x006d_5320,
                            location::world_location_new(e, Ptr::new(entry))
                        );
                        let slot = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, references, index)
                        );
                        let reference = e.mem.u32(slot);
                        e.mem.set_u32(entry, reference);
                        let slot = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, references, index)
                        );
                        let reference = e.mem.u32(slot);
                        let owner = e
                            .call(REFERENCE_GET_POSITION_OWNER, &args![reference])
                            .u32();
                        let position = e.call(NODE_LOCATION, &args![owner]).u32();
                        copy_words(e, entry + 4, position, 3);
                        e.call(PATH_DOOR_ADD, &args![path.addr() + 0x10, entry]);
                        low_path_step(e, path, infos, index + 1, at(-0x41a0));
                    }
                    index += 1;
                }
                let position = e
                    .call(LOCATION_COPY_POSITION, &args![from, at(-0x41d4)])
                    .u32();
                copy_words(e, path.addr() + 0x20, position, 3);
                let position = e
                    .call(LOCATION_COPY_POSITION, &args![to, at(-0x41e0)])
                    .u32();
                copy_words(e, path.addr() + 0x2c, position, 3);
                e.call(REFERENCE_ARRAY_DESTRUCT, &args![references]);
                e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
                e.call(LOW_PATH_SEARCH_DESTRUCT, &args![search]);
                return true;
            }
            e.call(REFERENCE_ARRAY_DESTRUCT, &args![references]);
            e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
            e.call(LOW_PATH_SEARCH_DESTRUCT, &args![search]);
        }
        let search = at(-0x20c4);
        e.call(TELEPORT_SEARCH_CONSTRUCT, &args![search]);
        let found = e
            .call(
                TELEPORT_SEARCH_BUILD_NODE_PATH,
                &args![search, from, to, path, 0u32, 0.0f32, argument_4, argument_5],
            )
            .bool();
        e.call(TELEPORT_SEARCH_DESTRUCT, &args![search]);
        found
    })
}

/// Appends to the path's first array the step for info `index` of the info array: `step` is the
/// 12-byte local (flag byte, then the two values `00690800` and `006b77b0` give for the info;
/// the flag is whether `00690800` is not zero).
fn low_path_step(e: &mut Engine, path: Ptr, infos: u32, index: u32, step: u32) {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, infos, index)
    );
    let info = e.mem.u32(slot);
    let first = typed_call!(
        FAMILY,
        INFO_VALUE_A,
        navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(info))
    );
    e.mem.set_u32(step + 4, first);
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, infos, index)
    );
    let info = e.mem.u32(slot);
    let second = e.call(INFO_VALUE_B, &args![info]).u32();
    e.mem.set_u32(step + 8, second);
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, infos, index)
    );
    let info = e.mem.u32(slot);
    let flag = typed_call!(
        FAMILY,
        INFO_VALUE_A,
        navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(info))
    );
    e.mem.set_u8(step, (flag != 0) as u8);
    e.call(PATH_STEP_ADD, &args![path, step]);
}

// Typed from 006d5340
/// Builds the base solver for a request and solution on the stack (as `fn_006d0b10` does),
/// calls its method `006c9170` with the two extra words and destroys the solver. Returns what
/// the method returned.
pub fn fn_006d5340(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
    argument_3: u32,
    argument_4: u32,
) -> u32 {
    e.with_stack(0x38 + 0x80, |e, block| {
        let ebp = block.addr() + 0x38 + 0x40;
        let solver = ebp.wrapping_add((-0x40i32) as u32);
        typed_call!(
            FAMILY,
            BASE_SOLVER_CONSTRUCT,
            pathbuilder::builder_new(
                e,
                Ptr::<pathbuilder::PathBuilder>::new(solver),
                request.cast(),
                solution.cast()
            )
        );
        let result = typed_call!(
            FAMILY,
            BASE_SOLVER_METHOD_006C9170,
            pathbuilder::update_from_node(
                e,
                Ptr::<pathbuilder::PathBuilder>::new(solver),
                argument_3,
                Ptr::new(argument_4)
            )
        ) as u32;
        typed_call!(
            FAMILY,
            0x006d_0b80,
            super::pathfind_dispatch::fn_006d0b80(e, Ptr::new(solver))
        );
        result
    })
}

// Typed from 006d53b0
/// Builds the base solver for a request and solution on the stack, calls its method `006c93d0`
/// and destroys the solver. Returns what the method returned.
pub fn fn_006d53b0(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> u32 {
    e.with_stack(0x38 + 0x80, |e, block| {
        let ebp = block.addr() + 0x38 + 0x40;
        let solver = ebp.wrapping_add((-0x40i32) as u32);
        typed_call!(
            FAMILY,
            BASE_SOLVER_CONSTRUCT,
            pathbuilder::builder_new(
                e,
                Ptr::<pathbuilder::PathBuilder>::new(solver),
                request.cast(),
                solution.cast()
            )
        );
        let result = typed_call!(
            FAMILY,
            BASE_SOLVER_METHOD_006C93D0,
            pathbuilder::reset_loaded_range(e, Ptr::<pathbuilder::PathBuilder>::new(solver))
        );
        typed_call!(
            FAMILY,
            0x006d_0b80,
            super::pathfind_dispatch::fn_006d0b80(e, Ptr::new(solver))
        );
        result
    })
}

// Typed from 006d5420
/// Builds the base solver for a request and solution on the stack, calls its method `006c93f0`
/// with one extra word and destroys the solver. Returns what the method returned.
pub fn fn_006d5420(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
    argument_3: u32,
) -> u32 {
    e.with_stack(0x38 + 0x80, |e, block| {
        let ebp = block.addr() + 0x38 + 0x40;
        let solver = ebp.wrapping_add((-0x40i32) as u32);
        typed_call!(
            FAMILY,
            BASE_SOLVER_CONSTRUCT,
            pathbuilder::builder_new(
                e,
                Ptr::<pathbuilder::PathBuilder>::new(solver),
                request.cast(),
                solution.cast()
            )
        );
        let result = typed_call!(
            FAMILY,
            BASE_SOLVER_METHOD_006C93F0,
            pathbuilder::reset_nodes(e, Ptr::<pathbuilder::PathBuilder>::new(solver), argument_3)
        ) as u32;
        typed_call!(
            FAMILY,
            0x006d_0b80,
            super::pathfind_dispatch::fn_006d0b80(e, Ptr::new(solver))
        );
        result
    })
}

/// Stores into `out_length` the straight-line distance between the two locations (the length
/// of `to - from`); the three offsets are the `EBP`-relative scratch locals of the call site
/// (the copy of the `from` position, the difference and the copy of the `to` position).
fn store_straight_distance(
    e: &mut Engine,
    ebp: u32,
    from: Ptr,
    to: Ptr,
    out_length: Ptr,
    scratch: [i32; 3],
) {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    let from_position = e
        .call(LOCATION_COPY_POSITION, &args![from, at(scratch[0])])
        .u32();
    let to_position = e
        .call(LOCATION_COPY_POSITION, &args![to, at(scratch[2])])
        .u32();
    let difference = typed_call!(
        FAMILY,
        POINT3_SUBTRACT,
        point::subtract(
            e,
            Ptr::<NiPoint3>::new(to_position),
            Ptr::<NiPoint3>::new(at(scratch[1])),
            Ptr::<NiPoint3>::new(from_position)
        )
    )
    .addr();
    let length = typed_call!(
        FAMILY,
        POINT3_LENGTH,
        point::length(e, Ptr::<NiPoint3>::new(difference))
    );
    e.mem.set_f32(out_length.addr(), length);
}
// Typed from 006d5490
/// Finds a path between two locations on the navmeshes and straightens it.
///
/// The navmeshes the exe lists (`006d91d0`) give an array of their infos. When a location does
/// not resolve to a navmesh and triangle, the function stores the straight-line distance in
/// `out_length` (if given) and fails; the one exception is both locations failing to resolve,
/// which succeeds. The search (`006a6b70`) fills a path (the `out_path` array, or a local one
/// when it is null) and a node array; the first and last path nodes are moved to the two
/// positions. With more than two nodes and an output wanted, the path is smoothed: every node
/// is tried against the following ones with the portals of the node array (`006ba7e0` narrows
/// the left and right portal point, `00696540` tests the line), the nodes that can be skipped
/// are removed, and the remaining inner nodes are moved to the nearer end of their portal.
/// `out_length` then gets the summed length of the path. When the debug flag at `011d74ec` is
/// set, the hook `0040fbe0` (an empty function in this build) is called with the path at the
/// stages the game draws, and the flag is cleared at the end.
pub fn fn_006d5490(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    request: Ptr,
    out_length: Ptr,
    out_path: Ptr,
) -> bool {
    e.with_stack(0x23f0 + 0x80, |e, block| {
        let ebp = block.addr() + 0x23f0 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let list = at(-0x21f0);
        typed_call!(
            extra_data::FAMILY,
            NAVMESH_LIST_CONSTRUCT,
            extra_data::arrays::navmesh_array_new(e, list)
        );
        e.call(NAVMESH_LIST_FILL, &args![list]);
        let infos = at(-0x21c8);
        e.call(INFO_ARRAY_CONSTRUCT, &args![infos]);
        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            if index >= count {
                break;
            }
            let entry = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, list, index)
            );
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            let info = typed_call!(
                FAMILY,
                NAVMESH_GET_INFO,
                navmesh::info(e, Ptr::<NavMesh>::new(navmesh))
            );
            e.mem.set_u32(at(-0x22f0), info);
            e.call(INFO_ARRAY_ADD, &args![infos, at(-0x22f0)]);
            index += 1;
        }
        let wants_length = out_length.addr() != 0;
        let release_lists = |e: &mut Engine| {
            e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
            typed_call!(
                extra_data::FAMILY,
                NAVMESH_LIST_DESTRUCT,
                extra_data::arrays::navmesh_array_drop(e, list)
            );
        };

        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![from]).bool() {
            if wants_length {
                store_straight_distance(e, ebp, from, to, out_length, [-0x2308, -0x2314, -0x22fc]);
            }
            let to_resolves = e.call(LOCATION_RESOLVE_CLOSEST, &args![to]).bool();
            release_lists(e);
            return !to_resolves;
        }
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![to]).bool() {
            if wants_length {
                store_straight_distance(e, ebp, from, to, out_length, [-0x2330, -0x233c, -0x2324]);
            }
            release_lists(e);
            return false;
        }

        let from_holder = at(-0xd8);
        typed_call!(
            extra_data::FAMILY,
            NAV_HOLDER_CONSTRUCT,
            extra_data::arrays::navmesh_ptr_null(e, from_holder)
        );
        let from_triangle = at(-0x2208);
        e.mem.set_u16(from_triangle, 0xffff);
        if !typed_call!(
            FAMILY,
            LOCATION_GET_NAVMESH_AND_TRIANGLE,
            location::mesh_and_triangle(
                e,
                from.cast(),
                Ptr::new(from_holder),
                Ptr::new(from_triangle)
            )
        ) {
            if wants_length {
                store_straight_distance(e, ebp, from, to, out_length, [-0x2358, -0x2364, -0x234c]);
            }
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, from_holder)
            );
            release_lists(e);
            return false;
        }
        let from_node = at(-0x21b4);
        let navmesh = e.call(NAV_HOLDER_GET, &args![from_holder]).u32();
        e.mem.set_u32(from_node, navmesh);
        let triangle = e.mem.u16(from_triangle);
        e.mem.set_u16(from_node + 4, triangle);
        e.call(LOCATION_COPY_POSITION, &args![from, at(-0x24)]);

        let to_holder = at(-0x21e0);
        typed_call!(
            extra_data::FAMILY,
            NAV_HOLDER_CONSTRUCT,
            extra_data::arrays::navmesh_ptr_null(e, to_holder)
        );
        let to_triangle = at(-0xdc);
        e.mem.set_u16(to_triangle, 0xffff);
        if !typed_call!(
            FAMILY,
            LOCATION_GET_NAVMESH_AND_TRIANGLE,
            location::mesh_and_triangle(e, to.cast(), Ptr::new(to_holder), Ptr::new(to_triangle))
        ) {
            if wants_length {
                store_straight_distance(e, ebp, from, to, out_length, [-0x2380, -0x238c, -0x2374]);
            }
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, to_holder)
            );
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, from_holder)
            );
            release_lists(e);
            return false;
        }
        let to_node = at(-0x2204);
        let navmesh = e.call(NAV_HOLDER_GET, &args![to_holder]).u32();
        e.mem.set_u32(to_node, navmesh);
        let triangle = e.mem.u16(to_triangle);
        e.mem.set_u16(to_node + 4, triangle);
        e.call(LOCATION_COPY_POSITION, &args![to, at(-0x18)]);

        let search = at(-0x219c);
        typed_call!(
            FAMILY,
            NAVMESH_SEARCH_CONSTRUCT,
            search::nav_search_new(e, Ptr::<AStarSearch>::new(search))
        );
        let local_path = at(-0x21dc);
        e.call(NODE_ARRAY_A_DEFAULT_CONSTRUCT, &args![local_path]);
        let path = if out_path.addr() != 0 {
            out_path.addr()
        } else {
            local_path
        };
        e.mem.set_u32(at(-0x21b8), path);
        e.call(PATH_ARRAY_PREPARE, &args![path, 0u32]);
        if typed_call!(leaf::FAMILY, PATH_ARRAY_CAPACITY, leaf::word_at_c(e, path)) < 0x20 {
            e.call(PATH_ARRAY_RESERVE, &args![path, 0x20u32]);
        }
        let nodes = at(-0xf0);
        e.call(NODE_ARRAY_B_CONSTRUCT, &args![nodes, 0x20u32, 0u32, 0u32]);
        let request_copy = at(-0xd4);
        e.call(REQUEST_CONSTRUCT, &args![request_copy]);
        typed_call!(
            FAMILY,
            0x006d_61e0,
            fn_006d61e0(e, Ptr::new(request_copy), request.addr())
        );
        let release_all = |e: &mut Engine| {
            e.call(REQUEST_COPY_DESTRUCT, &args![request_copy]);
            e.call(NODE_ARRAY_B_DESTRUCT, &args![nodes]);
            typed_call!(
                FAMILY,
                NODE_ARRAY_A_DESTRUCT,
                max_cost::scrap_array_dtor(e, Ptr::new(local_path))
            );
            e.call(NAVMESH_SEARCH_DESTRUCT, &args![search]);
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, to_holder)
            );
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, from_holder)
            );
            e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
            typed_call!(
                extra_data::FAMILY,
                NAVMESH_LIST_DESTRUCT,
                extra_data::arrays::navmesh_array_drop(e, list)
            );
        };
        if !e
            .call(
                NAVMESH_SEARCH_RUN,
                &args![search, request_copy, from_node, to_node, path, nodes, infos],
            )
            .bool()
        {
            if wants_length {
                store_straight_distance(e, ebp, from, to, out_length, [-0x23a8, -0x23b4, -0x239c]);
            }
            release_all(e);
            return false;
        }

        // The ends of the path are the two positions.
        let path_count = |e: &mut Engine| path_size(e, path);
        let first = typed_call!(
            FAMILY,
            PATH_ARRAY_ELEMENT,
            search::entry_14_of(e, Ptr::<SimpleArray>::new(path), 0u32)
        );
        e.mem.set_u32(at(-0x21a0), first);
        let position = e
            .call(LOCATION_COPY_POSITION, &args![from, at(-0x23c4)])
            .u32();
        typed_call!(
            FAMILY,
            0x006d_61b0,
            fn_006d61b0(e, Ptr::new(first), Ptr::new(position))
        );
        if path_count(e) > 1 {
            let last = typed_call!(
                FAMILY,
                PATH_ARRAY_ELEMENT,
                search::entry_14_of(
                    e,
                    Ptr::<SimpleArray>::new(path),
                    path_count(e).wrapping_sub(1)
                )
            );
            e.mem.set_u32(at(-0x2210), last);
            let position = e
                .call(LOCATION_COPY_POSITION, &args![to, at(-0x23d0)])
                .u32();
            typed_call!(
                FAMILY,
                0x006d_61b0,
                fn_006d61b0(e, Ptr::new(last), Ptr::new(position))
            );
        }
        let debug = |e: &mut Engine| e.global::<u8>(PATH_DEBUG_FLAG) != 0;
        if debug(e) {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words path, 0.0f32, 0u32);
        }

        if path_count(e) > 2 && (wants_length || out_path.addr() != 0) {
            smooth_path(e, ebp, path, nodes);
        }

        if wants_length {
            e.mem.set_f32(out_length.addr(), 0.0);
            if path_count(e) > 1 {
                let previous = at(-0x22dc);
                let first = typed_call!(
                    FAMILY,
                    PATH_ARRAY_ELEMENT,
                    search::entry_14_of(e, Ptr::<SimpleArray>::new(path), 0u32)
                );
                typed_call!(
                    FAMILY,
                    NODE_TO_POSITION,
                    search::location_center(
                        e,
                        Ptr::<SearchLocation>::new(first),
                        Ptr::<NiPoint3>::new(previous)
                    )
                );
                let mut index = 1u32;
                loop {
                    let count = path_count(e);
                    if index >= count {
                        break;
                    }
                    let current = at(-0x22ec);
                    let node = typed_call!(
                        FAMILY,
                        PATH_ARRAY_ELEMENT,
                        search::entry_14_of(e, Ptr::<SimpleArray>::new(path), index)
                    );
                    typed_call!(
                        FAMILY,
                        NODE_TO_POSITION,
                        search::location_center(
                            e,
                            Ptr::<SearchLocation>::new(node),
                            Ptr::<NiPoint3>::new(current)
                        )
                    );
                    let step = typed_call!(
                        FAMILY,
                        POINT3_SUBTRACT,
                        point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(current),
                            Ptr::<NiPoint3>::new(at(-0x23dc)),
                            Ptr::<NiPoint3>::new(previous)
                        )
                    )
                    .addr();
                    let length = typed_call!(
                        FAMILY,
                        POINT3_LENGTH,
                        point::length(e, Ptr::<NiPoint3>::new(step))
                    );
                    // `ST0 + out_length`, stored to a `float`: one add at the thread's precision.
                    let total = if float_precision() {
                        length + e.mem.f32(out_length.addr())
                    } else {
                        to_float(f64::from(length) + f64::from(e.mem.f32(out_length.addr())))
                    };
                    e.mem.set_f32(out_length.addr(), total);
                    copy_words(e, previous, current, 3);
                    index += 1;
                }
            }
        }
        if debug(e) {
            let color = e.global::<f32>(DEBUG_VALUE_FINAL);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words path, color, 1u32);
        }
        e.mem.set_u8(PATH_DEBUG_FLAG, 0);
        release_all(e);
        true
    })
}

/// The smoothing part of `fn_006d5490` (the path has more than two nodes). First pass: for each
/// node `i` it takes the portal of the node array entry `i` (`NavMesh` edge end points `left`
/// and `right`, locals at -0x2244 and -0x2220) and walks `j = i + 2, ...`: the portal of entry
/// `j - 1` narrows `left` and `right` (`006ba7e0`, which writes the clipped point to a scratch
/// point when it returns true; otherwise the portal's own end is taken) and `00696540` decides
/// whether the line from node `i` through the narrowed portal still reaches node `j`; the
/// nodes `i + 1 .. j - 2` are removed from the path (`006db140`) and the node array (`0049f3c0`).
/// Second pass: every inner node is moved to the end of its portal (the previous entry's) that
/// is nearer to the previous node.
fn smooth_path(e: &mut Engine, ebp: u32, path: u32, nodes: u32) {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    let path_count = |e: &mut Engine| path_size(e, path);
    let mut i = 0u32;
    loop {
        if i >= path_count(e).wrapping_sub(2) {
            break;
        }
        let node = typed_call!(
            FAMILY,
            PATH_ARRAY_ELEMENT,
            search::entry_14_of(e, Ptr::<SimpleArray>::new(path), i)
        );
        e.mem.set_u32(at(-0x2230), node);
        let node_position = at(-0x222c);
        typed_call!(
            FAMILY,
            NODE_TO_POSITION,
            search::location_center(
                e,
                Ptr::<SearchLocation>::new(node),
                Ptr::<NiPoint3>::new(node_position)
            )
        );
        let portal = typed_call!(
            FAMILY,
            NODE_ARRAY_B_ELEMENT,
            navmesh::entry_12_of(e, Ptr::<SimpleArray>::new(nodes), i)
        );
        e.mem.set_u32(at(-0x2234), portal);
        let left = at(-0x2244);
        let right = at(-0x2220);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, left));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, right));
        portal_points(e, portal, left, right);
        let mut j = i + 2;
        loop {
            if j >= path_count(e) {
                break;
            }
            let next = typed_call!(
                FAMILY,
                PATH_ARRAY_ELEMENT,
                search::entry_14_of(e, Ptr::<SimpleArray>::new(path), j)
            );
            e.mem.set_u32(at(-0x2278), next);
            let next_position = at(-0x2274);
            typed_call!(
                FAMILY,
                NODE_TO_POSITION,
                search::location_center(
                    e,
                    Ptr::<SearchLocation>::new(next),
                    Ptr::<NiPoint3>::new(next_position)
                )
            );
            let portal = typed_call!(
                FAMILY,
                NODE_ARRAY_B_ELEMENT,
                navmesh::entry_12_of(e, Ptr::<SimpleArray>::new(nodes), j - 1)
            );
            e.mem.set_u32(at(-0x227c), portal);
            let end_a = at(-0x2268);
            let end_b = at(-0x225c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_a));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_b));
            portal_points(e, portal, end_a, end_b);
            let clipped = at(-0x2250);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, clipped));
            let narrowed = typed_call!(
                FAMILY,
                PORTAL_CLIP,
                navmeshmath::segment_hit_by_line(
                    e,
                    Ptr::<NiPoint3>::new(end_a),
                    Ptr::<NiPoint3>::new(end_b),
                    Ptr::<NiPoint3>::new(node_position),
                    Ptr::<NiPoint3>::new(left),
                    Ptr::<NiPoint3>::new(clipped)
                )
            );
            if narrowed {
                copy_words(e, left, clipped, 3);
            } else {
                copy_words(e, left, end_a, 3);
            }
            let narrowed = typed_call!(
                FAMILY,
                PORTAL_CLIP,
                navmeshmath::segment_hit_by_line(
                    e,
                    Ptr::<NiPoint3>::new(end_a),
                    Ptr::<NiPoint3>::new(end_b),
                    Ptr::<NiPoint3>::new(node_position),
                    Ptr::<NiPoint3>::new(right),
                    Ptr::<NiPoint3>::new(clipped)
                )
            );
            if narrowed {
                copy_words(e, right, clipped, 3);
            } else {
                copy_words(e, right, end_b, 3);
            }
            if e.global::<u8>(PATH_DEBUG_FLAG) != 0 {
                let color = if j % 2 == 0 {
                    0.0
                } else {
                    e.global::<f32>(DEBUG_VALUE_ODD)
                };
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words portal, j - 1, color, 3u32);
            }
            let reaches = e
                .call(
                    LINE_REACHES,
                    &args![node_position, next_position, left, right],
                )
                .bool();
            if !reaches {
                break;
            }
            j += 1;
        }
        if i + 2 < j {
            let removed = j - i - 2;
            e.call(PATH_ARRAY_REMOVE, &args![path, i + 1, removed, 0u32]);
            e.call(NODE_ARRAY_REMOVE, &args![nodes, i, removed, 0u32]);
        }
        i += 1;
    }
    if e.global::<u8>(PATH_DEBUG_FLAG) != 0 {
        let color = e.global::<f32>(DEBUG_VALUE_ODD);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words path, color, 2u32);
    }
    let mut i = 1u32;
    loop {
        if i >= path_count(e).wrapping_sub(1) {
            break;
        }
        let node = typed_call!(
            FAMILY,
            PATH_ARRAY_ELEMENT,
            search::entry_14_of(e, Ptr::<SimpleArray>::new(path), i)
        );
        e.mem.set_u32(at(-0x22d0), node);
        let previous = typed_call!(
            FAMILY,
            PATH_ARRAY_ELEMENT,
            search::entry_14_of(e, Ptr::<SimpleArray>::new(path), i - 1)
        );
        e.mem.set_u32(at(-0x229c), previous);
        let portal = typed_call!(
            FAMILY,
            NODE_ARRAY_B_ELEMENT,
            navmesh::entry_12_of(e, Ptr::<SimpleArray>::new(nodes), i - 1)
        );
        e.mem.set_u32(at(-0x228c), portal);
        let previous_position = at(-0x22c0);
        typed_call!(
            FAMILY,
            NODE_TO_POSITION,
            search::location_center(
                e,
                Ptr::<SearchLocation>::new(previous),
                Ptr::<NiPoint3>::new(previous_position)
            )
        );
        let left = at(-0x22cc);
        let right = at(-0x22b4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, left));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, right));
        portal_points(e, portal, left, right);
        let to_left = at(-0x22a8);
        typed_call!(
            FAMILY,
            POINT3_SUBTRACT,
            point::subtract(
                e,
                Ptr::<NiPoint3>::new(previous_position),
                Ptr::<NiPoint3>::new(to_left),
                Ptr::<NiPoint3>::new(left)
            )
        );
        let to_right = at(-0x2298);
        typed_call!(
            FAMILY,
            POINT3_SUBTRACT,
            point::subtract(
                e,
                Ptr::<NiPoint3>::new(previous_position),
                Ptr::<NiPoint3>::new(to_right),
                Ptr::<NiPoint3>::new(right)
            )
        );
        let left_distance = f64::from(typed_call!(
            FAMILY,
            POINT3_LENGTH_SQUARED,
            point::length_squared(e, Ptr::<NiPoint3>::new(to_left))
        ));
        let right_distance = f64::from(typed_call!(
            FAMILY,
            POINT3_LENGTH_SQUARED,
            point::length_squared(e, Ptr::<NiPoint3>::new(to_right))
        ));
        if right_distance > left_distance {
            typed_call!(
                FAMILY,
                0x006d_61b0,
                fn_006d61b0(e, Ptr::new(node), Ptr::new(left))
            );
        } else {
            typed_call!(
                FAMILY,
                0x006d_61b0,
                fn_006d61b0(e, Ptr::new(node), Ptr::new(right))
            );
        }
        i += 1;
    }
}

/// Reads the two end points of the node array entry's edge (`entry` holds the navmesh at +0,
/// the triangle `u16` at +4 and the edge at +8) into the two points.
fn portal_points(e: &mut Engine, entry: u32, first: u32, second: u32) {
    let edge = e.mem.u32(entry + 8);
    let triangle = e.mem.u16(entry + 4);
    let navmesh = e.mem.u32(entry);
    typed_call!(
        FAMILY,
        NAVMESH_EDGE_POINTS,
        navmesh::edge_points(
            e,
            Ptr::<NavMesh>::new(navmesh),
            triangle,
            edge as i32,
            Ptr::<NiPoint3>::new(first),
            Ptr::<NiPoint3>::new(second)
        )
    );
}

// Typed from 006d61b0
/// Stores a point (three floats) at this + 8.
pub fn fn_006d61b0(e: &mut Engine, this: Ptr, point: Ptr) {
    for i in 0..3 {
        let value = e.mem.f32(point.addr() + 4 * i);
        e.mem.set_f32(this.addr() + 8 + 4 * i, value);
    }
}

// Typed from 006d61e0
/// Passes `argument` to `006dadb0` on the member at this + 0x94 (the `spAvoidNodeArray` of a
/// request).
pub fn fn_006d61e0(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(
        AVOID_NODE_ARRAY_ASSIGN,
        &args![this.addr() + 0x94, argument],
    );
}

// Typed from 006d6200
/// `Pathing::ComputeLowPathDistance` (Xbox PDB): builds the low path between two locations
/// into a local `TeleportPath` (`pathing_build_low_path` with arguments 0 and 1) and stores its
/// length in `out`, or 0.0 when there is no path. Returns whether there was a path.
pub fn pathing_compute_low_path_distance(e: &mut Engine, from: Ptr, to: Ptr, out: Ptr) -> bool {
    e.with_stack(0x50 + 0x80, |e, block| {
        let ebp = block.addr() + 0x50 + 0x40;
        let path = ebp.wrapping_add((-0x44i32) as u32);
        e.call(TELEPORT_PATH_CONSTRUCT, &args![path]);
        let found = typed_call!(
            FAMILY,
            0x006d_4f70,
            pathing_build_low_path(e, from, to, Ptr::new(path), 0, 1)
        );
        let length = if found {
            e.call(TELEPORT_PATH_COMPUTE_LENGTH, &args![path]).f32()
        } else {
            0.0
        };
        e.mem.set_f32(out.addr(), length);
        typed_call!(
            FAMILY,
            TELEPORT_PATH_DESTRUCT,
            teleport::teleport_path_dtor(e, Ptr::<TeleportPath>::new(path))
        );
        found
    })
}

// Typed from 006d62c0
/// Calls `fn_006d5490` with the first three words and two null pointers (no length, no output
/// path). Returns what it returned.
pub fn fn_006d62c0(e: &mut Engine, from: Ptr, to: Ptr, request: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x006d_5490,
        fn_006d5490(e, from, to, request, Ptr::new(0), Ptr::new(0))
    )
}
// Typed from 006d62e0
/// Finds cover locations for a `PathingRequestCover` (Xbox PDB) and inserts them, best first,
/// into the `results` array; returns how many it found.
///
/// The PC layout of the request equals the Xbox one: `Threat` +0xB0, `fMaxCoverDistance` +0xBC,
/// `fActorCrouchHeight` +0xC0, `fMaxHeightChange` +0xC4, `iMaxResults` +0xC8, the flags at
/// +0xCC to +0xD1, `DistanceProjectionVector` +0xD4 and `ActorLocation` +0xE0.
///
/// The actor location (the origin's position when it is the zero vector) is the point the
/// covers are measured from. Heights are turned into classes with `006ad3b0`. For every navmesh
/// within the maximum cover distance of the origin (`006d8a20`), every cover triangle
/// (navmesh + 0x78 lists them, flagged by `00690770`) whose center is no farther than the
/// maximum distance from the origin and within `fMaxHeightChange` of the actor's height is
/// considered: the center's side of the line from the threat through the actor decides (the
/// opposite side with `bFindBehindTarget`; both sides with `bFindBothSides`); then for each of
/// its two cover edges `00691040` gives the cover class and two flags; a class below 4 is
/// accepted only for class 2 without `bHideCover`, a class of 4 or more when it reaches the
/// class of the standing or crouching actor (`bCanCrouch`) and one of the flags, the crouch
/// class or `bHideCover` allows it. The cover position is the edge midpoint moved along the
/// edge's normal (its edge direction crossed with the triangle normal, flattened and
/// normalized) by the actor radius; `006ba010` must accept it against the threat. The accepted
/// location (a `PathingCoverLocation`) is inserted in the results at the position the sort key
/// finds: the key is the squared distance from the actor location to the triangle center (from
/// the threat vector with `bSortDistanceFromTarget`, plus `2 * dot * dot / key` of the
/// projection vector's dot product when that vector is not zero), ascending or, with
/// `bSortFarthestFirst`, descending. It stops once `iMaxResults` are found.
pub fn fn_006d62e0(e: &mut Engine, request: Ptr, results: Ptr) -> u32 {
    e.with_stack(0x270 + 0x80, |e, block| {
        let ebp = block.addr() + 0x270 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let mut count = 0u32;
        let capacity = e.call(COVER_MAX_RESULTS, &args![request]).u32();
        e.call(COVER_RESULTS_RESERVE, &args![results, capacity]);
        let keys = at(-0xb4);
        e.call(KEY_ARRAY_CONSTRUCT, &args![keys, 0x20u32, 0u32, 0u32]);

        // The actor location, or the origin's position when it is zero.
        let actor_location = e.call(COVER_ACTOR_LOCATION, &args![request]).u32();
        copy_words(e, at(-0x2c), actor_location, 3);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(LOCATION_COPY_POSITION, &args![origin, at(-0x20)]);
        let mut has_actor_location = true;
        if e.call(POINT3_EQUALS, &args![at(-0x2c), ZERO_VECTOR]).bool() {
            copy_words(e, at(-0x2c), at(-0x20), 3);
            has_actor_location = false;
        }

        // The threat's planar position and the planar direction from it to the actor location.
        typed_call!(
            FAMILY,
            0x006d_6d60,
            super::pathfind_query::fn_006d6d60(e, request, Ptr::new(at(-0x84)))
        );
        let threat_x = e.mem.f32(at(-0x84));
        let threat_y = e.mem.f32(at(-0x80));
        e.call(POINT2_CONSTRUCT, &args![at(-0xa0), threat_x, threat_y]);
        let actor_y = e.mem.f32(at(-0x28));
        // `FLD; FLD; FSUB; FSTP`: one subtraction, stored to a `float` (exact in `f32`).
        let direction_y = actor_y - e.mem.f32(at(-0x9c));
        let actor_x = e.mem.f32(at(-0x2c));
        let direction_x = actor_x - e.mem.f32(at(-0xa0));
        e.call(
            POINT2_CONSTRUCT,
            &args![at(-0x78), direction_x, direction_y],
        );

        let crouch_height = typed_call!(
            FAMILY,
            0x006d_6d90,
            super::pathfind_query::fn_006d6d90(e, request)
        );
        #[allow(clippy::cast_possible_truncation)]
        let crouch_class = typed_call!(
            FAMILY,
            HEIGHT_CLASS,
            navsearch::quantize_scaled(e, crouch_height, false, true)
        ) as u16;
        e.mem.set_u16(at(-0x94), crouch_class);
        let actor_height = e.call(COVER_ACTOR_HEIGHT, &args![request]).f32();
        #[allow(clippy::cast_possible_truncation)]
        let stand_class = typed_call!(
            FAMILY,
            HEIGHT_CLASS,
            navsearch::quantize_scaled(e, actor_height, false, true)
        ) as u16;
        e.mem.set_u16(at(-0xe8), stand_class);

        let distance = e.call(COVER_MAX_DISTANCE, &args![request]).f64();
        let distance_again = e.call(COVER_MAX_DISTANCE, &args![request]).f64();
        let maximum_squared = to_float(distance_again * distance);
        e.mem.set_f32(at(-0x30), maximum_squared);

        let navmeshes = at(-0x108);
        e.call(
            NAVMESH_LIST_B_CONSTRUCT,
            &args![navmeshes, 8u32, 0u32, 0u32],
        );
        let reach = e.call(COVER_MAX_DISTANCE, &args![request]).f32();
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        e.call(NEARBY_NAVMESHES_FILL_B, &args![origin, reach, navmeshes]);
        for offset in [
            -0xf4, -0x48, -0x114, -0x3c, -0xe4, -0x64, -0xd4, -0x70, -0x58, -0xc8,
        ] {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(offset)));
        }
        let holder = at(-0x68);
        typed_call!(
            extra_data::FAMILY,
            NAV_HOLDER_CONSTRUCT,
            extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        let crouch_flag = typed_call!(
            FAMILY,
            0x006d_6db0,
            super::pathfind_query::fn_006d6db0(e, request)
        );
        e.mem.set_u8(at(-0xd5), crouch_flag);
        let hide_flag = typed_call!(
            FAMILY,
            0x006d_6e30,
            super::pathfind_query::fn_006d6e30(e, request)
        );
        e.mem.set_u8(at(-0x4d), hide_flag);

        let finish = |e: &mut Engine, count: u32| {
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_RELEASE,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            e.call(NAVMESH_LIST_B_DESTRUCT, &args![navmeshes]);
            e.call(KEY_ARRAY_DESTRUCT, &args![keys]);
            count
        };
        let mut navmesh_index = 0u32;
        loop {
            let navmesh_count =
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, navmeshes));
            if navmesh_index >= navmesh_count {
                return finish(e, count);
            }
            let entry = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, navmeshes, navmesh_index)
            );
            typed_call!(
                extra_data::FAMILY,
                NAV_HOLDER_ASSIGN,
                extra_data::arrays::element_assign(e, holder, entry)
            );
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let covers = e.call(NAVMESH_COVER_ARRAY, &args![navmesh]).u32();
            #[allow(clippy::cast_possible_truncation)]
            let cover_count =
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, covers)) as u16;
            e.mem.set_u16(at(-0x98), cover_count);
            let mut cover_index = 0u16;
            while cover_index < cover_count {
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let covers = e.call(NAVMESH_COVER_ARRAY, &args![navmesh]).u32();
                let item = typed_call!(
                    FAMILY,
                    COVER_ARRAY_ELEMENT,
                    search::list_element(e, Ptr::new(covers), u32::from(cover_index))
                );
                let triangle = e.mem.u16(item);
                e.mem.set_u16(at(-0x10), triangle);
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let record = typed_call!(
                    FAMILY,
                    NAVMESH_GET_TRIANGLE,
                    navmesh::triangle(e, Ptr::<NavMesh>::new(navmesh), triangle)
                )
                .addr();
                e.mem.set_u32(at(-0x90), record);
                cover_index += 1;
                if !typed_call!(
                    FAMILY,
                    TRIANGLE_IS_COVER,
                    triangle::has_cover_flags(e, Ptr::<NavMeshTriangle>::new(record))
                ) {
                    continue;
                }
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let center = typed_call!(
                    FAMILY,
                    NAVMESH_GET_CENTER,
                    navmesh::center(
                        e,
                        Ptr::<NavMesh>::new(navmesh),
                        Ptr::<NiPoint3>::new(at(-0x1c0)),
                        triangle
                    )
                )
                .addr();
                copy_words(e, at(-0xf4), center, 3);
                let to_actor = typed_call!(
                    FAMILY,
                    POINT3_SUBTRACT,
                    point::subtract(
                        e,
                        Ptr::<NiPoint3>::new(at(-0x2c)),
                        Ptr::<NiPoint3>::new(at(-0x1cc)),
                        Ptr::<NiPoint3>::new(at(-0xf4))
                    )
                )
                .addr();
                copy_words(e, at(-0x48), to_actor, 3);
                let key = typed_call!(
                    FAMILY,
                    POINT3_LENGTH_SQUARED,
                    point::length_squared(e, Ptr::<NiPoint3>::new(at(-0x48)))
                );
                e.mem.set_f32(at(-0xb8), key);
                if has_actor_location {
                    typed_call!(
                        FAMILY,
                        POINT3_SUBTRACT,
                        point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(at(-0x20)),
                            Ptr::<NiPoint3>::new(at(-0x134)),
                            Ptr::<NiPoint3>::new(at(-0xf4))
                        )
                    );
                    let from_origin = f64::from(typed_call!(
                        FAMILY,
                        POINT3_LENGTH_SQUARED,
                        point::length_squared(e, Ptr::<NiPoint3>::new(at(-0x134)))
                    ));
                    if f64::from(maximum_squared) < from_origin {
                        continue;
                    }
                } else if maximum_squared < e.mem.f32(at(-0xb8)) {
                    continue;
                }

                // The sort key.
                let projection = e.call(COVER_PROJECTION_VECTOR, &args![request]).u32();
                copy_words(e, at(-0x128), projection, 3);
                if e.call(COVER_SORT_FROM_TARGET, &args![request]).bool() {
                    typed_call!(
                        FAMILY,
                        POINT3_SUBTRACT,
                        point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(at(-0x84)),
                            Ptr::<NiPoint3>::new(at(-0x140)),
                            Ptr::<NiPoint3>::new(at(-0xf4))
                        )
                    );
                    let key = typed_call!(
                        FAMILY,
                        POINT3_LENGTH_SQUARED,
                        point::length_squared(e, Ptr::<NiPoint3>::new(at(-0x140)))
                    );
                    e.mem.set_f32(at(-0xb8), key);
                    if e.call(POINT3_NOT_EQUALS, &args![at(-0x128), ZERO_VECTOR])
                        .bool()
                    {
                        let dot = typed_call!(
                            leaf::FAMILY,
                            0x004b_6190,
                            leaf::point3_dot(e, at(-0x140), at(-0x128))
                        );
                        e.mem.set_f32(at(-0x144), dot);
                        if float_precision() {
                            adjust_cover_key::<f32>(e, ebp, dot);
                        } else {
                            adjust_cover_key::<f64>(e, ebp, dot);
                        }
                    }
                } else if e
                    .call(POINT3_NOT_EQUALS, &args![at(-0x128), ZERO_VECTOR])
                    .bool()
                {
                    let dot = typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, at(-0x48), at(-0x128))
                    );
                    e.mem.set_f32(at(-0x148), dot);
                    if float_precision() {
                        adjust_cover_key::<f32>(e, ebp, dot);
                    } else {
                        adjust_cover_key::<f64>(e, ebp, dot);
                    }
                }

                // Height and side.
                let height = e.mem.f32(at(-0x40));
                let height = f64::from(typed_call!(
                    FAMILY,
                    FLOAT_ABSOLUTE_VALUE,
                    point::abs(e, height)
                ));
                let allowed = e.call(COVER_MAX_HEIGHT_CHANGE, &args![request]).f64();
                if allowed < height {
                    continue;
                }
                let mut side = if float_precision() {
                    cover_side::<f32>(e, ebp)
                } else {
                    cover_side::<f64>(e, ebp)
                };
                if typed_call!(
                    FAMILY,
                    0x006d_6df0,
                    super::pathfind_query::fn_006d6df0(e, request)
                ) != 0
                {
                    side = -side;
                }
                let on_the_near_side = f64::from(side) > e.global::<f64>(ZERO_DOUBLE);
                if typed_call!(
                    FAMILY,
                    0x006d_6dd0,
                    super::pathfind_query::fn_006d6dd0(e, request)
                ) == 0
                    && !on_the_near_side
                {
                    continue;
                }

                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let normal = typed_call!(
                    FAMILY,
                    TRIANGLE_NORMAL,
                    navmesh::plane_normal(
                        e,
                        Ptr::<NavMesh>::new(navmesh),
                        Ptr::<NiPoint3>::new(at(-0x1d8)),
                        triangle
                    )
                )
                .addr();
                copy_words(e, at(-0x114), normal, 3);
                for edge in 0..2u16 {
                    e.call(
                        TRIANGLE_EDGE_INFO,
                        &args![record, u32::from(edge), at(-0x88), at(-0x8a), at(-0xb9)],
                    );
                    let class = e.mem.u16(at(-0x88));
                    let hidden_only = e.mem.u8(at(-0x4d)) != 0;
                    if class < 4 {
                        if !(class == 2 && !hidden_only) {
                            continue;
                        }
                    } else {
                        let needed = if e.mem.u8(at(-0xd5)) != 0 {
                            e.mem.u16(at(-0x94))
                        } else {
                            e.mem.u16(at(-0xe8))
                        };
                        if class < needed {
                            continue;
                        }
                    }
                    let first_flag = e.mem.u8(at(-0x8a));
                    let second_flag = e.mem.u8(at(-0xb9));
                    let crouch_class = e.mem.u16(at(-0x94));
                    if first_flag == 0 && second_flag == 0 && class > crouch_class && !hidden_only {
                        continue;
                    }

                    // The cover position: the edge's midpoint moved off the edge by the
                    // actor radius.
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    typed_call!(
                        FAMILY,
                        NAVMESH_EDGE_VERTICES,
                        navmesh::edge_vertices(
                            e,
                            Ptr::<NavMesh>::new(navmesh),
                            Ptr::new(at(-0x154)),
                            triangle,
                            i32::from(edge)
                        )
                    );
                    let first_vertex = e.mem.u32(at(-0x154));
                    let second_vertex = e.mem.u32(at(-0x150));
                    let along = typed_call!(
                        FAMILY,
                        POINT3_SUBTRACT,
                        point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(second_vertex),
                            Ptr::<NiPoint3>::new(at(-0x1e4)),
                            Ptr::<NiPoint3>::new(first_vertex)
                        )
                    )
                    .addr();
                    copy_words(e, at(-0x3c), along, 3);
                    let half = e.global::<f32>(EDGE_MIDPOINT_FRACTION);
                    let half_way = e
                        .call(POINT3_TIMES_SCALAR, &args![at(-0x3c), at(-0x1f0), half])
                        .u32();
                    let midpoint = typed_call!(
                        FAMILY,
                        POINT3_ADD,
                        point::add(
                            e,
                            Ptr::<NiPoint3>::new(first_vertex),
                            Ptr::<NiPoint3>::new(at(-0x1fc)),
                            Ptr::<NiPoint3>::new(half_way)
                        )
                    )
                    .addr();
                    copy_words(e, at(-0xe4), midpoint, 3);
                    let crossed = e
                        .call(POINT3_CROSS, &args![at(-0x3c), at(-0x208), at(-0x114)])
                        .u32();
                    copy_words(e, at(-0x64), crossed, 3);
                    e.mem.set_f32(at(-0x5c), 0.0);
                    e.call(POINT3_NORMALIZE, &args![at(-0x64)]);
                    let radius = to_float(typed_call!(
                        FAMILY,
                        REQUEST_ACTOR_RADIUS,
                        search::request_radius(e, request)
                    ));
                    let off_edge = e
                        .call(POINT3_TIMES_SCALAR, &args![at(-0x64), at(-0x214), radius])
                        .u32();
                    let position = typed_call!(
                        FAMILY,
                        POINT3_SUBTRACT,
                        point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(at(-0xe4)),
                            Ptr::<NiPoint3>::new(at(-0x220)),
                            Ptr::<NiPoint3>::new(off_edge)
                        )
                    )
                    .addr();
                    copy_words(e, at(-0xd4), position, 3);
                    for (to, from) in [(-0x70, -0xd4), (-0x6c, -0xd0)] {
                        let value = e.mem.f32(at(from));
                        e.mem.set_f32(at(to), value);
                    }
                    for (to, from, offset) in [
                        (-0x58, first_vertex, 0u32),
                        (-0x54, first_vertex, 4),
                        (-0xc8, second_vertex, 0),
                        (-0xc4, second_vertex, 4),
                    ] {
                        let value = e.mem.f32(from + offset);
                        e.mem.set_f32(at(to), value);
                    }
                    if !typed_call!(
                        FAMILY,
                        COVER_EDGE_TEST,
                        geometry::segments_cross(
                            e,
                            Ptr::<NiPoint3>::new(at(-0x70)),
                            Ptr::<NiPoint3>::new(at(-0xa0)),
                            Ptr::<NiPoint3>::new(at(-0x58)),
                            Ptr::<NiPoint3>::new(at(-0xc8))
                        )
                    ) {
                        continue;
                    }

                    let cover = at(-0x1b4);
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let info = typed_call!(
                        FAMILY,
                        NAVMESH_GET_INFO,
                        navmesh::info(e, Ptr::<NavMesh>::new(navmesh))
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_6e50,
                        super::pathfind_query::fn_006d6e50(
                            e,
                            Ptr::<PathingCoverLocation>::new(cover),
                            at(-0xd4),
                            info,
                            triangle
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x006d_6ee0,
                        super::pathfind_query::fn_006d6ee0(
                            e,
                            Ptr::<PathingCoverLocation>::new(cover),
                            Ptr::new(second_vertex),
                            Ptr::new(first_vertex),
                            Ptr::new(at(-0x64))
                        )
                    );
                    let stand_class = e.mem.u16(at(-0xe8));
                    let crouch_class = e.mem.u16(at(-0x94));
                    e.call(
                        COVER_LOCATION_SET_COVER,
                        &args![
                            cover,
                            u32::from(class),
                            u32::from(stand_class),
                            u32::from(crouch_class),
                            u32::from(first_flag),
                            u32::from(second_flag),
                            u32::from(edge)
                        ],
                    );

                    // Where the key goes among the keys found so far.
                    let mut position = 0u32;
                    while position < count {
                        let farthest_first = typed_call!(
                            FAMILY,
                            0x006d_6e10,
                            super::pathfind_query::fn_006d6e10(e, request)
                        ) != 0;
                        let slot = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, keys, position)
                        );
                        let existing = e.mem.f32(slot);
                        let key = e.mem.f32(at(-0xb8));
                        let found = if farthest_first {
                            existing < key
                        } else {
                            existing > key
                        };
                        if found {
                            break;
                        }
                        position += 1;
                    }
                    e.call(KEY_ARRAY_INSERT, &args![keys, position, at(-0xb8)]);
                    e.call(COVER_RESULTS_INSERT, &args![results, position, cover]);
                    count += 1;
                    let limit = e.call(COVER_MAX_RESULTS, &args![request]).u32();
                    typed_call!(
                        FAMILY,
                        0x006d_32c0,
                        super::pathfind_cover::fn_006d32c0(
                            e,
                            Ptr::<PathingCoverLocation>::new(cover)
                        )
                    );
                    if count >= limit {
                        return finish(e, count);
                    }
                }
            }
            navmesh_index += 1;
        }
    })
}

/// The key adjustment of `fn_006d62e0` when the request has a projection vector: `key = 2 *
/// dot * dot / key + key`, at the running thread's precision `R`, stored as a `float`.
fn adjust_cover_key<R: Real>(e: &mut Engine, ebp: u32, dot: f32) {
    let key_addr = ebp.wrapping_add((-0xb8i32) as u32);
    let key = real::<R>(e.mem.f32(key_addr));
    let dot = real::<R>(dot);
    let part = dot * dot / key;
    e.mem.set_f32(key_addr, float(part + part + key));
}

/// The side of the line from the threat through the actor the triangle center is on:
/// `(center - threat) . direction`, at the running thread's precision `R`, stored to a `float`.
fn cover_side<R: Real>(e: &Engine, ebp: u32) -> f32 {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    let center_x = real::<R>(e.mem.f32(at(-0xf4)));
    let center_y = real::<R>(e.mem.f32(at(-0xf0)));
    let threat_x = real::<R>(e.mem.f32(at(-0xa0)));
    let threat_y = real::<R>(e.mem.f32(at(-0x9c)));
    let direction_x = real::<R>(e.mem.f32(at(-0x78)));
    let direction_y = real::<R>(e.mem.f32(at(-0x74)));
    float((center_x - threat_x) * direction_x + (center_y - threat_y) * direction_y)
}
